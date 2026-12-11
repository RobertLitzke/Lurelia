//! The routing engine: lines through a world and what is built along them.
//!
//! - `kit.rs` — a cross-section and what repeats along it, from `library/kits`.
//! - `ribbon.rs` — a 3D polyline plus a kit, drawn per voxel column.
//! - `cost.rs` — finding a line across the land.
//! - `plan.rs` — settlement layouts laid out on a network.
//!
//! The chronicle events `ribbon`, `route`, `network` and `village` are the
//! front doors; everything they share lives here.

pub mod cost;
pub mod kit;
pub mod plan;
pub mod ribbon;

use crate::world::material::Mat;
use crate::world::chronicle::geom::{grade_strip, smoothed_ground, Strip};
use crate::world::chronicle::EventCtx;
use crate::world::fields::Fields;
use glam::{Vec2, Vec3};
use kit::{Ground, Kit};
use ribbon::{Pier, Ribbons, Seg};

/// Ground more than this far under the grade line is a gap the route spans.
const GAP: f32 = 3.0;

/// A stair kit's line climbing at least this steep (rise over run) is drawn
/// as stairs; gentler stretches stay a smooth graded path.
pub const STAIR_FROM: f32 = 0.3;
/// The steepest a stair climbs, rise over run: 45 degrees. Ground steeper
/// than this is cut into, never flown over.
pub const STAIR_PITCH: f32 = 1.0;

/// A deck standing this far over the ground leaves it to grow: a canopy
/// walk 20 m up should not strip the ferns off the forest floor under it.
/// Lower decks (a boardwalk, a jetty) still take their ground.
pub const HIGH_DECK: f32 = 6.0;

/// The kits a world has resolved so far, by name, so each is built once.
#[derive(Default)]
pub struct Kits(pub Vec<(String, usize)>);

/// Resolve a kit by name into the world's ribbon store, returning its index.
/// Its `span` kit is resolved with it, so a route can hand over mid-line.
pub fn kit_index(cx: &mut EventCtx, name: &str) -> Option<usize> {
    if let Some(&(_, k)) = cx.state.get::<Kits>().0.iter().find(|(n, _)| n == name) {
        return Some(k);
    }
    let Some(def) = cx.lib.kit(name).map(|i| cx.lib.kits[i].clone()) else {
        cx.warnings.push(format!("unknown kit {name}"));
        return None;
    };
    let mut warnings = Vec::new();
    let mut k = Kit::build(&def, cx.lib, &mut |w| warnings.push(w));
    cx.warnings.extend(warnings);
    // Resolve the span kit first: it lands at a lower index, and a kit never
    // names itself as its own span (that would not terminate).
    let span = match &def.span {
        Some(s) if s != name => kit_index(cx, s),
        _ => None,
    };
    k.span = span;
    let r = cx.state.get::<Ribbons>();
    r.kits.push(k);
    let ix = r.kits.len() - 1;
    cx.state.get::<Kits>().0.push((name.to_string(), ix));
    Some(ix)
}

/// What the chronicle may say about how a line should pick its way, over the
/// kit's own defaults. Every field is optional; what is left out is the kit's.
#[derive(serde::Deserialize, Debug, Clone, Default)]
pub struct Terms {
    /// The steepest grade the line holds before it starts paying.
    #[serde(default)]
    pub grade: Option<f32>,
    /// What crossing open water costs, as a multiple of distance; 0 refuses it.
    #[serde(default)]
    pub water: Option<f32>,
    /// How far it will go out of its way to avoid ground already taken.
    #[serde(default)]
    pub taken: Option<f32>,
    /// Search step, metres.
    #[serde(default)]
    pub step: Option<f32>,
    /// The deepest water the line will wade rather than bridge, metres.
    #[serde(default)]
    pub wade: Option<f32>,
    /// What a metre of climb costs a watercourse (`watercourse` sets this).
    #[serde(default)]
    pub downhill: Option<f32>,
    /// The most a watercourse may climb in one step, metres.
    #[serde(default)]
    pub max_climb: Option<f32>,
}

