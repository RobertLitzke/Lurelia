//! A driver for any `Vehicle`: follows a closed track's centreline and
//! plans its speed from the bends ahead. It fills the same `Controls` the
//! keys do, so it drives a car exactly as a player could. Made for testing
//! a tune against a steady driver (`vehicle_laps` in mod.rs), and as the
//! start of race opponents.
//!
//! Steering is pure pursuit: aim at a point on the centreline a little way
//! ahead, further the faster the car goes, and turn the wheels by the angle
//! that arcs the car through it. Speed: every point ahead has a corner speed
//! from its curvature and a grip the driver trusts, and the car must be able
//! to brake down to it in the distance left; the lowest of those is the
//! target now.

use super::{Controls, Vehicle};
use glam::{Vec2, Vec3};

/// A closed loop on the ground: centreline points (x, z) in order, and how
/// wide the road is.
#[derive(Clone, Debug)]
pub struct Track {
    pub points: Vec<Vec2>,
    /// Distance along the loop to each point, metres; `length` closes it.
    pub along: Vec<f32>,
    pub length: f32,
    pub width: f32,
    /// Curvature at each point, 1/m, signed (positive bends left).
    pub curve: Vec<f32>,
    /// The road's height at each point, where known (`with_heights`):
    /// what tells a driver about crests and descents.
    pub heights: Vec<f32>,
    /// The road's width at each point where it varies (`with_widths`);
    /// empty: `width` all round.
    pub widths: Vec<f32>,
    /// Boost pads (`with_pads`): where each starts round the lap, its middle
    /// in metres right of the centreline, and its length.
    pub pads: Vec<(f32, f32, f32)>,
    /// Jumps (from, to round the lap): crests meant to be flown, which a
    /// driver doesn't slow for.
    pub jumps: Vec<(f32, f32)>,
    /// The racing line (`with_line`): at each point, how far right of the
    /// centreline it runs, and its curvature there (1/m, signed as `curve`).
    /// Empty: the centreline.
    pub line: Vec<f32>,
    pub line_curve: Vec<f32>,
    /// Road that leaves the ground (a loop, a corkscrew), ridden held to it
    /// (`Vehicle::board`): the line runs straight under each.
    pub ribbons: Vec<std::sync::Arc<crate::world::fields::Ribbon>>,
}

/// Where a car is on the track.
#[derive(Clone, Copy, Debug, Default)]
pub struct Place {
    /// Index of the segment it is on.
    pub seg: usize,
    /// Distance along the loop, metres.
    pub s: f32,
    /// Distance off the centreline, metres; positive is to the right of the
    /// way round.
    pub off: f32,
}

impl Track {
    /// A track through `points`, which should be a metre or two apart.
    pub fn new(points: Vec<Vec2>, width: f32) -> Track {
        let n = points.len();
        let mut along = Vec::with_capacity(n);
        let mut s = 0.0;
        for i in 0..n {
            along.push(s);
            s += (points[(i + 1) % n] - points[i]).length();
        }
        let curve = curvature(&points, 3);
        Track {
            points,
            along,
            length: s,
            width,
            curve,
            heights: Vec::new(),
            widths: Vec::new(),
            pads: Vec::new(),
            jumps: Vec::new(),
            line: Vec::new(),
            line_curve: Vec::new(),
            ribbons: Vec::new(),
        }
    }

    /// Where `car` is on the track: on a ribbon, how far along it has got,
    /// in the middle of the road (over a loop's top it is going back the
    /// way it came, and where it is over the line would say so).
    pub fn place_of(&self, car: &Vehicle, hint: Option<Place>) -> Place {
        if let Some(rail) = &car.rail {
            let r = &rail.ribbon;
            let len = self.length.max(1.0);
            let s = (r.from + (r.to - r.from).rem_euclid(len) * rail.share()).rem_euclid(len);
            return Place { seg: self.index(s), s, off: 0.0 };
        }
        self.place(car.pos(), hint)
    }

    /// `s`, or just past the end of the ribbon it is on: a car put back on
    /// the track under a loop would be put back inside it.
    pub fn off_ribbons(&self, s: f32) -> f32 {
        let len = self.length.max(1.0);
        for r in &self.ribbons {
            let span = (r.to - r.from).rem_euclid(len);
            if (s - r.from).rem_euclid(len) < span {
                return (r.to + 2.0).rem_euclid(len);
            }
        }
        s
    }

    /// A world's circuit as a race drives it: its heights, its widths and
    /// its boost pads, each pad's middle in metres off the centreline from
    /// its share of the way to the edge (as race_track.rs paints it).
    pub fn of(circuit: &crate::world::fields::Circuit) -> Track {
        let track = Track::new(circuit.points.clone(), circuit.width).with_heights(circuit.heights.clone()).with_widths(circuit.widths.clone());
        let pads = circuit.pads.iter().map(|p| (p.s, p.side.clamp(-1.0, 1.0) * (track.width_at(p.s + p.len * 0.5) * 0.5 - 2.0).max(0.0), p.len)).collect();
        let mut track = track.with_pads(pads);
        track.jumps = circuit.jumps.clone();
        track.ribbons = circuit.ribbons.iter().map(|r| std::sync::Arc::new(r.clone())).collect();
        track.with_line()
    }

