//! Lamps: small point lights that let a roofed room be seen.
//!
//! All the light in this engine comes from the sky -- the sun, the hemisphere
//! fill, and a baked sky-openness map that darkens anything standing under
//! something else (`sky_openness` in the shaders). That is right for a world
//! you walk across and useless the moment a world puts a roof on, because a
//! roofed room is then pitch black. A lamp is the other half: a position, a
//! reach and a colour, shaded with distance falloff and no shadow of its own.
//!
//! A world places them with the `lamp` chronicle event, and its glowing
//! things throw light of their own after dark (world/glow.rs).
//! `Game::prepare_frame` sends the nearest `MAX` to the camera with a grid
//! of `CELL_M` squares round it (`Grid`), each listing the lamps that reach
//! it, so a pixel loops over the few near it and not a whole town's. The
//! few that reach further than `WIDE_M` come first and light every pixel.

use bytemuck::{Pod, Zeroable};
use glam::Vec3;

/// The most lamps one frame may light with. The rest, which are further
/// away, are dropped.
///
/// It is set high enough that a whole arena is lit at once: an imported
/// map hangs 150-odd lamps and dropping to the nearest few dozen made a room
/// brighten as the player walked into it, which is the one thing a light
/// must never do, and a town at night has several hundred.
pub const MAX: usize = 1024;

/// How many of the `MAX` are kept for cave lights (`push_cave`): the light
/// of glowing linings under the ground. A town at night beside a cave can
/// fill the rest, and a cave that went dark as the town's lamps came on
/// would be wrong.
pub const CAVE_MAX: usize = 128;

/// The grid: squares of this many metres, this many on a side, centred on
/// the camera. Shared with `common.wgsl` (`LampBuf`).
pub const CELL_M: f32 = 8.0;
pub const SIDE: usize = 64;
/// How many lamp numbers all the squares' lists hold between them, and the
/// most one square lists.
pub const INDEX: usize = 32768;
const PER_CELL: usize = 64;
/// A lamp that reaches further than this is in no square's list: it would be
/// in hundreds. It is looped over everywhere instead.
pub const WIDE_M: f32 = 45.0;
/// Where the lamps start in the buffer, after the grid, bytes.
pub const LAMPS_AT: u64 = (16 + SIDE * SIDE * 4 + INDEX * 4) as u64;

/// Which lamps reach each square round the camera, as the shader reads it.
#[derive(Default)]
pub struct Grid {
    /// The first square's x and z (in squares), and how many lamps, first in
    /// the list, are wide.
    pub head: [i32; 4],
    /// Each square's list: where it starts in `index`, times 256, plus how
    /// many it holds.
    pub cells: Vec<u32>,
    pub index: Vec<u32>,
}

/// One lamp as the shader reads it.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, Debug)]
pub struct Lamp {
    /// Position, with the reach in metres in `w`.
    pub pos: [f32; 4],
    /// Linear colour, with the strength in `w`.
    pub color: [f32; 4],
    /// A spot's direction (unit), with the cosine of its cone's half-angle
    /// in `w`; `w` of `POINT` is a lamp that lights all round.
    pub dir: [f32; 4],
}

/// `Lamp::dir`'s `w` for a lamp that lights all round (no cosine is this low).
pub const POINT: f32 = -2.0;

/// The lamps lighting this frame, nearest first.
#[derive(Default)]
pub struct Lamps {
    list: Vec<Lamp>,
    /// Cave lights, kept apart until `sort_to` so they have a share of
    /// their own.
    cave: Vec<Lamp>,
    grid: Grid,
}

impl Lamps {
    pub fn clear(&mut self) {
        self.list.clear();
        self.cave.clear();
    }

    /// A cave light: a lamp from the `CAVE_MAX` kept for caves.
    pub fn push_cave(&mut self, pos: Vec3, reach: f32, color: [f32; 3], strength: f32) {
        self.cave.push(Lamp {
            pos: [pos.x, pos.y, pos.z, reach],
            color: [color[0], color[1], color[2], strength],
            dir: [0.0, 0.0, 0.0, POINT],
        });
    }

    /// Add a lamp if it can reach `eye`'s neighbourhood. `strength` is how
    /// bright it is at the lamp, before falloff.
    pub fn push(&mut self, pos: Vec3, reach: f32, color: [f32; 3], strength: f32) {
        self.list.push(Lamp {
            pos: [pos.x, pos.y, pos.z, reach],
            color: [color[0], color[1], color[2], strength],
            dir: [0.0, 0.0, 0.0, POINT],
        });
    }

    /// A spot: a lamp that lights only within `half` radians of `dir`, with
    /// a soft edge (a kart's headlights).
    pub fn push_spot(&mut self, pos: Vec3, dir: Vec3, half: f32, reach: f32, color: [f32; 3], strength: f32) {
        let d = dir.normalize_or(Vec3::NEG_Z);
        self.list.push(Lamp {
            pos: [pos.x, pos.y, pos.z, reach],
            color: [color[0], color[1], color[2], strength],
            dir: [d.x, d.y, d.z, half.cos()],
        });
    }

