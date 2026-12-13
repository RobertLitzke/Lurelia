//! The EDIT page's studio floor.

use super::*;

/// A grey grid platform the EDIT page stands its subject on. It is part of
/// the generated ground rather than a set of voxel edits, for two reasons:
/// nothing of it can end up in somebody's save, and the plant being previewed
/// is drawn after it, so the platform cannot cut the tree in half.
/// How far round the EDIT page's platform the ground is cut back, metres.
/// Inside the eight the studio regenerates beyond its edge (`studio.rs`).
pub const STUDIO_BANK_M: f32 = 6.0;

#[derive(Clone, Copy, Debug)]
pub struct StudioFloor {
    /// The middle, in metres.
    pub x: f32,
    pub z: f32,
    /// Half the platform's side, metres.
    pub half_m: f32,
    /// The top of the platform, metres.
    pub top_m: f32,
    /// The two greys: the field and the grid lines.
    pub pale: Mat,
    pub dark: Mat,
    /// A block of one material standing on the platform, for looking at the
    /// stuff itself (the EDIT page's materials): its voxel id, 0 for none.
    pub block: Mat,
    /// Where it stands, metres: the studio's own spot, not the middle of the
    /// platform, which is where whoever opened the page is standing.
    pub block_x: f32,
    pub block_z: f32,
    /// Half the block's side, and how tall it stands, metres.
    pub block_m: f32,
    pub block_h: f32,
}

impl StudioFloor {
    /// Whether (x, z) is in the block standing on the platform.
    pub fn in_block(&self, x: f32, z: f32) -> bool {
        self.block != 0 && (x - self.block_x).abs() <= self.block_m && (z - self.block_z).abs() <= self.block_m
    }

    /// How far (x, z) is outside the platform's square, metres; 0 on it.
    pub fn outside(&self, x: f32, z: f32) -> f32 {
        let dx = ((x - self.x).abs() - self.half_m).max(0.0);
        let dz = ((z - self.z).abs() - self.half_m).max(0.0);
        dx.hypot(dz)
    }

    /// The grey at (x, z): a line every two metres, a heavier one every ten,
    /// so the size of what stands on it can be read off the floor.
    pub fn mat(&self, x: f32, z: f32) -> Mat {
        let (vx, vz) = ((x / VOXEL).floor() as i32, (z / VOXEL).floor() as i32);
        let line = vx.rem_euclid(8) == 0 || vz.rem_euclid(8) == 0;
        let heavy = vx.rem_euclid(40) < 2 || vz.rem_euclid(40) < 2;
        if line || heavy {
            self.dark
        } else {
            self.pale
        }
    }
}
