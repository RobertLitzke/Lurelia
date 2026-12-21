//! Plan 2: how streets meet and change width. Nothing here moves a street. The layout says,
//! for each way of the plan, how its width runs along it (a taper where it
//! carries on into a narrower way), where its surface changes, and how much
//! of each end is left to a junction; and for each node of three or more
//! arms it gives a pad, the shape `city.rs` reads before the street strips:
//! the through road carried across, side streets stopped at its kerb, kerbs
//! joined by arcs, and a plane the junction's ground is graded to.

use super::graph::seg_foot;
use super::metrics::{class, importance};
use super::{rank, Ground, Plan, Way};
use crate::util::FxHashMap as HashMap;
use glam::Vec2;
use serde::{Deserialize, Serialize};

/// A taper finishes at least this far before a junction's kerbs, metres.
pub const MARGIN: f32 = 6.0;
/// Way ends closer than this are one node, metres.
const SNAP: f32 = 0.5;
/// Two arms within this many degrees of a straight line carry a road through.
const IN_LINE: f32 = 35.0;
/// The steepest a junction's plane may fall along its through road, and
/// across it (under a voxel in 6 m).
const ALONG_FALL: f32 = 0.12;
const CROSS_FALL: f32 = 0.035;

/// A street's width at a point: carriageway half-width and the pavement
/// each side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Width {
    pub half: f32,
    pub walk: f32,
}

impl Width {
    pub fn whole(self) -> f32 {
        2.0 * (self.half + self.walk)
    }
    fn min(self, o: Width) -> Width {
        Width { half: self.half.min(o.half), walk: self.walk.min(o.walk) }
    }
    fn lerp(self, o: Width, t: f32) -> Width {
        Width { half: self.half + (o.half - self.half) * t, walk: self.walk + (o.walk - self.walk) * t }
    }
    fn near(self, o: Width) -> bool {
        (self.half - o.half).abs() < 0.02 && (self.walk - o.walk).abs() < 0.02
    }
}

/// How one way of the plan is drawn.
#[derive(Clone, Debug, Default)]
pub struct Drawn {
    pub len: f32,
    /// Stations along the line, metres from its start, with the width there;
    /// linear between. At least the two ends.
    pub prof: Vec<(f32, Width)>,
    /// Metres at the start and end left to a junction's pad.
    pub trim: [f32; 2],
    /// The start (end) stops square even where it meets another street.
    pub cut: [bool; 2],
    /// Within this many metres of the start (end) the surface is that of
    /// another way: the one it hands over to.
    pub seam: [Option<(f32, usize)>; 2],
    /// The node at the start and end, where it meets another way.
    pub node: [Option<usize>; 2],
}

impl Drawn {
    /// The width `s` m from the start.
    pub fn width(&self, s: f32) -> Width {
        let p = &self.prof;
        if p.is_empty() {
            return Width { half: 0.0, walk: 0.0 };
        }
        if s <= p[0].0 {
            return p[0].1;
        }
        for w in p.windows(2) {
            if s <= w[1].0 {
                let t = (s - w[0].0) / (w[1].0 - w[0].0).max(1e-6);
                return w[0].1.lerp(w[1].1, t);
            }
        }
        p[p.len() - 1].1
    }

    /// The width at an end (0 the start, 1 the end).
    pub fn end_width(&self, e: usize) -> Width {
        self.width(if e == 0 { 0.0 } else { self.len })
    }

    /// The way whose surface lies `s` m from the start.
    pub fn surface(&self, own: usize, s: f32) -> usize {
        if let Some((d, k)) = self.seam[0] {
            if s < d {
                return k;
            }
        }
        if let Some((d, k)) = self.seam[1] {
            if s > self.len - d {
                return k;
            }
        }
        own
    }

    /// Narrow the way from one end toward `to`: `to` within `m` of the end,
    /// back to its own width over the next `l` m. Only ever narrows.
    fn narrow(&mut self, from_end: bool, to: Width, m: f32, l: f32) {
        let len = self.len;
        let at = |d: f32| if from_end { len - d } else { d };
        let mut ss: Vec<f32> = self.prof.iter().map(|s| s.0).collect();
        for k in 0..=8 {
            ss.push(at(m + l * k as f32 / 8.0).clamp(0.0, len));
        }
        ss.push(at(0.0));
        ss.sort_by(|a, b| a.total_cmp(b));
        ss.dedup_by(|a, b| (*a - *b).abs() < 0.01);
        // Straight from `to` to the way's own width: an even taper is the
        // least change over any stretch of it.
        let mut prof: Vec<(f32, Width)> = ss
            .iter()
            .map(|&s| {
                let own = self.width(s);
                let d = if from_end { len - s } else { s };
                let t = if d <= m { 0.0 } else { ((d - m) / l).clamp(0.0, 1.0) };
                (s, own.min(to.lerp(own, t)))
            })
            .collect();
        simplify(&mut prof);
        self.prof = prof;
    }
}

/// Drop stations that lie on the line between their neighbours.
fn simplify(prof: &mut Vec<(f32, Width)>) {
    let mut k = 1;
    while k + 1 < prof.len() {
        let (a, b, c) = (prof[k - 1], prof[k], prof[k + 1]);
        let t = (b.0 - a.0) / (c.0 - a.0).max(1e-6);
        if a.1.lerp(c.1, t).near(b.1) {
            prof.remove(k);
        } else {
            k += 1;
        }
    }
}

/// A node where ways meet.
#[derive(Clone, Debug)]
pub struct Node {
    pub at: Vec2,
    /// Each arm: the way, and whether the way starts here.
    pub arms: Vec<(usize, bool)>,
    /// The two arms (indices into `arms`) the main road runs through on.
    pub through: Option<(usize, usize)>,
    /// How far the junction's pad reaches from `at`, metres (0: no pad).
    pub reach: f32,
    /// The pad, an index into `Layout::pads`.
    pub pad: Option<usize>,
    /// The plane the junction is graded to: the height at `at` and the
    /// rise per metre.
    pub plane: Option<(f32, Vec2)>,
    /// How steep the ground under it was, before the plane was held to
    /// what a junction may fall.
    pub slope: f32,
}

impl Node {
    pub fn height(&self, p: Vec2) -> Option<f32> {
        self.plane.map(|(h, g)| h + g.dot(p - self.at))
    }
}

/// The plan's streets as they are drawn on plan 2.
#[derive(Clone, Debug, Default)]
pub struct Layout {
    /// One for each of `Plan::ways`, in order (empty for a way not drawn).
    pub ways: Vec<Drawn>,
    pub nodes: Vec<Node>,
    /// Pads; each surface names the way it takes its surface from.
    pub pads: Vec<Pad<usize>>,
    /// Lanes laid as steps where they climb steeply (`stepped`).
    pub steps: Vec<Stepped>,
}

/// A way's ground as plan 2 grades it: stations along it no more than 2 m
/// apart (keeping its corners), metres along to each, the height there and
/// whether it is over water.
pub struct Prof {
    pub pts: Vec<Vec2>,
    pub s: Vec<f32>,
    pub h: Vec<f32>,
    pub wet: Vec<bool>,
}

