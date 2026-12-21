use crate::library::{Base, Tag};
use crate::util::FxHashMap as HashMap;
use crate::world::chronicle::{EventCtx, Process};
use crate::world::fields::{Fields, Poi, Pos};
use crate::world::material::{AIR, KEEP_AIR};
use crate::world::route;
use crate::world::shape;
use glam::Vec2;
use serde::Deserialize;

/// One structure: a landing, a shrine, an anomaly.
#[derive(Deserialize, Debug)]
pub struct Place {
    structure: String,
    at: Pos,
    #[serde(default)]
    bearing: Option<f32>,
    #[serde(default)]
    face: Option<Pos>,
    #[serde(default, deserialize_with = "crate::library::record_mats")]
    slots: HashMap<String, String>,
    /// Years of neglect for decay.
    #[serde(default)]
    age: f32,
    #[serde(default)]
    poi: Option<String>,
    /// Hang it at this height above sea level (its anchor voxel there),
    /// whatever the ground: a rope bridge strung between two rock walls.
    #[serde(default)]
    height: Option<f32>,
    /// When it stands: hours of the day, only from afar, only close by
    /// (fields::When). The rest of the time its plot is empty.
    #[serde(default)]
    when: Option<crate::world::fields::When>,
}

impl Process for Place {
    fn apply(&self, cx: &mut EventCtx) -> Result<String, String> {
        let Place { structure, at, bearing, face, slots, age, poi, height, when } = self;
        let (seed, cause) = (cx.seed, cx.cause);
        let asked = cx.pos(at)?;
        let Some(d) = cx.lib.structure(structure) else {
            cx.warnings.push(format!("place: unknown structure {structure}"));
            return Ok("skipped".into());
        };
        let p = asked;
        let b = match (bearing, face, at) {
            (Some(b), _, _) => *b + 90.0 * cx.turn(at) as f32,
            (None, Some(t), _) => crate::util::bearing(cx.pos(t)? - p).to_degrees(),
            // Beside the race track: facing the road.
            (None, None, Pos::Along { along, .. }) => match &cx.track {
                Some(t) => crate::util::bearing(t.at(*along).0 - p).to_degrees(),
                None => 0.0,
            },
            // At a seat that knows which way it faces (a `shore` seat faces
            // inland, a `cove` one the open water): facing that way, so a
            // jetty runs out over the water from the shore.
            (None, None, Pos::Named(n)) => cx.seats.get(n).and_then(|s| s.1).unwrap_or(0.0),
            _ => 0.0,
        };
        // On settled water a land structure set down at fixed coordinates
        // whose middle the water now covers moves out to dry ground.
        let sd = &cx.lib.structures[d];
        let mut moved = String::new();
        let p = if height.is_none() && sd.base.is_none() && !sd.tagged(Tag::Bridge) {
            match out_of_water(cx, d, p, b) {
                Dry::Stays => p,
                Dry::Moved(q) => {
                    moved = format!("; moved {:.0} m out of the water", q.distance(p));
                    q
                }
                Dry::Nowhere => {
                    cx.warnings.push(format!("place {structure} at {:.0},{:.0}: stands in water, with no dry ground within {DRY_REACH:.0} m", p.x, p.y));
                    p
                }
            }
        } else {
            p
        };
        // A levelled structure given a height has its pad levelled there.
        let sd = &cx.lib.structures[d];
        let ground = height.filter(|_| sd.level && sd.base.is_none()).map(|h| cx.f.sea + h);
        let k = cx.place_on(d, p, b, slots, *age, seed, ground);
        if let (Some(k), Some(h)) = (k, height) {
            let lift = cx.lib.structures[d].anchor[1];
            cx.placed[k].origin[1] = ((cx.f.sea + h) * 4.0).round() as i32 - lift;
        }
        // A bridge meets the land and the road at both ends.
        let sd = &cx.lib.structures[d];
        let fit = match k {
            Some(k) if sd.base == Some(Base::Rim) && sd.tagged(Tag::Bridge) => fit_bridge(cx, k, height.is_none()),
            _ => String::new(),
        };
        if let (Some(k), Some(w)) = (k, when) {
            cx.when.push((k as u32, w.clone()));
        }
        cx.pois.push(Poi { name: poi.clone().unwrap_or(structure.clone()), pos: p, cause });
        Ok(format!("{structure} at {:.0},{:.0} facing {b:.0} deg{fit}{moved}", p.x, p.y))
    }
}