    /// The same track with a racing line: the way round that bends least,
    /// keeping `LINE_EDGE` metres inside the road's edges, so it swings out
    /// before a bend, cuts in to the apex and runs out again after it. It
    /// keeps to the middle over jumps, whose lips may be narrower or skewed.
    /// Made the way racing game robots have long made theirs: each point is
    /// slid across the road until the line through it and its neighbours
    /// either side bends as much as the average of theirs, over and over,
    /// held inside the edges, with the neighbours far apart first and then
    /// closer. What is left bends evenly, as little as the road allows.
    pub fn with_line(mut self) -> Track {
        let n = self.points.len();
        if n < 8 {
            return self;
        }
        let right: Vec<Vec2> = (0..n)
            .map(|i| {
                let d = (self.points[(i + 1) % n] - self.points[(i + n - 1) % n]).normalize_or(Vec2::X);
                Vec2::new(-d.y, d.x)
            })
            .collect();
        let room: Vec<f32> = (0..n)
            .map(|i| {
                let s = self.along[i];
                let half = if self.widths.is_empty() { self.width } else { self.widths[i] } * 0.5;
                // Away from a jump's ramp and landing too, so the line
                // comes back to the middle before it.
                let near_jump = (-15..=15).any(|k| self.on_jump(s + k as f32 * 2.0));
                if near_jump {
                    0.0
                } else {
                    (half - LINE_EDGE).max(0.0)
                }
            })
            .collect();
        // Smooth the room too, so the line doesn't jink where the road
        // narrows or a jump comes up.
        let room = smooth_min(&room, (8.0 / (self.length / n as f32)).ceil() as usize);
        let spacing = (self.length / n as f32).max(0.1);
        let mut off = vec![0.0f32; n];
        let at = |off: &[f32], i: isize| {
            let i = i.rem_euclid(n as isize) as usize;
            self.points[i] + right[i] * off[i]
        };
        // Neighbours 32 m apart first, so the long bends settle, then
        // closer, down to 2 m.
        for reach in [32.0f32, 16.0, 8.0, 4.0, 2.0] {
            let k = ((reach / spacing).round() as isize).clamp(1, n as isize / 8);
            for _ in 0..60 {
                for i in 0..n as isize {
                    let (a, b, c) = (at(&off, i - k), at(&off, i), at(&off, i + k));
                    let (aa, cc) = (at(&off, i - 2 * k), at(&off, i + 2 * k));
                    // The bends either side, weighted to the nearer.
                    let (la, lc) = ((b - a).length(), (c - b).length());
                    let want = (lc * bend(aa, a, b) + la * bend(b, c, cc)) / (la + lc).max(1e-4);
                    // Slide b across until its own bend is that: the bend
                    // goes nearly straight with a small slide.
                    let ui = i as usize;
                    let now = bend(a, b, c);
                    let probe = 0.01;
                    let rate = (bend(a, b + right[ui] * probe, c) - now) / probe;
                    if rate.abs() > 1e-7 {
                        off[ui] = (off[ui] + (want - now) / rate).clamp(-room[ui], room[ui]);
                    }
                }
            }
        }
        let pos: Vec<Vec2> = (0..n).map(|i| self.points[i] + right[i] * off[i]).collect();
        // Over 8 m either side: where the line meets the edge of its room
        // it has a corner a few metres long, which a kart's slip rounds.
        self.line_curve = curvature(&pos, ((8.0 / spacing).round() as usize).max(3));
        self.line = off;
        self
    }

    /// The racing line's offset `s` metres round (0 without one).
    pub fn line_at(&self, s: f32) -> f32 {
        if self.line.is_empty() {
            return 0.0;
        }
        // Between points, so a car's lane follows it smoothly.
        let s = s.rem_euclid(self.length);
        let i = self.index(s);
        let n = self.points.len();
        let next = if i + 1 < n { self.along[i + 1] } else { self.length };
        let t = ((s - self.along[i]) / (next - self.along[i]).max(1e-4)).clamp(0.0, 1.0);
        self.line[i] + (self.line[(i + 1) % n] - self.line[i]) * t
    }

    /// The racing line's curvature `s` metres round (the centreline's
    /// without one).
    pub fn line_curve_at(&self, s: f32) -> f32 {
        if self.line_curve.is_empty() {
            self.curve_at(s)
        } else {
            self.line_curve[self.index(s)]
        }
    }

    /// Whether `s` round the lap is on a jump: its ramp, its lip or where
    /// karts fly and come down.
    pub fn on_jump(&self, s: f32) -> bool {
        let s = s.rem_euclid(self.length);
        self.jumps.iter().any(|&(a, b)| if a <= b { (a..b).contains(&s) } else { s >= a || s < b })
    }

    /// The same track with the road's width at each point; `width` becomes
    /// the widest.
    pub fn with_widths(mut self, widths: Vec<f32>) -> Track {
        if widths.len() == self.points.len() {
            self.width = widths.iter().copied().fold(0.0f32, f32::max);
            self.widths = widths;
        }
        self
    }

    /// The same track with boost pads: (start round the lap, metres right of
    /// the centreline, length).
    pub fn with_pads(mut self, pads: Vec<(f32, f32, f32)>) -> Track {
        self.pads = pads;
        self
    }

    /// The road's width `s` metres round.
    pub fn width_at(&self, s: f32) -> f32 {
        if self.widths.is_empty() {
            self.width
        } else {
            self.widths[self.index(s)]
        }
    }

    /// Whether a car at `place` is on a boost pad: within its length and
    /// 1.5 m of its middle.
    pub fn on_pad(&self, place: Place) -> bool {
        self.pads.iter().any(|&(s, side, len)| (place.s - s).rem_euclid(self.length) < len && (place.off - side).abs() < 1.5)
    }

