//! Everything in this crate put together in a plain way: meshes under one
//! sun and a sky, tone mapped, with a HUD over them. A game that needs more
//! can add its own features, or put the parts together itself.

use crate::bloom::Bloom;
use crate::frame::Frame;
use crate::gpu::{bgl_entry, pipeline, shader, storage_ro, tex_ty, uniform, Gpu, PipeDesc};
use crate::hud::HudPass;
use crate::mesh::{Lighting, MeshStats, Meshes};
use crate::particles::Particles;
use crate::pass::{draw_main, draw_shadows, full_screen, Feature, Step};
use crate::prof::GpuProf;
use crate::shaders;
use crate::shadow::{ShadowMaps, ShadowView};
use crate::targets::SceneTargets;
use bytemuck::Zeroable;
use glam::Vec3;
use lur_scene::lamps::Lamp;
use lur_scene::{Air, Camera, Sun};
use lur_ui::hud::Hud;
use std::time::Instant;

/// What to draw a frame from.
pub struct SceneView<'a> {
    pub camera: &'a Camera,
    pub sun: &'a Sun,
    pub air: &'a Air,
    /// Seconds, for anything that moves by itself.
    pub time: f32,
    pub shadows: bool,
    /// Goes up whenever something that doesn't move by itself is added, moved
    /// or taken away (see `Meshes::still`).
    pub changes: u64,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct SceneStats {
    /// Getting the frame ready and handing it to the GPU.
    pub cpu_ms: f32,
    /// The part of that spent on `Meshes::prepare`.
    pub prepare_ms: f32,
    pub meshes: MeshStats,
}

struct Sky {
    pipeline: wgpu::RenderPipeline,
}

impl Feature for Sky {
    fn draw(&self, step: Step, pass: &mut wgpu::RenderPass<'_>) {
        if step == Step::Sky {
            pass.set_pipeline(&self.pipeline);
            pass.draw(0..3, 0..1);
        }
    }
}

/// The most lamps a frame of the plain renderer lights with. Every pixel
/// looks at each, so a game merges small near ones (a volley's flashes).
pub const MAX_LAMPS: usize = 64;

pub struct SceneRenderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    width: u32,
    height: u32,
    samples: u32,
    /// The layouts and groups a feature of the game's own draws with.
    pub frame_bgl: wgpu::BindGroupLayout,
    pub shadows: ShadowMaps,
    pub meshes: Meshes,
    /// Smoke, flashes and flying dirt: hand it the frame's list.
    pub particles: Particles,
    pub hud: HudPass,
    /// How many screen pixels wide each pixel of the picture is. The HUD
    /// stays sharp.
    pub pixel: u32,
    frame_buf: wgpu::Buffer,
    frame_bg: wgpu::BindGroup,
    lamp_buf: wgpu::Buffer,
    /// How many lamps this frame has (`set_lamps`).
    lamp_n: u32,
    targets: SceneTargets,
    bloom: Bloom,
    sky: Sky,
    tone_bgl: wgpu::BindGroupLayout,
    tone_buf: wgpu::Buffer,
    tone_bg: wgpu::BindGroup,
    p_tone: wgpu::RenderPipeline,
    prof: Option<GpuProf>,
}

