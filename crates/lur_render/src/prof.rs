//! GPU time per part of the frame, from timestamp queries. Off unless
//! `VOXEL_GPU_PROFILE=1` is set (and the adapter supports timestamps inside
//! passes); then every 60 frames it prints the average milliseconds of each
//! part to stderr as a `GPUPROF` line. Reading the queries back stalls the
//! CPU on the GPU every frame, so frame rates while profiling mean nothing;
//! the per-part times are what to read.
//!
//! `FrameTimer` is the light one, for the stats panel: one span a frame,
//! read back a few frames later without waiting.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;

/// Frames a `FrameTimer` can have in flight. A frame that finds none free
/// goes untimed.
const TIMER_SLOTS: usize = 4;
/// Query resolves must land on 256-byte boundaries.
const RESOLVE_STRIDE: u64 = wgpu::QUERY_RESOLVE_BUFFER_ALIGNMENT;
/// Frames the average is over.
const TIMER_FRAMES: usize = 120;
const FREE: u8 = 0;
const WRITTEN: u8 = 1;
const MAPPING: u8 = 2;
const READY: u8 = 3;

/// The GPU time of each frame, from a timestamp at the start of the frame's
/// command buffer and one at its end. The GPU starts the buffer when it
/// gets to it, so time spent finishing the frame before isn't counted.
/// Each frame writes into a free slot and asks for it to be mapped; later
/// frames poll without blocking and take the slots that are ready, so
/// unlike `GpuProf` it doesn't hold the CPU to the GPU.
pub struct FrameTimer {
    set: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    reads: Vec<wgpu::Buffer>,
    state: Vec<Arc<AtomicU8>>,
    /// The slot this frame writes, from `begin` to `submitted`.
    open: Option<usize>,
    period_ns: f32,
    recent: VecDeque<f32>,
}

impl FrameTimer {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let set = device.create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("frame timer"),
            ty: wgpu::QueryType::Timestamp,
            count: 2 * TIMER_SLOTS as u32,
        });
        let resolve = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("frame timer resolve"),
            size: RESOLVE_STRIDE * TIMER_SLOTS as u64,
            usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let reads = (0..TIMER_SLOTS)
            .map(|_| {
                device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("frame timer read"),
                    size: 16,
                    usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                })
            })
            .collect();
        Self {
            set,
            resolve,
            reads,
            state: (0..TIMER_SLOTS).map(|_| Arc::new(AtomicU8::new(FREE))).collect(),
            open: None,
            period_ns: queue.get_timestamp_period(),
            recent: VecDeque::new(),
        }
    }

    /// Take the frames that have come back. Call once a frame, before `begin`.
    pub fn poll(&mut self, device: &wgpu::Device) {
        let _ = device.poll(wgpu::PollType::Poll);
        for (s, read) in self.reads.iter().enumerate() {
            if self.state[s].load(Ordering::Acquire) != READY {
                continue;
            }
            let t: [u64; 2] = bytemuck::pod_read_unaligned(&read.slice(..).get_mapped_range()[..16]);
            read.unmap();
            self.state[s].store(FREE, Ordering::Release);
            let ms = t[1].saturating_sub(t[0]) as f64 * self.period_ns as f64 / 1e6;
            // A bad pair (a reset clock, a lost frame) reads as zero or huge.
            if ms > 0.0 && ms < 1000.0 {
                self.recent.push_back(ms as f32);
                while self.recent.len() > TIMER_FRAMES {
                    self.recent.pop_front();
                }
            }
        }
    }

    /// The first thing on the frame's encoder.
    pub fn begin(&mut self, enc: &mut wgpu::CommandEncoder) {
        if self.open.is_some() {
            return;
        }
        if let Some(s) = self.state.iter().position(|st| st.load(Ordering::Acquire) == FREE) {
            enc.write_timestamp(&self.set, 2 * s as u32);
            self.state[s].store(WRITTEN, Ordering::Release);
            self.open = Some(s);
        }
    }

    /// The last thing on the frame's encoder.
    pub fn end(&mut self, enc: &mut wgpu::CommandEncoder) {
        if let Some(s) = self.open {
            enc.write_timestamp(&self.set, 2 * s as u32 + 1);
            let at = RESOLVE_STRIDE * s as u64;
            enc.resolve_query_set(&self.set, 2 * s as u32..2 * s as u32 + 2, &self.resolve, at);
            enc.copy_buffer_to_buffer(&self.resolve, at, &self.reads[s], 0, 16);
        }
    }

    /// After the encoder is submitted: ask for the slot back.
    pub fn submitted(&mut self) {
        if let Some(s) = self.open.take() {
            self.state[s].store(MAPPING, Ordering::Release);
            let st = self.state[s].clone();
            self.reads[s].slice(..).map_async(wgpu::MapMode::Read, move |r| st.store(if r.is_ok() { READY } else { FREE }, Ordering::Release));
        }
    }

    /// Forget the frames so far, so stale times don't show when it is next on.
    pub fn clear(&mut self) {
        self.recent.clear();
    }

    /// The average GPU milliseconds of the last frames timed.
    pub fn ms(&self) -> Option<f32> {
        (!self.recent.is_empty()).then(|| self.recent.iter().sum::<f32>() / self.recent.len() as f32)
    }
}