/// Each way's profile (None for a way that is not laid): the ground under
/// it averaged over about 20 m, as plan 1 grades, with each end held to the
/// plane of the junction it meets (eased back to the street's own line over
/// 12 m past the pad) or, where two ways carry on from each other, to the
/// mean of their heights there.
pub fn profiles(plan: &Plan, lay: &Layout, height: &dyn Fn(Vec2) -> f32) -> Vec<Option<Prof>> {
    let mut profs: Vec<Option<Prof>> = Vec::with_capacity(plan.ways.len());
    for (wi, way) in plan.ways.iter().enumerate() {
        // A sealed deck is not graded: the ground under it is the water's.
        if !way.drawn || way.pts.len() < 2 || lay.ways.get(wi).is_none_or(|d| d.len <= 0.0) || plan.deck_way.contains(&wi) {
            profs.push(None);
            continue;
        }
        // Stations no more than 2 m apart, keeping the corners.
        let mut pr = Prof { pts: vec![way.pts[0]], s: vec![0.0], h: Vec::new(), wet: vec![way.wet[0]] };
        for k in 1..way.pts.len() {
            let (a, b) = (way.pts[k - 1], way.pts[k]);
            let len = a.distance(b);
            if len < 1e-3 {
                continue;
            }
            let steps = (len / 2.0).ceil().max(1.0) as usize;
            for j in 1..=steps {
                let t = j as f32 / steps as f32;
                pr.pts.push(a.lerp(b, t));
                pr.s.push(pr.s[pr.s.len() - 1] + len / steps as f32);
                pr.wet.push(if j == steps { way.wet[k] } else { way.wet[k - 1] && way.wet[k] });
            }
        }
        let raw: Vec<f32> = pr.pts.iter().map(|&p| height(p)).collect();
        // A moving average over about 20 m, as plan 1 grades.
        let n = raw.len();
        pr.h = (0..n)
            .map(|k| {
                let (mut s, mut w) = (0.0, 0.0);
                for q in 0..n {
                    if (pr.s[q] - pr.s[k]).abs() <= 10.0 && !pr.wet[q] {
                        s += raw[q];
                        w += 1.0;
                    }
                }
                if w > 0.0 {
                    s / w
                } else {
                    raw[k]
                }
            })
            .collect();
        profs.push(Some(pr));
    }
    // Where two ways carry on from each other, both come to the mean of
    // their heights there.
    let mut node_h: Vec<Option<f32>> = vec![None; lay.nodes.len()];
    for (n, node) in lay.nodes.iter().enumerate() {
        if node.arms.len() != 2 || node.plane.is_some() {
            continue;
        }
        let hs: Vec<f32> = node
            .arms
            .iter()
            .filter_map(|&(w, st)| profs[w].as_ref().map(|p| if st { p.h[0] } else { p.h[p.h.len() - 1] }))
            .collect();
        if !hs.is_empty() {
            node_h[n] = Some(hs.iter().sum::<f32>() / hs.len() as f32);
        }
    }
    for (wi, pr) in profs.iter_mut().enumerate() {
        let Some(pr) = pr else { continue };
        let d = &lay.ways[wi];
        let len = pr.s[pr.s.len() - 1];
        for e in 0..2 {
            let Some(n) = d.node[e] else { continue };
            let node = &lay.nodes[n];
            let end = if e == 0 { 0 } else { pr.h.len() - 1 };
            let delta = node_h[n].map(|hn| hn - pr.h[end]);
            for j in 0..pr.h.len() {
                let from = if e == 0 { pr.s[j] } else { len - pr.s[j] };
                if let Some(hp) = node.height(pr.pts[j]) {
                    // On the junction's plane, then eased back to the
                    // street's own line over 12 m.
                    let (r, ease) = (node.reach, 12.0);
                    if from <= r {
                        pr.h[j] = hp;
                    } else if from < r + ease {
                        let t = crate::world::noise::smoothstep(0.0, 1.0, (from - r) / ease);
                        pr.h[j] = hp + (pr.h[j] - hp) * t;
                    }
                } else if let Some(dh) = delta {
                    if from < 10.0 {
                        pr.h[j] += dh * (1.0 - from / 10.0);
                    }
                }
            }
        }
    }
    profs
}

/// `profiles`, with each stepped lane held to its steps' walking line, so
/// the ground under a flight is graded to its nosings and a landing level.
pub fn graded(plan: &Plan, lay: &Layout, height: &dyn Fn(Vec2) -> f32) -> Vec<Option<Prof>> {
    let mut profs = profiles(plan, lay, height);
    for st in &lay.steps {
        let Some(pr) = profs[st.way].as_mut() else { continue };
        for j in 0..pr.h.len() {
            if let Some(y) = st.line_at(pr.s[j]) {
                pr.h[j] = y;
            }
        }
    }
    profs
}

/// A lane laid as steps: the way, and its line laid out by
/// `route::stair::lay_out` over its profile (ramps where it is gentle, and
/// landings and flights where it climbs), with the width the steps take.
#[derive(Clone, Debug)]
pub struct Stepped {
    pub way: usize,
    pub pieces: Vec<crate::world::route::stair::Piece>,
    /// Half the width the treads cover: the lane's carriageway and pavement.
    pub half: f32,
}

impl Stepped {
    /// Metres of the lane on steps (landings and flights).
    pub fn len(&self) -> f32 {
        self.pieces.iter().filter(|p| p.stepped()).map(|p| p.sb - p.sa).sum()
    }

    /// Is the point `s` m along the lane on its steps?
    pub fn covers(&self, s: f32) -> bool {
        self.pieces.iter().any(|p| p.stepped() && s >= p.sa - 1e-3 && s <= p.sb + 1e-3)
    }

    /// The walking line `s` m along the lane (None past its ends).
    pub fn line_at(&self, s: f32) -> Option<f32> {
        self.pieces.iter().find(|p| s >= p.sa - 1e-4 && s <= p.sb + 1e-4).map(|p| p.line_at(s))
    }
}

/// A lane steeper than this over `STEEP_OVER` m is laid as steps (and one
/// left a ramp counts as `steep` in the measures).
pub const STEEP: f32 = 1.0 / 6.0;
pub const STEEP_OVER: f32 = 8.0;
/// A stepped lane's riser and the goings it may take, metres.
pub const LANE_RISER: f32 = 0.25;
const LANE_GOING: [f32; 2] = [0.5, 0.75];

/// The ranks that may be laid as steps: lanes, closes and alleys, never a
/// street or a road.
pub fn may_step(way: &Way) -> bool {
    matches!(way.rank, rank::LANE | rank::CLOSE | rank::ALLEY) && way.drawn && !way.fixed
}

/// The lanes of a plan 2 town that climb steeply enough to be steps, each
/// laid out between its junctions' pads, with a landing where a building's
/// door faces it.
pub fn stepped(plan: &Plan, lay: &Layout, ground: &dyn Ground) -> Vec<Stepped> {
    let profs = profiles(plan, lay, &|p| ground.height(p));
    // Each building's door: the middle of its front edge.
    let doors: Vec<Vec2> = plan
        .buildings
        .iter()
        .filter(|b| b.poly.len() >= 2)
        .map(|b| (b.poly[b.front % b.poly.len()] + b.poly[(b.front + 1) % b.poly.len()]) * 0.5)
        .collect();
    let mut out = Vec::new();
    for (wi, way) in plan.ways.iter().enumerate() {
        if !may_step(way) {
            continue;
        }
        let Some(pr) = &profs[wi] else { continue };
        if pr.wet.iter().any(|&w| w) {
            continue;
        }
        let d = &lay.ways[wi];
        let len = pr.s[pr.s.len() - 1];
        // Not on a junction's pad: its ends' landings meet the pads.
        let reach = |e: usize| d.node[e].map_or(0.0, |n| lay.nodes[n].reach).max(d.trim[e]);
        let within = [reach(0) + 0.5, len - reach(1) - 0.5];
        if within[1] - within[0] < 6.0 {
            continue;
        }
        let w = d.width(len * 0.5);
        let half = w.half + w.walk;
        let (lo, hi) = pr.pts.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(l, h), &p| (l.min(p), h.max(p)));
        let keep: Vec<[f32; 2]> = doors
            .iter()
            .filter(|q| q.x > lo.x - 8.0 && q.y > lo.y - 8.0 && q.x < hi.x + 8.0 && q.y < hi.y + 8.0)
            .filter_map(|&q| {
                let (mut best, mut at) = (f32::MAX, 0.0);
                for k in 1..pr.pts.len() {
                    let (dist, _, t) = seg_foot(pr.pts[k - 1], pr.pts[k], q);
                    if dist < best {
                        best = dist;
                        at = pr.s[k - 1] + (pr.s[k] - pr.s[k - 1]) * t;
                    }
                }
                (best <= half + 3.0).then_some([at - 1.0, at + 1.0])
            })
            .collect();
        let rule = crate::world::route::stair::Rule {
            riser: LANE_RISER,
            going: LANE_GOING,
            from: STEEP,
            until: 0.12,
            window: STEEP_OVER,
            ramp_below: 0.0,
            within,
            keep,
        };
        let pieces = crate::world::route::stair::lay_out(&pr.pts, &pr.h, &rule);
        if pieces.iter().any(|p| p.stepped()) {
            out.push(Stepped { way: wi, pieces, half });
        }
    }
    out
}

