//! Caves by kind (library/cave.rs, docs/CAVES.md): the kinds a world's tubes
//! name, resolved for the generator, and the shape and growths they give a
//! passage as its chunks are carved.
//!
//! A tube with a kind is carved by `inside` rather than as a round bore: an
//! ellipse `wide` by `tall` round its centre line, leaning with the strata,
//! narrowed below its benches, cut flat at a floor that never moves, and
//! swelling and pinching along its length. Everything is worked out from the
//! world position alone, so a chunk carves the same hollow and grows the same
//! stalactites at its edge as the chunk beside it does.

use crate::library::{CaveDef, CavePacing, CaveShape, Form};
use crate::world::chronicle::{EventCtx, EventState};
use crate::world::fields::{Tube, World};
use crate::world::material::{Mat, AIR};
use crate::world::noise::{hash2, perlin3, smoothstep};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

/// One cave kind as the generator needs it: the library entry with its
/// materials turned into ids.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Cave {
    pub name: String,
    pub shape: CaveShapeRt,
    pub pacing: CavePacingRt,
    pub wall: Mat,
    pub floor: Mat,
    pub lining: Mat,
    pub grows: Vec<Grow>,
    /// The bays it is built in (world/cave_bays.rs), if it is.
    pub bays: Option<super::cave_bays::Bays>,
}

/// `CaveShape`, kept with the built world.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct CaveShapeRt {
    pub wide: f32,
    pub tall: f32,
    pub floor: f32,
    pub tilt: f32,
    pub rough: f32,
    pub grain: f32,
    pub bench: f32,
    pub bench_at: f32,
    pub vault: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct CavePacingRt {
    pub squeeze: f32,
    pub swell: f32,
    pub every: f32,
    pub rooms: f32,
}

/// One kind of formation, materials as ids (`library::Formation`).
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Grow {
    pub form: Form,
    pub mat: Mat,
    pub spacing: f32,
    pub chance: f32,
    pub length: [f32; 2],
    pub radius: [f32; 2],
    pub stand: f32,
    pub walk: f32,
    pub headroom: f32,
}

impl From<&CaveShape> for CaveShapeRt {
    fn from(s: &CaveShape) -> Self {
        CaveShapeRt { wide: s.wide.max(0.3), tall: s.tall.max(0.3), floor: s.floor.clamp(0.0, 0.95), tilt: s.tilt, rough: s.rough.max(0.0), grain: s.grain.max(0.01), bench: s.bench.clamp(0.0, 0.6), bench_at: s.bench_at.clamp(0.0, 1.0), vault: s.vault }
    }
}

impl From<&CavePacing> for CavePacingRt {
    fn from(p: &CavePacing) -> Self {
        CavePacingRt { squeeze: p.squeeze.max(0.3), swell: p.swell.max(p.squeeze.max(0.3)), every: p.every.max(4.0), rooms: p.rooms.clamp(0.0, 1.0) }
    }
}

/// The kinds named so far in a chronicle, in the order first named.
#[derive(Default)]
pub struct Caves(pub Vec<Cave>);

impl EventState for Caves {
    fn finish(self, w: &mut World) {
        w.caves = self.0;
    }
}

/// The kind an event names, as a tube's `cave`: 0 for none.
pub fn kind(cx: &mut EventCtx, name: Option<&str>) -> Result<u16, String> {
    let Some(name) = name else { return Ok(0) };
    if let Some(k) = cx.state.get::<Caves>().0.iter().position(|c| c.name == name) {
        return Ok(k as u16 + 1);
    }
    let def: CaveDef = cx.lib.caves.iter().find(|c| c.name == name).cloned().ok_or_else(|| format!("unknown cave kind {name}"))?;
    let opt = |m: &Option<crate::library::MatName>, cx: &EventCtx| m.as_ref().map(|m| cx.mat(m)).transpose().map(|m| m.unwrap_or(0));
    let wall = opt(&def.wall, cx)?;
    let floor = opt(&def.floor, cx)?;
    let lining = opt(&def.lining, cx)?;
    let mut grows = Vec::new();
    for f in &def.formations {
        grows.push(Grow {
            form: f.form,
            mat: cx.mat(&f.mat)?,
            spacing: f.spacing.max(0.75),
            chance: f.chance.clamp(0.0, 1.0),
            length: f.length,
            radius: f.radius,
            stand: f.stand.max(0.0),
            walk: f.walk.clamp(0.0, 1.0),
            headroom: f.headroom.max(0.0),
        });
    }
    let bays = match &def.bays {
        Some(b) => Some(super::cave_bays::Bays::new(b, cx)?),
        None => None,
    };
    let caves = &mut cx.state.get::<Caves>().0;
    caves.push(Cave { name: def.name.clone(), shape: (&def.shape).into(), pacing: (&def.pacing).into(), wall, floor, lining, grows, bays });
    Ok(caves.len() as u16)
}

/// How high the roof of kind `k` (from `kind`) rises over its centre line,
/// per metre of radius: 1.1 for the plain round bore.
pub fn rise_per_m(cx: &mut EventCtx, k: u16) -> f32 {
    (k as usize).checked_sub(1).and_then(|i| cx.state.get::<Caves>().0.get(i).map(|c| c.rise(1.0))).unwrap_or(1.1)
}

/// The lining kind `k` (from `kind`) has of its own, 0 for none.
pub fn lining(cx: &mut EventCtx, k: u16) -> Mat {
    (k as usize).checked_sub(1).and_then(|i| cx.state.get::<Caves>().0.get(i)).map_or(0, |c| c.lining)
}

/// Whether kind `k` (from `kind`) is built, in bays, rather than worn.
pub fn built(cx: &mut EventCtx, k: u16) -> bool {
    (k as usize).checked_sub(1).and_then(|i| cx.state.get::<Caves>().0.get(i)).is_some_and(|c| c.bays.is_some())
}

