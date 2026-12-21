//! The bridge audit. Every crossing a world builds adds a record here when it
//! is built: a town's street decks and culverts (`events/town.rs`), a placed
//! bridge structure (`events/place.rs`), a route's span (`route::lay_inner`).
//! Once the chronicle has run and the water has its final shape
//! (`river::settle_water`, the cenotes, the seam stitch), `audit` measures
//! each record against the final ground and water, and each town's streets,
//! junctions and buildings against the water, and returns lines for the
//! build log. They are notes, not warnings: nothing here changes the world.
//!
//! Water, here, is a cell whose `f.inland` level stands `WET_DEPTH` or more
//! over its ground, or ground under the sea. The flagged channel
//! (`Water::Open`) is not used: it is what the builders guessed from.

use crate::world::chronicle::{EventCtx, EventState};
use crate::world::city::{DeckDef, BRIDGE_SLAB};
use crate::world::fields::{Fields, Water};
use crate::world::route;
use crate::util::FxHashMap as HashMap;
use crate::world::fields::Tube;
use crate::world::material::{AIR, KEEP_AIR};
use glam::{Vec2, Vec3};

/// A deck's end more than this above or below the approach's ground, 1 or 2
/// m off it (the deck's own slope carried on), metres.
pub const END_STEP: f32 = 0.3;
/// Ground beside or under the end's last `SUNK_RUN` m standing this far over
/// the deck's top: the end is in a cutting, metres.
pub const END_SUNK: f32 = 0.5;
/// The deck's underside this far over the highest ground under its last
/// metre, with no fill or abutment there, metres.
pub const END_HANG: f32 = 0.5;
/// The approach's bearing over its first `BEND_RUN` m this far off the deck's
/// at that end, degrees.
pub const BEND_DEG: f32 = 20.0;
/// The approach's line this far sideways off the deck's axis 1 m out, metres.
pub const OFFSET: f32 = 0.75;
/// The approach's steepest rise over any `GRADE_RUN` m of its first
/// `APPROACH` m (1 in 6).
pub const GRADE: f32 = 1.0 / 6.0;
/// How far off an end something to walk on must be, metres.
pub const NO_APPROACH: f32 = 3.0;
/// Dry ground a metre off a placed bridge's end this close to its deck's
/// top is a way onto it, metres.
pub const OPEN_GROUND: f32 = 0.5;
/// A route span's deck steeper than this over `DECK_RUN` m (1 in 6, as an
/// approach).
pub const DECK_GRADE: f32 = GRADE;
/// A route turning more than this within `HAIRPIN_RUN` m on or just off a
/// span doubles back there, degrees.
pub const HAIRPIN_DEG: f32 = 120.0;
/// The deck's underside over the water, lowest along the wet part, metres.
pub const CLEARANCE: f32 = 0.75;
/// A culvert is flush with its banks by design, so its test is its top over
/// the water: below this the water lies on the paving, metres.
pub const CULVERT_CLEAR: f32 = 0.0;
/// The deck's axis this far off square to the water's line, degrees.
pub const SKEW_DEG: f32 = 30.0;
/// The longest stretch of water a deck may cross without a pier, metres.
pub const PIER_SPAN: f32 = 14.0;
/// Water at least this deep over its cell's ground counts as water, metres
/// (`Fields::standing_water`).
pub use crate::world::fields::WET_DEPTH;
/// A placed structure's foot this far under the water over its middle is
/// under water, metres.
pub const SUNK_FOOT: f32 = 0.5;
/// A junction this close to water is on it, metres.
pub const JUNCTION_WET: f32 = 1.5;
/// A street with water this close beside its edge runs along the water,
/// metres...
pub const ALONG_WATER: f32 = 3.0;
/// ...once it has done so for this long without crossing, metres.
pub const ALONG_RUN: f32 = 8.0;
/// A street end this close to inland water is at the bank, metres.
pub const BANK_END: f32 = 6.0;
/// A street end at the bank faces another street across water narrower
/// than this, metres...
pub const FACING_WATER: f32 = 12.0;
/// ...within this of it, metres...
pub const FACING_REACH: f32 = 40.0;
/// ...when no crossing passes this close to the water between them, metres
/// (as `town/cross.rs` keeps a facing crossing from another).
pub const FACING_CLEAR: f32 = 25.0;
/// A town deck this many times as wide as the widest street off its end
/// steps down there.
pub const WIDTH_STEP: f32 = 1.5;
/// A street off a deck's end that stops within this many metres of it is
/// the deck's own lead, and the street it hands on to is measured instead.
pub const WIDTH_RUN: f32 = 15.0;
/// A house whose ground is cut this far below the ground `PIT_OUT` m
/// outside it, on the side toward water within `PIT_WATER` m, stands in a
/// pit at the bank, metres.
pub const PIT_DEPTH: f32 = 1.5;
pub const PIT_OUT: f32 = 3.0;
pub const PIT_WATER: f32 = 10.0;

/// A floor in a tunnel or a placed structure this close to a deck's height
/// is level with it, metres...
const FLOOR_NEAR: f32 = 0.5;
/// ...with this much air over it, metres.
const HEADROOM: f32 = 1.75;

/// Which of the audit's findings are `--validate` warnings. Each is on only
/// once it fires in no shipped world (`library::tests::
/// small_worlds_build_cleanly` fails on any warning).
/// A town deck or culvert with any fault.
const WARN_TOWN_CROSSING: bool = true;
/// A street, junction or building on water. Off: Glassfall's flood of year
/// -90 broke the river out across the village's road, laid at -150, which
/// is the story (the village was left after it).
const WARN_TOWN_WATER: bool = false;
/// A street end, not a quay's, within `BANK_END` m of inland water.
const WARN_BANK_ENDS: bool = true;

/// A graded ribbon at least this half wide is a path to walk on, metres.
const FOOTPATH: f32 = 0.4;

/// How much of each approach is kept and measured, metres.
const APPROACH: f32 = 12.0;
const BEND_RUN: f32 = 8.0;
const GRADE_RUN: f32 = 8.0;
const SUNK_RUN: f32 = 3.0;
const SUNK_SIDE: f32 = 2.0;
/// The run a span's deck grade is read over, and the window a hairpin is
/// read in, metres.
const DECK_RUN: f32 = 4.0;
const HAIRPIN_RUN: f32 = 4.0;
/// How far past the deck's half length round its middle the water's banks
/// are read for its line: the deck's length, but at least `SKEW_REACH` and
/// at most `SKEW_FAR`, metres. So a short culvert reads the stream under it
/// and just either side, not where the stream turns 20 m off.
const SKEW_REACH: f32 = 4.0;
const SKEW_FAR: f32 = 25.0;
/// A deck this far over the lowest ground under it spans a gorge, not the
/// water in it: no skew (as `place.rs`).
const GORGE: f32 = 10.0;
/// Way ends closer than this are one node (as `town/metrics.rs`).
const SNAP: f32 = 0.5;
/// Sampling step along lines, metres.
const STEP: f32 = 0.5;
/// Ground this far over a deck along most of it: the deck is in a cave,
/// under the surface the height field holds, and is not measured.
const UNDERGROUND: f32 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A town street carried over water on a deck (`town.rs` `bridge`).
    Deck,
    /// A town street over a stream under `town::CULVERT` m wide.
    Culvert,
    /// A library structure tagged bridge, placed by a `place` event.
    Placed,
    /// A graded route's airborne run (`route::lay_inner`).
    Span,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Deck, Kind::Culvert, Kind::Placed, Kind::Span];
    pub fn name(self) -> &'static str {
        match self {
            Kind::Deck => "town deck",
            Kind::Culvert => "culvert",
            Kind::Placed => "placed",
            Kind::Span => "route span",
        }
    }
}

/// One end of a crossing.
#[derive(Clone, Debug, Default)]
pub struct End {
    pub at: Vec2,
    /// Off the deck, level and of unit length.
    pub out: Vec2,
    /// Half a bridge that meets another deck there, or a chain's inner end
    /// in the water: no approach is expected.
    pub open: bool,
    /// The deck's end stands on fill or an abutment.
    pub held: bool,
    /// The way off the end, from at or near the end outward, up to
    /// `APPROACH` m; empty where none is known.
    pub approach: Vec<Vec2>,
    /// The end leads into a tunnel, or through or onto a placed structure,
    /// at the deck's height (set by `audit`): the height field there is not
    /// what is walked on.
    pub passage: bool,
}

/// One crossing as it was built.
#[derive(Clone, Debug)]
pub struct Record {
    pub kind: Kind,
    /// Town, structure or kit name, the event (its place in the sorted
    /// chronicle, 1 first, as `f.cause` counts) and the year.
    pub label: String,
    /// The deck's centre line: x, the deck's top, z.
    pub line: Vec<Vec3>,
    /// Half the deck's width, metres.
    pub half: f32,
    /// How far under the top its underside is, metres.
    pub slab: f32,
    pub ends: [End; 2],
    /// Where its piers stand.
    pub piers: Vec<Vec2>,
    /// The event that built it (`f.cause`), whose own ground (a landing)
    /// is not something to walk on for "no approach".
    pub cause: u16,
}

/// A town's streets, junctions and buildings, for the town measures.
#[derive(Clone, Debug, Default)]
pub struct TownRec {
    pub label: String,
    /// Each drawn street's centre line and half width with its pavements.
    pub streets: Vec<(Vec<Vec2>, f32)>,
    /// Each street's rank (`town::rank`), in the same order.
    pub ranks: Vec<u8>,
    /// Nodes where three or more streets end.
    pub junctions: Vec<Vec2>,
    /// Building footprints.
    pub buildings: Vec<Vec<Vec2>>,
}

/// What the chronicle's events record as they build (`EventCtx::state`).
#[derive(Default)]
pub struct Crossings {
    pub records: Vec<Record>,
    pub towns: Vec<TownRec>,
    /// The line `route::join_road` last carried a road along to a deck, road
    /// end first; a placed bridge takes it as its approach.
    pub joined: Option<Vec<Vec2>>,
}

impl EventState for Crossings {}

fn label(cx: &EventCtx, name: &str) -> String {
    format!("{name} (event {}, year {})", cx.cause, cx.year)
}

fn xz(v: Vec3) -> Vec2 {
    Vec2::new(v.x, v.z)
}

fn length(pts: &[Vec2]) -> f32 {
    pts.windows(2).map(|w| w[0].distance(w[1])).sum()
}

/// The point `s` m along a polyline (clamped to its ends).
fn point_at(pts: &[Vec2], s: f32) -> Vec2 {
    let mut left = s.max(0.0);
    for w in pts.windows(2) {
        let l = w[0].distance(w[1]);
        if left <= l && l > 1e-6 {
            return w[0].lerp(w[1], left / l);
        }
        left -= l;
    }
    pts.last().copied().unwrap_or(Vec2::ZERO)
}

/// The point and the deck's top `s` m along a deck line (by plan distance).
fn deck_at(line: &[Vec3], s: f32) -> Vec3 {
    let mut left = s.max(0.0);
    for w in line.windows(2) {
        let l = xz(w[0]).distance(xz(w[1]));
        if left <= l && l > 1e-6 {
            return w[0].lerp(w[1], left / l);
        }
        left -= l;
    }
    line.last().copied().unwrap_or(Vec3::ZERO)
}

fn deck_len(line: &[Vec3]) -> f32 {
    line.windows(2).map(|w| xz(w[0]).distance(xz(w[1]))).sum()
}

