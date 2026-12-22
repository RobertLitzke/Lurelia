//! Plan 2: a town's roads out and how they meet the world's roads. A gate near a road already laid joins it
//! (`snap_gate`); the town then registers where each road in ends
//! (`Exits`), so a `route` or `network` laid later from inside the town
//! starts from the exit nearest where it is going (`Exits::exit_for`)
//! instead of from the market. After the chronicle every exit is checked
//! for what it leads to (`Outcome`).

use super::extent::in_poly;
use super::graph::seg_foot;
use crate::world::material::Mat;
use glam::Vec2;

/// A gate within this many metres of a road already laid joins it.
pub const GATE_JOIN: f32 = 40.0;
/// ...at the road's end, when the end is within this many metres of the gate.
pub const END_JOIN: f32 = 40.0;
/// A road end that something else already holds (a bridge's landing) is
/// not joined within this many metres of it.
pub const HELD: f32 = 10.0;
/// A road's end within this many metres of an exit already starts from it.
pub const AT_EXIT: f32 = 6.0;
/// How far back along a line its heading at an end is read, metres.
pub const LOOK: f32 = 6.0;

/// How a gate joins a road already laid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Snap {
    /// The gate becomes the end of road `road`, and the town's road leaves
    /// it along `dir`, the road's own line carried on past its end. `half`
    /// is the road's half width at that end.
    End { at: Vec2, dir: Vec2, half: f32, road: usize },
    /// The gate becomes the point of road `road` nearest it, and the town's
    /// road leaves it square, along `dir` (toward the town).
    Side { at: Vec2, dir: Vec2, half: f32, road: usize },
}

impl Snap {
    pub fn at(&self) -> Vec2 {
        match *self {
            Snap::End { at, .. } | Snap::Side { at, .. } => at,
        }
    }
    pub fn dir(&self) -> Vec2 {
        match *self {
            Snap::End { dir, .. } | Snap::Side { dir, .. } => dir,
        }
    }
    pub fn road(&self) -> usize {
        match *self {
            Snap::End { road, .. } | Snap::Side { road, .. } => road,
        }
    }
}

/// Where a gate snapped, for the street layout: the town's road ends at
/// `at`, tapered to `half` (an end join) or stopped square on the road it
/// meets (a side join). Where the end lies on that road's carriageway (a
/// gate kept on it), its pavements stop `into` m short of the end, at the
/// road's edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Meet {
    pub at: Vec2,
    pub half: f32,
    pub side: bool,
    pub into: f32,
}

/// The heading out of a line at one end (`last`: its last point), read
/// over `LOOK` m.
pub fn end_dir(line: &[Vec2], last: bool) -> Vec2 {
    let n = line.len();
    if n < 2 {
        return Vec2::ZERO;
    }
    let pts: Vec<Vec2> = if last { line.iter().rev().copied().collect() } else { line.to_vec() };
    let mut s = 0.0;
    let mut back = pts[1];
    for k in 1..n {
        s += pts[k - 1].distance(pts[k]);
        back = pts[k];
        if s >= LOOK {
            break;
        }
    }
    (pts[0] - back).normalize_or_zero()
}

/// Where a gate joins the ways already laid (`roads`, each a line and its
/// half width; `ends`, where known, each one's half width at its two ends),
/// for a town centred on `centre`. A gate within `GATE_JOIN` m of a way
/// joins it: at an end within `END_JOIN` m of the gate (the one whose line
/// carried on points most nearly at the town), else on the side of the way
/// nearest it, at its edge. Ends in `held` (a bridge's landing) are not
/// joined, nor an end another way meets (one road laid in two pieces, a
/// junction): there the gate joins on the side. None: the gate stays.
pub fn snap_gate(gate: Vec2, centre: Vec2, roads: &[(Vec<Vec2>, f32)], ends: &[Option<[f32; 2]>], held: &[Vec2]) -> Option<Snap> {
    let to_c = (centre - gate).normalize_or_zero();
    let mut end: Option<(f32, Snap)> = None;
    let mut side: Option<(f32, Snap)> = None;
    for (r, (line, half)) in roads.iter().enumerate() {
        if line.len() < 2 {
            continue;
        }
        let (mut d, mut q, mut seg) = (f32::MAX, gate, 0);
        for (k, w) in line.windows(2).enumerate() {
            let (dd, qq, _) = seg_foot(w[0], w[1], gate);
            if dd < d {
                (d, q, seg) = (dd, qq, k);
            }
        }
        if d > GATE_JOIN {
            continue;
        }
        let tips = [line[0], line[line.len() - 1]];
        let mut by_end = false;
        let mut through = [false; 2];
        for (e, &p) in tips.iter().enumerate() {
            let dist = p.distance(gate);
            if dist > END_JOIN {
                continue;
            }
            by_end = true;
            if held.iter().any(|h| h.distance(p) < HELD) {
                continue;
            }
            let dir = end_dir(line, e == 1);
            if met(roads, r, p, &[]) {
                through[e] = true;
                continue;
            }
            // An end whose line carried on points away from the town: the
            // road in would turn back on it. Not joined there; the search
            // finds where the road in leaves the way (`ride`).
            if dir.dot(to_c) < 0.0 {
                continue;
            }
            let h = ends.get(r).copied().flatten().map_or(*half, |x| x[e]);
            // Nearer is better, and a road whose line carried on runs into
            // the town better still.
            let score = dist / END_JOIN - dir.dot(to_c);
            if end.is_none_or(|b| score < b.0) {
                end = Some((score, Snap::End { at: p, dir, half: h, road: r }));
            }
        }
        // By an end, the side only where the nearest point is well clear of
        // it, or where another line carries the road on through it (a side
        // join at the joint).
        if by_end && tips.iter().enumerate().any(|(e, t)| t.distance(q) < 8.0 && !through[e]) {
            continue;
        }
        if by_end && end.is_some_and(|(_, s)| matches!(s, Snap::End { road, .. } if road == r)) {
            continue;
        }
        let along = (line[seg + 1] - line[seg]).normalize_or_zero();
        let mut n = Vec2::new(-along.y, along.x);
        if n.dot(centre - q) < 0.0 {
            n = -n;
        }
        if side.is_none_or(|b| d < b.0) {
            let at = side_at(q, n, *half);
            side = Some((d, Snap::Side { at, dir: n, half: *half, road: r }));
        }
    }
    end.or(side).map(|b| b.1)
}