/// Keep trees and buildings off the ground where laid `tubes` come out:
/// wherever their hollow has less than `ROOF_KEEP` of rock over it.
pub fn clear_openings(cx: &mut EventCtx, tubes: &[Tube], tall: f32) {
    for t in tubes.iter().filter(|t| t.laid && !upright(t)) {
        for c in [t.a, (t.a + t.b) * 0.5, t.b] {
            if cx.f.height(c.x, c.z) < c.y + t.r * tall + ROOF_KEEP {
                super::chronicle::geom::each_near(&mut cx.f, Vec2::new(c.x, c.z), t.r + 2.0, |f, i, _, _| f.occupied[i] = true);
            }
        }
    }
}

/// The cave a tube is of, if any.
pub fn of<'a>(caves: &'a [Cave], t: &Tube) -> Option<&'a Cave> {
    (t.cave as usize).checked_sub(1).and_then(|k| caves.get(k))
}

/// Whether a segment runs up and down (a skylight, a shaft) rather than along.
pub fn upright(t: &Tube) -> bool {
    let ab = t.b - t.a;
    ab.y.abs() > ab.x.abs() + ab.z.abs()
}

/// The longest any formation reaches out of its tube's hollow, metres: what
/// the generator adds to a tube's reach so a chunk beside it still grows
/// the drips that lean into it.
pub const GROW_REACH: f32 = 2.5;

impl Cave {
    /// How far from its centre line tube `t` can be hollow.
    pub fn reach(&self, t: &Tube) -> f32 {
        let (s, r) = (&self.shape, t.r);
        let m = if t.laid { 1.0 } else { self.pacing.swell };
        let across = s.wide * m + s.tilt.abs() * (s.tall * m + s.floor) * 1.1;
        // Straight walls reach out into the corners.
        let across = if s.vault { across.hypot(s.floor.max(s.tall * 0.5)) } else { across };
        across.max(s.tall * m).max(s.floor * 1.25) * r * (1.0 + s.rough * 1.4) + 0.5
    }

    /// How high over its centre line the roof of a tube of radius `r` can
    /// rise, in its biggest room: what an event keeps under the ground.
    pub fn rise(&self, r: f32) -> f32 {
        self.shape.tall * self.pacing.swell * r * (1.0 + self.shape.rough * 1.1)
    }

    /// How open the passage is at `c` on its centre line: from `squeeze` in
    /// the narrows to `swell` in a room.
    pub fn pace(&self, c: Vec3, seed: u32) -> f32 {
        let p = &self.pacing;
        if (p.swell - p.squeeze).abs() < 1e-3 {
            return p.squeeze;
        }
        let f = 1.0 / p.every;
        let n = perlin3(c.x * f, c.y * f * 0.5, c.z * f, seed ^ 0x9ace) * 0.85 + perlin3(c.x * f * 2.7, 3.3, c.z * f * 2.7, seed ^ 0x51) * 0.25;
        let mut t = (n * 0.75 + 0.5).clamp(0.0, 1.0);
        if p.rooms > 0.0 {
            let at = 0.5 + p.rooms * 0.2;
            t = smoothstep(at - 0.12, at + 0.12, t);
        }
        p.squeeze + (p.swell - p.squeeze) * t
    }
}

/// Where a point lies in a cave tube's section: `None` outside the reach of
/// the segment, else (how far inside the wall it is, below 1 is hollow; how
/// high above the floor it is, metres).
#[derive(Clone, Copy, Debug)]
pub struct At {
    /// The wall's measure: below 1 the point is in the hollow.
    pub e: f32,
    /// Metres above the floor (negative: in the rock under it).
    pub up: f32,
    /// Metres across from the centre line, after the lean.
    pub across: f32,
    /// The section's half-width there, metres.
    pub half: f32,
}

/// The most `perlin3` gives either way, with a little to spare.
const PERLIN_MAX: f32 = 1.2;

/// How far a kind's wall wanders at `p`, as a share of its section.
fn wander(s: &CaveShapeRt, p: Vec3, seed: u32) -> f32 {
    let g = s.grain;
    s.rough * (perlin3(p.x * g, p.y * g, p.z * g, seed) * 0.75 + perlin3(p.x * g * 2.3 + 7.1, p.y * g * 2.3, p.z * g * 2.3, seed ^ 0x77) * 0.35)
}

/// A tube with what every point measured against it needs, worked out once.
///
/// Measuring is what a cave column's time goes on: a hall is dozens of short
/// segments over one another, each with a reach of tens of metres, and the
/// wall's noise and the pacing are five Perlin lookups. So a point is tried
/// first against bounds that need no noise, the noise is looked up once a
/// point rather than once a tube, and the pacing of a level tube once a
/// column. The hollow is the same to the voxel as measuring in full
/// (`carving_with_bounds_changes_nothing`).
#[derive(Clone, Copy)]
pub(super) struct Seg<'a> {
    pub t: &'a Tube,
    pub k: &'a Cave,
    pub upright: bool,
    /// Both ends at one height: the nearest point on it, and so the pacing,
    /// is the same all the way up a column.
    level: bool,
    pub side: Vec2,
    pub reach: f32,
    /// The most the wall's noise can add or take away.
    noise: f32,
    /// The most the pacing opens it.
    swell: f32,
    /// How open the passage is at its two ends: the nearest point of a
    /// short segment is one of them for most of the columns it reaches.
    paces: [f32; 2],
}