impl Terms {
    /// The search terms for a kit under this chronicle's wishes.
    pub fn over(&self, kit: &Kit) -> cost::Terms {
        let mut t = cost::Terms {
            max_span: kit.max_span,
            ..Default::default()
        };
        if let Some(g) = self.grade {
            t.max_grade = g;
        }
        if let Some(w) = self.water {
            t.water = (w > 0.0).then_some(w);
        }
        if let Some(k) = self.taken {
            t.taken = k;
        }
        if let Some(s) = self.step {
            t.step = s.clamp(1.0, 16.0);
        }
        if let Some(w) = self.wade {
            t.wade = w;
        }
        if let Some(h) = self.downhill {
            t.downhill = h;
        }
        if let Some(c) = self.max_climb {
            t.max_climb = c;
        }
        // A kit that cannot span anything will not cross water at all.
        if kit.span.is_none() && kit.ground == Ground::Grade && kit.max_span <= 0.0 {
            t.water = None;
        }
        t
    }
}

impl Terms {
    /// The search terms for a watercourse: a line that only ever falls. There
    /// is no kit, so the chronicle's own fields are all that steer it.
    pub fn over_water(&self) -> cost::Terms {
        let mut t = cost::Terms {
            step: 4.0,
            downhill: 60.0,
            max_climb: 0.4,
            cliff: 0.0,
            taken: 1.0,
            ..Default::default()
        };
        if let Some(h) = self.downhill {
            t.downhill = h;
        }
        if let Some(c) = self.max_climb {
            t.max_climb = c;
        }
        if let Some(s) = self.step {
            t.step = s.clamp(1.0, 16.0);
        }
        if let Some(k) = self.taken {
            t.taken = k;
        }
        t
    }
}

/// Find a line from `a` to `b` on a grid sampled from the world as it stands,
/// then tidy it: the points are dropped to the ones that matter and the
/// result is curved, ready for `lay`.
pub fn find_line(g: &cost::Grid, a: Vec2, b: Vec2, t: &cost::Terms) -> Option<Vec<Vec2>> {
    let raw = cost::find(g, a, b, t)?;
    let keep = cost::simplify(&raw, t.step * 0.4);
    Some(crate::world::chronicle::geom::spline(&keep, false, 1.0))
}

/// How a line was laid: what it did to the land and what it had to span.
pub struct Laid {
    pub length: f32,
    pub segs: usize,
    pub spans: Vec<(Vec2, Vec2, f32)>,
    pub piers: usize,
}

/// Lay a route: grade the land under it where the kit asks, then emit the
/// segments and supports that draw it. `line` is the centre line, about a
/// metre between points. `at` fixes the surface height above sea level
/// (a bored passage, a skywalk strung between two towers) instead of letting
/// it follow the land.
pub fn lay_at(cx: &mut EventCtx, line: &[Vec2], kit_ix: usize, smooth: f32, at: Option<f32>) -> Laid {
    let heights = at.map(|h| vec![cx.f.sea + h; line.len()]);
    lay_inner(cx, line, kit_ix, smooth, heights)
}

/// Lay a line whose surface height is given point by point, metres above
/// sea level as the world measures it (absolute): a walkway climbing from
/// one platform to another, a stair wound round a trunk. Deck kits only
/// make sense here; a graded kit would cut the land to the heights given.
pub fn lay_heights(cx: &mut EventCtx, line: &[Vec2], kit_ix: usize, heights: Vec<f32>) -> Laid {
    assert_eq!(line.len(), heights.len());
    lay_inner(cx, line, kit_ix, 0.0, Some(heights))
}

