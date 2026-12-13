//! Stairs laid out before they are drawn (strategy 11 of
//! `notes/TOWNS_PLAN.md`). Where a stepped line climbs steeply enough it
//! becomes a stair: straight flights of 6 to 14 risers of one going, a
//! level landing at least 1.5 m long between two flights, at every bend and
//! at each end, and the total rise met by the riser count. A route laid with
//! a stair kit (`route::lay_inner`) and a stepped lane in a plan 2 town
//! (`town::junction::stepped`) both lay theirs here; `ribbon::stair_column`
//! draws the treads.

use glam::Vec2;

/// The shortest landing, metres: between flights, at a bend, at each end.
pub const LANDING: f32 = 1.5;
/// Risers in a flight.
pub const MIN_RISERS: u32 = 6;
pub const MAX_RISERS: u32 = 14;
/// The deepest a stair may stand under the ground it was laid on, and the
/// highest over it, at any tread, metres. Past these the build warns
/// (`route::lay_inner`), except for a stair cut into rock (`Kit::cuts_deep`).
pub const CUT_LIMIT: f32 = 3.0;
pub const FILL_LIMIT: f32 = 3.0;
/// How far a flight's straight line may stray from the path's own line,
/// metres, and how far the path may turn from the flight's bearing inside
/// it (cosine of 10 degrees: a bend of 20 degrees gets a landing).
const STRAY: f32 = 0.5;
const TURN_COS: f32 = 0.985;
/// The least going a stair is given where its run is too short for its
/// own: a steep ladder of a stair rather than none.
const GOING_FLOOR: f32 = 0.25;

/// What one stretch of a laid-out line is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// A smooth grade: the line as it was given.
    Ramp,
    /// Level, between flights or at an end.
    Landing,
    /// A straight flight of this many risers.
    Flight(u32),
}

/// One stretch of the laid-out line: from `a` at height `ya` to `b` at
/// `yb`, covering `sa`..`sb` metres along the line it was laid on.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub a: Vec2,
    pub b: Vec2,
    pub ya: f32,
    pub yb: f32,
    pub sa: f32,
    pub sb: f32,
    pub kind: Kind,
}

impl Piece {
    pub fn stepped(&self) -> bool {
        self.kind != Kind::Ramp
    }

    /// The walking line `s` m along the original line: a flight's nosings,
    /// a landing's level, a ramp's grade.
    pub fn line_at(&self, s: f32) -> f32 {
        let t = ((s - self.sa) / (self.sb - self.sa).max(1e-6)).clamp(0.0, 1.0);
        self.ya + (self.yb - self.ya) * t
    }
}

/// The height of the tread `along` m from `a` on a straight stretch from
/// height `ya` to `yb`, `len` m long, with risers of `riser`: level where
/// the two are equal (a landing), else as many risers as the rise holds,
/// each going `len / n` long. Climbing from `a`, the first riser is at `a`
/// and the last tread is level with `b`; falling from `a` it is the mirror
/// of that, so either way the top tread runs on into the top landing.
/// Before `a` it is `ya`, past `b` it is `yb`.
pub fn tread_height(ya: f32, yb: f32, len: f32, riser: f32, along: f32) -> f32 {
    let dy = yb - ya;
    let n = (dy.abs() / riser.max(0.01)).round();
    if n < 1.0 || len < 1e-3 {
        // Level (a landing), or less than a riser: a gentle slope.
        return ya + dy * (along / len.max(1e-3)).clamp(0.0, 1.0);
    }
    let going = len / n;
    if dy > 0.0 {
        let i = ((along / going).floor() + 1.0).clamp(0.0, n);
        ya + riser * i
    } else {
        let i = (along / going).floor().clamp(0.0, n);
        ya - riser * i
    }
}

/// How a line is turned into a stair.
#[derive(Clone, Debug)]
pub struct Rule {
    /// Riser height, metres.
    pub riser: f32,
    /// The shortest and longest going, metres; each stair takes one going
    /// between them, as long as its run has room for.
    pub going: [f32; 2],
    /// A stretch is stepped where its line climbs at least `from` (rise
    /// over run, measured over `window` m) and stays stepped until it climbs
    /// less than `until`, so it does not flicker between steps and a ramp.
    pub from: f32,
    pub until: f32,
    pub window: f32,
    /// A steep bit too short for a flight stays a ramp when it is gentler
    /// than this; steeper, it is lengthened into the ground round it (and
    /// so into a neighbouring flight).
    pub ramp_below: f32,
    /// Metres along the line between which steps may stand at all.
    pub within: [f32; 2],
    /// Stretches no flight may stand on (a door: a landing there).
    pub keep: Vec<[f32; 2]>,
}