    /// The same track, knowing the road's height at each point.
    pub fn with_heights(mut self, heights: Vec<f32>) -> Track {
        if heights.len() == self.points.len() {
            self.heights = heights;
        }
        self
    }

    fn index(&self, s: f32) -> usize {
        let s = s.rem_euclid(self.length);
        match self.along.binary_search_by(|a| a.partial_cmp(&s).unwrap()) {
            Ok(i) => i,
            Err(i) => i - 1,
        }
    }

    /// The road's grade `s` metres round (rise per metre, negative going
    /// down) and its vertical curvature over a few metres (1/m, negative
    /// over a crest). Both 0 where the heights aren't known.
    pub fn grade_at(&self, s: f32) -> (f32, f32) {
        if self.heights.is_empty() {
            return (0.0, 0.0);
        }
        let n = self.points.len();
        let i = self.index(s);
        let k = 6;
        let (a, b, c) = (self.heights[(i + n - k) % n], self.heights[i], self.heights[(i + k) % n]);
        let gap = k as f32 * (self.length / n as f32);
        ((c - a) / (2.0 * gap), (a - 2.0 * b + c) / (gap * gap))
    }

    /// The road's height `s` metres round, where the heights are known.
    pub fn height_at(&self, s: f32) -> Option<f32> {
        (!self.heights.is_empty()).then(|| self.heights[self.index(s)])
    }

    /// The point `s` metres round the loop, and the direction there.
    pub fn at(&self, s: f32) -> (Vec2, Vec2) {
        let s = s.rem_euclid(self.length);
        let n = self.points.len();
        let i = match self.along.binary_search_by(|a| a.partial_cmp(&s).unwrap()) {
            Ok(i) => i,
            Err(i) => i - 1,
        };
        let (a, b) = (self.points[i], self.points[(i + 1) % n]);
        let seg = (b - a).length().max(1e-4);
        let t = (s - self.along[i]) / seg;
        (a.lerp(b, t), (b - a) / seg)
    }

    /// The curvature `s` metres round, 1/m, signed.
    pub fn curve_at(&self, s: f32) -> f32 {
        let s = s.rem_euclid(self.length);
        let i = match self.along.binary_search_by(|a| a.partial_cmp(&s).unwrap()) {
            Ok(i) => i,
            Err(i) => i - 1,
        };
        self.curve[i]
    }

    /// Where `p` is, searching near `hint` (the last place) first; the
    /// whole loop when `hint` is None. Height counts where the road's heights
    /// are known, so a car at a crossing is placed on its own stretch.
    pub fn place(&self, p: Vec3, hint: Option<Place>) -> Place {
        let q = Vec2::new(p.x, p.z);
        let n = self.points.len();
        let range: Box<dyn Iterator<Item = usize>> = match hint {
            Some(h) => Box::new((0..60).map(move |k| (h.seg + n + k - 20) % n)),
            None => Box::new(0..n),
        };
        let mut best = (f32::MAX, Place::default());
        for i in range {
            let (a, b) = (self.points[i], self.points[(i + 1) % n]);
            let d = b - a;
            let len = d.length().max(1e-4);
            let t = ((q - a).dot(d) / (len * len)).clamp(0.0, 1.0);
            let on = a + d * t;
            let dist = (q - on).length_squared();
            // Where the road's heights are known, a stretch far above or
            // below the car counts as further away: at a crossing the car is
            // on the stretch at its own height, not the one over or under it.
            let rise = self.heights.get(i).map_or(0.0, |h| ((p.y - h).abs() - 2.0).max(0.0));
            let score = dist + rise * rise * 4.0;
            if score < best.0 {
                let side = d.perp_dot(q - a);
                // perp_dot positive is to the right of the way round in (x, z).
                best = (
                    score,
                    Place {
                        seg: i,
                        s: self.along[i] + t * len,
                        off: dist.sqrt() * side.signum(),
                    },
                );
            }
        }
        best.1
    }
}

/// How far inside the road's edges the racing line keeps, metres: room for
/// a kart's half width and a slide.
pub const LINE_EDGE: f32 = 2.2;

/// The curvature at each point of a closed polyline, 1/m, positive bending
/// left: from the turn of the heading over `k` points either side, so a
/// polyline's kinks don't read as hairpins.
fn curvature(points: &[Vec2], k: usize) -> Vec<f32> {
    let n = points.len();
    (0..n)
        .map(|i| {
            let a = points[(i + n - k) % n];
            let b = points[i];
            let c = points[(i + k) % n];
            let (d1, d2) = (b - a, c - b);
            let turn = d1.perp_dot(d2).atan2(d1.dot(d2));
            // In (x, z) a left turn is negative perp_dot (z runs south).
            -turn / ((d1.length() + d2.length()) * 0.5).max(0.01)
        })
        .collect()
}

/// How much the line through `a`, `b` and `c` bends at `b`: one over the
/// radius of the circle through them, signed as `curvature`.
fn bend(a: Vec2, b: Vec2, c: Vec2) -> f32 {
    let (ab, bc, ac) = (b - a, c - b, c - a);
    let d = ab.length() * bc.length() * ac.length();
    if d < 1e-6 {
        return 0.0;
    }
    -2.0 * ab.perp_dot(bc) / d
}

