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
    pub grows: Vec<Grow>,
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
        CaveShapeRt { wide: s.wide.max(0.3), tall: s.tall.max(0.3), floor: s.floor.clamp(0.0, 0.95), tilt: s.tilt, rough: s.rough.max(0.0), grain: s.grain.max(0.01), bench: s.bench.clamp(0.0, 0.6), bench_at: s.bench_at.clamp(0.0, 1.0) }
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
    let caves = &mut cx.state.get::<Caves>().0;
    caves.push(Cave { name: def.name.clone(), shape: (&def.shape).into(), pacing: (&def.pacing).into(), wall, floor, grows });
    Ok(caves.len() as u16)
}

/// How high the roof of kind `k` (from `kind`) rises over its centre line,
/// per metre of radius: 1.1 for the plain round bore.
pub fn rise_per_m(cx: &mut EventCtx, k: u16) -> f32 {
    (k as usize).checked_sub(1).and_then(|i| cx.state.get::<Caves>().0.get(i).map(|c| c.rise(1.0))).unwrap_or(1.1)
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
    /// How far from its centre line a tube of radius `r` can be hollow.
    pub fn reach(&self, r: f32) -> f32 {
        let s = &self.shape;
        let m = self.pacing.swell;
        let across = s.wide * m + s.tilt.abs() * (s.tall * m + s.floor) * 1.1;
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

/// Measure `p` against tube `t` of kind `k`.
pub fn at(t: &Tube, k: &Cave, p: Vec3, seed: u32) -> Option<At> {
    let (c, _) = crate::util::seg_near3(t.a, t.b, p);
    let d = p - c;
    let reach = k.reach(t.r);
    if d.length_squared() > reach * reach {
        return None;
    }
    let s = &k.shape;
    let g = s.grain;
    let n = s.rough * (perlin3(p.x * g, p.y * g, p.z * g, seed) * 0.75 + perlin3(p.x * g * 2.3 + 7.1, p.y * g * 2.3, p.z * g * 2.3, seed ^ 0x77) * 0.35);
    if upright(t) {
        // A shaft: round and rough, down to the passage it opens into and
        // no further. Measured sideways only, it went on down past its foot
        // by the whole of its reach, a well under the passage's floor.
        let flat = Vec2::new(d.x, d.z).length();
        let r = t.r * (1.0 + n);
        let below = t.a.y.min(t.b.y) - p.y;
        let e = if below > 0.0 { flat / r.max(0.1) + 1.0 + below } else { flat / r.max(0.1) };
        return Some(At { e, up: d.y + t.r, across: flat, half: r });
    }
    let dir = Vec2::new(t.b.x - t.a.x, t.b.z - t.a.z).normalize_or_zero();
    let side = Vec2::new(-dir.y, dir.x);
    let m = k.pace(c, seed);
    let floor = -s.floor * t.r;
    let up_r = s.tall * t.r * m;
    let up = d.y - floor;
    let vr = if d.y > 0.0 { up_r } else { up_r.max(s.floor * t.r * 1.2) };
    let mut half = s.wide * t.r * m;
    if s.bench > 0.0 && up < (up_r - floor) * s.bench_at {
        half *= 1.0 - s.bench;
    }
    let across = Vec2::new(d.x, d.z).dot(side) - s.tilt * up;
    let e = ((across / half).powi(2) + (d.y / vr).powi(2)).sqrt() / (1.0 + n);
    // Under the floor is rock whatever the ellipse says.
    let e = if up < 0.0 { e.max(1.0 + (-up)) } else { e };
    Some(At { e, up, across, half })
}

/// Carve the cave tubes among `tubes` out of a padded chunk, paint their
/// walls and floors, and grow their formations. Tubes without a kind are
/// left for `column::carve_tubes`.
/// True when it set any solid voxel (a formation).
pub fn carve(tubes: &[Tube], caves: &[Cave], mouths: &[Vec3], ground: &dyn Fn(f32, f32) -> f32, v: &mut [Mat], dims: [usize; 3], o: Vec3, vsize: f32, seed: u32) -> bool {
    let [nx, ny, nz] = dims;
    let idx = |x: usize, y: usize, z: usize| (y * nz + z) * nx + x;
    let ours: Vec<(&Tube, &Cave)> = tubes.iter().filter_map(|t| of(caves, t).map(|k| (t, k))).collect();
    if ours.is_empty() {
        return false;
    }
    let range = |lo: f32, hi: f32, o: f32, n: usize| -> (usize, usize) {
        let a = ((lo - o) / vsize).floor().max(0.0) as usize;
        let b = (((hi - o) / vsize).ceil().max(0.0) as usize).min(n);
        (a, b)
    };
    let centre = |x: usize, y: usize, z: usize| o + (Vec3::new(x as f32, y as f32, z as f32) + 0.5) * vsize;
    // The hollow.
    for &(t, k) in &ours {
        let r = k.reach(t.r);
        let (lo, hi) = (t.a.min(t.b) - Vec3::splat(r), t.a.max(t.b) + Vec3::splat(r));
        let (x0, x1) = range(lo.x, hi.x, o.x, nx);
        let (y0, y1) = range(lo.y, hi.y, o.y, ny);
        let (z0, z1) = range(lo.z, hi.z, o.z, nz);
        for y in y0..y1 {
            for z in z0..z1 {
                for x in x0..x1 {
                    let i = idx(x, y, z);
                    if v[i] == AIR {
                        continue;
                    }
                    let p = centre(x, y, z);
                    if at(t, k, p, seed).is_some_and(|a| a.e < 1.0) && (upright(t) || p.y < ground(p.x, p.z) - ROOF_KEEP || (round(t, p, seed) && may_open(t, p, mouths, ground))) {
                        v[i] = AIR;
                    }
                }
            }
        }
    }
    // The skin: the rock round the hollow takes the kind's wall (or the
    // tube's own), the top of the floor its floor, the roof the tube's
    // lining. After every tube is carved, so no skin fills another tube.
    for &(t, k) in &ours {
        let wall = if t.wall != 0 { t.wall } else { k.wall };
        if wall == 0 && k.floor == 0 && t.lining == 0 {
            continue;
        }
        let r = k.reach(t.r) + 1.0;
        let (lo, hi) = (t.a.min(t.b) - Vec3::splat(r), t.a.max(t.b) + Vec3::splat(r));
        let (x0, x1) = range(lo.x, hi.x, o.x, nx);
        let (y0, y1) = range(lo.y, hi.y, o.y, ny);
        let (z0, z1) = range(lo.z, hi.z, o.z, nz);
        let skin = (0.75 / t.r.max(1.0)).max(0.12);
        for y in y0..y1 {
            for z in z0..z1 {
                for x in x0..x1 {
                    let i = idx(x, y, z);
                    if v[i] == AIR {
                        continue;
                    }
                    let p = centre(x, y, z);
                    let Some(a) = at(t, k, p, seed) else { continue };
                    if a.up < 0.0 && a.up > -0.6 && (a.across / a.half).abs() < 1.0 + skin {
                        if k.floor != 0 && a.up > -0.3 {
                            v[i] = k.floor;
                        } else if wall != 0 {
                            v[i] = wall;
                        }
                    } else if a.e < 1.0 + skin && a.up >= 0.0 {
                        let roof = !upright(t) && a.up > t.r * (k.shape.floor + 0.45);
                        let patch = perlin3(p.x * 0.22, p.y * 0.22, p.z * 0.22, 9101) > 0.05;
                        if t.lining != 0 && roof && (wall == 0 || patch) {
                            v[i] = t.lining;
                        } else if wall != 0 {
                            v[i] = wall;
                        }
                    }
                }
            }
        }
    }
    grow(&ours, ground, v, dims, o, vsize, seed)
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

/// Whether `p` is in the hollow of any of `ours`.
fn hollow(ours: &[(&Tube, &Cave)], p: Vec3, seed: u32) -> bool {
    ours.iter().any(|&(t, k)| at(t, k, p, seed).is_some_and(|a| a.e < 1.0))
}

/// The floor and roof over (x, z) in the hollow round height `y`, scanning
/// at `step`: None where it is not hollow there.
fn span(ours: &[(&Tube, &Cave)], x: f32, z: f32, y: f32, step: f32, seed: u32) -> Option<(f32, f32)> {
    if !hollow(ours, Vec3::new(x, y, z), seed) {
        return None;
    }
    let mut lo = y;
    for _ in 0..200 {
        if !hollow(ours, Vec3::new(x, lo - step, z), seed) {
            break;
        }
        lo -= step;
    }
    let mut hi = y;
    for _ in 0..200 {
        if !hollow(ours, Vec3::new(x, hi + step, z), seed) {
            break;
        }
        hi += step;
    }
    Some((lo - step * 0.5, hi + step * 0.5))
}

fn unit(h: u32, k: u32) -> f32 {
    (crate::world::noise::hash32(h ^ k.wrapping_mul(0x9e37_79b9)) & 0xffff) as f32 / 65535.0
}

/// Formations: for each kind's growths, a jittered grid over the chunk and
/// a margin round it; each point that falls in a hollow under solid rock
/// grows what its kind says, written into air only.
fn grow(ours: &[(&Tube, &Cave)], ground: &dyn Fn(f32, f32) -> f32, v: &mut [Mat], dims: [usize; 3], o: Vec3, vsize: f32, seed: u32) -> bool {
    let mut any = false;
    let [nx, ny, nz] = dims;
    let idx = |x: usize, y: usize, z: usize| (y * nz + z) * nx + x;
    let size = Vec3::new(nx as f32, ny as f32, nz as f32) * vsize;
    let (cmin, cmax) = (o, o + size);
    // The kinds present, each once.
    let mut kinds: Vec<&Cave> = Vec::new();
    for &(_, k) in ours {
        if !kinds.iter().any(|c| std::ptr::eq(*c, k)) {
            kinds.push(k);
        }
    }
    let step = vsize.max(0.25);
    for k in &kinds {
        let mine: Vec<(&Tube, &Cave)> = ours.iter().copied().filter(|(_, c)| std::ptr::eq(*c, *k)).filter(|(t, _)| !upright(t)).collect();
        if mine.is_empty() {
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
                    let near = mine.iter().filter_map(|&(t, c)| {
                        let (cp, _) = crate::util::seg_near3(t.a, t.b, Vec3::new(q.x, (t.a.y + t.b.y) * 0.5, q.y));
                        let d = Vec2::new(cp.x - q.x, cp.z - q.y).length();
                        (d < c.reach(t.r)).then_some((t, c, cp, d))
                    });
                    let Some((t, c, cp, _)) = near.min_by(|a, b| a.3.total_cmp(&b.3)) else { continue };
                    // Probe at the centre line's height, then a little up.
                    let probe = [cp.y, cp.y + t.r * 0.5, cp.y - t.r * c.shape.floor * 0.5];
                    let Some((floor, roof)) = probe.iter().find_map(|&y| span(&mine, q.x, q.y, y, step, seed)) else { continue };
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
        if d < k.reach(t.r) && best.is_none_or(|b| d < b.2) {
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
