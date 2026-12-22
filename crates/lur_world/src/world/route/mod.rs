//! The routing engine: lines through a world and what is built along them.
//!
//! - `kit.rs` — a cross-section and what repeats along it, from `library/kits`.
//! - `ribbon.rs` — a 3D polyline plus a kit, drawn per voxel column.
//! - `cost.rs` — finding a line across the land.
//! - `over.rs` — where a road leaves the land: bridges over water.
//! - `plan.rs` — settlement layouts laid out on a network.
//!
//! The chronicle events `ribbon`, `route`, `network` and `village` are the
//! front doors; everything they share lives here.

pub mod cost;
pub mod kit;
pub mod over;
pub mod plan;
pub mod ribbon;
pub mod stair;

use crate::world::fields::Water;
use crate::world::material::Mat;
use crate::world::chronicle::geom::{grade_strip, grade_strip_except, seg_foot_e6, smoothed_ground, Strip, GAP};
use crate::world::chronicle::EventCtx;
use crate::world::fields::Fields;
use glam::{Vec2, Vec3};
use kit::{Ground, Kit};
use ribbon::{Pier, Ribbons, Seg};

/// A stair's end within this many metres of a road, a street, a deck or
/// another path takes its height from it (`end_height`).
const STAIR_JOIN: f32 = 6.0;
/// ...when its height is within this many metres of the stair's own there.
const STAIR_JOIN_RISE: f32 = 1.5;

/// A deck standing this far over the ground leaves it to grow: a canopy
/// walk 20 m up should not strip the ferns off the forest floor under it.
/// Lower decks (a boardwalk, a jetty) still take their ground.
pub const HIGH_DECK: f32 = 6.0;

/// The kits a world has resolved so far, by name, so each is built once.
#[derive(Default)]
pub struct Kits(pub Vec<(String, usize)>);

/// The kits being resolved now, outermost first.
#[derive(Default)]
struct Resolving(Vec<String>);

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
    // Kits that name each other by `span` or `ends` would never finish.
    if cx.state.get::<Resolving>().0.iter().any(|n| n == name) {
        cx.warnings.push(format!("kit {name} leads back to itself by `span` or `ends`"));
        return None;
    }
    cx.state.get::<Resolving>().0.push(name.to_string());
    let mut warnings = Vec::new();
    let mut k = Kit::build(&def, cx.lib, &mut |w| warnings.push(w));
    cx.warnings.extend(warnings);
    // Resolve the span kit first: it lands at a lower index.
    let span = match &def.span {
        Some(s) if s != name => kit_index(cx, s),
        _ => None,
    };
    k.span = span;
    if let Some(drop) = def.guard_drop.filter(|_| k.ground == Ground::Grade) {
        let mut open = k.clone();
        open.rails.clear();
        open.posts.clear();
        let r = cx.state.get::<Ribbons>();
        r.kits.push(open);
        k.guard = Some((drop, r.kits.len() - 1));
    }
    if let Some(e) = def.ends.as_ref().filter(|e| e.kit != name) {
        k.ends = kit_index(cx, &e.kit).map(|ix| (ix, e.long.max(0.25), e.inset));
    }
    let r = cx.state.get::<Ribbons>();
    r.kits.push(k);
    let ix = r.kits.len() - 1;
    cx.state.get::<Kits>().0.push((name.to_string(), ix));
    cx.state.get::<Resolving>().0.pop();
    Some(ix)
}

/// A stair kit for a town's stepped lane, made on the spot and kept by its
/// name: `width` m of treads of `tread` (solid under them too), risers of
/// `riser`, and the lane's `surface` where it is not stepped.
pub fn steps_kit(cx: &mut EventCtx, width: f32, surface: &str, tread: &str, riser: f32) -> Option<usize> {
    let name = format!("town steps {surface}/{tread} {width:.2}");
    if let Some(&(_, k)) = cx.state.get::<Kits>().0.iter().find(|(n, _)| *n == name) {
        return Some(k);
    }
    let def: kit::KitDef = serde_json::from_value(serde_json::json!({
        "name": name, "ground": "grade", "width": width, "mat": surface, "margin": 0.0,
        "deck": {"thick": 0.5, "mat": tread}, "steps": riser
    }))
    .ok()?;
    let mut warnings = Vec::new();
    let k = Kit::build(&def, cx.lib, &mut |w| warnings.push(w));
    cx.warnings.extend(warnings);
    let r = cx.state.get::<Ribbons>();
    r.kits.push(k);
    let ix = r.kits.len() - 1;
    cx.state.get::<Kits>().0.push((name, ix));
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
    lay_inner(cx, line, kit_ix, smooth, heights, Held::default())
}

/// A level line at `y` m (absolute) from inside one cliff or rock tower to
/// inside another, trimmed to where the two faces look at each other: each
/// end is left `bear` m into the rock behind its face at the height of the
/// deck and of a person on it. None when there is no open run between.
pub fn between_rock(cx: &mut EventCtx, line: &[Vec2], y: f32, bear: f32) -> Option<Vec<Vec2>> {
    let mut pts = vec![line[0]];
    for w in line.windows(2) {
        let n = (w[0].distance(w[1]) / 0.5).ceil().max(1.0) as usize;
        pts.extend((1..=n).map(|j| w[0].lerp(w[1], j as f32 / n as f32)));
    }
    let towers = std::mem::take(&mut cx.state.get::<crate::world::chronicle::Towers>().0);
    let f = &cx.f;
    // A tower raises the height field to its top, whatever it does lower
    // down: under it, its own volume and the ground it stands on say.
    let rock = |p: Vec2| {
        let ground = towers.iter().filter_map(|t| t.under_at(p.x, p.y)).fold(f.height(p.x, p.y), f32::min);
        ground >= y - 0.5 || towers.iter().any(|t| [-0.75, 1.0].iter().any(|dy| t.inside(Vec3::new(p.x, y + dy, p.y))))
    };
    let hard: Vec<bool> = pts.iter().map(|&p| rock(p)).collect();
    cx.state.get::<crate::world::chronicle::Towers>().0 = towers;
    // The longest open run is the gap; its two sides are the faces.
    let (mut best, mut k) = ((0usize, 0usize), 0);
    while k < hard.len() {
        let a = k;
        while k < hard.len() && !hard[k] {
            k += 1;
        }
        if k - a > best.1 - best.0 {
            best = (a, k);
        }
        k += 1;
    }
    let (a, b) = best;
    if b - a < 2 {
        return None;
    }
    let back = (bear / 0.5).ceil() as usize;
    Some(pts[a.saturating_sub(back)..(b + back).min(pts.len())].to_vec())
}

/// Hold stretches of a line at given heights: `base` is its surface point by
/// point (absolute), the line's points any distance apart. What `road`,
/// `route` and `ribbon` do with `level`.
pub fn hold_level(cx: &mut EventCtx, line: &[Vec2], base: &mut [f32], level: &[Level]) -> Result<(), String> {
    let mut along = vec![0.0f32; line.len()];
    for k in 1..line.len() {
        along[k] = along[k - 1] + line[k - 1].distance(line[k]);
    }
    for lv in level {
        let at = cx.pos(&lv.at)?;
        let y = cx.f.sea + lv.height;
        let Some(k0) = (0..line.len()).min_by(|&a, &b| line[a].distance_squared(at).total_cmp(&line[b].distance_squared(at))) else {
            continue;
        };
        let half = lv.length * 0.5;
        for (h, a) in base.iter_mut().zip(&along) {
            let s = (a - along[k0]).abs();
            if s <= half {
                *h = y;
            } else if s < half + lv.ease {
                let t = crate::world::noise::smoothstep(0.0, 1.0, (s - half) / lv.ease);
                *h = y + (*h - y) * t;
            }
        }
    }
    Ok(())
}

/// `length` m of a line centred on its point nearest `at`, its surface
/// `height` m above the sea, easing back to the line's own grade over
/// `ease` m beyond each end: a deck the road must meet at both ends.
#[derive(serde::Deserialize, Debug, Clone)]
pub struct Level {
    pub at: crate::world::fields::Pos,
    pub length: f32,
    pub height: f32,
    #[serde(default = "default_ease")]
    pub ease: f32,
    /// A bridge placed by another event carries this stretch: the road is
    /// graded up to it and draws nothing of its own there.
    #[serde(default)]
    pub open: bool,
}

/// What `lay_inner` is told about a line beyond its heights.
#[derive(Clone, Default)]
pub struct Held {
    /// A deck's ends are not carried on to the land (`lay_bridge` does it).
    pub alone: bool,
    /// Points on a deck whatever the ground under them (`over::graded`);
    /// empty: none.
    pub deck: Vec<bool>,
    /// Points where something else carries the line (`Level::open`).
    pub open: Vec<bool>,
}

fn default_ease() -> f32 {
    40.0
}