/// Distance from `p` to segment a-b, and how far along it (0..1).
fn seg_dist(a: Vec2, b: Vec2, p: Vec2) -> (f32, f32) {
    let ab = b - a;
    let l2 = ab.length_squared();
    let t = if l2 < 1e-9 { 0.0 } else { ((p - a).dot(ab) / l2).clamp(0.0, 1.0) };
    (p.distance(a + ab * t), t)
}

/// Distance along a polyline of the point on it nearest `p`.
fn station(pts: &[Vec2], p: Vec2) -> f32 {
    let (mut best, mut at, mut acc) = (f32::MAX, 0.0, 0.0);
    for w in pts.windows(2) {
        let l = w[0].distance(w[1]);
        let (d, t) = seg_dist(w[0], w[1], p);
        if d < best {
            best = d;
            at = acc + l * t;
        }
        acc += l;
    }
    at
}

/// The way off a deck's end along the street it carries: from where `end`
/// falls on `street` away from `inner` (a point on the deck), a point a
/// metre for up to `APPROACH` m or to the street's end.
fn approach_along(street: &[Vec2], end: Vec2, inner: Vec2) -> Vec<Vec2> {
    if street.len() < 2 {
        return Vec::new();
    }
    let (se, si, len) = (station(street, end), station(street, inner), length(street));
    let dir = if se >= si { 1.0 } else { -1.0 };
    let mut out = Vec::new();
    let mut d = 0.0;
    while d <= APPROACH + 1e-3 {
        let s = se + dir * d;
        if !(-1e-3..=len + 1e-3).contains(&s) {
            break;
        }
        out.push(point_at(street, s));
        d += 1.0;
    }
    if out.len() >= 2 {
        out
    } else {
        Vec::new()
    }
}

/// Off the end of a deck line at its start (`first`) or its last point:
/// level, unit length, from the first point a centimetre away.
fn end_out(line: &[Vec3], first: bool) -> Vec2 {
    let pts: Vec<Vec2> = if first { line.iter().map(|v| xz(*v)).collect() } else { line.iter().rev().map(|v| xz(*v)).collect() };
    let e = pts[0];
    pts.iter().skip(1).find(|p| p.distance(e) > 0.01).map_or(Vec2::X, |p| (e - *p).normalize_or_zero())
}

/// Record the decks one town bridge job laid (`town.rs` `bridge`): `decks`
/// and `piers` are what it pushed, `street` the line it was laid on.
pub fn town_decks(cx: &mut EventCtx, town: &str, decks: &[DeckDef], piers: &[[f32; 4]], street: &[Vec2]) {
    let label = label(cx, town);
    for d in decks.iter().filter(|d| d.bridge && d.pts.len() >= 2) {
        let line: Vec<Vec3> = d.pts.iter().map(|p| Vec3::new(p[0], p[1], p[2])).collect();
        let n = line.len();
        let end = |k: usize| {
            let (at, inner) = if k == 0 { (xz(line[0]), xz(line[n - 1])) } else { (xz(line[n - 1]), xz(line[0])) };
            let held = if k == 0 { d.fill.first() } else { d.fill.last() };
            End { at, out: end_out(&line, k == 0), open: !d.ends[k], held: held.copied().unwrap_or(false), approach: approach_along(street, at, inner), passage: false }
        };
        let ends = [end(0), end(1)];
        let rec = Record {
            kind: if d.culvert { Kind::Culvert } else { Kind::Deck },
            label: label.clone(),
            line,
            half: d.width * 0.5,
            slab: BRIDGE_SLAB,
            ends,
            piers: piers.iter().map(|p| Vec2::new(p[0], p[1])).collect(),
            cause: cx.cause,
        };
        cx.state.get::<Crossings>().records.push(rec);
    }
}

/// Record a town's drawn streets (`ways`, with their half widths and
/// pavements), the nodes where three or more of them end, and its
/// buildings' footprints.
pub fn town_plan(cx: &mut EventCtx, town: &str, ways: &[crate::world::town::Way], buildings: &[Vec<Vec2>]) {
    let kept: Vec<&crate::world::town::Way> = ways.iter().filter(|w| w.drawn && !w.fixed && w.pts.len() >= 2).collect();
    let streets: Vec<(Vec<Vec2>, f32)> = kept.iter().map(|w| (w.pts.clone(), w.half + w.walk)).collect();
    let mut nodes: Vec<(Vec2, usize)> = Vec::new();
    for (pts, _) in &streets {
        for p in [pts[0], pts[pts.len() - 1]] {
            match nodes.iter_mut().find(|(q, _)| q.distance(p) < SNAP) {
                Some(n) => n.1 += 1,
                None => nodes.push((p, 1)),
            }
        }
    }
    let rec = TownRec {
        label: label(cx, town),
        streets,
        ranks: kept.iter().map(|w| w.rank).collect(),
        junctions: nodes.into_iter().filter(|n| n.1 >= 3).map(|n| n.0).collect(),
        buildings: buildings.to_vec(),
    };
    cx.state.get::<Crossings>().towns.push(rec);
}

/// One end of a placed bridge, as `place.rs` `fit_bridge` fitted it.
pub struct PlacedEnd {
    pub at: Vec2,
    pub out: Vec2,
    /// Its walking surface, metres.
    pub top: f32,
    /// All water off it: a chain's inner end.
    pub open: bool,
    /// A landing was graded and faced there.
    pub held: bool,
    /// The road joined to it, road end first (`route::join_road`).
    pub road: Option<Vec<Vec2>>,
}

/// Record a placed bridge from its two ends; its line runs straight from
/// one to the other at their heights. The model's own underside is not read:
/// its slab is taken as a town deck's (`BRIDGE_SLAB`). Each end's way out is
/// taken from the line, away from the other end: `place.rs` reads it from
/// the structure's anchor, which a chained bay has at one end, so there one
/// end's points back over the bridge.
pub fn placed(cx: &mut EventCtx, name: &str, half: f32, ends: Vec<PlacedEnd>) {
    let [a, .., b] = &ends[..] else { return };
    let line = vec![Vec3::new(a.at.x, a.top, a.at.y), Vec3::new(b.at.x, b.top, b.at.y)];
    let away = |e: &PlacedEnd, other: &PlacedEnd| (e.at - other.at).try_normalize().unwrap_or(e.out);
    let end = |e: &PlacedEnd, other: &PlacedEnd| {
        let approach = e.road.as_ref().map(|r| {
            let mut pts: Vec<Vec2> = r.iter().rev().copied().collect();
            let mut acc = 0.0;
            let mut keep = 1;
            while keep < pts.len() && acc <= APPROACH {
                acc += pts[keep - 1].distance(pts[keep]);
                keep += 1;
            }
            pts.truncate(keep);
            pts
        });
        End { at: e.at, out: away(e, other), open: e.open, held: e.held, approach: approach.filter(|p| p.len() >= 2).unwrap_or_default(), passage: false }
    };
    let rec = Record { kind: Kind::Placed, label: label(cx, name), line, half, slab: BRIDGE_SLAB, ends: [end(a, b), end(b, a)], piers: Vec::new(), cause: cx.cause };
    cx.state.get::<Crossings>().records.push(rec);
}

/// Record each airborne run of a graded route (`route::lay_inner`): the
/// span kit's deck from the last point on the ground before it to the first
/// after, the route's own line as the approach each side, and the piers
/// `route::piers` added from `pier_from` on.
pub fn route_spans(cx: &mut EventCtx, line: &[Vec2], base: &[f32], airborne: &[bool], kit: &route::kit::Kit, pier_from: usize) {
    let n = line.len();
    if n < 2 || !airborne.iter().any(|&a| a) {
        return;
    }
    let (half, slab, piers) = {
        let r = cx.state.get::<route::ribbon::Ribbons>();
        let span = kit.span.and_then(|k| r.kits.get(k)).unwrap_or(kit);
        (span.half.max(0.5), span.deck_thick.max(0.25), r.piers[pier_from.min(r.piers.len())..].iter().map(|p| p.at).collect::<Vec<Vec2>>())
    };
    let label = label(cx, &kit.name);
    let mut k = 0;
    while k < n {
        if !airborne[k] {
            k += 1;
            continue;
        }
        // The span runs from the first airborne point to the first point
        // back on the ground after it (`route::emit`).
        let a = k;
        let mut e = k;
        while e + 1 < n && airborne[e + 1] {
            e += 1;
        }
        let b = (e + 1).min(n - 1);
        k = e + 1;
        if b <= a {
            continue;
        }
        let deck: Vec<Vec3> = (a..=b).map(|j| Vec3::new(line[j].x, base[j], line[j].y)).collect();
        let off = |from: usize, step: isize| -> Vec<Vec2> {
            let mut out = vec![line[from]];
            let (mut j, mut acc) = (from as isize, 0.0);
            while acc < APPROACH {
                let next = j + step;
                if next < 0 || next >= n as isize {
                    break;
                }
                acc += line[j as usize].distance(line[next as usize]);
                out.push(line[next as usize]);
                j = next;
            }
            if out.len() >= 2 {
                out
            } else {
                Vec::new()
            }
        };
        let ends = [
            End { at: line[a], out: end_out(&deck, true), open: false, held: false, approach: off(a, -1), passage: false },
            End { at: line[b], out: end_out(&deck, false), open: false, held: false, approach: off(b, 1), passage: false },
        ];
        let dl: Vec<Vec2> = deck.iter().map(|v| xz(*v)).collect();
        let ps = piers.iter().copied().filter(|p| dl.windows(2).any(|w| seg_dist(w[0], w[1], *p).0 <= half + 1.0)).collect();
        cx.state.get::<Crossings>().records.push(Record { kind: Kind::Span, label: label.clone(), line: deck, half, slab, ends, piers: ps, cause: cx.cause });
    }
}

// ---- measuring ------------------------------------------------------------------------

/// The water's level over the cell under `p`, if it is water (see the
/// module's note); None off the map.
pub fn water_at(f: &Fields, p: Vec2) -> Option<f32> {
    if p.x < 0.0 || p.y < 0.0 || p.x >= f.size || p.y >= f.size {
        return None;
    }
    f.standing_water(f.idx(p.x, p.y))
}

fn wet(f: &Fields, p: Vec2) -> bool {
    water_at(f, p).is_some()
}

/// One fault found: which measure, at which end, its value and the numbers
/// behind it.
#[derive(Clone, Debug)]
pub struct Fault {
    pub what: &'static str,
    pub end: Option<usize>,
    pub value: f32,
    pub detail: String,
}

/// Which way an end faces, in words.
fn side_name(out: Vec2) -> &'static str {
    if out.x.abs() >= out.y.abs() {
        if out.x > 0.0 {
            "east"
        } else {
            "west"
        }
    } else if out.y < 0.0 {
        "north"
    } else {
        "south"
    }
}

/// An end in words: the way it faces, and where it is when the other end
/// faces the same way (a curved deck).
fn end_name(rec: &Record, k: usize) -> String {
    let (e, other) = (&rec.ends[k], &rec.ends[1 - k]);
    let side = side_name(e.out);
    if side == side_name(other.out) {
        format!("{side} end at {:.0},{:.0}", e.at.x, e.at.y)
    } else {
        format!("{side} end")
    }
}

impl Fault {
    fn short(&self, rec: &Record) -> String {
        let at = self.end.map(|k| format!(" ({})", end_name(rec, k))).unwrap_or_default();
        let v = match self.what {
            "approach bend" | "skew" | "hairpin" => format!(" {:.0} deg", self.value),
            "approach grade" | "deck grade" => format!(" 1 in {:.1}", 1.0 / self.value.max(1e-3)),
            "clearance" if self.value < 0.0 => format!(" {:.2} m (under water)", self.value),
            "no approach" | "dry bridge" => String::new(),
            "pier on dry ground" => format!(" x{}", self.value as usize),
            "width step" => format!(" {:.1} m onto {:.1} m", rec.half * 2.0, self.value),
            _ => format!(" {:.2} m", self.value),
        };
        format!("{}{v}{at}", self.what)
    }
}

