//! Plan 2's clean-up of the street graph, once every district has its
//! streets.
//!
//! `resolve_ends` settles every street that ends at nothing: it is joined to
//! a street ahead over the ground, closes a grid's edge, is kept as a court,
//! or is taken off back to its last junction. `tidy_junctions` makes the
//! junctions sound: spaced along their streets, four arms at most, arms
//! apart, no tiny blocks, and no street close beside a more important one.
//! Lanes are smoothed first so their bends, not their 5 m zigzags, set the
//! angles. Main, country and quay roads are never moved or removed.
//!
//! Every change to a junction is tried and kept only if it lowers the count
//! of faults round it (`faults`), so a fix in one place doesn't make a fault
//! next door.

use super::graph::{cross, seg_foot, Graph};
use super::metrics::{class, importance, spacing};
use super::{rank, Districts, Ground, Spec, Style};
use glam::Vec2;
use std::collections::{BTreeMap, BTreeSet};

/// A street end kept on purpose: where it ends, and the way the street runs
/// into it. The rest is filled in by `lots`, which lays the court out.
#[derive(Clone, Copy, Debug)]
pub struct Court {
    pub at: Vec2,
    pub dir: Vec2,
    /// The middle of the paved widening at the end, and its radius in
    /// metres (0: no room for one, and the lane just stops).
    pub c: Vec2,
    pub r: f32,
    /// The radius of the unpaved bed a tree stands in (0: no tree).
    pub bed: f32,
    /// Something stands in the middle of the widening.
    pub piece: bool,
    /// A building stands across the end, facing back down the lane.
    pub closed: bool,
}

impl Court {
    pub fn new(at: Vec2, dir: Vec2) -> Court {
        Court { at, dir, c: at, r: 0.0, bed: 0.0, piece: false, closed: false }
    }
}

/// How far ahead a street end looks for a street to join, metres.
const REACH: f32 = 80.0;
/// A join longer than this (m) outside a grid is bowed, not straight.
const LONG_JOIN: f32 = 40.0;
/// And how far either side of straight on, degrees.
const CONE: f32 = 50.0;
/// A join bends over at most this much at its end to meet a street square.
const SQUARE_UP: f32 = 12.0;
/// A perimeter link joins streets within this many degrees of parallel...
const PERIM_PAR: f32 = 15.0;
/// ...along a line within this many degrees of square to them...
const PERIM_SQUARE: f32 = 25.0;
/// ...and no longer than this, metres (1.4 times the widest grid spacing).
const PERIM_MAX: f32 = 130.0;
/// A court is this long from its last junction, metres.
const COURT_MIN: f32 = 25.0;
const COURT_MAX: f32 = 70.0;
/// An arm's direction is taken over this much of it (as `metrics` does).
const ARM: f32 = 7.0;
/// Adjacent arms closer than this, degrees, are a sharp junction.
const SHARP: f32 = 50.0;
/// Closer than this, a sliver, even between streets of one class.
const SLIVER: f32 = 35.0;
/// Blocks smaller than this, square metres, are too small.
const SMALL_BLOCK: f32 = 150.0;
/// Junctions this close are one paved place.
const ONE_JUNCTION: f32 = 8.0;
/// A street this close alongside a more important one...
const BESIDE_GAP: f32 = 16.0;
/// ...for longer than this runs beside it.
const BESIDE_RUN: f32 = 20.0;
/// Nearest a new link passes another street, away from its ends.
const CLEAR: f32 = 4.0;
/// Nearest it runs alongside one.
const SIDE_GAP: f32 = 9.0;

/// What each fault weighs in `faults`. A fix is kept when the weight round
/// it falls, so a join that ends one dead end but makes a tight pair or a
/// tiny block is refused.
const W_END: f32 = 5.0;
const W_TIGHT: f32 = 6.0;
const W_MANY: f32 = 6.0;
const W_SMALL: f32 = 6.0;
const W_SLIVER: f32 = 5.0;
const W_SHARP: f32 = 3.0;
const W_FORK: f32 = 0.5;
const W_BESIDE: f32 = 6.0;

/// Roads tidying never moves or removes: the roads in, the quays and the
/// ring (the line of the old wall).
fn fixed_line(r: u8) -> bool {
    matches!(r, rank::MAIN | rank::COUNTRY | rank::QUAY | rank::RING)
}

/// Roads tidying may take a piece off but never moves: a quay's short
/// stretch between two junctions may go, but no quay leaves the water.
fn removable(r: u8) -> bool {
    !matches!(r, rank::MAIN | rank::COUNTRY | rank::RING)
}

/// Roads whose ends are left alone: main and country roads end at gates.
/// A quay's end may be joined on to a street, but is never cut back.
fn road_end(r: u8) -> bool {
    matches!(r, rank::MAIN | rank::COUNTRY)
}

/// The angle between two directions, degrees (0 to 180).
fn angle(a: Vec2, b: Vec2) -> f32 {
    a.dot(b).clamp(-1.0, 1.0).acos().to_degrees()
}

/// The ends kept as courts, by node.
#[derive(Default)]
pub struct Kept {
    court: BTreeSet<u32>,
    /// Of those, the suburb closes the layout made, which no cap limits.
    closes: BTreeSet<u32>,
}

impl Kept {
    /// The suburb closes: each already ends in a turning circle.
    pub fn new(g: &Graph) -> Kept {
        let mut k = Kept::default();
        for &n in &g.ends {
            let at = g.segs_at(n);
            if at.len() == 1 && g.segs[at[0]].rank == rank::CLOSE {
                k.court.insert(n);
                k.closes.insert(n);
            }
        }
        k
    }

    fn has(&self, n: u32) -> bool {
        self.court.contains(&n)
    }

    /// Each court still a dead end, with the way its street runs into it.
    pub fn courts(&self, g: &Graph) -> Vec<Court> {
        let mut out = Vec::new();
        for &n in &self.court {
            let at = g.segs_at(n);
            if at.len() != 1 {
                continue;
            }
            let c = walk(g, n, at[0], 8.0);
            let p = g.nodes[n as usize];
            let back = g.nodes[c.end() as usize];
            out.push(Court::new(p, (p - back).normalize_or_zero()));
        }
        out
    }
}

/// Clean up the street graph of a plan-2 town; the courts it keeps.
pub fn tidy(g: &mut Graph, dist: &Districts, ground: &dyn Ground, spec: &Spec) -> Vec<Court> {
    let mut kept = Kept::new(g);
    // The nodes on the spec's fixed streets (a race road), which nothing
    // here may move, merge or take off.
    let on_fixed = |p: Vec2| spec.streets.iter().any(|(l, _)| l.windows(2).any(|s| seg_foot(s[0], s[1], p).0 < 0.1));
    // A sealed crossing's nodes are fixed too (`cross::seal`).
    let fixed: BTreeSet<u32> = (0..g.nodes.len() as u32).filter(|&n| deg(g, n) > 0 && (on_fixed(g.nodes[n as usize]) || g.pinned(n))).collect();
    reach_mains(g, dist, ground);
    prune_roads(g, dist, 40.0, &fixed);
    merge_knots(g, &fixed);
    smooth(g, ground, 4);
    for _ in 0..6 {
        let mut changed = resolve_ends(g, dist, ground, spec, &mut kept);
        changed |= tidy_junctions(g, ground, &kept);
        if !changed {
            break;
        }
    }
    // A last pass, so no end is left unsettled whatever the passes did.
    resolve_ends(g, dist, ground, spec, &mut kept);
    // The bends the junction fixes made, rounded off.
    smooth(g, ground, 2);
    kept.courts(g)
}

/// Main and country road stubs shorter than `min` m past their last
/// junction go (a main road run on past the quay into the harbour, say), as
/// plan 1's `prune(40)` takes them: where roads end is a later stage's
/// work, so they are left as plan 1 leaves them.
/// A main road's end out at the town's edge is cut back a piece at a time
/// while it stays there, as plan 1's `prune_outer` does.
/// A fixed street is never cut back.
fn prune_roads(g: &mut Graph, dist: &Districts, min: f32, fixed: &BTreeSet<u32>) {
    let meant = g.meant_ends();
    let on_fixed = |g: &Graph, k: usize| fixed.contains(&g.segs[k].a) && fixed.contains(&g.segs[k].b);
    for n in 0..g.nodes.len() as u32 {
        let at = g.segs_at(n);
        if at.len() != 1 || meant[n as usize] || !road_end(g.segs[at[0]].rank) {
            continue;
        }
        let c = walk(g, n, at[0], min);
        if c.len < min && deg(g, c.end()) != 1 && !c.segs.iter().any(|&k| on_fixed(g, k)) {
            for k in c.segs {
                g.segs[k].alive = false;
            }
        }
    }
    let outer = |p: Vec2| dist.sd(p) > -0.15 * dist.radius;
    for _ in 0..12 {
        let mut any = false;
        for n in 0..g.nodes.len() as u32 {
            let at = g.segs_at(n);
            if at.len() == 1 && !meant[n as usize] && g.segs[at[0]].rank == rank::MAIN && outer(g.nodes[n as usize]) && !on_fixed(g, at[0]) {
                g.segs[at[0]].alive = false;
                any = true;
            }
        }
        if !any {
            break;
        }
    }
}

