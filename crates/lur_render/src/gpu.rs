//! The GPU device, and the short ways of making things on it.

use std::borrow::Cow;

/// The scene's colour and depth. Depth is reversed: 1 at the near plane and
/// 0 where nothing has been drawn.
pub const HDR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// The format the scene is drawn in: `HDR`, or with `LUR_SCENE_FORMAT=rg11b10`
/// the 32-bit float format, half the bytes a sample, to time what the
/// bandwidth costs under MSAA. That format has no alpha, so standing water
/// loses its reflections (post.wgsl `mirror`), and it needs an adapter that
/// can draw into it.
pub fn scene_format() -> wgpu::TextureFormat {
    if lur_base::knob::LUR_SCENE_FORMAT.is("rg11b10") {
        wgpu::TextureFormat::Rg11b10Ufloat
    } else {
        HDR
    }
}
pub const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// How shadow maps compare depth. Theirs is not reversed.
pub const DEPTH_LESS: wgpu::CompareFunction = wgpu::CompareFunction::LessEqual;

pub struct Gpu {
    /// Held so the instance outlives the adapter and surface made from it.
    #[allow(dead_code)]
    pub instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub multi_draw: bool,
    /// Timestamp queries are on (VOXEL_GPU_PROFILE=1; see prof.rs).
    pub timestamps: bool,
    /// Timestamps on the encoder are available, for the frame's GPU time on
    /// the stats panel (prof.rs `FrameTimer`). Asked for whenever the
    /// adapter has them; they cost nothing until written.
    pub frame_timer: bool,
    /// Pipeline statistics queries are on (VOXEL_GPU_STATS=1; see prof.rs
    /// `GpuCounts`): how many vertices and pixels each part shades.
    pub pipeline_stats: bool,
}

impl Gpu {
    pub fn instance(dx12: bool) -> wgpu::Instance {
        let backends = if dx12 { wgpu::Backends::DX12 } else { wgpu::Backends::VULKAN };
        // wgpu's default for a release build still checks every indirect
        // draw: each goes through a hash map and a hidden compute pass that
        // copies its arguments, once per render pass. Every argument here is
        // written by this renderer and only ever zeroed by the cull, so a
        // release build runs with no checks. WGPU_VALIDATION_INDIRECT_CALL=1
        // turns them back on for comparing.
        let flags = if cfg!(debug_assertions) { wgpu::InstanceFlags::debugging() } else { wgpu::InstanceFlags::empty() }.with_env();
        wgpu::Instance::new(&wgpu::InstanceDescriptor { backends, flags, ..Default::default() })
    }