/// Where a road meeting a way on its side stops: at the way's edge (`q` on
/// its line, `n` the normal out toward the road, `half` its half width),
/// a quarter metre in so the two surfaces touch.
pub fn side_at(q: Vec2, n: Vec2, half: f32) -> Vec2 {
    q + n * (half - 0.25).max(0.0)
}

/// Whether another of `roads` (not `r`, nor one in `skip`) reaches within
/// `MET` m of its own edge of `p`, an end of road `r`: an end there or a way
/// past it (the road carried on in another piece, or a junction). Such an
/// end is not free for a road to join end to end.
pub fn met(roads: &[(Vec<Vec2>, f32)], r: usize, p: Vec2, skip: &[usize]) -> bool {
    roads.iter().enumerate().any(|(o, (l, h))| o != r && !skip.contains(&o) && l.len() >= 2 && nearest(l, p).0 < MET + h)
}

/// An end with another way's edge this near it is not free (`met`), metres.
pub const MET: f32 = 1.5;

/// The nearest point of `line` to `p`: the distance, the segment and the
/// foot on it.
pub fn nearest(line: &[Vec2], p: Vec2) -> (f32, usize, Vec2) {
    let mut best = (f32::MAX, 0, p);
    for (k, w) in line.windows(2).enumerate() {
        let (d, q, _) = seg_foot(w[0], w[1], p);
        if d < best.0 {
            best = (d, k, q);
        }
    }
    best
}

/// The radius of the circle through three points (`f32::MAX` in line).
pub fn circle_radius(a: Vec2, b: Vec2, c: Vec2) -> f32 {
    let cross = (b - a).perp_dot(c - a).abs();
    if cross < 1e-6 {
        return f32::MAX;
    }
    a.distance(b) * b.distance(c) * c.distance(a) / (2.0 * cross)
}

/// The tightest bend along a line, as its smallest radius and where:
/// circles through each point and the points `RADIUS_SPAN` m either side,
/// on the line taken a metre a point.
pub fn tightest(line: &[Vec2]) -> (f32, Vec2) {
    let p = resample(line, 1.0);
    let h = RADIUS_SPAN as usize;
    let mut best = (f32::MAX, p.first().copied().unwrap_or(Vec2::ZERO));
    for k in h..p.len().saturating_sub(h) {
        let r = circle_radius(p[k - h], p[k], p[k + h]);
        if r < best.0 {
            best = (r, p[k]);
        }
    }
    best
}

pub const RADIUS_SPAN: f32 = 6.0;
/// The town road's heading is read over its last `BACK` m before the join,
/// and every heading `TURN_REACH` m past it is measured against it.
pub const BACK: f32 = 10.0;
pub const TURN_REACH: f32 = 25.0;
/// How near the join the tightest radius is looked for, either side.
pub const RADIUS_REACH: f32 = 30.0;

/// The first `len` m of a line.
pub fn head(line: &[Vec2], len: f32) -> Vec<Vec2> {
    let mut out = vec![];
    let mut s = 0.0;
    for (k, &p) in line.iter().enumerate() {
        if k > 0 {
            s += line[k - 1].distance(p);
        }
        out.push(p);
        if s >= len {
            break;
        }
    }
    out
}

/// How far a road turns past a join, degrees: the largest angle between
/// its heading over the last `BACK` m before the join (`own`, from the join
/// back into the town) and any heading (over 3 m) of `beyond` (from the
/// join on) that lies within `TURN_REACH` m of it.
pub fn turning(own: &[Vec2], beyond: &[Vec2]) -> f32 {
    let o = resample(&head(own, BACK), 1.0);
    let b = resample(&head(beyond, TURN_REACH), 1.0);
    if o.len() < 2 || b.len() < 4 {
        return 0.0;
    }
    let h = (o[0] - o[o.len() - 1]).normalize_or_zero();
    (0..b.len() - 3).map(|k| h.dot((b[k + 3] - b[k]).normalize_or_zero()).clamp(-1.0, 1.0).acos().to_degrees()).fold(0.0, f32::max)
}

/// A town's road out runs beside another way when it is within this many
/// metres of it without being on it.
pub const BESIDE: f32 = 16.0;

/// The longest run of `own` (metres) lying within `BESIDE` m of `other`
/// (half width `half`) but off it, and the middle of that run.
pub fn alongside(own: &[Vec2], other: &[Vec2], half: f32) -> (f32, Vec2) {
    run(own, |d| d > half && d <= BESIDE, other)
}

/// The longest run of `own` (half width `own_half`) whose surface lies on
/// `other`'s carriageway (half width `half`) by more than half a metre.
pub fn overlay(own: &[Vec2], own_half: f32, other: &[Vec2], half: f32) -> (f32, Vec2) {
    run(own, |d| d < half + own_half - 0.5, other)
}

/// At a join's mouth (exit `e`, its street surface `street` at a point):
/// whether a pavement (`walk`) lies across the carriageway from a metre
/// inside the join to 3.5 m past it, and whether the street's own surface
/// runs on past its end where `off_ways` says no way is (a round end).
pub fn mouth(e: &Exit, walk: Mat, street: &dyn Fn(Vec2) -> Mat, off_ways: &dyn Fn(Vec2) -> bool) -> (bool, bool) {
    let perp = e.out.perp();
    let (mut kerb, mut round) = (false, false);
    for s in [-1.0f32, 0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5] {
        for l in [-0.5f32, -0.25, 0.0, 0.25, 0.5] {
            let p = e.at + e.out * s + perp * (l * e.half);
            let m = street(p);
            kerb |= m != 0 && m == walk;
            round |= s > 0.0 && s < e.half && m == e.mat && off_ways(p);
        }
    }
    (kerb, round)
}

/// `other` (half width `half`) without its mouth where it joins `own` (half
/// width `own_half`) on its side: the stretch from an end on `own`'s
/// carriageway out to where the two carriageways part. What is left is
/// what lies along `own`, not across it.
pub fn off_mouth(other: &[Vec2], own: &[Vec2], half: f32, own_half: f32) -> Vec<Vec2> {
    let mut p = resample(other, 1.0);
    if own.len() < 2 || p.len() < 2 {
        return p;
    }
    let reach = half + own_half + 1.0;
    for _ in 0..2 {
        let tip = p[0];
        if nearest(own, tip).0 <= own_half + 1.0 {
            let k = p.iter().position(|q| q.distance(tip) > reach).unwrap_or(p.len());
            p.drain(..k.min(p.len()));
        }
        p.reverse();
    }
    p
}