/// How many degrees a route span's line turns within `HAIRPIN_RUN` m, over
/// the deck and the first metres of the route off each end: over
/// `HAIRPIN_DEG` the route doubles back there.
fn hairpin(rec: &Record) -> f32 {
    let mut pts: Vec<Vec2> = rec.ends[0].approach.iter().skip(1).rev().copied().collect();
    let s0 = length(&rec.ends[0].approach);
    pts.extend(rec.line.iter().map(|v| xz(*v)));
    pts.extend(rec.ends[1].approach.iter().skip(1).copied());
    let (len, h) = (length(&pts), HAIRPIN_RUN * 0.5);
    let mut worst = 0.0f32;
    let mut s = (s0 - HAIRPIN_RUN).max(h + 0.5);
    // The line's way along it at a station, over a metre.
    let way = |s: f32| (point_at(&pts, s + 0.5) - point_at(&pts, s - 0.5)).try_normalize();
    while s <= (s0 + deck_len(&rec.line) + HAIRPIN_RUN).min(len - h - 0.5) {
        if let (Some(u), Some(v)) = (way(s - h), way(s + h)) {
            worst = worst.max(u.dot(v).clamp(-1.0, 1.0).acos().to_degrees());
        }
        s += STEP;
    }
    worst
}

/// Every measure of one crossing; `walk` says whether a point has something
/// to walk on, at about a height, that is not this crossing's own deck.
pub fn measure(rec: &Record, f: &Fields, walk: &dyn Fn(Vec2, f32) -> bool) -> Vec<Fault> {
    let mut out = Vec::new();
    let len = deck_len(&rec.line);
    if rec.line.len() < 2 || len < 0.1 || underground(rec, f) {
        return out;
    }
    // A route that doubles back on or just off its span (a hairpin carried
    // over the drop on its outside) is its own fault, and its ends are not
    // measured: each would read the ground and approach of the other leg.
    let turn = if rec.kind == Kind::Span { hairpin(rec) } else { 0.0 };
    let folded = turn > HAIRPIN_DEG;
    if folded {
        out.push(Fault { what: "hairpin", end: None, value: turn, detail: format!("the route turns {turn:.0} degrees within {HAIRPIN_RUN} m on or off the span") });
    }
    for (k, e) in rec.ends.iter().enumerate() {
        if e.open || folded {
            continue;
        }
        // From the end inward along the deck.
        let inward = |s: f32| if k == 0 { deck_at(&rec.line, s) } else { deck_at(&rec.line, len - s) };
        let top = inward(0.0).y;
        // The deck's way out at this end: the chord of its last few metres.
        let chord = BEND_RUN.min(len * 0.5).max(0.1);
        let dk = (xz(inward(0.0)) - xz(inward(chord))).try_normalize().unwrap_or(e.out);
        let side = Vec2::new(-dk.y, dk.x);
        // The deck's slope at the end, carried on past it.
        let slope = (top - inward(1.0f32.min(len)).y) / 1.0f32.min(len);
        let has_approach = length(&e.approach) >= 2.0;
        let off_end = |d: f32| if has_approach { point_at(&e.approach, d) } else { e.at + dk * d };
        // An end that leads into a tunnel stands on the tunnel's floor, and
        // one into a gate tower on the tower's: the height field there is
        // the rock over the tunnel or the ground round the tower's walls, so
        // the measures that read the ground are left out there.
        let ground = !e.passage;

        // End step. A placed bridge's landing is level with the deck at its
        // tip and eases down from there (`route::landing`): only its first
        // metre is the step.
        let mut step = (0.0f32, 0.0f32, 0.0f32);
        let reads: &[f32] = if rec.kind == Kind::Placed && e.held { &[1.0] } else { &[1.0, 2.0] };
        for &d in reads {
            let p = off_end(d);
            let g = f.height(p.x, p.y);
            let x = g - (top + slope * d);
            if x.abs() > step.0.abs() {
                step = (x, d, g);
            }
        }
        if ground && step.0.abs() > END_STEP {
            out.push(Fault {
                what: "end step",
                end: Some(k),
                value: step.0.abs(),
                detail: format!("deck top {top:.2} m at {:.0},{:.0}; ground {:.2} m {:.0} m off; the deck's slope there {slope:+.2}", e.at.x, e.at.y, step.2, step.1),
            });
        }

        // End sunk: the highest ground under the last metres, and beside
        // them. A town deck is held clear on both sides (`town.rs`), so
        // either side counts; a road to any other bridge may run along a
        // slope with a bank cut on its uphill side, so there the ground
        // must stand over the deck on both sides at once (a cutting).
        let either = matches!(rec.kind, Kind::Deck | Kind::Culvert);
        let mut sunk = (f32::MIN, Vec2::ZERO);
        let reach = rec.half + SUNK_SIDE;
        let mut s = 0.0;
        while ground && s <= SUNK_RUN.min(len) + 1e-3 {
            let c3 = inward(s);
            let (mut mid, mut left, mut right) = ((f32::MIN, Vec2::ZERO), (f32::MIN, Vec2::ZERO), (f32::MIN, Vec2::ZERO));
            let mut c = -reach;
            while c <= reach + 1e-3 {
                let p = xz(c3) + side * c;
                let x = (f.height(p.x, p.y) - c3.y, p);
                let slot = if c.abs() <= rec.half { &mut mid } else if c > 0.0 { &mut left } else { &mut right };
                if x.0 > slot.0 {
                    *slot = x;
                }
                c += STEP;
            }
            let beside = if either {
                if left.0 >= right.0 { left } else { right }
            } else if left.0 <= right.0 {
                left
            } else {
                right
            };
            let here = if mid.0 >= beside.0 { mid } else { beside };
            if here.0 > sunk.0 {
                sunk = here;
            }
            s += STEP;
        }
        if sunk.0 > END_SUNK {
            out.push(Fault { what: "end sunk", end: Some(k), value: sunk.0, detail: format!("ground {:.2} m over the deck's top at {:.1},{:.1}", sunk.0, sunk.1.x, sunk.1.y) });
        }

        // End hanging: the underside over the highest ground under the last metre.
        if ground && !e.held {
            let mut hi = f32::MIN;
            let mut s = 0.0;
            while s <= 1.0f32.min(len) + 1e-3 {
                let c3 = inward(s);
                let mut c = -rec.half;
                while c <= rec.half + 1e-3 {
                    let p = xz(c3) + side * c;
                    hi = hi.max(f.height(p.x, p.y) - (c3.y - rec.slab));
                    c += STEP;
                }
                s += STEP;
            }
            let gap = -hi;
            if gap > END_HANG {
                out.push(Fault { what: "end hanging", end: Some(k), value: gap, detail: format!("underside {:.2} m, highest ground under the last metre {:.2} m lower", top - rec.slab, gap) });
            }
        }

        if has_approach {
            let alen = length(&e.approach);
            // Approach bend.
            if alen >= 4.0 {
                let a0 = e.approach[0];
                let dir = (point_at(&e.approach, BEND_RUN.min(alen)) - a0).normalize_or_zero();
                let bend = dir.dot(dk).clamp(-1.0, 1.0).acos().to_degrees();
                if bend > BEND_DEG {
                    out.push(Fault { what: "approach bend", end: Some(k), value: bend, detail: format!("deck leaves toward {:.2},{:.2}; the approach's first {:.0} m toward {:.2},{:.2}", dk.x, dk.y, BEND_RUN.min(alen), dir.x, dir.y) });
                }
            }
            // Approach offset, a metre out.
            let p1 = point_at(&e.approach, 1.0f32.min(alen));
            let off = (p1 - e.at).dot(side).abs();
            if off > OFFSET {
                out.push(Fault { what: "approach offset", end: Some(k), value: off, detail: format!("the approach 1 m out is {off:.2} m off the deck's axis") });
            }
        }

        // Approach grade, from the ground along the approach (or straight on).
        // A placed bridge with no road to it is walked onto over the ground,
        // whichever way: straight on is no more its approach than any other.
        let alen = if has_approach { length(&e.approach).min(APPROACH) } else { APPROACH };
        let run = GRADE_RUN.min(alen);
        if ground && run >= 4.0 && (has_approach || rec.kind != Kind::Placed) {
            let mut worst = (0.0f32, 0.0f32);
            let mut s = 0.0;
            while s + run <= alen + 1e-3 {
                let (p, q) = (off_end(s), off_end(s + run));
                let g = (f.height(q.x, q.y) - f.height(p.x, p.y)).abs() / run;
                if g > worst.0 {
                    worst = (g, s);
                }
                s += STEP;
            }
            if worst.0 > GRADE {
                out.push(Fault {
                    what: "approach grade",
                    end: Some(k),
                    value: worst.0,
                    detail: format!("{:.2} m over {run:.0} m from {:.1} m off the end{}", worst.0 * run, worst.1, if has_approach { "" } else { " (straight on: no approach recorded)" }),
                });
            }
        }

        // No approach: nothing to walk on within NO_APPROACH m off the end.
        // A placed bridge in open country may be walked onto over the
        // ground itself: dry ground a metre off its end, level with its
        // deck within `OPEN_GROUND` m, is a way on.
        let mut d = 0.5;
        let mut found = e.passage;
        while d <= NO_APPROACH + 1e-3 && !found {
            found = walk(e.at + dk * d, top) || (has_approach && walk(point_at(&e.approach, d), top));
            d += STEP;
        }
        if !found && rec.kind == Kind::Placed {
            let p = e.at + dk;
            found = !wet(f, p) && (f.height(p.x, p.y) - top).abs() <= OPEN_GROUND;
        }
        if !found {
            out.push(Fault { what: "no approach", end: Some(k), value: 0.0, detail: format!("nothing to walk on within {NO_APPROACH} m off {:.0},{:.0}", e.at.x, e.at.y) });
        }
    }

    // Deck grade: a route span is a road carried over a gap, not a ramp up
    // or down a drop.
    if rec.kind == Kind::Span && len >= 2.0 {
        let run = DECK_RUN.min(len);
        let mut worst = (0.0f32, 0.0f32);
        let mut s = 0.0;
        while s + run <= len + 1e-3 {
            let g = (deck_at(&rec.line, s + run).y - deck_at(&rec.line, s).y).abs() / run;
            if g > worst.0 {
                worst = (g, s);
            }
            s += STEP;
        }
        if worst.0 > DECK_GRADE {
            out.push(Fault { what: "deck grade", end: None, value: worst.0, detail: format!("the deck climbs {:.2} m over {run:.0} m from {:.1} m along it", worst.0 * run, worst.1) });
        }
    }

    // Along the deck: the water under it.
    let mut samples: Vec<(f32, Vec3, Option<f32>)> = Vec::new();
    let mut s = 0.0;
    while s <= len + 1e-3 {
        let c = deck_at(&rec.line, s);
        // Where a deck runs into rock (a placed bridge's end in a tunnel)
        // the water on the ground over it is not under it. A culvert is
        // buried by design.
        let buried = !matches!(rec.kind, Kind::Culvert) && f.height(c.x, c.z) > c.y;
        samples.push((s, c, if buried { None } else { water_at(f, xz(c)) }));
        s += STEP;
    }
    let culvert = rec.kind == Kind::Culvert;
    let mut low: Option<(f32, Vec3, f32)> = None;
    for &(_, c, w) in &samples {
        if let Some(level) = w {
            let clear = if culvert { c.y - level } else { c.y - rec.slab - level };
            if low.is_none_or(|l| clear < l.0) {
                low = Some((clear, c, level));
            }
        }
    }
    if let Some((clear, c, level)) = low {
        let limit = if culvert { CULVERT_CLEAR } else { CLEARANCE };
        if clear < limit {
            out.push(Fault {
                what: "clearance",
                end: None,
                value: clear,
                detail: format!("{} {:.2} m over water at {level:.2} m, at {:.1},{:.1}", if culvert { "top" } else { "underside" }, clear, c.x, c.z),
            });
        }
    }
    let any_wet = samples.iter().any(|t| t.2.is_some()) || {
        let dl: Vec<Vec2> = rec.line.iter().map(|v| xz(*v)).collect();
        let mut s = 0.0;
        let mut w = false;
        while s <= len + 1e-3 && !w {
            let c = point_at(&dl, s);
            let dir = (xz(deck_at(&rec.line, (s + 0.5).min(len))) - xz(deck_at(&rec.line, (s - 0.5).max(0.0)))).normalize_or_zero();
            let perp = Vec2::new(-dir.y, dir.x);
            w = [-1.0f32, -0.5, 0.5, 1.0].iter().any(|t| wet(f, c + perp * rec.half * *t));
            s += STEP;
        }
        w
    };
    if matches!(rec.kind, Kind::Deck | Kind::Culvert) && !any_wet {
        out.push(Fault { what: "dry bridge", end: None, value: 0.0, detail: "no water under the deck in the final water".to_string() });
    }

    // Skew, where the water's line can be told and the deck is not high
    // over a gorge.
    // A placed bridge with an end in the water or on the next bay is one
    // bay of a longer crossing, whose line it does not show.
    let bay = rec.kind == Kind::Placed && rec.ends.iter().any(|e| e.open);
    if any_wet && !bay {
        let (a, b) = (xz(rec.line[0]), xz(rec.line[rec.line.len() - 1]));
        let top = rec.line.iter().map(|v| v.y).fold(f32::MAX, f32::min);
        let lowest = samples.iter().map(|t| f.height(t.1.x, t.1.z)).fold(f32::MAX, f32::min);
        if top - lowest < GORGE {
            if let Some(off) = skew(f, a, b) {
                if off > SKEW_DEG {
                    out.push(Fault { what: "skew", end: None, value: off, detail: format!("{off:.0} degrees off square to the water's line") });
                }
            }
        }
    }

    // Piers: town decks and route spans.
    if matches!(rec.kind, Kind::Deck | Kind::Span) {
        if rec.kind == Kind::Deck {
            let dry: Vec<Vec2> = rec.piers.iter().copied().filter(|p| !wet(f, *p)).collect();
            if !dry.is_empty() {
                out.push(Fault {
                    what: "pier on dry ground",
                    end: None,
                    value: dry.len() as f32,
                    detail: dry.iter().map(|p| format!("{:.1},{:.1}", p.x, p.y)).collect::<Vec<_>>().join(" "),
                });
            }
        }
        let dl: Vec<Vec2> = rec.line.iter().map(|v| xz(*v)).collect();
        let at_pier: Vec<f32> = rec.piers.iter().filter(|p| dl.windows(2).any(|w| seg_dist(w[0], w[1], **p).0 <= rec.half + 1.0)).map(|p| station(&dl, *p)).collect();
        let mut worst = (0.0f32, 0.0f32);
        let mut from: Option<f32> = None;
        for &(s, _, w) in &samples {
            if w.is_some() {
                let f0 = *from.get_or_insert(s);
                if at_pier.iter().any(|&q| (q - s).abs() <= STEP * 0.5) {
                    from = Some(s);
                } else if s - f0 > worst.0 {
                    worst = (s - f0, f0);
                }
            } else {
                from = None;
            }
        }
        if worst.0 > PIER_SPAN {
            let p = point_at(&dl, worst.1);
            out.push(Fault { what: "wet span without a pier", end: None, value: worst.0, detail: format!("{:.1} m of water from {:.1},{:.1} with no pier", worst.0, p.x, p.y) });
        }
    }
    out
}