/// Metres of lane, close and alley steeper than `STEEP` over `STEEP_OVER`
/// m that are not on steps, and the middle of each such stretch. The slope
/// at a station is measured over the 8 m round it, cut short where steps
/// begin, and only where at least half of that is left.
pub fn steep(plan: &Plan, lay: &Layout, ground: &dyn Ground) -> (f32, Vec<Vec2>) {
    let profs = graded(plan, lay, &|p| ground.height(p));
    let (mut total, mut at) = (0.0, Vec::new());
    for (wi, way) in plan.ways.iter().enumerate() {
        if !may_step(way) {
            continue;
        }
        let Some(pr) = &profs[wi] else { continue };
        let st = lay.steps.iter().find(|s| s.way == wi);
        let on = |s: f32| st.is_some_and(|st| st.covers(s));
        let n = pr.s.len();
        let mut run: Option<(f32, Vec2)> = None;
        for k in 0..n {
            let s = pr.s[k];
            let mut steep = false;
            if !on(s) && !pr.wet[k] {
                // Out to 4 m each side, stopping before any step.
                let (mut a, mut b) = (k, k);
                while a > 0 && s - pr.s[a - 1] <= STEEP_OVER * 0.5 && !on(pr.s[a - 1]) {
                    a -= 1;
                }
                while b + 1 < n && pr.s[b + 1] - s <= STEEP_OVER * 0.5 && !on(pr.s[b + 1]) {
                    b += 1;
                }
                let span = pr.s[b] - pr.s[a];
                steep = span >= STEEP_OVER * 0.5 && (pr.h[b] - pr.h[a]).abs() > STEEP * span;
            }
            if steep && k > 0 {
                total += pr.s[k] - pr.s[k - 1];
                if run.is_none() {
                    run = Some((s, pr.pts[k]));
                }
            } else if let Some((_, p)) = run.take() {
                at.push(p);
            }
        }
        if let Some((_, p)) = run {
            at.push(p);
        }
    }
    (total, at)
}

/// What a pad says of a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Surface<M> {
    /// A carriageway, of this surface.
    Road(M),
    /// Pavement.
    Walk,
    /// The pad keeps out of it (a fixed street the town doesn't lay):
    /// whatever the strips say.
    Defer,
}

/// A junction's shape: its arms, and an arc at each corner between two
/// arms joining their kerbs.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pad<M> {
    pub at: Vec2,
    pub reach: f32,
    /// Most important first: a point two arms claim takes the first.
    pub arms: Vec<PadArm<M>>,
    pub corners: Vec<Corner>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PadArm<M> {
    pub dir: Vec2,
    pub half: f32,
    pub walk: f32,
    /// Its surface; None for a fixed street, which the town doesn't lay.
    pub mat: Option<M>,
    /// The road the junction carries through.
    pub through: bool,
    /// A lane or alley off the through road: the road's pavement runs on
    /// across its mouth.
    pub minor: bool,
    /// How far from `at` the pad draws this arm; a side street's strip
    /// starts there.
    pub claim: f32,
    /// How far along the arm its pavement starts, on its left (counter-
    /// clockwise) side and its right: where the corner's arc ends.
    pub walk_from: [f32; 2],
}

/// The arc joining two kerbs: tangent to the kerb lines at `t1` and `t2`,
/// centred on `c`, the kerbs' corner at `k`. The carriageway fills the
/// ground between the corner and the arc; pavement runs round it.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Corner {
    pub k: Vec2,
    pub t1: Vec2,
    pub c: Vec2,
    pub t2: Vec2,
    pub r: f32,
    pub walk: f32,
    /// The arm whose surface fills it.
    pub arm: usize,
}

impl Corner {
    /// Between the kerbs' corner and the arc.
    fn fills(&self, p: Vec2) -> bool {
        self.r > 0.0 && p.distance_squared(self.c) > self.r * self.r && in_quad([self.k, self.t1, self.c, self.t2], p)
    }

    /// In the pavement round the arc.
    fn walks(&self, p: Vec2) -> bool {
        if self.walk <= 0.0 {
            return false;
        }
        let d = p.distance(self.c);
        if d > self.r || d < self.r - self.walk {
            return false;
        }
        let (u1, u2, w) = (self.t1 - self.c, self.t2 - self.c, p - self.c);
        let s = u1.perp_dot(u2).signum();
        u1.perp_dot(w) * s >= 0.0 && w.perp_dot(u2) * s >= 0.0
    }
}

/// Inside a convex quadrilateral, either way round.
fn in_quad(q: [Vec2; 4], p: Vec2) -> bool {
    let mut sign = 0.0f32;
    for k in 0..4 {
        let (a, b) = (q[k], q[(k + 1) % 4]);
        let c = (b - a).perp_dot(p - a);
        if c.abs() < 1e-6 {
            continue;
        }
        if sign == 0.0 {
            sign = c.signum();
        } else if c.signum() != sign {
            return false;
        }
    }
    true
}

impl<M: Clone> Pad<M> {
    /// The same pad with each surface turned into another kind.
    pub fn map<N>(&self, mut f: impl FnMut(&M) -> N) -> Pad<N> {
        Pad {
            at: self.at,
            reach: self.reach,
            arms: self
                .arms
                .iter()
                .map(|a| PadArm { dir: a.dir, half: a.half, walk: a.walk, mat: a.mat.as_ref().map(&mut f), through: a.through, minor: a.minor, claim: a.claim, walk_from: a.walk_from })
                .collect(),
            corners: self.corners.clone(),
        }
    }
}

impl<M: Copy> Pad<M> {
    /// What the junction draws at `p`, or None where it leaves it to the
    /// street strips.
    pub fn at(&self, p: Vec2) -> Option<Surface<M>> {
        let v = p - self.at;
        if v.length_squared() > self.reach * self.reach {
            return None;
        }
        let road = |a: &PadArm<M>| Some(a.mat.map_or(Surface::Defer, Surface::Road));
        // The through road first, unbroken. Where its two arms differ the
        // surface changes on the line square to the road at the node.
        let mut best: Option<(f32, usize)> = None;
        for (k, a) in self.arms.iter().enumerate().filter(|(_, a)| a.through) {
            if seg_foot(Vec2::ZERO, a.dir * a.claim, v).0 <= a.half {
                let s = v.dot(a.dir);
                if best.is_none_or(|b| s > b.0) {
                    best = Some((s, k));
                }
            }
        }
        if let Some((_, k)) = best {
            return road(&self.arms[k]);
        }
        // Side streets up to the through road's kerb, or behind its
        // pavement for a lane.
        for a in self.arms.iter().filter(|a| !a.through) {
            let (s, off) = (v.dot(a.dir), a.dir.perp_dot(v));
            if s >= 0.0 && s <= a.claim + 0.5 && off.abs() <= a.half {
                if a.minor && self.arms.iter().any(|t| t.through && t.walk > 0.0 && seg_foot(Vec2::ZERO, t.dir * t.claim, v).0 <= t.half + t.walk) {
                    return Some(Surface::Walk);
                }
                return road(a);
            }
        }
        for c in &self.corners {
            if c.fills(p) {
                return road(&self.arms[c.arm]);
            }
        }
        for c in &self.corners {
            if c.walks(p) {
                return Some(Surface::Walk);
            }
        }
        // A side street's pavement from the end of each arc to its strip.
        for a in self.arms.iter().filter(|a| !a.through && a.walk > 0.0) {
            let (s, off) = (v.dot(a.dir), a.dir.perp_dot(v));
            let side = if off >= 0.0 { 0 } else { 1 };
            if off.abs() >= a.half && off.abs() <= a.half + a.walk && s >= a.walk_from[side] && s <= a.claim + 0.5 {
                return Some(Surface::Walk);
            }
        }
        None
    }
}

/// One stretch of a way as it is drawn: its points, the width at each,
/// whether each is over water, the way whose surface it has, and whether
/// each end stops square.
#[derive(Clone, Debug)]
pub struct Piece {
    pub pts: Vec<Vec2>,
    pub widths: Vec<Width>,
    pub wet: Vec<bool>,
    pub surface: usize,
    pub cut: [bool; 2],
}

/// A way's points with zero-length steps dropped, each with its wet flag,
/// and the distance along to each.
fn clean(way: &Way) -> (Vec<Vec2>, Vec<bool>, Vec<f32>) {
    let (mut pts, mut wet, mut along) = (Vec::new(), Vec::new(), Vec::new());
    let mut acc = 0.0;
    for (k, &p) in way.pts.iter().enumerate() {
        if let Some(&q) = pts.last() {
            let d = p.distance(q);
            if d < 1e-3 {
                continue;
            }
            acc += d;
        }
        pts.push(p);
        wet.push(way.wet.get(k).copied().unwrap_or(false));
        along.push(acc);
    }
    (pts, wet, along)
}

/// The point `s` m along a line (clamped to its ends) and the segment it is on.
fn point_at(pts: &[Vec2], along: &[f32], s: f32) -> (Vec2, usize) {
    if pts.len() < 2 {
        return (pts.first().copied().unwrap_or(Vec2::ZERO), 0);
    }
    for k in 0..pts.len() - 1 {
        if s <= along[k + 1] || k + 2 == pts.len() {
            let t = ((s - along[k]) / (along[k + 1] - along[k]).max(1e-6)).clamp(0.0, 1.0);
            return (pts[k].lerp(pts[k + 1], t), k);
        }
    }
    (pts[pts.len() - 1], pts.len() - 2)
}