/// How far a land structure set down at fixed coordinates may move out of
/// the water, metres.
pub(super) const DRY_REACH: f32 = 8.0;

/// Where `out_of_water` puts a structure.
pub(super) enum Dry {
    /// Its middle is dry (or the water isn't settled): where it was asked for.
    Stays,
    /// Moved to here, the nearest point that puts its middle on dry ground.
    Moved(Vec2),
    /// In the water, with no dry ground within `DRY_REACH` m.
    Nowhere,
}

/// On settled water (`Fields::settled`), whether structure `def` put down
/// at `p` facing `bearing` has the middle of its footprint in a settled
/// river or lake, and if so the nearest spot within `DRY_REACH` m (rings half a
/// metre apart) that puts the middle on dry ground with a metre of dry
/// ground round it. The water is where nature put it; the structure goes
/// where people would have set it.
pub(super) fn out_of_water(cx: &EventCtx, def: usize, p: Vec2, bearing: f32) -> Dry {
    let f = &cx.f;
    if !f.settled {
        return Dry::Stays;
    }
    // What is meant to stand in or by the water stays: a natural feature
    // (a boulder, a nest in a bank), a mill on its race and weir, a lake's
    // marker, and anything holding water of its own (a spring's pools).
    let sd = &cx.lib.structures[def];
    if sd.tags.iter().any(|t| matches!(t.as_str(), "natural" | "mill" | "lake")) || sd.slots.iter().any(|(k, v)| k.contains("water") || v.contains("water")) {
        return Dry::Stays;
    }
    // The footprint's middle, as `EventCtx::place_on` lays the footprint.
    let size = crate::world::chronicle::compile_structure(cx.lib, def, &[]).size;
    let rot = (((bearing.rem_euclid(360.0) + 45.0) / 90.0) as u8) % 4;
    let (w, d) = shape::rotated_size(size, rot);
    let (ax, az) = shape::rotate(sd.anchor[0], sd.anchor[2], size, rot);
    let mid = |q: Vec2| Vec2::new(((q.x * 4.0).floor() as i32 - ax) as f32 + w as f32 * 0.5, ((q.y * 4.0).floor() as i32 - az) as f32 + d as f32 * 0.5) * 0.25;
    // Settled river and lake water only (`Fields::open_water`): ground under
    // the sea's level was under it in the old order too, and what stands
    // there was put there knowing it.
    let wet = |c: Vec2| c.x < 0.0 || c.y < 0.0 || c.x >= f.size || c.y >= f.size || f.open_water(f.idx(c.x, c.y));
    if !wet(mid(p)) {
        return Dry::Stays;
    }
    let dry = |c: Vec2| !wet(c) && [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y].iter().all(|&o| !wet(c + o));
    let mut r = 0.5;
    while r <= DRY_REACH + 1e-3 {
        let n = ((r * std::f32::consts::TAU / 0.5).ceil() as usize).max(8);
        let best = (0..n)
            .map(|k| {
                let a = k as f32 / n as f32 * std::f32::consts::TAU;
                p + Vec2::new(a.cos(), a.sin()) * r
            })
            .find(|&q| dry(mid(q)));
        if let Some(q) = best {
            return Dry::Moved(q);
        }
        r += 0.5;
    }
    Dry::Nowhere
}

/// One end of a bridge: where its tip is, which way is off the bridge, and
/// the voxel row whose bottom is its walking surface (above the origin).
struct Tip {
    at: Vec2,
    out: Vec2,
    row: i32,
    /// What its walking surface is made of, and the lowest solid under it:
    /// the surface and the wall of a landing's fill.
    deck: crate::world::material::Mat,
    foot: crate::world::material::Mat,
}