/// Whether a deck runs under the ground's surface for most of its length:
/// a bridge in a cave, which the height field can't measure.
pub fn underground(rec: &Record, f: &Fields) -> bool {
    let len = deck_len(&rec.line);
    let n = (len / STEP).ceil().max(1.0) as usize;
    let under = (0..=n)
        .filter(|&j| {
            let c = deck_at(&rec.line, len * j as f32 / n as f32);
            f.height(c.x, c.z) > c.y + UNDERGROUND
        })
        .count();
    under * 2 > n + 1
}

/// How many degrees the line a-b is off square to the water it crosses:
/// the water's line is the long axis of the bank cells (water beside
/// ground) within half its length and as much again of its middle
/// (`SKEW_REACH`, `SKEW_FAR`). None where they don't run clearly one way.
pub fn skew(f: &Fields, a: Vec2, b: Vec2) -> Option<f32> {
    let axis = (b - a).normalize_or_zero();
    let c = (a + b) * 0.5;
    let r = a.distance(b) * 0.5 + a.distance(b).clamp(SKEW_REACH, SKEW_FAR);
    let cell = f.size / f.n as f32;
    let wet_xz = |x: i64, z: i64| x >= 0 && z >= 0 && x < f.n as i64 && z < f.n as i64 && wet(f, Vec2::new((x as f32 + 0.5) * cell, (z as f32 + 0.5) * cell));
    let (x0, z0) = (((c.x - r) / cell).floor() as i64, ((c.y - r) / cell).floor() as i64);
    let (x1, z1) = (((c.x + r) / cell).ceil() as i64, ((c.y + r) / cell).ceil() as i64);
    let mut bank = Vec::new();
    for z in z0..=z1 {
        for x in x0..=x1 {
            let p = Vec2::new((x as f32 + 0.5) * cell, (z as f32 + 0.5) * cell);
            if p.distance(c) <= r && wet_xz(x, z) && [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|(dx, dz)| !wet_xz(x + dx, z + dz)) {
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
    let (tr, det) = (sxx + szz, sxx * szz - sxz * sxz);
    let disc = (tr * tr * 0.25 - det).max(0.0).sqrt();
    let (l1, l2) = (tr * 0.5 + disc, tr * 0.5 - disc);
    if l1 < 2.5 * l2.max(1e-3) {
        return None;
    }
    let along = if sxz.abs() > 1e-6 { Vec2::new(l1 - szz, sxz).normalize_or_zero() } else if sxx >= szz { Vec2::X } else { Vec2::Y };
    Some(axis.dot(along).abs().clamp(0.0, 1.0).asin().to_degrees())
}

/// A town's measures against the final water.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TownMeasures {
    /// Metres of street centre line over water and under no deck...
    pub street_wet: f32,
    /// ...and where each stretch of it starts.
    pub street_wet_at: Vec<Vec2>,
    /// Junctions within `JUNCTION_WET` m of water.
    pub junctions_wet: Vec<Vec2>,
    /// Centres of buildings whose footprint covers water.
    pub buildings_wet: Vec<Vec2>,
    /// Metres of street that run with water within `ALONG_WATER` m of their
    /// edge for over `ALONG_RUN` m without crossing it.
    pub along_water: f32,
    /// Street ends, other than a quay's or a country road's, within
    /// `BANK_END` m of inland water.
    pub bank_ends: Vec<Vec2>,
    /// A street end within `BANK_END` m of water and the nearest point of
    /// another street across water narrower than `FACING_WATER` m, within
    /// `FACING_REACH` m of it, with no crossing within `FACING_CLEAR` m.
    pub facing: Vec<(Vec2, Vec2)>,
    /// Centres of buildings whose ground is cut more than `PIT_DEPTH` m
    /// below the ground `PIT_OUT` m outside them on the side facing water
    /// within `PIT_WATER` m, and how deep.
    pub pits: Vec<(Vec2, f32)>,
}

impl TownMeasures {
    pub fn any(&self) -> bool {
        self.street_wet > 0.0 || !self.junctions_wet.is_empty() || !self.buildings_wet.is_empty() || self.along_water > 0.0 || !self.bank_ends.is_empty() || !self.facing.is_empty() || !self.pits.is_empty()
    }
}

fn in_poly(poly: &[Vec2], p: Vec2) -> bool {
    let mut inside = false;
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            inside = !inside;
        }
    }
    inside
}

/// Inland water over the cell under `p` (a lake or river, not the sea).
fn inland_wet(f: &Fields, p: Vec2) -> bool {
    if p.x < 0.0 || p.y < 0.0 || p.x >= f.size || p.y >= f.size {
        return false;
    }
    let i = f.idx(p.x, p.y);
    f.inland.get(&(i as u32)).is_some_and(|w| w.level - f.h[i] >= WET_DEPTH)
}

/// The nearest cell centre within `r` m of `p` that `wet` holds.
fn nearest_wet(f: &Fields, p: Vec2, r: f32, wet: impl Fn(Vec2) -> bool) -> Option<Vec2> {
    let cell = f.size / f.n as f32;
    let k = (r / cell).ceil() as i32;
    let (cx, cz) = ((p.x / cell).floor() as i32, (p.y / cell).floor() as i32);
    let mut best: Option<(f32, Vec2)> = None;
    for dz in -k..=k {
        for dx in -k..=k {
            let q = Vec2::new((cx + dx) as f32 + 0.5, (cz + dz) as f32 + 0.5) * cell;
            let d = q.distance(p);
            if d <= r && best.is_none_or(|b| d < b.0) && wet(q) {
                best = Some((d, q));
            }
        }
    }
    best.map(|b| b.1)
}