impl<'a> Seg<'a> {
    fn new(t: &'a Tube, k: &'a Cave, seed: u32) -> Seg<'a> {
        let bare = Seg::bare(t, k);
        if t.laid {
            return bare;
        }
        Seg { paces: [k.pace(t.a, seed), k.pace(t.a + (t.b - t.a), seed)], ..bare }
    }

    /// Without the pacing at its ends, for measuring a point or two.
    fn bare(t: &'a Tube, k: &'a Cave) -> Seg<'a> {
        let dir = Vec2::new(t.b.x - t.a.x, t.b.z - t.a.z).normalize_or_zero();
        Seg { t, k, upright: upright(t), level: t.a.y == t.b.y, side: Vec2::new(-dir.y, dir.x), reach: k.reach(t), noise: k.shape.rough * 1.1 * PERLIN_MAX, swell: if t.laid { 1.0 } else { k.pacing.swell }, paces: [f32::NAN; 2] }
    }

    /// `Cave::pace` at `c`, a point of this tube's centre line.
    fn pace(&self, c: Vec3, seed: u32) -> f32 {
        if self.t.laid {
            1.0
        } else if c == self.t.a {
            self.paces[0]
        } else if c == self.t.a + (self.t.b - self.t.a) {
            self.paces[1]
        } else {
            self.k.pace(c, seed)
        }
    }

    /// The point of the centre line `p` is measured from. On a laid tube it
    /// is the point over or under `p`, so a climbing floor lies on the line
    /// it was laid along whatever the radius.
    pub fn centre(&self, p: Vec3) -> Vec3 {
        let (a, b) = (self.t.a, self.t.b);
        if !self.t.laid || self.upright {
            return crate::util::seg_near3(a, b, p).0;
        }
        let flat = |p: Vec3| Vec3::new(p.x, 0.0, p.z);
        let mut c = a + (b - a) * crate::util::seg_near3(flat(a), flat(b), flat(p)).1;
        let run = flat(b - a);
        if !self.level && !self.k.shape.vault && run.length_squared() > 1e-6 {
            // The round end past the top of a climb goes on climbing. Level,
            // it would cut a ledge into the floor of the next stretch.
            let uphill = if b.y > a.y { run } else { -run };
            let past = flat(p - c).dot(uphill.normalize()).max(0.0);
            c.y += past * (b.y - a.y).abs() / run.length();
        }
        c
    }

    /// How far across the passage `d` (from `centre`) lies, `up` metres over
    /// the floor: along the lean of the strata, and round a laid tube's end.
    fn across(&self, d: Vec3, up: f32) -> f32 {
        let across = Vec2::new(d.x, d.z).dot(self.side) - self.k.shape.tilt * up;
        if !self.t.laid {
            return across;
        }
        let along = Vec2::new(d.x, d.z).dot(Vec2::new(self.side.y, -self.side.x));
        if self.k.shape.vault {
            // A flat end: a step past it is past the wall.
            return if along.abs() > 1e-3 { across.abs().max(self.k.shape.wide * self.t.r * (1.0 + along.abs())) } else { across };
        }
        across.hypot(along)
    }

    /// The heights at (x, z) between which the hollow, or its skin, `lim`
    /// times the section at most, can lie. For a level tube the section is
    /// solved for them; for the rest it is the tube's whole reach.
    fn rows(&self, x: f32, z: f32, lim: f32, seed: u32) -> Option<(f32, f32)> {
        let t = self.t;
        if self.upright || !self.level || self.k.shape.vault {
            return Some((t.a.y.min(t.b.y) - self.reach - 1.0, t.a.y.max(t.b.y) + self.reach + 1.0));
        }
        let (s, r, p) = (&self.k.shape, t.r, Vec3::new(x, t.a.y, z));
        let c = crate::util::seg_near3(t.a, t.b, p).0;
        let (floor, tilt) = (s.floor * r, s.tilt);
        let at0 = Vec2::new(x - c.x, z - c.z).dot(self.side) - tilt * floor;
        let w = lim * (1.0 + self.noise) * 1.001;
        let solve = |m: f32| -> Option<(f32, f32)> {
            let (h, v) = (s.wide * r * m, (s.tall * r * m).max(floor * 1.2));
            // ((at0 - tilt y) / h)^2 + (y / v)^2 = w^2
            let a = (tilt / h).powi(2) + 1.0 / (v * v);
            let b = at0 * tilt / (h * h);
            let q = b * b - a * ((at0 / h).powi(2) - w * w);
            // The strip under the floor the skin paints, wherever the
            // passage is over it.
            let strip = (at0 + tilt * floor).abs() < h * w + tilt.abs();
            let under = -floor - 0.61;
            match (q > 0.0).then(|| q.sqrt()) {
                Some(q) => Some(((b - q) / a, (b + q) / a)).map(|(lo, hi)| if strip { (under, hi.max(-floor)) } else { (lo.max(under), hi) }),
                None => strip.then_some((under, -floor)),
            }
        };
        // Against its biggest room first, which needs no pacing.
        solve(self.swell)?;
        let (lo, hi) = solve(self.pace(c, seed))?;
        (lo < hi).then_some((c.y + lo - 0.01, c.y + hi + 0.01))
    }

    /// Whether the column at (x, z) can be in the hollow of a level tube or
    /// its skin, `lim` times the section at most, at any height.
    fn column(&self, x: f32, z: f32, lim: f32) -> bool {
        let flat = |p: Vec3| Vec3::new(p.x, 0.0, p.z);
        let c = crate::util::seg_near3(flat(self.t.a), flat(self.t.b), Vec3::new(x, 0.0, z)).0;
        let d = Vec2::new(x - c.x, z - c.z);
        if d.length_squared() > self.reach * self.reach {
            return false;
        }
        if self.upright || !self.level {
            return true;
        }
        let (s, r) = (&self.k.shape, self.t.r * self.swell);
        let w = lim * (1.0 + self.noise);
        let lean = s.tilt * (s.tall * r * w + s.floor * self.t.r);
        let across = d.dot(self.side);
        across > lean.min(0.0) - s.wide * r * w - 1.0 && across < lean.max(0.0) + s.wide * r * w + 1.0
    }

    /// Measure `p`, or None where it is past `lim` times the section.
    /// `noise` is the wall's wander at `p` and `pace` how open the passage
    /// is at a point of its centre line; each is asked for only if needed.
    fn at(&self, p: Vec3, lim: f32, noise: impl FnOnce() -> f32, pace: impl FnOnce(Vec3) -> f32) -> Option<At> {
        let (t, k) = (self.t, self.k);
        let c = self.centre(p);
        let d = p - c;
        if d.length_squared() > self.reach * self.reach {
            return None;
        }
        let s = &k.shape;
        // Slack for rounding, so a bound never settles a close call.
        let (most, least) = ((1.0 + self.noise) * 1.001, (1.0 - self.noise) * 0.999);
        if self.upright {
            // A shaft: round and rough, down to the passage it opens into and
            // no further. Measured sideways only, it went on down past its foot
            // by the whole of its reach, a well under the passage's floor.
            let flat = Vec2::new(d.x, d.z).length();
            if flat > t.r.max(0.1) * lim * most {
                return None;
            }
            let r = t.r * (1.0 + noise());
            let below = t.a.y.min(t.b.y) - p.y;
            let e = if below > 0.0 { flat / r.max(0.1) + 1.0 + below } else { flat / r.max(0.1) };
            // A laid shaft stops at its head too, in the floor it opens in.
            let e = if t.laid && d.y > 0.0 { e.max(1.0 + d.y) } else { e };
            return (e < lim).then_some(At { e, up: d.y + t.r, across: flat, half: r });
        }
        let floor = -s.floor * t.r;
        let up = d.y - floor;
        // Under the floor is rock whatever the ellipse says.
        if up < 0.0 && 1.0 - up >= lim {
            return None;
        }
        let across = self.across(d, up);
        let widest = t.r * self.swell * lim * most;
        if across.abs() > s.wide * widest || d.y > s.tall * widest {
            return None;
        }
        let m = pace(c);
        let up_r = s.tall * t.r * m;
        let vr = if d.y > 0.0 { up_r } else { up_r.max(s.floor * t.r * 1.2) };
        let mut half = s.wide * t.r * m;
        if s.bench > 0.0 && up < (up_r - floor) * s.bench_at {
            half *= 1.0 - s.bench;
        }
        let rise = if s.vault { d.y.max(0.0) } else { d.y };
        let section = ((across / half).powi(2) + (rise / vr).powi(2)).sqrt();
        if section > lim * most {
            return None;
        }
        let e = if section < lim * least && lim.is_finite() { section } else { section / (1.0 + noise()) };
        let e = if up < 0.0 { e.max(1.0 + (-up)) } else { e };
        (e < lim).then_some(At { e, up, across, half })
    }

    /// The half-width of the section and how far across `p` lies, for the
    /// floor under a passage: what `at` gives whether or not it is hollow.
    fn under(&self, p: Vec3, pace: impl FnOnce(Vec3) -> f32) -> Option<(f32, f32, f32)> {
        let (t, s) = (self.t, &self.k.shape);
        let c = self.centre(p);
        let d = p - c;
        if d.length_squared() > self.reach * self.reach {
            return None;
        }
        let floor = -s.floor * t.r;
        let up = d.y - floor;
        let m = pace(c);
        let mut half = s.wide * t.r * m;
        if s.bench > 0.0 && up < (s.tall * t.r * m - floor) * s.bench_at {
            half *= 1.0 - s.bench;
        }
        Some((up, self.across(d, up), half))
    }
}

