//! Measures of a finished plan, for judging changes to the generator: how
//! many streets end at nothing, how many junctions are too close, too sharp
//! or too crowded, how small the smallest blocks are, and so on. Each comes
//! from the `Plan` alone, so a plan from any version of the generator can be
//! measured the same way.
//!
//! The street graph is rebuilt from `plan.ways`: a way's two end points are
//! its nodes, and ends closer than `SNAP` are one node. Only drawn ways
//! count. The edges of a square (`drawn` false) are not streets, and a fixed
//! street (also not drawn) is the caller's road: a town street cut at its
//! edge is not counted as a free end. Footpaths, drives and turning circles
//! are not in `ways` and are left out.

use super::graph::seg_foot;
use super::{rank, Ground, Plan};
use crate::util::FxHashMap as HashMap;
use glam::Vec2;
use std::f32::consts::TAU;

/// Way ends closer than this are one node, metres.
const SNAP: f32 = 0.5;
/// An arm's direction is taken over this much of it, metres.
const ARM: f32 = 7.0;
/// Adjacent arms closer than this are a sharp junction.
const SHARP: f32 = 50.0;
/// And closer than this a sliver.
const SLIVER: f32 = 35.0;
/// A block smaller than this, square metres, is too small.
const SMALL_BLOCK: f32 = 150.0;
/// A street this close alongside a more important one...
const BESIDE_GAP: f32 = 16.0;
/// ...for longer than this runs beside it.
const BESIDE_RUN: f32 = 20.0;
/// How far a straight run may stray from its chord, metres.
const STRAIGHT_TOL: f32 = 2.0;

#[derive(Clone, Debug, Default)]
pub struct Metrics {
    /// Street nodes with one arm.
    pub free_ends: usize,
    /// Of those, ends of a main or country road.
    pub road_ends: usize,
    /// And of a lesser street.
    pub street_ends: usize,
    /// Of those, ends of a quay (plan 2 leaves a quay's end alone).
    pub quay_ends: usize,
    /// Street ends the plan keeps as courts (`Plan::courts`), not counted
    /// in `free_ends`.
    pub courts: usize,
    /// Pairs of junctions closer along a street than its class allows.
    pub tight: usize,
    /// Adjacent arms at a junction under 50 degrees apart.
    pub sharp: usize,
    /// Of those, under 35 degrees.
    pub slivers: usize,
    /// Junctions with five or more arms (two junctions under 8 m apart
    /// counting as one).
    pub many_arms: usize,
    /// Faces of the street graph under 150 m2.
    pub small_blocks: usize,
    /// Metres of street within 16 m alongside a more important one for
    /// more than 20 m.
    pub beside: f32,
    /// The longest run of a street within 2 m of a straight line, metres.
    pub longest_straight: f32,
    /// The largest change in a street's whole width where it carries on
    /// through a node, metres.
    pub width_step: f32,
    /// Nodes where a wider street's round end shows beyond the kerbs of
    /// the streets it meets (`junction::discs`; plan 1 drawn as plan 1
    /// draws it).
    pub discs: usize,
    pub discs_at: Vec<Vec2>,
    /// Buildings with more than six corners.
    pub hulls: usize,
    /// Courts with nothing standing in them and no building across the end.
    pub bare_courts: usize,
    /// Buildings narrower than 5 m on their shorter side.
    pub thin: usize,
    /// Plan 2: metres of lane laid as steps (landings and flights).
    pub stepped_m: f32,
    /// Plan 2: metres of lane, close and alley steeper than 1 in 6 over 8 m
    /// that are not on steps, and the start of each such stretch.
    pub steep_m: f32,
    pub steep_at: Vec<Vec2>,
    pub buildings: usize,
    /// Drawn streets, metres.
    pub streets_m: f32,
    /// Where each free end is, and whether it is a road's.
    pub ends_at: Vec<(Vec2, bool)>,
    /// Where each court's end is.
    pub courts_at: Vec<Vec2>,
    /// Each court's widening (its middle, or the lane's end when it has
    /// none, and its radius), whether something stands in it and whether
    /// a building closes it.
    pub widenings: Vec<(Vec2, f32, bool, bool)>,
    /// Where each sharp junction is (once per junction).
    pub sharp_at: Vec<Vec2>,
    /// Between each tight pair of junctions.
    pub tight_at: Vec<Vec2>,
    /// A corner of each small block.
    pub small_at: Vec<Vec2>,
    /// The middle of each run counted in `beside`, with the rank of the
    /// street that runs there and of the one it runs beside.
    pub beside_at: Vec<(Vec2, u8, u8)>,
}