/// A main road that stops inside the town just short of a street (at the
/// edge of the market, say) is carried on to it, as plan 1's `reach_on`
/// does. Tidying leaves main road ends alone otherwise.
fn reach_mains(g: &mut Graph, dist: &Districts, ground: &dyn Ground) {
    let meant = g.meant_ends();
    for n in 0..g.nodes.len() as u32 {
        let at = g.segs_at(n);
        if at.len() != 1 || meant[n as usize] || g.segs[at[0]].rank != rank::MAIN {
            continue;
        }
        let p = g.nodes[n as usize];
        let s = g.segs[at[0]];
        let dir = (p - g.nodes[other(g, at[0], n) as usize]).normalize_or_zero();
        // The country road it was cut from, where the town's edge left a
        // gap between them.
        let country = (0..g.nodes.len() as u32).find(|&o| {
            let q = g.nodes[o as usize];
            let oat = g.segs_at(o);
            oat.len() == 1
                && g.segs[oat[0]].rank == rank::COUNTRY
                && q.distance(p) < 20.0
                && angle(dir, (q - p).normalize_or_zero()) < 30.0
                && g.hits(p, q, Some(n)).iter().all(|h| h.0 >= 0.999)
        });
        if let Some(o) = country {
            g.add_seg(n, o, s.rank, s.district);
            continue;
        }
        if dist.sd(p) > 0.0 {
            continue;
        }
        // Two roads that meet head on at the corner of a third (four roads in
        // to a town with no market) run along one side of the corner each, so
        // neither meets it squarely: they join at the corner itself.
        if let Some(o) = corner_ahead(g, ground, n, dir) {
            g.add_seg(n, o, s.rank, s.district);
            continue;
        }
        let Some(&(_, hk, x)) = g.hits(p, p + dir * 30.0, Some(n)).first() else { continue };
        let steps = (p.distance(x) / 2.0).ceil().max(1.0) as usize;
        if (1..steps).any(|j| ground.wet(p.lerp(x, j as f32 / steps as f32))) {
            continue;
        }
        let (ha, hb) = g.ends_of(hk);
        if (hb - ha).normalize_or_zero().dot(dir).abs() > 0.85 || g.locked(hk) {
            continue;
        }
        let m = g.split(hk, x);
        g.add_seg(n, m, s.rank, s.district);
    }
}

/// The bend or junction of a main road, turning at least 40 degrees, that
/// road end `n` running along `dir` stops within `CORNER` m of.
fn corner_ahead(g: &Graph, ground: &dyn Ground, n: u32, dir: Vec2) -> Option<u32> {
    let p = g.nodes[n as usize];
    (0..g.nodes.len() as u32)
        .filter(|&o| {
            let q = g.nodes[o as usize];
            let d = q.distance(p);
            if o == n || !(0.5..CORNER).contains(&d) || angle(dir, (q - p) / d) > 40.0 || g.pinned(o) {
                return false;
            }
            let at = g.segs_at(o);
            if !(2..4).contains(&at.len()) || at.iter().any(|&k| g.segs[k].rank != rank::MAIN || g.locked(k)) {
                return false;
            }
            let out = |k: usize| (g.nodes[other(g, k, o) as usize] - q).normalize_or_zero();
            let bent = at.len() > 2 || angle(out(at[0]), -out(at[1])) > 40.0;
            // Not back along an arm that is already there.
            let apart = at.iter().all(|&k| angle(out(k), (p - q) / d) > 40.0);
            bent && apart && !ground.wet(p.lerp(q, 0.5)) && g.hits(p, q, Some(n)).iter().all(|h| h.0 >= 0.999)
        })
        .min_by(|&a, &b| g.nodes[a as usize].distance(p).total_cmp(&g.nodes[b as usize].distance(p)))
}

/// How far short of a corner a main road's end still joins it, metres.
const CORNER: f32 = 16.0;

/// Two junctions joined by a piece shorter than `ONE_JUNCTION` become one
/// at its middle, main roads included: where the roads into a market meet
/// a few metres apart they make a knot of slivers. Each moves at most half
/// that, and only where no piece then crosses another and the junction has
/// at most four arms. A junction on a fixed street stays where it is.
fn merge_knots(g: &mut Graph, fixed: &BTreeSet<u32>) {
    for _ in 0..4 {
        let mut any = false;
        for k in 0..g.segs.len() {
            if !g.segs[k].alive {
                continue;
            }
            let (keep, gone) = (g.segs[k].a, g.segs[k].b);
            if fixed.contains(&keep) || fixed.contains(&gone) {
                continue;
            }
            let (pa, pb) = g.ends_of(k);
            if pa.distance(pb) >= ONE_JUNCTION || deg(g, keep) < 3 || deg(g, gone) < 3 {
                continue;
            }
            let m = (pa + pb) * 0.5;
            let other = |kk: usize, n: u32| if g.segs[kk].a == n { g.segs[kk].b } else { g.segs[kk].a };
            let mut moved = Vec::new();
            for n in [keep, gone] {
                for kk in g.segs_at(n) {
                    if kk != k {
                        moved.push((kk, n, other(kk, n)));
                    }
                }
            }
            // A bend reached from both (the third corner of a little
            // triangle) goes with its two pieces.
            let folds: BTreeSet<u32> =
                moved.iter().map(|m| m.2).filter(|&o| deg(g, o) == 2 && moved.iter().filter(|m| m.2 == o).count() == 2).collect();
            moved.retain(|m| !folds.contains(&m.2));
            let arms: BTreeSet<u32> = moved.iter().map(|m| m.2).collect();
            if arms.len() > 4 || arms.contains(&keep) || arms.contains(&gone) || folds.iter().any(|o| fixed.contains(o)) {
                continue;
            }
            let clear = moved.iter().all(|&(_, _, o)| {
                let q = g.nodes[o as usize];
                g.hits(m, q, None).into_iter().all(|(t, h, _)| {
                    let hs = g.segs[h];
                    t >= 0.999 || h == k || [keep, gone, o].contains(&hs.a) || [keep, gone, o].contains(&hs.b)
                })
            });
            if !clear {
                continue;
            }
            g.segs[k].alive = false;
            for n in [keep, gone] {
                for kk in g.segs_at(n) {
                    let o = if g.segs[kk].a == n { g.segs[kk].b } else { g.segs[kk].a };
                    if folds.contains(&o) {
                        g.segs[kk].alive = false;
                    }
                }
            }
            g.nodes[keep as usize] = m;
            // Where both ran to the same node, the more important piece stays.
            let mut to: BTreeMap<u32, usize> = BTreeMap::new();
            for &(kk, n, o) in &moved {
                if n == gone {
                    if g.segs[kk].a == gone {
                        g.segs[kk].a = keep;
                    } else {
                        g.segs[kk].b = keep;
                    }
                }
                match to.get(&o) {
                    Some(&j) => {
                        let (lose, win) = if importance(g.segs[kk].rank) < importance(g.segs[j].rank) { (j, kk) } else { (kk, j) };
                        g.segs[lose].alive = false;
                        to.insert(o, win);
                    }
                    None => {
                        to.insert(o, kk);
                    }
                }
            }
            for &(kk, _, _) in &moved {
                g.index(kk);
            }
            any = true;
        }
        if !any {
            break;
        }
    }
}

// ---------------------------------------------------------------------
// Walking the graph

/// A run of segments from a node through nodes of two arms.
struct Chain {
    nodes: Vec<u32>,
    segs: Vec<usize>,
    len: f32,
}

impl Chain {
    fn end(&self) -> u32 {
        *self.nodes.last().unwrap()
    }
    fn pts(&self, g: &Graph) -> Vec<Vec2> {
        self.nodes.iter().map(|&n| g.nodes[n as usize]).collect()
    }
}

fn other(g: &Graph, k: usize, n: u32) -> u32 {
    let s = g.segs[k];
    if s.a == n {
        s.b
    } else {
        s.a
    }
}

fn deg(g: &Graph, n: u32) -> usize {
    g.segs_at(n).len()
}

/// From node n out along segment k, on through nodes of two arms, to the
/// first node that isn't one, or until `limit` m.
fn walk(g: &Graph, n: u32, k: usize, limit: f32) -> Chain {
    let mut c = Chain { nodes: vec![n], segs: Vec::new(), len: 0.0 };
    let (mut at, mut via) = (n, k);
    loop {
        let m = other(g, via, at);
        c.len += g.nodes[at as usize].distance(g.nodes[m as usize]);
        c.segs.push(via);
        c.nodes.push(m);
        if m == n || c.len >= limit || c.segs.len() > 4000 {
            break;
        }
        let here = g.segs_at(m);
        if here.len() != 2 {
            break;
        }
        via = if here[0] == via { here[1] } else { here[0] };
        at = m;
    }
    c
}

/// The point `s` m along a polyline, and which piece it is on.
fn along(pts: &[Vec2], s: f32) -> (usize, Vec2) {
    let mut acc = 0.0;
    for (i, w) in pts.windows(2).enumerate() {
        let l = w[0].distance(w[1]);
        if acc + l >= s {
            return (i, w[0].lerp(w[1], ((s - acc) / l.max(1e-6)).clamp(0.0, 1.0)));
        }
        acc += l;
    }
    (pts.len().saturating_sub(2), *pts.last().unwrap())
}

fn length(pts: &[Vec2]) -> f32 {
    pts.windows(2).map(|w| w[0].distance(w[1])).sum()
}

/// The direction an arm leaves node n along segment k, over its first `ARM` m.
fn arm_dir(g: &Graph, n: u32, k: usize) -> Vec2 {
    let c = walk(g, n, k, ARM);
    let pts = c.pts(g);
    let (_, q) = along(&pts, ARM.min(c.len));
    let d = (q - pts[0]).normalize_or_zero();
    if d == Vec2::ZERO {
        (pts[1] - pts[0]).normalize_or_zero()
    } else {
        d
    }
}

/// The arms of node n round by bearing: (bearing, segment, direction).
fn arms(g: &Graph, n: u32) -> Vec<(f32, usize, Vec2)> {
    let mut out: Vec<(f32, usize, Vec2)> = g
        .segs_at(n)
        .into_iter()
        .map(|k| {
            let d = arm_dir(g, n, k);
            (d.y.atan2(d.x), k, d)
        })
        .collect();
    out.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
    out
}

/// Each pair of neighbouring arms round node n and the angle between them,
/// degrees: (arm, next arm, angle).
fn gaps(arms: &[(f32, usize, Vec2)]) -> Vec<(usize, usize, f32)> {
    let n = arms.len();
    (0..n)
        .map(|i| {
            let j = (i + 1) % n;
            let g = if j > i { arms[j].0 - arms[i].0 } else { arms[j].0 + std::f32::consts::TAU - arms[i].0 };
            (arms[i].1, arms[j].1, g.to_degrees())
        })
        .collect()
}

/// The narrowest angle between neighbouring arms of node n (180 for fewer
/// than three arms).
fn narrowest(g: &Graph, n: u32) -> f32 {
    if deg(g, n) < 3 {
        return 180.0;
    }
    gaps(&arms(g, n)).iter().map(|x| x.2).fold(180.0, f32::min)
}