fn lay_inner(cx: &mut EventCtx, line: &[Vec2], kit_ix: usize, smooth: f32, heights: Option<Vec<f32>>) -> Laid {
    if line.len() < 2 {
        return Laid {
            length: 0.0,
            segs: 0,
            spans: Vec::new(),
            piers: 0,
        };
    }
    let kit = cx.state.get::<Ribbons>().kits[kit_ix].clone();
    // A graded strip is cut and painted by each cell's nearest line point,
    // so points further apart than its width leave a row of discs: fill in
    // a straight line given by a few far-apart points (`curve: false`).
    let dense;
    let (line, heights) = if kit.ground == Ground::Grade && line.windows(2).any(|w| w[0].distance(w[1]) > 1.0) {
        let mut pts = vec![line[0]];
        let mut hs = heights.as_ref().map(|h| vec![h[0]]);
        for k in 1..line.len() {
            let n = line[k - 1].distance(line[k]).ceil().max(1.0) as usize;
            for j in 1..=n {
                let t = j as f32 / n as f32;
                pts.push(line[k - 1].lerp(line[k], t));
                if let (Some(hs), Some(h)) = (hs.as_mut(), heights.as_ref()) {
                    hs.push(h[k - 1] + (h[k] - h[k - 1]) * t);
                }
            }
        }
        dense = pts;
        (&dense[..], hs)
    } else {
        (line, heights)
    };
    let at = heights.is_some();
    // A graded kit with risers is a stair: its line hugs the ground and is
    // cut into it where it must, and never leaves it.
    let stair = kit.ground == Ground::Grade && kit.steps > 0.0 && !at;
    let length: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
    // The height the surface runs at, point by point.
    let base: Vec<f32> = match (heights, kit.ground) {
        (Some(h), _) => h,
        _ if stair => stair_profile(&cx.f, line, kit.half),
        _ => match kit.ground {
            Ground::Grade => smoothed_ground(&cx.f, line, smooth, false),
            Ground::Deck => {
                let sea = cx.f.sea;
                smoothed_ground(&cx.f, line, smooth.min(24.0), false).iter().map(|h| h.max(sea) + kit.lift).collect()
            }
            _ => line.iter().map(|p| cx.f.height(p.x, p.y)).collect(),
        },
    };
    // Where the land falls away from the line: those stretches fly.
    let airborne: Vec<bool> = match kit.ground {
        Ground::Bore | Ground::None | Ground::Follow if at => vec![false; line.len()],
        _ if stair => vec![false; line.len()],
        Ground::Grade => line.iter().enumerate().map(|(k, p)| cx.f.height(p.x, p.y) < base[k] - GAP).collect(),
        Ground::Deck => line.iter().enumerate().map(|(k, p)| cx.f.height(p.x, p.y) < base[k] - 0.5).collect(),
        _ => vec![false; line.len()],
    };
    // A line that sits on the ground stops at the waterline: a fence does not
    // wade out to sea, and a wall round a village stops at the beach.
    // Nor does it cross the head of a bridge: a field wall along the bank
    // leaves a gap where the bridge lands.
    let skip: Vec<bool> = if kit.ground == Ground::Follow {
        let sea = cx.f.sea;
        let heads = cx.state.get::<BridgeHeads>().0.clone();
        line.iter().map(|p| cx.f.height(p.x, p.y) < sea + 0.3 || cx.f.water[cx.f.idx(p.x, p.y)] == 1 || heads.iter().any(|h| h.covers(*p))).collect()
    } else {
        vec![false; line.len()]
    };
    let mut spans = Vec::new();
    if kit.ground == Ground::Grade {
        let off = vec![0.0; line.len()];
        let strip = Strip {
            width: kit.half * 2.0,
            mat: kit.mat,
            shoulder: kit.shoulder,
            margin: kit.margin,
            // Stair treads are voxels (`ribbon::draw`); the land under them
            // is graded smooth.
            steps: if stair { 0.0 } else { kit.steps },
        };
        spans = grade_strip(cx, line, &base, &off, &[], &strip);
    } else if kit.ground == Ground::Deck || kit.ground == Ground::Follow {
        // Nothing is cut, but the ground under a deck or a fence is still
        // taken: plants and later events keep off it. Not under a high
        // deck, which the ground grows on under (flora.rs keeps the plants
        // that would reach it out).
        let low: Vec<bool> = if kit.ground == Ground::Deck {
            line.iter().zip(&base).map(|(p, &y)| y - cx.f.height(p.x, p.y) < HIGH_DECK).collect()
        } else {
            vec![true; line.len()]
        };
        take(&mut cx.f, line, &low, kit.reach);
    }
    // Sag an airborne run toward its middle, so a rope bridge hangs.
    let base = sagged(&base, &airborne, kit.sag);
    let flight = if stair { flights(line, &base) } else { vec![false; line.len()] };
    let segs = emit(cx, line, &base, &airborne, &skip, kit_ix, &kit, &flight);
    let piers = piers(cx, line, &base, &airborne, &kit);
    // A deck held at a given height (a wharf, a landing stage) that starts or
    // ends on land meets it: the ground under the deck where it is on land
    // is cut or filled to the deck, a ramp graded off its end, and the
    // nearest road or street carried on to it.
    if kit.ground == Ground::Deck && at && line.len() >= 2 {
        let n = line.len();
        for (end, step) in [(0usize, 1isize), (n - 1, -1isize)] {
            let top = base[end];
            let ground = |cx: &EventCtx, k: usize| cx.f.height(line[k].x, line[k].y);
            if ground(cx, end) < top - 0.5 {
                continue;
            }
            let mut k = end;
            loop {
                let cause = cx.cause;
                let (p, y) = (line[k], base[k]);
                crate::world::chronicle::geom::each_near(&mut cx.f, p, kit.half + 0.5, |f, i, _, _| {
                    if !wet(f, i) {
                        f.h[i] = y;
                        f.cliff[i] = 0.0;
                        f.occupied[i] = true;
                        f.cause[i] = cause;
                    }
                });
                let next = k as isize + step;
                if next < 0 || next >= n as isize || ground(cx, next as usize) < base[next as usize] - 0.5 {
                    break;
                }
                k = next as usize;
            }
            let inward = line[(end as isize + step) as usize];
            let out = (line[end] - inward).normalize_or_zero();
            if grade_landing(cx, line[end], out, top, kit.half) {
                join_road(cx, line[end], out, top);
            }
        }
    }
    if kit.half > 0.8 && kit.ground != Ground::Bore {
        cx.state.get::<RoadLines>().0.push((line.to_vec(), kit.half));
    }
    Laid { length, segs, spans, piers }
}