impl Metrics {
    /// One clause for the event's summary.
    pub fn summary(&self, plan: u8) -> String {
        let steps = if plan >= 2 { format!(", stepped {:.0} m, steep {:.0} m", self.stepped_m, self.steep_m) } else { String::new() };
        format!(
            "plan {plan}: ends {} ({} road, {} quay), courts {} ({} bare), tight {}, sharp {} ({} sliver), 5-way {}, small blocks {}, beside {:.0} m, straight {:.0} m, width step {:.1} m, discs {}, hulls {}, thin {}{steps}",
            self.free_ends,
            self.road_ends,
            self.quay_ends,
            self.courts,
            self.bare_courts,
            self.tight,
            self.sharp,
            self.slivers,
            self.many_arms,
            self.small_blocks,
            self.beside,
            self.longest_straight,
            self.width_step,
            self.discs,
            self.hulls,
            self.thin
        )
    }

    /// Every measure on a line of its own, then where the ends and sharp
    /// junctions are: for `<name>_metrics.txt` beside the sketch.
    pub fn report(&self, plan: u8) -> String {
        let mut s = format!(
            "plan {plan}\nfree_ends {}\nroad_ends {}\nstreet_ends {}\nquay_ends {}\ncourts {}\nbare_courts {}\nthin {}\ntight {}\nsharp {}\nslivers {}\nmany_arms {}\nsmall_blocks {}\nbeside_m {:.0}\nlongest_straight_m {:.0}\nwidth_step_m {:.1}\ndiscs {}\nhulls {}\nbuildings {}\nstreets_m {:.0}\n",
            self.free_ends,
            self.road_ends,
            self.street_ends,
            self.quay_ends,
            self.courts,
            self.bare_courts,
            self.thin,
            self.tight,
            self.sharp,
            self.slivers,
            self.many_arms,
            self.small_blocks,
            self.beside,
            self.longest_straight,
            self.width_step,
            self.discs,
            self.hulls,
            self.buildings,
            self.streets_m
        );
        if plan >= 2 {
            s += &format!("stepped_m {:.0}\nsteep_m {:.0}\n", self.stepped_m, self.steep_m);
            for p in &self.steep_at {
                s += &format!("steep {:.0},{:.0}\n", p.x, p.y);
            }
        }
        for p in &self.discs_at {
            s += &format!("disc {:.0},{:.0}\n", p.x, p.y);
        }
        for (p, road) in &self.ends_at {
            s += &format!("end {:.0},{:.0} {}\n", p.x, p.y, if *road { "road" } else { "street" });
        }
        for p in &self.courts_at {
            s += &format!("court {:.0},{:.0}\n", p.x, p.y);
        }
        for (p, r, piece, closed) in &self.widenings {
            s += &format!(
                "widening {:.0},{:.0} r {:.1}{}{}\n",
                p.x,
                p.y,
                r,
                if *piece { " centrepiece" } else { "" },
                if *closed { " closed" } else { "" }
            );
        }
        for p in &self.sharp_at {
            s += &format!("sharp {:.0},{:.0}\n", p.x, p.y);
        }
        for p in &self.tight_at {
            s += &format!("tight {:.0},{:.0}\n", p.x, p.y);
        }
        for p in &self.small_at {
            s += &format!("small {:.0},{:.0}\n", p.x, p.y);
        }
        for (p, r, by) in &self.beside_at {
            s += &format!("beside {:.0},{:.0} rank {r} by {by}\n", p.x, p.y);
        }
        s
    }
}

/// One way between two nodes.
struct Edge {
    /// From node `a` to node `b`.
    pts: Vec<Vec2>,
    a: usize,
    b: usize,
    rank: u8,
    /// Carriageway and pavements at `a` and at `b`, metres: plan 2 tapers
    /// a way that carries on into a narrower one.
    width: [f32; 2],
    len: f32,
}

/// An edge as seen from one of its nodes.
#[derive(Clone, Copy)]
struct Arm {
    edge: usize,
    /// Leaves the node along `pts` forward (from `a`).
    fwd: bool,
    /// Its direction over its first `ARM` m.
    dir: Vec2,
    /// The bearing of its first segment, radians: for walking faces.
    first: f32,
}

/// The street graph of a plan.
struct Net {
    nodes: Vec<Vec2>,
    edges: Vec<Edge>,
    arms: Vec<Vec<Arm>>,
}