/// Each value the least of those within `k` places either side, round the
/// loop, then averaged over the same span: where the road narrows, the
/// room shrinks a little before and grows back a little after.
fn smooth_min(v: &[f32], k: usize) -> Vec<f32> {
    let n = v.len();
    let low: Vec<f32> = (0..n).map(|i| (0..=2 * k).map(|j| v[(i + n * 4 + j - k) % n]).fold(f32::MAX, f32::min)).collect();
    (0..n).map(|i| (0..=2 * k).map(|j| low[(i + n * 4 + j - k) % n]).sum::<f32>() / (2 * k + 1) as f32).collect()
}

/// How the bot drives. The defaults are the steady driver the tune is
/// tested against; a race could vary them per opponent.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    /// Look-ahead: seconds of travel, plus metres, within a range.
    pub look_secs: f32,
    pub look_add: f32,
    pub look_min: f32,
    pub look_max: f32,
    /// Sideways grip the driver trusts in a bend, m/s².
    pub corner_g: f32,
    /// Braking it trusts, m/s².
    pub brake_g: f32,
    /// How far ahead it reads the bends, metres.
    pub plan: f32,
    /// Overtaking: how far ahead a car in its lane makes it move over,
    /// metres, and how far to the side it passes, metres.
    pub pass_look: f32,
    pub pass_side: f32,
    /// Over to a boost pad coming up when nobody is to be passed.
    pub pads: bool,
    /// Drift through bends at least this tight, 1/m (0 never): hop into the
    /// bend and let go for the boost as it opens (`Driver::drift`).
    pub drift: f32,
    /// Sit in the slipstream of a kart close ahead on a straight before
    /// pulling out to pass: one from 4 m to `tow` m ahead.
    pub draft: bool,
    pub tow: f32,
    /// How much of the racing line it drives (`Track::with_line`): 0 the
    /// centreline, 1 all of it.
    pub line: f32,
    /// A kart ahead braking into a bend is passed on the inside of it,
    /// rather than on the side with more road, and only held back for
    /// while it is still straight ahead.
    pub outbrake: bool,
}

impl Default for Style {
    fn default() -> Self {
        Style {
            look_secs: 0.5,
            look_add: 5.0,
            look_min: 7.0,
            look_max: 28.0,
            corner_g: 14.0,
            brake_g: 12.0,
            plan: 120.0,
            pass_look: 16.0,
            pass_side: 3.2,
            pads: true,
            drift: 0.0,
            draft: false,
            tow: TOW_BACK,
            line: 0.0,
            outbrake: false,
        }
    }
}

/// Another car on the track, as a driver sees it.
#[derive(Clone, Copy, Debug)]
pub struct Rival {
    pub place: Place,
    /// Speed along the track, m/s.
    pub speed: f32,
    /// On the brakes.
    pub braking: bool,
}

impl Style {
    /// A racer: what two 20-round tournaments (`vehicle_tournament` in
    /// mod.rs, seeds 0x9e3779b97f4a7c15 and 123456789) bred from the default,
    /// about two seconds a race quicker on the test circuit in the beach
    /// buggy. It trusts more grip in the bends and brakes harder; the
    /// default stays the steady driver the lap test measures tunes against.
    pub fn racer() -> Style {
        Style {
            corner_g: 16.8,
            brake_g: 13.0,
            look_secs: 0.48,
            look_add: 4.7,
            pass_look: 15.0,
            pass_side: 3.0,
            ..Style::default()
        }
    }
}

impl Style {
    /// A kart racer: what a 20-round tournament bred from the default in
    /// the kart on the test circuit made smooth (`BUMPS=0 TUNE=kart
    /// vehicle_tournament`). Next to `racer` it looks further ahead and
    /// brakes a little less hard.
    pub fn kart() -> Style {
        Style {
            corner_g: 16.4,
            brake_g: 12.3,
            look_secs: 0.63,
            look_add: 4.9,
            pass_look: 16.0,
            pass_side: 3.0,
            ..Style::default()
        }
    }
}

/// A kart within this many metres ahead or behind counts as alongside, and
/// a driver keeps its lane this far across from one (a kart's bump box is
/// 1.75 m wide).
const ALONGSIDE: f32 = 3.0;
const SIDE_GAP: f32 = 2.2;
/// A chasing driver (`Driver::chase`) looks this many times as far ahead
/// for a kart to tuck in behind and for one to pass.
const CHASE_REACH: f32 = 1.5;
/// How far behind a kart a driver tucks in to ride its slipstream, metres
/// (`Style::tow`). Short of the slipstream's reach (`ItemRules::draft_back`,
/// 16 m): tucked in at 16 m, rivals sat behind slower karts rather than
/// passing them, and the leader won by 4.4 s against 2.3 at 12 m
/// (2026-12-08, 18 races each).
pub const TOW_BACK: f32 = 12.0;

/// The speed a kart's grip is measured at when its driver is fitted to it
/// (`Style::for_kart`, `Style::drift_fit`), m/s.
const FIT_V: f32 = 22.0;

impl Style {
    /// A kart driver fitted to the kart it drives:
    /// trusting `SHARE` of the sideways grip its tyres give at 22 m/s
    /// (`kart::reach`), and braking as `Style::kart` does, scaled by its grip
    /// against the plain kart's (`kart::plain`). So a heavier kart's driver brakes sooner and
    /// a grippier one corners faster, without a style bred for each.
    pub fn for_kart(spec: &super::Spec) -> Style {
        const SHARE: f32 = 0.8;
        let k = Style::kart();
        let plain = super::kart::plain();
        Style { corner_g: SHARE * super::kart::reach(spec, FIT_V), brake_g: k.brake_g * spec.grip / plain.grip.max(0.01), ..k }
    }