    pub fn new(instance: wgpu::Instance, surface: Option<&wgpu::Surface<'_>>) -> Self {
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: surface,
        }))
        .expect("no suitable GPU adapter (Vulkan); try --dx12");
        let feats = adapter.features();
        let multi_draw = feats.contains(wgpu::Features::MULTI_DRAW_INDIRECT);
        let mut required = wgpu::Features::empty();
        if multi_draw {
            required |= wgpu::Features::MULTI_DRAW_INDIRECT;
        }
        // Without this the device validates sample counts against WebGPU's
        // guaranteed set, [1, 4], and antialiasing has no 2x step.
        if feats.contains(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES) {
            required |= wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES;
        }
        if scene_format() != HDR {
            required |= wgpu::Features::RG11B10UFLOAT_RENDERABLE;
        }
        let ts = wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS | wgpu::Features::TIMESTAMP_QUERY_INSIDE_PASSES;
        let timestamps = lur_base::knob::VOXEL_GPU_PROFILE.on() && feats.contains(ts);
        if timestamps {
            required |= ts;
        }
        let frame_ts = wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS;
        let frame_timer = feats.contains(frame_ts);
        if frame_timer {
            required |= frame_ts;
        }
        // Vulkan only: compiled pipelines kept on disk (`use_pipeline_cache`).
        if feats.contains(wgpu::Features::PIPELINE_CACHE) && !lur_base::knob::VOXEL_PIPELINE_CACHE.off() {
            required |= wgpu::Features::PIPELINE_CACHE;
        }
        let ps = wgpu::Features::PIPELINE_STATISTICS_QUERY;
        let pipeline_stats = lur_base::knob::VOXEL_GPU_STATS.on() && feats.contains(ps);
        if pipeline_stats {
            required |= ps;
        }
        let al = adapter.limits();
        let limits = wgpu::Limits {
            max_storage_buffer_binding_size: al.max_storage_buffer_binding_size.min(1 << 30),
            max_buffer_size: al.max_buffer_size.min(1 << 30),
            max_storage_buffers_per_shader_stage: al.max_storage_buffers_per_shader_stage.min(16),
            // One block texture layer per library material face (plus the
            // built-ins); the library grows past the default 256.
            max_texture_array_layers: al.max_texture_array_layers.clamp(256, 2048),
            ..wgpu::Limits::default()
        };
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("device"),
            required_features: required,
            required_limits: limits,
            memory_hints: wgpu::MemoryHints::Performance,
            trace: wgpu::Trace::Off,
        }))
        .expect("failed to create device");
        // A lost device (a driver reset, a GPU hang) otherwise shows up only as
        // a panic in whatever call touched it next, with no reason given.
        device.set_device_lost_callback(|reason, msg| eprintln!("gpu device lost: {reason:?}: {msg}"));
        Self {
            instance,
            adapter,
            device,
            queue,
            multi_draw,
            timestamps,
            frame_timer,
            pipeline_stats,
        }
    }

    pub fn describe(&self) -> String {
        let i = self.adapter.get_info();
        format!("{} ({:?})", i.name, i.backend)
    }

    /// Keep this device's compiled pipelines in a file under `dir`, and make
    /// its pipelines from what the file holds. The graphics driver keeps
    /// its own cache, but per program: a build in a new folder, or a copy
    /// under another name, compiled every pipeline again, 5 to 6 s on an RTX
    /// 3060 against 60 ms from a cache. Vulkan only; on DX12 (no
    /// `PIPELINE_CACHE` feature), with `VOXEL_PIPELINE_CACHE=0`, or with no
    /// file yet, pipelines are made as before. The file is named for the
    /// adapter (`wgpu::util::pipeline_cache_key`), and wgpu checks the
    /// header it wrote against the adapter and its driver, so a file from
    /// another card or an older driver is not used and is replaced by
    /// `save_pipeline_cache`.
    pub fn use_pipeline_cache(&self, dir: &std::path::Path) {
        if !self.device.features().contains(wgpu::Features::PIPELINE_CACHE) {
            return;
        }
        let Some(name) = wgpu::util::pipeline_cache_key(&self.adapter.get_info()) else { return };
        let mut slot = PIPELINES.lock().unwrap_or_else(|e| e.into_inner());
        if slot.as_ref().is_some_and(|c| c.device == self.device) {
            return;
        }
        let path = dir.join(name);
        let file = std::fs::read(&path).ok();
        // The file gains a few MB for every set of shaders it has seen and
        // drops none, so one that has grown past the limit starts again.
        let data = file.as_deref().and_then(cache_payload).filter(|d| d.len() <= PIPELINE_FILE_MAX);
        // SAFETY: `data` is what `get_data` returned and `save_pipeline_cache`
        // wrote, whole (`cache_payload` checks its hash), which is what
        // wgpu asks for; `fallback` starts an empty cache where wgpu finds
        // the data is not for this adapter and driver.
        let cache = unsafe {
            self.device.create_pipeline_cache(&wgpu::PipelineCacheDescriptor {
                label: Some("pipelines"),
                data,
                fallback: true,
            })
        };
        *slot = Some(PipelineFile { device: self.device.clone(), cache, path, on_disk: data.map(fnv) });
    }

    /// Write the pipeline cache back to its file if making pipelines has
    /// changed it: after the first run, a shader edit or a driver update.
    pub fn save_pipeline_cache(&self) {
        let mut slot = PIPELINES.lock().unwrap_or_else(|e| e.into_inner());
        let Some(c) = slot.as_mut().filter(|c| c.device == self.device) else { return };
        let Some(data) = c.cache.get_data() else { return };
        let hash = fnv(&data);
        if c.on_disk == Some(hash) {
            return;
        }
        // Beside the file and then moved over it, so a run that stops
        // halfway, or two runs at once, leave a whole file.
        let tmp = c.path.with_extension(format!("{}.tmp", std::process::id()));
        let written = c.path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::write(&tmp, cache_file(&data))).and_then(|_| std::fs::rename(&tmp, &c.path));
        match written {
            Ok(()) => c.on_disk = Some(hash),
            Err(e) => {
                let _ = std::fs::remove_file(&tmp);
                eprintln!("pipeline cache: {}: {e}", c.path.display());
            }
        }
    }

    /// The most samples a scene can have, up to `want` (1, 2 or 4).
    pub fn samples(&self, want: u32) -> u32 {
        // 2 samples need the adapter's own format features (see `new`);
        // where they are missing the choice falls back to the next lower count.
        let flags = self.adapter.get_texture_format_features(scene_format()).flags;
        let fine = |n: u32| n == 1 || (flags.sample_count_supported(n) && (n == 4 || self.device.features().contains(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES)));
        [4, 2, 1].into_iter().find(|n| *n <= want.clamp(1, 4) && fine(*n)).unwrap_or(1)
    }
}

