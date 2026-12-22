//! Masonry in repeating bays, for caves that were built (a crypt, a
//! catacomb: library/caves/ `bays`): an arch across the passage at the head
//! of every bay, two rows of pillars with an arcade over them where it is
//! wide, and niches in the walls between the arches.
//!
//! Everything is measured in the passage's own terms (how far along it, how
//! far across, how high over the floor), so it follows a passage whichever
//! way it runs and down a stair, and one chunk builds the same stones at its
//! edge as the next. Where another passage crosses, its way is left open.

use crate::library::CaveBays;
use crate::util::FxHashMap as HashMap;
use crate::world::cave::Seg;
use crate::world::chronicle::EventCtx;
use crate::world::material::{Mat, AIR};
use crate::world::noise::{hash2, hash32};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

/// `CaveBays` with its materials as ids.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Bays {
    pub every: f32,
    pub mat: Mat,
    pub arch: [f32; 2],
    pub pillar: f32,
    pub aisled: f32,
    pub niche: [f32; 3],
    pub rows: u32,
    pub closed: f32,
    /// What lies in an open niche (0: nothing).
    pub lies: Mat,
}

/// The lowest niche's sill over the floor, and the stone between one and the
/// next over it, metres.
const SILL: f32 = 0.5;
const SHELF: f32 = 0.5;

/// How far a closing slab stands back from the wall, and how thick it is.
const RECESS: f32 = 0.25;

/// Rock a niche keeps between its back and the open ground, metres.
const KEEP: f32 = 1.2;

impl Bays {
    pub fn new(b: &CaveBays, cx: &EventCtx) -> Result<Bays, String> {
        Ok(Bays {
            every: b.every.max(1.5),
            mat: cx.mat(&b.mat)?,
            arch: b.arch.map(|v| v.max(0.0)),
            pillar: b.pillar.max(0.0),
            aisled: b.aisled,
            niche: b.niche.map(|v| v.max(0.0)),
            rows: b.rows.min(6),
            closed: b.closed.clamp(0.0, 1.0),
            lies: b.lies.as_ref().map(|m| cx.mat(m)).transpose()?.unwrap_or(0),
        })
    }

    /// Whether masonry stands at (`q` from the nearest arch along, `x`
    /// across, `up` over the floor) in a passage `half` wide to each side,
    /// its vault springing at `spring` and rising `rise` over that.
    fn stands(&self, q: f32, x: f32, up: f32, half: f32, spring: f32, rise: f32) -> bool {
        let (q, x) = (q.abs(), x.abs());
        let over = (up - spring).max(0.0);
        if q < self.arch[0] * 0.5 && self.arch[1] > 0.0 {
            let (w, h) = ((half - self.arch[1]).max(0.1), (rise - self.arch[1]).max(0.1));
            if (x / w).powi(2) + (over / h).powi(2) >= 1.0 {
                return true;
            }
        }
        if self.pillar <= 0.0 || half * 2.0 < self.aisled {
            return false;
        }
        let off = x - half * AISLE;
        if up < spring {
            // A round shaft between a base and a capital.
            let r = self.pillar + if up < 0.3 || up > spring - 0.3 { 0.2 } else { 0.0 };
            return off.hypot(q) < r;
        }
        // The arcade: a wall over the pillars, a round arch between each two.
        let span = self.every * 0.5 - self.pillar;
        let mid = self.every * 0.5 - q;
        let arch = if mid >= span { 0.0 } else { (span * span - mid * mid).sqrt() };
        off.abs() < self.pillar * 0.8 && over >= arch
    }
}

/// Where the pillars stand, as a share of the half-width.
const AISLE: f32 = 0.48;

/// A niche: which bay, which wall, which row.
type Niche = (usize, i32, bool, u32);