    /// Keep the `MAX` nearest to `eye`, the nearest `CAVE_MAX` cave lights
    /// among them, so dropping the rest drops the ones that matter least.
    pub fn sort_to(&mut self, eye: Vec3) {
        let nearest = |list: &mut Vec<Lamp>, keep: usize| {
            if list.len() > keep {
                list.sort_by(|a, b| {
                    let d = |l: &Lamp| (Vec3::new(l.pos[0], l.pos[1], l.pos[2]) - eye).length_squared();
                    d(a).total_cmp(&d(b))
                });
                list.truncate(keep);
            }
        };
        nearest(&mut self.cave, CAVE_MAX);
        nearest(&mut self.list, MAX - self.cave.len());
        self.list.append(&mut self.cave);
        self.lay_grid(eye);
    }

    /// Put the wide lamps first and list the rest by the squares they reach.
    fn lay_grid(&mut self, eye: Vec3) {
        self.list.sort_by_key(|l| l.pos[3] <= WIDE_M);
        let wide = self.list.iter().take_while(|l| l.pos[3] > WIDE_M).count();
        let half = SIDE as i32 / 2;
        let (ox, oz) = ((eye.x / CELL_M).floor() as i32 - half, (eye.z / CELL_M).floor() as i32 - half);
        let mut lists: Vec<Vec<u32>> = vec![Vec::new(); SIDE * SIDE];
        for (i, l) in self.list.iter().enumerate().skip(wide) {
            let [x, _, z, r] = l.pos;
            let cell = |v: f32, o: i32| ((v / CELL_M).floor() as i32 - o).clamp(-1, SIDE as i32);
            for cz in cell(z - r, oz).max(0)..=cell(z + r, oz).min(SIDE as i32 - 1) {
                for cx in cell(x - r, ox).max(0)..=cell(x + r, ox).min(SIDE as i32 - 1) {
                    // The square's nearest point to the lamp.
                    let (x0, z0) = ((cx + ox) as f32 * CELL_M, (cz + oz) as f32 * CELL_M);
                    let (dx, dz) = (x - x.clamp(x0, x0 + CELL_M), z - z.clamp(z0, z0 + CELL_M));
                    let list = &mut lists[cz as usize * SIDE + cx as usize];
                    if dx * dx + dz * dz < r * r && list.len() < PER_CELL {
                        list.push(i as u32);
                    }
                }
            }
        }
        let g = &mut self.grid;
        g.head = [ox, oz, wide as i32, 0];
        g.cells.clear();
        g.index.clear();
        for l in &lists {
            let n = l.len().min(INDEX - g.index.len());
            g.cells.push((g.index.len() as u32) << 8 | n as u32);
            g.index.extend_from_slice(&l[..n]);
        }
    }

    pub fn grid(&self) -> &Grid {
        &self.grid
    }

    pub fn packed(&self) -> &[Lamp] {
        &self.list
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every lamp that reaches a point is in the point's square (or is wide),
    /// on both sides of the origin.
    #[test]
    fn the_grid_misses_no_lamp() {
        let eye = Vec3::new(-13.0, 5.0, 40.0);
        let mut l = Lamps::default();
        for i in 0..300 {
            let a = i as f32;
            l.push(eye + Vec3::new((a * 7.3).sin() * 150.0, (a * 1.7).sin() * 8.0, (a * 3.1).cos() * 150.0), 4.0 + (i % 60) as f32, [1.0; 3], 1.0);
        }
        for i in 0..200 {
            let a = i as f32;
            l.push_cave(eye + Vec3::new((a * 2.3).sin() * 90.0, -20.0, (a * 1.1).cos() * 90.0), 9.0, [0.4, 0.8, 0.9], 0.5);
        }
        l.sort_to(eye);
        let g = l.grid();
        for k in 0..4000 {
            let a = k as f32;
            let p = eye + Vec3::new((a * 0.71).sin() * 200.0, 0.0, (a * 1.37).cos() * 200.0);
            let (cx, cz) = ((p.x / CELL_M).floor() as i32 - g.head[0], (p.z / CELL_M).floor() as i32 - g.head[1]);
            let c = g.cells[cz as usize * SIDE + cx as usize];
            let (at, n) = ((c >> 8) as usize, (c & 255) as usize);
            for (i, lamp) in l.packed().iter().enumerate() {
                let reaches = Vec3::new(lamp.pos[0], lamp.pos[1], lamp.pos[2]).distance(p) < lamp.pos[3];
                assert!(!reaches || i < g.head[2] as usize || g.index[at..at + n].contains(&(i as u32)), "lamp {i} reaches {p} and is not listed");
            }
        }
    }

    /// Cave lights keep their share however many other lamps there are.
    #[test]
    fn caves_keep_their_share() {
        let eye = Vec3::ZERO;
        let mut l = Lamps::default();
        for i in 0..MAX * 2 {
            l.push(Vec3::new(i as f32 * 0.01, 0.0, 0.0), 5.0, [1.0; 3], 1.0);
        }
        for i in 0..CAVE_MAX * 2 {
            l.push_cave(Vec3::new(500.0 + i as f32, -30.0, 0.0), 9.0, [1.0; 3], 0.5);
        }
        l.sort_to(eye);
        assert_eq!(l.len(), MAX);
        let caves = l.packed().iter().filter(|p| p.pos[1] < -1.0).count();
        assert_eq!(caves, CAVE_MAX);
        assert!(l.packed().iter().filter(|p| p.pos[1] < -1.0).all(|p| p.pos[0] < 500.0 + CAVE_MAX as f32));
    }
}