fn run(own: &[Vec2], hit: impl Fn(f32) -> bool, other: &[Vec2]) -> (f32, Vec2) {
    let p = resample(own, 1.0);
    let (mut best, mut at) = (0.0f32, Vec2::ZERO);
    let mut from: Option<usize> = None;
    for k in 0..=p.len() {
        let on = k < p.len() && other.len() >= 2 && hit(nearest(other, p[k]).0);
        match (on, from) {
            (true, None) => from = Some(k),
            (false, Some(a)) => {
                let len = (k - 1 - a) as f32;
                if len > best {
                    best = len;
                    at = p[(a + k - 1) / 2];
                }
                from = None;
            }
            _ => {}
        }
    }
    (best, at)
}

/// A gate within `EDGE_GATE` m of the world's edge (of `size`) carries its
/// road on to the edge: the point 2 m in from the edge nearest it.
pub fn to_edge(gate: Vec2, size: f32) -> Option<Vec2> {
    let d = [gate.x, gate.y, size - gate.x, size - gate.y];
    let (k, m) = d.iter().copied().enumerate().min_by(|a, b| a.1.total_cmp(&b.1))?;
    if m > EDGE_GATE {
        return None;
    }
    let inset = 2.0;
    Some(match k {
        0 => Vec2::new(inset, gate.y),
        1 => Vec2::new(gate.x, inset),
        2 => Vec2::new(size - inset, gate.y),
        _ => Vec2::new(gate.x, size - inset),
    })
}

pub const EDGE_GATE: f32 = 40.0;

/// A road in found across the land (`path`, from its gate toward the
/// centre, a point every 2 m or so) that rides a way already laid: the
/// index of the last point of its last ride, and the way, where that ride
/// is `RIDE_MIN` m long or more (a short stretch off the way, the search's
/// cells cutting a bend of it, does not end a ride). The road in is drawn
/// only from where it last leaves a way.
pub fn ride(path: &[Vec2], roads: &[(Vec<Vec2>, f32)]) -> Option<(usize, usize)> {
    let on = |p: Vec2| roads.iter().enumerate().filter(|(_, (l, _))| l.len() >= 2).map(|(k, (l, h))| (nearest(l, p).0 - h, k)).filter(|x| x.0 <= RIDE_SLACK).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1);
    let mut along = vec![0.0f32; path.len()];
    for k in 1..path.len() {
        along[k] = along[k - 1] + path[k - 1].distance(path[k]);
    }
    let mut best = None;
    // The current ride: where it started, and its last point and way.
    let mut cur: Option<(usize, usize, usize)> = None;
    for k in 0..=path.len() {
        let w = if k < path.len() { on(path[k]) } else { None };
        cur = match (cur, w) {
            (None, Some(w)) => Some((k, k, w)),
            (Some((a, _, _)), Some(w)) => Some((a, k, w)),
            (Some((a, l, w0)), None) => {
                if k < path.len() && along[k] - along[l] <= RIDE_GAP {
                    Some((a, l, w0))
                } else {
                    if along[l] - along[a] >= RIDE_MIN && l + 1 < path.len() {
                        best = Some((l, w0));
                    }
                    None
                }
            }
            (None, None) => None,
        };
    }
    best
}

/// A road in that leaves way `way` (its line `line`, half width `half`) at
/// point `last` of `path`: it meets the way square on its side there, at
/// the way's edge, and runs on along `path` from clear of the way. The join
/// and the road from it.
pub fn side_join(path: &[Vec2], last: usize, way: usize, line: &[Vec2], half: f32) -> (Snap, Vec<Vec2>) {
    let (_, seg, q) = nearest(line, path[last]);
    let mut n = (line[seg + 1] - line[seg]).normalize_or_zero().perp();
    if n.dot(path[(last + 2).min(path.len() - 1)] - q) < 0.0 {
        n = -n;
    }
    let at = side_at(q, n, half);
    let rest = std::iter::once(at).chain(path[last + 1..].iter().copied().filter(|p| p.distance(q) > half + 1.0)).collect();
    (Snap::Side { at, dir: n, half, road: way }, rest)
}

/// Whether a road leaving a join along `dir` would turn back on itself to
/// follow `path` (from the join on): its heading over the first
/// `TURN_REACH` m is more than 90 degrees off `dir`. Such a road does not
/// join there end to end; where it runs along the way it found the join
/// on, it meets that way on its side where it leaves it (`ride`).
pub fn turns_back(dir: Vec2, path: &[Vec2]) -> bool {
    let h = head(path, TURN_REACH);
    match (h.first(), h.last()) {
        (Some(&a), Some(&b)) if a.distance(b) > 1.0 => dir.dot(b - a) < 0.0,
        _ => false,
    }
}

/// The least radius of a road's bends, metres: a country road, a footpath
/// or lane; and within `JOIN_EASE` m of a join, where the road must turn no
/// more than `TURN_FAULT` degrees in `TURN_REACH` m.
pub const COUNTRY_RADIUS: f32 = 12.0;
pub const PATH_RADIUS: f32 = 6.0;
pub const JOIN_RADIUS: f32 = 26.0;
pub const JOIN_EASE: f32 = 45.0;
/// How far from a join a road in is reshaped to meet it (`turn_off`,
/// `ease_bends`), metres.
pub const JOIN_REACH: f32 = 90.0;

pub const RIDE_MIN: f32 = 12.0;
pub const RIDE_GAP: f32 = 10.0;
/// A point of a road in this far outside a way's edge is still on it (the
/// search runs on 5 m cells).
pub const RIDE_SLACK: f32 = 4.0;

