//! The GPU device, and the short ways of making things on it.

use std::borrow::Cow;

/// The scene's colour and depth. Depth is reversed: 1 at the near plane and
/// 0 where nothing has been drawn.
pub const HDR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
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
        let ts = wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS | wgpu::Features::TIMESTAMP_QUERY_INSIDE_PASSES;
        let timestamps = std::env::var("VOXEL_GPU_PROFILE").is_ok_and(|v| v != "0") && feats.contains(ts);
        if timestamps {
            required |= ts;
        }
        let ps = wgpu::Features::PIPELINE_STATISTICS_QUERY;
        let pipeline_stats = std::env::var("VOXEL_GPU_STATS").is_ok_and(|v| v != "0") && feats.contains(ps);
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
            pipeline_stats,
        }
    }

    pub fn describe(&self) -> String {
        let i = self.adapter.get_info();
        format!("{} ({:?})", i.name, i.backend)
    }

    /// The most samples a scene can have, up to `want` (1, 2 or 4).
    pub fn samples(&self, want: u32) -> u32 {
        // 2 samples need the adapter's own format features (see `new`);
        // where they are missing the choice falls back to the next lower count.
        let flags = self.adapter.get_texture_format_features(HDR).flags;
        let fine = |n: u32| n == 1 || (flags.sample_count_supported(n) && (n == 4 || self.device.features().contains(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES)));
        [4, 2, 1].into_iter().find(|n| *n <= want.clamp(1, 4) && fine(*n)).unwrap_or(1)
    }
}

pub fn shader(device: &wgpu::Device, label: &str, code: String) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(Cow::Owned(code)),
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
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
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
        cache: None,
    })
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