/// Measure a town against the final water; `decks` are every crossing's
/// line and half width, whose water is not the street's; `roads` the
/// world's road lines with their half widths, which a street may run on
/// into (a gate).
pub fn measure_town(t: &TownRec, f: &Fields, decks: &[(Vec<Vec2>, f32)], roads: &[(Vec<Vec2>, f32)]) -> TownMeasures {
    let mut m = TownMeasures::default();
    let near_line = |l: &[Vec2], p: Vec2, r: f32| l.windows(2).any(|w| seg_dist(w[0], w[1], p).0 <= r);
    let under_deck = |p: Vec2| decks.iter().any(|(l, h)| near_line(l, p, h + 0.5));
    for (pts, half) in &t.streets {
        let len = length(pts);
        let mut run = 0.0f32;
        let mut wet_run = false;
        let mut s = STEP * 0.5;
        while s < len {
            let p = point_at(pts, s);
            let dir = (point_at(pts, (s + 0.25).min(len)) - point_at(pts, (s - 0.25).max(0.0))).normalize_or_zero();
            let side = Vec2::new(-dir.y, dir.x);
            let centre = wet(f, p);
            if centre && !under_deck(p) {
                if !wet_run {
                    m.street_wet_at.push(p);
                }
                wet_run = true;
                m.street_wet += STEP;
            } else {
                wet_run = false;
            }
            let beside = !centre && [-1.0f32, 1.0].iter().any(|sg| [0.5f32, 1.5, 2.5, ALONG_WATER].iter().any(|d| wet(f, p + side * (sg * (half + d)))));
            if beside {
                run += STEP;
            } else {
                if run > ALONG_RUN {
                    m.along_water += run;
                }
                run = 0.0;
            }
            s += STEP;
        }
        if run > ALONG_RUN {
            m.along_water += run;
        }
    }
    for &j in &t.junctions {
        let r = JUNCTION_WET.ceil() as i32 + 1;
        let near = (-r..=r).any(|dz| (-r..=r).any(|dx| {
            let p = Vec2::new((j.x.floor() + dx as f32) + 0.5, (j.y.floor() + dz as f32) + 0.5);
            p.distance(j) <= JUNCTION_WET && wet(f, p)
        }));
        if near {
            m.junctions_wet.push(j);
        }
    }
    for poly in &t.buildings {
        if poly.len() < 3 {
            continue;
        }
        let (lo, hi) = poly.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(l, h), p| (l.min(*p), h.max(*p)));
        let centre = poly.iter().copied().sum::<Vec2>() / poly.len() as f32;
        let mut hit = false;
        let mut floor = f32::MAX;
        let mut z = lo.y.floor();
        while z <= hi.y {
            let mut x = lo.x.floor();
            while x <= hi.x {
                let p = Vec2::new(x + 0.5, z + 0.5);
                if in_poly(poly, p) {
                    hit |= wet(f, p);
                    floor = floor.min(f.height(p.x, p.y));
                }
                x += 1.0;
            }
            z += 1.0;
        }
        if hit {
            m.buildings_wet.push(centre);
            continue;
        }
        // A pit at the bank: the house's ground against the ground just
        // outside it on the side toward the nearest water.
        let reach = poly.iter().map(|p| p.distance(centre)).fold(0.0f32, f32::max);
        let Some(w) = nearest_wet(f, centre, reach + PIT_WATER, |q| wet(f, q)) else { continue };
        let Some(u) = (w - centre).try_normalize() else { continue };
        if floor == f32::MAX || poly.iter().map(|p| (*p - centre).dot(u)).fold(f32::MIN, f32::max) + PIT_WATER < w.distance(centre) {
            continue;
        }
        let across = Vec2::new(-u.y, u.x);
        let mut out = f32::MIN;
        for c in [-0.5f32, 0.0, 0.5] {
            // Out of the footprint along the water's way from a line
            // across its middle, then `PIT_OUT` m on.
            let start = centre + across * (c * reach);
            let mut d = 0.0;
            while d < reach * 2.0 && in_poly(poly, start + u * d) {
                d += STEP;
            }
            let q = start + u * (d + PIT_OUT);
            if !wet(f, q) {
                out = out.max(f.height(q.x, q.y));
            }
        }
        if out - floor > PIT_DEPTH {
            m.pits.push((centre, out - floor));
        }
    }

    // Street ends: an end node of one street only, not on another street,
    // not at a deck's end, and not run on into a road.
    let mut ends: Vec<(Vec2, usize)> = Vec::new();
    for (k, (pts, _)) in t.streets.iter().enumerate() {
        for p in [pts[0], pts[pts.len() - 1]] {
            let shared = t.streets.iter().enumerate().any(|(j, (o, h))| j != k && (o[0].distance(p) < SNAP || o[o.len() - 1].distance(p) < SNAP || near_line(o, p, h + 0.5)));
            let at_deck = decks.iter().any(|(l, h)| near_line(l, p, h + 1.5));
            let on_road = roads.iter().any(|(l, h)| near_line(l, p, h + 0.5));
            if !shared && !at_deck && !on_road {
                ends.push((p, k));
            }
        }
    }
    let rank = |k: usize| t.ranks.get(k).copied().unwrap_or(0);
    for &(p, k) in &ends {
        let r = rank(k);
        if r == crate::world::town::rank::COUNTRY || nearest_wet(f, p, BANK_END, |q| inland_wet(f, q)).is_none() {
            continue;
        }
        if r != crate::world::town::rank::QUAY {
            m.bank_ends.push(p);
        }
        // Facing: the nearest point of another street within reach whose
        // straight line from the end crosses one stretch of water, narrow,
        // with no crossing near it.
        let mut best: Option<(f32, Vec2)> = None;
        for (j, (o, _)) in t.streets.iter().enumerate() {
            if j == k {
                continue;
            }
            let len = length(o);
            let mut s = 0.0;
            while s <= len {
                let q = point_at(o, s);
                s += 1.0;
                let d = p.distance(q);
                if d > FACING_REACH || best.is_some_and(|b| d >= b.0) {
                    continue;
                }
                let (mut runs, mut wet_len, mut mid, mut was) = (0, 0.0f32, Vec2::ZERO, false);
                let n = (d / STEP).ceil().max(1.0) as usize;
                for i in 0..=n {
                    let x = p.lerp(q, i as f32 / n as f32);
                    let w = wet(f, x);
                    if w {
                        if !was {
                            runs += 1;
                        }
                        wet_len += d / n as f32;
                        mid = x;
                    }
                    was = w;
                }
                if runs == 1 && wet_len < FACING_WATER && !decks.iter().any(|(l, _)| near_line(l, mid, FACING_CLEAR)) {
                    best = Some((d, q));
                }
            }
        }
        if let Some((_, q)) = best {
            if !m.facing.iter().any(|(a, b)| a.distance(q) < 2.0 && b.distance(p) < 2.0) {
                m.facing.push((p, q));
            }
        }
    }
    m
}

/// Carry an approach shorter than `APPROACH` m on along the streets and
/// roads in `lines` (each with its half width), the way the street the deck
/// carries goes on: from its last point, along the widest line that passes
/// within `NO_APPROACH` m of it (a lane leaving a junction is not the
/// street), and of those the one that runs most nearly straight on. A
/// street that ends at a junction just off
/// a deck (plan 2 cuts each street back at its junctions) has its approach
/// carried through the junction, so a turn there counts as the approach's
/// bend. An empty approach starts at the end, straight out.
fn extend_approach(approach: &mut Vec<Vec2>, at: Vec2, out: Vec2, lines: &[(&[Vec2], f32)]) {
    if approach.is_empty() {
        approach.push(at);
    }
    for _ in 0..4 {
        let have = length(approach);
        if have >= APPROACH - 0.5 {
            break;
        }
        let p = *approach.last().unwrap();
        let dir = if approach.len() >= 2 { (p - approach[approach.len() - 2]).normalize_or(out) } else { out };
        // The best continuation: a line near p, a direction along it, and
        // how straight on that is.
        let mut cands: Vec<(f32, f32, &[Vec2], f32, f32)> = Vec::new();
        for &(l, half) in lines {
            if l.len() < 2 {
                continue;
            }
            let s = station(l, p);
            let q = point_at(l, s);
            if q.distance(p) > NO_APPROACH {
                continue;
            }
            let len = length(l);
            for sign in [1.0f32, -1.0] {
                let ahead = (s + sign * 2.0).clamp(0.0, len);
                if (ahead - s).abs() < 1.0 {
                    continue;
                }
                let d = (point_at(l, ahead) - q).normalize_or_zero();
                // Never back the way it came.
                if d.dot(dir) > -0.5 {
                    cands.push((half, d.dot(dir), l, s, sign));
                }
            }
        }
        let widest = cands.iter().map(|c| c.0).fold(f32::MIN, f32::max);
        let Some(&(_, _, l, s, sign)) = cands.iter().filter(|c| c.0 >= widest - 0.25).max_by(|a, b| a.1.total_cmp(&b.1)) else { break };
        let len = length(l);
        let mut d = 1.0;
        let before = approach.len();
        while have + d <= APPROACH + 1e-3 {
            let t = s + sign * d;
            if !(0.0..=len).contains(&t) {
                break;
            }
            approach.push(point_at(l, t));
            d += 1.0;
        }
        if approach.len() == before {
            break;
        }
    }
    if approach.len() < 2 {
        approach.clear();
    }
}

/// A bucket grid of segments to walk on, each with the record it belongs to
/// (none for streets and roads).
struct Walk {
    segs: Vec<(Vec2, Vec2, f32, Option<usize>)>,
    grid: HashMap<(i32, i32), Vec<u32>>,
}

const WALK_BUCKET: f32 = 16.0;

impl Walk {
    fn new(segs: Vec<(Vec2, Vec2, f32, Option<usize>)>) -> Walk {
        let mut grid: HashMap<(i32, i32), Vec<u32>> = HashMap::default();
        for (k, (a, b, h, _)) in segs.iter().enumerate() {
            let (lo, hi) = (a.min(*b) - Vec2::splat(*h), a.max(*b) + Vec2::splat(*h));
            for bz in (lo.y / WALK_BUCKET).floor() as i32..=(hi.y / WALK_BUCKET).floor() as i32 {
                for bx in (lo.x / WALK_BUCKET).floor() as i32..=(hi.x / WALK_BUCKET).floor() as i32 {
                    grid.entry((bx, bz)).or_default().push(k as u32);
                }
            }
        }
        Walk { segs, grid }
    }

    fn on(&self, p: Vec2, not: usize) -> bool {
        let key = ((p.x / WALK_BUCKET).floor() as i32, (p.y / WALK_BUCKET).floor() as i32);
        self.grid.get(&key).is_some_and(|l| {
            l.iter().any(|&k| {
                let (a, b, h, rec) = self.segs[k as usize];
                rec != Some(not) && seg_dist(a, b, p).0 <= h
            })
        })
    }
}

/// Whether point `p` at height `y` is on a tunnel's floor: within its
/// radius of the centre line and in its lower half.
fn in_tunnel(t: &Tube, p: Vec2, y: f32) -> bool {
    let (d, s) = seg_dist(xz(t.a), xz(t.b), p);
    let c = t.a.y + (t.b.y - t.a.y) * s;
    d <= t.r && y >= c - t.r - FLOOR_NEAR && y <= c + FLOOR_NEAR
}

/// Whether placed structure `pl` has a floor under point `p` within
/// `FLOOR_NEAR` m of height `y`, with `HEADROOM` m of air over it: a gate
/// tower's passage, or a landing or platform built as part of it.
fn structure_floor(pl: &crate::world::fields::Placed, sh: &crate::world::shape::Shape, p: Vec2, y: f32) -> bool {
    let (vx, vz) = ((p.x * 4.0).floor() as i32, (p.y * 4.0).floor() as i32);
    let (w, d) = crate::world::shape::rotated_size(sh.size, pl.rot);
    let (rx, rz) = (vx - pl.origin[0], vz - pl.origin[2]);
    if rx < 0 || rz < 0 || rx >= w || rz >= d {
        return false;
    }
    let (lx, lz) = crate::world::shape::unrotate(rx, rz, sh.size, pl.rot);
    let solid = |r: i32| !matches!(sh.get(lx, r, lz).0, AIR | KEEP_AIR);
    // The voxel row whose bottom is at height `y`.
    let want = (y * 4.0).round() as i32 - pl.origin[1];
    let near = (FLOOR_NEAR * 4.0) as i32;
    let clear = (HEADROOM * 4.0) as i32;
    // A floor of its own, or the ground under a covered way through it at
    // its foot (a gate tower's arch).
    let covered = |r: i32| (r + clear..sh.size[1]).any(solid);
    (want - near..=want + near).any(|r| r >= 0 && r < sh.size[1] && (r..r + clear).all(|q| !solid(q)) && if r == 0 { covered(r) } else { solid(r - 1) })
}