/// Measure `p` against tube `t` of kind `k`.
pub fn at(t: &Tube, k: &Cave, p: Vec3, seed: u32) -> Option<At> {
    Seg::bare(t, k).at(p, f32::INFINITY, || wander(&k.shape, p, seed), |c| if t.laid { 1.0 } else { k.pace(c, seed) })
}

/// The wall's wander at every voxel of a chunk, looked up once each and only
/// where a wall is near: one grid for each kind present.
struct Noises {
    n: usize,
    kinds: Vec<(*const Cave, Vec<f32>)>,
}

impl Noises {
    fn slot(&mut self, k: &Cave) -> usize {
        if let Some(i) = self.kinds.iter().position(|(p, _)| std::ptr::eq(*p, k)) {
            return i;
        }
        self.kinds.push((k, vec![f32::NAN; self.n]));
        self.kinds.len() - 1
    }
}

/// Carve the cave tubes among `tubes` out of a padded chunk, paint their
/// walls and floors, and grow their formations. Tubes without a kind are
/// left for `column::carve_tubes`.
/// True when it set any solid voxel (a formation).
pub fn carve(tubes: &[Tube], caves: &[Cave], mouths: &[Vec3], ground: &dyn Fn(f32, f32) -> f32, v: &mut [Mat], dims: [usize; 3], o: Vec3, vsize: f32, seed: u32) -> bool {
    let [nx, ny, nz] = dims;
    let idx = |x: usize, y: usize, z: usize| (y * nz + z) * nx + x;
    let ours: Vec<Seg> = tubes.iter().filter_map(|t| of(caves, t).map(|k| Seg::new(t, k, seed))).collect();
    if ours.is_empty() {
        return false;
    }
    let range = |lo: f32, hi: f32, o: f32, n: usize| -> (usize, usize) {
        let a = ((lo - o) / vsize).floor().max(0.0) as usize;
        let b = (((hi - o) / vsize).ceil().max(0.0) as usize).min(n);
        (a, b)
    };
    let centre = |x: usize, y: usize, z: usize| o + (Vec3::new(x as f32, y as f32, z as f32) + 0.5) * vsize;
    let mut noises = Noises { n: v.len(), kinds: Vec::new() };
    // The hollow.
    for s in &ours {
        let (t, k) = (s.t, s.k);
        let r = s.reach;
        let (lo, hi) = (t.a.min(t.b) - Vec3::splat(r), t.a.max(t.b) + Vec3::splat(r));
        let (x0, x1) = range(lo.x, hi.x, o.x, nx);
        let (y0, y1) = range(lo.y, hi.y, o.y, ny);
        let (z0, z1) = range(lo.z, hi.z, o.z, nz);
        if x0 >= x1 || y0 >= y1 || z0 >= z1 {
            continue;
        }
        let slot = noises.slot(k);
        let noise = &mut noises.kinds[slot].1;
        for z in z0..z1 {
            for x in x0..x1 {
                let q = centre(x, 0, z);
                if !s.column(q.x, q.z, 1.0) {
                    continue;
                }
                let Some((lo, hi)) = s.rows(q.x, q.z, 1.0, seed) else { continue };
                let (ya, yb) = range(lo, hi, o.y, ny);
                let (mut pace, mut land) = (None, None);
                for y in y0.max(ya)..y1.min(yb) {
                    let i = idx(x, y, z);
                    if v[i] == AIR {
                        continue;
                    }
                    let p = centre(x, y, z);
                    if s.at(p, 1.0, || kept(&mut noise[i], || wander(&k.shape, p, seed)), |c| paced(s, &mut pace, c, seed)).is_some()
                        && (s.upright || p.y < *land.get_or_insert_with(|| ground(p.x, p.z)) - ROOF_KEEP || (round(t, p, seed) && may_open(t, p, mouths, ground)))
                    {
                        v[i] = AIR;
                    }
                }
            }
        }
    }
    // The skin: the rock round the hollow takes the kind's wall (or the
    // tube's own), the top of the floor its floor, the roof the tube's
    // lining. After every tube is carved, so no skin fills another tube.
    for s in &ours {
        let (t, k) = (s.t, s.k);
        let wall = if t.wall != 0 { t.wall } else { k.wall };
        if wall == 0 && k.floor == 0 && t.lining == 0 {
            continue;
        }
        let r = s.reach + 1.0;
        let (lo, hi) = (t.a.min(t.b) - Vec3::splat(r), t.a.max(t.b) + Vec3::splat(r));
        let (x0, x1) = range(lo.x, hi.x, o.x, nx);
        let (y0, y1) = range(lo.y, hi.y, o.y, ny);
        let (z0, z1) = range(lo.z, hi.z, o.z, nz);
        if x0 >= x1 || y0 >= y1 || z0 >= z1 {
            continue;
        }
        let skin = (0.75 / t.r.max(1.0)).max(0.12);
        let slot = noises.slot(k);
        let noise = &mut noises.kinds[slot].1;
        for z in z0..z1 {
            for x in x0..x1 {
                let q = centre(x, 0, z);
                if !s.column(q.x, q.z, 1.0 + skin) {
                    continue;
                }
                let Some((lo, hi)) = s.rows(q.x, q.z, 1.0 + skin, seed) else { continue };
                let (ya, yb) = range(lo, hi, o.y, ny);
                let mut pace = None;
                for y in y0.max(ya)..y1.min(yb) {
                    let i = idx(x, y, z);
                    if v[i] == AIR {
                        continue;
                    }
                    let p = centre(x, y, z);
                    if s.upright {
                        let Some(a) = at(t, k, p, seed) else { continue };
                        if a.up < 0.0 && a.up > -0.6 && (a.across / a.half).abs() < 1.0 + skin {
                            if k.floor != 0 && a.up > -0.3 {
                                v[i] = k.floor;
                            } else if wall != 0 {
                                v[i] = wall;
                            }
                        } else if a.e < 1.0 + skin && a.up >= 0.0 && wall != 0 {
                            v[i] = wall;
                        }
                        continue;
                    }
                    let up = p.y - s.centre(p).y + k.shape.floor * t.r;
                    if up <= -0.6 {
                        continue;
                    }
                    if up < 0.0 {
                        if let Some((up, across, half)) = s.under(p, |c| paced(s, &mut pace, c, seed)) {
                            if (across / half).abs() < 1.0 + skin {
                                if k.floor != 0 && up > -0.3 {
                                    v[i] = k.floor;
                                } else if wall != 0 {
                                    v[i] = wall;
                                }
                            }
                        }
                        continue;
                    }
                    let Some(a) = s.at(p, 1.0 + skin, || kept(&mut noise[i], || wander(&k.shape, p, seed)), |c| paced(s, &mut pace, c, seed)) else { continue };
                    let roof = a.up > t.r * (k.shape.floor + 0.45);
                    // A vault just under the turf doesn't show through it.
                    if k.shape.vault && a.up > t.r * k.shape.floor && a.across.abs() < a.half && p.y > ground(p.x, p.z) - 0.5 {
                        continue;
                    }
                    if t.lining != 0 && roof && (wall == 0 || perlin3(p.x * 0.22, p.y * 0.22, p.z * 0.22, 9101) > 0.05) {
                        v[i] = t.lining;
                    } else if wall != 0 {
                        v[i] = wall;
                    }
                }
            }
        }
    }
    let grown = grow(&ours, ground, v, dims, o, vsize, seed);
    super::cave_bays::build(&ours, ground, v, dims, o, vsize, seed) || grown
}