    /// How much tighter a bend this kart takes flat out than the plain kart
    /// (`kart::plain`) does: the curvature its grip at `FIT_V` holds at its
    /// top speed, against the plain kart's. A drift threshold set for the
    /// plain kart, scaled by this, is as tight a bend for any kart: about
    /// 0.84 for the heavy kart, 1.09 for the quick one.
    pub fn drift_fit(spec: &super::Spec) -> f32 {
        super::kart::flat_out_bend(spec, FIT_V) / super::kart::flat_out_bend(super::kart::plain(), FIT_V).max(1e-6)
    }
}

/// A bot at the wheel of one car.
#[derive(Clone, Debug, Default)]
pub struct Driver {
    pub style: Style,
    pub place: Option<Place>,
    /// The speed it wants now, m/s, for the HUD and the test.
    pub want: f32,
    /// How far right of the centreline it is driving, metres; it moves over
    /// to pass.
    pub lane: f32,
    /// Where the race would have it drive when nobody is to be passed
    /// (metres right of the centreline, over to an item box), set before
    /// each step.
    pub goal: Option<f32>,
    /// Chasing a leader who got away (the race's `Brain::chase`), set
    /// before each step: it looks `CHASE_REACH` times as far ahead for a
    /// slipstream to ride and a kart to pull out and pass.
    pub chase: bool,
    /// In a drift it started: seconds in it.
    pub drifting: Option<f32>,
    /// The angle to its aim point last step, radians: growing at full lock,
    /// the kart is not turning as tight as asked.
    pub alpha: f32,
}

impl Driver {
    pub fn new(style: Style) -> Driver {
        Driver { style, ..Default::default() }
    }

    /// The controls for this step, alone on the track (the lap test's).
    #[cfg(test)]
    pub fn drive(&mut self, car: &Vehicle, track: &Track) -> Controls {
        self.race(car, track, &[])
    }