/// A town deck's ends against the streets that leave them: a fault where
/// the deck is more than `WIDTH_STEP` times as wide as the widest street or
/// road (`lines`, with half widths) whose surface takes in the point 1.5 m
/// off the end, or where none does.
fn width_steps(rec: &Record, lines: &[(Vec<Vec2>, f32)]) -> Vec<Fault> {
    let mut out = Vec::new();
    for (k, e) in rec.ends.iter().enumerate() {
        if e.open {
            continue;
        }
        let p = e.at + e.out * 1.5;
        // A line that reaches on out past the end: not the deck's own way.
        let out_past = |w: &[Vec2]| w.iter().any(|q| (*q - e.at).dot(e.out) > 1.0);
        let off = |q: Vec2| (q - e.at).dot(e.out);
        let mut widest = 0.0f32;
        for (k, (l, h)) in lines.iter().enumerate() {
            if !l.windows(2).any(|w| seg_dist(w[0], w[1], p).0 <= h + 0.5 && out_past(w)) {
                continue;
            }
            // A line that stops within `WIDTH_RUN` m of the end is the
            // deck's own lead: what counts is the street it hands on to.
            let far = if off(l[0]) > off(l[l.len() - 1]) { l[0] } else { l[l.len() - 1] };
            let width = if far.distance(e.at) >= WIDTH_RUN {
                *h
            } else {
                let on = lines.iter().enumerate().filter(|(j, (m, g))| *j != k && m.windows(2).any(|w| seg_dist(w[0], w[1], far).0 <= g + 0.5));
                on.map(|(_, (_, g))| *g).fold(0.0f32, f32::max).min(*h)
            };
            widest = widest.max(width);
        }
        if rec.half > widest * WIDTH_STEP {
            let detail = if widest > 0.0 {
                format!("deck {:.1} m wide; the widest street off this end {:.1} m", rec.half * 2.0, widest * 2.0)
            } else {
                format!("deck {:.1} m wide; no street leaves this end", rec.half * 2.0)
            };
            out.push(Fault { what: "width step", end: Some(k), value: widest * 2.0, detail });
        }
    }
    out
}

