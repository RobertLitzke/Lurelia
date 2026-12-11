//! GPU time per part of the frame, from timestamp queries. Off unless
//! `VOXEL_GPU_PROFILE=1` is set (and the adapter supports timestamps inside
//! passes); then every 60 frames it prints the average milliseconds of each
//! part to stderr as a `GPUPROF` line. Reading the queries back stalls the
//! CPU on the GPU every frame, so frame rates while profiling mean nothing;
//! the per-part times are what to read.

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