/// Build the bays of every built passage among `ours` into a chunk already
/// carved. True when it set any solid voxel.
#[allow(clippy::too_many_arguments)]
pub(super) fn build(ours: &[Seg], ground: &dyn Fn(f32, f32) -> f32, v: &mut [Mat], dims: [usize; 3], o: Vec3, vsize: f32, seed: u32) -> bool {
    let [nx, ny, nz] = dims;
    let mut any = false;
    let mut niches: HashMap<Niche, bool> = HashMap::default();
    for (si, s) in ours.iter().enumerate() {
        let Some(b) = s.k.bays else { continue };
        let t = s.t;
        if s.upright {
            continue;
        }
        let (shape, dir) = (&s.k.shape, Vec2::new(s.side.y, -s.side.x));
        let (half, spring, rise) = (shape.wide * t.r, shape.floor * t.r, shape.tall * t.r);
        let deep = half + b.niche[2] + 0.6;
        let reach = Vec3::new(deep, rise.max(spring) + 0.6, deep);
        let (lo, hi) = (t.a.min(t.b) - reach, t.a.max(t.b) + reach);
        let range = |lo: f32, hi: f32, o: f32, n: usize| (((lo - o) / vsize).floor().max(0.0) as usize, (((hi - o) / vsize).ceil().max(0.0) as usize).min(n));
        let ((x0, x1), (y0, y1), (z0, z1)) = (range(lo.x, hi.x, o.x, nx), range(lo.y, hi.y, o.y, ny), range(lo.z, hi.z, o.z, nz));
        // The passages that run across this one or off to its side.
        let across: Vec<&Seg> = ours.iter().filter(|c| c.upright || Vec2::new(c.side.y, -c.side.x).dot(dir).abs() < 0.95).collect();
        let crossed = |p: Vec3, lim: f32| across.iter().any(|c| crate::world::cave::at(c.t, c.k, p, seed).is_some_and(|a| a.e < lim));
        for z in z0..z1 {
            for x in x0..x1 {
                for y in y0..y1 {
                    let i = (y * nz + z) * nx + x;
                    let p = o + (Vec3::new(x as f32, y as f32, z as f32) + 0.5) * vsize;
                    let c = s.centre(p);
                    let d = p - c;
                    // Past the end of this stretch is the next one's.
                    if Vec2::new(d.x, d.z).dot(dir).abs() > 1e-3 {
                        continue;
                    }
                    let (side, up) = (Vec2::new(d.x, d.z).dot(s.side), d.y + spring);
                    if up < 0.0 {
                        continue;
                    }
                    let along = t.along + Vec2::new(c.x - t.a.x, c.z - t.a.z).length();
                    let q = along - (along / b.every).round() * b.every;
                    if v[i] == AIR {
                        let inside = side.abs() < half && ((side / half).powi(2) + ((up - spring).max(0.0) / rise).powi(2) < 1.0);
                        // An arch with no vault to carry, over the open head
                        // of a stair, would stand on its own in the grass.
                        let roofed = || ground(c.x, c.z) > c.y + rise + 0.5;
                        if inside && b.stands(q, side, up, half, spring, rise) && roofed() && !crossed(p, 1.0) {
                            v[i] = b.mat;
                            any = true;
                        }
                        continue;
                    }
                    // The walls: niches between the arches, their own stone
                    // round them. None down a stair, where their sills would
                    // have to climb.
                    let into = side.abs() - half;
                    if b.rows == 0 || (t.a.y - t.b.y).abs() > 0.01 || into < -0.3 || into > b.niche[2] + 0.35 {
                        continue;
                    }
                    let bay = (along / b.every).floor();
                    let off = (along - (bay + 0.5) * b.every).abs() - b.niche[0] * 0.5;
                    let pitch = b.niche[1] + SHELF;
                    let row = ((up - SILL + SHELF * 0.5) / pitch).floor();
                    if off > 0.35 || row < 0.0 || row >= b.rows as f32 {
                        continue;
                    }
                    let sill = SILL + row * pitch;
                    // The top row has to fit under the vault's springing.
                    if sill + b.niche[1] > spring + 0.3 {
                        continue;
                    }
                    let h = up - sill;
                    let mid = Vec2::new(c.x, c.z) + dir * ((bay + 0.5) * b.every - along) + s.side * side.signum() * (half + b.niche[2] * 0.5);
                    let key = (si, bay as i32, side > 0.0, row as u32);
                    let there = *niches.entry(key).or_insert_with(|| {
                        let m = Vec3::new(mid.x, c.y - spring + sill + b.niche[1] * 0.5, mid.y);
                        let to = s.side * side.signum() * b.niche[2];
                        !crossed(m, 1.6) && ground(mid.x + to.x, mid.y + to.y) > m.y + b.niche[1] + KEEP
                    });
                    if !there {
                        continue;
                    }
                    // Its own number, the same from every stretch it spans.
                    let n = hash32(hash2((mid.x * 2.0).round() as i32, (mid.y * 2.0).round() as i32, seed) ^ (key.3 << 1 | key.2 as u32));
                    let hole = off < 0.0 && (0.0..b.niche[1]).contains(&h) && into < b.niche[2];
                    if !hole {
                        if s.k.wall != 0 && into > -0.01 {
                            v[i] = if t.wall != 0 { t.wall } else { s.k.wall };
                        }
                        continue;
                    }
                    let closed = (n & 0xff) as f32 / 255.0 < b.closed;
                    if closed && into >= RECESS {
                        v[i] = b.mat;
                        continue;
                    }
                    // Someone laid there: a low, broken heap along the back.
                    let laid = b.lies != 0 && !closed && n >> 8 & 3 != 0 && h < 0.3 && off < -0.2 && into > 0.2 && hash32(n ^ hash2((p.x * 4.0).floor() as i32, (p.z * 4.0).floor() as i32, 77)) & 3 != 0;
                    v[i] = if laid { b.lies } else { AIR };
                }
            }
        }
    }
    any
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::cave::{carve, Cave, CavePacingRt, CaveShapeRt};
    use crate::world::fields::Tube;

    const STONE: Mat = 3;

    fn crypt() -> Cave {
        let shape = CaveShapeRt { wide: 1.3, tall: 0.8, floor: 0.7, tilt: 0.0, rough: 0.0, grain: 0.3, bench: 0.0, bench_at: 0.0, vault: true };
        let bays = Bays { every: 3.0, mat: STONE, arch: [0.5, 0.35], pillar: 0.4, aisled: 5.5, niche: [1.75, 0.75, 0.75], rows: 1, closed: 0.0, lies: 0 };
        Cave { name: "crypt".into(), shape, pacing: CavePacingRt { squeeze: 1.0, swell: 1.0, every: 40.0, rooms: 0.0 }, wall: 7, floor: 8, lining: 0, grows: Vec::new(), bays: Some(bays) }
    }

    /// A hall 12 m long and 7.8 wide along x, in two stretches.
    fn hall() -> Vec<Tube> {
        let t = |a: f32, b: f32| Tube { a: Vec3::new(a, 20.0, 10.0), b: Vec3::new(b, 20.0, 10.0), r: 3.0, lining: 0, wall: 0, cave: 1, laid: true, along: a - 4.0 };
        vec![t(4.0, 10.0), t(10.0, 16.0)]
    }

    fn carved(tubes: &[Tube], o: Vec3, dims: [usize; 3]) -> impl Fn(f32, f32, f32) -> Mat {
        let mut v = vec![1 as Mat; dims[0] * dims[1] * dims[2]];
        carve(tubes, &[crypt()], &[], &|_, _| 60.0, &mut v, dims, o, 0.25, 5);
        move |x, y, z| {
            let c = (Vec3::new(x, y, z) - o) / 0.25;
            v[(c.y as usize * dims[2] + c.z as usize) * dims[0] + c.x as usize]
        }
    }

    #[test]
    fn a_hall_stands_in_bays() {
        let at = carved(&hall(), Vec3::new(0.0, 14.0, 0.0), [80, 48, 80]);
        // Floor at 17.9: pillars at every third metre, 1.87 m to each side.
        for k in 1..4 {
            let x = 4.0 + 3.0 * k as f32 - 0.1;
            for z in [10.0 - 1.87, 10.0 + 1.87] {
                assert_eq!(at(x, 19.0, z), STONE, "pillar {k}");
            }
            // The arch springs out of the wall over the same line.
            assert_eq!(at(x, 19.0, 10.0 + 3.7), STONE);
            assert_eq!(at(x + 1.5, 19.0, 10.0 + 1.87), AIR, "between two pillars");
        }
        // The nave is open from end to end, and shut at the ends.
        for k in 0..46 {
            for y in [18.1, 19.0, 19.9] {
                assert_eq!(at(4.2 + k as f32 * 0.25, y, 10.0), AIR, "nave at {k}");
            }
        }
        assert_ne!(at(3.6, 19.0, 10.0), AIR);
        assert_ne!(at(16.4, 19.0, 10.0), AIR);
        // A niche in each bay of both walls.
        for k in 0..4 {
            for z in [10.0 - 4.3, 10.0 + 4.3] {
                assert_eq!(at(5.5 + 3.0 * k as f32, 18.8, z), AIR, "niche {k}");
            }
        }
        // Rock between the niches.
        assert_ne!(at(7.0, 18.8, 14.3), AIR);
    }

    /// A passage that comes in from the side finds no pillar or wall across it.
    #[test]
    fn a_side_passage_stays_open() {
        let mut t = hall();
        t.push(Tube { a: Vec3::new(10.0, 19.3, 10.0), b: Vec3::new(10.0, 19.3, 19.0), r: 2.0, lining: 0, wall: 0, cave: 1, laid: true, along: 0.0 });
        let at = carved(&t, Vec3::new(0.0, 14.0, 0.0), [80, 48, 80]);
        for k in 0..32 {
            assert_eq!(at(10.0, 19.0, 10.2 + k as f32 * 0.25), AIR, "{k}");
        }
    }

    /// Down a stair from the open ground: no arch stands over the open head
    /// of it, and there are no niches in its sloping walls.
    #[test]
    fn a_stair_from_the_day_is_plain_until_it_is_roofed() {
        let t = Tube { a: Vec3::new(2.0, 21.0, 10.0), b: Vec3::new(18.0, 13.0, 10.0), r: 2.0, lining: 0, wall: 0, cave: 1, laid: true, along: 0.0 };
        let (o, dims) = (Vec3::new(0.0, 8.0, 0.0), [80, 64, 80]);
        let mut v = vec![1 as Mat; dims[0] * dims[1] * dims[2]];
        carve(&[t], &[crypt()], &[t.a], &|_, _| 20.0, &mut v, dims, o, 0.25, 5);
        let (mut open, mut under) = (0, 0);
        for (i, _) in v.iter().enumerate().filter(|(_, m)| **m == STONE) {
            let x = (i % dims[0]) as f32 * 0.25;
            if x < 6.0 { open += 1 } else { under += 1 }
        }
        assert_eq!(open, 0, "stones over the open stair");
        assert!(under > 50, "arches once it is under rock: {under}");
    }

    #[test]
    fn two_chunks_build_the_same_stones() {
        let a = carved(&hall(), Vec3::new(0.0, 14.0, 0.0), [80, 48, 80]);
        let b = carved(&hall(), Vec3::new(7.0, 15.0, 6.0), [40, 32, 40]);
        for x in 0..40 {
            for y in 0..32 {
                for z in 0..40 {
                    let p = Vec3::new(7.0, 15.0, 6.0) + (Vec3::new(x as f32, y as f32, z as f32) + 0.5) * 0.25;
                    assert_eq!(a(p.x, p.y, p.z), b(p.x, p.y, p.z), "at {p}");
                }
            }
        }
    }
}