impl Layout {
    /// The stretches of way `wi` to draw: trimmed at its junctions, broken
    /// where its surface changes, with a point at every change of taper.
    pub fn pieces(&self, wi: usize, way: &Way) -> Vec<Piece> {
        let d = &self.ways[wi];
        let (pts, wet, along) = clean(way);
        if pts.len() < 2 {
            return Vec::new();
        }
        let len = along[along.len() - 1];
        let (t0, t1) = (d.trim[0], len - d.trim[1]);
        if t1 - t0 < 0.5 {
            return Vec::new();
        }
        let mut breaks = vec![t0];
        if let Some((s, _)) = d.seam[0] {
            if s > t0 + 0.05 && s < t1 - 0.05 {
                breaks.push(s);
            }
        }
        if let Some((s, _)) = d.seam[1] {
            let s = len - s;
            if s > t0 + 0.05 && s < t1 - 0.05 {
                breaks.push(s);
            }
        }
        breaks.push(t1);
        breaks.sort_by(|a, b| a.total_cmp(b));
        let mut out = Vec::new();
        for (j, w) in breaks.windows(2).enumerate() {
            let (a, b) = (w[0], w[1]);
            if b - a < 0.05 {
                continue;
            }
            let mut ss: Vec<f32> = vec![a];
            ss.extend(along.iter().copied().filter(|&s| s > a + 0.05 && s < b - 0.05));
            ss.extend(d.prof.iter().map(|s| s.0).filter(|&s| s > a + 0.05 && s < b - 0.05));
            ss.push(b);
            ss.sort_by(|x, y| x.total_cmp(y));
            ss.dedup_by(|x, y| (*x - *y).abs() < 0.05);
            let mut piece = Piece { pts: Vec::new(), widths: Vec::new(), wet: Vec::new(), surface: d.surface(wi, (a + b) * 0.5), cut: [false; 2] };
            for &s in &ss {
                let (p, k) = point_at(&pts, &along, s);
                piece.pts.push(p);
                piece.widths.push(d.width(s));
                // A vertex keeps its own flag; a point between two is wet
                // only when both ends are.
                let v = along.iter().position(|&x| (x - s).abs() < 0.05);
                piece.wet.push(match v {
                    Some(v) => wet[v],
                    None => wet[k] && wet[k + 1],
                });
            }
            piece.cut = [if j == 0 { d.cut[0] } else { true }, if j + 2 == breaks.len() { d.cut[1] } else { true }];
            out.push(piece);
        }
        out
    }

    /// A layout that draws every way as plan 1 does: its own width all
    /// along, round ends where it meets another, no pads. For measuring a
    /// plan-1 town the same way.
    pub fn naive(plan: &Plan) -> Layout {
        let mut lay = Layout { ways: vec![Drawn::default(); plan.ways.len()], ..Default::default() };
        let mut grid: HashMap<(i32, i32), Vec<usize>> = HashMap::default();
        for (wi, w) in plan.ways.iter().enumerate() {
            if !w.drawn || w.fixed {
                continue;
            }
            let (pts, _, along) = clean(w);
            if pts.len() < 2 {
                continue;
            }
            let len = along[along.len() - 1];
            let width = Width { half: w.half, walk: w.walk };
            let d = &mut lay.ways[wi];
            d.len = len;
            d.prof = vec![(0.0, width), (len, width)];
            for (e, p) in [(0usize, pts[0]), (1, pts[pts.len() - 1])] {
                let n = node_at(&mut lay.nodes, &mut grid, p);
                lay.nodes[n].arms.push((wi, e == 0));
                lay.ways[wi].node[e] = Some(n);
            }
        }
        // A node with one arm is a free end, not a meeting.
        for n in 0..lay.nodes.len() {
            if lay.nodes[n].arms.len() == 1 {
                let (wi, st) = lay.nodes[n].arms[0];
                lay.ways[wi].node[if st { 0 } else { 1 }] = None;
            }
        }
        lay
    }

    /// Plan 2's layout: tapers, seams, pads and planes.
    pub fn build(plan: &Plan, ground: &dyn Ground) -> Layout {
        let mut lay = Layout::naive(plan);
        let paved = |p: Vec2| on_square(plan, p);
        // Which arms carry the road through each node.
        for n in 0..lay.nodes.len() {
            let arms = lay.nodes[n].arms.len();
            if arms < 2 || paved(lay.nodes[n].at) {
                continue;
            }
            // Directions over 7 m, as the measures take them.
            let geo: Vec<ArmGeo> = (0..arms).map(|k| arm_geo(plan, &lay, n, k, 7.0)).collect();
            lay.nodes[n].through = if arms == 2 { Some((0, 1)) } else { through(&geo) };
        }
        tapers(plan, &mut lay);
        meets(plan, &mut lay);
        let settled = super::cross::on(ground);
        for n in 0..lay.nodes.len() {
            if lay.nodes[n].arms.len() >= 3 && !paved(lay.nodes[n].at) {
                pad(plan, &mut lay, n, settled);
            }
        }
        fixed_pads(plan, &mut lay);
        for n in 0..lay.nodes.len() {
            if lay.nodes[n].pad.is_some() && lay.nodes[n].arms.len() >= 3 {
                let (h, g, slope) = plane(plan, &lay, n, ground);
                lay.nodes[n].plane = Some((h, g));
                lay.nodes[n].slope = slope;
            }
        }
        lay
    }
}

/// On (or within a metre of) one of the plan's squares, which the town
/// paves all over: streets stop at a paved square's edge, so what they do
/// inside it is never laid.
pub fn on_square(plan: &Plan, p: Vec2) -> bool {
    plan.plazas.iter().any(|sq| sq.contains(p, 1.0))
}

fn node_at(nodes: &mut Vec<Node>, grid: &mut HashMap<(i32, i32), Vec<usize>>, p: Vec2) -> usize {
    let (cx, cz) = (p.x.floor() as i32, p.y.floor() as i32);
    for dz in -1..=1 {
        for dx in -1..=1 {
            if let Some(l) = grid.get(&(cx + dx, cz + dz)) {
                if let Some(&n) = l.iter().find(|&&n| nodes[n].at.distance(p) < SNAP) {
                    return n;
                }
            }
        }
    }
    nodes.push(Node { at: p, arms: Vec::new(), through: None, reach: 0.0, pad: None, plane: None, slope: 0.0 });
    grid.entry((cx, cz)).or_default().push(nodes.len() - 1);
    nodes.len() - 1
}

/// An arm as the junction sees it.
#[derive(Clone, Copy, Debug)]
struct ArmGeo {
    way: usize,
    /// Which end of the way is at the node (0 start, 1 end).
    end: usize,
    dir: Vec2,
    width: Width,
    rank: u8,
    imp: u8,
    len: f32,
}

/// The arm's line from the node outward, with distances along it.
fn arm_line(plan: &Plan, way: usize, end: usize) -> (Vec<Vec2>, Vec<f32>) {
    let (mut pts, _, _) = clean(&plan.ways[way]);
    if end == 1 {
        pts.reverse();
    }
    let mut along = vec![0.0];
    for w in pts.windows(2) {
        along.push(along[along.len() - 1] + w[0].distance(w[1]));
    }
    (pts, along)
}

fn arm_geo(plan: &Plan, lay: &Layout, n: usize, k: usize, look: f32) -> ArmGeo {
    let (way, st) = lay.nodes[n].arms[k];
    let end = if st { 0 } else { 1 };
    let (pts, along) = arm_line(plan, way, end);
    let len = along[along.len() - 1];
    let o = lay.nodes[n].at;
    let (far, _) = point_at(&pts, &along, look.min(len));
    let dir = (far - o).try_normalize().unwrap_or_else(|| (pts[1] - pts[0]).normalize_or_zero());
    let w = &plan.ways[way];
    ArmGeo { way, end, dir, width: lay.ways[way].end_width(end), rank: w.rank, imp: importance(w.rank), len }
}

/// The deviation from a straight line between two arms, degrees.
fn deviation(a: Vec2, b: Vec2) -> f32 {
    180.0 - a.dot(b).clamp(-1.0, 1.0).acos().to_degrees()
}