/// Ease a road's bends to at least `r_min` m radius (`r_min(s, from_end)`
/// at `s` m from the nearer end, 0 the start, 1 the end): the points of a
/// bend tighter than that are moved toward their neighbours' middle, a
/// little at a time, except within `hold` m of each end (a join's lead) and
/// where the move would put the road in the water. The line comes back a
/// point every 2 m, with the tightest radius left where it is still under
/// its limit, and whether the water held it.
pub fn ease_bends(line: &[Vec2], r_min: &dyn Fn(f32, usize) -> f32, hold: [f32; 2], wet: &dyn Fn(Vec2) -> bool) -> (Vec<Vec2>, Option<(f32, Vec2, bool)>) {
    let limit = |s: f32, len: f32| if s <= len - s { r_min(s, 0) } else { r_min(len - s, 1) };
    if line.len() < 3 {
        return (line.to_vec(), None);
    }
    let mut p = resample(line, 2.0);
    let mut watered = false;
    for it in 0..1200 {
        let n = p.len();
        if n < 7 {
            break;
        }
        let mut along = vec![0.0f32; n];
        for k in 1..n {
            along[k] = along[k - 1] + p[k - 1].distance(p[k]);
        }
        let len = along[n - 1];
        let mut tight = vec![false; n];
        let mut any = false;
        for k in 3..n - 3 {
            if circle_radius(p[k - 3], p[k], p[k + 3]) < limit(along[k], len) {
                tight[k - 3..=k + 3].iter_mut().for_each(|t| *t = true);
                any = true;
            }
        }
        if !any {
            break;
        }
        let old = p.clone();
        for k in 1..n - 1 {
            if !tight[k] || along[k] < hold[0] || len - along[k] < hold[1] {
                continue;
            }
            let q = old[k] + ((old[k - 1] + old[k + 1]) * 0.5 - old[k]) * 0.5;
            if wet(q) && !wet(old[k]) {
                watered = true;
            } else {
                p[k] = q;
            }
        }
        if it % 8 == 7 {
            p = resample(&p, 2.0);
        }
    }
    // Where it is still too tight, away from the held ends.
    let n = p.len();
    let mut along = vec![0.0f32; n];
    for k in 1..n {
        along[k] = along[k - 1] + p[k - 1].distance(p[k]);
    }
    let len = along.last().copied().unwrap_or(0.0);
    let mut worst: Option<(f32, Vec2)> = None;
    for k in 3..n.saturating_sub(3) {
        if along[k] < hold[0] || len - along[k] < hold[1] {
            continue;
        }
        let r = circle_radius(p[k - 3], p[k], p[k + 3]);
        if r < limit(along[k], len) * 0.9 && worst.is_none_or(|w| r < w.0) {
            worst = Some((r, p[k]));
        }
    }
    (p, worst.map(|(r, at)| (r, at, watered)))
}

/// A road leaving a join at `at` along `dir` toward the rest of its line
/// (`rest`, from about there on): straight for `lead` m, then round a
/// circle of radius `r` until it heads for a point of `rest` some way on,
/// straight to that point, and on along `rest`. So it turns no faster
/// than the radius allows near the join, whatever the line found does
/// there. A point a metre. None where the turn would run into the water.
pub fn turn_off(at: Vec2, dir: Vec2, rest: &[Vec2], lead: f32, r: f32, wet: &dyn Fn(Vec2) -> bool) -> Option<Vec<Vec2>> {
    let dir = dir.normalize_or_zero();
    let start = at + dir * lead;
    let mut out: Vec<Vec2> = (0..=lead.ceil() as usize).map(|k| at + dir * (k as f32).min(lead)).collect();
    // The point aimed for: the first of `rest` three radii on from the lead,
    // else its last.
    let j = rest.iter().position(|p| p.distance(start) >= 3.0 * r).unwrap_or(rest.len().checked_sub(1)?);
    let target = rest[j];
    let (mut p, mut h) = (start, dir);
    for _ in 0..(std::f32::consts::TAU * r) as usize {
        let to = (target - p).normalize_or_zero();
        let off = h.perp_dot(to).atan2(h.dot(to));
        if off.abs() < 0.02 {
            break;
        }
        let turn = off.signum() * (1.0 / r).min(off.abs());
        h = Vec2::from_angle(turn).rotate(h);
        p += h;
        if wet(p) {
            return None;
        }
        out.push(p);
    }
    let n = p.distance(target).ceil() as usize;
    for k in 1..=n {
        let q = p.lerp(target, k as f32 / n as f32);
        if wet(q) {
            return None;
        }
        out.push(q);
    }
    out.extend_from_slice(&rest[j + 1..]);
    Some(out)
}

fn resample(line: &[Vec2], step: f32) -> Vec<Vec2> {
    super::grow::resample(line, step)
}

/// One road out of a town, where it ends.
#[derive(Clone, Debug)]
pub struct Exit {
    pub at: Vec2,
    /// The heading out of the town there.
    pub out: Vec2,
    /// Half the road's whole width there, pavements included.
    pub half: f32,
    /// Its surface there.
    pub mat: Mat,
    /// The height the town graded it to there.
    pub top: f32,
}

/// A plan 2 town's exits, and what a later event needs to tell whether a
/// point is inside it.
#[derive(Clone, Debug, Default)]
pub struct TownExits {
    pub name: String,
    pub centre: Vec2,
    /// The town's edge, as a polygon round the centre.
    pub outline: Vec<Vec2>,
    pub exits: Vec<Exit>,
    /// Its own roads in `route::RoadLines`, by index.
    pub own: Vec<usize>,
    /// Its roads in (main and country roads) as drawn, each with its half
    /// width.
    pub roads: Vec<(Vec<Vec2>, f32)>,
    /// Built on walkways over the water, where a road may end at a landing.
    pub stilts: bool,
}

impl TownExits {
    pub fn inside(&self, p: Vec2) -> bool {
        self.outline.len() >= 3 && in_poly(&self.outline, p)
    }

    /// The point of its roads in nearest `p`, the distance to it and the
    /// road's half width there.
    pub fn road_in_near(&self, p: Vec2) -> Option<(f32, Vec2, f32)> {
        self.roads.iter().filter(|(l, _)| l.len() >= 2).map(|(l, h)| {
            let (d, _, q) = nearest(l, p);
            (d, q, *h)
        }).min_by(|a, b| a.0.total_cmp(&b.0))
    }
}

impl Exits {
    /// For a way's end at `end` (its other end `other`) that does not start
    /// from an exit, near an exit it lies behind: the point of that town's
    /// roads in where it ends instead, on the road's edge, so it meets the
    /// road as a T and not in the grass beside it.
    pub fn onto_road_in(&self, end: Vec2, other: Vec2) -> Option<Vec2> {
        let t = self.0.iter().rev().find(|t| t.exits.iter().any(|e| e.at.distance(end) < GATE_JOIN && off_bearing(e, other) > BEHIND))?;
        let (d, q, h) = t.road_in_near(end)?;
        (d > h && d < GATE_JOIN).then(|| q + (end - q) / d * h)
    }
}

/// Every plan 2 town's exits so far, oldest first.
#[derive(Clone, Debug, Default)]
pub struct Exits(pub Vec<TownExits>);