impl Net {
    fn build(plan: &Plan) -> Net {
        let mut net = Net { nodes: Vec::new(), edges: Vec::new(), arms: Vec::new() };
        let mut grid: HashMap<(i32, i32), Vec<usize>> = HashMap::default();
        let mut node = |nodes: &mut Vec<Vec2>, p: Vec2| -> usize {
            let (cx, cz) = (p.x.floor() as i32, p.y.floor() as i32);
            for dz in -1..=1 {
                for dx in -1..=1 {
                    if let Some(l) = grid.get(&(cx + dx, cz + dz)) {
                        if let Some(&n) = l.iter().find(|&&n| nodes[n].distance(p) < SNAP) {
                            return n;
                        }
                    }
                }
            }
            nodes.push(p);
            grid.entry((cx, cz)).or_default().push(nodes.len() - 1);
            nodes.len() - 1
        };
        for (wi, w) in plan.ways.iter().enumerate().filter(|(_, w)| w.drawn) {
            let mut pts: Vec<Vec2> = Vec::with_capacity(w.pts.len());
            for &p in &w.pts {
                if pts.last().map_or(true, |q: &Vec2| q.distance(p) > 1e-3) {
                    pts.push(p);
                }
            }
            let len = length(&pts);
            if pts.len() < 2 || len < 0.01 {
                continue;
            }
            let a = node(&mut net.nodes, pts[0]);
            let b = node(&mut net.nodes, *pts.last().unwrap());
            let whole = 2.0 * (w.half + w.walk);
            let width = match plan.junctions.as_ref().and_then(|j| j.ways.get(wi)).filter(|d| !d.prof.is_empty()) {
                Some(d) => [d.end_width(0).whole(), d.end_width(1).whole()],
                None => [whole, whole],
            };
            net.edges.push(Edge { pts, a, b, rank: w.rank, width, len });
        }
        net.arms = vec![Vec::new(); net.nodes.len()];
        for (k, e) in net.edges.iter().enumerate() {
            for fwd in [true, false] {
                let pts = net.arm_pts(k, fwd);
                let n = if fwd { e.a } else { e.b };
                let o = net.nodes[n];
                let first = (pts[1] - o).normalize_or_zero();
                let far = point_along(&pts, ARM.min(e.len));
                let dir = (far - o).try_normalize().unwrap_or(first);
                net.arms[n].push(Arm { edge: k, fwd, dir, first: first.y.atan2(first.x) });
            }
        }
        net
    }

    /// An edge's points leaving the node at its `a` end (`fwd`) or `b` end.
    fn arm_pts(&self, edge: usize, fwd: bool) -> Vec<Vec2> {
        let p = &self.edges[edge].pts;
        if fwd {
            p.clone()
        } else {
            p.iter().rev().copied().collect()
        }
    }

    /// The node at the far end of an arm.
    fn far(&self, arm: &Arm) -> usize {
        let e = &self.edges[arm.edge];
        if arm.fwd {
            e.b
        } else {
            e.a
        }
    }
}

fn length(pts: &[Vec2]) -> f32 {
    pts.windows(2).map(|s| s[0].distance(s[1])).sum()
}

/// The point `s` m along a polyline (its end if it is shorter).
fn point_along(pts: &[Vec2], s: f32) -> Vec2 {
    let mut acc = 0.0;
    for w in pts.windows(2) {
        let l = w[0].distance(w[1]);
        if acc + l >= s {
            return w[0].lerp(w[1], ((s - acc) / l.max(1e-6)).clamp(0.0, 1.0));
        }
        acc += l;
    }
    *pts.last().unwrap()
}

/// The angle between two directions, degrees (0 to 180).
fn angle(a: Vec2, b: Vec2) -> f32 {
    a.dot(b).clamp(-1.0, 1.0).acos().to_degrees()
}

/// Main and country roads are one class, then streets (the ring and the
/// quay with them), then lanes, closes and alleys.
pub(super) fn class(r: u8) -> u8 {
    match r {
        rank::MAIN | rank::COUNTRY => 0,
        rank::RING | rank::STREET | rank::QUAY => 1,
        _ => 2,
    }
}

/// Junctions on a street of this rank should be at least this far apart.
pub(super) fn spacing(r: u8) -> f32 {
    [40.0, 25.0, 14.0][class(r) as usize]
}

/// How important a street is, 0 most: for `beside`, finer than `class`.
pub(super) fn importance(r: u8) -> u8 {
    match r {
        rank::MAIN | rank::COUNTRY => 0,
        rank::RING => 1,
        rank::STREET | rank::QUAY => 2,
        rank::LANE | rank::CLOSE => 3,
        _ => 4,
    }
}