/// Junctions joined to node n by streets under `ONE_JUNCTION` m, n among
/// them, and how many arms the group has between them.
fn group(g: &Graph, n: u32) -> (Vec<u32>, usize) {
    let mut nodes = vec![n];
    let mut inner = 0;
    let mut i = 0;
    while i < nodes.len() && nodes.len() < 12 {
        let m = nodes[i];
        i += 1;
        for k in g.segs_at(m) {
            let c = walk(g, m, k, ONE_JUNCTION);
            let e = c.end();
            if c.len < ONE_JUNCTION && e != m && deg(g, e) >= 3 {
                inner += 1;
                if !nodes.contains(&e) {
                    nodes.push(e);
                }
            }
        }
    }
    let total: usize = nodes.iter().map(|&m| deg(g, m)).sum();
    // Each inner street was seen from both ends and takes two arms.
    (nodes, total.saturating_sub(inner))
}

/// Nodes with three or more arms.
fn junctions(g: &Graph) -> Vec<u32> {
    (0..g.nodes.len() as u32).filter(|&n| deg(g, n) >= 3).collect()
}

/// Dead ends to settle: one arm, not a road's end, not a court, and (with
/// `quays` false) not a quay's.
fn loose_ends(g: &Graph, kept: &Kept, quays: bool) -> Vec<u32> {
    (0..g.nodes.len() as u32)
        .filter(|&n| {
            let at = g.segs_at(n);
            at.len() == 1 && !road_end(g.segs[at[0]].rank) && (quays || g.segs[at[0]].rank != rank::QUAY) && !kept.has(n)
        })
        .collect()
}

// ---------------------------------------------------------------------
// Counting faults

/// The weight of the faults round the box: dead ends, junctions too close,
/// too crowded or too sharp, and tiny blocks.
fn faults(g: &Graph, lo: Vec2, hi: Vec2, kept: &Kept) -> f32 {
    let inside = |p: Vec2| p.x >= lo.x && p.y >= lo.y && p.x <= hi.x && p.y <= hi.y;
    let segs = g.near(lo, hi);
    let mut nodes: Vec<u32> = segs.iter().flat_map(|&k| [g.segs[k].a, g.segs[k].b]).filter(|&n| inside(g.nodes[n as usize])).collect();
    nodes.sort_unstable();
    nodes.dedup();
    let mut f = 0.0;
    for &n in &nodes {
        let at = g.segs_at(n);
        match at.len() {
            1 if !road_end(g.segs[at[0]].rank) && !kept.has(n) => f += W_END,
            0..=2 => {}
            _ => f += junction_faults(g, n),
        }
    }
    let mut seen = BTreeSet::new();
    for &k in &segs {
        let (a, b) = g.ends_of(k);
        if !inside((a + b) * 0.5) {
            continue;
        }
        for fwd in [true, false] {
            if let Some((area, id, _)) = face(g, k, fwd) {
                if area > 1.0 && area < SMALL_BLOCK && seen.insert(id) {
                    f += W_SMALL;
                }
            }
        }
    }
    f
}

/// The faults at one junction: sharp pairs of arms, tight neighbours, and
/// a crowd of five arms or more.
fn junction_faults(g: &Graph, n: u32) -> f32 {
    let mut f = 0.0;
    for (i, j, gap) in gaps(&arms(g, n)) {
        if gap >= SHARP {
            continue;
        }
        let (ri, rj) = (g.segs[i].rank, g.segs[j].rank);
        if fixed_line(ri) && fixed_line(rj) {
            continue;
        }
        f += if gap < SLIVER {
            W_SLIVER
        } else if class(ri) == class(rj) {
            W_FORK
        } else {
            W_SHARP
        };
        // A little for how sharp, so opening a sharp pair counts.
        f += (SHARP - gap) * 0.02;
    }
    for k in g.segs_at(n) {
        let c = walk(g, n, k, 41.0);
        let e = c.end();
        if e != n && deg(g, e) >= 3 {
            let need = c.segs.iter().map(|&s| spacing(g.segs[s].rank)).fold(40.0, f32::min);
            if c.len < need {
                f += W_TIGHT;
            }
        }
    }
    if group(g, n).1 >= 5 {
        f += W_MANY;
    }
    f
}

/// The face of the graph to the left of segment k walked forward (a to b)
/// or back: its area (blocks positive), an id, and its half-edges. None
/// when the walk runs past 48 steps, a big block or the outside.
fn face(g: &Graph, k0: usize, fwd0: bool) -> Option<(f32, usize, Vec<(usize, bool)>)> {
    let (mut k, mut fwd) = (k0, fwd0);
    let mut area = 0.0;
    let mut id = usize::MAX;
    let mut hes = Vec::new();
    for _ in 0..48 {
        let s = g.segs[k];
        let (from, to) = if fwd { (s.a, s.b) } else { (s.b, s.a) };
        area += g.nodes[from as usize].perp_dot(g.nodes[to as usize]);
        id = id.min(k * 2 + (!fwd) as usize);
        hes.push((k, fwd));
        // At the far node, the half-edge leaving next clockwise from the
        // way back, as `metrics` walks its faces.
        let mut out: Vec<(f32, usize)> = g
            .segs_at(to)
            .into_iter()
            .map(|kk| {
                let d = g.nodes[other(g, kk, to) as usize] - g.nodes[to as usize];
                (d.y.atan2(d.x), kk)
            })
            .collect();
        out.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
        let i = out.iter().position(|&(_, kk)| kk == k)?;
        let nk = out[(i + out.len() - 1) % out.len()].1;
        fwd = g.segs[nk].a == to;
        k = nk;
        if (k, fwd) == (k0, fwd0) {
            return Some((area * 0.5, id, hes));
        }
    }
    None
}

// ---------------------------------------------------------------------
// Changing the graph, with a way back

enum Op {
    Add(usize),
    Kill(usize),
}

/// The changes made to the graph, so a trial can be undone, and the
/// segments of the links laid.
#[derive(Default)]
struct Log(Vec<Op>, Vec<usize>);

impl Log {
    fn add(&mut self, g: &mut Graph, a: u32, b: u32, r: u8, d: u8) -> Option<usize> {
        let k = g.add_seg(a, b, r, d)?;
        self.0.push(Op::Add(k));
        Some(k)
    }

    fn kill(&mut self, g: &mut Graph, k: usize) {
        if g.segs[k].alive {
            g.segs[k].alive = false;
            self.0.push(Op::Kill(k));
        }
    }

    /// `Graph::split`, logged.
    fn split(&mut self, g: &mut Graph, k: usize, p: Vec2) -> u32 {
        let s = g.segs[k];
        let (a, b) = g.ends_of(k);
        if p.distance(a) < 1.0 {
            return s.a;
        }
        if p.distance(b) < 1.0 {
            return s.b;
        }
        self.kill(g, k);
        let n = g.add_node(p);
        self.add(g, s.a, n, s.rank, s.district);
        self.add(g, n, s.b, s.rank, s.district);
        n
    }

    fn undo(self, g: &mut Graph) {
        for op in self.0.into_iter().rev() {
            match op {
                Op::Add(k) => g.segs[k].alive = false,
                Op::Kill(k) => {
                    g.segs[k].alive = true;
                    g.index(k);
                }
            }
        }
    }
}

/// A place a new street starts or ends: a node, or a point on a segment.
#[derive(Clone, Copy, Debug)]
enum Spot {
    Node(u32),
    On(usize, Vec2),
}

/// A new street from one spot to another through `mid`.
#[derive(Clone, Debug)]
struct Link {
    from: Spot,
    to: Spot,
    mid: Vec<Vec2>,
    rank: u8,
    district: u8,
}

/// A change to try: segments taken off, then perhaps a link laid.
#[derive(Clone, Debug)]
struct Move {
    kill: Vec<usize>,
    link: Option<Link>,
    /// What it costs besides faults (metres laid or lost).
    cost: f32,
    /// The box its faults are counted in.
    lo: Vec2,
    hi: Vec2,
}

impl Move {
    fn new(kill: Vec<usize>, link: Option<Link>, cost: f32, round: &[Vec2]) -> Move {
        let lo = round.iter().fold(Vec2::splat(f32::MAX), |a, &p| a.min(p)) - Vec2::splat(45.0);
        let hi = round.iter().fold(Vec2::splat(f32::MIN), |a, &p| a.max(p)) + Vec2::splat(45.0);
        Move { kill, link, cost, lo, hi }
    }
}

fn spot(g: &mut Graph, log: &mut Log, s: Spot) -> Option<u32> {
    match s {
        Spot::Node(n) => (deg(g, n) > 0).then_some(n),
        Spot::On(k, p) => {
            let k = if g.segs[k].alive { k } else { g.nearest(p, 0.3, |_| false)?.0 };
            // Nothing joins a sealed deck, or the street off its end short
            // of where it may branch.
            if g.locked(k) {
                return None;
            }
            Some(log.split(g, k, p))
        }
    }
}

/// Make a move; false (with the graph part changed, for `Log::undo`) if it
/// can't be made or its link would cross a street.
fn apply(g: &mut Graph, log: &mut Log, mv: &Move) -> bool {
    // A sealed crossing is never taken off (`cross::seal`).
    if mv.kill.iter().any(|&k| g.locked(k)) {
        return false;
    }
    for &k in &mv.kill {
        log.kill(g, k);
    }
    let Some(l) = &mv.link else { return true };
    let Some(a) = spot(g, log, l.from) else { return false };
    let Some(b) = spot(g, log, l.to) else { return false };
    if a == b {
        return false;
    }
    let mut pts = vec![g.nodes[a as usize]];
    pts.extend(&l.mid);
    pts.push(g.nodes[b as usize]);
    let last = pts.len() - 2;
    for (i, w) in pts.windows(2).enumerate() {
        let crosses = g.hits(w[0], w[1], None).into_iter().any(|(t, k, _)| {
            let s = g.segs[k];
            let at_a = i == 0 && (s.a == a || s.b == a);
            let at_b = i == last && (s.a == b || s.b == b);
            t < 0.999 && !at_a && !at_b
        });
        if crosses {
            return false;
        }
    }
    let mut cur = a;
    for &p in &l.mid {
        let m = g.add_node(p);
        let Some(k) = log.add(g, cur, m, l.rank, l.district) else { return false };
        log.1.push(k);
        cur = m;
    }
    let Some(k) = log.add(g, cur, b, l.rank, l.district) else { return false };
    log.1.push(k);
    true
}