impl crate::world::chronicle::EventState for Exits {}

impl Exits {
    /// The exit a road end at `end`, whose other end is `other`, starts
    /// from, as the town and the exit: one within `AT_EXIT` m of `end`; else
    /// the nearest within `GATE_JOIN` m (a gate's reach) where `end` is not
    /// on a way other than that town's own (`ways`) and `other` is not
    /// behind the exit (a path laid beside the road in, which would leave by
    /// the exit and turn back along it); else, where `end` lies
    /// inside a plan 2 town, its exit nearest `other`.
    pub fn exit_for(&self, end: Vec2, other: Vec2, ways: &[(Vec<Vec2>, f32)]) -> Option<(usize, usize)> {
        for (t, town) in self.0.iter().enumerate().rev() {
            if let Some(k) = town.exits.iter().position(|e| e.at.distance(end) < AT_EXIT) {
                return Some((t, k));
            }
        }
        let mut best: Option<(usize, usize, f32)> = None;
        for (t, town) in self.0.iter().enumerate() {
            if ways.iter().enumerate().any(|(w, (l, h))| !town.own.contains(&w) && l.len() >= 2 && nearest(l, end).0 <= h + MET) {
                continue;
            }
            for (k, e) in town.exits.iter().enumerate() {
                let d = e.at.distance(end);
                if d < GATE_JOIN && off_bearing(e, other) <= BEHIND && best.is_none_or(|b| d < b.2) {
                    best = Some((t, k, d));
                }
            }
        }
        if let Some((t, k, _)) = best {
            return Some((t, k));
        }
        let t = self.0.iter().rposition(|t| t.inside(end) && !t.exits.is_empty())?;
        let town = &self.0[t];
        let k = (0..town.exits.len()).min_by(|&a, &b| town.exits[a].at.distance(other).total_cmp(&town.exits[b].at.distance(other)))?;
        Some((t, k))
    }
}

/// An end near an exit whose other end is more than this off the exit's
/// heading does not start from it, degrees.
pub const BEHIND: f32 = 100.0;

/// How far the exit's heading is from the bearing to `to`, degrees.
pub fn off_bearing(e: &Exit, to: Vec2) -> f32 {
    let b = (to - e.at).normalize_or_zero();
    e.out.dot(b).clamp(-1.0, 1.0).acos().to_degrees()
}

/// A polygon of `n` points round `c` along the edge of what `inside` holds,
/// walking out each ray in `step` m to `reach` m.
pub fn outline(c: Vec2, reach: f32, step: f32, n: usize, inside: &dyn Fn(Vec2) -> bool) -> Vec<Vec2> {
    (0..n)
        .map(|k| {
            let d = Vec2::from_angle(k as f32 / n as f32 * std::f32::consts::TAU);
            let mut last = step;
            let mut r = step;
            while r <= reach {
                if inside(c + d * r) {
                    last = r;
                }
                r += step;
            }
            c + d * (last + step * 0.5)
        })
        .collect()
}

/// What an exit leads to once the chronicle has run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    /// A road that is not the town's own within `JOINED` m.
    Joined,
    /// Within `EDGE` m of the world's edge.
    Edge,
    /// A way within `GATE_JOIN` m that it does not reach.
    Short,
    /// On or within `AT_PLACE` m of a placed structure's footprint; or
    /// within `PLACE` m of a named place, a point of interest or a placed
    /// structure, with no way within `GATE_JOIN` m.
    Place,
    Nothing,
}

pub const JOINED: f32 = 6.0;
pub const EDGE: f32 = 12.0;
pub const PLACE: f32 = 30.0;
/// An exit this near a placed structure's footprint ends at it, whatever
/// way lies beyond (a quay's end with a wharf off it), metres.
pub const AT_PLACE: f32 = 6.0;
/// A way laid near a town's road in, outside the town, ends on it or is
/// short of it within this many metres.
pub const SHORT_OF_ROAD: f32 = 25.0;

/// The outcome from the distances to the nearest other way, the world's
/// edge, the nearest place and the nearest placed structure's footprint.
pub fn outcome(road: f32, edge: f32, place: f32, footprint: f32) -> Outcome {
    if road <= JOINED {
        Outcome::Joined
    } else if edge <= EDGE {
        Outcome::Edge
    } else if footprint <= AT_PLACE {
        Outcome::Place
    } else if road <= GATE_JOIN {
        Outcome::Short
    } else if place <= PLACE {
        Outcome::Place
    } else {
        Outcome::Nothing
    }
}

/// The bend at a join, degrees: at the other road's end, how far the other
/// road (heading `other`, away from the join) turns from the town's road
/// carried on (`out`); on its side, how far the town's road is from square
/// to it (`other` along it either way).
pub fn bend(out: Vec2, other: Vec2, side: bool) -> f32 {
    let c = out.normalize_or_zero().dot(other.normalize_or_zero()).clamp(-1.0, 1.0);
    if side {
        // 0 when square, 90 when along it.
        90.0 - c.abs().acos().to_degrees()
    } else {
        c.acos().to_degrees()
    }
}

/// Faults at an exit, by the measures' limits: turning past the join, the
/// tightest radius near it (a road, a footpath), the step in width and in
/// height at it, and the run beside another way.
pub const TURN_FAULT: f32 = 45.0;
pub const RADIUS_FAULT: f32 = 12.0;
pub const RADIUS_FAULT_PATH: f32 = 6.0;
pub const WIDTH_FAULT: f32 = 1.5;
pub const HEIGHT_FAULT: f32 = 0.3;
pub const BESIDE_FAULT: f32 = 20.0;

#[cfg(test)]
mod tests {
    use super::*;

    fn line(a: (f32, f32), b: (f32, f32)) -> Vec<Vec2> {
        let (a, b) = (Vec2::new(a.0, a.1), Vec2::new(b.0, b.1));
        let n = a.distance(b).ceil() as usize;
        (0..=n).map(|k| a.lerp(b, k as f32 / n as f32)).collect()
    }