/// The two arms most nearly in line among the most important, if no other
/// arm is more important than they are.
fn through(geo: &[ArmGeo]) -> Option<(usize, usize)> {
    carry_on(&geo.iter().map(|g| (g.dir, g.imp)).collect::<Vec<_>>())
}

/// Of arms given by direction and importance (0 most), the two a road
/// carries on through: the pair most nearly in line, within 35 degrees,
/// among the most important, if no other arm is more important.
pub(super) fn carry_on(arms: &[(Vec2, u8)]) -> Option<(usize, usize)> {
    let mut best: Option<(u8, f32, usize, usize)> = None;
    for i in 0..arms.len() {
        for j in i + 1..arms.len() {
            let dev = deviation(arms[i].0, arms[j].0);
            if dev > IN_LINE {
                continue;
            }
            let worst = arms[i].1.max(arms[j].1);
            if arms.iter().enumerate().any(|(k, g)| k != i && k != j && g.1 < worst) {
                continue;
            }
            if best.is_none_or(|b| (worst, dev) < (b.0, b.1)) {
                best = Some((worst, dev, i, j));
            }
        }
    }
    best.map(|b| (b.2, b.3))
}

/// The radius of the arc at a corner, by the class of the lesser street.
fn fillet(r: u8) -> f32 {
    [5.0, 3.0, 1.5][class(r) as usize]
}

/// How far from a junction's node its side streets reach: a taper on the
/// through road finishes this far out.
fn side_reach(geo: &[ArmGeo], through: Option<(usize, usize)>) -> f32 {
    geo.iter()
        .enumerate()
        .filter(|(k, _)| through.is_none_or(|(a, b)| *k != a && *k != b))
        .map(|(_, g)| g.width.half + g.width.walk + fillet(g.rank))
        .fold(0.0, f32::max)
}

/// Where a gate joined a road already laid (`Plan::meets`), the road in
/// stops square there. At the road's end it is first tapered to the road's
/// width, over the length that keeps the change to 0.5 m of whole width in
/// 4 m (12 to 28 m, or the way's length); it is only ever narrowed.
fn meets(plan: &Plan, lay: &mut Layout) {
    for m in &plan.meets {
        for (wi, w) in plan.ways.iter().enumerate() {
            if !w.drawn || w.fixed || w.pts.len() < 2 || lay.ways[wi].prof.is_empty() {
                continue;
            }
            for e in 0..2 {
                let p = if e == 0 { w.pts[0] } else { w.pts[w.pts.len() - 1] };
                if p.distance(m.at) > SNAP || lay.ways[wi].node[e].is_some() {
                    continue;
                }
                lay.ways[wi].cut[e] = true;
                if m.into > 0.0 {
                    let d = &mut lay.ways[wi];
                    let own = d.end_width(e);
                    d.narrow(e == 1, Width { half: own.half, walk: 0.0 }, m.into.min(d.len), 0.25);
                }
                if m.side {
                    continue;
                }
                let d = &mut lay.ways[wi];
                let own = d.end_width(e);
                let to = Width { half: m.half, walk: 0.0 };
                if own.whole() <= to.whole() + 0.05 {
                    continue;
                }
                let l = ((own.whole() - to.whole()) * 8.0).clamp(12.0, 28.0).min(d.len);
                d.narrow(e == 1, to, 0.0, l.max(0.5));
            }
        }
    }
}