impl Rule {
    /// A route kit's stair: riser `riser`, going `going` (0 for the default).
    pub fn route(riser: f32, going: f32) -> Rule {
        Rule {
            riser,
            going: if going > 0.0 { [going; 2] } else { default_going(riser) },
            from: 0.3,
            until: 0.2,
            window: 4.0,
            ramp_below: 1.0 / 3.0,
            within: [f32::MIN, f32::MAX],
            keep: Vec::new(),
        }
    }
}

/// The going a kit with no `going` of its own gets: 0.5 m on a low riser,
/// 0.5 to 0.75 m on a half-metre one.
pub fn default_going(riser: f32) -> [f32; 2] {
    if riser <= 0.3 {
        [0.5, 0.5]
    } else {
        [0.5, 0.75]
    }
}

/// A line with the distance along it to each point and a height at each.
struct Path {
    pts: Vec<Vec2>,
    s: Vec<f32>,
    h: Vec<f32>,
}

impl Path {
    fn new(line: &[Vec2], h: &[f32]) -> Path {
        let mut p = Path { pts: Vec::new(), s: Vec::new(), h: Vec::new() };
        for (k, &q) in line.iter().enumerate() {
            match p.pts.last() {
                Some(&last) => {
                    let d = last.distance(q);
                    if d < 1e-3 {
                        continue;
                    }
                    let s = p.s[p.s.len() - 1] + d;
                    p.s.push(s);
                }
                None => p.s.push(0.0),
            }
            p.pts.push(q);
            p.h.push(h[k]);
        }
        p
    }

    fn len(&self) -> f32 {
        self.s[self.s.len() - 1]
    }

    /// The segment `s` falls on and how far along it.
    fn seg(&self, s: f32) -> (usize, f32) {
        let n = self.pts.len();
        let k = self.s.partition_point(|&x| x <= s).saturating_sub(1).min(n - 2);
        let t = ((s - self.s[k]) / (self.s[k + 1] - self.s[k]).max(1e-6)).clamp(0.0, 1.0);
        (k, t)
    }

    fn point(&self, s: f32) -> Vec2 {
        let (k, t) = self.seg(s);
        self.pts[k].lerp(self.pts[k + 1], t)
    }

    fn height(&self, s: f32) -> f32 {
        let (k, t) = self.seg(s);
        self.h[k] + (self.h[k + 1] - self.h[k]) * t
    }

    fn tangent(&self, s: f32) -> Vec2 {
        let (k, _) = self.seg(s);
        (self.pts[k + 1] - self.pts[k]).normalize_or_zero()
    }

    /// Rise over run across `half` m each side of `s`.
    fn slope(&self, s: f32, half: f32) -> f32 {
        let (a, b) = ((s - half).max(0.0), (s + half).min(self.len()));
        if b - a < 1e-3 {
            0.0
        } else {
            (self.height(b) - self.height(a)) / (b - a)
        }
    }

    /// The first point past `from` whose straight-line distance from the
    /// point at `from` is `chord` m, as metres along; None past the end.
    fn chord_end(&self, from: f32, chord: f32) -> Option<f32> {
        let p0 = self.point(from);
        let end = self.len();
        let mut s = from;
        while s < end {
            let next = (s + 0.25).min(end);
            if self.point(next).distance(p0) >= chord {
                let (mut lo, mut hi) = (s, next);
                for _ in 0..20 {
                    let m = (lo + hi) * 0.5;
                    if self.point(m).distance(p0) >= chord {
                        hi = m;
                    } else {
                        lo = m;
                    }
                }
                return Some(hi);
            }
            s = next;
        }
        None
    }

    /// Does the line between `a` and `b` (metres along) keep close to the
    /// straight line between its ends, and never turn far off its bearing?
    fn straight(&self, a: f32, b: f32) -> bool {
        let (pa, pb) = (self.point(a), self.point(b));
        let dir = (pb - pa).normalize_or_zero();
        let mut s = a;
        while s <= b {
            let p = self.point(s);
            let (d, _, _) = crate::world::chronicle::geom::seg_foot_e6(pa, pb, p);
            if d > STRAY {
                return false;
            }
            if s < b - 0.05 && self.tangent(s + 0.01).dot(dir) < TURN_COS {
                return false;
            }
            s += 0.25;
        }
        // The line's own corners, which a sample can step over.
        self.s.iter().enumerate().filter(|(_, &x)| x > a + 0.05 && x < b - 0.05).all(|(k, _)| k + 1 >= self.pts.len() || (self.pts[k + 1] - self.pts[k]).normalize_or_zero().dot(dir) >= TURN_COS)
    }
}