/// `at`, once looked up kept there (NaN: not yet).
fn kept(at: &mut f32, f: impl FnOnce() -> f32) -> f32 {
    if at.is_nan() {
        *at = f();
    }
    *at
}

/// How open `s` is at `c`: the same all the way up a column for a level
/// tube, so kept in `column` there.
fn paced(s: &Seg, column: &mut Option<f32>, c: Vec3, seed: u32) -> f32 {
    if !s.level {
        return s.pace(c, seed);
    }
    *column.get_or_insert_with(|| s.pace(c, seed))
}

/// Whether the cave of tube `t` may open to the sky at `p`: near one of its
/// mouths, or where its line runs in the open air (through a tower, out of
/// a cliff). Anywhere else it keeps `ROOF_KEEP` of rock over it even where
/// the plain bore would have broken through: a cave meets the sky only at
/// its mouths and the skylights an event asks for.
fn may_open(t: &Tube, p: Vec3, mouths: &[Vec3], ground: &dyn Fn(f32, f32) -> f32) -> bool {
    let (c, _) = crate::util::seg_near3(t.a, t.b, p);
    ground(c.x, c.z) <= c.y + t.r * 0.5 || mouths.iter().any(|m| m.distance_squared(c) < MOUTH_M * MOUTH_M)
}

