//! What is underfoot: the top of the voxel ground, the material there and
//! what it sounds like.

use crate::world::material::Mat;
use super::material::AIR;
use super::matlib::{self, flag};
use super::store::Store;
use crate::noises::Ground;
use glam::Vec3;

/// Top of the voxel ground at (x, z) below `from_y`, metres, and its
/// material, if that column is loaded at full detail.
pub fn voxel_ground(store: &Store, x: f32, z: f32, from_y: f32) -> Option<(f32, Mat)> {
    let vx = (x * 4.0).floor() as i32;
    let vz = (z * 4.0).floor() as i32;
    let start = ((from_y * 4.0) as i32).min(store.top_vox() - 1);
    if !store.loaded(vx, start.max(0), vz) {
        return None;
    }
    // A slab's top is the middle of its voxel.
    store.top_below(vx, vz, start).map(|(vy, m)| ((vy as f32 + if matlib::slab(m) { 0.5 } else { 1.0 }) / 4.0, m))
}

/// The material a body at `pos` stands on: the voxel under the feet, or
/// the one under that where the feet are in a slope's lip. AIR for none.
pub fn ground_under(store: &Store, pos: Vec3) -> Mat {
    let (x, z) = ((pos.x * 4.0).floor() as i32, (pos.z * 4.0).floor() as i32);
    let y = ((pos.y + 0.01) * 4.0).floor() as i32;
    for dy in 1..=3 {
        match store.get(x, y - dy, z) {
            Some(m) if m != AIR && !matlib::has(m, flag::FOLIAGE) => return m,
            _ => {}
        }
    }
    AIR
}

/// What a material sounds like underfoot, from what the engine already
/// knows about it: the driving surface it declares (world/surface.rs), the
/// same table the wheels and their dust read, else a guess from its name.
pub fn ground_of(m: Mat) -> Ground {
    use crate::world::surface::Surface;
    if m == AIR {
        Ground::Soft
    } else if matlib::has(m, flag::WATER) {
        Ground::Water
    } else if matlib::has(m, flag::FOLIAGE) {
        Ground::Leaves
    } else if matlib::has(m, flag::UNDERSTORY) {
        Ground::Grass
    } else if let Some(s) = matlib::surface(m) {
        match s {
            Surface::Rock | Surface::Ice => Ground::Stone,
            Surface::Grass => Ground::Grass,
            Surface::Hardpack | Surface::SandWet | Surface::SandSoft | Surface::Mud | Surface::Snow => Ground::Soft,
        }
    } else if hard(m) {
        Ground::Stone
    } else {
        Ground::Soft
    }
}

/// Hard enough to strike sparks: anything that isn't wood, earth, snow
/// or growing, going by its name.
pub fn hard(m: Mat) -> bool {
    if matlib::has(m, flag::FOLIAGE) || matlib::has(m, flag::GROWS) || matlib::has(m, flag::WATER) {
        return false;
    }
    let soft = [
        "wood", "log", "plank", "bark", "dirt", "soil", "mud", "sand", "grass", "moss", "snow", "leaf", "peat", "loam", "straw", "thatch", "cloth", "clay", "ash",
    ];
    !matlib::name(m).is_some_and(|n| soft.iter().any(|s| n.contains(s)))
}
