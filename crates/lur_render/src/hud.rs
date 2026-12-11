//! Draws a `Hud`: text, shapes, the logo, and up to three pictures.

use crate::gpu::{bgl_entry, pipeline, shader, storage_ro, tex_ty, uniform, PipeDesc};
use crate::pass::{full_screen, over_screen};
use crate::shaders;
use lur_ui::font;
use lur_ui::hud::{self, Hud, HudInst};
use wgpu::util::DeviceExt;
use wgpu::TextureViewDimension as Dim;

/// The most things a HUD can draw. Any past it are left out.
pub const MAX_HUD: u32 = 16384;

pub struct HudPass {
    device: wgpu::Device,
    queue: wgpu::Queue,
    /// The font atlas and its sampler, for a game that draws text in its scene.
    pub atlas: wgpu::TextureView,
    pub atlas_samp: wgpu::Sampler,
    items: wgpu::Buffer,
    screen: wgpu::Buffer,
    map_tex: wgpu::Texture,
    backdrop_tex: [wgpu::Texture; 2],
    thumb_tex: wgpu::Texture,
    group: wgpu::BindGroup,
    pipeline: wgpu::RenderPipeline,
}

impl HudPass {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, out: wgpu::TextureFormat) -> Self {
        let buf = |label, size, usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let hud_buf = buf("hud", MAX_HUD as u64 * std::mem::size_of::<HudInst>() as u64, wgpu::BufferUsages::STORAGE);
        let hud_screen_buf = buf("hud screen", 16, wgpu::BufferUsages::UNIFORM);
        // HUD type: the distance-field font atlas and the logo, both with mips.
        let (atlas_px, aw, ah, alevels) = font::atlas_mips();
        let atlas = device.create_texture_with_data(
            queue,
            &wgpu::TextureDescriptor {
                label: Some("font"),
                size: wgpu::Extent3d {
                    width: aw,
                    height: ah,
                    depth_or_array_layers: 1,
                },
                mip_level_count: alevels,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::R8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            &atlas_px,
        );
        let atlas_view = atlas.create_view(&Default::default());
        let (logo_px, lw, lh, llevels) = font::logo_mips();
        let logo_tex = device.create_texture_with_data(
            queue,
            &wgpu::TextureDescriptor {
                label: Some("logo"),
                size: wgpu::Extent3d {
                    width: lw,
                    height: lh,
                    depth_or_array_layers: 1,
                },
                mip_level_count: llevels,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                // Premultiplied sRGB values; hud.wgsl converts after filtering.
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            &logo_px,
        );
        let logo_view = logo_tex.create_view(&Default::default());
        let mip_samp = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("hud mips"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        // The scrapbook page, drawn on the CPU and shown by the HUD as one quad.
        let map_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("page"),
            size: wgpu::Extent3d {
                width: hud::IMAGE_PX as u32,
                height: hud::IMAGE_PX as u32,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let map_view = map_tex.create_view(&Default::default());
        // Two full-screen pictures for the menus (a fading-out and a fading-in
        // screenshot), drawn by the HUD with a linear sampler.
        let backdrop = || {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some("backdrop"),
                size: wgpu::Extent3d {
                    width: hud::BACKDROP_W,
                    height: hud::BACKDROP_H,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            })
        };
        let backdrop_tex = [backdrop(), backdrop()];
        // The menus' card pictures, one sheet of small cells (hud::THUMB).
        let thumb_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("thumbs"),
            size: wgpu::Extent3d {
                width: hud::THUMB_SHEET,
                height: hud::THUMB_SHEET,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let thumb_view = thumb_tex.create_view(&Default::default());
        let backdrop_views: Vec<wgpu::TextureView> = backdrop_tex.iter().map(|t| t.create_view(&Default::default())).collect();
        let backdrop_samp = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("backdrop"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let hud_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("hud"),
            entries: &[
                bgl_entry(0, uniform(false)),
                bgl_entry(1, storage_ro()),
                bgl_entry(2, tex_ty(Dim::D2, true)),
                bgl_entry(3, tex_ty(Dim::D2, false)),
                bgl_entry(4, tex_ty(Dim::D2, true)),
                bgl_entry(5, tex_ty(Dim::D2, true)),
                bgl_entry(6, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
                bgl_entry(7, tex_ty(Dim::D2, true)),
                bgl_entry(8, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
                bgl_entry(9, tex_ty(Dim::D2, true)),
            ],
        });
        let hud_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("hud"),
            layout: &hud_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: hud_screen_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: hud_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&atlas_view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&map_view),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(&backdrop_views[0]),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::TextureView(&backdrop_views[1]),
                },
                wgpu::BindGroupEntry {
                    binding: 6,
                    resource: wgpu::BindingResource::Sampler(&backdrop_samp),
                },
                wgpu::BindGroupEntry {
                    binding: 7,
                    resource: wgpu::BindingResource::TextureView(&logo_view),
                },
                wgpu::BindGroupEntry {
                    binding: 8,
                    resource: wgpu::BindingResource::Sampler(&mip_samp),
                },
                wgpu::BindGroupEntry {
                    binding: 9,
                    resource: wgpu::BindingResource::TextureView(&thumb_view),
                },
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("hud"),
            bind_group_layouts: &[&hud_bgl],
            push_constant_ranges: &[],
        });
        let hud_mod = shader(device, "hud", shaders::hud());
        let p_hud = pipeline(
            device,
            PipeDesc {
                label: "hud",
                layout: &layout,
                module: &hud_mod,
                buffers: &[],
                vs: "vs_hud",
                fs: Some("fs_hud"),
                color: Some((out, Some(wgpu::BlendState::ALPHA_BLENDING))),
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull: None,
                depth: None,
                samples: 1,
            },
        );
        Self {
            device: device.clone(),
            queue: queue.clone(),
            atlas: atlas_view,
            atlas_samp: mip_samp,
            items: hud_buf,
            screen: hud_screen_buf,
            map_tex,
            backdrop_tex,
            thumb_tex,
            group: hud_bg,
            pipeline: p_hud,
        }
    }

