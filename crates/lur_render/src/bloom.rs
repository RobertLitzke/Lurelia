//! Bloom: the bright parts of the scene glow softly into what is round them
//! (shaders/bloom.wgsl). It reads the resolved HDR picture and leaves its glow
//! in `out`, at half size, for the tone map to add.

use crate::gpu::{bgl_entry, pipeline, shader, tex_ty, uniform, PipeDesc, HDR};
use crate::shaders;
use crate::targets::texture;

/// How many copies the chain has, each half the size of the one above it.
const LEVELS: usize = 5;
/// The brightness, before exposure, that starts to glow, and how softly.
const FROM: f32 = 0.7;
const KNEE: f32 = 0.5;

struct Step {
    group: wgpu::BindGroup,
    /// The copy it draws into.
    into: usize,
    up: bool,
}

pub struct Bloom {
    bgl: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    p_down: wgpu::RenderPipeline,
    p_up: wgpu::RenderPipeline,
    levels: Vec<wgpu::TextureView>,
    steps: Vec<Step>,
    /// The brightness, before exposure, that starts to glow.
    from: f32,
}

impl Bloom {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, w: u32, h: u32, hdr: &wgpu::TextureView) -> Self {
        Self::from_brightness(device, queue, w, h, hdr, FROM)
    }

    /// A chain that glows from brightness `from` up instead of the usual.
    pub fn from_brightness(device: &wgpu::Device, queue: &wgpu::Queue, w: u32, h: u32, hdr: &wgpu::TextureView, from: f32) -> Self {
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("bloom"),
            entries: &[
                bgl_entry(0, tex_ty(wgpu::TextureViewDimension::D2, true)),
                bgl_entry(1, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
                bgl_entry(2, uniform(false)),
            ],
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("bloom"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("bloom"), bind_group_layouts: &[&bgl], push_constant_ranges: &[] });
        let module = shader(device, "bloom", shaders::bloom());
        let make = |label, fs, blend| {
            pipeline(
                device,
                PipeDesc {
                    label,
                    layout: &layout,
                    module: &module,
                    buffers: &[],
                    vs: "vs_bloom",
                    fs: Some(fs),
                    color: Some((HDR, blend)),
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    cull: None,
                    depth: None,
                    samples: 1,
                },
            )
        };
        let add = wgpu::BlendState {
            color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add },
            alpha: wgpu::BlendComponent::REPLACE,
        };
        let mut b = Self { bgl, sampler, p_down: make("bloom down", "fs_down", None), p_up: make("bloom up", "fs_up", Some(add)), levels: Vec::new(), steps: Vec::new(), from };
        b.resize(device, queue, w, h, hdr);
        b
    }

    /// Make the chain again for a picture `w` by `h`.
    pub fn resize(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, w: u32, h: u32, hdr: &wgpu::TextureView) {
        let sizes: Vec<(u32, u32)> = (1..=LEVELS as u32).map(|i| ((w >> i).max(1), (h >> i).max(1))).collect();
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
        self.levels = sizes.iter().map(|&(w, h)| texture(device, "bloom", w, h, HDR, 1, usage)).collect();
        let texel = |(w, h): (u32, u32)| [1.0 / w as f32, 1.0 / h as f32];
        let group = |read: &wgpu::TextureView, read_size, draw_size, from: f32| {
            let [rx, ry] = texel(read_size);
            let [dx, dy] = texel(draw_size);
            let buf = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("bloom pass"),
                size: 32,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            queue.write_buffer(&buf, 0, bytemuck::cast_slice(&[rx, ry, dx, dy, from, KNEE, 0.0, 0.0]));
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("bloom pass"),
                layout: &self.bgl,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(read) },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                    wgpu::BindGroupEntry { binding: 2, resource: buf.as_entire_binding() },
                ],
            })
        };
        let mut steps = vec![Step { group: group(hdr, (w, h), sizes[0], self.from), into: 0, up: false }];
        for i in 1..LEVELS {
            steps.push(Step { group: group(&self.levels[i - 1], sizes[i - 1], sizes[i], 0.0), into: i, up: false });
        }
        for i in (0..LEVELS - 1).rev() {
            steps.push(Step { group: group(&self.levels[i + 1], sizes[i + 1], sizes[i], 0.0), into: i, up: true });
        }
        self.steps = steps;
    }

    /// The glow, at half the picture's size.
    pub fn out(&self) -> &wgpu::TextureView {
        &self.levels[0]
    }

    pub fn sampler(&self) -> &wgpu::Sampler {
        &self.sampler
    }

    pub fn draw(&self, enc: &mut wgpu::CommandEncoder) {
        for s in &self.steps {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("bloom"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.levels[s.into],
                    resolve_target: None,
                    ops: wgpu::Operations {
                        // Going up, each copy is added into what going down left.
                        load: if s.up { wgpu::LoadOp::Load } else { wgpu::LoadOp::Clear(wgpu::Color::BLACK) },
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(if s.up { &self.p_up } else { &self.p_down });
            pass.set_bind_group(0, &s.group, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}
