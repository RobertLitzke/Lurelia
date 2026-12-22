//! What a town's people need to know of it: the streets they can walk, the
//! doors they come out of and what each building is, the cafe tables and
//! their seats, the squares, the chimneys and the church. The `town` event
//! records it once the town is built (`record`), a `village` event the parts
//! it has, and the game's townsfolk walk on it (crates/lur_play/src/folk).
//!
//! Nothing here changes what is built. A town whose kit has no `folk` is not
//! recorded and stands empty.

use crate::world::chronicle::geom::in_ring;
use crate::world::chronicle::{EventCtx, EventState};
use crate::world::city::{Building, Style};
use crate::world::shape::{rotate, rotated_size};
use crate::world::town::graph::seg_foot;
use crate::world::town::massing::Type;
use crate::world::town::{quarter_axis, Plan, Square};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Who lives in a kit's towns (`folk` in a library/cities entry; the keys are
/// in docs/TOWNS.md "Town life"). A kit takes the whole `folk` of the kit it
/// is `like`; `{}`, or none, leaves its towns empty.
#[derive(Deserialize, Serialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct FolkKit {
    /// Residents to a front door, and the most one town has.
    pub per_house: f32,
    pub most: u32,
    /// How often each body comes up: `man`, `woman`, `child`, `elder`,
    /// `elder_woman`.
    pub bodies: BTreeMap<String, f32>,
    /// What each body may wear: each list is one outfit, of the parts its
    /// mesh names (`extras` in library/meshes/town_*.json).
    pub wears: BTreeMap<String, Vec<Vec<String>>>,
    /// Colours (sRGB, 0 to 255) to draw from, by what they dye: `skin`,
    /// `hair`, `coat`, `trim`, `vest`, `shirt`, `trousers`, `boot`, `skirt`,
    /// `apron`, `hat`, `band`, `shawl`.
    pub colours: BTreeMap<String, Vec<[f32; 3]>>,
    /// The town's animals: how many of each library creature in a town
    /// of forty doors or fewer; a bigger one has more.
    pub animals: BTreeMap<String, u32>,
}

impl FolkKit {
    pub fn is_empty(&self) -> bool {
        self.per_house <= 0.0 && self.animals.is_empty()
    }
}