    /// Replace the page image (sRGB RGBA, IMAGE_PX square).
    pub fn upload_map(&self, rgba: &[u8]) {
        let n = hud::IMAGE_PX as u32;
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.map_tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(n * 4),
                rows_per_image: Some(n),
            },
            wgpu::Extent3d {
                width: n,
                height: n,
                depth_or_array_layers: 1,
            },
        );
    }

    /// Put a picture in thumbnail `cell`: sRGB RGBA, THUMB_W x THUMB_H.
    pub fn upload_thumb(&self, cell: usize, rgba: &[u8]) {
        let (w, h) = (hud::THUMB_W, hud::THUMB_H);
        let c = cell as u32 % (hud::THUMB_COLS * hud::THUMB_ROWS);
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.thumb_tex,
                mip_level: 0,
                origin: wgpu::Origin3d { x: c % hud::THUMB_COLS * w, y: c / hud::THUMB_COLS * h, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(w * 4),
                rows_per_image: Some(h),
            },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
    }

    /// Replace backdrop picture `slot` (0 or 1): sRGB RGBA, BACKDROP_W x BACKDROP_H.
    pub fn upload_backdrop(&self, slot: usize, rgba: &[u8]) {
        let (w, h) = (hud::BACKDROP_W, hud::BACKDROP_H);
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.backdrop_tex[slot],
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(w * 4),
                rows_per_image: Some(h),
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
    }

    /// Send the HUD's items and the screen size; returns how many to draw.
    pub fn upload(&self, hud: &Hud, width: u32, height: u32) -> u32 {
        let n_hud = hud.items.len().min(MAX_HUD as usize);
        if n_hud > 0 {
            self.queue.write_buffer(&self.items, 0, bytemuck::cast_slice::<HudInst, u8>(&hud.items[..n_hud]));
        }
        self.queue.write_buffer(&self.screen, 0, bytemuck::cast_slice(&[width as f32, height as f32, hud::IMAGE_PX as f32, 0.0]));
        n_hud as u32
    }

    /// Draw the first `n` items. It uses group 0.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, n: u32) {
        if n > 0 {
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.group, &[]);
            pass.draw(0..6, 0..n);
        }
    }

    /// Draw only the HUD over black: menus and loading screens, when there is
    /// no scene to draw behind them.
    pub fn render_alone(&self, hud: &Hud, width: u32, height: u32, target: &wgpu::TextureView) {
        let n = self.upload(hud, width, height);
        let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("ui") });
        self.draw(&mut full_screen(&mut enc, "ui", target), n);
        self.queue.submit(Some(enc.finish()));
    }

    /// Draw only the HUD over what `target` already holds: the menus over
    /// the views of a split screen.
    pub fn render_over(&self, hud: &Hud, width: u32, height: u32, target: &wgpu::TextureView) {
        let n = self.upload(hud, width, height);
        let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("ui over") });
        self.draw(&mut over_screen(&mut enc, "ui over", target), n);
        self.queue.submit(Some(enc.finish()));
    }
}