/// A line's points about a metre apart, as a graded line is laid.
pub fn by_metre(line: &[Vec2]) -> Vec<Vec2> {
    let mut pts = vec![line[0]];
    for w in line.windows(2) {
        let n = w[0].distance(w[1]).ceil().max(1.0) as usize;
        pts.extend((1..=n).map(|j| w[0].lerp(w[1], j as f32 / n as f32)));
    }
    pts
}

/// Lay a graded line that follows the land except where `level` holds it.
pub fn lay_level(cx: &mut EventCtx, line: &[Vec2], kit_ix: usize, smooth: f32, level: &[Level]) -> Result<Laid, String> {
    let kit = cx.state.get::<Ribbons>().kits[kit_ix].clone();
    let mut keep = Vec::new();
    for lv in level.iter().filter(|l| l.open) {
        keep.push((cx.pos(&lv.at)?, lv.length * 0.5));
    }
    let mut g = grade_of(cx, &by_metre(line), &kit, smooth, &keep);
    hold_level(cx, &g.line, &mut g.base, level)?;
    let open = g.line.iter().map(|p| keep.iter().any(|&(at, r)| p.distance(at) <= r)).collect();
    Ok(lay_inner(cx, &g.line, kit_ix, 0.0, Some(g.base), Held { deck: g.deck, open, alone: false }))
}

/// A graded kit's line and grade over the land and the water
/// (`over::graded`); within the circles `keep` something else carries it.
fn grade_of(cx: &mut EventCtx, line: &[Vec2], kit: &Kit, smooth: f32, keep: &[(Vec2, f32)]) -> over::Graded {
    let slab = kit.span.map_or(kit.deck_thick, |k| cx.state.get::<Ribbons>().kits[k].deck_thick);
    let over = kit.over_water.map(|clear| over::Over { clear, slab, ford: kit.ford, max_span: kit.max_span, keep: keep.to_vec() });
    over::graded(&cx.f, line, smooth, over, kit.half)
}

/// The most a bridge's lower bank is built up to meet its deck, metres.
/// Past this the higher bank is cut for the rest.
pub const SEAT_FILL: f32 = 3.5;

/// The deck height for a bridge set on its banks, from the ground off each
/// tip: level with the higher bank, so that end is never sunk in a cutting,
/// and the lower bank gets a walled approach. Where the banks differ by more
/// than `SEAT_FILL` the deck stands that far over the lower one.
pub fn seat_height(ground: &[f32]) -> f32 {
    let hi = ground.iter().copied().fold(f32::MIN, f32::max);
    let lo = ground.iter().copied().fold(f32::MAX, f32::min);
    hi.min(lo + SEAT_FILL)
}

/// The ground just off a deck's `tip`: the mean height over the 0.5 to 3 m
/// beyond it toward `out`, across `half` m each side, of cells that are not
/// water. None if all are.
pub fn ground_off(f: &Fields, tip: Vec2, out: Vec2, half: f32) -> Option<f32> {
    let side = Vec2::new(-out.y, out.x);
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
    (n > 0).then(|| sum / n as f32)
}

/// Lay a deck kit's line as a bridge from bank to bank, level at `y` m
/// (absolute; None: seated on its banks, `seat_height`). At each end the
/// bank is graded to the deck over a short ramp, surfaced like the road that
/// is carried on to it and walled with the kit's `abutment` stone, as a
/// placed bridge's is. With `bear` the line is first trimmed to the open run
/// between the two banks at the deck's height (`between_rock`). Returns the
/// deck's height, and warns where an end is left over a drop.
pub fn lay_bridge(cx: &mut EventCtx, line: &[Vec2], kit_ix: usize, y: Option<f32>, bear: Option<f32>) -> (Laid, f32) {
    let kit = cx.state.get::<Ribbons>().kits[kit_ix].clone();
    let n = line.len();
    let out = |l: &[Vec2], e: usize| if e == 0 { (l[0] - l[1]).normalize_or_zero() } else { (l[l.len() - 1] - l[l.len() - 2]).normalize_or_zero() };
    let y = y.unwrap_or_else(|| {
        let gs: Vec<f32> = (0..2).filter_map(|e| ground_off(&cx.f, line[if e == 0 { 0 } else { n - 1 }], out(line, e), kit.half)).collect();
        if gs.is_empty() { cx.f.sea + kit.lift } else { seat_height(&gs) }
    });
    let mut trimmed = None;
    if let Some(b) = bear {
        trimmed = between_rock(cx, line, y, b);
        if trimmed.is_none() {
            cx.warnings.push(format!("bridge {} at {:.0},{:.0}: no gap between rock at {:.0} m", kit.name, line[0].x, line[0].y, y - cx.f.sea));
        }
    }
    let line = trimmed.as_deref().unwrap_or(line);
    // The banks before the deck, which marks the ground under its ends taken.
    let n = line.len();
    let mut banks = Vec::new();
    for e in 0..2 {
        let (tip, out) = (line[if e == 0 { 0 } else { n - 1 }], out(line, e));
        let g = ground_off(&cx.f, tip, out, kit.half);
        let made = if g.is_some_and(|g| (g - y).abs() <= 5.0) { landing(cx, tip, out, y, kit.half, true) } else { None };
        banks.push((g, made));
    }
    let laid = lay_inner(cx, line, kit_ix, 0.0, Some(vec![y; line.len()]), Held { alone: true, ..Held::default() });
    let length = laid.length;
    let mut audit = Vec::new();
    for (e, (g, landing)) in banks.into_iter().enumerate() {
        let (tip, out) = (line[if e == 0 { 0 } else { n - 1 }], out(line, e));
        audit.push(crate::world::crossing::PlacedEnd { at: tip, out, top: y, open: false, held: false, road: None });
        cx.state.get::<BridgeHeads>().0.push(BridgeHead { tip, out, half: kit.half });
        let Some(g) = g else {
            audit[e].open = true;
            cx.warnings.push(format!("bridge {} at {:.0},{:.0}: an end stands in the water", kit.name, tip.x, tip.y));
            continue;
        };
        let Some(landing) = landing else {
            cx.warnings.push(format!("bridge {} at {:.0},{:.0}: an end is left {:.1} m off the ground", kit.name, tip.x, tip.y, y - g));
            continue;
        };
        cx.state.get::<crate::world::crossing::Crossings>().joined = None;
        let joined = join_road(cx, tip, out, y);
        audit[e].held = true;
        audit[e].road = cx.state.get::<crate::world::crossing::Crossings>().joined.take();
        let surface = joined.map_or(kit.mat, |j| j.1);
        let face = if kit.abutment != 0 { kit.abutment } else { crate::world::material::STONE };
        face_landing(cx, &landing, surface, face, length * 0.5);
    }
    crate::world::crossing::placed(cx, &kit.name, kit.half, audit);
    (laid, y)
}

/// Lay a line whose surface height is given point by point, metres above
/// sea level as the world measures it (absolute): a walkway climbing from
/// one platform to another, a stair wound round a trunk. Deck kits only
/// make sense here; a graded kit would cut the land to the heights given.
pub fn lay_heights(cx: &mut EventCtx, line: &[Vec2], kit_ix: usize, heights: Vec<f32>) -> Laid {
    assert_eq!(line.len(), heights.len());
    lay_inner(cx, line, kit_ix, 0.0, Some(heights), Held::default())
}