/// The ground just off a bridge tip: mean height over the 0.5 to 3 m beyond
/// it, across the deck's width, of cells that are not water. None if all are.
fn ground_off(f: &Fields, t: &Tip, hw: f32) -> Option<f32> {
    let side = Vec2::new(-t.out.y, t.out.x);
    let (mut sum, mut n) = (0.0, 0);
    for s in [0.5, 1.5, 2.5, 3.0] {
        for j in -2..=2 {
            let p = t.at + t.out * s + side * (hw * j as f32 / 2.0);
            if !route::wet(f, f.idx(p.x, p.y)) {
                sum += f.height(p.x, p.y);
                n += 1;
            }
        }
    }
    (n > 0).then(|| sum / n as f32)
}

/// How many degrees a bridge's axis (tip to tip) is off square to the water
/// it crosses, when that is more than 20. The water's line is the long axis
/// of its banks (water cells beside dry ones) within 25 m of either end of
/// the bridge; None where they don't run clearly one way (a lake, a bay).
fn off_square(f: &Fields, tips: &[Tip]) -> Option<f32> {
    let [a, .., b] = tips else { return None };
    let axis = (b.at - a.at).normalize_or_zero();
    let c = (a.at + b.at) * 0.5;
    let r = a.at.distance(b.at) * 0.5 + 25.0;
    let cell = f.size / f.n as f32;
    let wet = |x: i64, z: i64| x < 0 || z < 0 || x >= f.n as i64 || z >= f.n as i64 || route::wet(f, z as usize * f.n + x as usize);
    let (x0, z0) = (((c.x - r) / cell).floor() as i64, ((c.y - r) / cell).floor() as i64);
    let (x1, z1) = (((c.x + r) / cell).ceil() as i64, ((c.y + r) / cell).ceil() as i64);
    let mut bank = Vec::new();
    for z in z0..=z1 {
        for x in x0..=x1 {
            let p = Vec2::new((x as f32 + 0.5) * cell, (z as f32 + 0.5) * cell);
            if p.distance(c) <= r && wet(x, z) && [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|(dx, dz)| !wet(x + dx, z + dz)) {
                bank.push(p);
            }
        }
    }
    if bank.len() < 12 {
        return None;
    }
    let m = bank.iter().copied().sum::<Vec2>() / bank.len() as f32;
    let (mut sxx, mut sxz, mut szz) = (0.0f32, 0.0f32, 0.0f32);
    for p in &bank {
        let d = *p - m;
        sxx += d.x * d.x;
        sxz += d.x * d.y;
        szz += d.y * d.y;
    }
    // The covariance's eigenvalues and its main axis.
    let (tr, det) = (sxx + szz, sxx * szz - sxz * sxz);
    let disc = (tr * tr * 0.25 - det).max(0.0).sqrt();
    let (l1, l2) = (tr * 0.5 + disc, tr * 0.5 - disc);
    if l1 < 2.5 * l2.max(1e-3) {
        return None;
    }
    let along = if sxz.abs() > 1e-6 { Vec2::new(l1 - szz, sxz).normalize_or_zero() } else if sxx >= szz { Vec2::X } else { Vec2::Y };
    let off = axis.dot(along).abs().clamp(0.0, 1.0).asin().to_degrees();
    (off > 20.0).then_some(off)
}

