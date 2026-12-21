//! The eye's adaptation: each frame the log of the scene's mean brightness
//! (shaders/adapt.wgsl) is eased toward from what the eye was adapted to,
//! fast when the view brightens and slowly when it darkens, into one pixel.
//! That pixel is copied into the grade's spare slot (`gd.f.w`) before the
//! post pass, which opens the exposure up by how dark the eye has got used
//! to, never past the cap the grade's `f.z` sets (render/mod.rs
//! `upload_grade`). Walking into a cave the view comes up over a few
//! seconds; walking out, the day is blown out for a moment.
//!
//! Outside, by day, the cap is 1 and nothing changes: the grades are tuned
//! for daylight and stay as they are.

use lur_render::gpu::{bgl_entry, pipeline, shader, tex_ty, uniform, PipeDesc};

/// Seconds to get most of the way (1 - 1/e) to a brighter view, and to a
/// darker one: eyes close down faster than they open up.
const TO_BRIGHT_S: f32 = 0.5;
const TO_DARK_S: f32 = 2.2;
/// A camera that moves further than this in one frame has jumped (a new
/// world, a teleport, a headless run starting), and the eye takes the new
/// view at once.
const JUMP_M: f32 = 12.0;
/// Where the grade's uniform keeps the adapted value (`gd.f.w`), in bytes.
pub const GRADE_SLOT: u64 = 23 * 4;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;

pub struct Adapt {
    bgl: wgpu::BindGroupLayout,
    pipe: wgpu::RenderPipeline,
    buf: wgpu::Buffer,
    /// The two pixels, drawn into in turn: each frame reads the other.
    tex: [wgpu::Texture; 2],
    views: [wgpu::TextureView; 2],
    /// Bind group `i` reads pixel `i` and is drawn into pixel `1 - i`.
    groups: Vec<wgpu::BindGroup>,
    /// The pixel last drawn into.
    at: usize,
    /// The camera and the clock at the last frame, None before the first.
    last: Option<(glam::Vec3, f32)>,
}

impl Adapt {
    pub fn new(device: &wgpu::Device, hdr: &wgpu::TextureView) -> Self {
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("adapt"),
            entries: &[
                bgl_entry(0, tex_ty(wgpu::TextureViewDimension::D2, false)),
                bgl_entry(1, tex_ty(wgpu::TextureViewDimension::D2, false)),
                bgl_entry(2, uniform(false)),
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("adapt"), bind_group_layouts: &[&bgl], push_constant_ranges: &[] });
        let module = shader(device, "adapt", super::shaders::adapt());
        let pipe = pipeline(
            device,
            PipeDesc {
                label: "adapt",
                layout: &layout,
                module: &module,
                buffers: &[],
                vs: "vs_adapt",
                fs: Some("fs_adapt"),
                color: Some((FORMAT, None)),
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull: None,
                depth: None,
                samples: 1,
            },
        );
        let buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("adapt"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let make = |label| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            })
        };
        let tex = [make("adapt a"), make("adapt b")];
        let views = [tex[0].create_view(&Default::default()), tex[1].create_view(&Default::default())];
        let mut a = Adapt { bgl, pipe, buf, tex, views, groups: Vec::new(), at: 0, last: None };
        a.bind(device, hdr);
        a
    }

    /// Read the scene from `hdr`: at the start and whenever the targets are
    /// made again (a resize, a change of MSAA).
    pub fn bind(&mut self, device: &wgpu::Device, hdr: &wgpu::TextureView) {
        self.groups = (0..2)
            .map(|i| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("adapt"),
                    layout: &self.bgl,
                    entries: &[
                        wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(hdr) },
                        wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&self.views[i]) },
                        wgpu::BindGroupEntry { binding: 2, resource: self.buf.as_entire_binding() },
                    ],
                })
            })
            .collect();
    }

    /// Measure this frame (the scene drawn into `hdr`), ease toward it, and
    /// copy the result into the grade's uniform `grade` for the post pass.
    /// `cam` is where the camera is and `time` the frame's clock, seconds.
    pub fn draw(&mut self, queue: &wgpu::Queue, enc: &mut wgpu::CommandEncoder, grade: &wgpu::Buffer, cam: glam::Vec3, time: f32) {
        let (reset, dt) = match self.last {
            None => (true, 0.0),
            Some((p, t)) => ((cam - p).length() > JUMP_M, (time - t).clamp(0.0, 0.25)),
        };
        self.last = Some((cam, time));
        let share = |s: f32| 1.0 - (-dt / s).exp();
        queue.write_buffer(&self.buf, 0, bytemuck::cast_slice(&[share(TO_BRIGHT_S), share(TO_DARK_S), if reset { 1.0 } else { 0.0 }, 0.0f32]));
        let from = self.at;
        let into = 1 - from;
        {
            let mut pass = lur_render::pass::full_screen(enc, "adapt", &self.views[into]);
            pass.set_pipeline(&self.pipe);
            pass.set_bind_group(0, &self.groups[from], &[]);
            pass.draw(0..3, 0..1);
        }
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo { texture: &self.tex[into], mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            wgpu::TexelCopyBufferInfo { buffer: grade, layout: wgpu::TexelCopyBufferLayout { offset: GRADE_SLOT, bytes_per_row: None, rows_per_image: None } },
            wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
        );
        self.at = into;
    }
}