impl SceneRenderer {
    /// `out` must be an sRGB format. `want_samples` is 1, 2 or 4.
    pub fn new(gpu: &Gpu, out: wgpu::TextureFormat, width: u32, height: u32, want_samples: u32) -> Self {
        let (device, queue) = (&gpu.device, &gpu.queue);
        let samples = gpu.samples(want_samples);
        let buffer = |label, size| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let frame_buf = buffer("frame", std::mem::size_of::<Frame>() as u64);
        let frame_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("frame"),
            entries: &[bgl_entry(0, uniform(false)), bgl_entry(1, storage_ro())],
        });
        let lamp_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("lamps"),
            size: (MAX_LAMPS * std::mem::size_of::<Lamp>()) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let frame_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("frame"),
            layout: &frame_bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: frame_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: lamp_buf.as_entire_binding() },
            ],
        });
        let shadows = ShadowMaps::new(device, queue);
        let meshes = Meshes::new(device, queue, &frame_bgl, &shadows, Lighting::plain(), samples);
        let particles = Particles::new(device, queue, &frame_bgl, &shadows, samples);
        let tone_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("tone map"),
            entries: &[
                bgl_entry(0, tex_ty(wgpu::TextureViewDimension::D2, false)),
                bgl_entry(1, uniform(false)),
                bgl_entry(2, tex_ty(wgpu::TextureViewDimension::D2, true)),
                bgl_entry(3, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
            ],
        });
        let layout = |groups: &[&wgpu::BindGroupLayout]| {
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: groups, push_constant_ranges: &[] })
        };
        let whole = |label, layout: &wgpu::PipelineLayout, code, vs, fs, format, depth, samples| {
            pipeline(
                device,
                PipeDesc {
                    label,
                    layout,
                    module: &shader(device, label, code),
                    buffers: &[],
                    vs,
                    fs: Some(fs),
                    color: Some((format, None)),
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    cull: None,
                    depth,
                    samples,
                },
            )
        };
        let behind = Some((false, wgpu::CompareFunction::GreaterEqual, Default::default()));
        let sky = Sky { pipeline: whole("sky", &layout(&[&frame_bgl, &shadows.lit_bgl]), shaders::sky(), "vs_sky", "fs_sky", crate::gpu::scene_format(), behind, samples) };
        let p_tone = whole("tone map", &layout(&[&tone_bgl]), shaders::tonemap(), "vs_tonemap", "fs_tonemap", out, None, 1);
        let tone_buf = buffer("tone map", 16);
        let targets = SceneTargets::new(device, width, height, samples);
        let bloom = Bloom::new(device, queue, width, height, &targets.hdr);
        let tone_bg = tone_group(device, &tone_bgl, &targets, &bloom, &tone_buf);
        Self {
            device: device.clone(),
            queue: queue.clone(),
            width,
            height,
            samples,
            frame_bgl,
            shadows,
            meshes,
            particles,
            hud: HudPass::new(device, queue, out),
            pixel: 1,
            frame_buf,
            frame_bg,
            lamp_buf,
            lamp_n: 0,
            targets,
            bloom,
            sky,
            tone_bgl,
            tone_buf,
            tone_bg,
            p_tone,
            prof: gpu.timestamps.then(|| GpuProf::new(device, queue, &["start", "shadows", "main", "post"])),
        }
    }

    /// The lamps lighting the next frame, nearest first: the frame after it
    /// has none unless they are given again. Past `MAX_LAMPS` are left out.
    pub fn set_lamps(&mut self, lamps: &[Lamp]) {
        let lamps = &lamps[..lamps.len().min(MAX_LAMPS)];
        self.lamp_n = lamps.len() as u32;
        if !lamps.is_empty() {
            self.queue.write_buffer(&self.lamp_buf, 0, bytemuck::cast_slice(lamps));
        }
    }

    pub fn samples(&self) -> u32 {
        self.samples
    }

    pub fn aspect(&self) -> f32 {
        self.width as f32 / self.height.max(1) as f32
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        if w == 0 || h == 0 || (w == self.width && h == self.height) {
            return;
        }
        (self.width, self.height) = (w, h);
        self.targets = SceneTargets::new(&self.device, w, h, self.samples);
        self.bloom.resize(&self.device, &self.queue, w, h, &self.targets.hdr);
        self.tone_bg = tone_group(&self.device, &self.tone_bgl, &self.targets, &self.bloom, &self.tone_buf);
    }

    /// Draw the copies given to `meshes` since the last frame, then any
    /// features of the game's own, then the HUD.
    pub fn render(&mut self, v: &SceneView, extra: &[&dyn Feature], hud: &Hud, target: &wgpu::TextureView) -> SceneStats {
        let t0 = Instant::now();
        let cam = v.camera;
        let view_proj = cam.view_proj(self.aspect());
        let jobs = self.shadows.plan(&ShadowView {
            focus: cam.focus,
            sun: v.sun.dir,
            axis: Vec3::Y,
            changes: v.changes,
            soft: 1.0,
            on: v.shadows,
        });
        let t1 = Instant::now();
        self.meshes.prepare(view_proj, v.sun.dir, &jobs);
        let prepare_ms = t1.elapsed().as_secs_f32() * 1000.0;

        let rgb = |c: Vec3, w: f32| c.extend(w).to_array();
        let mut f = Frame::zeroed();
        f.set_camera(view_proj, cam.eye, cam.fwd, cam.focus, cam.orthographic(), v.time);
        f.set_screen(self.width, self.height);
        f.sun_dir = rgb(v.sun.dir, 0.0);
        f.sun_color = rgb(v.sun.color, v.sun.intensity);
        f.sky_zenith = rgb(v.air.zenith, v.air.clouds);
        f.sky_horizon = rgb(v.air.horizon, v.air.haze);
        f.sky_ambient = rgb(v.air.ambient, 0.0);
        f.ground_color = rgb(v.air.ground, self.lamp_n as f32);
        self.lamp_n = 0;
        f.fog = [v.air.fog, 0.0, 0.0, 0.0];
        self.shadows.fill(&mut f);
        self.queue.write_buffer(&self.frame_buf, 0, bytemuck::bytes_of(&f));
        self.queue.write_buffer(&self.tone_buf, 0, bytemuck::cast_slice(&[v.air.exposure, self.pixel as f32, v.air.bloom, v.air.grade]));
        let n_hud = self.hud.upload(hud, self.width, self.height);

        let mut features: Vec<&dyn Feature> = vec![&self.meshes, &self.sky, &self.particles];
        features.extend(extra);
        let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("frame") });
        let mark = |enc: &mut wgpu::CommandEncoder, point| {
            if let Some(p) = &self.prof {
                p.at_encoder(enc, point);
            }
        };
        mark(&mut enc, 0);
        draw_shadows(&mut enc, &self.shadows, &jobs, &self.frame_bg, &features);
        mark(&mut enc, 1);
        draw_main(&mut enc, &self.targets, &self.shadows, &self.frame_bg, &features);
        mark(&mut enc, 2);
        if v.air.bloom > 0.0 {
            self.bloom.draw(&mut enc);
        }
        {
            let mut pass = full_screen(&mut enc, "post", target);
            pass.set_pipeline(&self.p_tone);
            pass.set_bind_group(0, &self.tone_bg, &[]);
            pass.draw(0..3, 0..1);
            self.hud.draw(&mut pass, n_hud);
        }
        mark(&mut enc, 3);
        if let Some(p) = &self.prof {
            p.resolve(&mut enc);
        }
        self.queue.submit(Some(enc.finish()));
        if let Some(p) = &mut self.prof {
            p.collect(&self.device);
        }
        SceneStats { cpu_ms: t0.elapsed().as_secs_f32() * 1000.0, prepare_ms, meshes: self.meshes.stats }
    }
}

fn tone_group(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, targets: &SceneTargets, bloom: &Bloom, buf: &wgpu::Buffer) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("tone map"),
        layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&targets.hdr) },
            wgpu::BindGroupEntry { binding: 1, resource: buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(bloom.out()) },
            wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(bloom.sampler()) },
        ],
    })
}