/// How far back from a mouth a cave may still open to the sky, metres: a
/// lava tube's line climbs to the surface over its last 18 m.
const MOUTH_M: f32 = 24.0;

/// The open ends of the cave tubes of a kind: an end no other passage
/// carries on from. Skylight shafts are left out both ways (they open by
/// being upright).
pub fn mouths(tubes: &[Tube]) -> Vec<Vec3> {
    let lying: Vec<&Tube> = tubes.iter().filter(|t| !upright(t)).collect();
    let joined = |q: Vec3, me: usize| lying.iter().enumerate().any(|(i, o)| i != me && (o.a.distance_squared(q) < 0.25 || o.b.distance_squared(q) < 0.25 || crate::util::seg_near3(o.a, o.b, q).0.distance_squared(q) < (o.r * 0.5).powi(2)));
    let mut out = Vec::new();
    for (i, t) in lying.iter().enumerate() {
        if t.cave == 0 {
            continue;
        }
        for q in [t.a, t.b] {
            if !joined(q, i) {
                out.push(q);
            }
        }
    }
    out
}

/// Rock kept over a cave's swells, metres: a room opening out under shallow
/// ground stops this far under the surface rather than breaking through it.
/// Where the plain round bore would reach the surface (a mouth) it still does.
const ROOF_KEEP: f32 = 1.2;

/// The plain round bore's own test (`column::carve_tubes`): what a tube's
/// mouths and the ground over them were made by.
fn round(t: &Tube, p: Vec3, seed: u32) -> bool {
    let (c, _) = crate::util::seg_near3(t.a, t.b, p);
    let wall = t.r * (1.0 + 0.18 * perlin3(p.x * 0.35, p.y * 0.35, p.z * 0.35, seed));
    p.distance_squared(c) < wall * wall && p.y > c.y - t.r * 0.55
}

/// The tubes one column of the world can be in the hollow of, all of one
/// kind, with their pacing there.
struct Stack<'a> {
    x: f32,
    z: f32,
    segs: Vec<(Seg<'a>, std::cell::Cell<Option<f32>>)>,
    seed: u32,
}