/// A stretch to be stepped: metres along, and whether it climbs (1) or
/// falls (-1) along the line.
#[derive(Clone, Copy, Debug)]
struct Run {
    a: f32,
    b: f32,
    dir: f32,
    /// Steeper than `Rule::ramp_below` somewhere: lengthened rather than
    /// left a ramp when it is too short for a flight.
    steep: bool,
}

fn flights_for(n: u32) -> u32 {
    n.div_ceil(MAX_RISERS).max(1)
}

/// How long a stair of `n` risers at `going` is, with its two end landings
/// and one between each pair of flights.
fn need(n: u32, going: f32) -> f32 {
    n as f32 * going + LANDING * (flights_for(n) + 1) as f32
}

/// The size of the next flight with `rem` risers still to climb: all of
/// them up to 14, else an even share, so no flight is left under 6.
fn next_size(rem: u32) -> u32 {
    if rem <= MAX_RISERS {
        rem
    } else {
        rem.div_ceil(flights_for(rem))
    }
}

/// The stretches where the line climbs steeply enough to step, by the rule's
/// slope with its hysteresis, joined where they nearly meet.
fn find_runs(p: &Path, rule: &Rule) -> Vec<Run> {
    let (lo, hi) = (rule.within[0].max(0.0), rule.within[1].min(p.len()));
    let mut runs: Vec<Run> = Vec::new();
    let mut state = 0i8;
    for &s in &p.s {
        let g = if s >= lo && s <= hi { p.slope(s, rule.window * 0.5) } else { 0.0 };
        let was = state;
        state = if s < lo || s > hi {
            0
        } else {
            match state {
                1 if g >= rule.until => 1,
                -1 if g <= -rule.until => -1,
                _ if g >= rule.from => 1,
                _ if g <= -rule.from => -1,
                _ => 0,
            }
        };
        if state == 0 {
            continue;
        }
        let steep = g.abs() >= rule.ramp_below;
        match runs.last_mut() {
            Some(r) if was == state => {
                r.b = s;
                r.steep |= steep;
            }
            _ => runs.push(Run { a: s, b: s, dir: state as f32, steep }),
        }
    }
    merge(&mut runs);
    runs
}

/// Join runs that climb the same way and nearly meet.
fn merge(runs: &mut Vec<Run>) {
    let mut k = 1;
    while k < runs.len() {
        if runs[k].dir == runs[k - 1].dir && runs[k].a - runs[k - 1].b < 2.0 * LANDING {
            runs[k - 1].b = runs[k - 1].b.max(runs[k].b);
            runs[k - 1].steep |= runs[k].steep;
            runs.remove(k);
        } else {
            k += 1;
        }
    }
}

/// Lengthen each run until its risers fit it as a stair, and drop the ones
/// that never will. Returns each run with its riser count and going.
fn fit(p: &Path, rule: &Rule, mut runs: Vec<Run>) -> Vec<(Run, u32, f32)> {
    let (lo, hi) = (rule.within[0].max(0.0), rule.within[1].min(p.len()));
    let risers = |r: &Run| (((p.height(r.b) - p.height(r.a)) * r.dir) / rule.riser).round().max(0.0) as u32;
    // A short run gentler than `ramp_below` stays a ramp.
    runs.retain(|r| risers(r) >= MIN_RISERS || r.steep);
    for _ in 0..400 {
        let mut grew = false;
        for k in 0..runs.len() {
            let r = runs[k];
            let n = risers(&r);
            if n >= MIN_RISERS && need(n, rule.going[0]) * 1.08 <= r.b - r.a {
                continue;
            }
            // One metre further each way, up to the next run and the ends.
            let floor = if k > 0 { runs[k - 1].b } else { lo };
            let ceil = if k + 1 < runs.len() { runs[k + 1].a } else { hi };
            let (a, b) = ((r.a - 1.0).max(floor), (r.b + 1.0).min(ceil));
            if a < r.a - 1e-3 || b > r.b + 1e-3 {
                runs[k].a = a;
                runs[k].b = b;
                grew = true;
            }
        }
        // A run that has grown into its neighbour climbing the same way is
        // one stair with it.
        let before = runs.len();
        merge(&mut runs);
        if !grew && runs.len() == before {
            break;
        }
    }
    runs.into_iter()
        .filter_map(|r| {
            let n = risers(&r);
            if n < MIN_RISERS {
                return None;
            }
            let len = r.b - r.a;
            let lands = LANDING * (flights_for(n) + 1) as f32;
            // The going that spreads the flights over the run, within the
            // rule's; where even the shortest will not fit, shorter still.
            let even = (len / 1.04 - lands) / n as f32;
            let g = if even >= rule.going[0] { even.min(rule.going[1]) } else { even };
            (g >= GOING_FLOOR.min(rule.going[0])).then_some((r, n, g))
        })
        .collect()
}

