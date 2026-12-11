//! Particles, ready to draw. A game throws and moves its own, and makes this
//! list of them each frame.

use bytemuck::{Pod, Zeroable};
use glam::Vec3;

/// The most a frame can draw.
pub const MAX_PARTICLES: usize = 8192;

/// One particle as the shader reads it.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct Particle {
    /// Position xyz; w the radius in metres.
    pub pos: [f32; 4],
    /// Velocity xyz; w its spin in radians.
    pub vel: [f32; 4],
    /// Linear RGB (a multiply on the material's colour where it has one); a
    /// is its opacity.
    pub color: [f32; 4],
    /// Shape, material (0 for none), seed, 1 where it gives its own light.
    pub info: [u32; 4],
}

/// A frame's particles: first the solid ones, which write depth, and then
/// the soft ones, far to near.
#[derive(Default)]
pub struct ParticleList {
    pub items: Vec<Particle>,
    pub solid: u32,
}

/// Whatever has particles to draw. The renderer asks for them once it has
/// the frame's camera, since soft ones are sorted by how far off they are
/// and fade when they are near.
pub trait ParticleSource {
    fn fill(&self, eye: Vec3, out: &mut ParticleList);
}