pub struct GpuProf {
    /// The points written each frame, in order; part i is the time from point
    /// i - 1 to point i.
    points: &'static [&'static str],
    set: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    read: wgpu::Buffer,
    period_ns: f32,
    sums: Vec<f64>,
    frames: u32,
    /// The same, over the whole run (`run_averages`).
    run_sums: Vec<f64>,
    run_frames: u32,
}

impl GpuProf {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, points: &'static [&'static str]) -> Self {
        let n = points.len() as u32;
        let set = device.create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("gpu prof"),
            ty: wgpu::QueryType::Timestamp,
            count: n,
        });
        let size = n as u64 * 8;
        let resolve = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("gpu prof resolve"),
            size,
            usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let read = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("gpu prof read"),
            size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            points,
            set,
            resolve,
            read,
            period_ns: queue.get_timestamp_period(),
            sums: vec![0.0; points.len()],
            frames: 0,
            run_sums: vec![0.0; points.len()],
            run_frames: 0,
        }
    }

    pub fn at_encoder(&self, enc: &mut wgpu::CommandEncoder, point: usize) {
        enc.write_timestamp(&self.set, point as u32);
    }

    pub fn in_pass(&self, pass: &mut wgpu::RenderPass<'_>, point: usize) {
        pass.write_timestamp(&self.set, point as u32);
    }

    /// Copy this frame's timestamps out; call last on the encoder.
    pub fn resolve(&self, enc: &mut wgpu::CommandEncoder) {
        enc.resolve_query_set(&self.set, 0..self.points.len() as u32, &self.resolve, 0);
        enc.copy_buffer_to_buffer(&self.resolve, 0, &self.read, 0, self.points.len() as u64 * 8);
    }

    /// After submitting: wait for the frame, add it up, print every 60 frames.
    pub fn collect(&mut self, device: &wgpu::Device) {
        let slice = self.read.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        let _ = device.poll(wgpu::PollType::Wait);
        let t: Vec<u64> = bytemuck::cast_slice(&slice.get_mapped_range()).to_vec();
        self.read.unmap();
        for i in 1..self.points.len() {
            let ms = t[i].saturating_sub(t[i - 1]) as f64 * self.period_ns as f64 / 1e6;
            self.sums[i] += ms;
            self.run_sums[i] += ms;
        }
        self.frames += 1;
        self.run_frames += 1;
        if self.frames == 60 {
            let f = self.frames as f64;
            let total: f64 = self.sums.iter().sum::<f64>() / f;
            let parts: Vec<String> = (1..self.points.len()).map(|i| format!("{} {:.3}", self.points[i], self.sums[i] / f)).collect();
            eprintln!("GPUPROF total {:.3} | {}", total, parts.join(" | "));
            self.sums.fill(0.0);
            self.frames = 0;
        }
    }

    /// Each part's average milliseconds over every frame so far.
    pub fn run_averages(&self) -> Vec<(&'static str, f64)> {
        let f = self.run_frames.max(1) as f64;
        (1..self.points.len()).map(|i| (self.points[i], self.run_sums[i] / f)).collect()
    }
}