/// Of the moves, make the one that lowers the faults most for its cost, if
/// it lowers them by more than `need`.
fn best(g: &mut Graph, kept: &Kept, moves: &[Move], need: f32) -> bool {
    let mut pick: Option<(f32, usize)> = None;
    for (i, mv) in moves.iter().enumerate() {
        let before = faults(g, mv.lo, mv.hi, kept);
        let mut log = Log::default();
        let ok = apply(g, &mut log, mv);
        // A link laid close alongside a more important street is a fault
        // `faults` doesn't look for.
        let after = if ok { faults(g, mv.lo, mv.hi, kept) + W_BESIDE * new_beside(g, &log.1) as f32 } else { f32::MAX };
        log.undo(g);
        if !ok {
            continue;
        }
        let gain = after - before + mv.cost;
        if gain < -need && pick.is_none_or(|p| gain < p.0) {
            pick = Some((gain, i));
        }
    }
    let Some((_, i)) = pick else { return false };
    let mut log = Log::default();
    apply(g, &mut log, &moves[i])
}

// ---------------------------------------------------------------------
// Street ends

/// Settle every dead end that isn't a road's: join it to a street, close a
/// grid's edge with it, keep it as a court, or take it off. True if
/// anything changed.
pub fn resolve_ends(g: &mut Graph, dist: &Districts, ground: &dyn Ground, spec: &Spec, kept: &mut Kept) -> bool {
    let mut changed = false;
    for n in loose_ends(g, kept, true) {
        if deg(g, n) != 1 {
            continue;
        }
        let moves = joins(g, dist, ground, kept, n);
        changed |= best(g, kept, &moves, 2.0);
    }
    // What is left becomes a court or goes, the shortest first: taking one
    // branch of a fork off can make the other long enough for a court.
    let mut stuck = BTreeSet::new();
    for _ in 0..1000 {
        changed |= keep_courts(g, dist, ground, spec, kept);
        let shortest = loose_ends(g, kept, false).into_iter().filter(|n| !stuck.contains(n)).min_by(|&a, &b| tail_len(g, a).total_cmp(&tail_len(g, b)).then(a.cmp(&b)));
        let Some(n) = shortest else { break };
        if remove_tail(g, n) {
            changed = true;
        } else {
            stuck.insert(n);
        }
    }
    changed
}

/// How far dead end n runs back to its last junction.
fn tail_len(g: &Graph, n: u32) -> f32 {
    walk(g, n, g.segs_at(n)[0], f32::MAX).len
}

/// The ways a dead end can be joined on: to a street ahead (`join`), or
/// across to a parallel street (`perimeter`), the cheapest few.
fn joins(g: &Graph, dist: &Districts, ground: &dyn Ground, kept: &Kept, n: u32) -> Vec<Move> {
    let k0 = g.segs_at(n)[0];
    let s0 = g.segs[k0];
    let tail = walk(g, n, k0, f32::MAX);
    let mut out = join(g, dist, ground, &tail, s0.rank, s0.district);
    // Only a surveyed grid's streets are closed straight across; a grown
    // lane joined that way would be a ruler line through the blocks.
    let style = dist.styles.get(s0.district as usize).copied();
    if s0.rank == rank::STREET && matches!(style, Some(Style::Grid | Style::Radial)) {
        out.extend(perimeter(g, dist, ground, kept, n, &tail, s0.rank, s0.district));
    }
    out.sort_by(|a, b| a.cost.total_cmp(&b.cost));
    out.truncate(12);
    out
}

/// Joins a dead end to a street ahead of it: from the end, or from 12 or
/// 24 m back along it (a lane that stopped just short of a street at a
/// glancing angle is better met a little way back), along a curve that
/// leaves the way the street was going and meets the other square.
/// Removes the fault of streets that stop just short of another.
fn join(g: &Graph, dist: &Districts, ground: &dyn Ground, tail: &Chain, r: u8, d: u8) -> Vec<Move> {
    let tpts = tail.pts(g);
    let mut acc = vec![0.0f32];
    for w in tpts.windows(2) {
        acc.push(acc.last().unwrap() + w[0].distance(w[1]));
    }
    let own: BTreeSet<usize> = tail.segs.iter().copied().collect();
    let mut out = Vec::new();
    // A quay is never cut back.
    let backs: &[f32] = if r == rank::QUAY { &[0.0] } else { &[0.0, 12.0, 24.0] };
    for &back in backs {
        let Some(i) = acc.iter().position(|&a| a >= back) else { break };
        if i + 1 >= tail.nodes.len() || (i > 0 && tail.len - acc[i] < 15.0) {
            break;
        }
        let from = tail.nodes[i];
        let p = tpts[i];
        let (_, q) = along(&tpts[i..], 6.0f32.min(tail.len - acc[i]));
        let dir = (p - q).normalize_or_zero();
        if dir == Vec2::ZERO {
            continue;
        }
        for (to, x, arrive) in targets(g, p, dir, REACH, &own, &tail.nodes) {
            let v = x - p;
            let dd = v.length();
            if !(3.0..=REACH).contains(&dd) || angle(v / dd, dir) > CONE {
                continue;
            }
            // Outside a grid a long join bends a little, the way a street
            // laid by eye does, rather than running ruler-straight.
            let ruled = matches!(dist.styles.get(d as usize), Some(Style::Grid | Style::Radial));
            let bows: &[f32] = if dd > LONG_JOIN && !ruled { &[0.08, -0.08] } else { &[0.0] };
            for &bow in bows {
                let Some(mid) = curve(p, dir, x, arrive, bow) else { continue };
                let mut full = vec![p];
                full.extend(&mid);
                full.push(x);
                if !fit(g, dist, ground, &full, &own) {
                    continue;
                }
                let len = length(&full);
                let link = Link { from: Spot::Node(from), to, mid, rank: r, district: d };
                out.push(Move::new(tail.segs[..i].to_vec(), Some(link), 0.02 * len + 0.03 * back, &full));
            }
        }
    }
    out
}

/// Where a street from p heading `dir` could meet another within `reach`:
/// the foot of p on each segment near, where its line ahead crosses one,
/// and the nodes on streets near. Each with the way to arrive: square to
/// the street, or into the widest gap of a junction. Not the segments in
/// `own` nor the nodes in `skip`.
fn targets(g: &Graph, p: Vec2, dir: Vec2, reach: f32, own: &BTreeSet<usize>, skip: &[u32]) -> Vec<(Spot, Vec2, Vec2)> {
    let mut out = Vec::new();
    let mut nodes = BTreeSet::new();
    for k in g.near(p - Vec2::splat(reach), p + Vec2::splat(reach)) {
        if own.contains(&k) {
            continue;
        }
        let s = g.segs[k];
        let (a, b) = g.ends_of(k);
        let t = (b - a).normalize_or_zero();
        let mut xs = vec![seg_foot(a, b, p).1];
        if let Some((tt, _)) = cross(p, p + dir * reach, a, b) {
            xs.push(p + dir * reach * tt);
        }
        for x in xs {
            if x.distance(a) > 1.5 && x.distance(b) > 1.5 {
                out.push((Spot::On(k, x), x, square_to(t, p, x)));
            }
        }
        nodes.insert(s.a);
        nodes.insert(s.b);
    }
    for m in nodes {
        if skip.contains(&m) {
            continue;
        }
        let x = g.nodes[m as usize];
        let at = g.segs_at(m);
        let arrive = match at.len() {
            2 => {
                let (u, w) = (g.nodes[other(g, at[0], m) as usize], g.nodes[other(g, at[1], m) as usize]);
                square_to((w - u).normalize_or_zero(), p, x)
            }
            1 => {
                // Head on into another dead end that faces p, so the two
                // become one street.
                let c = walk(g, m, at[0], 6.0);
                let dm = (x - g.nodes[c.end() as usize]).normalize_or_zero();
                if dm.dot(p - x) <= 0.0 {
                    continue;
                }
                -dm
            }
            n if n >= 3 => {
                // Into the widest gap that faces p.
                let arms = arms(g, m);
                let mut best: Option<(f32, Vec2)> = None;
                for (i, _, gap) in gaps(&arms) {
                    let a0 = arms.iter().find(|a| a.1 == i).unwrap().0;
                    let mid = a0 + gap.to_radians() * 0.5;
                    let bis = Vec2::new(mid.cos(), mid.sin());
                    if bis.dot(p - x) > 0.0 && best.is_none_or(|b| gap > b.0) {
                        best = Some((gap, bis));
                    }
                }
                match best {
                    Some((_, bis)) => -bis,
                    None => continue,
                }
            }
            _ => continue,
        };
        out.push((Spot::Node(m), x, arrive));
    }
    out
}

/// The way to travel to arrive at x on a street running along `t`,
/// square to it, from p's side.
fn square_to(t: Vec2, p: Vec2, x: Vec2) -> Vec2 {
    let nrm = Vec2::new(-t.y, t.x);
    if nrm.dot(x - p) < 0.0 {
        -nrm
    } else {
        nrm
    }
}

/// A gentle curve from p leaving along `dir` to x arriving along `arrive`,
/// its last stretch (up to `SQUARE_UP` m) bent to meet square, bowed to
/// one side by `bow` times its length: its inner points about 4 m apart, or
/// None if it turns too hard anywhere.
fn curve(p: Vec2, dir: Vec2, x: Vec2, arrive: Vec2, bow: f32) -> Option<Vec<Vec2>> {
    let d = p.distance(x);
    let c = (x - p) / d.max(1e-3);
    let side = Vec2::new(-c.y, c.x) * bow * d;
    let p1 = p + dir * d * 0.4 + side;
    let p2 = x - arrive * (d * 0.45).min(SQUARE_UP) + side;
    let n = ((d / 4.0).ceil() as usize).max(1);
    let pts: Vec<Vec2> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            p * (u * u * u) + p1 * (3.0 * u * u * t) + p2 * (3.0 * u * t * t) + x * (t * t * t)
        })
        .collect();
    let mut prev = dir;
    for w in pts.windows(2) {
        let s = (w[1] - w[0]).normalize_or_zero();
        if s == Vec2::ZERO || angle(prev, s) > 40.0 {
            return None;
        }
        prev = s;
    }
    // It arrives within 30 degrees of square.
    if angle(prev, arrive) > 30.0 {
        return None;
    }
    Some(pts[1..n].to_vec())
}