    /// A gate 20 m past the end of a road running toward the town becomes
    /// that end, and the town's road carries the road's line on.
    #[test]
    fn gate_snaps_to_a_road_end() {
        let roads = vec![(line((0.0, 100.0), (180.0, 100.0)), 1.75)];
        let s = snap_gate(Vec2::new(195.0, 112.0), Vec2::new(400.0, 100.0), &roads, &[], &[]).expect("snapped");
        match s {
            Snap::End { at, dir, half, road } => {
                assert!(at.distance(Vec2::new(180.0, 100.0)) < 1e-3 && road == 0 && half == 1.75);
                assert!(dir.dot(Vec2::X) > 0.999, "carries the road on: {dir:?}");
            }
            _ => panic!("not an end join: {s:?}"),
        }
        // The same end held by a bridge's landing: no join there, and the
        // nearest point on the road is that end, so none at all.
        assert_eq!(snap_gate(Vec2::new(195.0, 112.0), Vec2::new(400.0, 100.0), &roads, &[], &[Vec2::new(181.0, 100.0)]), None);
        // The road laid in two pieces that meet at 180: that is no end; the
        // far piece's own end, 30 m on, is.
        let two = vec![(line((0.0, 100.0), (180.0, 100.0)), 1.75), (line((180.0, 100.0), (210.0, 100.0)), 1.75)];
        let s = snap_gate(Vec2::new(195.0, 112.0), Vec2::new(400.0, 100.0), &two, &[], &[]).expect("snapped");
        assert!(matches!(s, Snap::End { road: 1, .. }) && s.at().distance(Vec2::new(210.0, 100.0)) < 1e-3, "{s:?}");
        // With the far end beyond reach, the joint is a side join, at the
        // road's edge.
        let two = vec![(line((0.0, 100.0), (180.0, 100.0)), 1.75), (line((180.0, 100.0), (300.0, 100.0)), 1.75)];
        let s = snap_gate(Vec2::new(180.0, 130.0), Vec2::new(180.0, 300.0), &two, &[], &[]).expect("snapped");
        assert!(matches!(s, Snap::Side { .. }) && s.at().distance(Vec2::new(180.0, 101.5)) < 1e-3 && s.dir().dot(Vec2::Y) > 0.999, "{s:?}");
        // A junction at the end (a way leaving it at an angle): not an end
        // to join, so the side.
        let fork = vec![(line((0.0, 100.0), (180.0, 100.0)), 1.75), (line((180.0, 100.0), (180.0, 0.0)), 1.75)];
        let s = snap_gate(Vec2::new(200.0, 125.0), Vec2::new(400.0, 300.0), &fork, &[], &[]);
        assert!(!matches!(s, Some(Snap::End { .. })), "{s:?}");
        // An end whose road carried on points away from the town: no join
        // there (the road in finds where it leaves the road instead).
        assert_eq!(snap_gate(Vec2::new(185.0, 110.0), Vec2::new(-200.0, 400.0), &roads, &[], &[]), None);
    }

    /// A town's road in that meets another town's road end to end is the
    /// same join as at a route's end: the same point, the road's line
    /// carried on, its width at that end to taper to.
    #[test]
    fn gate_snaps_to_another_towns_road_end() {
        // Town A's road out ends at 300,300 heading east, tapered to 2.0 m
        // half width at that end; town B lies east.
        let a = vec![(line((100.0, 300.0), (300.0, 300.0)), 2.4)];
        let ends = [Some([2.4, 2.0])];
        let s = snap_gate(Vec2::new(305.0, 304.0), Vec2::new(600.0, 320.0), &a, &ends, &[]).expect("snapped");
        assert_eq!(s, Snap::End { at: Vec2::new(300.0, 300.0), dir: Vec2::X, half: 2.0, road: 0 });
    }

    /// A gate 25 m off the middle of a long road becomes the nearest point
    /// on it, and the town's road leaves it square, toward the town.
    #[test]
    fn gate_snaps_to_a_road_side() {
        let roads = vec![(line((0.0, 100.0), (300.0, 100.0)), 1.2)];
        let s = snap_gate(Vec2::new(150.0, 125.0), Vec2::new(150.0, 300.0), &roads, &[], &[]).expect("snapped");
        match s {
            Snap::Side { at, dir, .. } => {
                // At the road's edge, a quarter metre in.
                assert!(at.distance(Vec2::new(150.0, 100.95)) < 1e-3, "{at:?}");
                assert!(dir.dot(Vec2::Y) > 0.999, "square to the road, toward the town: {dir:?}");
                assert!(bend(dir, Vec2::X, true) < 0.01);
            }
            _ => panic!("not a side join: {s:?}"),
        }
        // Over 40 m off: the gate stays.
        assert_eq!(snap_gate(Vec2::new(150.0, 145.0), Vec2::new(150.0, 300.0), &roads, &[], &[]), None);
    }

    /// A road end inside the town moves to the exit nearest its other end;
    /// one within a few metres of an exit starts from that exit; one outside
    /// the town and away from its exits stays.
    #[test]
    fn road_end_inside_takes_the_nearest_exit() {
        let ex = |x: f32, y: f32, out: Vec2| Exit { at: Vec2::new(x, y), out, half: 2.4, mat: 0, top: 0.0 };
        let c = Vec2::new(500.0, 500.0);
        let town = TownExits {
            roads: Vec::new(),
            name: "t".into(),
            centre: c,
            outline: outline(c, 200.0, 4.0, 72, &|p| p.distance(c) < 150.0),
            exits: vec![ex(500.0, 340.0, -Vec2::Y), ex(660.0, 500.0, Vec2::X), ex(340.0, 500.0, -Vec2::X)],
            own: Vec::new(),
            stilts: false,
        };
        let all = Exits(vec![town]);
        // From the market to somewhere east: the east exit.
        assert_eq!(all.exit_for(c, Vec2::new(1000.0, 520.0), &[]), Some((0, 1)));
        // To the north-west: the west exit is nearer than the north.
        assert_eq!(all.exit_for(Vec2::new(480.0, 480.0), Vec2::new(100.0, 450.0), &[]), Some((0, 2)));
        // At an exit already: that exit, though another is nearer the far end.
        let mut near = all.clone();
        near.0[0].exits.push(ex(500.0, 600.0, Vec2::Y));
        assert_eq!(near.exit_for(Vec2::new(503.0, 602.0), Vec2::new(1000.0, 520.0), &[]), Some((0, 3)));
        assert_eq!(all.exit_for(Vec2::new(337.0, 503.0), Vec2::new(1000.0, 520.0), &[]), Some((0, 2)));
        // Outside the town, within a gate's reach of the east exit: from it,
        // unless the end is on another way already.
        assert_eq!(all.exit_for(Vec2::new(690.0, 510.0), Vec2::new(1000.0, 520.0), &[]), Some((0, 1)));
        let other = [(vec![Vec2::new(690.0, 400.0), Vec2::new(690.0, 600.0)], 1.0)];
        assert_eq!(all.exit_for(Vec2::new(690.0, 510.0), Vec2::new(1000.0, 520.0), &other), None);
        // A path from just off the east exit back past the town's side (as
        // hemlow's footpath beside the road in from 740,980): not from the
        // exit, which it would leave and turn back along.
        assert_eq!(all.exit_for(Vec2::new(690.0, 510.0), Vec2::new(600.0, 700.0), &[]), None);
        // Beyond a gate's reach.
        assert_eq!(all.exit_for(Vec2::new(900.0, 900.0), Vec2::new(1000.0, 520.0), &[]), None);
        // The east exit points 90 degrees off a bearing due north.
        assert!((off_bearing(&all.0[0].exits[1], Vec2::new(660.0, 0.0)) - 90.0).abs() < 0.01);
    }