/// Water for a landing: a river or lake, or ground under the sea (the sea
/// is not flagged cell by cell).
pub fn wet(f: &Fields, i: usize) -> bool {
    f.water[i] == 1 || f.h[i] < f.sea
}

/// Grade the ground where a deck lands: at `tip`, the deck's surface `top`
/// m (absolute) and `half` m wide, running off it toward `out`. The ground is
/// cut or filled to the deck from 2.5 m back under it out to the foot of a
/// ramp of about 1 in 5 (6 to 24 m), with a 3 m feather each side. Water
/// and ground already taken are left alone. Returns false, changing nothing, when the ground just off the
/// tip is all water or more than 5 m off the deck (a cliff, a canyon rim).
pub fn grade_landing(cx: &mut EventCtx, tip: Vec2, out: Vec2, top: f32, half: f32) -> bool {
    let side = Vec2::new(-out.y, out.x);
    let f = &cx.f;
    let (mut sum, mut n) = (0.0, 0);
    for s in [0.5, 1.5, 2.5, 3.0] {
        for j in -2..=2 {
            let p = tip + out * s + side * (half * j as f32 / 2.0);
            if !wet(f, f.idx(p.x, p.y)) {
                sum += f.height(p.x, p.y);
                n += 1;
            }
        }
    }
    if n == 0 {
        return false;
    }
    let g = sum / n as f32;
    if (g - top).abs() > 5.0 {
        return false;
    }
    let ramp = ((g - top).abs() * 5.0).clamp(6.0, 24.0);
    let cause = cx.cause;
    crate::world::chronicle::geom::each_near(&mut cx.f, tip + out * (ramp * 0.5), ramp + half + 4.0, |f, i, _, p| {
        // Water, and ground something already stands on (a quay's houses).
        if wet(f, i) || f.occupied[i] {
            return;
        }
        let v = p - tip;
        let (s, c) = (v.dot(out), v.dot(side).abs());
        if !(-2.5..=ramp).contains(&s) {
            return;
        }
        let w = crate::world::noise::smoothstep(half + 3.0, half + 0.5, c);
        if w <= 0.0 {
            return;
        }
        let orig = f.h[i];
        let target = if s <= 0.0 { top } else { top + (orig - top) * crate::world::noise::smoothstep(0.0, ramp, s) };
        f.h[i] = orig + (target - orig) * w;
        f.cliff[i] *= 1.0 - w;
        if w > 0.5 {
            f.occupied[i] = true;
            f.cause[i] = cause;
        }
    });
    true
}

