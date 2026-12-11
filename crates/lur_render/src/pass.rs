//! The order a frame is drawn in.

use crate::shadow::{ShadowJob, ShadowMaps};
use crate::targets::SceneTargets;

/// The main pass's steps, in the order they are drawn. The list is fixed:
/// something new goes into one of these rather than adding a step of its own.
/// Within a step, features draw in the order they are given, so things whose
/// order matters and which share a step (water, then the smoke over it) belong
/// in one feature, or in features given in that order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    /// Everything solid.
    Solid,
    /// What lies on solid things, such as prints and signs.
    Marks,
    /// The sky, only where nothing has been drawn.
    Sky,
    /// Water, glass, smoke: blended over everything so far.
    Transparent,
    /// Selection boxes and guide lines.
    Overlay,
}

impl Step {
    pub const ALL: [Step; 5] = [Step::Solid, Step::Marks, Step::Sky, Step::Transparent, Step::Overlay];
}

/// Something that draws part of the scene. The frame's group 0 and the pass's
/// group 1 are already set; a feature sets its own pipelines, buffers and
/// groups 2 and 3, and can't rely on any that another feature set.
pub trait Feature {
    /// Draw what casts shadows into one map. `index` counts this frame's jobs.
    fn shadow(&self, _index: usize, _job: &ShadowJob, _pass: &mut wgpu::RenderPass<'_>) {}

    fn draw(&self, _step: Step, _pass: &mut wgpu::RenderPass<'_>) {}
}

/// Draw this frame's shadow maps.
pub fn draw_shadows(enc: &mut wgpu::CommandEncoder, maps: &ShadowMaps, jobs: &[ShadowJob], frame: &wgpu::BindGroup, features: &[&dyn Feature]) {
    for (i, job) in jobs.iter().enumerate() {
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("shadow"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &maps.layers[job.layer],
                depth_ops: Some(wgpu::Operations {
                    load: if job.clear { wgpu::LoadOp::Clear(1.0) } else { wgpu::LoadOp::Load },
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        pass.set_bind_group(0, frame, &[]);
        pass.set_bind_group(1, &maps.cascade_bg, &[(job.layer * 256) as u32]);
        for f in features {
            f.shadow(i, job, &mut pass);
        }
    }
}

/// Draw the scene into its targets, step by step.
pub fn draw_main(enc: &mut wgpu::CommandEncoder, targets: &SceneTargets, maps: &ShadowMaps, frame: &wgpu::BindGroup, features: &[&dyn Feature]) {
    let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("main"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &targets.hdr_msaa,
            resolve_target: (targets.samples > 1).then_some(&targets.hdr),
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                store: if targets.samples > 1 { wgpu::StoreOp::Discard } else { wgpu::StoreOp::Store },
            },
        })],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: &targets.depth,
            // Kept for post effects.
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(0.0),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: None,
        occlusion_query_set: None,
    });
    pass.set_bind_group(0, frame, &[]);
    pass.set_bind_group(1, &maps.lit_bg, &[]);
    for step in Step::ALL {
        for f in features {
            f.draw(step, &mut pass);
        }
    }
}

/// A pass that fills `view` from nothing, for post effects and the HUD.
pub fn full_screen<'e>(enc: &'e mut wgpu::CommandEncoder, label: &str, view: &wgpu::TextureView) -> wgpu::RenderPass<'e> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
    })
}

/// A pass that draws over what `view` already holds: a second view beside
/// the first in the same window.
pub fn over_screen<'e>(enc: &'e mut wgpu::CommandEncoder, label: &str, view: &wgpu::TextureView) -> wgpu::RenderPass<'e> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Load,
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
    })
}