    /// Past a join: a road carried straight on turns nothing; one that
    /// turns 90 degrees round a 5 m corner turns 90 and is tight; one eased
    /// round 40 m of radius is not.
    #[test]
    fn turning_and_radius_past_a_join() {
        let own: Vec<Vec2> = line((300.0, 300.0), (200.0, 300.0)); // from the join back west
        let straight = line((300.0, 300.0), (400.0, 300.0));
        assert!(turning(&own, &straight) < 0.5);
        let mut corner = line((300.0, 300.0), (305.0, 300.0));
        corner.extend(line((305.0, 300.0), (305.0, 400.0)));
        assert!(turning(&own, &corner) > 85.0);
        let mut through: Vec<Vec2> = own.iter().rev().copied().collect();
        through.extend(corner.iter().copied());
        assert!(tightest(&through).0 < 6.0);
        // A quarter circle of 40 m radius from the join.
        let arc: Vec<Vec2> = (0..=60).map(|k| {
            let a = k as f32 / 60.0 * std::f32::consts::FRAC_PI_2;
            Vec2::new(300.0 + 40.0 * a.sin(), 340.0 - 40.0 * a.cos())
        }).collect();
        assert!(turning(&own, &arc) < TURN_FAULT, "{}", turning(&own, &arc));
        let r = tightest(&arc).0;
        assert!((r - 40.0).abs() < 2.0, "{r}");
        // Eased: a square corner comes out no tighter than asked, away from
        // its held ends.
        let mut sq = line((0.0, 0.0), (100.0, 0.0));
        sq.extend(line((100.0, 0.0), (100.0, 100.0)));
        let (eased, left) = ease_bends(&sq, &|_, _| 20.0, [0.0, 0.0], &|_| false);
        assert!(left.is_none(), "{left:?}");
        assert!(tightest(&eased[2..eased.len() - 2]).0 > 17.0, "{}", tightest(&eased).0);
    }

    /// Off a join toward a line that turns square away at once: the road
    /// leaves straight, turns round the join's radius, and turns no more
    /// than the limit in the 25 m past the join.
    #[test]
    fn a_road_turns_off_a_join_gently() {
        let rest = line((106.0, 100.0), (106.0, 400.0));
        let t = turn_off(Vec2::new(100.0, 100.0), Vec2::X, &rest, 6.0, JOIN_RADIUS, &|_| false).expect("dry");
        let own = line((100.0, 100.0), (0.0, 100.0));
        assert!(turning(&own, &t) <= TURN_FAULT, "{}", turning(&own, &t));
        // Within the join's reach (beyond it `ease_bends` takes over).
        assert!(tightest(&t[..JOIN_EASE as usize]).0 >= JOIN_RADIUS * 0.9, "{}", tightest(&t[..JOIN_EASE as usize]).0);
        assert!(t.last().unwrap().distance(Vec2::new(106.0, 400.0)) < 1e-3);
        // Into water: none.
        assert!(turn_off(Vec2::new(100.0, 100.0), Vec2::X, &rest, 6.0, JOIN_RADIUS, &|p| p.x > 115.0).is_none());
    }

    /// Beside: a road 5 m off another 60 m long is beside it for those 60 m
    /// and the 15 m either side within reach of its ends; one that meets
    /// another square is beside it only near the join.
    /// On: a road laid along another's carriageway.
    #[test]
    fn beside_and_on_another_way() {
        let own = line((0.0, 0.0), (100.0, 0.0));
        let other = line((20.0, 5.0), (80.0, 5.0));
        let (b, _) = alongside(&own, &other, 1.75);
        assert!((b - 90.4).abs() < 3.0, "{b}");
        let cross = line((-200.0, -3.0), (-200.0, 3.0));
        assert!(alongside(&own, &cross, 1.75).0 < BESIDE_FAULT);
        let square = line((0.0, -100.0), (0.0, 100.0));
        assert!(alongside(&own, &square, 1.75).0 < BESIDE_FAULT);
        let (on, _) = overlay(&own, 2.4, &line((10.0, 1.0), (40.0, 1.0)), 1.75);
        assert!((on - 37.0).abs() < 2.0, "{on}");
        assert!(overlay(&own, 2.4, &square, 1.75).0 < 2.0 * 2.4);
    }

    /// A gate within 40 m of the world's edge carries its road on to it.
    #[test]
    fn gates_near_the_edge_reach_it() {
        assert_eq!(to_edge(Vec2::new(30.0, 600.0), 2048.0), Some(Vec2::new(2.0, 600.0)));
        assert_eq!(to_edge(Vec2::new(2020.0, 960.0), 2048.0), Some(Vec2::new(2046.0, 960.0)));
        assert_eq!(to_edge(Vec2::new(540.0, 30.0), 2048.0), Some(Vec2::new(540.0, 2.0)));
        assert_eq!(to_edge(Vec2::new(300.0, 700.0), 2048.0), None);
    }

    /// A road in found from its gate that starts on a way and runs along
    /// it is drawn only from where it leaves the way.
    #[test]
    fn a_road_in_riding_a_way_leaves_it() {
        let ways = vec![(line((0.0, 100.0), (300.0, 100.0)), 1.75)];
        let mut path = line((10.0, 101.0), (150.0, 101.0));
        path.extend(line((150.0, 101.0), (150.0, 300.0)));
        let path = super::super::grow::resample(&path, 2.0);
        let (last, w) = ride(&path, &ways).expect("rides");
        assert_eq!(w, 0);
        assert!(path[last].x > 145.0 && path[last].y < 106.0, "{:?}", path[last]);
        // One that only crosses it does not ride it.
        let cross = super::super::grow::resample(&line((150.0, 50.0), (150.0, 300.0)), 2.0);
        assert_eq!(ride(&cross, &ways), None);
    }