/// Carry the nearest road on the landing's own side (within 45 m, not back
/// across the water) on to a deck's `tip`, whose surface is `top` m and
/// which is left toward `out`: a graded route road (`network`, `route`,
/// `ribbon`) or a town street. The join runs from the road's nearest point,
/// easing from the road's height to the deck's and holding the deck's over
/// its last few metres. A route road gets a line of its own kit, and an
/// apron where a road passing by meets it; a town street gets a street
/// piece of its own surface on ground graded to the same heights. Returns
/// the join's length.
pub fn join_road(cx: &mut EventCtx, tip: Vec2, out: Vec2, top: f32) -> Option<f32> {
    enum From {
        Kit(usize),
        Street(f32, Mat),
    }
    let from = tip + out;
    let mut cands: Vec<(f32, Vec2, f32, From)> = Vec::new();
    let consider = |q: Vec2, y: f32, src: From, cands: &mut Vec<(f32, Vec2, f32, From)>| {
        let d = q.distance(tip);
        if d <= 45.0 && (q - tip).dot(out) >= -1.0 {
            cands.push((d, q, y, src));
        }
    };
    let nearest = |a: Vec2, b: Vec2| {
        let ab = b - a;
        let u = ((from - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
        (a + ab * u, u)
    };
    {
        let r = cx.state.get::<Ribbons>();
        for seg in &r.segs {
            let kit = &r.kits[seg.kit as usize];
            if seg.decked || kit.ground != Ground::Grade || kit.half < 0.8 {
                continue;
            }
            let (q, u) = nearest(Vec2::new(seg.a.x, seg.a.z), Vec2::new(seg.b.x, seg.b.z));
            consider(q, seg.a.y + (seg.b.y - seg.a.y) * u, From::Kit(seg.kit as usize), &mut cands);
        }
    }
    let city = cx.state.get::<crate::world::city::City>();
    let streets: Vec<(Vec2, Vec2, f32, Mat)> = city.streets.iter().filter(|s| s.half >= 0.8).map(|s| (s.a, s.b, s.half, s.mat)).collect();
    // Building footprints near the tip, as boxes (the city is not indexed
    // until the chronicle has run).
    let houses: Vec<(Vec2, Vec2)> = city.buildings.iter().filter(|b| b.lo.distance(tip) < 120.0).map(|b| (b.lo, b.hi)).collect();
    for (a, b, half, mat) in streets {
        let (q, _) = nearest(a, b);
        consider(q, cx.f.height(q.x, q.y), From::Street(half, mat), &mut cands);
    }
    cands.sort_by(|a, b| a.0.total_cmp(&b.0));
    // The nearest whose join stays off the water (a road on the other side)
    // and out of the houses.
    let f = &cx.f;
    let line_to = |q: Vec2, d: f32| -> Vec<Vec2> {
        let n = d.ceil().max(1.0) as usize;
        (0..=n).map(|j| q.lerp(tip, j as f32 / n as f32)).collect()
    };
    let clear = |line: &[Vec2]| {
        line[..line.len().saturating_sub(2)].iter().all(|p| !wet(f, f.idx(p.x, p.y)) && !houses.iter().any(|(lo, hi)| p.x > lo.x - 0.5 && p.x < hi.x + 0.5 && p.y > lo.y - 0.5 && p.y < hi.y + 0.5))
    };
    let (d, q, y, src) = cands.into_iter().find(|(d, q, _, _)| clear(&line_to(*q, *d)))?;
    if d < 1.5 {
        return None;
    }
    let line = line_to(q, d);
    let flat = (d * 0.3).min(3.0);
    let heights: Vec<f32> = line
        .iter()
        .map(|p| {
            let u = (p.distance(q) / (d - flat).max(0.5)).min(1.0);
            y + (top - y) * crate::world::noise::smoothstep(0.0, 1.0, u)
        })
        .collect();
    match src {
        From::Kit(kit) => {
            let r = cx.state.get::<Ribbons>();
            let (half, mat) = (r.kits[kit].half, r.kits[kit].mat);
            // The road ends there if exactly one piece has an end at that point.
            let end = r.segs.iter().filter(|s| [s.a, s.b].iter().any(|e| Vec2::new(e.x, e.z).distance(q) < 0.6)).count() == 1;
            lay_heights(cx, &line, kit, heights);
            if !end {
                junction(cx, q, half + 1.5, mat);
            }
        }
        From::Street(half, mat) => {
            let cause = cx.cause;
            for (p, &h) in line.iter().zip(&heights) {
                crate::world::chronicle::geom::each_near(&mut cx.f, *p, half + 3.0, |f, i, dist, _| {
                    if wet(f, i) {
                        return;
                    }
                    let w = crate::world::noise::smoothstep(half + 3.0, half + 0.5, dist);
                    f.h[i] += (h - f.h[i]) * w;
                    f.cliff[i] *= 1.0 - w;
                    if w > 0.5 {
                        f.occupied[i] = true;
                        f.cause[i] = cause;
                    }
                });
            }
            cx.state.get::<crate::world::city::City>().streets.push(crate::world::city::Street {
                a: q,
                b: tip,
                half,
                strip: 0.0,
                walk: 0.0,
                mat,
                square_a: false,
                square_b: true,
            });
        }
    }
    Some(d)
}

/// Where each bridge placed so far lands: its tip, the way off it, and its
/// half width. Walls and fences laid later leave these clear.
#[derive(Default)]
pub struct BridgeHeads(pub Vec<BridgeHead>);

#[derive(Clone, Copy)]
pub struct BridgeHead {
    pub tip: Vec2,
    pub out: Vec2,
    pub half: f32,
}

impl BridgeHead {
    /// Is the point on the landing: within the deck's width plus 1.5 m of
    /// its line, from the tip out to 8 m beyond it?
    pub fn covers(&self, p: Vec2) -> bool {
        let v = p - self.tip;
        let s = v.dot(self.out);
        (-1.0..=8.0).contains(&s) && v.dot(Vec2::new(-self.out.y, self.out.x)).abs() <= self.half + 1.5
    }
}

/// Every road laid so far that carries traffic (a surface wider than a
/// fence), as its centre line and half-width: what a later `town` or
/// `fields` event hangs its fields off and keeps its walls clear of.
#[derive(Default)]
pub struct RoadLines(pub Vec<(Vec<Vec2>, f32)>);

/// Lay a route that follows the land.
pub fn lay(cx: &mut EventCtx, line: &[Vec2], kit_ix: usize, smooth: f32) -> Laid {
    lay_at(cx, line, kit_ix, smooth, None)
}

/// Mark the ground within `r` m of the line as taken, along every piece
/// whose two ends are both `low`.
fn take(f: &mut Fields, line: &[Vec2], low: &[bool], r: f32) {
    for (k, w) in line.windows(2).enumerate() {
        if !(low[k] && low[k + 1]) {
            continue;
        }
        let steps = (w[0].distance(w[1]) / 0.8).ceil().max(1.0) as i32;
        for k in 0..=steps {
            let p = w[0].lerp(w[1], k as f32 / steps as f32);
            crate::world::chronicle::geom::each_near(f, p, r, |f: &mut Fields, i, _, _| {
                f.occupied[i] = true;
            });
        }
    }
}

/// The height a stair runs at along `line`, `half` m each side of it. It
/// follows the ground, lightly smoothed so the flights run even, but never
/// stands more than half a metre over the ground at its middle, nor a
/// quarter over the lower of its two edges: across a steep hillside the
/// whole tread is cut in and the uphill side stands as a wall. Where the
/// ground climbs steeper than `STAIR_PITCH` the line is cut deeper rather
/// than steeper, from both ends, so it never flies and never turns to a
/// ladder. Landings come from the line itself: a switchback's corner is level.
pub fn stair_profile(f: &Fields, line: &[Vec2], half: f32) -> Vec<f32> {
    let n = line.len();
    let smooth = crate::world::chronicle::geom::smoothed_ground(f, line, 6.0, false);
    let mut h: Vec<f32> = (0..n)
        .map(|k| {
            let p = line[k];
            let dir = (line[(k + 1).min(n - 1)] - line[k.saturating_sub(1)]).normalize_or_zero();
            let left = Vec2::new(dir.y, -dir.x) * half;
            let edge = f.height(p.x + left.x, p.y + left.y).min(f.height(p.x - left.x, p.y - left.y));
            smooth[k].min(f.height(p.x, p.y) + 0.5).min(edge + 0.25)
        })
        .collect();
    for k in 1..n {
        let d = line[k - 1].distance(line[k]);
        h[k] = h[k].min(h[k - 1] + STAIR_PITCH * d);
    }
    for k in (0..n.saturating_sub(1)).rev() {
        let d = line[k + 1].distance(line[k]);
        h[k] = h[k].min(h[k + 1] + STAIR_PITCH * d);
    }
    h
}

/// Which points of a stair's line are on a flight: where it climbs at least
/// `STAIR_FROM` over the 2 m each side. A flight or a gentle stretch shorter
/// than 3 m joins what is round it, so a path does not flicker between a
/// few treads and a ramp.
fn flights(line: &[Vec2], base: &[f32]) -> Vec<bool> {
    let n = line.len();
    let mut along = vec![0.0f32; n];
    for k in 1..n {
        along[k] = along[k - 1] + line[k - 1].distance(line[k]);
    }
    let mut out: Vec<bool> = (0..n)
        .map(|k| {
            let i = along.partition_point(|&s| s < along[k] - 2.0).min(k);
            let j = (along.partition_point(|&s| s <= along[k] + 2.0)).saturating_sub(1).max(k);
            j > i && (base[j] - base[i]).abs() >= STAIR_FROM * (along[j] - along[i])
        })
        .collect();
    // Short runs first take the side of whichever stretch is longer.
    for _ in 0..2 {
        let mut k = 0;
        while k < n {
            let a = k;
            while k < n && out[k] == out[a] {
                k += 1;
            }
            if along[k - 1] - along[a] < 3.0 && (a > 0 || k < n) {
                for v in &mut out[a..k] {
                    *v = !*v;
                }
            }
        }
    }
    out
}

/// Drop each airborne run toward its middle by up to `sag` m.
fn sagged(base: &[f32], airborne: &[bool], sag: f32) -> Vec<f32> {
    let mut out = base.to_vec();
    if sag <= 0.0 {
        return out;
    }
    let mut k = 0;
    while k < airborne.len() {
        if !airborne[k] {
            k += 1;
            continue;
        }
        let a = k;
        while k < airborne.len() && airborne[k] {
            k += 1;
        }
        let n = (k - a) as f32;
        for (j, h) in out[a..k].iter_mut().enumerate() {
            let t = (j as f32 + 0.5) / n;
            *h -= sag * (4.0 * t * (1.0 - t));
        }
    }
    out
}

/// Turn the fine line into as few segments as will still follow it: a run is
/// extended while it stays within 0.3 m of the points it covers, in plan and
/// in height, and does not change between ground and air.
#[allow(clippy::too_many_arguments)]
fn emit(cx: &mut EventCtx, line: &[Vec2], base: &[f32], airborne: &[bool], skip: &[bool], kit_ix: usize, kit: &Kit, flight: &[bool]) -> usize {
    let span_ix = kit.span.unwrap_or(kit_ix);
    let decked_kit = |fly: bool| if fly { span_ix } else { kit_ix };
    let mut out: Vec<Seg> = Vec::new();
    let mut s0 = 0.0f32;
    let mut a = 0usize;
    let mut k = 1usize;
    while a + 1 < line.len() {
        if skip[a] {
            s0 += line[a].distance(line[a + 1]);
            a += 1;
            k = a + 1;
            continue;
        }
        let fly = airborne[a];
        // Extend while the straight line from `a` still describes the points.
        while k + 1 < line.len() {
            let n = k + 1;
            // A stair breaks where a flight gives way to a gentle stretch.
            if airborne[n] != fly || skip[n] || flight[n] != flight[a] || line[a].distance(line[n]) > 32.0 {
                break;
            }
            let (pa, pb) = (line[a], line[n]);
            let (ya, yb) = (base[a], base[n]);
            let ab = pb - pa;
            let l2 = ab.length_squared().max(1e-6);
            let ok = (a..=n).all(|j| {
                let t = ((line[j] - pa).dot(ab) / l2).clamp(0.0, 1.0);
                line[j].distance(pa + ab * t) < 0.3 && (base[j] - (ya + (yb - ya) * t)).abs() < 0.3
            });
            if !ok {
                break;
            }
            k = n;
        }
        let len = line[a].distance(line[k]);
        out.push(Seg {
            a: Vec3::new(line[a].x, base[a], line[a].y),
            b: Vec3::new(line[k].x, base[k], line[k].y),
            kit: decked_kit(fly) as u16,
            s0,
            // A ground run of a decked kit still needs its slab: only a
            // graded line lets the land be the surface.
            decked: fly || kit.ground != Ground::Grade,
            stair: flight[a],
        });
        s0 += len;
        a = k;
        k = a + 1;
    }
    let n = out.len();
    cx.state.get::<Ribbons>().segs.extend(out);
    n
}

/// Supports under the stretches that stand clear of the ground.
fn piers(cx: &mut EventCtx, line: &[Vec2], base: &[f32], airborne: &[bool], kit: &Kit) -> usize {
    let Some(p) = kit.piers else { return 0 };
    let mut out = Vec::new();
    let mut since = p.every;
    let mut walked = 0.0f32;
    for k in 0..line.len() {
        if k > 0 {
            let d = line[k - 1].distance(line[k]);
            walked += d;
            since += d;
        }
        if !airborne[k] || since < p.every {
            continue;
        }
        let g = cx.f.height(line[k].x, line[k].y);
        if base[k] - g < p.min_drop {
            continue;
        }
        out.push(Pier {
            at: line[k],
            r: p.radius,
            top: base[k] - kit.drop,
            mat: p.mat,
        });
        since = 0.0;
    }
    let _ = walked;
    let n = out.len();
    cx.state.get::<Ribbons>().piers.extend(out);
    n
}

/// An apron where lines meet: the surface stamped over a disc so the corners
/// of two carriageways join instead of crossing.
pub fn junction(cx: &mut EventCtx, at: Vec2, r: f32, mat: Mat) {
    let base = cx.f.height(at.x, at.y);
    let cause = cx.cause;
    crate::world::chronicle::geom::each_near(&mut cx.f, at, r + 3.0, |f: &mut Fields, i, d, _| {
        if f.water[i] == 1 {
            return;
        }
        if d <= r {
            f.h[i] = base;
            f.surface[i] = mat;
            f.occupied[i] = true;
            f.water[i] = 3;
            f.cliff[i] = 0.0;
            f.cause[i] = cause;
        } else {
            let t = crate::world::noise::smoothstep(r + 3.0, r, d);
            f.h[i] += (base - f.h[i]) * t;
            f.cliff[i] *= 1.0 - t;
        }
    });
}

/// A junction apron tilted to meet the graded road ends round it: a plane
/// fitted through their heights (level at the ground's height with none).
pub fn junction_fit(cx: &mut EventCtx, at: Vec2, r: f32, mat: Mat, ends: &[Vec2]) {
    let hs: Vec<(Vec2, f32)> = ends.iter().map(|&e| (e - at, cx.f.height(e.x, e.y))).collect();
    let (base, grad) = match hs.len() {
        0 => (cx.f.height(at.x, at.y), Vec2::ZERO),
        1 => (hs[0].1, Vec2::ZERO),
        _ => {
            // Least squares for h = base + grad . d.
            let n = hs.len() as f32;
            let md = hs.iter().map(|h| h.0).sum::<Vec2>() / n;
            let mh = hs.iter().map(|h| h.1).sum::<f32>() / n;
            let (mut sxx, mut sxy, mut syy, mut sxh, mut syh) = (0.0, 0.0, 0.0, 0.0, 0.0);
            for &(d, h) in &hs {
                let (x, y, z) = (d.x - md.x, d.y - md.y, h - mh);
                sxx += x * x;
                sxy += x * y;
                syy += y * y;
                sxh += x * z;
                syh += y * z;
            }
            let det = sxx * syy - sxy * sxy;
            let grad = if det.abs() > 1e-3 {
                Vec2::new((sxh * syy - syh * sxy) / det, (syh * sxx - sxh * sxy) / det)
            } else if sxx + syy > 1e-3 {
                // The ends in a line: slope along it only.
                let dir = if sxx >= syy { Vec2::X } else { Vec2::Y };
                let s = if sxx >= syy { sxh / sxx } else { syh / syy };
                dir * s
            } else {
                Vec2::ZERO
            };
            // No steeper than a road would climb.
            let grad = grad.clamp_length_max(0.15);
            (mh - grad.dot(md), grad)
        }
    };
    let cause = cx.cause;
    crate::world::chronicle::geom::each_near(&mut cx.f, at, r + 3.0, |f: &mut Fields, i, d, q| {
        if f.water[i] == 1 {
            return;
        }
        let target = base + grad.dot(q - at);
        if d <= r {
            f.h[i] = target;
            f.surface[i] = mat;
            f.occupied[i] = true;
            f.water[i] = 3;
            f.cliff[i] = 0.0;
            f.cause[i] = cause;
        } else {
            let t = crate::world::noise::smoothstep(r + 3.0, r, d);
            f.h[i] += (target - f.h[i]) * t;
            f.cliff[i] *= 1.0 - t;
        }
    });
}