/// A device's pipeline cache and the file it is kept in
/// (`Gpu::use_pipeline_cache`).
struct PipelineFile {
    device: wgpu::Device,
    cache: wgpu::PipelineCache,
    path: std::path::PathBuf,
    /// The hash of the data the file holds, if it holds any that was read.
    on_disk: Option<u64>,
}

static PIPELINES: std::sync::Mutex<Option<PipelineFile>> = std::sync::Mutex::new(None);

/// The cache to make `device`'s pipelines with, if it has one.
pub fn pipeline_cache(device: &wgpu::Device) -> Option<wgpu::PipelineCache> {
    PIPELINES.lock().unwrap_or_else(|e| e.into_inner()).as_ref().filter(|c| c.device == *device).map(|c| c.cache.clone())
}

/// The most pipeline data read back from the file: about fifteen sets of
/// this renderer's shaders at 4 MB a set.
const PIPELINE_FILE_MAX: usize = 64 << 20;

/// A pipeline cache file starts with this and a hash of the rest.
const CACHE_MAGIC: &[u8; 8] = b"LURPIPE1";

/// FNV-1a, 64 bits.
fn fnv(data: &[u8]) -> u64 {
    data.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ *b as u64).wrapping_mul(0x0000_0100_0000_01b3))
}

/// `data` as a pipeline cache file.
fn cache_file(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(16 + data.len());
    out.extend_from_slice(CACHE_MAGIC);
    out.extend_from_slice(&fnv(data).to_le_bytes());
    out.extend_from_slice(data);
    out
}

/// The data in a pipeline cache file, or None for a file that is not one
/// or is not whole.
fn cache_payload(file: &[u8]) -> Option<&[u8]> {
    let data = file.get(16..)?;
    (&file[..8] == CACHE_MAGIC && file[8..16] == fnv(data).to_le_bytes() && !data.is_empty()).then_some(data)
}

/// Nanoseconds spent making shader modules and pipelines so far, for the
/// line VOXEL_TIMING prints when a renderer is made (`build_ms`).
static SHADER_NS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static PIPELINE_NS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn timed<T>(into: &std::sync::atomic::AtomicU64, f: impl FnOnce() -> T) -> T {
    let t = std::time::Instant::now();
    let v = f();
    into.fetch_add(t.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
    v
}

/// Count the time since `t` as spent making pipelines (`build_ms`), for the
/// ones not made by `pipeline`.
pub fn pipelines_since(t: std::time::Instant) {
    PIPELINE_NS.fetch_add(t.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
}

/// Milliseconds this process has spent making shader modules and pipelines.
pub fn build_ms() -> (f32, f32) {
    let ms = |a: &std::sync::atomic::AtomicU64| a.load(std::sync::atomic::Ordering::Relaxed) as f32 * 1e-6;
    (ms(&SHADER_NS), ms(&PIPELINE_NS))
}

pub fn shader(device: &wgpu::Device, label: &str, code: String) -> wgpu::ShaderModule {
    timed(&SHADER_NS, || {
        device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(label),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(code)),
        })
    })
}

pub fn bgl_entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
        ty,
        count: None,
    }
}