/// What each part of the frame made the GPU do, from pipeline statistics
/// queries: vertex shader runs, triangles in, triangles left after clipping
/// and culling, and fragment shader runs (one per pixel a triangle covers,
/// with MSAA too, so the last over the screen's pixels is the overdraw).
/// Off unless `VOXEL_GPU_STATS=1` and the adapter has the feature. It reads
/// back every frame, stalling on the GPU like `GpuProf`.
pub struct GpuCounts {
    names: &'static [&'static str],
    set: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    read: wgpu::Buffer,
    sums: Vec<[f64; 4]>,
    frames: u32,
}

const COUNTED: wgpu::PipelineStatisticsTypes = wgpu::PipelineStatisticsTypes::VERTEX_SHADER_INVOCATIONS
    .union(wgpu::PipelineStatisticsTypes::CLIPPER_INVOCATIONS)
    .union(wgpu::PipelineStatisticsTypes::CLIPPER_PRIMITIVES_OUT)
    .union(wgpu::PipelineStatisticsTypes::FRAGMENT_SHADER_INVOCATIONS);

impl GpuCounts {
    pub fn new(device: &wgpu::Device, names: &'static [&'static str]) -> Self {
        let n = names.len() as u32;
        let set = device.create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("gpu counts"),
            ty: wgpu::QueryType::PipelineStatistics(COUNTED),
            count: n,
        });
        let size = n as u64 * 4 * 8;
        let resolve = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("gpu counts resolve"),
            size,
            usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let read = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("gpu counts read"),
            size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self { names, set, resolve, read, sums: vec![[0.0; 4]; names.len()], frames: 0 }
    }

    /// Start counting part `i`; every part must be begun and ended each frame.
    pub fn begin(&self, pass: &mut wgpu::RenderPass<'_>, i: usize) {
        pass.begin_pipeline_statistics_query(&self.set, i as u32);
    }

    pub fn end(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.end_pipeline_statistics_query();
    }

    /// Copy this frame's counts out; call last on the encoder.
    pub fn resolve(&self, enc: &mut wgpu::CommandEncoder) {
        enc.resolve_query_set(&self.set, 0..self.names.len() as u32, &self.resolve, 0);
        enc.copy_buffer_to_buffer(&self.resolve, 0, &self.read, 0, self.names.len() as u64 * 32);
    }

    /// After submitting: wait for the frame and add it up.
    pub fn collect(&mut self, device: &wgpu::Device) {
        let slice = self.read.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        let _ = device.poll(wgpu::PollType::Wait);
        let v: Vec<u64> = bytemuck::cast_slice(&slice.get_mapped_range()).to_vec();
        self.read.unmap();
        for (i, s) in self.sums.iter_mut().enumerate() {
            for k in 0..4 {
                s[k] += v[i * 4 + k] as f64;
            }
        }
        self.frames += 1;
    }

    /// Each part's average a frame over the run: vertex shader runs,
    /// triangles in, triangles drawn, fragment shader runs.
    pub fn run_averages(&self) -> Vec<(&'static str, [f64; 4])> {
        let f = self.frames.max(1) as f64;
        self.names.iter().zip(&self.sums).map(|(n, s)| (*n, s.map(|x| x / f))).collect()
    }
}