/// Where the flights of run `r` stand: (start, end, risers), metres along.
/// Each goes where the ground wants it, its middle level with the ground's,
/// unless that would leave the rest no room. `strict`: no flight across a
/// bend or a kept stretch.
fn place(p: &Path, r: &Run, n: u32, g: f32, rule: &Rule, strict: bool) -> Option<Vec<(f32, f32, u32)>> {
    let h0 = p.height(r.a);
    let end = r.b - LANDING;
    let rest = |m: u32| if m == 0 { 0.0 } else { m as f32 * g + LANDING * flights_for(m) as f32 };
    let mut out = Vec::new();
    let (mut pos, mut c) = (r.a + LANDING, 0u32);
    let mut guard = 0;
    while c < n {
        guard += 1;
        if guard > 4000 {
            return None;
        }
        let rem = n - c;
        let n0 = next_size(rem);
        let latest = (end - n0 as f32 * g - rest(rem - n0)).max(pos);
        let want = h0 + r.dir * (c as f32 + n0 as f32 * 0.5) * rule.riser;
        let mut start = pos;
        while start < latest && (p.height(start + n0 as f32 * g * 0.5) - want) * r.dir < 0.0 {
            start += 0.25;
        }
        let start = start.min(latest);
        let mut placed = None;
        for m in (MIN_RISERS..=n0).rev().filter(|&m| rem - m == 0 || rem - m >= MIN_RISERS) {
            let Some(e) = p.chord_end(start, m as f32 * g) else { continue };
            if e > end + 0.01 {
                continue;
            }
            if strict && (!p.straight(start, e) || rule.keep.iter().any(|k| k[1] > start && k[0] < e)) {
                continue;
            }
            placed = Some((e, m));
            break;
        }
        match placed {
            Some((e, m)) => {
                out.push((start, e, m));
                c += m;
                pos = e + LANDING;
            }
            None => {
                // Past this bend or door and try again.
                pos = start + 0.25;
                if pos + MIN_RISERS as f32 * g > end {
                    return None;
                }
            }
        }
    }
    Some(out)
}

/// Lay out a line: `line` with the height wanted at each point (`target`,
/// metres). Returns its pieces in order along it, covering it end to end:
/// ramps where it is gentle, and where it is steep a stair of landings and
/// flights, its ends at the line's own heights there. Where the risers do
/// not meet the rise exactly the ramp after the stair (or, at the end of the
/// line, its last landing) takes the difference, which is under half a
/// riser.
///
/// Its stairs take the rule's going where they can. Where the ground is too
/// steep for that going, so the treads would stand more than
/// `KEEP_TO` m off the height wanted somewhere, a shorter going is tried, a
/// step at a time down to `SHORT_GOING`, and the best kept.
pub fn lay_out(line: &[Vec2], target: &[f32], rule: &Rule) -> Vec<Piece> {
    let p = Path::new(line, target);
    if p.pts.len() < 2 {
        return Vec::new();
    }
    let mut goings = vec![rule.going];
    let floor = SHORT_GOING.max(rule.riser);
    for f in [0.85, 0.7, 0.6] {
        let g = rule.going[0] * f;
        if g >= floor - 1e-3 {
            goings.push([g, g]);
        }
    }
    let mut best: Option<(f32, Vec<Piece>)> = None;
    for g in goings {
        let pieces = lay_out_at(&p, &Rule { going: g, ..rule.clone() });
        let off = deviation(&p, &pieces, rule.riser);
        if off <= KEEP_TO {
            return pieces;
        }
        if best.as_ref().is_none_or(|b| off < b.0 - 0.05) {
            best = Some((off, pieces));
        }
    }
    best.map(|b| b.1).unwrap_or_default()
}