pub fn metrics(plan: &Plan, ground: &dyn Ground) -> Metrics {
    let net = Net::build(plan);
    let mut m = Metrics { buildings: plan.buildings.len(), streets_m: net.edges.iter().map(|e| e.len).sum(), ..Default::default() };
    free_ends(&net, plan, &mut m);
    (m.tight, m.tight_at) = tight(&net);
    sharp(&net, &mut m);
    m.many_arms = many_arms(&net);
    m.small_at = faces(&net).into_iter().filter(|&(a, _)| a > 1.0 && a < SMALL_BLOCK).map(|(_, p)| p).collect();
    m.small_blocks = m.small_at.len();
    (m.beside, m.beside_at) = beside(&net);
    m.longest_straight = chains(&net).iter().map(|c| straight(c)).fold(0.0, f32::max);
    m.width_step = width_step(&net, plan);
    m.discs_at = match &plan.junctions {
        Some(lay) => super::junction::discs(plan, lay),
        None => super::junction::discs(plan, &super::junction::Layout::naive(plan)),
    };
    m.discs = m.discs_at.len();
    m.hulls = plan.buildings.iter().filter(|b| corners(&b.poly) > 6).count();
    m.thin = plan.buildings.iter().filter(|b| b.form.is_none_or(|f| f.role == super::massing::Role::Main && f.ty != super::massing::Type::Belfry)).filter(|b| min_width(&b.poly) < THIN).count();
    m.bare_courts = plan.courts.iter().filter(|c| !c.piece && !c.closed).count();
    m.widenings = plan.courts.iter().map(|c| (c.c, c.r, c.piece, c.closed)).collect();
    if let Some(lay) = &plan.junctions {
        // An empty float sum is -0, which would print as "-0".
        m.stepped_m = lay.steps.iter().map(|s| s.len()).sum::<f32>() + 0.0;
        (m.steep_m, m.steep_at) = super::junction::steep(plan, lay, ground);
    }
    m
}

/// A building narrower than this on its shorter side is a sliver, metres.
pub(super) const THIN: f32 = 5.0;

/// How wide an outline is across its narrowest way: the least, over its
/// hull's sides, of how far the outline reaches square to that side.
pub(super) fn min_width(poly: &[Vec2]) -> f32 {
    let n = poly.len();
    if n < 3 {
        return 0.0;
    }
    let mut best = f32::MAX;
    for k in 0..n {
        let (a, b) = (poly[k], poly[(k + 1) % n]);
        let Some(t) = (b - a).try_normalize() else { continue };
        let nrm = Vec2::new(-t.y, t.x);
        let (lo, hi) = poly.iter().fold((f32::MAX, f32::MIN), |(l, h), &p| (l.min((p - a).dot(nrm)), h.max((p - a).dot(nrm))));
        best = best.min(hi - lo);
    }
    best
}

/// Nodes with one arm. An end at the edge of a fixed street is not counted
/// (the town cut its street there), nor one that lies on another street's
/// line without sharing its node (a join the snapping missed).
fn free_ends(net: &Net, plan: &Plan, m: &mut Metrics) {
    let fixed: Vec<(&[Vec2], f32)> = plan.ways.iter().filter(|w| w.fixed).map(|w| (w.pts.as_slice(), w.half)).collect();
    for (n, arms) in net.arms.iter().enumerate() {
        if arms.len() != 1 {
            continue;
        }
        let p = net.nodes[n];
        if fixed.iter().any(|(l, half)| l.windows(2).any(|s| seg_foot(s[0], s[1], p).0 <= half + 2.0)) {
            continue;
        }
        let own = arms[0].edge;
        let touches = net.edges.iter().enumerate().any(|(k, e)| {
            k != own && e.pts.windows(2).any(|s| seg_foot(s[0], s[1], p).0 < 1.0)
        });
        if touches {
            continue;
        }
        if plan.courts.iter().any(|c| c.at.distance(p) < 2.0) {
            m.courts += 1;
            m.courts_at.push(p);
            continue;
        }
        let road = class(net.edges[own].rank) == 0;
        m.free_ends += 1;
        if road {
            m.road_ends += 1;
        } else {
            m.street_ends += 1;
            m.quay_ends += (net.edges[own].rank == rank::QUAY) as usize;
        }
        m.ends_at.push((p, road));
    }
}

/// Pairs of junctions (three or more arms) joined by a street shorter than
/// its class's spacing. The street is followed through nodes of two arms,
/// and its class is that of its least important stretch.
fn tight(net: &Net) -> (usize, Vec<Vec2>) {
    let mut pairs = std::collections::BTreeSet::new();
    for (n, arms) in net.arms.iter().enumerate() {
        if arms.len() < 3 {
            continue;
        }
        for arm in arms {
            let mut arm = *arm;
            let mut len = 0.0;
            let mut need: f32 = 40.0;
            for _ in 0..64 {
                let e = &net.edges[arm.edge];
                len += e.len;
                need = need.min(spacing(e.rank));
                if len >= need {
                    break;
                }
                let at = net.far(&arm);
                match net.arms[at].len() {
                    1 => break,
                    2 => {
                        let Some(next) = net.arms[at].iter().copied().find(|a| !(a.edge == arm.edge && a.fwd != arm.fwd)) else { break };
                        arm = next;
                    }
                    _ => {
                        if at != n {
                            pairs.insert((n.min(at), n.max(at)));
                        }
                        break;
                    }
                }
            }
        }
    }
    (pairs.len(), pairs.iter().map(|&(a, b)| (net.nodes[a] + net.nodes[b]) * 0.5).collect())
}