/// Where a way carries on through a node into one of another width, the
/// wider is tapered to the narrower before it gets there; where the surface
/// changes, it changes at the narrow end of the taper.
fn tapers(plan: &Plan, lay: &mut Layout) {
    // How far each junction reaches along its arms, for the margins.
    let reach: Vec<f32> = (0..lay.nodes.len())
        .map(|n| {
            let arms = lay.nodes[n].arms.len();
            if arms < 3 {
                return 0.0;
            }
            let geo: Vec<ArmGeo> = (0..arms).map(|k| arm_geo(plan, lay, n, k, 4.0)).collect();
            MARGIN + side_reach(&geo, lay.nodes[n].through)
        })
        .collect();
    for _ in 0..8 {
        let mut changed = false;
        for n in 0..lay.nodes.len() {
            let Some((a, b)) = lay.nodes[n].through else { continue };
            let ga = arm_geo(plan, lay, n, a, 4.0);
            let gb = arm_geo(plan, lay, n, b, 4.0);
            let to = ga.width.min(gb.width);
            for g in [ga, gb] {
                if g.width.near(to) {
                    continue;
                }
                let step = g.width.whole() - to.whole();
                let m = reach[n];
                let far = lay.ways[g.way].node[1 - g.end].map_or(0.0, |f| reach[f]);
                let room = (g.len - far).max(0.0);
                let want = (12.0 + 2.0 * step.abs()).clamp(12.0, 25.0);
                let mut l = want.min(room - m).max(4.0f32.min(room));
                let mut m = m;
                if m + l > room {
                    m = (room - l).max(0.0);
                    l = l.min(room - m);
                }
                lay.ways[g.way].narrow(g.end == 1, to, m, l.max(0.5));
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    // Seams: where two ways that carry on differ in rank or style, the
    // surface changes on a line square across the road. On a taper it is
    // at the taper's narrow end, on the side that narrowed; else a metre
    // into the first way, where the line is straight.
    for n in 0..lay.nodes.len() {
        let Some((a, b)) = lay.nodes[n].through else { continue };
        let (ga, gb) = (arm_geo(plan, lay, n, a, 4.0), arm_geo(plan, lay, n, b, 4.0));
        let (wa, wb) = (&plan.ways[ga.way], &plan.ways[gb.way]);
        if ga.way == gb.way || (wa.rank == wb.rank && wa.style == wb.style) {
            continue;
        }
        let arms = lay.nodes[n].arms.len();
        // The side that narrowed: its own width is wider than at the node.
        let own = |g: &ArmGeo| {
            let w = &plan.ways[g.way];
            Width { half: w.half, walk: w.walk }.whole() - g.width.whole()
        };
        let (x, y) = if own(&ga) >= own(&gb) { (ga, gb) } else { (gb, ga) };
        let tapered = own(&x) > 0.05;
        if !tapered && arms >= 3 {
            // The pad changes the surface at the node.
            continue;
        }
        let d = &lay.ways[x.way];
        // The narrow end of the taper: the last station at the node's width.
        let mut s = 1.0f32;
        if tapered {
            let from = |st: f32| if x.end == 0 { st } else { d.len - st };
            s = d.prof.iter().map(|st| (from(st.0), st.1)).filter(|(_, w)| w.near(x.width)).map(|(f, _)| f).fold(0.0, f32::max).max(1.0);
        }
        // Not on a bend, where two square ends would leave a notch.
        let (_, along) = arm_line(plan, x.way, x.end);
        if let Some(v) = along.iter().find(|&&v| v > 0.0 && (v - s).abs() < 0.3) {
            s = v + 0.5;
        }
        if s < d.len - 0.5 {
            lay.ways[x.way].seam[x.end] = Some((s, y.way));
        }
    }
}

/// The corner between arm `a` and arm `b` (the next counter-clockwise),
/// with kerbs `oa` and `ob` off their centrelines and an arc of radius `r`.
/// Also the distance along each arm to where the arc meets its kerb.
fn corner_at(o: Vec2, da: Vec2, db: Vec2, oa: f32, ob: f32, r: f32) -> Option<(Corner, f32, f32)> {
    let cross = da.perp_dot(db);
    if cross.abs() < 0.05 {
        return None;
    }
    let side = |d: Vec2, toward: Vec2| {
        let n = d.perp();
        if n.dot(toward) >= 0.0 {
            n
        } else {
            -n
        }
    };
    let (na, nb) = (side(da, db), side(db, da));
    let rhs = nb * ob - na * oa;
    let s = rhs.perp_dot(db) / cross;
    let k = o + na * oa + da * s;
    let phi = da.dot(db).clamp(-1.0, 1.0).acos();
    let bis = (da + db).try_normalize()?;
    let c = k + bis * r / (phi * 0.5).sin().max(0.05);
    let (t1, t2) = (c - na * r, c - nb * r);
    Some((Corner { k, t1, c, t2, r, walk: 0.0, arm: 0 }, (t1 - o).dot(da), (t2 - o).dot(db)))
}

/// The pad for node `n`, and the side streets trimmed to it.
fn pad(plan: &Plan, lay: &mut Layout, n: usize, settled: bool) {
    let o = lay.nodes[n].at;
    let arms = lay.nodes[n].arms.len();
    let thr = lay.nodes[n].through;
    let is_through = |k: usize| thr.is_some_and(|(a, b)| k == a || k == b);
    let mut geo: Vec<ArmGeo> = (0..arms).map(|k| arm_geo(plan, lay, n, k, 4.0)).collect();
    let minor = |g: &ArmGeo, k: usize| !is_through(k) && thr.is_some() && matches!(g.rank, rank::LANE | rank::ALLEY);
    // Around the node counter-clockwise.
    let mut order: Vec<usize> = (0..arms).collect();
    let mut claims = vec![0.0f32; arms];
    let mut corners: Vec<(usize, usize, Corner, f32, f32)> = Vec::new();
    // Twice: the second time each side street's direction is its chord to
    // where its strip starts, so the pad's edge meets the strip.
    for pass in 0..2 {
        order.sort_by(|&i, &j| geo[i].dir.y.atan2(geo[i].dir.x).total_cmp(&geo[j].dir.y.atan2(geo[j].dir.x)));
        corners.clear();
        claims.iter_mut().for_each(|c| *c = 0.0);
        for (oi, &i) in order.iter().enumerate() {
            let j = order[(oi + 1) % arms];
            let (a, b) = (&geo[i], &geo[j]);
            let phi = a.dir.dot(b.dir).clamp(-1.0, 1.0).acos().to_degrees();
            if a.dir.perp_dot(b.dir) <= 0.0 || !(20.0..=150.0).contains(&phi) {
                continue;
            }
            // A through road's kerb, or the back of its pavement where a
            // lane's mouth crosses it.
            let off = |x: &ArmGeo, kx: usize, other: &ArmGeo, ko: usize| {
                if is_through(kx) && minor(other, ko) {
                    x.width.half + x.width.walk
                } else {
                    x.width.half
                }
            };
            let (oa, ob) = (off(a, i, b, j), off(b, j, a, i));
            let lesser = if a.imp >= b.imp { a } else { b };
            let narrow = if a.width.half <= b.width.half { a } else { b };
            let cap = |g: &ArmGeo| if lay.ways[g.way].node[1 - g.end].is_some() { g.len * 0.45 } else { g.len - 1.0 };
            let mut r = fillet(lesser.rank).min(narrow.len / 3.0);
            let Some((c0, _, _)) = corner_at(o, a.dir, b.dir, oa, ob, 0.0) else { continue };
            // The arc's ends stay on the arms.
            let cot = 1.0 / (phi.to_radians() * 0.5).tan().max(0.05);
            let ka = (c0.k - o).dot(a.dir);
            let kb = (c0.k - o).dot(b.dir);
            if ka < 0.0 || kb < 0.0 {
                continue;
            }
            r = r.min((cap(a) - ka) / cot).min((cap(b) - kb) / cot).max(0.0);
            // No arc through a building on the corner.
            for _ in 0..4 {
                let Some((c, _, _)) = corner_at(o, a.dir, b.dir, oa, ob, r) else { break };
                if r < 0.3 || !blocked(plan, &c) {
                    break;
                }
                r *= 0.5;
            }
            if r < 0.3 {
                r = 0.0;
            }
            let Some((mut c, sa, sb)) = corner_at(o, a.dir, b.dir, oa, ob, r) else { continue };
            // The surface of the lesser of the two fills it; pavement runs
            // round it as wide as the side street's.
            let side_arm = if is_through(i) && !is_through(j) {
                j
            } else if is_through(j) && !is_through(i) {
                i
            } else if a.imp >= b.imp {
                i
            } else {
                j
            };
            c.walk = if minor(&geo[side_arm], side_arm) { 0.0 } else { geo[side_arm].width.walk };
            claims[i] = claims[i].max(sa);
            claims[j] = claims[j].max(sb);
            corners.push((i, j, c, sa, sb));
        }
        // A side street reaches at least past the through road's pavement;
        // the through road past its corners.
        for k in 0..arms {
            let g = geo[k];
            let mut least = g.width.half + 0.5;
            for t in 0..arms {
                if t == k || (thr.is_some() && !is_through(t)) {
                    continue;
                }
                let sin = g.dir.perp_dot(geo[t].dir).abs().max(0.3);
                let reach = if is_through(t) { geo[t].width.half + geo[t].width.walk } else { geo[t].width.half };
                if !is_through(k) {
                    // On settled water the cosine keeps its sign: two arms
                    // nearly in line, back to back, are clear of each other
                    // at once (with it always positive such a pair claimed
                    // 20 m, and the pad graded flat that far round).
                    let cos = if settled { g.dir.dot(geo[t].dir) } else { (1.0 - sin * sin).sqrt() };
                    least = least.max(reach / sin + g.width.half * cos / sin + 0.3);
                }
            }
            let cap = if lay.ways[g.way].node[1 - g.end].is_some() { g.len * 0.45 } else { g.len - 1.0 };
            claims[k] = (claims[k].max(least) + if is_through(k) { 0.5 } else { 0.0 }).min(cap.max(0.5));
        }
        if pass == 0 {
            for k in (0..arms).filter(|&k| !is_through(k)) {
                let mut g = arm_geo(plan, lay, n, k, claims[k]);
                g.width = geo[k].width;
                geo[k] = g;
            }
        }
    }
    // Arms by importance, the through road first.
    let mut rank_order: Vec<usize> = (0..arms).collect();
    rank_order.sort_by_key(|&k| (!is_through(k), geo[k].imp, k));
    let at_of = |k: usize| rank_order.iter().position(|&x| x == k).unwrap();
    let mut pad = Pad { at: o, reach: 0.0, arms: Vec::new(), corners: Vec::new() };
    for &k in &rank_order {
        let g = geo[k];
        let mut walk_from = [claims[k]; 2];
        for &(i, j, _, sa, sb) in &corners {
            // On arm i the corner is on its left; on arm j, its right.
            if i == k {
                walk_from[0] = sa;
            }
            if j == k {
                walk_from[1] = sb;
            }
        }
        pad.arms.push(PadArm {
            dir: g.dir,
            half: g.width.half,
            walk: g.width.walk,
            mat: Some(lay.ways[g.way].surface(g.way, if g.end == 0 { 0.0 } else { lay.ways[g.way].len })),
            through: is_through(k),
            minor: minor(&g, k),
            claim: claims[k],
            walk_from,
        });
    }
    for &(i, j, c, _, _) in &corners {
        let side_arm = if is_through(i) && !is_through(j) {
            j
        } else if is_through(j) && !is_through(i) {
            i
        } else if geo[i].imp >= geo[j].imp {
            i
        } else {
            j
        };
        if c.r > 0.0 || c.k.distance(o) > 0.0 {
            pad.corners.push(Corner { arm: at_of(side_arm), ..c });
        }
    }
    let mut reach = 0.0f32;
    for a in &pad.arms {
        reach = reach.max(a.claim + a.half + a.walk + 0.5);
    }
    for c in &pad.corners {
        reach = reach.max(c.c.distance(o) + 0.5).max(c.k.distance(o) + 0.5);
    }
    pad.reach = reach;
    // Side streets' strips start where the pad stops drawing them.
    for k in 0..arms {
        if !is_through(k) {
            let g = geo[k];
            lay.ways[g.way].trim[g.end] = claims[k];
            lay.ways[g.way].cut[g.end] = true;
        }
    }
    lay.nodes[n].reach = reach;
    lay.nodes[n].pad = Some(lay.pads.len());
    lay.pads.push(pad);
}

/// Whether an arc's corner would run through a building standing there.
fn blocked(plan: &Plan, c: &Corner) -> bool {
    if c.r <= 0.0 {
        return false;
    }
    let quad = [c.k, c.t1, c.c, c.t2];
    let (lo, hi) = quad.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(l, h), &p| (l.min(p), h.max(p)));
    // Points in the ground the arc paves, and a little round it.
    let mut probes = vec![c.k];
    for k in 1..8 {
        let t = k as f32 / 8.0;
        for (a, b) in [(c.k, c.t1), (c.k, c.t2)] {
            let p = a.lerp(b, t);
            if c.fills(p + (c.c - p).normalize_or_zero() * 0.05) {
                probes.push(p);
            }
        }
    }
    let mid = c.c + ((c.k - c.c).normalize_or_zero()) * c.r;
    probes.push(c.k.lerp(mid, 0.5));
    probes.push(mid);
    plan.buildings.iter().any(|b| {
        let (bl, bh) = b.poly.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(l, h), &p| (l.min(p), h.max(p)));
        if bl.x > hi.x + 0.5 || bl.y > hi.y + 0.5 || bh.x < lo.x - 0.5 || bh.y < lo.y - 0.5 {
            return false;
        }
        probes.iter().any(|&p| super::extent::in_poly(&b.poly, p)) || b.poly.iter().any(|&p| c.fills(p))
    })
}

/// Pads where a town street meets a fixed street: the fixed street is the
/// through road, left as it is; the side street's kerbs are joined to its
/// edge by arcs outside it.
fn fixed_pads(plan: &Plan, lay: &mut Layout) {
    let fixed: Vec<&Way> = plan.ways.iter().filter(|w| w.fixed && w.pts.len() >= 2).collect();
    if fixed.is_empty() {
        return;
    }
    for wi in 0..plan.ways.len() {
        let w = &plan.ways[wi];
        if !w.drawn || w.fixed || lay.ways[wi].len < 2.0 {
            continue;
        }
        let (pts, _, _) = clean(w);
        for end in 0..2 {
            if lay.ways[wi].node[end].is_some() {
                continue;
            }
            let p = if end == 0 { pts[0] } else { pts[pts.len() - 1] };
            let mut best: Option<(f32, Vec2, Vec2, f32)> = None;
            for f in &fixed {
                for s in f.pts.windows(2) {
                    let (d, q, _) = seg_foot(s[0], s[1], p);
                    if d <= f.half + 2.0 && best.is_none_or(|b| d < b.0) {
                        best = Some((d, q, (s[1] - s[0]).normalize_or_zero(), f.half + 1.0));
                    }
                }
            }
            let Some((e, o, u, kerb)) = best else { continue };
            let (line, along) = arm_line(plan, wi, end);
            let len = along[along.len() - 1];
            let width = lay.ways[wi].end_width(end);
            let side_rank = w.rank;
            let look = |s: f32| {
                let (q, _) = point_at(&line, &along, s.min(len));
                (q - o).try_normalize().unwrap_or(-u.perp())
            };
            let mut dir = look(4.0);
            let mut claim = e;
            let mut cs: Vec<(Corner, f32, bool)> = Vec::new();
            for _ in 0..2 {
                cs.clear();
                claim = e + 0.5;
                for t in [u, -u] {
                    // The arms counter-clockwise: (side, t) or (t, side).
                    let ccw = dir.perp_dot(t) > 0.0;
                    let (da, db, oa, ob) = if ccw { (dir, t, width.half, kerb) } else { (t, dir, kerb, width.half) };
                    let phi = da.dot(db).clamp(-1.0, 1.0).acos().to_degrees();
                    if !(20.0..=150.0).contains(&phi) {
                        continue;
                    }
                    let cot = 1.0 / (phi.to_radians() * 0.5).tan().max(0.05);
                    let Some((c0, _, _)) = corner_at(o, da, db, oa, ob, 0.0) else { continue };
                    let ks = (c0.k - o).dot(dir);
                    let mut r = fillet(side_rank).min(((len + e) * 0.45 - ks).max(0.0) / cot);
                    for _ in 0..4 {
                        let Some((c, _, _)) = corner_at(o, da, db, oa, ob, r) else { break };
                        if r < 0.3 || !blocked(plan, &c) {
                            break;
                        }
                        r *= 0.5;
                    }
                    if r < 0.3 {
                        r = 0.0;
                    }
                    let Some((mut c, sa, sb)) = corner_at(o, da, db, oa, ob, r) else { continue };
                    c.walk = if matches!(side_rank, rank::LANE | rank::ALLEY) { 0.0 } else { width.walk };
                    let s_side = if ccw { sa } else { sb };
                    claim = claim.max(s_side);
                    cs.push((c, s_side, ccw));
                }
                claim = claim.min(e + len * 0.45).max(e + 0.5);
                dir = look(claim - e);
            }
            let mut walk_from = [claim; 2];
            for &(_, s, ccw) in &cs {
                walk_from[if ccw { 0 } else { 1 }] = s;
            }
            let mut pad = Pad {
                at: o,
                reach: 0.0,
                arms: vec![
                    PadArm { dir: u, half: kerb, walk: 0.0, mat: None, through: true, minor: false, claim: claim + 2.0, walk_from: [0.0; 2] },
                    PadArm { dir: -u, half: kerb, walk: 0.0, mat: None, through: true, minor: false, claim: claim + 2.0, walk_from: [0.0; 2] },
                    PadArm { dir, half: width.half, walk: width.walk, mat: Some(wi), through: false, minor: false, claim, walk_from },
                ],
                corners: cs.iter().map(|&(c, _, _)| Corner { arm: 2, ..c }).collect(),
            };
            let mut reach = claim + width.half + width.walk + 0.5;
            for c in &pad.corners {
                reach = reach.max(c.c.distance(o) + 0.5);
            }
            pad.reach = reach;
            lay.ways[wi].trim[end] = (claim - e).max(0.0);
            lay.ways[wi].cut[end] = true;
            lay.pads.push(pad);
        }
    }
}

/// A plane through the ground of a junction's arms, out to its reach and
/// 4 m beyond, the through road counting three times: no steeper than a
/// road climbs along the through road, and nearly level across it.
fn plane(plan: &Plan, lay: &Layout, n: usize, ground: &dyn Ground) -> (f32, Vec2, f32) {
    let node = &lay.nodes[n];
    let o = node.at;
    let thr = node.through;
    let mut hs: Vec<(Vec2, f32, f32)> = Vec::new();
    let mut axis = None;
    for (k, &(way, st)) in node.arms.iter().enumerate() {
        let end = if st { 0 } else { 1 };
        let (line, along) = arm_line(plan, way, end);
        let len = along[along.len() - 1];
        let through = thr.is_some_and(|(a, b)| k == a || k == b);
        let wt = if through { 3.0 } else { 1.0 };
        let half = lay.ways[way].end_width(end).half;
        let mut s = 0.0;
        while s <= (node.reach + 4.0).min(len) {
            let (p, seg) = point_at(&line, &along, s);
            let u = (line[seg + 1] - line[seg]).normalize_or_zero();
            for off in [-0.8f32, 0.0, 0.8] {
                let q = p + u.perp() * off * half;
                if !ground.wet(q) {
                    hs.push((q - o, ground.height(q), wt));
                }
            }
            s += 1.0;
        }
        if through && axis.is_none() {
            let (p, _) = point_at(&line, &along, 4.0f32.min(len));
            axis = (p - o).try_normalize();
        }
    }
    if hs.is_empty() {
        return (ground.height(o), Vec2::ZERO, 0.0);
    }
    let wsum: f32 = hs.iter().map(|h| h.2).sum();
    let md = hs.iter().map(|h| h.0 * h.2).sum::<Vec2>() / wsum;
    let mh = hs.iter().map(|h| h.1 * h.2).sum::<f32>() / wsum;
    let (mut sxx, mut sxy, mut syy, mut sxh, mut syh) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for &(d, h, w) in &hs {
        let (x, y, z) = (d.x - md.x, d.y - md.y, h - mh);
        sxx += w * x * x;
        sxy += w * x * y;
        syy += w * y * y;
        sxh += w * x * z;
        syh += w * y * z;
    }
    let det = sxx * syy - sxy * sxy;
    let grad = if det.abs() > 1e-3 { Vec2::new((sxh * syy - syh * sxy) / det, (syh * sxx - sxh * sxy) / det) } else { Vec2::ZERO };
    let u = axis.unwrap_or(Vec2::X);
    let v = u.perp();
    let held = u * grad.dot(u).clamp(-ALONG_FALL, ALONG_FALL) + v * grad.dot(v).clamp(-CROSS_FALL, CROSS_FALL);
    (mh - held.dot(md), held, grad.length())
}

/// Nodes where a street's round end shows beyond the kerbs of the streets
/// it meets: a disc of the wider street's width. Free ends are drawn square
/// and are not counted.
pub fn discs(plan: &Plan, lay: &Layout) -> Vec<Vec2> {
    let mut out = Vec::new();
    for node in &lay.nodes {
        if node.arms.len() < 2 || on_square(plan, node.at) {
            continue;
        }
        let o = node.at;
        let pad = node.pad.map(|k| &lay.pads[k]);
        // Each arm's first few metres, with its width at the node, for the
        // arms that are drawn to the node (not cut back to a pad).
        let lines: Vec<(usize, Vec<Vec2>, f32, bool)> = node
            .arms
            .iter()
            .enumerate()
            .map(|(k, &(way, st))| {
                let end = if st { 0 } else { 1 };
                let d = &lay.ways[way];
                let (line, along) = arm_line(plan, way, end);
                let mut pts = vec![line[0]];
                for (j, &s) in along.iter().enumerate().skip(1) {
                    pts.push(line[j]);
                    if s > 12.0 {
                        break;
                    }
                }
                (k, pts, d.end_width(end).half, d.cut[end] || d.trim[end] > 0.0)
            })
            .collect();
        let shows = lines.iter().any(|(k, pts, h, cut)| {
            if *cut || *h < 0.3 {
                return false;
            }
            let back = -(pts[1] - pts[0]).normalize_or_zero();
            (-4..=4).any(|j| {
                let a = j as f32 * 20f32.to_radians();
                let dir = Vec2::new(back.x * a.cos() - back.y * a.sin(), back.x * a.sin() + back.y * a.cos());
                let q = o + dir * (h - 0.25).max(0.1);
                let by_arm = lines.iter().any(|(k2, p2, h2, cut2)| k2 != k && !cut2 && p2.windows(2).any(|s| seg_foot(s[0], s[1], q).0 <= *h2));
                let by_pad = pad.is_some_and(|pd| matches!(pd.at(q), Some(Surface::Road(_))));
                !by_arm && !by_pad
            })
        });
        if shows {
            out.push(o);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::testkit::Land;
    use super::super::{widths, Style};
    use super::*;

    fn way(pts: &[(f32, f32)], r: u8) -> Way {
        let pts: Vec<Vec2> = pts.iter().map(|&(x, z)| Vec2::new(x, z)).collect();
        let (half, walk) = widths(r, Style::Grid);
        Way { wet: vec![false; pts.len()], pts, rank: r, style: Style::Grid, half, walk, drawn: true, fixed: false }
    }

    fn layout(ways: Vec<Way>) -> (Plan, Layout) {
        let plan = Plan { ways, ..Default::default() };
        let lay = Layout::build(&plan, &Land::flat(512.0));
        (plan, lay)
    }

    /// A main road handing over to a country road at a junction with a
    /// lane: the main road narrows before the junction, with no step, and
    /// finishes narrowing 6 m short of the junction's kerbs.
    #[test]
    fn taper_has_no_step_and_ends_short_of_the_junction() {
        let (plan, lay) = layout(vec![
            way(&[(0.0, 100.0), (60.0, 100.0), (100.0, 100.0)], rank::MAIN),
            way(&[(100.0, 100.0), (200.0, 100.0)], rank::COUNTRY),
            way(&[(100.0, 100.0), (100.0, 160.0)], rank::LANE),
        ]);
        let main = &lay.ways[0];
        let country = Width { half: plan.ways[1].half, walk: plan.ways[1].walk };
        // At the node the two through arms are one width.
        assert!(main.end_width(1).near(country), "main at the node {:?}", main.end_width(1));
        assert!(main.end_width(0).near(Width { half: plan.ways[0].half, walk: plan.ways[0].walk }));
        // No step anywhere: the width changes by under 0.6 m over any 2 m.
        let mut s = 0.0;
        while s + 2.0 <= main.len {
            let step = (main.width(s).whole() - main.width(s + 2.0).whole()).abs();
            assert!(step < 0.6, "step of {step} at {s}");
            s += 0.5;
        }
        // The taper finishes at least 6 m before the lane's kerb (x = 98.2),
        // and is 12-25 m long.
        let narrow_from = main.prof.iter().filter(|st| st.1.near(country)).map(|st| st.0).fold(f32::MAX, f32::min);
        let wide_to = main.prof.iter().filter(|st| !st.1.near(country)).map(|st| st.0).fold(0.0, f32::max);
        assert!(100.0 - narrow_from >= 6.0 + 1.8, "the taper ends {:.1} m from the node", 100.0 - narrow_from);
        let l = narrow_from - wide_to;
        assert!(l >= 12.0 - 0.01 && l <= 25.01, "taper {l} m long");
        // The surface is the country road's from the narrow end on.
        let seam = main.seam[1].expect("a seam at the hand-over");
        assert_eq!(seam.1, 1);
        assert!((main.len - seam.0 - narrow_from).abs() < 0.6, "seam at {:?}", seam);
        // And the measures see no step and no disc.
        assert!(discs(&plan, &lay).is_empty(), "discs at {:?}", discs(&plan, &lay));
        // The plan-1 drawing of the same streets has the disc.
        assert_eq!(discs(&plan, &Layout::naive(&plan)).len(), 1);
    }

    /// A lane meeting a main road in a T: the main road's surface runs on
    /// unbroken across the lane's mouth, its pavement too; the lane stops
    /// behind the pavement with arcs at both kerbs; and nothing round
    /// shows beyond the kerbs.
    #[test]
    fn t_junction_pad() {
        let (plan, lay) = layout(vec![
            way(&[(0.0, 100.0), (100.0, 100.0)], rank::MAIN),
            way(&[(100.0, 100.0), (200.0, 100.0)], rank::MAIN),
            way(&[(100.0, 100.0), (100.0, 160.0)], rank::STREET),
        ]);
        assert_eq!(lay.pads.len(), 1);
        let pad = &lay.pads[0];
        let (h, w) = (plan.ways[0].half, plan.ways[0].walk);
        // Through: main road's surface all across, both sides of the node.
        for x in [95.0, 97.5, 100.0, 102.5, 105.0] {
            for z in [100.0 - h + 0.2, 100.0, 100.0 + h - 0.2] {
                let s = pad.at(Vec2::new(x, z));
                assert!(matches!(s, Some(Surface::Road(0)) | Some(Surface::Road(1))), "{x},{z}: {s:?}");
            }
        }
        // The street's mouth is its own surface from the kerb, cutting the pavement.
        let s = pad.at(Vec2::new(100.0, 100.0 + h + w * 0.5));
        assert_eq!(s, Some(Surface::Road(2)));
        // Arcs at both kerbs: just outside each kerb corner is carriageway.
        let sh = plan.ways[2].half;
        for side in [-1.0f32, 1.0] {
            let p = Vec2::new(100.0 + side * (sh + 0.3), 100.0 + h + 0.3);
            assert_eq!(pad.at(p), Some(Surface::Road(2)), "no arc at {p}");
            // Far round the corner, still the main road's pavement.
            let q = Vec2::new(100.0 + side * (sh + 4.5), 100.0 + h + 0.5);
            assert!(!matches!(pad.at(q), Some(Surface::Road(_))), "{q} is road");
        }
        assert_eq!(lay.pads[0].corners.len(), 2);
        assert!(lay.pads[0].corners.iter().all(|c| (c.r - 3.0).abs() < 0.01), "arcs {:?}", lay.pads[0].corners);
        // The street is cut back square to where the pad stops.
        assert!(lay.ways[2].cut[0] && lay.ways[2].trim[0] > h);
        assert!(!lay.ways[0].cut[1] && lay.ways[0].trim[1] == 0.0);
        assert!(discs(&plan, &lay).is_empty());
        // A lane instead: the main road's pavement runs across its mouth.
        let (plan, lay) = layout(vec![
            way(&[(0.0, 100.0), (100.0, 100.0)], rank::MAIN),
            way(&[(100.0, 100.0), (200.0, 100.0)], rank::MAIN),
            way(&[(100.0, 100.0), (100.0, 160.0)], rank::LANE),
        ]);
        let pad = &lay.pads[0];
        assert_eq!(pad.at(Vec2::new(100.0, 100.0 + h + w * 0.5)), Some(Surface::Walk));
        assert_eq!(pad.at(Vec2::new(100.0, 100.0 + h + w + 0.5)), Some(Surface::Road(2)));
        let lh = plan.ways[2].half;
        assert_eq!(pad.at(Vec2::new(100.0 + lh + 0.2, 100.0 + h + w + 0.2)), Some(Surface::Road(2)), "no arc at the lane");
        assert!(discs(&plan, &lay).is_empty());
    }

    /// Where a street meets a fixed street, the pad leaves the fixed
    /// street's width to the caller.
    #[test]
    fn fixed_street_is_left_alone() {
        let mut fixed = way(&[(100.0, 0.0), (100.0, 200.0)], rank::MAIN);
        fixed.fixed = true;
        fixed.drawn = false;
        fixed.half = 9.0;
        let (_, lay) = layout(vec![fixed, way(&[(110.0, 100.0), (180.0, 100.0)], rank::STREET)]);
        assert_eq!(lay.pads.len(), 1);
        let pad = &lay.pads[0];
        for x in [92.0, 100.0, 109.5] {
            assert_eq!(pad.at(Vec2::new(x, 100.0)), Some(Surface::Defer), "{x}");
        }
        assert_eq!(pad.at(Vec2::new(110.5, 100.0)), Some(Surface::Road(1)));
        assert_eq!(pad.corners.len(), 2);
    }
}
