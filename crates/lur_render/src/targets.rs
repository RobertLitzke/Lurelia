//! The textures the scene is drawn into.

use crate::gpu::DEPTH;

pub struct SceneTargets {
    /// What the main pass draws into; the same as `hdr` with one sample.
    pub hdr_msaa: wgpu::TextureView,
    pub hdr: wgpu::TextureView,
    pub depth: wgpu::TextureView,
    pub samples: u32,
}

impl SceneTargets {
    pub fn new(device: &wgpu::Device, w: u32, h: u32, samples: u32) -> Self {
        let ra = wgpu::TextureUsages::RENDER_ATTACHMENT;
        let read = ra | wgpu::TextureUsages::TEXTURE_BINDING;
        let hdr = texture(device, "hdr", w, h, crate::gpu::scene_format(), 1, read);
        let hdr_msaa = if samples > 1 { texture(device, "hdr msaa", w, h, crate::gpu::scene_format(), samples, ra) } else { hdr.clone() };
        let depth = texture(device, "depth", w, h, DEPTH, samples, read);
        Self { hdr_msaa, hdr, depth, samples }
    }
}

/// A plain texture to draw into, as a view.
pub fn texture(device: &wgpu::Device, label: &str, w: u32, h: u32, format: wgpu::TextureFormat, samples: u32, usage: wgpu::TextureUsages) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: w.max(1),
                height: h.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: samples,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        })
        .create_view(&Default::default())
}