/// The tips of placed structure `k`, a bridge whose long axis is local X or
/// Z (whichever is longer) with its deck centred on the anchor across it;
/// and the deck's half width, metres.
fn tips(cx: &EventCtx, k: usize) -> (Vec<Tip>, f32) {
    let pl = &cx.placed[k];
    let sd = &cx.lib.structures[pl.def];
    let sh = &cx.shapes[pl.shape];
    let size = sh.size;
    let along_z = size[2] >= size[0];
    let len = if along_z { size[2] } else { size[0] };
    let across = if along_z { sd.anchor[0] } else { sd.anchor[2] };
    let local = |a: i32, c: i32| if along_z { (c, a) } else { (a, c) };
    let world = |x: i32, z: i32| {
        let (rx, rz) = shape::rotate(x, z, size, pl.rot);
        Vec2::new((pl.origin[0] + rx) as f32 + 0.5, (pl.origin[2] + rz) as f32 + 0.5) * 0.25
    };
    let solid = |x: i32, y: i32, z: i32| !matches!(sh.get(x, y, z).0, AIR | KEEP_AIR);
    let (x0, z0) = local(sd.anchor[if along_z { 2 } else { 0 }], across);
    let centre = world(x0, z0);
    let mut out = Vec::new();
    let mut hw = 0.0f32;
    for a in [1, len - 2] {
        let (x, z) = local(a, across);
        // The walking surface: the first air above the first solid, from
        // the bottom of the column up.
        let mut seen = false;
        let mut row = None;
        for y in 0..size[1] {
            if solid(x, y, z) {
                seen = true;
            } else if seen {
                row = Some(y);
                break;
            }
        }
        let Some(row) = row else { continue };
        // The deck's width at the tip: solid in the row under the surface,
        // outward from the anchor each way.
        for dir in [-1, 1] {
            let mut c = across;
            loop {
                let (x, z) = local(a, c + dir);
                if !solid(x, row - 1, z) || (c - across).abs() > 32 {
                    break;
                }
                c += dir;
            }
            hw = hw.max(((c - across).abs() as f32 + 0.5) * 0.25);
        }
        let at = world(x, z);
        let deck = sh.get(x, row - 1, z).0;
        let foot = (0..row).map(|y| sh.get(x, y, z).0).find(|&m| !matches!(m, AIR | KEEP_AIR)).unwrap_or(deck);
        out.push(Tip { at, out: (at - centre).normalize_or_zero(), row, deck, foot });
    }
    (out, hw.clamp(1.0, 8.0))
}

/// The most a free bridge's lower bank is built up to meet its deck, metres.
/// Past this the higher bank is cut for the rest.
const SEAT_FILL: f32 = 3.5;

/// The deck height for a bridge set on its banks, from the ground off each
/// tip: level with the higher bank, so that end is never sunk in a cutting,
/// and the lower bank gets a walled approach. Where the banks differ by more
/// than `SEAT_FILL` the deck stands that far over the lower one.
fn seat_height(ground: &[f32]) -> f32 {
    let hi = ground.iter().copied().fold(f32::MIN, f32::max);
    let lo = ground.iter().copied().fold(f32::MAX, f32::min);
    hi.min(lo + SEAT_FILL)
}