/// How far a stair's treads may stand off the height its line wanted
/// before a shorter going is tried, metres: the limits, less the half metre
/// the line may already stand off the ground (`route::stair_ground`).
const KEEP_TO: f32 = 2.5;
/// The shortest going tried where the ground is steep, metres.
const SHORT_GOING: f32 = 0.3;

/// The furthest any tread stands off the line's wanted height.
fn deviation(p: &Path, pieces: &[Piece], riser: f32) -> f32 {
    let mut worst = 0.0f32;
    for pc in pieces.iter().filter(|p| p.stepped()) {
        let len = pc.a.distance(pc.b);
        let n = (len / 0.5).ceil().max(1.0) as usize;
        for j in 0..=n {
            let along = len * j as f32 / n as f32;
            let y = tread_height(pc.ya, pc.yb, len, riser, along.min(len - 1e-3).max(0.0));
            let s = pc.sa + (pc.sb - pc.sa) * along / len.max(1e-6);
            worst = worst.max((y - p.height(s)).abs());
        }
    }
    worst
}

/// `lay_out` at the rule's own going.
fn lay_out_at(p: &Path, rule: &Rule) -> Vec<Piece> {
    let len = p.len();
    let runs = fit(p, rule, find_runs(p, rule));
    // Each run's stair, as (run, flights); a run whose flights won't go
    // even past its bends stays a ramp.
    let mut stairs: Vec<(Run, u32, Vec<(f32, f32, u32)>)> = Vec::new();
    for (r, n, g) in runs {
        let fl = place(p, &r, n, g, rule, true).or_else(|| {
            let loose = Rule { keep: Vec::new(), ..rule.clone() };
            place(p, &r, n, g, &loose, true).or_else(|| place(p, &r, n, g, rule, false))
        });
        if let Some(fl) = fl {
            stairs.push((r, n, fl));
        }
    }
    // Heights for the ramps, with each stair's odd part of a riser eased
    // out over the ramp after it.
    let mut hh = p.h.clone();
    let mut top_ramps = vec![false; stairs.len()];
    for (j, (r, n, _)) in stairs.iter().enumerate() {
        let top = p.height(r.a) + r.dir * *n as f32 * rule.riser;
        let e = p.height(r.b) - top;
        let next = stairs.get(j + 1).map_or(len, |s| s.0.a);
        let room = (next - r.b).min(4.0);
        if room < 0.5 {
            top_ramps[j] = true;
            continue;
        }
        for (k, &s) in p.s.iter().enumerate() {
            if s > r.b && s <= r.b + room {
                hh[k] -= e * (1.0 - (s - r.b) / room);
            }
        }
    }
    let height = |s: f32| {
        let (k, t) = p.seg(s);
        hh[k] + (hh[k + 1] - hh[k]) * t
    };
    let mut out: Vec<Piece> = Vec::new();
    // The line between two places along it as pieces of one kind, at the
    // heights `y` gives, a piece to each stretch between its points.
    let follow = |out: &mut Vec<Piece>, x: f32, z: f32, kind: Kind, y: &dyn Fn(f32) -> f32| {
        if z - x < 1e-3 {
            return;
        }
        let mut ss = vec![x];
        ss.extend(p.s.iter().copied().filter(|&s| s > x + 1e-3 && s < z - 1e-3));
        ss.push(z);
        for w in ss.windows(2) {
            out.push(Piece { a: p.point(w[0]), b: p.point(w[1]), ya: y(w[0]), yb: y(w[1]), sa: w[0], sb: w[1], kind });
        }
    };
    let mut cursor = 0.0;
    for (j, (r, n, fl)) in stairs.iter().enumerate() {
        let (h0, top) = (p.height(r.a), p.height(r.a) + r.dir * *n as f32 * rule.riser);
        // The ramp up to it ends at the stair's foot.
        follow(&mut out, cursor, r.a, Kind::Ramp, &|s| if (s - r.a).abs() < 1e-3 { h0 } else { height(s) });
        let mut at = (r.a, h0);
        for &(fa, fb, m) in fl {
            let y = at.1;
            follow(&mut out, at.0, fa, Kind::Landing, &|_| y);
            let yb = y + r.dir * m as f32 * rule.riser;
            out.push(Piece { a: p.point(fa), b: p.point(fb), ya: y, yb, sa: fa, sb: fb, kind: Kind::Flight(m) });
            at = (fb, yb);
        }
        if top_ramps[j] {
            let (x, end_h) = (at.0, p.height(r.b));
            follow(&mut out, x, r.b, Kind::Ramp, &|s| top + (end_h - top) * ((s - x) / (r.b - x).max(1e-3)).clamp(0.0, 1.0));
        } else {
            follow(&mut out, at.0, r.b, Kind::Landing, &|_| top);
        }
        cursor = r.b;
    }
    let last_top = stairs.last().map(|(r, n, _)| (r.b, p.height(r.a) + r.dir * *n as f32 * rule.riser));
    follow(&mut out, cursor, len, Kind::Ramp, &|s| match last_top {
        Some((b, y)) if (s - b).abs() < 1e-3 => y,
        _ => height(s),
    });
    // Each ramp that follows a stair starts at its top.
    for k in 1..out.len() {
        if out[k].kind == Kind::Ramp && out[k - 1].stepped() {
            out[k].ya = out[k - 1].yb;
        }
    }
    out
}