/// Can a street be laid along `pts` (ends included)? Its inner points on
/// dry, free ground inside the town, nowhere steep, clear of every street
/// but the ones in `own` away from its ends, and not running alongside one.
fn fit(g: &Graph, dist: &Districts, ground: &dyn Ground, pts: &[Vec2], own: &BTreeSet<usize>) -> bool {
    for w in pts.windows(2) {
        let l = w[0].distance(w[1]).max(0.5);
        if (ground.height(w[1]) - ground.height(w[0])).abs() / l > 0.22 {
            return false;
        }
    }
    let total = length(pts);
    let mut s = 0.0;
    for i in 1..pts.len().saturating_sub(1) {
        s += pts[i].distance(pts[i - 1]);
        let q = pts[i];
        if ground.wet(q) || ground.taken(q) || dist.sd(q) > 3.0 {
            return false;
        }
        let from_ends = s.min(total - s);
        if from_ends > 6.0 && g.nearest(q, CLEAR, |k| own.contains(&k)).is_some() {
            return false;
        }
        let t = (pts[i + 1] - pts[i - 1]).normalize_or_zero();
        if from_ends > 12.0 && crowded(g, q, t, SIDE_GAP, own) {
            return false;
        }
    }
    true
}

/// `Graph::crowded`, leaving out the segments in `own`.
fn crowded(g: &Graph, p: Vec2, dir: Vec2, gap: f32, own: &BTreeSet<usize>) -> bool {
    g.near(p - Vec2::splat(gap), p + Vec2::splat(gap)).into_iter().any(|k| {
        let (a, b) = g.ends_of(k);
        !own.contains(&k) && seg_foot(a, b, p).0 < gap && (b - a).normalize_or_zero().dot(dir).abs() > 0.82
    })
}

/// Straight from a to b, points about 4 m apart, the ends left out.
fn straight(a: Vec2, b: Vec2) -> Vec<Vec2> {
    let n = ((a.distance(b) / 4.0).ceil() as usize).max(1);
    (1..n).map(|i| a.lerp(b, i as f32 / n as f32)).collect()
}

/// Closes a grid's edge: a dead end joined straight across to a parallel
/// street, square to both, either to its end (both ends settled) or to its
/// side where it runs on past. Removes the fault of grid streets that run
/// out into the fields one beside another.
#[allow(clippy::too_many_arguments)]
fn perimeter(g: &Graph, dist: &Districts, ground: &dyn Ground, kept: &Kept, n: u32, tail: &Chain, r: u8, d: u8) -> Vec<Move> {
    let tpts = tail.pts(g);
    let p = tpts[0];
    let (_, q) = along(&tpts, 6.0f32.min(tail.len));
    let dir = (p - q).normalize_or_zero();
    let own: BTreeSet<usize> = tail.segs.iter().copied().collect();
    let (par, sq) = (PERIM_PAR.to_radians().cos(), PERIM_SQUARE.to_radians().sin());
    // A grid's edge is better closed square than with a curve.
    let bonus = 1.5;
    let mut out = Vec::new();
    let mut ends = BTreeSet::new();
    let add = |to: Spot, x: Vec2, out: &mut Vec<Move>| {
        let v = x - p;
        let len = v.length();
        if !(10.0..=PERIM_MAX).contains(&len) || (v / len).dot(dir).abs() > sq {
            return;
        }
        let mid = straight(p, x);
        let mut full = vec![p];
        full.extend(&mid);
        full.push(x);
        if !fit(g, dist, ground, &full, &own) {
            return;
        }
        let link = Link { from: Spot::Node(n), to, mid, rank: r, district: d };
        out.push(Move::new(Vec::new(), Some(link), 0.02 * len - bonus, &full));
    };
    for k in g.near(p - Vec2::splat(PERIM_MAX), p + Vec2::splat(PERIM_MAX)) {
        if own.contains(&k) {
            continue;
        }
        let s = g.segs[k];
        let (a, b) = g.ends_of(k);
        let t = (b - a).normalize_or_zero();
        if t.dot(dir).abs() < par {
            continue;
        }
        // To its side, where it runs past.
        let along_t = (p - a).dot(b - a) / (b - a).length_squared().max(1e-6);
        if (0.0..=1.0).contains(&along_t) {
            let x = a.lerp(b, along_t);
            let to = if x.distance(a) < 1.0 {
                Spot::Node(s.a)
            } else if x.distance(b) < 1.0 {
                Spot::Node(s.b)
            } else {
                Spot::On(k, x)
            };
            add(to, x, &mut out);
        }
        // To its end, when that is a dead end too, pointing the same way.
        for m in [s.a, s.b] {
            if m == n || !ends.insert(m) {
                continue;
            }
            let at = g.segs_at(m);
            if at.len() != 1 || road_end(g.segs[at[0]].rank) || kept.has(m) {
                continue;
            }
            let c = walk(g, m, at[0], 6.0);
            let dm = (g.nodes[m as usize] - g.nodes[c.end() as usize]).normalize_or_zero();
            let x = g.nodes[m as usize];
            let v = (x - p).normalize_or_zero();
            if dm.dot(dir) >= par && v.dot(dm).abs() <= sq {
                add(Spot::Node(m), x, &mut out);
            }
        }
    }
    out
}

/// Keep some of the dead ends left as courts: 25 to 70 m from their last
/// junction (a longer one cut back to 70), with ground for plots along at
/// least one side most of the way, as many as the district's style allows.
/// The suburb closes are courts already and count against nothing.
fn keep_courts(g: &mut Graph, dist: &Districts, ground: &dyn Ground, spec: &Spec, kept: &mut Kept) -> bool {
    let style_of = |g: &Graph, n: u32| -> Option<Style> {
        let at = g.segs_at(n);
        at.first().and_then(|&k| dist.styles.get(g.segs[k].district as usize).copied())
    };
    let cap = |s: Style| -> usize {
        match s {
            Style::Maze => ((spec.radius / 150.0).round() as usize).max(1),
            Style::Village => {
                if spec.radius < 100.0 {
                    2
                } else {
                    3
                }
            }
            Style::Suburb => usize::MAX,
            _ => 0,
        }
    };
    let styles = [Style::Grid, Style::Radial, Style::Maze, Style::Suburb, Style::Village, Style::Ribbon];
    let mut used = [0usize; 6];
    for &n in kept.court.difference(&kept.closes) {
        if let Some(s) = style_of(g, n) {
            used[styles.iter().position(|&x| x == s).unwrap()] += 1;
        }
    }
    let mut cands: Vec<(f32, u32, Vec<usize>, u32, usize)> = Vec::new();
    for n in loose_ends(g, kept, false) {
        let Some(s) = style_of(g, n) else { continue };
        let si = styles.iter().position(|&x| x == s).unwrap();
        if cap(s) == 0 {
            continue;
        }
        if let Some((quality, trim, at)) = court(g, dist, ground, n) {
            cands.push((quality, n, trim, at, si));
        }
    }
    cands.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut changed = false;
    for (_, _, trim, at, si) in cands {
        if used[si] >= cap(styles[si]) || trim.iter().any(|&k| g.locked(k)) {
            continue;
        }
        for k in trim {
            g.segs[k].alive = false;
        }
        kept.court.insert(at);
        used[si] += 1;
        changed = true;
    }
    changed
}

/// Could dead end n be a court? Its quality (lower better), the segments
/// to cut to bring it to 70 m, and the node it would end at.
fn court(g: &Graph, dist: &Districts, ground: &dyn Ground, n: u32) -> Option<(f32, Vec<usize>, u32)> {
    let k = g.segs_at(n)[0];
    if !matches!(g.segs[k].rank, rank::LANE | rank::CLOSE) {
        return None;
    }
    let t = walk(g, n, k, f32::MAX);
    if deg(g, t.end()) < 3 || t.len < COURT_MIN {
        return None;
    }
    let pts = t.pts(g);
    let (mut i, mut cut) = (0, 0.0);
    while t.len - cut > COURT_MAX && i + 1 < pts.len() {
        cut += pts[i].distance(pts[i + 1]);
        i += 1;
    }
    let len = t.len - cut;
    if !(COURT_MIN..=COURT_MAX + 5.0).contains(&len) {
        return None;
    }
    // Ground for plots: dry, inside the town and free, on one side at least.
    let kept_pts = &pts[i..];
    let (mut good, mut all) = (0, 0);
    let mut s = 4.0;
    while s < len - 4.0 {
        let (j, p) = along(kept_pts, s);
        let tan = (kept_pts[j + 1] - kept_pts[j]).normalize_or_zero();
        let nrm = Vec2::new(-tan.y, tan.x);
        let ok = |q: Vec2| !ground.wet(q) && !ground.taken(q) && dist.sd(q) < -4.0;
        all += 1;
        if ok(p + nrm * 12.0) || ok(p - nrm * 12.0) {
            good += 1;
        }
        s += 8.0;
    }
    if all == 0 || (good as f32) < all as f32 * 0.7 {
        return None;
    }
    Some(((len - 45.0).abs(), t.segs[..i].to_vec(), t.nodes[i]))
}

/// Take a dead end off back to its last junction (or a road or quay it
/// runs into).
fn remove_tail(g: &mut Graph, n: u32) -> bool {
    let at = g.segs_at(n);
    if at.len() != 1 {
        return false;
    }
    let t = walk(g, n, at[0], f32::MAX);
    let mut any = false;
    for k in t.segs {
        let r = g.segs[k].rank;
        if road_end(r) || r == rank::QUAY || g.locked(k) {
            break;
        }
        g.segs[k].alive = false;
        any = true;
    }
    any
}