/// Seat a bridge on its banks. Without a given height its deck is set level
/// with the higher of the ground just off its two tips (`seat_height`; the
/// mean of the two sank the higher end in a cutting, and the highest ground
/// under the whole footprint, the `rim` default, can be a knoll mid-span).
/// Then the ground at each end is cut or filled to the deck and eased back
/// over a ramp, and the nearest graded road on that bank within 45 m is
/// carried on to the tip with its own kit. An end whose ground is more than
/// 5 m off the deck (a cliff, a canyon rim) is left alone.
fn fit_bridge(cx: &mut EventCtx, k: usize, free: bool) -> String {
    let (tips, hw) = tips(cx, k);
    if tips.is_empty() {
        return String::new();
    }
    let mut note = String::new();
    if free {
        let gs: Vec<(f32, i32)> = tips.iter().filter_map(|t| ground_off(&cx.f, t, hw).map(|g| (g, t.row))).collect();
        if !gs.is_empty() {
            let want = seat_height(&gs.iter().map(|(g, _)| *g).collect::<Vec<_>>());
            let row = gs.iter().map(|(_, r)| *r as f32).sum::<f32>() / gs.len() as f32;
            let was = cx.placed[k].origin[1];
            cx.placed[k].origin[1] = (want * 4.0 - row).round() as i32;
            note += &format!("; deck {:+.2} m", (cx.placed[k].origin[1] - was) as f32 * 0.25);
        }
    }
    let oy = cx.placed[k].origin[1];
    let mut audit: Vec<crate::world::crossing::PlacedEnd> = Vec::new();
    for t in &tips {
        let top = (oy + t.row) as f32 * 0.25;
        audit.push(crate::world::crossing::PlacedEnd { at: t.at, out: t.out, top, open: false, held: false, road: None });
        let Some(g) = ground_off(&cx.f, t, hw) else {
            audit.last_mut().unwrap().open = true;
            // Free-standing in the water at a chain's inner end is fine;
            // a bridge set on the ground should land on both banks.
            if free {
                let name = &cx.lib.structures[cx.placed[k].def].name;
                cx.warnings.push(format!("bridge {name} at {:.0},{:.0}: an end stands in the water", t.at.x, t.at.y));
            }
            continue;
        };
        let landing = if (g - top).abs() > 5.0 { None } else { route::landing(cx, t.at, t.out, top, hw, true) };
        let Some(landing) = landing else {
            note += "; an end left at a drop";
            // A bay of a chain set at a given height may end over a drop
            // where the next bay takes over; one set on its banks should not.
            let name = &cx.lib.structures[cx.placed[k].def].name;
            if free {
                cx.warnings.push(format!("bridge {name} at {:.0},{:.0}: an end is left at a drop of {:.1} m (more than 5 m off the ground)", t.at.x, t.at.y, top - g));
            }
            continue;
        };
        // The landing is surfaced like the road that joins it, or like the
        // bridge's own deck, and walled with the bridge's footing.
        cx.state.get::<crate::world::crossing::Crossings>().joined = None;
        let joined = route::join_road(cx, t.at, t.out, top);
        let end = audit.last_mut().unwrap();
        end.held = true;
        end.road = cx.state.get::<crate::world::crossing::Crossings>().joined.take();
        let surface = match joined {
            Some((d, mat)) => {
                note += &format!("; road joined over {d:.0} m");
                mat
            }
            None => t.deck,
        };
        let face = if t.foot != AIR { t.foot } else { crate::world::material::STONE };
        let under = tips.iter().map(|u| (u.at - t.at).dot(-t.out)).fold(0.0f32, f32::max) * 0.5;
        route::face_landing(cx, &landing, surface, face, under);
    }
    let name = cx.lib.structures[cx.placed[k].def].name.clone();
    crate::world::crossing::placed(cx, &name, hw, audit);
    // A bridge high over a gorge spans the gorge, not the water in it.
    let low = {
        let (a, b) = (tips[0].at, tips[tips.len() - 1].at);
        let n = a.distance(b).ceil().max(1.0) as usize;
        (0..=n).map(|j| a.lerp(b, j as f32 / n as f32)).map(|p| cx.f.height(p.x, p.y)).fold(f32::MAX, f32::min)
    };
    let top = (oy + tips[0].row) as f32 * 0.25;
    if let Some(off) = off_square(&cx.f, &tips).filter(|_| free && top - low < 10.0) {
        let name = &cx.lib.structures[cx.placed[k].def].name;
        let c = (tips[0].at + tips[tips.len() - 1].at) * 0.5;
        cx.warnings.push(format!("bridge {name} at {:.0},{:.0}: {off:.0} degrees off square to the water it crosses", c.x, c.y));
    }
    // The deck and a landing 8 m off each end are taken, so a town builds
    // no house across the head of the bridge and nothing grows on it.
    for t in &tips {
        cx.state.get::<route::BridgeHeads>().0.push(route::BridgeHead { tip: t.at, out: t.out, half: hw });
        let side = Vec2::new(-t.out.y, t.out.x);
        let far = tips.iter().map(|u| (u.at - t.at).dot(-t.out)).fold(0.0f32, f32::max);
        crate::world::chronicle::geom::each_near(&mut cx.f, t.at, far + 10.0, |f, i, _, p| {
            let v = p - t.at;
            let s = v.dot(t.out);
            if v.dot(side).abs() <= hw + 1.0 && s <= 8.0 && s >= -far * 0.5 - 0.5 {
                f.occupied[i] = true;
            }
        });
    }
    note
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_free_bridge_sits_on_its_higher_bank() {
        // Level banks: on them.
        assert_eq!(seat_height(&[40.0, 40.0]), 40.0);
        // Unequal banks: level with the higher, never sunk into it.
        assert_eq!(seat_height(&[38.0, 40.5]), 40.5);
        assert_eq!(seat_height(&[40.5, 38.0]), 40.5);
        // Far apart: the lower bank is built up by SEAT_FILL and no more.
        assert_eq!(seat_height(&[30.0, 40.0]), 30.0 + SEAT_FILL);
        // One end in the water: the other bank alone.
        assert_eq!(seat_height(&[12.0]), 12.0);
    }
}