    /// jokulgil 1245,421: the trail ends at the gate running north, so the
    /// end join's heading is south, but the town's road in leaves the gate
    /// north along the trail. Led off the join it looped back on itself;
    /// it turns back, so the road meets the trail where it leaves it, on
    /// its side and square to it.
    #[test]
    fn road_back_along_an_end_rides_it_instead() {
        let trail = vec![Vec2::new(1245.0, 420.0), Vec2::new(1243.0, 390.0), Vec2::new(1241.0, 360.0), Vec2::new(1240.0, 300.0)];
        let ways = vec![(trail.clone(), 1.0)];
        let mut road = super::super::grow::resample(&[Vec2::new(1245.0, 420.0), Vec2::new(1241.0, 362.0)], 2.0);
        road.extend(super::super::grow::resample(&[Vec2::new(1241.0, 362.0), Vec2::new(1300.0, 380.0), Vec2::new(1310.0, 470.0)], 2.0).into_iter().skip(1));
        let snap = snap_gate(road[0], Vec2::new(1310.0, 470.0), &ways, &[Some([1.0, 1.0])], &[]).expect("snaps");
        assert!(matches!(snap, Snap::End { .. }), "{snap:?}");
        assert!(turns_back(snap.dir(), &road));
        let (last, w) = ride(&road, &ways).expect("rides the trail");
        assert_eq!(w, 0);
        let (s, rest) = side_join(&road, last, w, &trail, 1.0);
        assert!(s.at().y < 375.0, "{:?}", s.at());
        let led = crate::world::route::lead_line(s.at(), s.dir(), &rest[1..], 45.0, 2.0);
        // No loop: the line never comes back within 5 m of its join after
        // leaving it, and runs away from the trail.
        let back = led.iter().skip_while(|p| p.distance(s.at()) < 6.0).any(|p| p.distance(s.at()) < 5.0);
        assert!(!back);
        assert!(led.last().unwrap().distance(Vec2::new(1310.0, 470.0)) < 1.0);
        // A road that carries straight on from an end does not turn back.
        let on = super::super::grow::resample(&[Vec2::new(1245.0, 420.0), Vec2::new(1250.0, 480.0)], 2.0);
        assert!(!turns_back(snap.dir(), &on));
    }

    /// A side join's mouth is not the joining road lying on the way, and
    /// a pavement across the mouth or a street run round past its end is
    /// found.
    #[test]
    fn join_mouths() {
        let own = line((0.0, 0.0), (100.0, 0.0));
        let side = line((50.0, 0.0), (50.0, 80.0));
        assert!(overlay(&own, 2.4, &side, 2.4).0 > 4.8);
        assert!(overlay(&own, 2.4, &off_mouth(&side, &own, 2.4, 2.4), 2.4).0 < 1.0);
        // One that rides the way for 30 m before leaving still lies on it.
        let mut rider = line((20.0, 0.5), (50.0, 0.5));
        rider.push(Vec2::new(50.0, 80.0));
        assert!(overlay(&own, 2.4, &off_mouth(&rider, &own, 2.4, 2.4), 2.4).0 > 20.0);
        // The town's street ends at 0,0 heading out +x onto a way across
        // it at x = 3.
        let e = Exit { at: Vec2::ZERO, out: Vec2::X, half: 3.9, mat: 7, top: 0.0 };
        let off = |p: Vec2| (p.x - 3.0).abs() > 3.0;
        let square = |p: Vec2| if p.x <= 0.0 && p.y.abs() <= 2.4 { 7 } else if p.x <= 0.0 && p.y.abs() <= 3.9 { 9 } else { 0 };
        assert_eq!(mouth(&e, 9, &square, &off), (false, false));
        // A kerb across the end.
        let kerbed = |p: Vec2| if p.x <= -0.5 { 7 } else if p.x <= 0.5 { 9 } else { 0 };
        assert_eq!(mouth(&e, 9, &kerbed, &off).0, true);
        // A round end, past a way that only starts 6 m on.
        let far = |p: Vec2| (p.x - 6.0).abs() > 2.0;
        let disc = |p: Vec2| if p.x <= 0.0 && p.y.abs() <= 2.4 || p.length() <= 2.4 { 7 } else { 0 };
        assert_eq!(mouth(&e, 9, &disc, &far), (false, true));
        // chepworth 544,172: the main street (2.4 m and a 1.5 m pavement)
        // runs on to its end on the lanes' joint, and its kerb runs round
        // the end in a U across the mouth.
        let u = |p: Vec2| {
            let d = if p.x <= 0.0 { p.y.abs() } else { p.length() };
            if d <= 2.4 { 7 } else if d <= 3.9 { 9 } else { 0 }
        };
        assert_eq!(mouth(&e, 9, &u, &off).0, true);
    }

    /// The check's outcomes, in order of precedence.
    #[test]
    fn exit_outcomes() {
        let far = 100.0;
        assert_eq!(outcome(2.0, 5.0, 1.0, far), Outcome::Joined);
        assert_eq!(outcome(10.0, 5.0, 1.0, far), Outcome::Edge);
        assert_eq!(outcome(10.0, 50.0, 20.0, far), Outcome::Short);
        assert_eq!(outcome(50.0, 50.0, 20.0, far), Outcome::Place);
        assert_eq!(outcome(50.0, 50.0, 40.0, far), Outcome::Nothing);
        // An exit on a quay by a shed, with a wharf's deck 18 m on: at the
        // place, not short of the wharf. One 8 m off the shed is short.
        assert_eq!(outcome(18.0, 50.0, 10.0, 0.0), Outcome::Place);
        assert_eq!(outcome(18.0, 50.0, 10.0, 5.0), Outcome::Place);
        assert_eq!(outcome(18.0, 50.0, 10.0, 8.0), Outcome::Short);
        // A road carried on straight bends nothing; a side road square to
        // another bends nothing; one 40 degrees off square bends 40.
        assert!(bend(Vec2::X, Vec2::X, false) < 0.01);
        let off = Vec2::from_angle(50f32.to_radians());
        assert!((bend(off, Vec2::X, true) - 40.0).abs() < 0.01);
    }
}