// ---------------------------------------------------------------------
// Junctions

/// Make the junctions sound: no street beside a more important one, no
/// tiny block, no five-way crowd, no junctions too close, no arms too near
/// each other. True if anything changed.
pub fn tidy_junctions(g: &mut Graph, ground: &dyn Ground, kept: &Kept) -> bool {
    let mut changed = cut_beside(g);
    for _ in 0..3 {
        let mut any = fix_small_blocks(g, kept);
        any |= fix_crowds(g, kept);
        any |= fix_tight(g, kept);
        any |= fix_sharp(g, kept);
        changed |= any;
        if !any {
            break;
        }
    }
    let _ = ground;
    changed
}

/// Move the arm of node n along segment k so it meets `to` (at x) instead:
/// its last `back` m (to the first node past that) give way to a straight
/// piece.
fn rewire(g: &Graph, n: u32, k: usize, back: f32, to: Spot, x: Vec2) -> Option<Move> {
    let s = g.segs[k];
    if fixed_line(s.rank) {
        return None;
    }
    let c = walk(g, n, k, back);
    if c.segs.iter().any(|&kk| fixed_line(g.segs[kk].rank)) {
        return None;
    }
    let anchor = c.end();
    let pa = g.nodes[anchor as usize];
    if anchor == n || pa.distance(x) < 3.0 {
        return None;
    }
    // The new piece carries on from what is left of the arm without a
    // hairpin: it turns at most 60 degrees where it leaves it.
    let at = g.segs_at(anchor);
    if let (2, Some(&rest)) = (at.len(), at.iter().find(|&&kk| !c.segs.contains(&kk))) {
        let back_dir = (pa - g.nodes[other(g, rest, anchor) as usize]).normalize_or_zero();
        if angle(back_dir, (x - pa).normalize_or_zero()) > 60.0 {
            return None;
        }
    }
    let link = Link { from: Spot::Node(anchor), to, mid: straight(pa, x), rank: s.rank, district: s.district };
    Some(Move::new(c.segs.clone(), Some(link), 0.01 * c.len, &[g.nodes[n as usize], pa, x]))
}

/// Take a whole street between two nodes off, if tidying may.
fn drop_chain(g: &Graph, c: &Chain, round: &[Vec2]) -> Option<Move> {
    if c.segs.iter().any(|&k| !removable(g.segs[k].rank)) {
        return None;
    }
    Some(Move::new(c.segs.clone(), None, 0.02 * c.len, round))
}

/// The spot `s` m along chain c, and where it is.
fn spot_along(g: &Graph, c: &Chain, s: f32) -> (Spot, Vec2) {
    let pts = c.pts(g);
    let (i, x) = along(&pts, s);
    let (a, b) = (c.nodes[i], c.nodes[i + 1]);
    if x.distance(pts[i]) < 1.0 {
        (Spot::Node(a), pts[i])
    } else if x.distance(pts[i + 1]) < 1.0 {
        (Spot::Node(b), pts[i + 1])
    } else {
        (Spot::On(c.segs[i], x), x)
    }
}

/// Removes the fault of junctions closer along a street than its class
/// allows: the short street between them goes, or an arm at one is moved
/// onto the other (a crossroads) or slid on past it to the spacing.
fn fix_tight(g: &mut Graph, kept: &Kept) -> bool {
    let mut changed = false;
    for n in junctions(g) {
        for r in g.segs_at(n) {
            if !g.segs[r].alive || deg(g, n) < 3 {
                continue;
            }
            let c = walk(g, n, r, 41.0);
            let e = c.end();
            if e == n || deg(g, e) < 3 {
                continue;
            }
            let need = c.segs.iter().map(|&k| spacing(g.segs[k].rank)).fold(40.0, f32::min);
            if c.len >= need {
                continue;
            }
            let (pn, pe) = (g.nodes[n as usize], g.nodes[e as usize]);
            let mut moves: Vec<Move> = drop_chain(g, &c, &[pn, pe]).into_iter().collect();
            for (x, y, cx) in [(n, e, c.segs[0]), (e, n, *c.segs.last().unwrap())] {
                // The street on past x, straight on from the short one.
                let into = (g.nodes[x as usize] - g.nodes[y as usize]).normalize_or_zero();
                let on = g.segs_at(x).into_iter().filter(|&k| k != cx).max_by(|&a, &b| arm_dir(g, x, a).dot(into).total_cmp(&arm_dir(g, x, b).dot(into)));
                // Or the street crossing at x goes, all its arms, back to
                // the junctions beyond: a back alley across a high street.
                let sides: Vec<Chain> = g.segs_at(x).into_iter().filter(|&k| k != cx && Some(k) != on).map(|k| walk(g, x, k, 50.0)).collect();
                if !sides.is_empty() && sides.iter().all(|sc| sc.len < 50.0 && deg(g, sc.end()) >= 3) {
                    let kill: Vec<usize> = sides.iter().flat_map(|sc| sc.segs.iter().copied()).collect();
                    if kill.iter().all(|&k| removable(g.segs[k].rank)) {
                        let len: f32 = sides.iter().map(|sc| sc.len).sum();
                        moves.push(Move::new(kill, None, 0.02 * len, &[g.nodes[x as usize]]));
                    }
                }
                for side in g.segs_at(x) {
                    if side == cx || Some(side) == on {
                        continue;
                    }
                    for back in [10.0, 16.0, 24.0] {
                        moves.extend(rewire(g, x, side, back, Spot::Node(y), g.nodes[y as usize]));
                        if let Some(on) = on {
                            let extra = need + 2.0 - c.len;
                            let oc = walk(g, x, on, extra + 6.0);
                            if oc.len >= extra + 4.0 {
                                let (to, q) = spot_along(g, &oc, extra);
                                moves.extend(rewire(g, x, side, back, to, q));
                            }
                        }
                    }
                }
            }
            changed |= best(g, kept, &moves, 0.5);
        }
    }
    changed
}

/// Removes the fault of five or more arms at one place: the least
/// important arm is moved 15-25 m along a neighbour, a staggered pair, or
/// a short street of the crowd goes.
fn fix_crowds(g: &mut Graph, kept: &Kept) -> bool {
    let mut changed = false;
    for n in junctions(g) {
        if deg(g, n) < 3 {
            continue;
        }
        let (nodes, count) = group(g, n);
        if count < 5 || nodes.iter().any(|&m| m < n) {
            continue;
        }
        let mut moves = Vec::new();
        for &m in &nodes {
            for r in g.segs_at(m) {
                let rc = walk(g, m, r, f32::MAX);
                let inner = rc.len < ONE_JUNCTION && nodes.contains(&rc.end());
                if inner {
                    continue;
                }
                if deg(g, rc.end()) >= 3 {
                    moves.extend(drop_chain(g, &rc, &[g.nodes[m as usize]]));
                }
                if fixed_line(g.segs[r].rank) {
                    continue;
                }
                for nb in g.segs_at(m) {
                    if nb == r {
                        continue;
                    }
                    let c2 = walk(g, m, nb, 40.0);
                    for s in [15.0, 20.0, 25.0] {
                        if c2.len < s + 5.0 {
                            continue;
                        }
                        let (to, q) = spot_along(g, &c2, s);
                        for back in [12.0, 20.0] {
                            moves.extend(rewire(g, m, r, back, to, q));
                        }
                    }
                }
            }
        }
        changed |= best(g, kept, &moves, 0.5);
    }
    changed
}

/// Removes the fault of arms meeting at under 50 degrees: the lesser arm
/// is bent over its last 8-16 m to meet the other street square (a
/// perpendicular dropped from a point that far back), or goes if it is a
/// short street between junctions.
fn fix_sharp(g: &mut Graph, kept: &Kept) -> bool {
    let mut changed = false;
    for n in junctions(g) {
        if deg(g, n) < 3 {
            continue;
        }
        let sharp: Vec<(usize, usize)> = gaps(&arms(g, n)).into_iter().filter(|x| x.2 < SHARP).map(|x| (x.0, x.1)).collect();
        for (r, s) in sharp {
            if !g.segs[r].alive || !g.segs[s].alive {
                continue;
            }
            let mut moves = Vec::new();
            for (l, o) in [(r, s), (s, r)] {
                let lc = walk(g, n, l, f32::MAX);
                if deg(g, lc.end()) >= 3 && lc.len < 60.0 {
                    moves.extend(drop_chain(g, &lc, &[g.nodes[n as usize]]));
                }
                if fixed_line(g.segs[l].rank) {
                    continue;
                }
                let oc = walk(g, n, o, 40.0);
                let opts = oc.pts(g);
                for back in [8.0, 12.0, 16.0, 24.0, 32.0] {
                    let ac = walk(g, n, l, back);
                    let pa = g.nodes[ac.end() as usize];
                    let mut foot: Option<(f32, usize, Vec2)> = None;
                    for (i, w) in opts.windows(2).enumerate() {
                        let (dd, f, _) = seg_foot(w[0], w[1], pa);
                        if foot.is_none_or(|b| dd < b.0) {
                            foot = Some((dd, i, f));
                        }
                    }
                    let Some((_, i, f)) = foot else { continue };
                    if f.distance(g.nodes[n as usize]) < 3.0 {
                        continue;
                    }
                    let to = if f.distance(opts[i]) < 1.0 {
                        Spot::Node(oc.nodes[i])
                    } else if f.distance(opts[i + 1]) < 1.0 {
                        Spot::Node(oc.nodes[i + 1])
                    } else {
                        Spot::On(oc.segs[i], f)
                    };
                    moves.extend(rewire(g, n, l, back, to, f));
                }
            }
            changed |= best(g, kept, &moves, 0.3);
        }
    }
    changed
}