    /// The controls for this step among `rivals`: a car ahead in its lane
    /// makes it move over to the side with more road, and if it can't get
    /// by, hold back to that car's speed rather than drive into it.
    pub fn race(&mut self, car: &Vehicle, track: &Track, rivals: &[Rival]) -> Controls {
        // On a ribbon: flat out, steering against the slide.
        if let Some(rail) = &car.rail {
            return Controls { throttle: 1.0, steer: rail.hold_steer(), ..Controls::default() };
        }
        let st = self.style;
        let place = track.place(car.pos(), self.place);
        self.place = Some(place);
        let v = car.v_fwd();
        let half = track.width_at(place.s) * 0.5 - 1.5;

        // The racing line here, and its own drift across the road this
        // step, which the lane may follow as fast as it goes.
        let line = |s: f32| track.line_at(s) * st.line;
        let here = line(place.s);
        let drift = (line(place.s + v.abs() * crate::world::clock::STEP) - here).abs();
        let mut lane_to = here;
        let mut hold: Option<f32> = None;
        let ahead = |r: &Rival| (r.place.s - place.s).rem_euclid(track.length);
        // Drafting: on a straight, a kart 4 to `Style::tow` m ahead going about
        // as fast is followed in its lane (its slipstream, race/feel.rs),
        // and only passed once it is close.
        let straight = (0..6).all(|k| track.curve_at(place.s + k as f32 * 8.0).abs() < 1.0 / 80.0);
        let reach = if self.chase { CHASE_REACH } else { 1.0 };
        let tow = rivals.iter().filter(|r| st.draft && straight && r.speed > 12.0 && (4.0..st.tow * reach).contains(&ahead(r)) && (r.place.off - place.off).abs() < 3.0).min_by(|a, b| ahead(a).total_cmp(&ahead(b)));
        if let Some(r) = tow {
            lane_to = r.place.off;
        } else if let Some(r) = rivals
            .iter()
            .filter(|r| ahead(r) < st.pass_look * reach && (r.place.off - self.lane).abs() < 2.4)
            .min_by(|a, b| ahead(a).total_cmp(&ahead(b)))
        {
            // Pass on the side with more road, unless that runs out. A kart
            // braking for a bend is passed on the inside of it, where it
            // can't turn across, and held back for only while it is still
            // in the way.
            let right = r.place.off + st.pass_side;
            let left = r.place.off - st.pass_side;
            let bend = (0..6).map(|k| track.curve_at(place.s + 10.0 + k as f32 * 6.0)).sum::<f32>();
            // Into a bend, a pass goes up the inside: one round the outside
            // at full speed runs out of grip, and two karts side by side
            // there went off the road together.
            let dive = (st.outbrake && r.braking && bend.abs() > 6.0 / 60.0) || bend.abs() > 6.0 / 90.0;
            lane_to = if dive {
                // A left bend (positive) has its inside on the left.
                if bend > 0.0 { left } else { right }
            } else if (half - r.place.off) >= (r.place.off + half) {
                right
            } else {
                left
            };
            let in_way = !dive || (r.place.off - place.off).abs() < 1.6;
            if ahead(r) < 7.0 && r.speed < v && in_way {
                hold = Some(r.speed + 1.0);
            }
        } else if let Some(g) = self.goal {
            // Nobody to pass: where the race wants it (an item box).
            lane_to = g;
        } else if let Some(&(_, side, _)) = track.pads.iter().filter(|_| st.pads).find(|p| (2.0..45.0).contains(&(p.0 - place.s).rem_euclid(track.length))) {
            // Nobody to pass: over to the boost pad coming up.
            lane_to = side;
        }
        // A kart alongside, half a length ahead or behind, is kept clear of:
        // the lane never crosses it. Passing only looks ahead, and without
        // this a driver steered back onto its line into a kart beside it,
        // and the two rubbed along together off the road.
        let mut lane_to = lane_to;
        let mut room = (-half, half);
        // The slowest kart alongside and a little ahead: one squeezing this
        // kart off its line is let go ahead.
        let mut beside: Option<f32> = None;
        for r in rivals {
            let gap = (r.place.s - place.s + track.length * 0.5).rem_euclid(track.length) - track.length * 0.5;
            let across = r.place.off - place.off;
            if gap.abs() < ALONGSIDE && across.abs() < SIDE_GAP + 0.8 && r.speed > 3.0 {
                if across > 0.0 {
                    room.1 = room.1.min(r.place.off - SIDE_GAP);
                } else {
                    room.0 = room.0.max(r.place.off + SIDE_GAP);
                }
                if gap > 0.3 {
                    beside = Some(beside.map_or(r.speed, |b: f32| b.min(r.speed)));
                }
            }
        }
        if room.0 <= room.1 {
            let kept = lane_to.clamp(room.0, room.1);
            if (kept - lane_to).abs() > 1.0 {
                if let Some(b) = beside {
                    hold = Some(hold.map_or(b - 1.0, |h| h.min(b - 1.0)));
                }
            }
            lane_to = kept;
        } else if let Some(b) = beside {
            hold = Some(hold.map_or(b - 1.0, |h| h.min(b - 1.0)));
        }
        let lane_to = lane_to.clamp(-half, half);
        let rate = 0.06 + drift;
        self.lane += (lane_to - self.lane).clamp(-rate, rate);

        // Steering: pure pursuit toward a point ahead on its lane. Through
        // bends the point comes closer, so an S is followed rather than cut
        // across.
        let look = (v.abs() * st.look_secs + st.look_add).clamp(st.look_min, st.look_max);
        let bendy = (0..4).map(|k| track.curve_at(place.s + look * k as f32 / 3.0).abs()).fold(0.0f32, f32::max);
        let look = (look / (1.0 + 10.0 * bendy)).max(st.look_min * 0.7);
        let (aim, dir) = track.at(place.s + look);
        // The lane carried on as the racing line swings across.
        let aim = aim + Vec2::new(-dir.y, dir.x) * (self.lane + line(place.s + look) - here);
        let local = car.b.rot.inverse() * (Vec3::new(aim.x, car.pos().y, aim.y) - car.pos());
        let alpha = local.x.atan2(-local.z);
        let dist = Vec2::new(local.x, local.z).length().max(1.0);
        let wheel = (2.0 * car.spec.wheelbase * alpha.sin() / dist).atan();
        // Facing away from the way round (spun, or knocked about): full lock
        // toward it, rather than the little a pure pursuit gives behind.
        let steer = if alpha.abs() > std::f32::consts::FRAC_PI_2 { alpha.signum() } else { (wheel / car.lock().max(0.05)).clamp(-1.0, 1.0) };

        // Speed: the lowest of what each bend ahead allows, braking to it.
        // Over a crest the car goes light, so it is taken no faster than
        // keeps it on the ground; downhill the brakes stop it less.
        let g = car.spec.gravity;
        let mut want = car.spec.top_speed + 5.0;
        let mut d = 0.0;
        while d < st.plan {
            // The bend as the car's lane takes it: on a wide road a lane
            // well inside a hairpin turns much tighter than the centreline.
            // On the racing line, the line's own bend, and the lane's
            // distance off it.
            let kc = track.curve_at(place.s + d);
            let kc = kc + (track.line_curve_at(place.s + d) - kc) * st.line;
            let k = (kc / (1.0 + (self.lane - here) * kc).max(0.3)).abs().max(1e-4);
            let (grade, bend) = track.grade_at(place.s + d);
            let mut limit = (st.corner_g / k).sqrt();
            if bend < -1e-4 && !track.on_jump(place.s + d) {
                limit = limit.min((0.6 * g / -bend).sqrt());
            }
            let brake = (st.brake_g + g * grade.min(0.0)).max(4.0);
            want = want.min((limit * limit + 2.0 * brake * d).sqrt());
            d += 2.0;
        }
        if let Some(h) = hold {
            want = want.min(h);
        }
        self.want = want;
        let gap = want - v;
        let (throttle, brake) = if gap > 1.0 {
            (1.0, 0.0)
        } else if gap > -0.5 {
            ((gap + 0.5) / 1.5, 0.0)
        } else {
            (0.0, ((-gap - 0.5) / 3.0).clamp(0.0, 1.0))
        };
        // At full lock and not turning as tight as asked: off the throttle,
        // so the grip the drive was using turns the kart, and on the brakes
        // if it is well off the way it should be facing.
        let losing = alpha.abs() > self.alpha + 0.001;
        self.alpha = alpha.abs();
        let (throttle, brake) = if steer.abs() > 0.9 && losing && alpha.abs() > 0.12 && car.grounded > 0 && car.drift.is_none() && v > 12.0 && alpha.abs() < std::f32::consts::FRAC_PI_2 {
            if alpha.abs() > 0.35 {
                (0.0, brake.max(0.4))
            } else {
                (throttle.min(0.35), brake)
            }
        } else {
            (throttle, brake)
        };
        let hop = self.drift(car, track, place, look, steer, brake);
        let steer = match (self.drifting, car.drift) {
            // In a drift the keys say how tight: into the turn to tighten it,
            // out of it to open the line, as the pursuit asks.
            (Some(_), Some(d)) => d.dir * ((steer * d.dir - 0.45) * 2.5).clamp(-1.0, 1.0),
            _ => steer,
        };
        Controls {
            throttle,
            brake,
            steer,
            hop,
            ..Default::default()
        }
    }