/// Adjacent arms (round each junction of three or more) closer than
/// `SHARP` degrees, and of those closer than `SLIVER`.
fn sharp(net: &Net, m: &mut Metrics) {
    for (n, arms) in net.arms.iter().enumerate() {
        if arms.len() < 3 {
            continue;
        }
        let mut a: Vec<f32> = arms.iter().map(|a| a.dir.y.atan2(a.dir.x)).collect();
        a.sort_by(|x, y| x.total_cmp(y));
        let mut any = false;
        for k in 0..a.len() {
            let gap = if k + 1 < a.len() { a[k + 1] - a[k] } else { a[0] + TAU - a[k] };
            let gap = gap.to_degrees();
            if gap < SHARP {
                m.sharp += 1;
                any = true;
                if gap < SLIVER {
                    m.slivers += 1;
                }
            }
        }
        if any {
            m.sharp_at.push(net.nodes[n]);
        }
    }
}

/// Junctions with five or more arms. Junctions joined by a street shorter
/// than `ONE_JUNCTION` count as one, since on the ground they are one
/// paved place (Cascadelle's five roads meet at two nodes 7 m apart).
fn many_arms(net: &Net) -> usize {
    const ONE_JUNCTION: f32 = 8.0;
    let mut root: Vec<usize> = (0..net.nodes.len()).collect();
    fn find(root: &mut [usize], mut n: usize) -> usize {
        while root[n] != n {
            root[n] = root[root[n]];
            n = root[n];
        }
        n
    }
    // Arms of each group: the arms of its nodes less both ends of every
    // street inside it.
    let mut arms: Vec<i32> = net.arms.iter().map(|a| a.len() as i32).collect();
    for e in &net.edges {
        if e.len < ONE_JUNCTION && e.a != e.b && net.arms[e.a].len() >= 3 && net.arms[e.b].len() >= 3 {
            let (ra, rb) = (find(&mut root, e.a), find(&mut root, e.b));
            if ra != rb {
                root[rb] = ra;
                arms[ra] += arms[rb] - 2;
            } else {
                arms[ra] -= 2;
            }
        }
    }
    (0..net.nodes.len()).filter(|&n| find(&mut root, n) == n && arms[n] >= 5).count()
}

/// The signed areas of the faces of the street graph, square metres, each
/// with a corner: the blocks are positive, the outside of each connected
/// piece negative. Each face is walked by turning as far clockwise as
/// possible at every node. The graph the generator builds is planar, so
/// these are its blocks between centre lines; where two ways cross without
/// a node the faces they make are wrong.
fn faces(net: &Net) -> Vec<(f32, Vec2)> {
    // Half-edge 2k runs a -> b along edge k, 2k + 1 back.
    let h = net.edges.len() * 2;
    let from = |he: usize| {
        let e = &net.edges[he / 2];
        if he % 2 == 0 {
            e.a
        } else {
            e.b
        }
    };
    let to = |he: usize| {
        let e = &net.edges[he / 2];
        if he % 2 == 0 {
            e.b
        } else {
            e.a
        }
    };
    // The half-edges leaving each node, by bearing.
    let mut out: Vec<Vec<(f32, usize)>> = vec![Vec::new(); net.nodes.len()];
    for (n, arms) in net.arms.iter().enumerate() {
        for a in arms {
            out[n].push((a.first, a.edge * 2 + if a.fwd { 0 } else { 1 }));
        }
        out[n].sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
    }
    let mut seen = vec![false; h];
    let mut areas = Vec::new();
    for start in 0..h {
        if seen[start] {
            continue;
        }
        let mut area = 0.0;
        let mut he = start;
        for _ in 0..h + 1 {
            if seen[he] {
                break;
            }
            seen[he] = true;
            let pts = &net.edges[he / 2].pts;
            let shoelace = pts.windows(2).map(|s| s[0].perp_dot(s[1])).sum::<f32>();
            area += if he % 2 == 0 { shoelace } else { -shoelace };
            // At the far node, the half-edge leaving next clockwise from the
            // way back.
            let v = to(he);
            let twin = he ^ 1;
            debug_assert_eq!(from(twin), v);
            let l = &out[v];
            let Some(i) = l.iter().position(|&(_, e)| e == twin) else { break };
            he = l[(i + l.len() - 1) % l.len()].1;
        }
        areas.push((area * 0.5, net.nodes[from(start)]));
    }
    areas
}