pub fn storage_ro() -> wgpu::BindingType {
    wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Storage { read_only: true },
        has_dynamic_offset: false,
        min_binding_size: None,
    }
}

pub fn uniform(dynamic: bool) -> wgpu::BindingType {
    wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Uniform,
        has_dynamic_offset: dynamic,
        min_binding_size: None,
    }
}

pub fn tex_ty(dim: wgpu::TextureViewDimension, filterable: bool) -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable },
        view_dimension: dim,
        multisampled: false,
    }
}

pub struct PipeDesc<'a> {
    pub label: &'a str,
    pub layout: &'a wgpu::PipelineLayout,
    pub module: &'a wgpu::ShaderModule,
    /// The vertex buffers, if it reads any.
    pub buffers: &'a [wgpu::VertexBufferLayout<'a>],
    pub vs: &'a str,
    pub fs: Option<&'a str>,
    pub color: Option<(wgpu::TextureFormat, Option<wgpu::BlendState>)>,
    pub topology: wgpu::PrimitiveTopology,
    pub cull: Option<wgpu::Face>,
    pub depth: Option<(bool, wgpu::CompareFunction, wgpu::DepthBiasState)>,
    pub samples: u32,
}

pub fn pipeline(device: &wgpu::Device, d: PipeDesc) -> wgpu::RenderPipeline {
    let targets = [d.color.map(|(format, blend)| wgpu::ColorTargetState {
        format,
        blend,
        write_mask: wgpu::ColorWrites::ALL,
    })];
    let t = std::time::Instant::now();
    let cache = pipeline_cache(device);
    let made = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(d.label),
        layout: Some(d.layout),
        vertex: wgpu::VertexState {
            module: d.module,
            entry_point: Some(d.vs),
            compilation_options: Default::default(),
            buffers: d.buffers,
        },
        primitive: wgpu::PrimitiveState {
            topology: d.topology,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: d.cull,
            unclipped_depth: false,
            polygon_mode: wgpu::PolygonMode::Fill,
            conservative: false,
        },
        depth_stencil: d.depth.map(|(write, compare, bias)| wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: write,
            depth_compare: compare,
            stencil: Default::default(),
            bias,
        }),
        multisample: wgpu::MultisampleState {
            count: d.samples,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        fragment: d.fs.map(|fs| wgpu::FragmentState {
            module: d.module,
            entry_point: Some(fs),
            compilation_options: Default::default(),
            targets: if d.color.is_some() { &targets } else { &[] },
        }),
        multiview: None,
        cache: cache.as_ref(),
    });
    pipelines_since(t);
    made
}

/// Read back a texture (RGBA8) for screenshots.
pub fn read_texture(gpu: &Gpu, tex: &wgpu::Texture, w: u32, h: u32) -> Vec<u8> {
    let row = (w * 4).div_ceil(256) * 256;
    let buf = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("readback"),
        size: (row * h) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = gpu.device.create_command_encoder(&Default::default());
    enc.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: Some(h),
            },
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    gpu.queue.submit(Some(enc.finish()));
    let slice = buf.slice(..);
    slice.map_async(wgpu::MapMode::Read, |r| r.expect("map failed"));
    gpu.device.poll(wgpu::PollType::Wait).expect("poll failed");
    let data = slice.get_mapped_range();
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        let s = (y * row) as usize;
        out.extend_from_slice(&data[s..s + (w * 4) as usize]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pipeline cache file gives its data back, and a file that was cut
    /// short, changed or is something else gives none, so none of it
    /// reaches the driver.
    #[test]
    fn a_pipeline_cache_file_is_read_whole_or_not_at_all() {
        let data: Vec<u8> = (0..5000u32).map(|i| (i * 7) as u8).collect();
        let file = cache_file(&data);
        assert_eq!(cache_payload(&file), Some(&data[..]));
        assert_eq!(cache_payload(&file[..file.len() - 1]), None);
        let mut bad = file.clone();
        bad[2000] ^= 1;
        assert_eq!(cache_payload(&bad), None);
        assert_eq!(cache_payload(&data), None);
        assert_eq!(cache_payload(b"LURPIPE1"), None);
        assert_eq!(cache_payload(&cache_file(&[])), None);
        assert_eq!(cache_payload(&[]), None);
    }
}