fn lay_inner(cx: &mut EventCtx, line: &[Vec2], kit_ix: usize, smooth: f32, heights: Option<Vec<f32>>, mut held: Held) -> Laid {
    if line.len() < 2 {
        return Laid {
            length: 0.0,
            segs: 0,
            spans: Vec::new(),
            piers: 0,
        };
    }
    let mut kit = cx.state.get::<Ribbons>().kits[kit_ix].clone();
    if kit.wades && heights.is_none() {
        // Each dry stretch on its own.
        let line = by_metre(line);
        let sea = cx.f.sea;
        let dry: Vec<bool> = line.iter().map(|p| cx.f.height(p.x, p.y) > sea + 0.1 && !wet(&cx.f, cx.f.idx(p.x, p.y))).collect();
        if dry.contains(&false) {
            let mut all = Laid { length: 0.0, segs: 0, spans: Vec::new(), piers: 0 };
            for (a, b) in runs(&dry) {
                if b < a + 3 {
                    continue;
                }
                let l = lay_inner(cx, &line[a..=b], kit_ix, smooth, None, Held::default());
                all.length += l.length;
                all.segs += l.segs;
                all.spans.extend(l.spans);
                all.piers += l.piers;
            }
            return all;
        }
    }
    let mut kit_ix = kit_ix;
    if kit.arches.is_some() {
        // Whole bays: this line gets a kit of its own.
        kit = kit.fitted(line.windows(2).map(|w| w[0].distance(w[1])).sum());
        let r = cx.state.get::<Ribbons>();
        r.kits.push(kit.clone());
        kit_ix = r.kits.len() - 1;
    }
    // A graded strip is cut and painted by each cell's nearest line point,
    // so points further apart than its width leave a row of discs: fill in
    // a straight line given by a few far-apart points (`curve: false`).
    let dense;
    let (line, heights) = if kit.ground == Ground::Grade && line.windows(2).any(|w| w[0].distance(w[1]) > 1.0) {
        let mut pts = vec![line[0]];
        let mut hs = heights.as_ref().map(|h| vec![h[0]]);
        // A point put in is on a deck when both its neighbours are.
        let put = |v: &mut Vec<bool>, was: &[bool], k: usize, last: bool| {
            if !was.is_empty() {
                v.push(was[k] && (last || was[k - 1]));
            }
        };
        let mut flags = Held { alone: held.alone, deck: held.deck.first().copied().into_iter().collect(), open: held.open.first().copied().into_iter().collect() };
        for k in 1..line.len() {
            let n = line[k - 1].distance(line[k]).ceil().max(1.0) as usize;
            for j in 1..=n {
                let t = j as f32 / n as f32;
                pts.push(line[k - 1].lerp(line[k], t));
                put(&mut flags.deck, &held.deck, k, j == n);
                put(&mut flags.open, &held.open, k, j == n);
                if let (Some(hs), Some(h)) = (hs.as_mut(), heights.as_ref()) {
                    hs.push(h[k - 1] + (h[k] - h[k - 1]) * t);
                }
            }
        }
        dense = pts;
        held = flags;
        (&dense[..], hs)
    } else {
        (line, heights)
    };
    let at = heights.is_some();
    // A graded kit with risers is a stair: its line hugs the ground (or
    // the heights given) and is laid out in flights and landings where it
    // climbs steeply enough.
    if kit.ground == Ground::Grade && kit.steps > 0.0 {
        return lay_stair(cx, line, kit_ix, &kit, heights);
    }
    // On the land and over the water: the line may be bent to a bridge.
    let graded;
    let (line, heights) = if kit.ground == Ground::Grade && heights.is_none() {
        graded = grade_of(cx, line, &kit, smooth, &[]);
        held.deck = graded.deck;
        (&graded.line[..], Some(graded.base))
    } else {
        (line, heights)
    };
    let on_deck = |k: usize| held.deck.get(k).copied().unwrap_or(false);
    let open = |k: usize| held.open.get(k).copied().unwrap_or(false);
    let length: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
    // The height the surface runs at, point by point.
    let base: Vec<f32> = match (heights, kit.ground) {
        (Some(h), _) => h,
        _ => match kit.ground {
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
        // A deck's last point is on the bank: the piece before it flies.
        Ground::Grade => line.iter().enumerate().map(|(k, p)| !open(k) && (cx.f.height(p.x, p.y) < base[k] - GAP || (on_deck(k) && on_deck(k + 1)))).collect(),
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
        line.iter().map(|p| cx.f.height(p.x, p.y) < sea + 0.3 || cx.f.open_water(cx.f.idx(p.x, p.y)) || heads.iter().any(|h| h.covers(*p))).collect()
    } else {
        (0..line.len()).map(open).collect()
    };
    let mut spans = Vec::new();
    if kit.ground == Ground::Grade {
        let off = vec![0.0; line.len()];
        let strip = Strip {
            width: kit.half * 2.0,
            mat: kit.mat,
            shoulder: kit.shoulder,
            margin: kit.margin,
            steps: kit.steps,
            fray: kit.fray,
        };
        // Nothing is graded under a deck, but for the bank at each end.
        let under: Vec<bool> = (0..held.deck.len()).map(|k| on_deck(k) && k > 0 && on_deck(k - 1) && on_deck(k + 1)).collect();
        spans = grade_strip_except(cx, line, &base, &off, &[], &strip, &under);
        for &(a, b) in &runs(&held.deck) {
            bank_wall(cx, line, &base, (a, b), &kit);
        }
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
    let base = sagged(line, &base, &airborne, kit.sag, kit.sag_rate);
    let mut segs = emit(cx, line, &base, &airborne, &skip, kit_ix, &kit, false, 0.0);
    if let Some((ix, long, inset)) = kit.ends {
        segs += stand_ends(cx, line, &base, ix, long, inset);
    }
    if !kit.stands.is_empty() {
        stand_along(cx, line, &base, &kit);
    }
    let pier_from = cx.state.get::<Ribbons>().piers.len();
    let piers = piers(cx, line, &base, &airborne, &kit);
    if kit.ground == Ground::Grade {
        crate::world::crossing::route_spans(cx, line, &base, &airborne, &kit, pier_from);
    }
    // A deck held at a given height (a wharf, a landing stage) that starts or
    // ends on land meets it: the ground under the deck where it is on land
    // is cut or filled to the deck, a ramp graded off its end, and the
    // nearest road or street carried on to it.
    if !held.alone && kit.ground == Ground::Deck && at && line.len() >= 2 {
        let n = line.len();
        let was: Vec<f32> = line.iter().map(|p| cx.f.height(p.x, p.y)).collect();
        for (end, step) in [(0usize, 1isize), (n - 1, -1isize)] {
            let top = base[end];
            let ground = |cx: &EventCtx, k: usize| cx.f.height(line[k].x, line[k].y);
            if ground(cx, end) < top - 0.5 {
                continue;
            }
            // Deep inside a cliff or a rock tower (a bridge between two
            // tunnels): the rock stays as it is.
            if ground(cx, end) > top + 5.0 {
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
                // Out over a drop the deck flies: the ground there as it was
                // before the deck's own fill reached under the next point.
                if next < 0 || next >= n as isize || ground(cx, next as usize) < base[next as usize] - 0.5 || was[next as usize] < base[next as usize] - GAP {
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
    // A long stone bridge is a building to what comes after it: no field
    // hangs off it and no town's road is drawn to its side.
    let bridge = kit.arches.is_some();
    if kit.half > 0.8 && kit.ground != Ground::Bore && !bridge {
        cx.state.get::<RoadLines>().0.push((line.to_vec(), kit.half));
    }
    if matches!(kit.ground, Ground::Grade | Ground::Deck) && !bridge {
        // A deck (a wharf, a boardwalk): no town's road in joins its end.
        cx.state.get::<Ways>().push(Way { deck: kit.ground == Ground::Deck, ..Way::new(line.to_vec(), kit.half) });
    }
    Laid { length, segs, spans, piers }
}

/// Water for a landing: a river or lake, or ground under the sea (the sea
/// is not flagged cell by cell). On settled water, the water that stands
/// there (`Fields::open_water`).
pub fn wet(f: &Fields, i: usize) -> bool {
    f.open_water(i) || f.h[i] < f.sea
}

/// Grade the ground where a deck lands: at `tip`, the deck's surface `top`
/// m (absolute) and `half` m wide, running off it toward `out`. The ground is
/// cut or filled to the deck from 2.5 m back under it out to the foot of a
/// ramp of about 1 in 5 (6 to 24 m), with a 3 m feather each side. Water
/// and ground already taken are left alone. Returns false, changing nothing, when the ground just off the
/// tip is all water or more than 5 m off the deck (a cliff, a canyon rim).
pub fn grade_landing(cx: &mut EventCtx, tip: Vec2, out: Vec2, top: f32, half: f32) -> bool {
    landing(cx, tip, out, top, half, false).is_some()
}

/// What `landing` graded, for `face_landing`: the ground there before.
pub struct Landing {
    tip: Vec2,
    out: Vec2,
    half: f32,
    ramp: f32,
    /// The deck's surface, metres.
    top: f32,
    /// Each cell it may have moved, and its height before.
    was: Vec<(usize, f32)>,
}

/// `grade_landing`, keeping what the ground was. `faced`: beside the deck's
/// width, fill rises no more than 1 m over the ground (a wall faces the
/// rest, `face_landing`), so the ramp is no steep wedge of bare ground.
pub fn landing(cx: &mut EventCtx, tip: Vec2, out: Vec2, top: f32, half: f32, faced: bool) -> Option<Landing> {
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
        return None;
    }
    let g = sum / n as f32;
    if (g - top).abs() > 5.0 {
        return None;
    }
    let ramp = ((g - top).abs() * 5.0).clamp(6.0, 24.0);
    let cause = cx.cause;
    let mut was = Vec::new();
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
        was.push((i, orig));
        let mut target = if s <= 0.0 { top } else { top + (orig - top) * crate::world::noise::smoothstep(0.0, ramp, s) };
        if faced && c > half + 0.5 {
            target = target.min(orig + 1.0);
        }
        f.h[i] = (orig + (target - orig) * w).max(f.bank_floor(i));
        f.cliff[i] *= 1.0 - w;
        if w > 0.5 {
            f.occupied[i] = true;
            f.cause[i] = cause;
        }
    });
    Some(Landing { tip, out, half, ramp, top, was })
}

/// Finish a faced landing once the road has joined it: its ground surfaced
/// with `top` (the road's), and wherever it stands more than 0.3 m over the
/// ground it was, a fill as wide as the deck, walled with `face` down to the
/// ground beside it. Ground beside the deck that the join raised more than
/// 1 m goes back to 1 m over what it was, so the wall shows. Under the
/// deck's end, back toward the water as far as `under` m, the water's
/// edge or `ABUT_REACH` m past where the bank falls away, an abutment of
/// `face` a metre wider than the deck each side stands from the ground to
/// just under the deck, where the bank falls away below it.
pub fn face_landing(cx: &mut EventCtx, l: &Landing, top: Mat, face: Mat, under: f32) {
    let side = Vec2::new(-l.out.y, l.out.x);
    let core = l.half + 0.5;
    let mut was_at: std::collections::HashMap<usize, f32> = std::collections::HashMap::new();
    for &(i, h0) in &l.was {
        was_at.insert(i, h0);
        let v = cx.f.centre(i) - l.tip;
        let (s, c) = (v.dot(l.out), v.dot(side).abs());
        if c > core + 0.1 {
            if cx.f.h[i] > h0 + 1.0 {
                cx.f.h[i] = h0 + 1.0;
            }
        } else if s >= 0.0 && !wet(&cx.f, i) {
            cx.f.surface[i] = top;
        }
    }
    // The fill along the centre line, a station a metre, from just under
    // the deck's end (the bridge itself stands on the rest).
    let n = (l.ramp + 0.25).ceil() as usize;
    let mut run: Vec<Vec3> = Vec::new();
    let mut decks = Vec::new();
    for j in 0..=n {
        let s = -0.25 + (l.ramp + 0.25) * j as f32 / n as f32;
        let p = l.tip + l.out * s;
        let i = cx.f.idx(p.x, p.y);
        let y = cx.f.height(p.x, p.y);
        let filled = was_at.get(&i).is_some_and(|&h0| y > h0 + 0.3);
        if filled {
            run.push(Vec3::new(p.x, y, p.y));
        }
        if !filled || j == n {
            let xz = |v: Vec3| Vec2::new(v.x, v.z);
            let m = run.len();
            let clip = if m >= 2 {
                [Some((xz(run[0]), (xz(run[1]) - xz(run[0])).normalize_or_zero())), Some((xz(run[m - 1]), (xz(run[m - 2]) - xz(run[m - 1])).normalize_or_zero()))]
            } else {
                [None; 2]
            };
            for (k, w) in run.windows(2).enumerate() {
                decks.push(crate::world::city::Deck {
                    square: [k == 0, k + 2 == run.len()],
                    clip,
                    fill: true,
                    rail: false,
                    top,
                    body: face,
                    ..crate::world::city::Deck::plain(w[0], w[1], core)
                });
            }
            run.clear();
        }
    }
    // The abutment: stations back under the deck while the bank is dry and
    // was more than half a metre under it.
    let xz = |v: Vec3| Vec2::new(v.x, v.z);
    let mut back: Vec<Vec3> = Vec::new();
    let mut s = -0.25;
    while s >= -under {
        let p = l.tip + l.out * s;
        let i = cx.f.idx(p.x, p.y);
        let g = was_at.get(&i).copied().unwrap_or(cx.f.h[i]);
        if wet(&cx.f, i) {
            break;
        }
        if g > l.top - 0.5 {
            if !back.is_empty() {
                break;
            }
            s -= 0.5;
            continue;
        }
        // An abutment holds up the end of the deck and no more: over a dry
        // cutting (a sunken lane, a gully) the two ends would otherwise run
        // on under the deck until they met and walled it shut.
        if back.first().is_some_and(|b| xz(*b).distance(p) >= ABUT_REACH) {
            break;
        }
        back.push(Vec3::new(p.x, l.top - 0.25, p.y));
        s -= 0.5;
    }
    if back.len() >= 2 {
        let m = back.len();
        let clip = [Some((xz(back[0]), (xz(back[1]) - xz(back[0])).normalize_or_zero())), Some((xz(back[m - 1]), (xz(back[m - 2]) - xz(back[m - 1])).normalize_or_zero()))];
        for (k, w) in back.windows(2).enumerate() {
            decks.push(crate::world::city::Deck {
                square: [k == 0, k + 2 == m],
                clip,
                fill: true,
                rail: false,
                top: face,
                body: face,
                ..crate::world::city::Deck::plain(w[0], w[1], core + 1.0)
            });
        }
    }
    cx.state.get::<crate::world::city::City>().decks.extend(decks);
}

/// The longest abutment under a bridge's end, metres back from where the
/// bank first falls away under the deck (`face_landing`).
pub const ABUT_REACH: f32 = 4.0;

/// How far a join runs straight off a bridge's end along its axis before it
/// turns toward the road it joins, metres.
pub const JOIN_LEAD: f32 = 6.0;

/// The line of a join from point `q` on a road running along `road` to a
/// bridge's `tip`, left toward `out`, a point about every metre: straight
/// along the bridge's axis for its last `JOIN_LEAD` m, and before that a
/// smooth curve that leaves the road square to it and comes into the
/// straight without a kink. A road that passes within the lead of the tip
/// is met by a straight line.
pub fn join_line(q: Vec2, road: Vec2, tip: Vec2, out: Vec2) -> Vec<Vec2> {
    let straight = |a: Vec2, b: Vec2| -> Vec<Vec2> {
        let n = a.distance(b).ceil().max(1.0) as usize;
        (0..=n).map(|j| a.lerp(b, j as f32 / n as f32)).collect()
    };
    let lead = tip + out * JOIN_LEAD;
    if (q - tip).dot(out) < JOIN_LEAD + 1.0 || road.length_squared() < 1e-6 {
        return straight(q, tip);
    }
    // Off the road along its normal, on the side the bridge is.
    let mut n = Vec2::new(-road.y, road.x).normalize_or_zero();
    if (lead - q).dot(n) < 0.0 {
        n = -n;
    }
    let k = q.distance(lead) * 0.4;
    let (c1, c2) = (q + n * k, lead + out * k);
    let steps = (q.distance(lead) * 1.2).ceil().max(2.0) as usize;
    let mut line: Vec<Vec2> = (0..steps)
        .map(|j| {
            let t = j as f32 / steps as f32;
            let s = 1.0 - t;
            q * (s * s * s) + c1 * (3.0 * s * s * t) + c2 * (3.0 * s * t * t) + lead * (t * t * t)
        })
        .collect();
    line.extend(straight(lead, tip));
    line
}

/// Carry the nearest road on the landing's own side (within 45 m, not back
/// across the water) on to a deck's `tip`, whose surface is `top` m and
/// which is left toward `out`: a graded route road (`network`, `route`,
/// `ribbon`) or a town street. The join leaves the deck straight along its
/// axis and curves to meet the road square to it (`join_line`), or where
/// that would cross water or a house runs straight from the road's nearest
/// point; it eases from the road's height to the deck's, holding the deck's
/// over its last few metres. A route road gets a line of its own kit, and
/// an apron where a road passing by meets it; a town street gets street
/// pieces of its own surface on ground graded to the same heights. Returns
/// the join's length and its surface.
pub fn join_road(cx: &mut EventCtx, tip: Vec2, out: Vec2, top: f32) -> Option<(f32, Mat)> {
    enum From {
        Kit(usize),
        Street(f32, Mat),
    }
    let from = tip + out;
    let lead = tip + out * JOIN_LEAD;
    // Each road: how far, the nearest point to the tip, the point the
    // curve leaves from, its height and its direction there.
    let mut cands: Vec<(f32, Vec2, Vec2, f32, Vec2, From)> = Vec::new();
    let consider = |q: Vec2, ql: Vec2, y: f32, dir: Vec2, src: From, cands: &mut Vec<(f32, Vec2, Vec2, f32, Vec2, From)>| {
        let d = q.distance(tip);
        if d <= 45.0 && (q - tip).dot(out) >= -1.0 {
            cands.push((d, q, ql, y, dir, src));
        }
    };
    let nearest = |a: Vec2, b: Vec2| {
        let (_, q, u) = seg_foot_e6(a, b, from);
        let (_, ql, _) = seg_foot_e6(a, b, lead);
        (q, ql, u)
    };
    {
        let r = cx.state.get::<Ribbons>();
        for seg in &r.segs {
            let kit = &r.kits[seg.kit as usize];
            if seg.decked || kit.ground != Ground::Grade || kit.half < 0.8 {
                continue;
            }
            let (a, b) = (Vec2::new(seg.a.x, seg.a.z), Vec2::new(seg.b.x, seg.b.z));
            let (q, ql, u) = nearest(a, b);
            consider(q, ql, seg.a.y + (seg.b.y - seg.a.y) * u, b - a, From::Kit(seg.kit as usize), &mut cands);
        }
    }
    let city = cx.state.get::<crate::world::city::City>();
    let streets: Vec<(Vec2, Vec2, f32, Mat)> = city.streets.iter().filter(|s| s.half >= 0.8).map(|s| (s.a, s.b, s.half, s.mat)).collect();
    // Building footprints near the tip, as boxes (the city is not indexed
    // until the chronicle has run).
    let houses: Vec<(Vec2, Vec2)> = city.buildings.iter().filter(|b| b.lo.distance(tip) < 120.0).map(|b| (b.lo, b.hi)).collect();
    for (a, b, half, mat) in streets {
        let (q, ql, _) = nearest(a, b);
        consider(q, ql, cx.f.height(q.x, q.y), b - a, From::Street(half, mat), &mut cands);
    }
    cands.sort_by(|a, b| a.0.total_cmp(&b.0));
    // The nearest whose join stays off the water (a road on the other side)
    // and out of the houses: curved in along the axis if it can be, else
    // straight from the nearest point.
    let f = &cx.f;
    let line_to = |q: Vec2, d: f32| -> Vec<Vec2> {
        let n = d.ceil().max(1.0) as usize;
        (0..=n).map(|j| q.lerp(tip, j as f32 / n as f32)).collect()
    };
    let clear = |line: &[Vec2]| {
        line[..line.len().saturating_sub(2)].iter().all(|p| !wet(f, f.idx(p.x, p.y)) && !houses.iter().any(|(lo, hi)| p.x > lo.x - 0.5 && p.x < hi.x + 0.5 && p.y > lo.y - 0.5 && p.y < hi.y + 0.5))
    };
    let (q, line, y, src) = cands.into_iter().find_map(|(d, q, ql, y, dir, src)| {
        if d < 1.5 {
            return Some((q, Vec::new(), y, src));
        }
        let curved = join_line(ql, dir, tip, out);
        if ql.distance(tip) <= 45.0 && clear(&curved) {
            return Some((ql, curved, y, src));
        }
        let line = line_to(q, d);
        clear(&line).then_some((q, line, y, src))
    })?;
    if line.len() < 2 {
        return None;
    }
    let along: Vec<f32> = line.iter().scan((0.0f32, line[0]), |(s, prev), p| {
        *s += prev.distance(*p);
        *prev = *p;
        Some(*s)
    }).collect();
    let d = along[along.len() - 1];
    let flat = (d * 0.3).min(3.0);
    let heights: Vec<f32> = along
        .iter()
        .map(|&s| {
            let u = (s / (d - flat).max(0.5)).min(1.0);
            y + (top - y) * crate::world::noise::smoothstep(0.0, 1.0, u)
        })
        .collect();
    let surface = match src {
        From::Kit(kit) => {
            let r = cx.state.get::<Ribbons>();
            let (half, mat) = (r.kits[kit].half, r.kits[kit].mat);
            // The road ends there if exactly one piece has an end at that point.
            let end = r.segs.iter().filter(|s| [s.a, s.b].iter().any(|e| Vec2::new(e.x, e.z).distance(q) < 0.6)).count() == 1;
            lay_heights(cx, &line, kit, heights);
            if !end {
                junction(cx, q, half + 1.5, mat);
            }
            mat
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
            let last = line.len() - 2;
            let city = cx.state.get::<crate::world::city::City>();
            for (j, w) in line.windows(2).enumerate() {
                city.streets.push(crate::world::city::Street {
                    a: w[0],
                    b: w[1],
                    half,
                    strip: 0.0,
                    walk: 0.0,
                    half_b: half,
                    walk_b: 0.0,
                    mat,
                    square_a: false,
                    square_b: j == last,
                });
            }
            mat
        }
    };
    cx.state.get::<crate::world::crossing::Crossings>().joined = Some(line);
    Some((d, surface))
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

/// Every way laid so far, of any width: a route or network link of any kit
/// on the ground or on a deck, a ribbon, a `road`, a `path`, a town's roads
/// out. What a plan 2 town joins its roads in to and what the exits check
/// measures against (`town::exits`). `RoadLines` stays as it was for the
/// events that read it.
#[derive(Default, Clone)]
pub struct Ways(pub Vec<Way>);

#[derive(Clone, Debug)]
pub struct Way {
    pub pts: Vec<Vec2>,
    pub half: f32,
    /// Its half width at each end (a town road tapered to the road it
    /// meets, a route's apron at a town's exit); else `half`.
    pub ends: [f32; 2],
    /// The plan 2 town it is a road out of.
    pub town: Option<String>,
    /// A deck kit's line (a wharf, a boardwalk).
    pub deck: bool,
}

impl Way {
    pub fn new(pts: Vec<Vec2>, half: f32) -> Way {
        Way { pts, half, ends: [half; 2], town: None, deck: false }
    }
}

impl Ways {
    pub fn push(&mut self, w: Way) -> usize {
        self.0.push(w);
        self.0.len() - 1
    }
}

impl crate::world::chronicle::EventState for Ways {}

/// A line that leaves `start` straight along `dir` for `JOIN_LEAD` m, then
/// curves into `rest` (a line from about there on) without a kink, meeting
/// it `reach` m along with its heading there; points about `step` m apart.
/// A road out of a town carries the street's line on this way.
pub fn lead_line(start: Vec2, dir: Vec2, rest: &[Vec2], reach: f32, step: f32) -> Vec<Vec2> {
    let straight = |a: Vec2, b: Vec2, out: &mut Vec<Vec2>| {
        let n = (a.distance(b) / step).ceil().max(1.0) as usize;
        out.extend((1..=n).map(|j| a.lerp(b, j as f32 / n as f32)));
    };
    let lead = start + dir * JOIN_LEAD;
    let mut out = vec![start];
    straight(start, lead, &mut out);
    if rest.len() < 2 {
        if let Some(&e) = rest.last() {
            straight(lead, e, &mut out);
        }
        return out;
    }
    let n = rest.len();
    let mut j = n - 1;
    let mut s = 0.0;
    for k in 1..n {
        s += rest[k - 1].distance(rest[k]);
        if s >= reach && rest[k].distance(lead) >= reach * 0.5 {
            j = k;
            break;
        }
    }
    let m = rest[j];
    let tj = (rest[(j + 1).min(n - 1)] - rest[j - 1]).normalize_or_zero();
    let k = lead.distance(m) * 0.4;
    let (c1, c2) = (lead + dir * k, m - tj * k);
    let steps = (lead.distance(m) * 1.3 / step).ceil().max(2.0) as usize;
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        let u = 1.0 - t;
        out.push(lead * (u * u * u) + c1 * (3.0 * u * u * t) + c2 * (3.0 * u * t * t) + m * (t * t * t));
    }
    out.extend_from_slice(&rest[j + 1..]);
    out
}

/// How far a road laid from a town's exit eases from the street's height
/// to its own grade, metres.
const EXIT_EASE: f32 = 20.0;

/// The length a taper from one whole width to another needs: no more than
/// 0.5 m of whole width per 4 m, and at least 12 m.
pub fn taper_len(from_half: f32, to_half: f32) -> f32 {
    ((from_half - to_half).abs() * 2.0 * 8.0).max(12.0)
}

/// Hold a way's heights `h` (at `s` m from a join at `at`, heading away
/// along `dir`) to the surface it meets there, read from `height`: its
/// height at the join and its rise over the 2 m behind it carried on, easing
/// into the way's own grade over `reach` m. So the two share one height and
/// one grade across the join.
pub fn hold_to_join(h: &mut [f32], s: &[f32], at: Vec2, dir: Vec2, height: &dyn Fn(Vec2) -> f32, reach: f32) {
    let Some(e) = (0..s.len()).min_by(|&a, &b| s[a].total_cmp(&s[b])) else { return };
    let y = height(at);
    let g = (y - height(at - dir * 2.0)) / 2.0;
    // The way's own grade over its first 2 m.
    let own = (0..s.len()).filter(|&k| s[k] >= 2.0).min_by(|&a, &b| s[a].total_cmp(&s[b])).map_or(0.0, |k| (h[k] - h[e]) / s[k].max(0.1));
    let dh = y - h[e];
    for k in 0..s.len() {
        if s[k] < reach {
            h[k] += (dh + s[k] * (g - own)) * (1.0 - crate::world::noise::smoothstep(0.0, 1.0, s[k] / reach));
        }
    }
}

/// Lay a route whose ends may start at a town's exit (`ends`: the street's
/// half width there, for each end that does). Such an end starts at the
/// height the street was graded to there, easing to the route's own grade
/// over `EXIT_EASE` m, and where the widths differ an apron of the route's
/// surface tapers from the street's width to the route's (`taper_apron`).
pub fn lay_from_exits(cx: &mut EventCtx, line: &[Vec2], kit_ix: usize, smooth: f32, ends: [Option<f32>; 2]) -> Laid {
    let kit = cx.state.get::<Ribbons>().kits[kit_ix].clone();
    if ends == [None, None] || kit.ground != Ground::Grade || line.len() < 2 {
        return lay(cx, line, kit_ix, smooth);
    }
    // A point a metre, as `lay_inner` would make it, so the heights given
    // match the line it grades.
    let mut pts = by_metre(line);
    let mut deck = Vec::new();
    let mut graded = Vec::new();
    if kit.steps <= 0.0 {
        let g = grade_of(cx, &pts, &kit, smooth, &[]);
        (pts, graded, deck) = (g.line, g.base, g.deck);
    }
    let n = pts.len();
    let mut along = vec![0.0f32; n];
    for k in 1..n {
        along[k] = along[k - 1] + pts[k - 1].distance(pts[k]);
    }
    let len = along[n - 1];
    // A stair holds its own ends to the street (`lay_stair`); its apron
    // takes the heights it was laid at.
    let laid_stair = (kit.steps > 0.0).then(|| lay(cx, &pts, kit_ix, smooth));
    let mut base = if laid_stair.is_some() { pts.iter().map(|p| cx.f.height(p.x, p.y)).collect() } else { graded };
    for (e, half) in ends.iter().enumerate() {
        if half.is_none() || laid_stair.is_some() {
            continue;
        }
        let end = if e == 0 { 0 } else { n - 1 };
        let s: Vec<f32> = (0..n).map(|k| if e == 0 { along[k] } else { len - along[k] }).collect();
        let f = &cx.f;
        hold_to_join(&mut base, &s, pts[end], (pts[if e == 0 { 2.min(n - 1) } else { n.saturating_sub(3) }] - pts[end]).normalize_or_zero(), &|p| f.height(p.x, p.y), EXIT_EASE);
    }
    let laid = match laid_stair {
        Some(l) => l,
        None => lay_inner(cx, &pts, kit_ix, smooth, Some(base.clone()), Held { deck, ..Held::default() }),
    };
    let mut info = [kit.half; 2];
    for (e, half) in ends.iter().enumerate() {
        let Some(h) = *half else { continue };
        if (h - kit.half).abs() > 0.05 {
            taper_apron(cx, &pts, &base, e == 1, h, kit.half, kit.mat);
        }
        info[e] = h;
    }
    if let Some(w) = cx.state.get::<Ways>().0.last_mut() {
        w.ends = info;
    }
    laid
}

/// An apron of `mat` at one end of a road (`line`, a point a metre, with
/// its surface `heights`): `from` m half wide at the end, changing evenly
/// to `to` over `taper_len`, graded to the road's heights with a 2 m
/// feather. Nothing behind the end is touched.
pub fn taper_apron(cx: &mut EventCtx, line: &[Vec2], heights: &[f32], last: bool, from: f32, to: f32, mat: Mat) {
    let (pts, hs): (Vec<Vec2>, Vec<f32>) = if last { (line.iter().rev().copied().collect(), heights.iter().rev().copied().collect()) } else { (line.to_vec(), heights.to_vec()) };
    let l = taper_len(from, to);
    let mut st = vec![0.0f32];
    let mut k = 1;
    while k < pts.len() && st[k - 1] < l + 1.0 {
        st.push(st[k - 1] + pts[k - 1].distance(pts[k]));
        k += 1;
    }
    let m = st.len();
    if m < 2 {
        return;
    }
    let half_at = |s: f32| from + (to - from) * (s / l).clamp(0.0, 1.0);
    let wide = from.max(to) + 2.5;
    let (mut lo, mut hi) = (pts[0], pts[0]);
    for p in &pts[..m] {
        lo = lo.min(*p);
        hi = hi.max(*p);
    }
    let (lo, hi) = (lo - Vec2::splat(wide), hi + Vec2::splat(wide));
    let back = (pts[1] - pts[0]).normalize_or_zero();
    let cause = cx.cause;
    let f = &mut cx.f;
    for z in (lo.y.max(0.0) as usize)..=(hi.y.min(f.size - 1.0) as usize) {
        for x in (lo.x.max(0.0) as usize)..=(hi.x.min(f.size - 1.0) as usize) {
            let i = z * f.n + x;
            let p = f.centre(i);
            if f.open_water(i) || (p - pts[0]).dot(back) < 0.0 {
                continue;
            }
            let mut best = (f32::MAX, 0.0f32, 0.0f32);
            for j in 0..m - 1 {
                let (d, _, t) = seg_foot_e6(pts[j], pts[j + 1], p);
                if d < best.0 {
                    best = (d, st[j] + (st[j + 1] - st[j]) * t, hs[j] + (hs[j + 1] - hs[j]) * t);
                }
            }
            let (d, s, y) = best;
            if s > l {
                continue;
            }
            let h = half_at(s);
            if d <= h {
                f.h[i] = y.max(f.bank_floor(i));
                f.surface[i] = mat;
                f.occupied[i] = true;
                f.water[i] = Water::Path;
                f.cliff[i] = 0.0;
                f.cause[i] = cause;
            } else if d <= h + 2.0 && !f.occupied[i] {
                let w = crate::world::noise::smoothstep(h + 2.0, h, d);
                f.h[i] += (y - f.h[i]) * w;
                f.cliff[i] *= 1.0 - w;
            }
        }
    }
}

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

/// The height a stair kit's line wants along `line`, `half` m each side of
/// it: the ground lightly smoothed so the flights run even, but never more
/// than half a metre over the ground at its middle, nor a quarter over the
/// lower of its two edges, so across a steep hillside the whole tread is
/// cut in and the uphill side stands as a wall. `stair::lay_out` makes
/// flights and landings of it.
pub fn stair_ground(f: &Fields, line: &[Vec2], half: f32) -> Vec<f32> {
    let n = line.len();
    let smooth = crate::world::chronicle::geom::smoothed_ground(f, line, 6.0, false);
    (0..n)
        .map(|k| {
            let p = line[k];
            let dir = (line[(k + 1).min(n - 1)] - line[k.saturating_sub(1)]).normalize_or_zero();
            let left = Vec2::new(dir.y, -dir.x) * half;
            let edge = f.height(p.x + left.x, p.y + left.y).min(f.height(p.x - left.x, p.y - left.y));
            smooth[k].min(f.height(p.x, p.y) + 0.5).min(edge + 0.25)
        })
        .collect()
}

/// The surface height of the nearest thing laid before within `STAIR_JOIN`
/// m of `p`, measured from its edge: a road or path (a ribbon on the ground
/// or a deck), a town street or a deck. What a stair's end meets.
fn end_height(cx: &mut EventCtx, p: Vec2) -> Option<f32> {
    let mut best: Option<(f32, f32)> = None;
    let mut take = |d: f32, y: f32| {
        if d <= STAIR_JOIN && best.is_none_or(|b| d < b.0) {
            best = Some((d, y));
        }
    };
    {
        let r = cx.state.get::<Ribbons>();
        for seg in &r.segs {
            let kit = &r.kits[seg.kit as usize];
            if !matches!(kit.ground, Ground::Grade | Ground::Deck) || kit.half <= 0.0 {
                continue;
            }
            let (a, b) = (Vec2::new(seg.a.x, seg.a.z), Vec2::new(seg.b.x, seg.b.z));
            let (d, _, t) = seg_foot_e6(a, b, p);
            let len = a.distance(b);
            let y = if seg.stair { stair::tread_height(seg.a.y, seg.b.y, len, kit.steps, t * len) } else { seg.a.y + (seg.b.y - seg.a.y) * t };
            take((d - kit.half).max(0.0), y);
        }
    }
    let city = cx.state.get::<crate::world::city::City>();
    let streets: Vec<(f32, Vec2)> = city.streets.iter().map(|s| {
        let (d, q, _) = seg_foot_e6(s.a, s.b, p);
        ((d - s.half.max(s.half_b)).max(0.0), q)
    }).collect();
    let decks: Vec<(f32, f32)> = city.decks.iter().map(|dk| {
        let (a, b) = (Vec2::new(dk.a.x, dk.a.z), Vec2::new(dk.b.x, dk.b.z));
        let (d, _, t) = seg_foot_e6(a, b, p);
        ((d - dk.half_w).max(0.0), dk.a.y + (dk.b.y - dk.a.y) * t)
    }).collect();
    for (d, q) in streets {
        take(d, cx.f.height(q.x, q.y));
    }
    for (d, y) in decks {
        take(d, y);
    }
    best.map(|b| b.1)
}

/// Lay a line of a stair kit: its heights (the ground's, or those given),
/// each end held to what it meets, laid out in ramps, flights and landings
/// (`stair::lay_out`); the ground graded to the walking line under it; and
/// a warning where a tread stands deeper under the ground it was laid on, or
/// higher over it, than the limits allow.
fn lay_stair(cx: &mut EventCtx, line: &[Vec2], kit_ix: usize, kit: &Kit, given: Option<Vec<f32>>) -> Laid {
    let n = line.len();
    let mut along = vec![0.0f32; n];
    for k in 1..n {
        along[k] = along[k - 1] + line[k - 1].distance(line[k]);
    }
    let length = along[n - 1];
    let held = given.is_none();
    let mut target = given.unwrap_or_else(|| stair_ground(&cx.f, line, kit.half));
    // Each end meets the road, street, deck or path it joins at that
    // thing's own height, eased in over the last few metres.
    if held {
        for e in 0..2 {
            let end = if e == 0 { 0 } else { n - 1 };
            let Some(y) = end_height(cx, line[end]) else { continue };
            let dh = y - target[end];
            // A deck overhead or a road down a bank is not what it meets.
            if dh.abs() > STAIR_JOIN_RISE {
                continue;
            }
            for k in 0..n {
                let d = if e == 0 { along[k] } else { length - along[k] };
                if d < STAIR_JOIN {
                    target[k] += dh * (1.0 - d / STAIR_JOIN);
                }
            }
        }
    }
    let rule = stair::Rule::route(kit.steps, kit.going);
    let pieces = stair::lay_out(line, &target, &rule);
    if !kit.cuts_deep() {
        let f = &cx.f;
        // Judged against the ground, but not within 2 m of where the line's
        // own grading already leaves it by more than a metre (a gully it
        // bridges, a bank it cuts), nor within 6 m of where it climbs
        // steeper than 1 in 1, which no stair can: the route chose that,
        // not the stair, and the stair needs room to climb out.
        let sheer = |i: usize| i + 1 < line.len() && (target[i + 1] - target[i]).abs() > line[i].distance(line[i + 1]).max(0.5);
        let judge = |q: Vec2| {
            let off = (0..line.len()).any(|i| {
                let d2 = line[i].distance_squared(q);
                (d2 <= 4.0 && (f.height(line[i].x, line[i].y) - target[i]).abs() > 1.0) || (d2 <= 36.0 && sheer(i))
            });
            if off {
                f32::NAN
            } else {
                f.height(q.x, q.y)
            }
        };
        let (cut, cut_at, fill, fill_at) = stair::worst(&pieces, kit.steps, judge);
        let when = (cx.cause, cx.year);
        if cut > stair::CUT_LIMIT + 0.05 {
            cx.warnings.push(format!(
                "route {} (event {}, year {}): stairs at {:.0},{:.0} stand {:.1} m under the ground, past the {} m limit",
                kit.name, when.0, when.1, cut_at.x, cut_at.y, cut, stair::CUT_LIMIT
            ));
        }
        if fill > stair::FILL_LIMIT + 0.05 {
            cx.warnings.push(format!(
                "route {} (event {}, year {}): stairs at {:.0},{:.0} stand {:.1} m over the ground, past the {} m limit",
                kit.name, when.0, when.1, fill_at.x, fill_at.y, fill, stair::FILL_LIMIT
            ));
        }
    }
    let (pts, hs) = stair::walking_line(&pieces, 0.5);
    let strip = Strip { width: kit.half * 2.0, mat: kit.mat, shoulder: kit.shoulder, margin: kit.margin, steps: 0.0, fray: kit.fray };
    let off = vec![0.0; pts.len()];
    let spans = grade_strip(cx, &pts, &hs, &off, &[], &strip);
    let segs = emit_pieces(cx, &pieces, kit_ix, kit, true);
    if kit.half > 0.8 {
        cx.state.get::<RoadLines>().0.push((line.to_vec(), kit.half));
    }
    cx.state.get::<Ways>().push(Way::new(line.to_vec(), kit.half));
    Laid { length, segs, spans, piers: 0 }
}

/// Emit a laid-out line as ribbon segments: each flight one stair segment,
/// each run of landings level stair segments, and each run of ramps (when
/// `ramps`; a town lane draws its own) a graded line.
pub fn emit_pieces(cx: &mut EventCtx, pieces: &[stair::Piece], kit_ix: usize, kit: &Kit, ramps: bool) -> usize {
    use stair::Kind;
    let class = |p: &stair::Piece| match p.kind {
        Kind::Ramp => 0,
        Kind::Landing => 1,
        Kind::Flight(_) => 2,
    };
    let (mut segs, mut s0, mut k) = (0, 0.0f32, 0);
    while k < pieces.len() {
        let mut j = k + 1;
        if class(&pieces[k]) != 2 {
            while j < pieces.len() && class(&pieces[j]) == class(&pieces[k]) {
                j += 1;
            }
        }
        let run = &pieces[k..j];
        let len: f32 = run.iter().map(|p| p.a.distance(p.b)).sum();
        match run[0].kind {
            Kind::Flight(_) => {
                let p = &run[0];
                cx.state.get::<Ribbons>().segs.push(Seg { a: Vec3::new(p.a.x, p.ya, p.a.y), b: Vec3::new(p.b.x, p.yb, p.b.y), kit: kit_ix as u16, s0, decked: false, stair: true, cut: [Vec2::ZERO; 2] });
                segs += 1;
            }
            Kind::Ramp if !ramps => {}
            kind => {
                let mut pts = vec![run[0].a];
                let mut hs = vec![run[0].ya];
                for p in run {
                    pts.push(p.b);
                    hs.push(p.yb);
                }
                let none = vec![false; pts.len()];
                segs += emit(cx, &pts, &hs, &none, &none, kit_ix, kit, kind == Kind::Landing, s0);
            }
        }
        s0 += len;
        k = j;
    }
    segs
}

/// A piece of kit `ix`, `long` m of the line, `inset` m in from each end:
/// what a kit's `ends` stands there, level at the line's height.
fn stand_ends(cx: &mut EventCtx, line: &[Vec2], base: &[f32], ix: usize, long: f32, inset: f32) -> usize {
    let n = line.len();
    let len: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
    // Not on a line so short that the two would stand face to face.
    if len < 2.0 * (inset + long) + 4.0 {
        return 0;
    }
    let mut put = 0;
    for e in 0..2 {
        let at = |s: f32| -> (Vec2, f32) {
            let mut left = s;
            for j in 1..n {
                let (a, b) = if e == 0 { (j - 1, j) } else { (n - j, n - 1 - j) };
                let d = line[a].distance(line[b]);
                if left <= d && d > 0.0 {
                    let t = left / d;
                    return (line[a].lerp(line[b], t), base[a] + (base[b] - base[a]) * t);
                }
                left -= d;
            }
            if e == 0 { (line[n - 1], base[n - 1]) } else { (line[0], base[0]) }
        };
        let ((a, y), (b, _)) = (at(inset), at(inset + long));
        let d = (b - a).normalize_or_zero();
        cx.state.get::<Ribbons>().segs.push(Seg { a: Vec3::new(a.x, y, a.y), b: Vec3::new(b.x, y, b.y), kit: ix as u16, s0: 0.0, decked: true, stair: false, cut: [d; 2] });
        put += 1;
    }
    put
}

/// The stretches of a line that are marked, as (first, last) points.
fn runs(on: &[bool]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut k = 0;
    while k < on.len() {
        let a = k;
        while k < on.len() && on[k] {
            k += 1;
        }
        if k > a {
            out.push((a, k - 1));
        }
        k += 1;
    }
    out
}

/// Face the two banks under a bridge a graded road is carried on (points
/// `a` to `b` of its line) with the span kit's `abutment` stone, and keep
/// later walls and fences off its ends.
fn bank_wall(cx: &mut EventCtx, line: &[Vec2], base: &[f32], (a, b): (usize, usize), kit: &Kit) {
    let (half, abutment, slab) = {
        let r = cx.state.get::<Ribbons>();
        let k = kit.span.map_or(kit, |k| &r.kits[k]);
        (k.half, k.abutment, k.deck_thick)
    };
    let len = line[a].distance(line[b]);
    // A bank that stands higher than the deck is cut away under and beside
    // it, sloping back up over 3 m.
    let under = base[a] - slab - 0.3;
    for &p in &line[a + 1..b] {
        crate::world::chronicle::geom::each_near(&mut cx.f, p, half + 4.0, |f, i, d, _| {
            let most = under + (d - half - 1.0).max(0.0) * 1.2;
            // Not the road's own surface at the deck's two ends.
            if f.h[i] > most && !wet(f, i) && f.water[i] != Water::Path {
                f.h[i] = most.max(f.bank_floor(i).min(f.h[i]));
            }
        });
    }
    for (tip, other, top) in [(line[a], line[b], base[a]), (line[b], line[a], base[b])] {
        let out = (tip - other).normalize_or_zero();
        cx.state.get::<BridgeHeads>().0.push(BridgeHead { tip, out, half });
        let face = if abutment != 0 { abutment } else { crate::world::material::STONE };
        let l = Landing { tip, out, half, ramp: 0.0, top, was: Vec::new() };
        face_landing(cx, &l, kit.mat, face, len * 0.5);
    }
}

/// Stand a kit's structures along the line at the height of its surface,
/// each facing across it to the other side.
fn stand_along(cx: &mut EventCtx, line: &[Vec2], base: &[f32], kit: &Kit) {
    let seed = cx.seed;
    for (n, st) in kit.stands.iter().enumerate() {
        let mut next = 0.0f32;
        let mut s = 0.0f32;
        for k in 1..line.len() {
            let d = line[k - 1].distance(line[k]);
            // The last one is due at the very end of the line.
            while d > 0.0 && next <= s + d + 0.05 {
                let t = ((next - s) / d).clamp(0.0, 1.0);
                let dir = (line[k] - line[k - 1]) / d;
                let side = Vec2::new(dir.y, -dir.x) * if st.left { 1.0 } else { -1.0 };
                let p = line[k - 1].lerp(line[k], t) + side * (kit.half + st.out);
                let y = base[k - 1] + (base[k] - base[k - 1]) * t + st.up;
                let bearing = (-side.x).atan2(side.y).to_degrees();
                let seed = crate::world::noise::hash32(seed ^ (n as u32) << 20 ^ next.to_bits());
                if let Some(i) = cx.place_on(st.def, p, bearing, &Default::default(), 0.0, seed, Some(y)) {
                    cx.placed[i].origin[1] = (y * 4.0).round() as i32 - cx.lib.structures[st.def].anchor[1];
                }
                next += st.every;
            }
            s += d;
        }
    }
}

/// Drop each airborne run toward its middle by up to `sag` m, or
/// by `rate` of the run's length if that is more.
fn sagged(line: &[Vec2], base: &[f32], airborne: &[bool], sag: f32, rate: f32) -> Vec<f32> {
    let mut out = base.to_vec();
    if sag <= 0.0 && rate <= 0.0 {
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
        let sag = sag.max(rate * line[a].distance(line[k - 1]));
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
fn emit(cx: &mut EventCtx, line: &[Vec2], base: &[f32], airborne: &[bool], skip: &[bool], kit_ix: usize, kit: &Kit, stair: bool, s_start: f32) -> usize {
    let span_ix = kit.span.unwrap_or(kit_ix);
    let decked_kit = |fly: bool| if fly { span_ix } else { kit_ix };
    // A deck that hangs with its span is followed closely, or its curve
    // comes out as a few straight pieces.
    let rise = if kit.sag_rate > 0.0 { 0.06 } else { 0.3 };
    let mut out: Vec<Seg> = Vec::new();
    let mut s0 = s_start;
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
            if airborne[n] != fly || skip[n] || line[a].distance(line[n]) > 32.0 {
                break;
            }
            let (pa, pb) = (line[a], line[n]);
            let (ya, yb) = (base[a], base[n]);
            let ok = (a..=n).all(|j| {
                let (d, _, t) = seg_foot_e6(pa, pb, line[j]);
                d < 0.3 && (base[j] - (ya + (yb - ya) * t)).abs() < rise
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
            stair,
            cut: [Vec2::ZERO; 2],
        });
        s0 += len;
        a = k;
        k = a + 1;
    }
    if kit.square {
        // The ends square across the line, the joints along the bisector.
        let dir = |s: &Seg| Vec2::new(s.b.x - s.a.x, s.b.z - s.a.z).normalize_or_zero();
        let n = out.len();
        for j in 0..n {
            let d = dir(&out[j]);
            if j == 0 || out[j - 1].b != out[j].a {
                out[j].cut[0] = d;
            }
            if j + 1 == n || out[j + 1].a != out[j].b {
                out[j].cut[1] = d;
            } else {
                let e = dir(&out[j + 1]);
                // A bend sharper than a right angle is left rounded.
                let m = if d.dot(e) > 0.0 { (d + e).normalize_or_zero() } else { Vec2::ZERO };
                out[j].cut[1] = m;
                out[j + 1].cut[0] = m;
            }
        }
    }
    if let Some((drop, bare)) = kit.guard {
        // Guarded where there is a drop beside it, and one piece further.
        let f = &cx.f;
        let steep: Vec<bool> = out
            .iter()
            .map(|s| {
                let (a, b) = (Vec2::new(s.a.x, s.a.z), Vec2::new(s.b.x, s.b.z));
                let d = (b - a).normalize_or_zero();
                let side = Vec2::new(-d.y, d.x);
                let n = (a.distance(b) / 2.0).ceil().max(1.0) as usize;
                s.decked || (0..=n).any(|j| {
                    let t = j as f32 / n as f32;
                    let (p, y) = (a.lerp(b, t), s.a.y + (s.b.y - s.a.y) * t);
                    [2.0, 4.0, 6.0, 8.0].iter().any(|o| [side, -side].iter().any(|v| {
                        let q = p + *v * (kit.half + o);
                        f.height(q.x, q.y) < y - drop
                    }))
                })
            })
            .collect();
        for (j, s) in out.iter_mut().enumerate() {
            if !steep[j.saturating_sub(1)..(j + 2).min(steep.len())].contains(&true) {
                s.kit = bare as u16;
            }
        }
    }
    let n = out.len();
    cx.state.get::<Ribbons>().segs.extend(out);
    n
}

/// Supports under the stretches that stand clear of the ground: the kit's
/// own every so many metres, or those of its span kit, shared out evenly
/// along each span with none at its ends.
fn piers(cx: &mut EventCtx, line: &[Vec2], base: &[f32], airborne: &[bool], kit: &Kit) -> usize {
    let mut out = Vec::new();
    if let Some(p) = kit.piers {
        let mut since = p.every;
        for k in 0..line.len() {
            if k > 0 {
                since += line[k - 1].distance(line[k]);
            }
            if !airborne[k] || since < p.every {
                continue;
            }
            if base[k] - cx.f.height(line[k].x, line[k].y) < p.min_drop {
                continue;
            }
            out.push(Pier { at: line[k], r: p.radius, top: base[k] - kit.drop, mat: p.mat });
            since = 0.0;
        }
    } else if let Some((p, drop)) = kit.span.and_then(|k| {
        let span = &cx.state.get::<Ribbons>().kits[k];
        span.piers.map(|p| (p, span.drop))
    }) {
        for (a, e) in runs(airborne) {
            let b = (e + 1).min(line.len() - 1);
            let len: f32 = line[a..=b].windows(2).map(|w| w[0].distance(w[1])).sum();
            let bays = (len / p.every).ceil().max(1.0);
            let (mut s, mut next) = (0.0, len / bays);
            for k in a + 1..=b {
                s += line[k - 1].distance(line[k]);
                if s < next || next > len - 1.0 {
                    continue;
                }
                next += len / bays;
                if base[k] - cx.f.height(line[k].x, line[k].y) >= p.min_drop {
                    out.push(Pier { at: line[k], r: p.radius, top: base[k] - drop, mat: p.mat });
                }
            }
        }
    }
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
        if f.open_water(i) {
            return;
        }
        if d <= r {
            f.h[i] = base;
            f.surface[i] = mat;
            f.occupied[i] = true;
            f.water[i] = Water::Path;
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
        if f.open_water(i) {
            return;
        }
        let target = base + grad.dot(q - at);
        if d <= r {
            f.h[i] = target;
            f.surface[i] = mat;
            f.occupied[i] = true;
            f.water[i] = Water::Path;
            f.cliff[i] = 0.0;
            f.cause[i] = cause;
        } else {
            let t = crate::world::noise::smoothstep(r + 3.0, r, d);
            f.h[i] += (target - f.h[i]) * t;
            f.cliff[i] *= 1.0 - t;
        }
    });
}

impl crate::world::chronicle::EventState for Kits {}
impl crate::world::chronicle::EventState for Resolving {}

impl crate::world::chronicle::EventState for BridgeHeads {}

impl crate::world::chronicle::EventState for RoadLines {}

#[cfg(test)]
mod join_tests {
    use super::*;

    /// A road running along x, 20 m south of a bridge whose deck ends at
    /// (5, 30) facing south: the join leaves the deck straight along its
    /// axis for `JOIN_LEAD` m, then curves, and meets the road square.
    #[test]
    fn join_leaves_along_the_axis() {
        let tip = Vec2::new(5.0, 30.0);
        let out = Vec2::new(0.0, -1.0);
        let q = Vec2::new(-4.0, 10.0);
        let line = join_line(q, Vec2::new(1.0, 0.0), tip, out);
        assert!(line.first().unwrap().distance(q) < 1e-4 && line.last().unwrap().distance(tip) < 1e-4);
        // Every point within JOIN_LEAD of the tip lies on the axis.
        for p in &line {
            if (*p - tip).dot(out) <= JOIN_LEAD - 0.01 {
                assert!((p.x - tip.x).abs() < 1e-3, "{p:?} off the axis");
            }
        }
        // The first step off the road is at 60 degrees or more to it.
        let d = (line[1] - line[0]).normalize();
        assert!(d.dot(Vec2::new(1.0, 0.0)).abs() <= 0.5, "meets the road at a slant: {d:?}");
        // Close to the deck it is one straight line.
        let near = join_line(Vec2::new(5.0, 25.0), Vec2::new(1.0, 0.0), tip, out);
        assert!(near.iter().all(|p| (p.x - 5.0).abs() < 1e-4));
    }
}