/// Metres of street within `BESIDE_GAP` of a more important street and
/// running with it (within 25 degrees), in runs over `BESIDE_RUN`, and the
/// middle of each run.
fn beside(net: &Net) -> (f32, Vec<(Vec2, u8, u8)>) {
    const STEP: f32 = 2.0;
    let cell = BESIDE_GAP;
    let key = |p: Vec2| ((p.x / cell).floor() as i32, (p.y / cell).floor() as i32);
    let mut grid: HashMap<(i32, i32), Vec<(Vec2, Vec2, u8, u8)>> = HashMap::default();
    for e in &net.edges {
        let imp = importance(e.rank);
        for s in e.pts.windows(2) {
            let (lo, hi) = (key(s[0].min(s[1]) - Vec2::splat(cell)), key(s[0].max(s[1]) + Vec2::splat(cell)));
            for z in lo.1..=hi.1 {
                for x in lo.0..=hi.0 {
                    grid.entry((x, z)).or_default().push((s[0], s[1], imp, e.rank));
                }
            }
        }
    }
    let par = 25f32.to_radians().cos();
    let mut total = 0.0;
    let mut at = Vec::new();
    for e in &net.edges {
        let imp = importance(e.rank);
        if imp == 0 {
            continue;
        }
        let pts = super::grow::resample(&e.pts, STEP);
        if pts.len() < 2 {
            continue;
        }
        let mut run = 0.0;
        let mut first = 0;
        let mut by = 0;
        for k in 0..pts.len() {
            let t = if k + 1 < pts.len() { pts[k + 1] - pts[k] } else { pts[k] - pts[k - 1] }.normalize_or_zero();
            let p = pts[k];
            let near = grid.get(&key(p)).and_then(|l| {
                l.iter().find(|&&(a, b, i, _)| i < imp && seg_foot(a, b, p).0 <= BESIDE_GAP && (b - a).normalize_or_zero().dot(t).abs() >= par).map(|x| x.3)
            });
            if let Some(r) = near {
                if run == 0.0 {
                    first = k;
                    by = r;
                }
                run += STEP;
            } else {
                if run > BESIDE_RUN {
                    total += run;
                    at.push((pts[(first + k) / 2], e.rank, by));
                }
                run = 0.0;
            }
        }
        if run > BESIDE_RUN {
            total += run;
            at.push((pts[(first + pts.len()) / 2], e.rank, by));
        }
    }
    (total, at)
}

/// Streets carried on through nodes: through every node of two arms, and
/// through a junction along the pair of arms most nearly in line, if within
/// 30 degrees of straight. Each edge is in one chain.
fn chains(net: &Net) -> Vec<Vec<Vec2>> {
    // For each node, which arm (by index) carries on into which.
    let mut pair: Vec<HashMap<usize, usize>> = vec![HashMap::default(); net.nodes.len()];
    for (n, arms) in net.arms.iter().enumerate() {
        if arms.len() == 2 {
            pair[n].insert(0, 1);
            pair[n].insert(1, 0);
            continue;
        }
        let mut cand: Vec<(f32, usize, usize)> = Vec::new();
        for i in 0..arms.len() {
            for j in i + 1..arms.len() {
                let dev = 180.0 - angle(arms[i].dir, arms[j].dir);
                if dev < 30.0 {
                    cand.push((dev, i, j));
                }
            }
        }
        cand.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, i, j) in cand {
            if !pair[n].contains_key(&i) && !pair[n].contains_key(&j) {
                pair[n].insert(i, j);
                pair[n].insert(j, i);
            }
        }
    }
    let arm_index = |n: usize, edge: usize, fwd: bool| net.arms[n].iter().position(|a| a.edge == edge && a.fwd == fwd);
    let mut used = vec![false; net.edges.len()];
    let mut out = Vec::new();
    for k0 in 0..net.edges.len() {
        if used[k0] {
            continue;
        }
        used[k0] = true;
        let mut line = net.edges[k0].pts.clone();
        // Onward from b, then back from a.
        for forward in [true, false] {
            let mut arm = Arm { edge: k0, fwd: forward, dir: Vec2::ZERO, first: 0.0 };
            let mut ext: Vec<Vec2> = Vec::new();
            loop {
                let at = net.far(&arm);
                let Some(i) = arm_index(at, arm.edge, !arm.fwd) else { break };
                let Some(&j) = pair[at].get(&i) else { break };
                let next = net.arms[at][j];
                if used[next.edge] {
                    break;
                }
                used[next.edge] = true;
                ext.extend(net.arm_pts(next.edge, next.fwd).into_iter().skip(1));
                arm = next;
            }
            if forward {
                line.extend(ext);
            } else {
                ext.reverse();
                ext.extend(line);
                line = ext;
            }
        }
        out.push(line);
    }
    out
}

