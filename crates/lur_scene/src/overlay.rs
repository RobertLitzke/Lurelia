//! Lines drawn into the world each frame by whatever needs them: a shooter's
//! tracers, a race's gates. A mode pushes lines during the
//! frame; the renderer draws them after the scene as ribbons that face the
//! camera, either hidden by the land (depth-tested) or on top of everything.

use bytemuck::{Pod, Zeroable};
use glam::Vec3;

/// Most lines one frame can draw; the rest are dropped.
pub const MAX_LINES: usize = 4096;

/// One line as the shader reads it: ends (xyz) with the width in metres in
/// `a.w`, and a linear RGBA colour. `b.w` is 0 for a plain line, a beam's
/// width at `b`, or -1 for a halo.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Line {
    pub a: [f32; 4],
    pub b: [f32; 4],
    pub color: [f32; 4],
}

#[derive(Default)]
pub struct Overlay {
    // No mode draws lines yet; Game::overlay and Activity::overlay are the hooks.
    depth_tested: Vec<Line>,
    on_top: Vec<Line>,
}

// The calls a caller may make; not every one has a caller today.
#[allow(dead_code)]
impl Overlay {
    /// A line the land and creatures can hide.
    pub fn line(&mut self, a: Vec3, b: Vec3, width: f32, color: [f32; 4]) {
        self.depth_tested.push(Line {
            a: [a.x, a.y, a.z, width],
            b: [b.x, b.y, b.z, 0.0],
            color,
        });
    }

    /// A beam of light from `a`, `width` metres wide there and `spread` at
    /// `b`, soft at its edges and dying away toward `b`.
    pub fn beam(&mut self, a: Vec3, b: Vec3, width: f32, spread: f32, color: [f32; 4]) {
        self.depth_tested.push(Line {
            a: [a.x, a.y, a.z, width],
            b: [b.x, b.y, b.z, spread.max(0.01)],
            color,
        });
    }

    /// A soft round halo `across` metres wide at `at`, square on to `eye`.
    pub fn halo(&mut self, at: Vec3, eye: Vec3, across: f32, color: [f32; 4]) {
        let to = (eye - at).normalize_or(Vec3::X);
        let up = (Vec3::Y - to * to.y).normalize_or(Vec3::X) * across * 0.5;
        let (a, b) = (at - up, at + up);
        self.depth_tested.push(Line {
            a: [a.x, a.y, a.z, across],
            b: [b.x, b.y, b.z, -1.0],
            color,
        });
    }

    /// A line drawn over everything.
    pub fn line_on_top(&mut self, a: Vec3, b: Vec3, width: f32, color: [f32; 4]) {
        self.on_top.push(Line {
            a: [a.x, a.y, a.z, width],
            b: [b.x, b.y, b.z, 0.0],
            color,
        });
    }

    pub fn clear(&mut self) {
        self.depth_tested.clear();
        self.on_top.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.depth_tested.is_empty() && self.on_top.is_empty()
    }

    /// The lines to upload, depth-tested first, and how many of those there are.
    pub fn packed(&self, out: &mut Vec<Line>) -> u32 {
        out.clear();
        out.extend_from_slice(&self.depth_tested);
        out.extend_from_slice(&self.on_top);
        out.truncate(MAX_LINES);
        self.depth_tested.len().min(MAX_LINES) as u32
    }
}