/// Removes the fault of blocks under 150 m2: one of the block's sides (a
/// street from junction to junction) goes, the one whose loss costs least.
fn fix_small_blocks(g: &mut Graph, kept: &Kept) -> bool {
    let mut changed = false;
    let mut done = BTreeSet::new();
    for k in 0..g.segs.len() {
        for fwd in [true, false] {
            if !g.segs[k].alive {
                continue;
            }
            let Some((area, id, hes)) = face(g, k, fwd) else { continue };
            if !(area > 1.0 && area < SMALL_BLOCK) || !done.insert(id) {
                continue;
            }
            let mut moves = Vec::new();
            for side in sides(g, &hes) {
                let pts: Vec<Vec2> = side.iter().flat_map(|&kk| [g.ends_of(kk).0, g.ends_of(kk).1]).collect();
                if side.iter().any(|&kk| !removable(g.segs[kk].rank)) {
                    continue;
                }
                let len: f32 = side.iter().map(|&kk| g.ends_of(kk).0.distance(g.ends_of(kk).1)).sum();
                moves.push(Move::new(side, None, 0.02 * len, &pts));
            }
            changed |= best(g, kept, &moves, 0.5);
        }
    }
    changed
}

/// The sides of a face: its half-edges split at junctions, as segments.
fn sides(g: &Graph, hes: &[(usize, bool)]) -> Vec<Vec<usize>> {
    let from = |&(k, fwd): &(usize, bool)| if fwd { g.segs[k].a } else { g.segs[k].b };
    let Some(start) = hes.iter().position(|h| deg(g, from(h)) >= 3) else { return vec![hes.iter().map(|h| h.0).collect()] };
    let mut out: Vec<Vec<usize>> = Vec::new();
    for i in 0..hes.len() {
        let h = &hes[(start + i) % hes.len()];
        if deg(g, from(h)) >= 3 || out.is_empty() {
            out.push(Vec::new());
        }
        let last = out.last_mut().unwrap();
        if !last.contains(&h.0) {
            last.push(h.0);
        }
    }
    out
}

/// Removes the fault of a street running close beside a more important one:
/// the stretch alongside (over 20 m within 16 m, within 25 degrees) goes,
/// the whole street if little else is left. The ends this leaves are
/// settled by `resolve_ends`.
fn cut_beside(g: &mut Graph) -> bool {
    let mut seen = BTreeSet::new();
    let mut cuts: Vec<usize> = Vec::new();
    for n in 0..g.nodes.len() as u32 {
        let at = g.segs_at(n);
        if at.len() == 2 || at.is_empty() {
            continue;
        }
        for k in at {
            if !seen.insert(k) || fixed_line(g.segs[k].rank) || g.locked(k) {
                continue;
            }
            let c = walk(g, n, k, f32::MAX);
            for &kk in &c.segs {
                seen.insert(kk);
            }
            // A street that meets the street off a deck's end is that end's
            // way on: it stays.
            if g.pinned(n) || g.pinned(c.end()) {
                continue;
            }
            let pts = c.pts(g);
            for (a, b, _) in beside_runs(g, &c, &BTreeSet::new()) {
                let (a, b) = (if a < 10.0 { -1.0 } else { a - 1.0 }, if b > c.len - 10.0 { c.len + 1.0 } else { b + 1.0 });
                let mut s = 0.0;
                for (i, &kk) in c.segs.iter().enumerate() {
                    let l = pts[i].distance(pts[i + 1]);
                    let m = s + l * 0.5;
                    if m >= a && m <= b && !fixed_line(g.segs[kk].rank) && !g.locked(kk) {
                        cuts.push(kk);
                    }
                    s += l;
                }
            }
        }
    }
    for &k in &cuts {
        g.segs[k].alive = false;
    }
    !cuts.is_empty()
}

/// The stretches of chain c (from, to, metres along it) that run within
/// `BESIDE_GAP` of a more important street and with it for over
/// `BESIDE_RUN` m, as `metrics` counts them, each with whether it touches a
/// segment in `new`.
fn beside_runs(g: &Graph, c: &Chain, new: &BTreeSet<usize>) -> Vec<(f32, f32, bool)> {
    const STEP: f32 = 2.0;
    let par = 25f32.to_radians().cos();
    let pts = c.pts(g);
    // Where each segment starts along the chain.
    let mut starts = vec![0.0f32];
    for w in pts.windows(2) {
        starts.push(starts.last().unwrap() + w[0].distance(w[1]));
    }
    let mut runs: Vec<(f32, f32, bool)> = Vec::new();
    let mut run: Option<(f32, f32, bool)> = None;
    let mut s = 0.0f32;
    let mut i = 0;
    loop {
        let s_here = s.min(c.len);
        while i + 1 < c.segs.len() && starts[i + 1] < s_here {
            i += 1;
        }
        let kk = c.segs[i];
        let (a, b) = (pts[i], pts[i + 1]);
        let q = a.lerp(b, ((s_here - starts[i]) / (starts[i + 1] - starts[i]).max(1e-6)).clamp(0.0, 1.0));
        let t = (b - a).normalize_or_zero();
        let imp = importance(g.segs[kk].rank);
        let near = imp > 0
            && g.near(q - Vec2::splat(BESIDE_GAP), q + Vec2::splat(BESIDE_GAP)).into_iter().any(|o| {
                // The chain's own segments count too (a lane that turns
                // into an alley and folds back beside itself).
                if importance(g.segs[o].rank) >= imp {
                    return false;
                }
                let (oa, ob) = g.ends_of(o);
                seg_foot(oa, ob, q).0 <= BESIDE_GAP && (ob - oa).normalize_or_zero().dot(t).abs() >= par
            });
        let fresh = new.contains(&kk);
        if near {
            run = Some(run.map_or((s_here, s_here + STEP, fresh), |r| (r.0, r.1 + STEP, r.2 || fresh)));
        } else if let Some(r) = run.take() {
            runs.push(r);
        }
        if s >= c.len {
            break;
        }
        s += STEP;
    }
    runs.extend(run);
    // A little short of what `metrics` counts, so smoothing afterwards
    // can't stretch one over.
    runs.retain(|r| r.1 - r.0 > BESIDE_RUN - 4.0);
    runs
}

/// The whole chain segment k is part of.
fn chain_of(g: &Graph, k: usize) -> Chain {
    let a = g.segs[k].a;
    let c = walk(g, a, k, f32::MAX);
    if c.end() == a {
        return c;
    }
    walk(g, c.end(), *c.segs.last().unwrap(), f32::MAX)
}

/// Runs beside a more important street that the segments in `laid` make.
fn new_beside(g: &Graph, laid: &[usize]) -> usize {
    let new: BTreeSet<usize> = laid.iter().copied().filter(|&k| g.segs[k].alive).collect();
    let mut seen = BTreeSet::new();
    let mut count = 0;
    for &k in &new {
        if seen.contains(&k) {
            continue;
        }
        let c = chain_of(g, k);
        seen.extend(c.segs.iter().copied());
        count += beside_runs(g, &c, &new).iter().filter(|r| r.2).count();
    }
    count
}

// ---------------------------------------------------------------------
// Smoothing

/// Removes the fault of lanes that zigzag (a lane is grown 5 m at a time,
/// each step turned a little): each node inside a run of lanes, closes or
/// alleys moves halfway to the middle of its neighbours, `passes` times.
/// Junctions and ends stay put, and a move is skipped if it would cross a
/// street, bring one nearer than it was and under 5 m, or narrow the angle
/// at a junction it leaves.
fn smooth(g: &mut Graph, ground: &dyn Ground, passes: usize) {
    let soft = |r: u8| matches!(r, rank::LANE | rank::CLOSE | rank::ALLEY);
    for _ in 0..passes {
        for v in 0..g.nodes.len() as u32 {
            let ks = g.segs_at(v);
            if ks.len() != 2 || !ks.iter().all(|&k| soft(g.segs[k].rank)) {
                continue;
            }
            let (u, w) = (other(g, ks[0], v), other(g, ks[1], v));
            let (pu, pv, pw) = (g.nodes[u as usize], g.nodes[v as usize], g.nodes[w as usize]);
            let target = pv * 0.5 + (pu + pw) * 0.25;
            if target.distance(pv) < 0.05 || ground.wet(target) {
                continue;
            }
            if !move_ok(g, v, &[u, w], pv, target) {
                continue;
            }
            let before = [narrowest(g, u), narrowest(g, w)];
            g.move_node(v, target);
            let after = [narrowest(g, u), narrowest(g, w)];
            if (0..2).any(|i| after[i] < before[i] - 0.01 && after[i] < SHARP) {
                g.move_node(v, pv);
            }
        }
    }
}