/// The longest stretch of a line that stays within `STRAIGHT_TOL` of the
/// chord between its ends, metres.
fn straight(line: &[Vec2]) -> f32 {
    let p = super::grow::resample(line, 2.0);
    let n = p.len();
    let mut along = vec![0.0f32; n];
    for k in 1..n {
        along[k] = along[k - 1] + p[k].distance(p[k - 1]);
    }
    let mut best = 0.0f32;
    for i in 0..n {
        if along[n - 1] - along[i] <= best {
            break;
        }
        let mut j = i + 1;
        while j + 1 < n && (i + 1..=j).all(|k| seg_foot(p[i], p[j + 1], p[k]).0 <= STRAIGHT_TOL) {
            j += 1;
        }
        if j < n {
            best = best.max(along[j] - along[i]);
        }
    }
    best
}

/// The largest change of whole width between ways that carry on from each
/// other, each measured at its end at the node: through a node of two arms,
/// or through a junction between the two arms the road carries on through
/// (the most important pair within 35 degrees of a straight line,
/// `junction::carry_on`).
fn width_step(net: &Net, plan: &Plan) -> f32 {
    let mut worst = 0.0f32;
    for (n, arms) in net.arms.iter().enumerate() {
        // Under a paved square the streets aren't laid.
        if super::junction::on_square(plan, net.nodes[n]) {
            continue;
        }
        let pair = match arms.len() {
            0 | 1 => None,
            2 => Some((arms[0], arms[1])),
            _ => {
                let dirs: Vec<(Vec2, u8)> = arms.iter().map(|a| (a.dir, importance(net.edges[a.edge].rank))).collect();
                super::junction::carry_on(&dirs).map(|(i, j)| (arms[i], arms[j]))
            }
        };
        if let Some((a, b)) = pair {
            // Each way's width at this node's end of it.
            let at = |x: &Arm| net.edges[x.edge].width[if x.fwd { 0 } else { 1 }];
            worst = worst.max((at(&a) - at(&b)).abs());
        }
    }
    worst
}

