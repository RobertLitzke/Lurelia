//! Rock towers drawn as volumes, and the arch that can run through one.

use super::*;

/// Radii a tower's outline is sampled at, round the compass.
pub const TOWER_ANGLES: usize = 32;

/// Height step of a tower's radius table, metres.
pub const TOWER_DY: f32 = 0.5;

/// A free-standing rock tower drawn as a volume rather than a height, so it
/// can narrow, bulge and overhang (tower karst, big hoodoos). The heightfield
/// holds its top; the chunk generator fills it voxel by voxel from this.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Tower {
    pub c: Vec2,
    /// Height of the bottom row, metres.
    pub base: f32,
    /// Outline radius per row (every TOWER_DY m) and angle bucket.
    pub rows: Vec<[f32; TOWER_ANGLES]>,
    /// The axis's offset from `c` per row (lean and wander).
    pub off: Vec<Vec2>,
    /// A tilted top: the top may not rise above `top + tilt . (p - c)`.
    pub top: f32,
    pub tilt: Vec2,
    /// Widest reach from `c`, metres, for bounds.
    pub reach: f32,
    /// The ground under the tower before it rose, per 1 m cell of its
    /// bounds from (x0, z0), `w` cells wide; NaN where it raised nothing.
    pub x0: i32,
    pub z0: i32,
    pub w: i32,
    pub under: Vec<f32>,
    /// Its own rock (0: the world's strata), and a mantle (moss, vines) over
    /// `mantle_share` of its skin (0: none).
    pub rock: Mat,
    pub mantle: Mat,
    pub mantle_share: f32,
    /// Moss in streaks down its walls, over about `moss_share` of them and
    /// thickest under ledges (0: none).
    pub moss: Mat,
    pub moss_share: f32,
    /// Soil on the tops of its ledges and bulges, wherever its skin faces up
    /// (0: bare rock).
    pub soil: Mat,
    /// A sea arch through it, if it has one.
    pub arch: Option<Arch>,
    /// A band of material on its skin (barnacles, tar lichen) up to
    /// `tide_top` m (0: none).
    pub tide: Mat,
    pub tide_top: f32,
}

/// The opening of a sea arch through a tower: it runs along `dir` through
/// the tower's middle, its sides `hw` m either side of that line, its roof a
/// half circle springing at `spring` m. It goes all the way down.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Arch {
    pub dir: Vec2,
    pub hw: f32,
    pub spring: f32,
}

impl Arch {
    /// How far inside the opening p is, metres (negative outside it).
    fn depth(&self, c: Vec2, p: Vec3) -> f32 {
        let s = (Vec2::new(p.x, p.z) - c).perp_dot(self.dir);
        let dy = (p.y - self.spring).max(0.0);
        self.hw - (s * s + dy * dy).sqrt()
    }
}

impl Tower {
    pub fn inside(&self, p: Vec3) -> bool {
        self.margin(p).is_some()
    }

    /// How far inside the outline p is, metres, or None outside.
    pub fn margin(&self, p: Vec3) -> Option<f32> {
        let t = (p.y - self.base) / TOWER_DY;
        if t < 0.0 || t >= (self.rows.len() - 1) as f32 {
            return None;
        }
        let i = t as usize;
        let ft = t - i as f32;
        let off = self.off[i].lerp(self.off[i + 1], ft);
        let d = Vec2::new(p.x, p.z) - self.c - off;
        let dd = d.length_squared();
        if dd > self.reach * self.reach {
            return None;
        }
        let cut = self.top + self.tilt.dot(Vec2::new(p.x, p.z) - self.c) - p.y;
        if cut < 0.0 {
            return None;
        }
        let a = (d.y.atan2(d.x) / std::f32::consts::TAU).rem_euclid(1.0) * TOWER_ANGLES as f32;
        let a0 = a as usize % TOWER_ANGLES;
        let a1 = (a0 + 1) % TOWER_ANGLES;
        let fa = a - a.floor();
        let r0 = self.rows[i][a0] + (self.rows[i][a1] - self.rows[i][a0]) * fa;
        let r1 = self.rows[i + 1][a0] + (self.rows[i + 1][a1] - self.rows[i + 1][a0]) * fa;
        let r = r0 + (r1 - r0) * ft;
        if dd >= r * r {
            return None;
        }
        let mut m = (r - dd.sqrt()).min(cut);
        if let Some(a) = &self.arch {
            let g = a.depth(self.c, p);
            if g > 0.0 {
                return None;
            }
            m = m.min(-g);
        }
        Some(m)
    }

    /// The ground this tower stands over at (x, z), if it raised that cell.
    pub fn under_at(&self, x: f32, z: f32) -> Option<f32> {
        let (ix, iz) = (x.floor() as i32 - self.x0, z.floor() as i32 - self.z0);
        if ix < 0 || iz < 0 || ix >= self.w || iz >= self.w {
            return None;
        }
        let u = self.under[(iz * self.w + ix) as usize];
        if u.is_nan() {
            None
        } else {
            Some(u)
        }
    }
}