/// What a building is for, to somebody walking to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Use {
    Home,
    Shop,
    /// An inn, or a shop with tables outside it.
    Inn,
    Church,
    /// A hall or a school.
    Hall,
    /// A warehouse or a net shed.
    Quay,
    Smithy,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Walk {
    pub pts: Vec<Vec2>,
    /// Half the carriageway, and the pavement beside it (0 for none).
    pub half: f32,
    pub walk: f32,
    /// A street along the water.
    pub quay: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Door {
    /// The doorway, on the wall's outer face, and the way out of it.
    pub at: Vec2,
    pub out: Vec2,
    pub does: Use,
    /// Where the way from the door meets the street.
    pub kerb: Vec2,
}

/// A place to sit: the top of the seat, and the way the sitter faces.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Seat {
    pub at: Vec3,
    pub face: Vec2,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TownLife {
    pub name: String,
    pub centre: Vec2,
    pub radius: f32,
    pub ways: Vec<Walk>,
    pub squares: Vec<Square>,
    pub doors: Vec<Door>,
    pub seats: Vec<Seat>,
    /// Market stalls: where a customer stands.
    pub stalls: Vec<Vec2>,
    /// The tops of the chimneys.
    pub chimneys: Vec<Vec3>,
    /// Where the hour is rung, and where iron is beaten.
    pub bell: Option<Vec3>,
    pub smithy: Option<Vec3>,
    pub folk: FolkKit,
}

impl TownLife {
    /// The town as it lies in an atlas whose tile has its corner at `by`.
    pub fn shifted(&self, by: Vec2) -> TownLife {
        let mut t = self.clone();
        let up = Vec3::new(by.x, 0.0, by.y);
        t.centre += by;
        t.ways.iter_mut().flat_map(|w| w.pts.iter_mut()).for_each(|p| *p += by);
        t.squares.iter_mut().for_each(|s| s.c += by);
        for d in &mut t.doors {
            d.at += by;
            d.kerb += by;
        }
        t.seats.iter_mut().for_each(|s| s.at += up);
        t.stalls.iter_mut().for_each(|p| *p += by);
        t.chimneys.iter_mut().chain(&mut t.bell).chain(&mut t.smithy).for_each(|p| *p += up);
        t
    }
}

/// The towns recorded so far (`World::towns`).
#[derive(Default)]
pub struct Lives(pub Vec<TownLife>);

impl EventState for Lives {
    fn finish(self, w: &mut crate::world::fields::World) {
        w.towns = self.0;
    }
}

/// How far a door's step may be from a street, metres.
const TO_STREET: f32 = 30.0;

/// What a library structure is, by its name: None for what has no one going
/// in and out of it (a well, a barn, a lamp).
pub fn use_of(name: &str) -> Option<Use> {
    let has = |words: &[&str]| words.iter().any(|w| name.split('_').any(|p| p == *w || p.strip_suffix('s') == Some(w)));
    if has(&["ruin", "well", "tower", "barn", "byre", "shed", "stabbur", "raccard", "granary", "mill", "tank", "generator", "privy", "dovecote", "ice", "cross"]) && !has(&["net"]) {
        return None;
    }
    Some(match () {
        _ if has(&["smithy", "forge"]) => Use::Smithy,
        _ if has(&["church", "chapel", "cathedral", "pagoda"]) => Use::Church,
        _ if has(&["inn", "tavern", "pub", "teahouse"]) => Use::Inn,
        _ if has(&["store", "shop", "market", "bakehouse", "landhandel", "chandlery", "works"]) => Use::Shop,
        _ if has(&["school", "hall", "archive"]) => Use::Hall,
        _ if has(&["net", "sjohus"]) => Use::Quay,
        _ if has(&["house", "cottage", "thatch", "row", "hut", "cabin", "lodge", "bungalow", "longhouse", "blackhouse", "double", "camp", "range", "loft", "palazzo", "saltbox", "cod"]) => Use::Home,
        _ => return None,
    })
}

/// The nearest point of any street to `p`.
fn nearest(ways: &[Walk], p: Vec2) -> Option<(f32, Vec2)> {
    let segs = ways.iter().flat_map(|w| w.pts.windows(2));
    segs.map(|s| seg_foot(s[0], s[1], p)).map(|(d, q, _)| (d, q)).min_by(|a, b| a.0.total_cmp(&b.0))
}

/// Do the segments `a`-`b` and `c`-`d` cross?
fn crosses(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> bool {
    let side = |p: Vec2, q: Vec2, r: Vec2| (q - p).perp_dot(r - p);
    side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
}

/// Record a town for its people: `plan` as it was laid, the buildings it
/// built, and the structures it placed (its houses, landmarks, tables).
#[allow(clippy::too_many_arguments)] // a town's parts, each its own thing
pub fn record(cx: &mut EventCtx, name: &str, centre: Vec2, radius: f32, plan: &Plan, first_built: usize, members: &[usize], folk: &FolkKit) {
    if folk.is_empty() {
        return;
    }
    let mut t = TownLife { name: name.into(), centre, radius, squares: plan.plazas.clone(), folk: folk.clone(), ..Default::default() };
    for w in plan.ways.iter().filter(|w| w.pts.len() >= 2) {
        t.ways.push(Walk { pts: w.pts.clone(), half: w.half, walk: if w.drawn { w.walk } else { 0.0 }, quay: w.rank == super::rank::QUAY });
    }
    placed(cx, &mut t, members);
    let all = std::mem::take(&mut cx.state.get::<crate::world::city::City>().buildings);
    let built = &all[first_built.min(all.len())..];
    for b in built.iter().filter(|b| !b.afloat) {
        if b.chimney.1 > 0.0 {
            t.chimneys.push(Vec3::new(b.chimney.0.x, b.chimney.1, b.chimney.0.y));
        }
        if let Some((at, top)) = b.make.as_ref().and_then(|m| m.stack) {
            t.chimneys.push(Vec3::new(at.x, top, at.y));
        }
        let mid = (b.lo + b.hi) * 0.5;
        let (at, out) = front(b);
        let cafe = || t.seats.iter().any(|s| Vec2::new(s.at.x, s.at.z).distance(at) < 8.0);
        if let Some(m) = &b.make {
            // A plan 2 town says what each building is; a wing is nothing by
            // itself, and nobody lives in a barn.
            let does = match m.ty {
                Some(Type::Belfry) => {
                    t.bell = Some(Vec3::new(mid.x, b.wall_top - 1.0, mid.y));
                    None
                }
                None | Some(Type::Barn | Type::Shed | Type::WallTower) => None,
                Some(Type::Cottage | Type::RowHouse | Type::House | Type::Merchant) => Some(Use::Home),
                Some(Type::Shop) => Some(if cafe() { Use::Inn } else { Use::Shop }),
                Some(Type::Inn) => Some(Use::Inn),
                Some(Type::Smithy) => Some(Use::Smithy),
                Some(Type::Warehouse) => Some(Use::Quay),
                Some(Type::Church) => Some(Use::Church),
            };
            if does == Some(Use::Smithy) && t.smithy.is_none() {
                t.smithy = Some(Vec3::new(mid.x, b.base + 1.2, mid.y));
            }
            if let Some(does) = does.filter(|_| m.door || m.wide.is_some()) {
                t.doors.push(Door { at, out, does, kerb: at });
            }
            continue;
        }
        let does = match b.style {
            Style::House | Style::Block => Use::Home,
            Style::Shop if cafe() => Use::Inn,
            Style::Shop => Use::Shop,
            Style::Industrial => Use::Quay,
            Style::Church => Use::Church,
        };
        if does == Use::Church && t.bell.is_none() {
            t.bell = Some(Vec3::new(mid.x, b.wall_top + 6.0, mid.y));
        }
        t.doors.push(Door { at, out, does, kerb: at });
    }
    // A door counts only with a clear way to the street: no wall of another
    // building, nor a garden fence, across it.
    let ways = std::mem::take(&mut t.ways);
    t.doors.retain_mut(|d| {
        let step = d.at + d.out * 0.9;
        let Some((far, kerb)) = nearest(&ways, step) else { return false };
        d.kerb = kerb;
        let fenced = plan.boundaries.iter().flat_map(|b| b.pts.windows(2)).any(|s| crosses(step, kerb, s[0], s[1]));
        let walled = built.iter().any(|b| {
            let r = &b.rings[0];
            kerb.cmpgt(b.lo).all() && kerb.cmplt(b.hi).all() && in_ring(r, kerb) || (0..r.len()).any(|k| crosses(step, kerb, r[k], r[(k + 1) % r.len()]))
        });
        far < TO_STREET && !fenced && !walled
    });
    t.ways = ways;
    cx.state.get::<crate::world::city::City>().buildings = all;
    cx.state.get::<Lives>().0.push(t);
}

/// The same for a `village`: its streets as laid (line, half width) and the
/// structures on them.
pub fn record_village(cx: &mut EventCtx, name: &str, centre: Vec2, radius: f32, laid: &[(Vec<Vec2>, f32, bool)], members: &[usize], folk: &FolkKit) {
    if folk.is_empty() {
        return;
    }
    let mut t = TownLife { name: name.into(), centre, radius, folk: folk.clone(), ..Default::default() };
    t.ways = laid.iter().map(|(pts, half, _)| Walk { pts: pts.iter().step_by(4).chain(pts.last()).copied().collect(), half: *half, walk: 0.0, quay: false }).collect();
    placed(cx, &mut t, members);
    let ways = std::mem::take(&mut t.ways);
    t.doors.retain_mut(|d| match nearest(&ways, d.at + d.out * 0.9) {
        Some((far, kerb)) => {
            d.kerb = kerb;
            far < TO_STREET
        }
        None => false,
    });
    t.ways = ways;
    cx.state.get::<Lives>().0.push(t);
}

/// The doorway of a generated building and the way out of it.
fn front(b: &Building) -> (Vec2, Vec2) {
    let r = &b.rings[0];
    let (p, q) = (r[b.door_edge], r[(b.door_edge + 1) % r.len()]);
    let u = (q - p).normalize_or_zero();
    let n = Vec2::new(-u.y, u.x);
    let n = if in_ring(r, (p + q) * 0.5 + n * 0.2) { -n } else { n };
    (p + u * b.door_t, n)
}

/// The doors, chimneys, seats and stalls of the structures a town placed.
fn placed(cx: &EventCtx, t: &mut TownLife, members: &[usize]) {
    const VOX: f32 = crate::world::gen::VOXEL;
    for p in members.iter().filter_map(|&i| cx.placed.get(i)) {
        let (def, shape) = (&cx.lib.structures[p.def], &cx.shapes[p.shape]);
        let (w, d) = rotated_size(shape.size, p.rot);
        let lo = Vec2::new(p.origin[0] as f32, p.origin[2] as f32) * VOX;
        let mid = lo + Vec2::new(w as f32, d as f32) * VOX * 0.5;
        // A cell of the model as it stands, metres: its middle and its top.
        let cell = |x: i32, y: i32, z: i32| {
            let (rx, rz) = rotate(x, z, shape.size, p.rot);
            Vec3::new(lo.x + (rx as f32 + 0.5) * VOX, (p.origin[1] + y + 1) as f32 * VOX, lo.y + (rz as f32 + 0.5) * VOX)
        };
        if def.tags.iter().any(|g| g == "cafe") {
            // A seat is two voxels over the ground with nothing on it.
            let solid = |x: i32, y: i32, z: i32| y < shape.size[1] && shape.get(x, y, z).0 != crate::world::material::AIR;
            let from = t.seats.len();
            for z in 0..shape.size[2] {
                for x in 0..shape.size[0] {
                    if !solid(x, 2, z) || solid(x, 3, z) || solid(x, 4, z) {
                        continue;
                    }
                    let at = cell(x, 2, z);
                    if t.seats[from..].iter().all(|s| s.at.distance(at) > 0.7) {
                        let to = mid - Vec2::new(at.x, at.z);
                        // Square to the table, as the chairs stand.
                        let face = if (to.x / w as f32).abs() > (to.y / d as f32).abs() { Vec2::new(to.x.signum(), 0.0) } else { Vec2::new(0.0, to.y.signum()) };
                        t.seats.push(Seat { at, face });
                    }
                }
            }
            continue;
        }
        let out = quarter_axis(p.rot);
        let reach = (out.x * w as f32).abs().max((out.y * d as f32).abs()) * 0.5 * VOX;
        if def.name.starts_with("stall") {
            t.stalls.push(mid + out * (reach + 0.7));
            continue;
        }
        let Some(does) = use_of(&def.name) else { continue };
        let top = (p.origin[1] + shape.size[1]) as f32 * VOX;
        let mark = Vec3::new(mid.x, top, mid.y);
        match does {
            Use::Church if t.bell.is_none() => t.bell = Some(mark),
            Use::Smithy if t.smithy.is_none() => t.smithy = Some(Vec3::new(mid.x, p.origin[1] as f32 * VOX + 1.2, mid.y)),
            _ => {}
        }
        t.doors.push(Door { at: mid + out * reach, out, does, kerb: mid });
        // The highest box the entry calls its chimney (or the pot on it).
        let stacks = def.ops.iter().filter_map(|op| match op {
            crate::library::Op::Box { from, to, mat, .. } if mat == "chimney" || mat == "pot" => Some((from, to)),
            _ => None,
        });
        if let Some((a, b)) = stacks.max_by_key(|(_, to)| to[1]) {
            t.chimneys.push(cell((a[0] + b[0]) / 2, b[1] - 1, (a[2] + b[2]) / 2));
        }
    }
}

/// The streets as a graph to find a way through: points a few metres apart
/// along every street, joined along it and where streets meet, and four
/// points on each square.
#[derive(Clone, Debug, Default)]
pub struct Net {
    pub at: Vec<Vec2>,
    /// How far off the line to walk to keep to the side, per point.
    pub side: Vec<f32>,
    links: Vec<Vec<u32>>,
}

/// Metres between the points of a street, and within which two streets'
/// points are one crossing.
const EVERY: f32 = 5.0;
const MEET: f32 = 3.4;

impl Net {
    pub fn of(t: &TownLife) -> Net {
        let mut n = Net::default();
        let mut way_of: Vec<usize> = Vec::new();
        let join = |n: &mut Net, a: usize, b: usize| {
            if a != b && !n.links[a].contains(&(b as u32)) {
                n.links[a].push(b as u32);
                n.links[b].push(a as u32);
            }
        };
        for (k, w) in t.ways.iter().enumerate() {
            // On the pavement where there is one, else near the edge.
            let side = if w.walk >= 1.0 { w.half + w.walk * 0.5 } else { (w.half - 0.8).clamp(0.0, 2.4) };
            let mut last: Option<usize> = None;
            for (i, s) in w.pts.windows(2).enumerate() {
                let steps = (s[0].distance(s[1]) / EVERY).ceil().max(1.0) as usize;
                for j in (if i == 0 { 0 } else { 1 })..=steps {
                    let p = s[0].lerp(s[1], j as f32 / steps as f32);
                    if last.is_some_and(|l| n.at[l].distance(p) < 1.0) && !(i + 2 == w.pts.len() && j == steps) {
                        continue;
                    }
                    n.at.push(p);
                    n.side.push(side);
                    n.links.push(Vec::new());
                    way_of.push(k);
                    let me = n.at.len() - 1;
                    if let Some(l) = last {
                        join(&mut n, l, me);
                    }
                    last = Some(me);
                }
            }
        }
        let streets = n.at.len();
        for a in 0..streets {
            for b in a + 1..streets {
                if way_of[a] != way_of[b] && n.at[a].distance_squared(n.at[b]) < MEET * MEET {
                    join(&mut n, a, b);
                }
            }
        }
        for sq in &t.squares {
            let v = Vec2::new(-sq.u.y, sq.u.x);
            let first = n.at.len();
            for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                n.at.push(sq.c + sq.u * sq.r * 0.6 * a + v * sq.w * 0.6 * b);
                n.side.push(0.0);
                n.links.push(Vec::new());
            }
            for k in 0..4 {
                join(&mut n, first + k, first + (k + 1) % 4);
            }
            for i in (0..streets).filter(|&i| sq.contains(n.at[i], 3.0)).collect::<Vec<_>>() {
                let near = (first..first + 4).min_by(|&a, &b| n.at[a].distance(n.at[i]).total_cmp(&n.at[b].distance(n.at[i]))).unwrap_or(first);
                join(&mut n, i, near);
            }
        }
        n
    }

    pub fn nearest(&self, p: Vec2) -> Option<usize> {
        (0..self.at.len()).min_by(|&a, &b| self.at[a].distance_squared(p).total_cmp(&self.at[b].distance_squared(p)))
    }

    /// The way on foot from `a` to `b`, both ends included, keeping to the
    /// right of the street. None where the streets don't join up.
    pub fn path(&self, a: Vec2, b: Vec2) -> Option<Vec<Vec2>> {
        let (s, e) = (self.nearest(a)?, self.nearest(b)?);
        // Out from the far end, so following the marks runs forward.
        let mut best = vec![f32::MAX; self.at.len()];
        let mut from = vec![u32::MAX; self.at.len()];
        let mut open = std::collections::BinaryHeap::new();
        best[e] = 0.0;
        // Tenths of a millimetre, so the heap can order them.
        let key = |d: f32| std::cmp::Reverse((d * 1e4) as u64);
        open.push((key(0.0), e as u32));
        while let Some((std::cmp::Reverse(d), k)) = open.pop() {
            let k = k as usize;
            if k == s {
                break;
            }
            if d > (best[k] * 1e4) as u64 {
                continue;
            }
            for &j in &self.links[k] {
                let to = best[k] + self.at[k].distance(self.at[j as usize]);
                if to < best[j as usize] {
                    best[j as usize] = to;
                    from[j as usize] = k as u32;
                    open.push((key(to), j));
                }
            }
        }
        if best[s] == f32::MAX {
            return None;
        }
        let mut line = vec![s];
        while let Some(&k) = line.last().filter(|&&k| k != e) {
            line.push(from[k] as usize);
        }
        let mut out = vec![a];
        for (i, &k) in line.iter().enumerate() {
            let (p, q) = (self.at[line[i.saturating_sub(1)]], self.at[line[(i + 1).min(line.len() - 1)]]);
            let d = (q - p).normalize_or_zero();
            out.push(self.at[k] + Vec2::new(-d.y, d.x) * self.side[k]);
        }
        out.push(b);
        // The first and last street points may lie behind where one joins.
        for end in 0..2 {
            if end == 1 {
                out.reverse();
            }
            if out.len() > 3 && (out[1] - out[0]).dot(out[2] - out[1]) < 0.0 {
                out.remove(1);
            }
        }
        out.reverse();
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cross() -> TownLife {
        let way = |a: [f32; 2], b: [f32; 2]| Walk { pts: vec![Vec2::from(a), Vec2::from(b)], half: 2.0, walk: 1.5, quay: false };
        TownLife { ways: vec![way([0.0, 50.0], [100.0, 50.0]), way([50.0, 0.0], [50.0, 50.0]), way([300.0, 0.0], [340.0, 0.0])], ..Default::default() }
    }

    #[test]
    fn a_path_turns_the_corner_and_keeps_to_the_right() {
        let n = Net::of(&cross());
        let p = n.path(Vec2::new(4.0, 56.0), Vec2::new(56.0, 5.0)).unwrap();
        assert_eq!((p[0], p[p.len() - 1]), (Vec2::new(4.0, 56.0), Vec2::new(56.0, 5.0)));
        let len: f32 = p.windows(2).map(|s| s[0].distance(s[1])).sum();
        assert!((85.0..120.0).contains(&len), "{len} m");
        // Going east, right is south (+z); going north, right is east.
        assert!(p.iter().filter(|q| (10.0..40.0).contains(&q.x)).all(|q| (q.y - 52.75).abs() < 0.1), "{p:?}");
        assert!(p.iter().filter(|q| (10.0..40.0).contains(&q.y)).all(|q| (q.x - 52.75).abs() < 0.1), "{p:?}");
    }

    #[test]
    fn streets_that_do_not_meet_have_no_way_between_them() {
        assert!(Net::of(&cross()).path(Vec2::new(10.0, 50.0), Vec2::new(320.0, 0.0)).is_none());
    }

    #[test]
    fn a_square_is_crossed_from_the_streets_into_it() {
        let mut t = cross();
        t.ways = vec![Walk { pts: vec![Vec2::ZERO, Vec2::new(40.0, 0.0)], half: 2.0, walk: 0.0, quay: false }, Walk { pts: vec![Vec2::new(60.0, 0.0), Vec2::new(100.0, 0.0)], half: 2.0, walk: 0.0, quay: false }];
        assert!(Net::of(&t).path(Vec2::ZERO, Vec2::new(100.0, 0.0)).is_none());
        t.squares = vec![Square { c: Vec2::new(50.0, 0.0), u: Vec2::X, r: 10.0, w: 10.0 }];
        assert!(Net::of(&t).path(Vec2::ZERO, Vec2::new(100.0, 0.0)).is_some());
    }

    #[test]
    fn a_name_says_what_a_building_is_for() {
        for (name, want) in [("wool_church", Some(Use::Church)), ("village_inn", Some(Use::Inn)), ("hemlow_smithy", Some(Use::Smithy)), ("cotswold_cottage", Some(Use::Home)), ("almendros_ice_house", None), ("net_shed", Some(Use::Quay)), ("tithe_barn", None), ("market_cross", None), ("settler_store", Some(Use::Shop)), ("lamp_post", None)] {
            assert_eq!(use_of(name), want, "{name}");
        }
    }
}