/// Corners of an outline: points where it turns more than 10 degrees.
fn corners(poly: &[Vec2]) -> usize {
    let n = poly.len();
    if n < 3 {
        return n;
    }
    (0..n)
        .filter(|&k| {
            let (a, b, c) = (poly[(k + n - 1) % n], poly[k], poly[(k + 1) % n]);
            let (u, v) = ((b - a).normalize_or_zero(), (c - b).normalize_or_zero());
            u != Vec2::ZERO && v != Vec2::ZERO && angle(u, v) > 10.0
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::super::testkit::Land;
    use super::super::{Plan, Style, Way};
    use super::*;

    fn way(pts: &[(f32, f32)], r: u8) -> Way {
        let pts: Vec<Vec2> = pts.iter().map(|&(x, z)| Vec2::new(x, z)).collect();
        let (half, walk) = super::super::widths(r, Style::Maze);
        Way { wet: vec![false; pts.len()], pts, rank: r, style: Style::Maze, half, walk, drawn: true, fixed: false }
    }

    fn measure(ways: Vec<Way>) -> Metrics {
        let plan = Plan { ways, ..Default::default() };
        metrics(&plan, &Land::flat(512.0))
    }

    #[test]
    fn free_ends_by_class() {
        // A main road with a lane off it to nowhere, and a country road out.
        let m = measure(vec![
            way(&[(0.0, 0.0), (100.0, 0.0)], rank::MAIN),
            way(&[(100.0, 0.0), (200.0, 0.0)], rank::MAIN),
            way(&[(100.0, 0.0), (100.0, 60.0)], rank::LANE),
            way(&[(200.0, 0.0), (300.0, 0.0)], rank::COUNTRY),
        ]);
        // Ends: the main road's start, the lane's end, the country road's end.
        assert_eq!((m.free_ends, m.road_ends, m.street_ends), (3, 2, 1));
        // A square's edge (not drawn) joins nothing.
        let mut edge = way(&[(100.0, 60.0), (150.0, 60.0)], rank::STREET);
        edge.drawn = false;
        let m = measure(vec![way(&[(0.0, 0.0), (100.0, 0.0)], rank::LANE), edge]);
        assert_eq!(m.free_ends, 2);
    }

    #[test]
    fn sharp_and_sliver() {
        // A lane leaving a street at 40 degrees, and one at 30 on the other side.
        let a40 = 40f32.to_radians();
        let a30 = 30f32.to_radians();
        let m = measure(vec![
            way(&[(0.0, 0.0), (100.0, 0.0)], rank::STREET),
            way(&[(100.0, 0.0), (200.0, 0.0)], rank::STREET),
            way(&[(200.0, 0.0), (300.0, 0.0)], rank::STREET),
            way(&[(100.0, 0.0), (100.0 + 50.0 * a40.cos(), 50.0 * a40.sin())], rank::LANE),
            way(&[(200.0, 0.0), (200.0 - 50.0 * a30.cos(), -50.0 * a30.sin())], rank::LANE),
        ]);
        assert_eq!((m.sharp, m.slivers, m.sharp_at.len()), (2, 1, 2));
        // The direction is taken over the first 7 m: a lane that leaves
        // square for 1 m and then bends to 30 degrees is still sharp.
        let m = measure(vec![
            way(&[(0.0, 0.0), (100.0, 0.0)], rank::STREET),
            way(&[(100.0, 0.0), (200.0, 0.0)], rank::STREET),
            way(&[(100.0, 0.0), (100.0, 1.0), (150.0, 30.0)], rank::LANE),
        ]);
        assert_eq!(m.sharp, 1);
    }

    #[test]
    fn tight_junctions() {
        // Two lanes off a main road 20 m apart: tight for a lane (14 m)? No.
        // Joined along the main road, which wants 40 m: tight.
        let m = measure(vec![
            way(&[(0.0, 0.0), (100.0, 0.0)], rank::MAIN),
            way(&[(100.0, 0.0), (120.0, 0.0)], rank::MAIN),
            way(&[(120.0, 0.0), (220.0, 0.0)], rank::MAIN),
            way(&[(100.0, 0.0), (100.0, 50.0)], rank::LANE),
            way(&[(120.0, 0.0), (120.0, -50.0)], rank::LANE),
        ]);
        assert_eq!(m.tight, 1);
        // Two lane junctions 20 m apart along a lane: fine.
        let m = measure(vec![
            way(&[(0.0, 0.0), (100.0, 0.0)], rank::LANE),
            way(&[(100.0, 0.0), (110.0, 0.0), (120.0, 0.0)], rank::LANE),
            way(&[(120.0, 0.0), (220.0, 0.0)], rank::LANE),
            way(&[(100.0, 0.0), (100.0, 50.0)], rank::LANE),
            way(&[(120.0, 0.0), (120.0, -50.0)], rank::LANE),
        ]);
        assert_eq!(m.tight, 0);
        // Four roads at one node and a lane 6 m along one of them: a
        // five-way junction, and a tight pair.
        let m = measure(vec![
            way(&[(100.0, 0.0), (0.0, 0.0)], rank::MAIN),
            way(&[(100.0, 0.0), (100.0, -100.0)], rank::MAIN),
            way(&[(100.0, 0.0), (100.0, 100.0)], rank::MAIN),
            way(&[(100.0, 0.0), (106.0, 0.0)], rank::MAIN),
            way(&[(106.0, 0.0), (200.0, 0.0)], rank::MAIN),
            way(&[(106.0, 0.0), (130.0, 40.0)], rank::LANE),
        ]);
        assert_eq!((m.many_arms, m.tight), (1, 1));
    }

    /// Every golden town measures without trouble; `--nocapture` prints them.
    #[test]
    fn golden_towns_measure() {
        for (name, s, land) in super::super::testkit::golden() {
            let plan = super::super::generate(&s, &land);
            let m = metrics(&plan, &land);
            assert!(m.streets_m > 100.0 && m.buildings > 0, "{name}: {}", m.summary(1));
            println!("{name}: {}", m.summary(1));
        }
    }

    #[test]
    fn blocks_beside_straight_width() {
        // A 10 x 10 loop of lanes off a main road: one small block.
        let m = measure(vec![
            way(&[(0.0, 0.0), (100.0, 0.0)], rank::MAIN),
            way(&[(100.0, 0.0), (110.0, 0.0)], rank::MAIN),
            way(&[(110.0, 0.0), (300.0, 0.0)], rank::MAIN),
            way(&[(100.0, 0.0), (100.0, 10.0), (110.0, 10.0), (110.0, 0.0)], rank::LANE),
        ]);
        assert_eq!(m.small_blocks, 1);
        assert!((m.longest_straight - 300.0).abs() < 1.0, "straight {}", m.longest_straight);
        // A lane 10 m beside the main road for 60 m.
        let m = measure(vec![
            way(&[(0.0, 0.0), (300.0, 0.0)], rank::MAIN),
            way(&[(100.0, 10.0), (160.0, 10.0)], rank::LANE),
        ]);
        assert!((m.beside - 60.0).abs() < 4.0, "beside {}", m.beside);
        // A main road handing over to a country road.
        let m = measure(vec![way(&[(0.0, 0.0), (100.0, 0.0)], rank::MAIN), way(&[(100.0, 0.0), (200.0, 0.0)], rank::COUNTRY)]);
        assert!((m.width_step - 3.0).abs() < 0.01, "step {}", m.width_step);
    }
}
