//! The particle draws (pool in fx/, shader particles.wgsl). One storage
//! buffer rewritten each frame, the way plates.rs does it, and two instanced
//! draws over it: the solid particles, which write depth and go in with the
//! sign boards, and the soft ones, which blend and go in after the water.

use super::PipeDesc;
use lur_scene::particles::{Particle, ParticleList, ParticleSource, MAX_PARTICLES};

pub struct Particles {
    solid: wgpu::RenderPipeline,
    soft: wgpu::RenderPipeline,
    buf: wgpu::Buffer,
    bg: wgpu::BindGroup,
    /// This frame's, kept to save the allocation.
    list: ParticleList,
    solid_n: u32,
    n: u32,
}

impl Particles {
    pub fn new(device: &wgpu::Device, scene: [&wgpu::BindGroupLayout; 3], msaa: u32) -> Self {
        let buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("particles"),
            size: (MAX_PARTICLES * std::mem::size_of::<Particle>()) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("particles"),
            entries: &[super::bgl_entry(
                0,
                wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
            )],
        });
        let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("particles"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buf.as_entire_binding(),
            }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("particles"),
            bind_group_layouts: &[scene[0], scene[1], scene[2], &bgl],
            push_constant_ranges: &[],
        });
        let module = super::shader(device, "particles", super::shaders::particles());
        let ge = wgpu::CompareFunction::GreaterEqual;
        let nobias = wgpu::DepthBiasState::default();
        let make = |label, fs, write, blend| {
            super::pipeline(
                device,
                PipeDesc {
                    label,
                    layout: &layout,
                    module: &module,
                    buffers: &[],
                    vs: "vs_particle",
                    fs: Some(fs),
                    color: Some((lur_render::gpu::scene_format(), blend)),
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    cull: None,
                    depth: Some((write, ge, nobias)),
                    samples: msaa,
                },
            )
        };
        let solid = make("particles solid", "fs_particle_solid", true, None);
        let soft = make("particles soft", "fs_particle_soft", false, Some(wgpu::BlendState::ALPHA_BLENDING));
        Particles {
            solid,
            soft,
            buf,
            bg,
            list: ParticleList::default(),
            solid_n: 0,
            n: 0,
        }
    }

    /// Ask for this frame's and send them.
    pub fn upload(&mut self, queue: &wgpu::Queue, from: &dyn ParticleSource, eye: glam::Vec3) {
        from.fill(eye, &mut self.list);
        self.solid_n = self.list.solid;
        self.n = self.list.items.len() as u32;
        if self.n > 0 {
            queue.write_buffer(&self.buf, 0, bytemuck::cast_slice(&self.list.items));
        }
    }

    /// Chips and leaves: call where solid things are drawn.
    pub fn draw_solid(&self, pass: &mut wgpu::RenderPass) {
        if self.solid_n > 0 {
            pass.set_pipeline(&self.solid);
            pass.set_bind_group(3, &self.bg, &[]);
            pass.draw(0..6, 0..self.solid_n);
        }
    }

    /// Puffs and streaks: call after the water.
    pub fn draw_soft(&self, pass: &mut wgpu::RenderPass) {
        if self.n > self.solid_n {
            pass.set_pipeline(&self.soft);
            pass.set_bind_group(3, &self.bg, &[]);
            pass.draw(0..6, self.solid_n..self.n);
        }
    }
}
