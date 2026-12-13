//! Particles (lur_scene::particles, shaders/particles.wgsl): smoke, flashes,
//! flying dirt. The game makes the frame's list, solid ones first and soft
//! ones far to near, and hands it over with `set`. One storage buffer
//! rewritten each frame and two instanced draws over it.

use crate::gpu::{bgl_entry, pipeline, shader, storage_ro, PipeDesc};
use crate::pass::{Feature, Step};
use crate::shaders;
use crate::shadow::ShadowMaps;
use lur_scene::particles::{Particle, ParticleList, MAX_PARTICLES};

pub struct Particles {
    queue: wgpu::Queue,
    solid: wgpu::RenderPipeline,
    soft: wgpu::RenderPipeline,
    buf: wgpu::Buffer,
    bg: wgpu::BindGroup,
    solid_n: u32,
    n: u32,
}

impl Particles {
    /// `frame` is the layout of group 0, whose buffer starts with a `Frame`.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, frame: &wgpu::BindGroupLayout, maps: &ShadowMaps, samples: u32) -> Self {
        let buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("particles"),
            size: (MAX_PARTICLES * std::mem::size_of::<Particle>()) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("particles"), entries: &[bgl_entry(0, storage_ro())] });
        let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("particles"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: buf.as_entire_binding() }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("particles"),
            bind_group_layouts: &[frame, &maps.lit_bgl, &bgl],
            push_constant_ranges: &[],
        });
        let module = shader(device, "particles", shaders::particles());
        let make = |label, fs, write, blend| {
            pipeline(
                device,
                PipeDesc {
                    label,
                    layout: &layout,
                    module: &module,
                    buffers: &[],
                    vs: "vs_particle",
                    fs: Some(fs),
                    color: Some((crate::gpu::scene_format(), blend)),
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    cull: None,
                    depth: Some((write, wgpu::CompareFunction::GreaterEqual, Default::default())),
                    samples,
                },
            )
        };
        Self {
            queue: queue.clone(),
            solid: make("particles solid", "fs_particle_solid", true, None),
            soft: make("particles soft", "fs_particle_soft", false, Some(wgpu::BlendState::ALPHA_BLENDING)),
            buf,
            bg,
            solid_n: 0,
            n: 0,
        }
    }

    /// This frame's particles. Any past `MAX_PARTICLES` are left out.
    pub fn set(&mut self, list: &ParticleList) {
        let items = &list.items[..list.items.len().min(MAX_PARTICLES)];
        self.n = items.len() as u32;
        self.solid_n = list.solid.min(self.n);
        if self.n > 0 {
            self.queue.write_buffer(&self.buf, 0, bytemuck::cast_slice(items));
        }
    }
}

impl Feature for Particles {
    fn draw(&self, step: Step, pass: &mut wgpu::RenderPass<'_>) {
        let (pipeline, range) = match step {
            Step::Solid => (&self.solid, 0..self.solid_n),
            Step::Transparent => (&self.soft, self.solid_n..self.n),
            _ => return,
        };
        if !range.is_empty() {
            pass.set_pipeline(pipeline);
            pass.set_bind_group(2, &self.bg, &[]);
            pass.draw(0..6, range);
        }
    }
}