    /// Whether to hold the hop (a kart's drift) this step. A drift starts
    /// in a bend at least `Style::drift` tight that runs on for a second or
    /// more, at speed and not braking, steered the bend's way; it is let go
    /// as the bend opens out ahead, once it has charged a tier (or if it has
    /// gone wrong: the kart off its line or slowed right down).
    fn drift(&mut self, car: &Vehicle, track: &Track, place: Place, look: f32, steer: f32, brake: f32) -> bool {
        let k_min = self.style.drift;
        if k_min <= 0.0 || car.spec.drift_boost <= 0.0 {
            self.drifting = None;
            return false;
        }
        let v = car.v_fwd();
        let dt = crate::world::clock::STEP;
        let k_now = track.curve_at(place.s + look * 0.3);
        let half = track.width_at(place.s) * 0.5;
        match self.drifting {
            None => {
                // A bend this tight, for at least a second of travel ahead.
                let run = (0..6).all(|i| {
                    let k = track.curve_at(place.s + v * i as f32 * 0.2);
                    k.abs() > k_min && k.signum() == k_now.signum()
                });
                // Right is positive steer; a left bend is positive curvature.
                let way = -k_now.signum();
                let go = run && v > 12.0 && brake <= 0.0 && steer * way > 0.3 && car.drift.is_none() && place.off.abs() < half - 1.0;
                if go {
                    self.drifting = Some(0.0);
                }
                go
            }
            Some(t) => {
                let t = t + dt;
                self.drifting = Some(t);
                let charged = car.drift_tier() >= 1;
                let opens = track.curve_at(place.s + v * 0.35).abs() < k_min * 0.6;
                // Where its slide across the road has it in 0.6 s: let go
                // while still on the road if that is past the outside edge.
                // Let go at the edge, the boost (along the nose, which by
                // then points off the road) threw it off a narrow road.
                let (_, dir) = track.at(place.s);
                let across = Vec2::new(car.b.vel.x, car.b.vel.z).dot(Vec2::new(-dir.y, dir.x));
                let out = -car.drift.map_or(0.0, |d| d.dir);
                let soon = (place.off + across * 0.6) * out;
                let wrong = place.off.abs() > half - 0.6 || soon > half - 0.6 || v < 9.0 || t > 4.0 || (t > 0.2 && car.drift.is_none());
                let hold = !(wrong || (charged && opens));
                if !hold {
                    self.drifting = None;
                }
                hold
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn circle(r: f32) -> Track {
        let n = 200;
        let pts = (0..n)
            .map(|i| {
                let a = i as f32 / n as f32 * std::f32::consts::TAU;
                // Anticlockwise seen from above in (x, z), which is a left turn
                // with z running south.
                Vec2::new(r * a.cos(), -r * a.sin())
            })
            .collect();
        Track::new(pts, 10.0)
    }

    /// A kart 15 m ahead and 2.6 m across on a straight is out of reach of
    /// the slipstream for a driver racing as usual, which keeps to its line,
    /// but a chasing driver moves over into its lane to tow behind it.
    #[test]
    fn a_chasing_driver_looks_further_for_a_tow() {
        let n = 2000;
        let r = 500.0;
        let pts = (0..n)
            .map(|i| {
                let a = i as f32 / n as f32 * std::f32::consts::TAU;
                Vec2::new(r * a.cos(), -r * a.sin())
            })
            .collect();
        let track = Track::new(pts, 10.0);
        let car = Vehicle::new(super::super::kart::plain().clone(), Vec3::new(r, 0.0, 0.0), 0.0);
        let ahead = Rival { place: Place { seg: 10, s: 15.0, off: 2.6 }, speed: 25.0, braking: false };
        let style = Style { draft: true, ..Style::default() };
        let lane = |chase: bool| {
            let mut d = Driver { chase, ..Driver::new(style) };
            for _ in 0..10 {
                d.race(&car, &track, &[ahead]);
            }
            d.lane
        };
        assert!(lane(false).abs() < 0.05, "racing as usual it moved to {}", lane(false));
        assert!(lane(true) > 0.3, "chasing it stayed at {}", lane(true));
    }

    #[test]
    fn a_circle_has_the_curvature_of_its_radius() {
        let t = circle(50.0);
        assert!((t.length - std::f32::consts::TAU * 50.0).abs() < 0.5, "{}", t.length);
        for k in &t.curve {
            assert!((k - 0.02).abs() < 0.002, "curvature {k}");
        }
    }

    #[test]
    fn place_finds_the_side_and_distance() {
        let t = circle(50.0);
        // Driving anticlockwise, the outside of the circle is on the right.
        let p = t.place(Vec3::new(55.0, 0.0, 0.0), None);
        assert!((p.off - 5.0).abs() < 0.1, "{}", p.off);
        let p = t.place(Vec3::new(45.0, 0.0, 0.0), None);
        assert!((p.off + 5.0).abs() < 0.1, "{}", p.off);
    }

    /// A figure-eight with the second loop on a bridge over the first where
    /// they cross: a car driven round it on the road is placed on its own
    /// stretch all the way, so its distance round only ever grows, through
    /// the crossing too, and from a cold start at the crossing on either
    /// level.
    /// The kart drivers are fitted against kart.json as it is now: the plain
    /// kart's driver is `Style::kart` itself, and the heavy and quick karts
    /// take the bends their files give them.
    #[test]
    fn kart_drivers_are_fitted_against_the_plain_kart() {
        let plain = super::super::kart::plain();
        assert_eq!(plain.name, "kart");
        assert!((Style::drift_fit(plain) - 1.0).abs() < 1e-5);
        assert!((Style::for_kart(plain).brake_g - Style::kart().brake_g).abs() < 1e-5);
        let cat = super::super::Catalogue::load(&crate::library::data_root());
        let heavy = Style::drift_fit(&cat.get("kart_heavy"));
        let quick = Style::drift_fit(&cat.get("kart_quick"));
        assert!(heavy < 0.95 && quick > 1.05, "heavy {heavy}, quick {quick}");
    }

    /// A rounded square: four 120 m straights joined by quarter circles
    /// of 20 m radius, anticlockwise (left bends), 14 m wide.
    fn square() -> Track {
        let mut pts = Vec::new();
        // In map coordinates, y up; the track's z runs south, so z = -y.
        let (half, r) = (60.0f32, 20.0f32);
        for side in 0..4 {
            let turn = side as f32 * std::f32::consts::FRAC_PI_2;
            let (dir, out) = (Vec2::new(turn.cos(), turn.sin()), Vec2::new(turn.sin(), -turn.cos()));
            // Along the straight, then round the corner's quarter circle.
            for i in 0..120 {
                let p = out * (half + r) + dir * (-half + i as f32);
                pts.push(Vec2::new(p.x, -p.y));
            }
            let centre = dir * half + out * half;
            for i in 0..31 {
                let a = turn - std::f32::consts::FRAC_PI_2 + i as f32 / 31.0 * std::f32::consts::FRAC_PI_2;
                let p = centre + Vec2::new(a.cos(), a.sin()) * r;
                pts.push(Vec2::new(p.x, -p.y));
            }
        }
        Track::new(pts, 14.0)
    }

    /// The racing line through a right-angled bend comes in from the
    /// outside, touches the inside at the middle and runs out again, so it
    /// bends much less than the centreline; and it stays inside the road.
    #[test]
    fn the_racing_line_is_wide_in_and_out_and_tight_at_the_apex() {
        let t = square().with_line();
        let room = 7.0 - LINE_EDGE;
        assert!(t.line.iter().all(|o| o.abs() <= room + 1e-4));
        // The first bend runs from 120 to 151 m round.
        let apex = t.line_at(135.5);
        let entry = t.line_at(110.0);
        let exit = t.line_at(161.0);
        assert!(apex < -room * 0.7, "apex {apex}: inside is left, negative");
        assert!(entry > room * 0.3 && exit > room * 0.3, "entry {entry}, exit {exit}: outside is right, positive");
        let kc = t.curve.iter().map(|k| k.abs()).fold(0.0f32, f32::max);
        let kl = t.line_curve.iter().map(|k| k.abs()).fold(0.0f32, f32::max);
        assert!(kl < kc * 0.7, "line bends {kl}, centreline {kc}");
    }

    #[test]
    fn a_crossing_is_placed_by_height() {
        let n = 400;
        let (mut pts, mut hs) = (Vec::new(), Vec::new());
        for i in 0..n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            // A lemniscate: it crosses itself at the origin, at a = pi/2 and
            // a = 3 pi/2.
            let (s, c) = a.sin_cos();
            let k = 60.0 / (1.0 + s * s);
            pts.push(Vec2::new(k * c, k * s * c));
            // Up to 8 m over the first crossing, level over the second.
            hs.push(10.0 + 8.0 * (a - std::f32::consts::FRAC_PI_2).cos().max(0.0).powi(2));
        }
        let t = Track::new(pts.clone(), 10.0).with_heights(hs.clone());
        let (mut last, mut hint) = (None::<f32>, None);
        for i in 0..n {
            let p = Vec3::new(pts[i].x, hs[i] + 0.3, pts[i].y);
            let pl = t.place(p, hint);
            if let Some(l) = last {
                let ds = (pl.s - l).rem_euclid(t.length);
                assert!(ds < 3.0, "jumped {ds} m round at point {i}");
            }
            last = Some(pl.s);
            hint = Some(pl);
        }
        // Cold, at the crossing: on the bridge, and under it.
        let up = t.place(Vec3::new(0.0, 18.3, 0.0), None);
        let down = t.place(Vec3::new(0.0, 10.3, 0.0), None);
        let near = |s: f32, want: f32| ((s - want).rem_euclid(t.length)).min((want - s).rem_euclid(t.length)) < 5.0;
        assert!(near(up.s, t.along[n / 4]), "on the bridge placed at {} not {}", up.s, t.along[n / 4]);
        assert!(near(down.s, t.along[3 * n / 4]), "under it placed at {} not {}", down.s, t.along[3 * n / 4]);
    }
}