/// Distance between two segments that don't cross.
fn seg_gap(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> f32 {
    seg_foot(c, d, a).0.min(seg_foot(c, d, b).0).min(seg_foot(a, b, c).0).min(seg_foot(a, b, d).0)
}

/// Can node v move from `old` to `new`, its segments to the nodes `nb`
/// crossing nothing and coming no nearer another street than they were,
/// where that is under 5 m?
fn move_ok(g: &Graph, v: u32, nb: &[u32], old: Vec2, new: Vec2) -> bool {
    for &o in nb {
        let po = g.nodes[o as usize];
        let lo = po.min(new).min(old) - Vec2::splat(6.0);
        let hi = po.max(new).max(old) + Vec2::splat(6.0);
        for k in g.near(lo, hi) {
            let s = g.segs[k];
            if [s.a, s.b].iter().any(|&x| x == v || x == o) {
                continue;
            }
            let (a, b) = g.ends_of(k);
            if cross(po, new, a, b).is_some() {
                return false;
            }
            let after = seg_gap(po, new, a, b);
            if after < 5.0 && after < seg_gap(po, old, a, b) - 0.01 {
                return false;
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::super::metrics::metrics;
    use super::super::testkit::{golden, Land};
    use super::super::{extent::Extent, generate};
    use super::*;

    /// Districts that hold everything within 300 m of (256, 256) as one
    /// maze district.
    fn districts(style: Style) -> Districts {
        let w = 128;
        let ext = Extent { lo: Vec2::ZERO, w, h: w, sd: vec![-100.0; w * w], score: vec![0.0; w * w], road: vec![200.0; w * w], water: vec![1e6; w * w], reach: 300.0 };
        Districts { c: Vec2::splat(256.0), radius: 300.0, styles: vec![style, style], ext, ..Default::default() }
    }

    fn line(g: &mut Graph, pts: &[(f32, f32)], r: u8) {
        let pts: Vec<Vec2> = grow_pts(pts);
        g.insert_line(&pts, r, 1, 0.0);
    }

    /// Points every 5 m along a polyline given by its corners.
    fn grow_pts(pts: &[(f32, f32)]) -> Vec<Vec2> {
        let p: Vec<Vec2> = pts.iter().map(|&(x, z)| Vec2::new(x, z)).collect();
        super::super::grow::resample(&p, 5.0)
    }

    fn ends(g: &Graph) -> usize {
        (0..g.nodes.len() as u32).filter(|&n| deg(g, n) == 1).count()
    }

    fn spec_of(style: Style) -> Spec {
        let mut s = super::super::testkit::spec(Vec::new());
        s.radius = 300.0;
        s.core = style;
        s.plan = 2;
        s
    }

    /// Pairs of junctions closer along a street than its class allows.
    fn tight(g: &Graph) -> usize {
        let mut n = 0;
        for j in junctions(g) {
            for k in g.segs_at(j) {
                let c = walk(g, j, k, 41.0);
                let need = c.segs.iter().map(|&s| spacing(g.segs[s].rank)).fold(40.0, f32::min);
                n += (c.end() != j && deg(g, c.end()) >= 3 && c.len < need) as usize;
            }
        }
        n / 2
    }

    #[test]
    fn join_meets_the_street_ahead_square() {
        // Two roads 100 m apart, and a lane off the northern one at 30
        // degrees off square that stops 25 m short of the southern one.
        let mut g = Graph::default();
        line(&mut g, &[(150.0, 200.0), (350.0, 200.0)], rank::MAIN);
        line(&mut g, &[(150.0, 300.0), (350.0, 300.0)], rank::MAIN);
        let a = 30f32.to_radians();
        let end = Vec2::new(200.0, 200.0) + Vec2::new(a.sin(), a.cos()) * (75.0 / a.cos());
        line(&mut g, &[(200.0, 200.0), (end.x, end.y)], rank::LANE);
        assert_eq!(ends(&g), 5);
        let mut kept = Kept::default();
        resolve_ends(&mut g, &districts(Style::Maze), &Land::flat(512.0), &spec_of(Style::Maze), &mut kept);
        // Only the roads' own ends are left.
        assert_eq!(ends(&g), 4);
        assert!(kept.courts(&g).is_empty());
        // It meets the southern road at 60 degrees or more.
        let j = (0..g.nodes.len() as u32).find(|&n| deg(&g, n) == 3 && (g.nodes[n as usize].y - 300.0).abs() < 0.5).expect("a junction on the road");
        assert!(narrowest(&g, j) >= 60.0, "meets at {}", narrowest(&g, j));
    }

    #[test]
    fn perimeter_closes_a_grid_edge() {
        // Three grid streets off a road, ending near one line 60 m out with
        // a river ahead, so nothing is joined straight on.
        let mut g = Graph::default();
        line(&mut g, &[(100.0, 200.0), (300.0, 200.0)], rank::MAIN);
        line(&mut g, &[(150.0, 200.0), (150.0, 260.0)], rank::STREET);
        line(&mut g, &[(200.0, 200.0), (200.0, 262.0)], rank::STREET);
        line(&mut g, &[(250.0, 200.0), (250.0, 258.0)], rank::STREET);
        let land = Land { river: Some(285.0), ..Land::flat(512.0) };
        let mut kept = Kept::default();
        let before = g.segs.iter().filter(|s| s.alive).count();
        resolve_ends(&mut g, &districts(Style::Grid), &land, &spec_of(Style::Grid), &mut kept);
        // The road's two ends stay; the grid streets are joined along the edge.
        assert_eq!(ends(&g), 2);
        assert!(g.segs.iter().filter(|s| s.alive).count() > before, "nothing was laid");
        // All three streets are still there.
        for x in [150.0, 200.0, 250.0] {
            assert!(g.node_near(Vec2::new(x, 250.0), 3.0).is_some_and(|n| deg(&g, n) == 2), "street at {x} went");
        }
    }

    #[test]
    fn courts_by_style() {
        // Two lanes off a road, 40 m and 15 m long, with water just past
        // their ends, so neither can be joined on.
        let build = || {
            let mut g = Graph::default();
            line(&mut g, &[(100.0, 200.0), (400.0, 200.0)], rank::MAIN);
            line(&mut g, &[(180.0, 200.0), (180.0, 160.0)], rank::LANE);
            line(&mut g, &[(300.0, 200.0), (300.0, 185.0)], rank::LANE);
            g
        };
        let land = Land { river: Some(140.0), ..Land::flat(512.0) };
        // In a village the long one is a court, and the short one goes.
        let mut g = build();
        let mut kept = Kept::default();
        resolve_ends(&mut g, &districts(Style::Village), &land, &spec_of(Style::Village), &mut kept);
        let courts = kept.courts(&g);
        assert_eq!(courts.len(), 1);
        assert!((courts[0].at - Vec2::new(180.0, 160.0)).length() < 1.0, "court at {}", courts[0].at);
        assert!(courts[0].dir.y < -0.9);
        assert_eq!(ends(&g), 3, "the road's two ends and the court");
        // A grid has none: both go.
        let mut g = build();
        let mut kept = Kept::default();
        resolve_ends(&mut g, &districts(Style::Grid), &land, &spec_of(Style::Grid), &mut kept);
        assert!(kept.courts(&g).is_empty());
        assert_eq!(ends(&g), 2);
    }

    #[test]
    fn close_junctions_merge() {
        // A loop of lane off each side of a street, leaving it 6 m apart.
        let mut g = Graph::default();
        line(&mut g, &[(100.0, 200.0), (400.0, 200.0)], rank::STREET);
        line(&mut g, &[(200.0, 200.0), (200.0, 150.0), (300.0, 150.0), (300.0, 200.0)], rank::LANE);
        line(&mut g, &[(206.0, 200.0), (206.0, 250.0), (300.0, 250.0), (300.0, 200.0)], rank::LANE);
        assert!(tight(&g) > 0);
        tidy_junctions(&mut g, &Land::flat(512.0), &Kept::default());
        assert_eq!(tight(&g), 0);
        assert_eq!(ends(&g), 2, "only the street's own ends");
    }

    #[test]
    fn fixed_street_nodes_stay_put() {
        // A fixed street north-south, a lane off it at z 200 to a junction
        // 6.7 m away, where two more lanes meet: a knot `merge_knots` would
        // pull off the fixed street's line.
        let fixed = vec![Vec2::new(256.0, 100.0), Vec2::new(256.0, 400.0)];
        let mut g = Graph::default();
        g.insert_line(&super::super::grow::resample(&fixed, 4.0), rank::MAIN, 1, 0.0);
        line(&mut g, &[(256.0, 200.0), (262.0, 203.0)], rank::LANE);
        line(&mut g, &[(262.0, 203.0), (262.0, 150.0), (256.0, 150.0)], rank::LANE);
        line(&mut g, &[(262.0, 203.0), (330.0, 203.0), (330.0, 300.0), (256.0, 300.0)], rank::LANE);
        let on = |p: Vec2| (p.x - 256.0).abs() < 1.5 && p.y >= 99.0 && p.y <= 401.0;
        let before: Vec<(u32, Vec2)> = (0..g.nodes.len() as u32).filter(|&n| deg(&g, n) > 0 && on(g.nodes[n as usize])).map(|n| (n, g.nodes[n as usize])).collect();
        assert!(before.iter().any(|&(_, p)| p.distance(Vec2::new(256.0, 200.0)) < 0.01));
        let mut s = spec_of(Style::Maze);
        s.streets = vec![(fixed.clone(), 6.0)];
        tidy(&mut g, &districts(Style::Maze), &Land::flat(512.0), &s);
        for (n, p) in before {
            assert_eq!(g.nodes[n as usize], p, "a node of the fixed street moved");
        }
        // Every node near the line is on it, and the line is whole.
        for n in 0..g.nodes.len() as u32 {
            let p = g.nodes[n as usize];
            if deg(&g, n) > 0 && on(p) {
                assert!((p.x - 256.0).abs() < 1e-4, "a node at {p} is off the fixed street's line");
            }
        }
        let laid: f32 = g.segs.iter().filter(|s| s.alive && s.rank == rank::MAIN).map(|s| g.nodes[s.a as usize].distance(g.nodes[s.b as usize])).sum();
        assert!((laid - 300.0).abs() < 0.5, "the fixed street is {laid} m long in the graph");
    }

    /// The six golden towns on plan 2: no street ends at nothing but a
    /// quay's, no five
    /// arms, no tiny blocks, nothing alongside, and most of plan 1's
    /// streets and buildings still there. Every court has something in it
    /// or a building across its end, no building stands on a widening, and
    /// no building is under 5 m wide.
    #[test]
    fn golden_towns_plan_two() {
        let mut bad = Vec::new();
        for (name, mut s, land) in golden() {
            let one = metrics(&generate(&s, &land), &land);
            s.plan = 2;
            let plan = generate(&s, &land);
            let two = metrics(&plan, &land);

            println!("{name}\n  {}\n  {} buildings, {:.0} m\n  {}\n  {} buildings, {:.0} m", one.summary(1), one.buildings, one.streets_m, two.summary(2), two.buildings, two.streets_m);
            for (what, ok) in [
                // Quays are never cut back, and one that runs along the
                // shore to the town's edge ends there.
                ("street ends", two.street_ends == two.quay_ends),
                ("5-way", two.many_arms == 0),
                ("small blocks", two.small_blocks == 0),
                ("beside", two.beside == 0.0),
                ("buildings", two.buildings as f32 >= one.buildings as f32 * 0.8),
                ("street length", two.streets_m >= one.streets_m * 0.8),
                ("bare courts", two.bare_courts == 0),
                ("thin", two.thin == 0),
                (
                    "a building on a widening",
                    plan.courts.iter().filter(|c| c.r > 0.0).all(|c| {
                        plan.buildings.iter().all(|b| {
                            let n = b.poly.len();
                            !super::super::extent::in_poly(&b.poly, c.c) && (0..n).all(|k| seg_foot(b.poly[k], b.poly[(k + 1) % n], c.c).0 > c.r)
                        })
                    }),
                ),
            ] {
                if !ok {
                    bad.push(format!("{name}: {what}"));
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
}