/// Measure every crossing and town the chronicle recorded, against the
/// final ground and water, and say what was found: a line per crossing, a
/// line per town with a non-zero measure, and a total. With
/// `VG_TOWN_SKETCH` set, the same lines and each fault's numbers go to
/// `<world>_crossings.txt` there. Something to walk on (for "no approach")
/// is a graded road or path cell (`Water::Path`), a town street, a street
/// carried to a bridge, a road line (`route::RoadLines`), a graded ribbon
/// segment, another crossing's deck, the floor of a tunnel in `tubes` (a
/// `passage`, a lava tube) or a floor in a placed structure, at about the
/// deck's height.
pub fn audit(cx: &mut EventCtx, world: &str, tubes: &[Tube]) -> Vec<String> {
    let cr = cx.state.take::<Crossings>();
    let mut segs: Vec<(Vec2, Vec2, f32, Option<usize>)> = Vec::new();
    // The walk segments that are a stair's flights: walked on, but not an
    // approach whose grade means anything.
    let mut stairs: Vec<usize> = Vec::new();
    for s in &cx.state.get::<crate::world::city::City>().streets {
        segs.push((s.a, s.b, s.half.max(s.half_b) + s.walk.max(s.walk_b), None));
    }
    for (pts, h) in &cx.state.get::<route::RoadLines>().0 {
        for w in pts.windows(2) {
            segs.push((w[0], w[1], *h, None));
        }
    }
    {
        let r = cx.state.get::<route::ribbon::Ribbons>();
        for s in r.segs.iter().filter(|s| !s.decked) {
            if let Some(k) = r.kits.get(s.kit as usize).filter(|k| k.ground == route::kit::Ground::Grade && k.half >= FOOTPATH) {
                if s.stair {
                    stairs.push(segs.len());
                }
                segs.push((xz(s.a), xz(s.b), k.half, None));
            }
        }
    }
    for t in &cr.towns {
        for (pts, h) in &t.streets {
            for w in pts.windows(2) {
                segs.push((w[0], w[1], *h, None));
            }
        }
    }
    for (k, r) in cr.records.iter().enumerate() {
        for w in r.line.windows(2) {
            segs.push((xz(w[0]), xz(w[1]), r.half, Some(k)));
        }
    }
    // The lines an approach is carried on along: every street and road, as
    // the walk segments without the decks.
    let seg_lines: Vec<(Vec<Vec2>, f32)> = segs.iter().enumerate().filter(|(i, s)| s.3.is_none() && stairs.binary_search(i).is_err()).map(|(_, s)| (vec![s.0, s.1], s.2)).collect();
    let mut whole: Vec<(Vec<Vec2>, f32)> = cr.towns.iter().flat_map(|t| t.streets.iter().cloned()).collect();
    whole.extend(cx.state.get::<route::RoadLines>().0.iter().cloned());
    let roads: Vec<(&[Vec2], f32)> = whole.iter().chain(seg_lines.iter()).map(|l| (&l.0[..], l.1)).collect();
    let walk = Walk::new(segs);
    let f = &cx.f;
    let path = |p: Vec2| p.x >= 0.0 && p.y >= 0.0 && p.x < f.size && p.y < f.size && f.water[f.idx(p.x, p.y)] == Water::Path;
    // Ground a `path` event painted: a surface material on taken ground
    // that is not water, laid by some other event than the crossing's own
    // (whose landing is surfaced too).
    let painted = |p: Vec2, own: u16| {
        let i = f.idx(p.x, p.y);
        p.x >= 0.0 && p.y >= 0.0 && p.x < f.size && p.y < f.size && f.surface[i] != 0 && f.occupied[i] && f.water[i] == Water::None && f.cause.get(i).is_none_or(|&c| c != own)
    };
    let tubes: Vec<&Tube> = tubes.iter().filter(|t| xz(t.a).distance(xz(t.b)) >= 0.5).collect();
    let tunnel = |p: Vec2, y: f32| tubes.iter().any(|t| in_tunnel(t, p, y));
    let (placed, shapes) = (&cx.placed, &cx.shapes);
    let floor = |p: Vec2, y: f32| placed.iter().any(|pl| structure_floor(pl, &shapes[pl.shape], p, y));

    let mut lines = Vec::new();
    let mut file = Vec::new();
    let mut faulty = 0;
    let mut hidden = 0;
    let mut by_fault: Vec<(&'static str, usize)> = Vec::new();
    let mut by_kind = [0usize; 4];
    let mut faulty_kind = [0usize; 4];
    let mut town_faults: Vec<String> = Vec::new();
    for (k, rec) in cr.records.iter().enumerate() {
        let on = |p: Vec2, y: f32| path(p) || painted(p, rec.cause) || walk.on(p, k) || tunnel(p, y) || floor(p, y);
        let mut rec = rec.clone();
        let half = rec.half;
        let tops = [rec.line[0].y, rec.line[rec.line.len() - 1].y];
        for (j, e) in rec.ends.iter_mut().enumerate() {
            // A placed bridge's end stands in the water when all the
            // ground off it is water (a chain's inner end), read again
            // here along its way out.
            if rec.kind == Kind::Placed {
                let across = Vec2::new(-e.out.y, e.out.x);
                e.open = [0.5f32, 1.5, 2.5].iter().all(|&d| [-1.0f32, -0.5, 0.0, 0.5, 1.0].iter().all(|&c| wet(f, e.at + e.out * d + across * (c * half))));
            }
            let p = e.at + e.out * 1.5;
            e.passage = !e.open && (tunnel(p, tops[j]) || floor(p, tops[j]));
        }
        for e in rec.ends.iter_mut().filter(|e| !e.open) {
            // An end that meets another crossing's deck (a chain's next
            // bay) is open, as half a town bridge is.
            let meets = cr.records.iter().enumerate().any(|(j, o)| j != k && o.line.windows(2).any(|w| seg_dist(xz(w[0]), xz(w[1]), e.at).0 <= o.half + 1.0));
            if meets {
                e.open = true;
                continue;
            }
            // A placed bridge with no road joined to it carries no street:
            // whatever passes its end (a quay, a square) is not its approach.
            if rec.kind != Kind::Placed || !e.approach.is_empty() {
                extend_approach(&mut e.approach, e.at, e.out, &roads);
            }
        }
        let rec = &rec;
        let mut faults = measure(rec, f, &on);
        if rec.kind == Kind::Deck && !underground(rec, f) {
            faults.extend(width_steps(rec, &whole));
        }
        let ki = Kind::ALL.iter().position(|x| *x == rec.kind).unwrap_or(0);
        by_kind[ki] += 1;
        let mid = deck_at(&rec.line, deck_len(&rec.line) * 0.5);
        let head = format!("crossing {} {} at {:.0},{:.0} span {:.0} m", rec.kind.name(), rec.label, mid.x, mid.z, deck_len(&rec.line));
        if underground(rec, f) {
            hidden += 1;
            lines.push(format!("{head}: not measured (under the ground: a cave)"));
            file.push(format!("{head}: not measured (under the ground: a cave)"));
        } else if faults.is_empty() {
            lines.push(format!("{head}: ok"));
            file.push(format!("{head}: ok"));
        } else {
            faulty += 1;
            faulty_kind[ki] += 1;
            let line = format!("{head}: FAULT {}", faults.iter().map(|x| x.short(rec)).collect::<Vec<_>>().join("; "));
            file.push(line.clone());
            // Each end as the audit read it.
            for (j, e) in rec.ends.iter().enumerate() {
                let top = if j == 0 { rec.line[0].y } else { rec.line[rec.line.len() - 1].y };
                file.push(format!(
                    "    {} end at {:.1},{:.1}: top {top:.2} m, ground there {:.2} m{}{}{}, approach {:.0} m",
                    side_name(e.out),
                    e.at.x,
                    e.at.y,
                    f.height(e.at.x, e.at.y),
                    if e.open { ", open" } else { "" },
                    if e.held { ", held" } else { "" },
                    if e.passage { ", into a tunnel or structure" } else { "" },
                    length(&e.approach)
                ));
            }
            for x in &faults {
                file.push(format!("    {}: {}", x.short(rec), x.detail));
                match by_fault.iter_mut().find(|b| b.0 == x.what) {
                    Some(b) => b.1 += 1,
                    None => by_fault.push((x.what, 1)),
                }
            }
            if matches!(rec.kind, Kind::Deck | Kind::Culvert) {
                town_faults.push(line.clone());
            }
            lines.push(line);
        }
    }
    let decks: Vec<(Vec<Vec2>, f32)> = cr.records.iter().map(|r| (r.line.iter().map(|v| xz(*v)).collect(), r.half)).collect();
    let road_lines = cx.state.get::<route::RoadLines>().0.clone();
    let mut warn = Vec::new();
    for line in &town_faults {
        if WARN_TOWN_CROSSING {
            warn.push(format!("bridge audit: {line}"));
        }
    }
    for t in &cr.towns {
        let m = measure_town(t, f, &decks, &road_lines);
        if !m.any() {
            continue;
        }
        let pts = |v: &[Vec2]| v.iter().map(|p| format!("{:.0},{:.0}", p.x, p.y)).collect::<Vec<_>>().join(" ");
        let list = |v: &[Vec2]| if v.is_empty() { String::new() } else { format!(" ({})", pts(v)) };
        let line = format!(
            "town {}: street under water {:.0} m{}; junctions on water {}{}; buildings on water {}{}; street along water {:.0} m; bank ends {}{}; facing across water {}{}; pits at the bank {}{}",
            t.label,
            m.street_wet,
            list(&m.street_wet_at),
            m.junctions_wet.len(),
            list(&m.junctions_wet),
            m.buildings_wet.len(),
            list(&m.buildings_wet),
            m.along_water,
            m.bank_ends.len(),
            list(&m.bank_ends),
            m.facing.len(),
            if m.facing.is_empty() { String::new() } else { format!(" ({})", m.facing.iter().map(|(a, b)| format!("{:.0},{:.0} to {:.0},{:.0}", a.x, a.y, b.x, b.y)).collect::<Vec<_>>().join(" ")) },
            m.pits.len(),
            if m.pits.is_empty() { String::new() } else { format!(" ({})", m.pits.iter().map(|(c, d)| format!("{:.0},{:.0} {d:.1} m", c.x, c.y)).collect::<Vec<_>>().join(" ")) },
        );
        lines.push(line.clone());
        file.push(line);
        if WARN_TOWN_WATER && (m.street_wet > 0.0 || !m.junctions_wet.is_empty() || !m.buildings_wet.is_empty()) {
            warn.push(format!("bridge audit: town {}: street under water {:.0} m, junctions on water {}, buildings on water {}", t.label, m.street_wet, m.junctions_wet.len(), m.buildings_wet.len()));
        }
        if WARN_BANK_ENDS && !m.bank_ends.is_empty() {
            warn.push(format!("bridge audit: town {}: {} street ends within {BANK_END} m of inland water{}", t.label, m.bank_ends.len(), list(&m.bank_ends)));
        }
    }
    // Placed structures whose foot is under the water: something authored
    // at a fixed place that the water's final level has drowned. Bridges,
    // and structures based on the sea or its bed, belong in water.
    let mut sunk = 0;
    for p in &cx.placed {
        let sd = &cx.lib.structures[p.def];
        if sd.base.is_some() || sd.tags.iter().any(|t| t == "bridge") {
            continue;
        }
        let (x0, z0, x1, z1) = p.footprint(&cx.shapes);
        let c = Vec2::new((x0 + x1) as f32, (z0 + z1) as f32) * 0.5 * 0.25;
        if c.x < 0.0 || c.y < 0.0 || c.x >= f.size || c.y >= f.size {
            continue;
        }
        let foot = p.origin[1] as f32 * 0.25;
        let Some(level) = f.standing_water(f.idx(c.x, c.y)) else { continue };
        if level - foot >= SUNK_FOOT {
            sunk += 1;
            let line = format!("structure {} (event {}) at {:.0},{:.0}: foot {:.2} m under water", sd.name, p.cause, c.x, c.y, level - foot);
            lines.push(line.clone());
            file.push(line);
        }
    }
    if sunk > 0 {
        let line = format!("structures under water: {sunk}");
        lines.push(line.clone());
        file.push(line);
    }
    let kinds = Kind::ALL.iter().enumerate().filter(|(i, _)| by_kind[*i] > 0).map(|(i, k)| format!("{} {} ({} with faults)", k.name(), by_kind[i], faulty_kind[i])).collect::<Vec<_>>().join(", ");
    let total = format!(
        "crossings: {}{}{}, with faults: {faulty}; faults by kind: {}",
        cr.records.len(),
        if kinds.is_empty() { String::new() } else { format!(" ({kinds})") },
        if hidden > 0 { format!(", {hidden} in caves not measured") } else { String::new() },
        if by_fault.is_empty() { "none".to_string() } else { by_fault.iter().map(|(w, n)| format!("{w} {n}")).collect::<Vec<_>>().join(", ") }
    );
    lines.push(total.clone());
    file.push(total);
    cx.warnings.extend(warn);
    if let Some(dir) = lur_base::knob::VG_TOWN_SKETCH.get() {
        let path = std::path::Path::new(&dir).join(format!("{}_crossings.txt", world.to_lowercase()));
        let _ = std::fs::write(path, file.join("\n") + "\n");
    }
    lines.into_iter().map(|l| format!("  {l}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::fields::Wet;

    /// 64 m of flat ground 12 m up, with a river 8 m wide along z 28..36
    /// (bed 7 m, water at 9.5 m).
    fn river() -> Fields {
        let mut f = Fields::new(64.0, 0.0);
        for i in 0..f.n * f.n {
            let p = f.centre(i);
            if (28.0..36.0).contains(&p.y) {
                f.h[i] = 7.0;
                f.inland.insert(i as u32, Wet { level: 9.5, flow: [0.0, 0.0], ebb: 0.0 });
            } else {
                f.h[i] = 12.0;
            }
        }
        f
    }

    fn end(at: Vec2, out: Vec2) -> End {
        let approach = (0..=12).map(|d| at + out * d as f32).collect();
        End { at, out, open: false, held: true, approach, passage: false }
    }

    /// A level deck 12 m up from z 20 to z 44 at x 32, square across the river.
    fn clean() -> Record {
        Record {
            kind: Kind::Deck,
            label: "test".into(),
            line: (0..=24).map(|k| Vec3::new(32.0, 12.0, 20.0 + k as f32)).collect(),
            half: 2.5,
            slab: BRIDGE_SLAB,
            ends: [end(Vec2::new(32.0, 20.0), Vec2::new(0.0, -1.0)), end(Vec2::new(32.0, 44.0), Vec2::new(0.0, 1.0))],
            piers: Vec::new(),
            cause: 1,
        }
    }

    fn whats(r: &Record, f: &Fields) -> Vec<&'static str> {
        measure(r, f, &|_, _| true).iter().map(|x| x.what).collect()
    }

    #[test]
    fn a_clean_bridge_is_quiet() {
        let f = river();
        assert!(whats(&clean(), &f).is_empty(), "{:?}", measure(&clean(), &f, &|_, _| true));
    }

    /// A deck in a cave, under the surface the height field holds, is not
    /// measured against it.
    #[test]
    fn a_cave_bridge_is_left_alone() {
        let f = river();
        let mut r = clean();
        for v in &mut r.line {
            v.y = 2.0;
        }
        assert!(underground(&r, &f));
        assert!(measure(&r, &f, &|_, _| false).is_empty());
        assert!(!underground(&clean(), &f));
    }

    #[test]
    fn end_step_and_hanging() {
        let f = river();
        let mut r = clean();
        for v in &mut r.line {
            v.y = 13.5;
        }
        assert!(whats(&r, &f).contains(&"end step"));
        assert!(!whats(&r, &f).contains(&"end hanging"), "held ends never hang");
        r.ends[0].held = false;
        let w = whats(&r, &f);
        assert!(w.contains(&"end hanging"), "{w:?}");
        assert_eq!(measure(&r, &f, &|_, _| true).iter().filter(|x| x.what == "end hanging").count(), 1, "only the end with no fill");
    }

    #[test]
    fn end_sunk() {
        let mut f = river();
        for z in 19..23 {
            for x in 35..37 {
                f.h[z * f.n + x] = 13.5;
            }
        }
        assert_eq!(whats(&clean(), &f), vec!["end sunk"]);
    }

    #[test]
    fn approach_bend_offset_and_none() {
        let f = river();
        let mut r = clean();
        // Off the north end the street turns west at once.
        r.ends[0].approach = (0..=12).map(|d| Vec2::new(32.0 - d as f32, 20.0)).collect();
        assert!(whats(&r, &f).contains(&"approach bend"));
        let mut r = clean();
        r.ends[0].approach = (0..=12).map(|d| Vec2::new(34.0, 20.0 - d as f32)).collect();
        let w = whats(&r, &f);
        assert!(w.contains(&"approach offset") && !w.contains(&"approach bend"), "{w:?}");
        let r = clean();
        let w: Vec<_> = measure(&r, &f, &|p: Vec2, _| p.y > 30.0).iter().map(|x| (x.what, x.end)).collect();
        assert_eq!(w, vec![("no approach", Some(0))]);
        let mut r = clean();
        r.ends[0].open = true;
        assert!(measure(&r, &f, &|p: Vec2, _| p.y > 30.0).is_empty(), "an open end needs no approach");
    }

    #[test]
    fn approach_grade() {
        let mut f = river();
        // North of the bridge the ground climbs 1 in 3 from 2 m off the end.
        for z in 0..18 {
            for x in 0..64 {
                f.h[z * f.n + x] = 12.0 + (18.0 - (z as f32 + 0.5)) / 3.0;
            }
        }
        let w = whats(&clean(), &f);
        assert!(w.contains(&"approach grade"), "{w:?}");
    }

    #[test]
    fn clearance_and_dry() {
        let f = river();
        let mut r = clean();
        for v in &mut r.line {
            v.y = 10.0;
        }
        for e in &mut r.ends {
            e.held = true;
        }
        let c = measure(&r, &f, &|_, _| true).into_iter().find(|x| x.what == "clearance").expect("clearance");
        assert!(c.value < 0.0, "under water: {}", c.value);
        // A culvert's top over the water is its test.
        r.kind = Kind::Culvert;
        assert!(!whats(&r, &f).contains(&"clearance"));
        // Over no water at all.
        let mut r = clean();
        for v in &mut r.line {
            v.x = 10.0;
            v.z -= 18.0;
        }
        for e in &mut r.ends {
            e.at.x = 10.0;
            e.at.y -= 18.0;
            for p in &mut e.approach {
                p.x = 10.0;
                p.y = (p.y - 18.0).max(0.5);
            }
        }
        assert!(whats(&r, &f).contains(&"dry bridge"));
    }

    #[test]
    fn skew_reads_the_waters_line() {
        let f = river();
        assert!(skew(&f, Vec2::new(32.0, 20.0), Vec2::new(32.0, 44.0)).unwrap() < 1.0);
        let off = skew(&f, Vec2::new(20.0, 20.0), Vec2::new(44.0, 44.0)).unwrap();
        assert!((off - 45.0).abs() < 3.0, "{off}");
        let mut r = clean();
        r.line = (0..=24).map(|k| Vec3::new(20.0 + k as f32, 12.0, 20.0 + k as f32)).collect();
        let d = Vec2::new(1.0, 1.0).normalize();
        r.ends = [end(Vec2::new(20.0, 20.0), -d), end(Vec2::new(44.0, 44.0), d)];
        assert!(whats(&r, &f).contains(&"skew"));
    }

    #[test]
    fn piers() {
        // A river 24 m wide, z 20..44.
        let mut f = Fields::new(64.0, 0.0);
        for i in 0..f.n * f.n {
            let p = f.centre(i);
            f.h[i] = if (20.0..44.0).contains(&p.y) { 7.0 } else { 12.0 };
            if (20.0..44.0).contains(&p.y) {
                f.inland.insert(i as u32, Wet { level: 9.5, flow: [0.0, 0.0], ebb: 0.0 });
            }
        }
        let mut r = clean();
        r.line = (0..=40).map(|k| Vec3::new(32.0, 12.0, 12.0 + k as f32)).collect();
        r.ends = [end(Vec2::new(32.0, 12.0), Vec2::new(0.0, -1.0)), end(Vec2::new(32.0, 52.0), Vec2::new(0.0, 1.0))];
        assert!(whats(&r, &f).contains(&"wet span without a pier"));
        r.piers = vec![Vec2::new(32.0, 32.0)];
        assert!(whats(&r, &f).is_empty(), "{:?}", measure(&r, &f, &|_, _| true));
        r.piers.push(Vec2::new(32.0, 14.0));
        assert_eq!(whats(&r, &f), vec!["pier on dry ground"]);
        // A placed structure's piers are not its own business here.
        r.kind = Kind::Placed;
        r.piers.clear();
        assert!(whats(&r, &f).is_empty());
    }

    #[test]
    fn town_measures() {
        let f = river();
        // A street across the river with a deck over it, and one that runs
        // into it with none.
        let t = TownRec {
            label: "t".into(),
            ranks: Vec::new(),
            streets: vec![
                (vec![Vec2::new(32.0, 4.0), Vec2::new(32.0, 60.0)], 3.0),
                (vec![Vec2::new(10.0, 10.0), Vec2::new(10.0, 31.0)], 3.0),
                // Along the north bank, its edge 2 m off the water.
                (vec![Vec2::new(40.0, 24.0), Vec2::new(62.0, 24.0)], 2.0),
            ],
            junctions: vec![Vec2::new(10.5, 27.5), Vec2::new(50.0, 10.0)],
            buildings: vec![vec![Vec2::new(16.0, 30.0), Vec2::new(22.0, 30.0), Vec2::new(22.0, 36.0), Vec2::new(16.0, 36.0)], vec![Vec2::new(16.0, 4.0), Vec2::new(22.0, 4.0), Vec2::new(22.0, 10.0), Vec2::new(16.0, 10.0)]],
        };
        let decks = vec![(vec![Vec2::new(32.0, 20.0), Vec2::new(32.0, 44.0)], 2.5)];
        let m = measure_town(&t, &f, &decks, &[]);
        assert!((m.street_wet - 3.0).abs() < 0.6, "{}", m.street_wet);
        assert_eq!(m.junctions_wet, vec![Vec2::new(10.5, 27.5)]);
        assert_eq!(m.buildings_wet.len(), 1);
        assert!(m.along_water > 15.0, "{}", m.along_water);
        // Nothing near water: all quiet.
        let far = TownRec { label: "t".into(), ranks: Vec::new(), streets: vec![(vec![Vec2::new(4.0, 4.0), Vec2::new(60.0, 4.0)], 3.0)], junctions: vec![Vec2::new(30.0, 4.0)], buildings: Vec::new() };
        assert!(!measure_town(&far, &f, &decks, &[]).any());
    }

    /// A street cut back 2 m short of a junction just off a deck's end is
    /// carried on through it along the wider street, turn and all.
    #[test]
    fn approach_carried_through_a_junction() {
        let mut a = vec![Vec2::new(0.0, 0.0), Vec2::new(1.0, 0.0), Vec2::new(2.0, 0.0)];
        let deck_street = [Vec2::new(-30.0, 0.0), Vec2::new(4.0, 0.0)];
        let main = [Vec2::new(4.0, 0.0), Vec2::new(4.0, 30.0)];
        let lane = [Vec2::new(4.0, 0.0), Vec2::new(30.0, 4.0)];
        let lines: Vec<(&[Vec2], f32)> = vec![(&deck_street, 4.0), (&main, 4.0), (&lane, 1.5)];
        extend_approach(&mut a, Vec2::ZERO, Vec2::X, &lines);
        assert!(length(&a) > 11.0);
        let far = point_at(&a, 10.0);
        assert!(far.y > 5.0 && far.x < 5.0, "turned down the main street: {far}");
        // Unknown: from the end, along whatever passes it.
        let mut b = Vec::new();
        extend_approach(&mut b, Vec2::new(4.0, 1.0), Vec2::Y, &lines);
        assert!(point_at(&b, 8.0).y > 8.0);
    }

    #[test]
    fn approach_follows_the_street() {
        let street = vec![Vec2::new(0.0, 0.0), Vec2::new(20.0, 0.0), Vec2::new(40.0, 0.0)];
        let a = approach_along(&street, Vec2::new(15.0, 0.0), Vec2::new(30.0, 0.0));
        assert_eq!(a.len(), 13);
        assert!(a[12].distance(Vec2::new(3.0, 0.0)) < 1e-3);
        let b = approach_along(&street, Vec2::new(35.0, 0.0), Vec2::new(20.0, 0.0));
        assert_eq!(b.len(), 6, "stops at the street's end");
    }

    /// A placed bridge with no road to it is walked onto over level dry
    /// ground; one whose end meets a drop has no way on.
    #[test]
    fn a_placed_bridge_on_open_ground() {
        let f = river();
        let mut r = clean();
        r.kind = Kind::Placed;
        for e in &mut r.ends {
            e.approach.clear();
        }
        assert!(measure(&r, &f, &|_, _| false).is_empty(), "{:?}", measure(&r, &f, &|_, _| false));
        for v in &mut r.line {
            v.y = 14.0;
        }
        let w: Vec<_> = measure(&r, &f, &|_, _| false).iter().map(|x| x.what).collect();
        assert!(w.contains(&"no approach") && w.contains(&"end step"), "{w:?}");
        assert!(!w.contains(&"approach grade"), "no road to it, so no approach to grade: {w:?}");
    }

    /// A road on a slope has a bank cut on its uphill side: beside a route
    /// span or a placed bridge that is not a sunk end, but a bank on both
    /// sides (a cutting) is, as is one bank beside a town deck.
    #[test]
    fn end_sunk_needs_a_cutting_off_town() {
        let mut f = river();
        for z in 19..23 {
            for x in 35..37 {
                f.h[z * f.n + x] = 13.5;
            }
        }
        let mut r = clean();
        r.kind = Kind::Span;
        assert!(!whats(&r, &f).contains(&"end sunk"), "{:?}", whats(&r, &f));
        for z in 19..23 {
            for x in 27..29 {
                f.h[z * f.n + x] = 13.5;
            }
        }
        assert!(whats(&r, &f).contains(&"end sunk"));
    }

    /// A route that doubles back over a drop: one fault, and its ends,
    /// which would read each other's leg, are not measured.
    #[test]
    fn a_hairpin_span() {
        let f = river();
        let mut r = clean();
        r.kind = Kind::Span;
        // Out from the north bank and back within 3 m, over the water.
        let u: Vec<Vec2> = [(30.0, 26.0), (30.0, 29.0), (31.0, 30.0), (32.0, 30.0), (33.0, 29.0), (33.0, 26.0)].iter().map(|&(x, z)| Vec2::new(x, z)).collect();
        r.line = u[1..5].iter().map(|p| Vec3::new(p.x, 12.0, p.y)).collect();
        r.ends = [end(u[1], Vec2::new(0.0, -1.0)), end(u[4], Vec2::new(0.0, -1.0))];
        r.ends[0].approach = (0..=12).map(|d| Vec2::new(30.0, 29.0 - d as f32)).collect();
        r.ends[1].approach = (0..=12).map(|d| Vec2::new(33.0, 29.0 - d as f32)).collect();
        let w = whats(&r, &f);
        assert!(w.contains(&"hairpin") && !w.iter().any(|x| x.starts_with("end") || x.starts_with("approach")), "{w:?}");
        assert!(!whats(&clean(), &f).contains(&"hairpin"));
    }

    /// A span is a road over a gap, not a ramp up a drop.
    #[test]
    fn deck_grade_on_a_span() {
        let f = river();
        let mut r = clean();
        r.kind = Kind::Span;
        assert!(!whats(&r, &f).contains(&"deck grade"));
        for v in &mut r.line {
            v.y = 12.0 + (v.z - 20.0) * 0.5;
        }
        assert!(whats(&r, &f).contains(&"deck grade"));
    }

    /// A short culvert reads the stream under it, not where the stream
    /// turns 10 m off; a slant across the stream itself is still seen.
    #[test]
    fn skew_on_a_short_culvert() {
        // A stream 2 m wide running east along z 31..33, that turns south
        // at x 42.
        let mut f = Fields::new(64.0, 0.0);
        for i in 0..f.n * f.n {
            let p = f.centre(i);
            let wet = ((31.0..33.0).contains(&p.y) && p.x < 43.0) || ((41.0..43.0).contains(&p.x) && p.y >= 31.0);
            f.h[i] = if wet { 10.0 } else { 12.0 };
            if wet {
                f.inland.insert(i as u32, Wet { level: 11.0, flow: [0.0, 0.0], ebb: 0.0 });
            }
        }
        let off = skew(&f, Vec2::new(30.0, 30.0), Vec2::new(30.0, 34.0)).unwrap();
        assert!(off < 10.0, "{off}");
        let off = skew(&f, Vec2::new(28.0, 30.0), Vec2::new(32.0, 34.0)).unwrap();
        assert!((off - 45.0).abs() < 10.0, "{off}");
    }

    /// A deck as wide as a main street ending in a path steps down; one
    /// that ends where no street leaves steps too.
    #[test]
    fn width_step_at_a_deck_end() {
        let r = clean();
        let lines = |h: f32| vec![(vec![Vec2::new(32.0, 20.0), Vec2::new(32.0, 4.0)], h), (vec![Vec2::new(32.0, 44.0), Vec2::new(32.0, 60.0)], 2.5)];
        assert!(width_steps(&r, &lines(2.5)).is_empty());
        let w = width_steps(&r, &lines(1.0));
        assert_eq!(w.iter().map(|x| x.end).collect::<Vec<_>>(), vec![Some(0)]);
        let w = width_steps(&r, &lines(2.5)[1..]);
        assert_eq!(w.iter().map(|x| (x.end, x.value)).collect::<Vec<_>>(), vec![(Some(0), 0.0)]);
        // A wide lead 8 m long that hands on to a path steps down; one that
        // hands on to a street as wide does not.
        let lead = |h: f32| vec![(vec![Vec2::new(32.0, 20.0), Vec2::new(32.0, 12.0)], 2.5), (vec![Vec2::new(32.0, 12.0), Vec2::new(10.0, 12.0)], h), (vec![Vec2::new(32.0, 44.0), Vec2::new(32.0, 60.0)], 2.5)];
        assert!(width_steps(&r, &lead(2.5)).is_empty());
        assert_eq!(width_steps(&r, &lead(1.0)).iter().map(|x| (x.end, x.value)).collect::<Vec<_>>(), vec![(Some(0), 2.0)]);
        // The deck's own way is not a street off its end.
        let own = vec![(vec![Vec2::new(32.0, 20.0), Vec2::new(32.0, 44.0)], 2.5)];
        assert_eq!(width_steps(&r, &own).len(), 2);
    }

    /// A street that stops at the bank with another across a narrow river
    /// is an end at the bank facing it; a crossing near them clears the
    /// facing, a quay's end is not counted, and a house cut into the bank
    /// is a pit.
    #[test]
    fn bank_ends_facing_and_pits() {
        let mut f = river();
        let street = |a: (f32, f32), b: (f32, f32)| (vec![Vec2::new(a.0, a.1), Vec2::new(b.0, b.1)], 2.0);
        let mut t = TownRec {
            label: "t".into(),
            streets: vec![street((10.0, 4.0), (10.0, 25.0)), street((4.0, 44.0), (60.0, 44.0))],
            ranks: vec![2, 2],
            junctions: Vec::new(),
            buildings: Vec::new(),
        };
        let m = measure_town(&t, &f, &[], &[]);
        assert_eq!(m.bank_ends, vec![Vec2::new(10.0, 25.0)]);
        assert_eq!(m.facing.len(), 1, "{:?}", m.facing);
        assert!(m.facing[0].1.distance(Vec2::new(10.0, 44.0)) < 1.5, "{:?}", m.facing);
        let deck = vec![(vec![Vec2::new(20.0, 20.0), Vec2::new(20.0, 44.0)], 2.5)];
        assert!(measure_town(&t, &f, &deck, &[]).facing.is_empty());
        t.ranks[0] = crate::world::town::rank::QUAY;
        assert!(measure_town(&t, &f, &[], &[]).bank_ends.is_empty());
        // A house at 48..54, 16..22 with its ground cut 2 m into the
        // bank, 6 m from the water.
        t.streets.clear();
        t.buildings = vec![vec![Vec2::new(48.0, 16.0), Vec2::new(54.0, 16.0), Vec2::new(54.0, 22.0), Vec2::new(48.0, 16.0 + 6.0)]];
        assert!(measure_town(&t, &f, &[], &[]).pits.is_empty());
        for z in 16..22 {
            for x in 48..54 {
                f.h[z * f.n + x] = 10.0;
            }
        }
        let m = measure_town(&t, &f, &[], &[]);
        assert_eq!(m.pits.len(), 1, "{:?}", m.pits);
        assert!((m.pits[0].1 - 2.0).abs() < 0.3, "{:?}", m.pits);
    }
}