impl<'a> Stack<'a> {
    fn new(ours: &[Seg<'a>], x: f32, z: f32, seed: u32) -> Stack<'a> {
        Stack { x, z, segs: ours.iter().filter(|s| s.column(x, z, 1.0)).map(|s| (*s, Default::default())).collect(), seed }
    }

    fn hollow(&self, y: f32) -> bool {
        let p = Vec3::new(self.x, y, self.z);
        let mut noise = f32::NAN;
        self.segs.iter().any(|(s, pace)| {
            let mut held = pace.get();
            let hit = s.at(p, 1.0, || kept(&mut noise, || wander(&s.k.shape, p, self.seed)), |c| paced(s, &mut held, c, self.seed)).is_some();
            pace.set(held);
            hit
        })
    }

    /// The floor and roof in the hollow round height `y`, scanning at
    /// `step`: None where it is not hollow there.
    fn span(&self, y: f32, step: f32) -> Option<(f32, f32)> {
        if !self.hollow(y) {
            return None;
        }
        let mut lo = y;
        for _ in 0..200 {
            if !self.hollow(lo - step) {
                break;
            }
            lo -= step;
        }
        let mut hi = y;
        for _ in 0..200 {
            if !self.hollow(hi + step) {
                break;
            }
            hi += step;
        }
        Some((lo - step * 0.5, hi + step * 0.5))
    }
}

fn unit(h: u32, k: u32) -> f32 {
    (crate::world::noise::hash32(h ^ k.wrapping_mul(0x9e37_79b9)) & 0xffff) as f32 / 65535.0
}

/// Formations: for each kind's growths, a jittered grid over the chunk and
/// a margin round it; each point that falls in a hollow under solid rock
/// grows what its kind says, written into air only.
fn grow(ours: &[Seg], ground: &dyn Fn(f32, f32) -> f32, v: &mut [Mat], dims: [usize; 3], o: Vec3, vsize: f32, seed: u32) -> bool {
    let mut any = false;
    let [nx, ny, nz] = dims;
    let idx = |x: usize, y: usize, z: usize| (y * nz + z) * nx + x;
    let size = Vec3::new(nx as f32, ny as f32, nz as f32) * vsize;
    let (cmin, cmax) = (o, o + size);
    // The kinds present, each once.
    let mut kinds: Vec<&Cave> = Vec::new();
    for s in ours {
        if !kinds.iter().any(|c| std::ptr::eq(*c, s.k)) {
            kinds.push(s.k);
        }
    }
    let step = vsize.max(0.25);
    for k in &kinds {
        let mine: Vec<Seg> = ours.iter().copied().filter(|s| std::ptr::eq(s.k, *k) && !s.upright).collect();
        // A growth fills no further than from its floor to its roof, so a
        // chunk over or under every hollow has none.
        if !mine.iter().any(|s| s.t.a.y.min(s.t.b.y) - s.reach - 1.5 < cmax.y && s.t.a.y.max(s.t.b.y) + s.reach + 1.5 > cmin.y) {
            continue;
        }
        let kseed = crate::world::noise::hash32(seed ^ (k.name.len() as u32).wrapping_mul(0x85eb) ^ k.name.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32)));
        for (gi, g) in k.grows.iter().enumerate() {
            let gseed = crate::world::noise::hash32(kseed ^ (gi as u32 + 1).wrapping_mul(0x27d4_eb2d));
            let margin = g.radius[1] * 1.6 + 0.5 + if g.form == Form::Boulder { g.length[1] } else { 0.0 };
            let (gx0, gx1) = (((cmin.x - margin) / g.spacing).floor() as i32, ((cmax.x + margin) / g.spacing).ceil() as i32);
            let (gz0, gz1) = (((cmin.z - margin) / g.spacing).floor() as i32, ((cmax.z + margin) / g.spacing).ceil() as i32);
            for gz in gz0..gz1 {
                for gx in gx0..gx1 {
                    let h = hash2(gx, gz, gseed);
                    if unit(h, 1) >= g.chance {
                        continue;
                    }
                    let q = Vec2::new((gx as f32 + unit(h, 2)) * g.spacing, (gz as f32 + unit(h, 3)) * g.spacing);
                    // The tube it is in: the nearest by its centre line.
                    let near = mine.iter().filter_map(|s| {
                        let (t, c) = (s.t, s.k);
                        let (cp, _) = crate::util::seg_near3(t.a, t.b, Vec3::new(q.x, (t.a.y + t.b.y) * 0.5, q.y));
                        let d = Vec2::new(cp.x - q.x, cp.z - q.y).length();
                        (d < s.reach).then_some((t, c, cp, d))
                    });
                    let Some((t, c, cp, _)) = near.min_by(|a, b| a.3.total_cmp(&b.3)) else { continue };
                    // Probe at the centre line's height, then a little up.
                    let probe = [cp.y, cp.y + t.r * 0.5, cp.y - t.r * c.shape.floor * 0.5];
                    let stack = Stack::new(&mine, q.x, q.y, seed);
                    let Some((floor, roof)) = probe.iter().find_map(|&y| stack.span(y, step)) else { continue };
                    let gap = roof - floor;
                    if gap < 1.0 {
                        continue;
                    }
                    // Only under rock: not under a skylight or out of a mouth.
                    if ground(q.x, q.y) < roof + 1.0 {
                        continue;
                    }
                    // How far across the passage it stands, for the walkway.
                    let Some(a) = at(t, c, Vec3::new(q.x, floor + 0.3, q.y), seed) else { continue };
                    let walkway = (a.across / a.half).abs() < g.walk;
                    let len = g.length[0] + (g.length[1] - g.length[0]) * unit(h, 4);
                    let rad = g.radius[0] + (g.radius[1] - g.radius[0]) * unit(h, 5);
                    let lean = Vec2::new(unit(h, 6) - 0.5, unit(h, 7) - 0.5) * 0.25;
                    let shape: Shape = match g.form {
                        Form::Boulder => {
                            if walkway {
                                continue;
                            }
                            Shape::Boulder { r: len.max(0.4) * 0.5, squash: 0.55 + 0.3 * unit(h, 8) }
                        }
                        Form::Hang => {
                            let max = if walkway { (gap - g.headroom).max(0.0) } else { gap * 0.6 };
                            let l = len.min(max);
                            if l < 0.3 {
                                continue;
                            }
                            Shape::Drip { hang: l, stand: 0.0, column: false }
                        }
                        Form::Drip => {
                            let mut hang = len.min(gap * 0.75);
                            let mut stand = if walkway { 0.0 } else { len * g.stand };
                            let column = !walkway && hang + stand > gap * 0.8;
                            if walkway {
                                hang = hang.min((gap - g.headroom).max(0.0));
                            }
                            if column {
                                hang = gap;
                                stand = 0.0;
                            } else {
                                stand = stand.min(gap - hang - 0.4).max(0.0);
                            }
                            if hang < 0.3 && stand < 0.3 {
                                continue;
                            }
                            Shape::Drip { hang, stand, column }
                        }
                    };
                    // The box it fills, clipped to the chunk.
                    let reach = rad * 1.8 + if let Shape::Boulder { r, .. } = shape { r * 1.4 } else { 0.0 };
                    let (lo, hi) = (Vec3::new(q.x - reach, floor - 0.5, q.y - reach), Vec3::new(q.x + reach, roof + 0.5, q.y + reach));
                    if hi.x < cmin.x || lo.x > cmax.x || hi.z < cmin.z || lo.z > cmax.z || hi.y < cmin.y || lo.y > cmax.y {
                        continue;
                    }
                    let cell = |m: f32, o: f32, n: usize| ((m - o) / vsize).floor().clamp(0.0, n as f32) as usize;
                    let (x0, x1) = (cell(lo.x, o.x, nx), cell(hi.x, o.x, nx) + 1);
                    let (y0, y1) = (cell(lo.y, o.y, ny), cell(hi.y, o.y, ny) + 1);
                    let (z0, z1) = (cell(lo.z, o.z, nz), cell(hi.z, o.z, nz) + 1);
                    for y in y0..y1.min(ny) {
                        for z in z0..z1.min(nz) {
                            for x in x0..x1.min(nx) {
                                let i = idx(x, y, z);
                                if v[i] != AIR {
                                    continue;
                                }
                                let p = o + (Vec3::new(x as f32, y as f32, z as f32) + 0.5) * vsize;
                                if shape.holds(p, q, floor, roof, rad, lean, seed ^ h) {
                                    v[i] = g.mat;
                                    any = true;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    any
}

#[derive(Clone, Copy, Debug)]
enum Shape {
    /// A stalactite `hang` m down from the roof, a stalagmite `stand` m up
    /// from the floor; a column fills the whole gap.
    Drip { hang: f32, stand: f32, column: bool },
    /// A fallen block on the floor.
    Boulder { r: f32, squash: f32 },
}

impl Shape {
    fn holds(&self, p: Vec3, q: Vec2, floor: f32, roof: f32, rad: f32, lean: Vec2, seed: u32) -> bool {
        let flat = |y: f32| {
            // Drips lean a little as they grow.
            let off = lean * (roof - y);
            Vec2::new(p.x, p.z).distance(q + off)
        };
        match *self {
            Shape::Drip { hang, stand, column } => {
                if column {
                    let t = ((p.y - floor) / (roof - floor)).clamp(0.0, 1.0);
                    // Flared at both ends, a waist toward the top.
                    let w = rad * (0.7 + 0.8 * (1.0 - t).powi(4) + 0.6 * t.powi(4));
                    let bump = 1.0 + 0.12 * perlin3(p.x * 2.0, p.y * 0.8, p.z * 2.0, seed);
                    return flat(p.y) < w * bump;
                }
                if hang > 0.0 && p.y > roof - hang && p.y < roof + 0.75 {
                    let t = ((roof - p.y) / hang).clamp(0.0, 1.0);
                    let w = rad * (1.0 - t).powf(0.85) + 0.06;
                    if flat(p.y) < w {
                        return true;
                    }
                }
                if stand > 0.0 && p.y < floor + stand && p.y > floor - 0.5 {
                    let t = ((p.y - floor) / stand).clamp(0.0, 1.0);
                    // Blunter than a stalactite, a wider foot.
                    let w = rad * 1.25 * (1.0 - t.powf(2.2)).max(0.0).sqrt() + 0.06 + 0.35 * rad * (1.0 - t).powi(4);
                    let d = Vec2::new(p.x, p.z).distance(q);
                    if d < w {
                        return true;
                    }
                }
                false
            }
            Shape::Boulder { r, squash } => {
                let c = Vec3::new(q.x, floor + r * squash * 0.55, q.y);
                let d = p - c;
                let n = 1.0 + 0.25 * perlin3(p.x * 1.3, p.y * 1.3, p.z * 1.3, seed);
                (d.x / r).powi(2) + (d.y / (r * squash)).powi(2) + (d.z / (r * 0.85)).powi(2) < n * n
            }
        }
    }
}

/// The cave tube nearest `p` (world metres) whose reach holds it, and its
/// kind: which cave a player or an animal is in. None out of every cave of
/// a kind.
pub fn nearest<'a>(w: &'a World, p: Vec3) -> Option<(&'a Tube, &'a Cave)> {
    let mut best: Option<(&Tube, &Cave, f32)> = None;
    for t in &w.tubes {
        let Some(k) = of(&w.caves, t) else { continue };
        let (c, _) = crate::util::seg_near3(t.a, t.b, p);
        let d = c.distance(p);
        if d < k.reach(t) && best.is_none_or(|b| d < b.2) {
            best = Some((t, k, d));
        }
    }
    best.map(|(t, k, _)| (t, k))
}

/// The library entry of the cave kind at `p`, if `p` is in one.
pub fn def_at(w: &World, p: Vec3) -> Option<&CaveDef> {
    let (_, k) = nearest(w, p)?;
    w.lib.caves.iter().find(|c| c.name == k.name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(shape: CaveShapeRt) -> Cave {
        Cave { name: "t".into(), shape, pacing: CavePacingRt { squeeze: 0.8, swell: 1.9, every: 34.0, rooms: 0.6 }, wall: 7, floor: 8, lining: 0, grows: Vec::new(), bays: None }
    }

    fn tube(a: Vec3, b: Vec3, r: f32) -> Tube {
        Tube { a, b, r, lining: 0, wall: 0, cave: 1, laid: false, along: 0.0 }
    }

    /// The bounds `Seg::at` tries first decide only what measuring in full
    /// would: the hollow of crossing level, sloped and upright tubes is the
    /// same to the voxel.
    #[test]
    fn carving_with_bounds_changes_nothing() {
        let shape = CaveShapeRt { wide: 1.0, tall: 1.25, floor: 0.55, tilt: 0.22, rough: 0.26, grain: 0.3, bench: 0.2, bench_at: 0.3, vault: false };
        let caves = [kind(shape)];
        let tubes = [
            tube(Vec3::new(2.0, 20.0, 4.0), Vec3::new(14.0, 20.0, 9.0), 3.0),
            tube(Vec3::new(8.0, 20.0, 2.0), Vec3::new(9.0, 20.0, 15.0), 4.5),
            tube(Vec3::new(1.0, 26.0, 12.0), Vec3::new(12.0, 19.0, 3.0), 2.0),
            tube(Vec3::new(6.0, 21.0, 6.0), Vec3::new(6.0, 44.0, 6.0), 1.6),
            Tube { laid: true, ..tube(Vec3::new(9.0, 28.0, 9.0), Vec3::new(14.0, 30.0, 13.0), 2.5) },
            Tube { laid: true, ..tube(Vec3::new(3.0, 17.0, 11.0), Vec3::new(6.0, 17.0, 13.0), 3.0) },
        ];
        let dims = [64usize, 96, 64];
        let (o, vsize, seed) = (Vec3::new(0.0, 12.0, 0.0), 0.25, 991);
        let mut v = vec![1 as Mat; dims[0] * dims[1] * dims[2]];
        carve(&tubes, &caves, &[], &|_, _| 40.0, &mut v, dims, o, vsize, seed);
        let mut hollow = 0;
        for y in 0..dims[1] {
            for z in 0..dims[2] {
                for x in 0..dims[0] {
                    let p = o + (Vec3::new(x as f32, y as f32, z as f32) + 0.5) * vsize;
                    let want = tubes.iter().any(|t| at(t, &caves[0], p, seed).is_some_and(|a| a.e < 1.0) && (upright(t) || p.y < 40.0 - ROOF_KEEP));
                    assert_eq!(v[(y * dims[2] + z) * dims[0] + x] == AIR, want, "at {p}");
                    hollow += want as usize;
                }
            }
        }
        assert!(hollow > 20_000, "{hollow}");
    }
}