/// A line through the pieces about every `step` m, with the walking line's
/// height at each point: what the ground under a stair is graded to.
pub fn walking_line(pieces: &[Piece], step: f32) -> (Vec<Vec2>, Vec<f32>) {
    let (mut pts, mut hs) = (Vec::new(), Vec::new());
    for pc in pieces {
        let n = (pc.a.distance(pc.b) / step).ceil().max(1.0) as usize;
        for j in 0..n {
            let t = j as f32 / n as f32;
            pts.push(pc.a.lerp(pc.b, t));
            hs.push(pc.ya + (pc.yb - pc.ya) * t);
        }
    }
    if let Some(pc) = pieces.last() {
        pts.push(pc.b);
        hs.push(pc.yb);
    }
    (pts, hs)
}

/// The worst a stair's treads stand under (positive) or over (negative)
/// the ground `ground` gives, and where: (cut, where, fill, where), each 0
/// when there is none. Sampled every half metre of every landing and flight.
pub fn worst(pieces: &[Piece], riser: f32, ground: impl Fn(Vec2) -> f32) -> (f32, Vec2, f32, Vec2) {
    let (mut cut, mut cut_at, mut fill, mut fill_at) = (0.0f32, Vec2::ZERO, 0.0f32, Vec2::ZERO);
    for pc in pieces.iter().filter(|p| p.stepped()) {
        let len = pc.a.distance(pc.b);
        let n = (len / 0.5).ceil().max(1.0) as usize;
        for j in 0..=n {
            let along = len * j as f32 / n as f32;
            let q = pc.a.lerp(pc.b, along / len.max(1e-6));
            let y = tread_height(pc.ya, pc.yb, len, riser, along.min(len - 1e-3).max(0.0));
            let g = ground(q);
            if g - y > cut {
                cut = g - y;
                cut_at = q;
            }
            if y - g > fill {
                fill = y - g;
                fill_at = q;
            }
        }
    }
    (cut, cut_at, fill, fill_at)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn straight_line(len: f32) -> Vec<Vec2> {
        (0..=(len as usize)).map(|k| Vec2::new(k as f32, 0.0)).collect()
    }

    fn check_flights(pieces: &[Piece], rule: &Rule) {
        // Every flight is 6 to 14 risers of one going, and the line is whole.
        for w in pieces.windows(2) {
            assert!((w[0].sb - w[1].sa).abs() < 1e-3, "a gap between pieces at {}", w[0].sb);
            assert!((w[0].yb - w[1].ya).abs() < 1e-3, "a step between pieces at {}: {} -> {}", w[0].sb, w[0].yb, w[1].ya);
        }
        let mut goings = Vec::new();
        for (k, pc) in pieces.iter().enumerate() {
            if let Kind::Flight(n) = pc.kind {
                assert!((MIN_RISERS..=MAX_RISERS).contains(&n), "a flight of {n} risers");
                assert!(((pc.yb - pc.ya).abs() - n as f32 * rule.riser).abs() < 1e-3, "a flight's rise is not its risers");
                goings.push(pc.a.distance(pc.b) / n as f32);
                // Landings before and after, at least LANDING long, unless
                // it is the line's own end.
                for side in [-1i32, 1] {
                    let mut l = 0.0;
                    let mut j = k as i32 + side;
                    while j >= 0 && (j as usize) < pieces.len() && pieces[j as usize].kind == Kind::Landing {
                        l += pieces[j as usize].sb - pieces[j as usize].sa;
                        j += side;
                    }
                    let ramp_end = j >= 0 && (j as usize) < pieces.len() && pieces[j as usize].kind == Kind::Ramp;
                    let line_end = j < 0 || j as usize >= pieces.len();
                    assert!(l >= LANDING - 0.05 || (ramp_end && l > 0.0) || line_end && l > 0.0, "a landing of {l} m beside a flight at {}", pc.sa);
                }
            }
        }
        if let (Some(lo), Some(hi)) = (goings.iter().copied().reduce(f32::min), goings.iter().copied().reduce(f32::max)) {
            assert!(hi - lo < 0.02, "goings vary from {lo} to {hi}");
        }
    }

    /// A straight climb of 0.45 over 40 m: flights within the rule, one
    /// going, the rise met exactly, level landings, and both ends where the
    /// line had them.
    #[test]
    fn a_steep_climb_becomes_flights_and_landings() {
        let line = straight_line(60.0);
        let target: Vec<f32> = line.iter().map(|p| if p.x < 10.0 { 0.0 } else if p.x < 50.0 { (p.x - 10.0) * 0.45 } else { 18.0 }).collect();
        let rule = Rule::route(0.25, 0.0);
        let pieces = lay_out(&line, &target, &rule);
        check_flights(&pieces, &rule);
        let risers: u32 = pieces.iter().filter_map(|p| if let Kind::Flight(n) = p.kind { Some(n) } else { None }).sum();
        assert!(risers >= 60, "only {risers} risers for 18 m");
        assert!(pieces.iter().filter(|p| matches!(p.kind, Kind::Flight(_))).count() >= 5);
        assert!((pieces[0].ya - 0.0).abs() < 1e-3 && (pieces[pieces.len() - 1].yb - 18.0).abs() < 1e-3);
        // Stair's own top: its foot plus whole risers.
        let first = pieces.iter().position(|p| p.stepped()).unwrap();
        let last = pieces.iter().rposition(|p| p.stepped()).unwrap();
        let rise = pieces[last].yb - pieces[first].ya;
        assert!(((rise / 0.25).round() * 0.25 - rise).abs() < 1e-3, "rise {rise} is not whole risers");
        // A stair starts and ends on a landing.
        assert_eq!(pieces[first].kind, Kind::Landing);
        assert_eq!(pieces[last].kind, Kind::Landing);
    }

    /// A gentle line is one ramp, and a slope that wavers about the
    /// threshold does not flicker between steps and a ramp.
    #[test]
    fn hysteresis_keeps_one_stair() {
        let line = straight_line(80.0);
        // Climbs at 0.32, eases to 0.24 for a stretch (above `until`), back to 0.32.
        let mut h = 0.0;
        let mut target = vec![0.0];
        for k in 1..line.len() {
            let x = k as f32;
            h += if x < 20.0 || x > 60.0 { 0.0 } else if (30.0..40.0).contains(&x) { 0.24 } else { 0.32 };
            target.push(h);
        }
        let rule = Rule::route(0.25, 0.0);
        let pieces = lay_out(&line, &target, &rule);
        check_flights(&pieces, &rule);
        // Stairs are maximal runs of stepped pieces.
        let mut stairs = 0;
        for (k, p) in pieces.iter().enumerate() {
            if p.stepped() && (k == 0 || !pieces[k - 1].stepped()) {
                stairs += 1;
            }
        }
        assert_eq!(stairs, 1, "{pieces:#?}");
        let flat: Vec<f32> = line.iter().map(|p| p.x * 0.1).collect();
        assert!(lay_out(&line, &flat, &rule).iter().all(|p| !p.stepped()));
    }

    /// A short steep bit gentler than 1 in 3 stays a ramp; steeper, it is
    /// lengthened into a flight.
    #[test]
    fn short_steep_bits() {
        let line = straight_line(40.0);
        let bump = |slope: f32| -> Vec<f32> {
            let mut h = 0.0;
            let mut t = vec![0.0];
            for k in 1..line.len() {
                let x = k as f32;
                h += if (18.0..21.0).contains(&x) { slope } else { 0.05 };
                t.push(h);
            }
            t
        };
        let rule = Rule::route(0.25, 0.0);
        assert!(lay_out(&line, &bump(0.31), &rule).iter().all(|p| !p.stepped()), "a short bit under 1 in 3 is stepped");
        let steep = lay_out(&line, &bump(0.6), &rule);
        check_flights(&steep, &rule);
        assert!(steep.iter().any(|p| matches!(p.kind, Kind::Flight(_))), "a short bit at 0.6 is not stepped");
    }

    /// A line that turns a right angle halfway up gets a landing at the
    /// turn, and every flight is straight (no wedge treads round it).
    #[test]
    fn a_bend_gets_a_landing() {
        let mut line: Vec<Vec2> = (0..=30).map(|k| Vec2::new(k as f32, 0.0)).collect();
        line.extend((1..=30).map(|k| Vec2::new(30.0, k as f32)));
        let target: Vec<f32> = (0..line.len()).map(|k| (k as f32).clamp(8.0, 52.0) * 0.35).collect();
        let rule = Rule::route(0.25, 0.0);
        let pieces = lay_out(&line, &target, &rule);
        check_flights(&pieces, &rule);
        assert!(pieces.iter().filter(|p| matches!(p.kind, Kind::Flight(_))).count() >= 4, "{pieces:#?}");
        for pc in pieces.iter().filter(|p| matches!(p.kind, Kind::Flight(_))) {
            assert!(!(pc.sa < 29.5 && pc.sb > 30.5), "a flight runs round the bend: {pc:?}");
            let d = (pc.b - pc.a).normalize();
            assert!(d.x.abs() > 0.999 || d.y.abs() > 0.999, "a flight cuts the corner: {pc:?}");
        }
        // The bend itself is on a landing.
        assert!(pieces.iter().any(|p| p.kind == Kind::Landing && p.sa <= 30.0 && p.sb >= 30.0 || p.kind == Kind::Landing && (p.sb - 30.0).abs() < 1e-3));
    }

    /// The riser count meets the rise: the odd part of a riser goes into the
    /// ramp after, never a half step.
    #[test]
    fn total_rise_met() {
        let line = straight_line(50.0);
        let target: Vec<f32> = line.iter().map(|p| if p.x < 10.0 { 0.0 } else if p.x < 30.0 { (p.x - 10.0) * 0.413 } else { 8.26 + (p.x - 30.0) * 0.02 }).collect();
        let rule = Rule::route(0.25, 0.0);
        let pieces = lay_out(&line, &target, &rule);
        check_flights(&pieces, &rule);
        for pc in pieces.iter().filter(|p| p.stepped()) {
            let r = (pc.yb - pc.ya) / 0.25;
            assert!((r - r.round()).abs() < 1e-3, "{pc:?}");
        }
        assert!((pieces[pieces.len() - 1].yb - target[target.len() - 1]).abs() < 1e-3);
    }

    /// Treads: level, each one riser above the last, the top one level with
    /// the top landing.
    #[test]
    fn treads_are_whole_risers() {
        let (ya, yb, len) = (10.0, 12.0, 4.0);
        let hs: Vec<f32> = (0..16).map(|k| tread_height(ya, yb, len, 0.25, k as f32 * 0.25 + 0.1)).collect();
        assert_eq!(hs[0], 10.25);
        assert_eq!(hs[15], 12.0);
        assert_eq!(tread_height(ya, yb, len, 0.25, -0.2), 10.0);
        // Down the same flight from the top: the mirror.
        for k in 0..16 {
            let along = k as f32 * 0.25 + 0.1;
            assert_eq!(tread_height(yb, ya, len, 0.25, len - along), hs[k as usize]);
        }
        assert_eq!(tread_height(5.0, 5.0, 3.0, 0.25, 1.0), 5.0);
    }

    /// The limits: a stair on its own slope keeps within them; one pinned
    /// across a slope far steeper than its flights can climb does not.
    #[test]
    fn cut_and_fill_limits() {
        let line = straight_line(40.0);
        let ground = |q: Vec2| if q.x < 5.0 { 0.0 } else if q.x < 35.0 { (q.x - 5.0) * 0.4 } else { 12.0 };
        let target: Vec<f32> = line.iter().map(|&q| ground(q)).collect();
        let pieces = lay_out(&line, &target, &Rule::route(0.25, 0.0));
        let (cut, _, fill, _) = worst(&pieces, 0.25, ground);
        assert!(cut <= CUT_LIMIT && fill <= FILL_LIMIT, "cut {cut} fill {fill}");
        // A cliff of 0.9 for 30 m with nothing either side to spread it on.
        let line = straight_line(30.0);
        let ground = |q: Vec2| q.x * 0.9;
        let target: Vec<f32> = line.iter().map(|&q| ground(q)).collect();
        let pieces = lay_out(&line, &target, &Rule::route(0.25, 0.0));
        let (cut, _, fill, _) = worst(&pieces, 0.25, ground);
        assert!(cut > CUT_LIMIT || fill > FILL_LIMIT || pieces.iter().all(|p| !p.stepped()), "cut {cut} fill {fill}");
    }
}
