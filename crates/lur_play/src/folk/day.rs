//! Who is where in a town, and when. Each resident's day is worked out from
//! their own seed and the day's number: when they leave home, the errands
//! they walk to one after another, how long they stay at each, and when they
//! go back in for the night. Nothing here depends on the player, so walking
//! away and coming back finds everybody where their day has taken them.
//!
//! Times are in real seconds since three in the morning, when the town
//! sleeps: the clock runs faster by night than at sunset (world/clock.rs),
//! and people walk at the same pace in both.

use crate::util::Rng;
use crate::world::noise::hash32;
use crate::world::clock;
use crate::world::town::life::{Net, TownLife, Use};
use glam::Vec2;

/// The hour a town's day turns over.
pub const TURN: f32 = 3.0;

/// Seconds since the turn at each quarter of an hour of today.
pub struct Clock {
    at: Vec<f32>,
}

impl Default for Clock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock {
    pub fn new() -> Self {
        let mut at = vec![0.0];
        for q in 0..96 {
            // Hours a real minute, at the middle of the quarter.
            let r = clock::rate((TURN + (q as f32 + 0.5) / 4.0).rem_euclid(24.0)).max(1e-3);
            at.push(at[q] + 0.25 * 60.0 / r);
        }
        Self { at }
    }

    pub fn secs(&self, hour: f32) -> f32 {
        let q = (hour - TURN).rem_euclid(24.0) * 4.0;
        let i = (q as usize).min(95);
        self.at[i] + (self.at[i + 1] - self.at[i]) * (q - i as f32)
    }
}

/// Somewhere to be out of doors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A place in a knot of talkers; those of one group share a number.
    Talk(u32),
    Seat,
    Stall,
    /// Looking out over the water.
    Quay,
}

#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub at: Vec2,
    pub face: Vec2,
    pub kind: Kind,
    /// The top of the seat, metres; 0 for standing.
    pub seat_y: f32,
    /// By an inn, so in use late.
    pub inn: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    /// In through a door.
    Door(usize),
    Spot(usize),
}

/// A walk, and then the stay at its end.
#[derive(Clone, Debug)]
pub struct Leg {
    pub path: Vec<Vec2>,
    pub len: f32,
    /// When it sets off and gets there.
    pub off: f32,
    pub there: f32,
    pub to: Goal,
}

#[derive(Clone, Debug, Default)]
pub struct Person {
    pub seed: u32,
    pub home: usize,
    pub look: usize,
    /// Walking pace, m/s.
    pub pace: f32,
    pub child: bool,
    /// The day `legs` are for; None until they are worked out.
    pub day: Option<u32>,
    pub legs: Vec<Leg>,
}

/// Where a day has somebody at a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Whereabouts {
    /// Behind this door.
    In(usize),
    /// On leg `leg`, `s` metres along it.
    Walking { leg: usize, s: f32 },
    /// At the end of leg `leg`.
    At { leg: usize, spot: usize },
}

impl Person {
    pub fn at(&self, now: f32) -> Whereabouts {
        let Some(k) = self.legs.iter().rposition(|l| l.off <= now) else { return Whereabouts::In(self.home) };
        let l = &self.legs[k];
        if now < l.there {
            return Whereabouts::Walking { leg: k, s: (now - l.off) / (l.there - l.off).max(0.01) * l.len };
        }
        match l.to {
            Goal::Door(d) => Whereabouts::In(d),
            Goal::Spot(spot) => Whereabouts::At { leg: k, spot },
        }
    }
}

/// The point `s` metres along a line, and the way it runs there.
pub fn along(path: &[Vec2], mut s: f32) -> (Vec2, Vec2) {
    for w in path.windows(2) {
        let l = w[0].distance(w[1]);
        if s <= l && l > 1e-4 {
            let d = (w[1] - w[0]) / l;
            return (w[0] + d * s.max(0.0), d);
        }
        s -= l;
    }
    let n = path.len();
    let d = if n > 1 { (path[n - 1] - path[n - 2]).normalize_or_zero() } else { Vec2::ZERO };
    (path.last().copied().unwrap_or_default(), d)
}

pub fn length(path: &[Vec2]) -> f32 {
    path.windows(2).map(|w| w[0].distance(w[1])).sum()
}

/// How far a door's walk begins behind it, metres: out of sight inside.
pub const INSIDE: f32 = 0.45;

/// Between one talker and the next, metres.
const APART: f32 = 0.95;

/// The places of a town and who has them booked.
pub struct Places {
    pub spots: Vec<Spot>,
    booked: Vec<Vec<(f32, f32)>>,
}

impl Places {
    pub fn of(t: &TownLife, net: &Net, seed: u32) -> Places {
        let mut rng = Rng::new(hash32(seed ^ 0x70c4));
        let mut spots = Vec::new();
        let mut groups = 0;
        let stand = |at: Vec2, face: Vec2, kind: Kind| Spot { at, face: face.normalize_or(Vec2::Y), kind, seat_y: 0.0, inn: false };
        let mut knot = |c: Vec2, n: usize, inn: bool, rng: &mut Rng, spots: &mut Vec<Spot>| {
            // Clear of the next knot, and each a pace from the next round it.
            if spots.iter().any(|s: &Spot| s.at.distance(c) < 2.2) {
                return;
            }
            let ring = APART * 0.5 / (std::f32::consts::PI / n as f32).sin();
            let turn = rng.unit() * std::f32::consts::TAU;
            for k in 0..n {
                let d = Vec2::from_angle(turn + k as f32 * std::f32::consts::TAU / n as f32);
                spots.push(Spot { inn, ..stand(c + d * ring, -d, Kind::Talk(groups)) });
            }
            groups += 1;
        };
        for sq in &t.squares {
            // Off the middle, where a fountain or a cross may stand.
            let v = Vec2::new(-sq.u.y, sq.u.x);
            let n = ((sq.r * sq.w * 4.0 / 90.0) as usize).clamp(2, 7);
            for k in 0..n {
                let a = (k as f32 + 0.25 + 0.5 * rng.unit()) / n as f32 * std::f32::consts::TAU;
                let (s, c) = a.sin_cos();
                let out = rng.range(0.42, 0.62);
                knot(sq.c + sq.u * sq.r * out * c + v * sq.w * out * s, 2 + (rng.unit() * 2.6) as usize, false, &mut rng, &mut spots);
            }
        }
        for d in t.doors.iter().filter(|d| matches!(d.does, Use::Inn | Use::Church | Use::Hall)) {
            let side = Vec2::new(-d.out.y, d.out.x) * if rng.unit() < 0.5 { 1.8 } else { -1.8 };
            knot(d.at + d.out * 1.3 + side, 2, d.does == Use::Inn, &mut rng, &mut spots);
        }
        // At the side of the street, every so often, for a town with no square.
        for w in t.ways.iter().filter(|w| w.half > 1.2) {
            let len = length(&w.pts);
            let mut s = 20.0 + 25.0 * rng.unit();
            while s < len - 10.0 {
                let (p, d) = along(&w.pts, s);
                let n = Vec2::new(-d.y, d.x) * if rng.unit() < 0.5 { 1.0 } else { -1.0 };
                let off = if w.walk >= 1.0 { w.half + w.walk * 0.5 } else { (w.half - 0.7).max(0.6) };
                if w.quay {
                    spots.push(stand(p + n * off, n, Kind::Quay));
                } else {
                    knot(p + n * off, 2, false, &mut rng, &mut spots);
                }
                s += if w.quay { rng.range(14.0, 30.0) } else { rng.range(45.0, 90.0) };
            }
        }
        for s in &t.seats {
            let at = Vec2::new(s.at.x, s.at.z);
            let inn = t.doors.iter().any(|d| d.does == Use::Inn && d.at.distance(at) < 12.0);
            spots.push(Spot { seat_y: s.at.y, inn, ..stand(at, s.face, Kind::Seat) });
        }
        for &s in &t.stalls {
            // Facing the stall: it stands on the far side from the nearest street point.
            let face = net.nearest(s).map_or(Vec2::Y, |k| s - net.at[k]);
            spots.push(stand(s, face, Kind::Stall));
        }
        let booked = vec![Vec::new(); spots.len()];
        Places { spots, booked }
    }

    fn free(&self, k: usize, from: f32, to: f32) -> bool {
        self.booked[k].iter().all(|&(a, b)| b <= from || a >= to)
    }

    /// Whether somebody else will be in the same knot then.
    fn company(&self, g: u32, from: f32, to: f32) -> bool {
        self.spots.iter().zip(&self.booked).any(|(s, b)| s.kind == Kind::Talk(g) && b.iter().any(|&(x, y)| x < to - 8.0 && y > from + 8.0))
    }

    pub fn clear(&mut self) {
        self.booked.iter_mut().for_each(Vec::clear);
    }
}

/// The town's hours today, in seconds since the turn.
#[derive(Clone, Copy, Debug)]
pub struct Hours {
    pub dawn: f32,
    pub dusk: f32,
    pub noon: f32,
    /// When the last of the late ones go in.
    pub late: f32,
}

impl Hours {
    pub fn today(c: &Clock) -> Hours {
        let (dawn, dusk) = (clock::dawn(), clock::dusk());
        // A winter's dusk comes early and nobody goes to bed then; in the
        // far north's summer it never comes.
        Hours { dawn: c.secs(dawn.clamp(4.5, 7.5)), dusk: c.secs(dusk.clamp(17.0, 21.0)), noon: c.secs(12.0), late: c.secs(23.0) }
    }
}

/// How far somebody walks on an errand, metres, if anything nearer will do.
const ERRAND: f32 = 170.0;

/// Work out `p`'s day `day`: the legs, with their places booked.
pub fn plan(p: &mut Person, day: u32, t: &TownLife, net: &Net, places: &mut Places, h: &Hours) {
    p.legs.clear();
    p.day = Some(day);
    let mut rng = Rng::new(hash32(p.seed ^ hash32(day.wrapping_mul(7919) + 31)));
    let owl = !p.child && rng.unit() < 0.12;
    let mut now = h.dawn + (h.noon - h.dawn) * rng.unit().powf(1.4) * 0.55 + 6.0 * rng.unit();
    let day_len = h.dusk - h.dawn;
    // Most are home a little before or after last light.
    let end = if owl { h.dusk + (h.late - h.dusk) * rng.range(0.4, 1.0) } else { h.dusk - day_len * 0.12 * rng.unit() + 15.0 };
    // One in seven stays in today.
    if rng.unit() < 0.14 {
        return;
    }
    let mut at = Goal::Door(p.home);
    // The walk home, by the streets. The clock runs fast at night, so it is
    // done before then.
    let (hearth, pace) = (t.doors[p.home].at, p.pace);
    let back = |from: Vec2| from.distance(hearth) * 1.4 / pace;
    for _ in 0..12 {
        let from = if let Goal::Spot(k) = at { places.spots[k].at } else { door_of(at, t) };
        if now + back(from) >= end {
            break;
        }
        let evening = now > h.dusk - day_len * 0.1;
        let Some(to) = choose(p, from, now, evening, owl, t, places, &mut rng) else { break };
        let inside = matches!(to, Goal::Door(_));
        let Some((path, len)) = walk(at, to, t, net, places) else {
            now += 5.0;
            continue;
        };
        let there = now + len / p.pace;
        let stay = match to {
            Goal::Door(_) => rng.range(15.0, 70.0),
            Goal::Spot(k) if places.spots[k].kind == Kind::Seat => rng.range(60.0, 170.0),
            Goal::Spot(_) => rng.range(25.0, 95.0),
        };
        let place = if let Goal::Spot(k) = to { places.spots[k].at } else { door_of(to, t) };
        if there + back(place) > end {
            // Too late to go that far; somewhere nearer, or home.
            continue;
        }
        let stay = stay.min(end - there - back(place)).max(4.0);
        if let Goal::Spot(k) = to {
            places.booked[k].push((there, there + stay));
        }
        p.legs.push(Leg { path, len, off: now, there, to });
        now = there + stay;
        at = to;
        if inside && rng.unit() < 0.1 {
            // A long job indoors.
            now = (now + day_len * 0.2).min((end - back(place)).max(now));
        }
    }
    if at != Goal::Door(p.home) {
        let home = Goal::Door(p.home);
        if let Some((path, len)) = walk(at, home, t, net, places) {
            p.legs.push(Leg { path, len, off: now, there: now + len / p.pace, to: home });
        }
    }
}

fn door_of(g: Goal, t: &TownLife) -> Vec2 {
    match g {
        Goal::Door(d) => t.doors[d].kerb,
        Goal::Spot(_) => Vec2::ZERO,
    }
}

/// The whole way from one place to another: out through a door, over to the
/// street, along it, and in or up to the place.
fn walk(from: Goal, to: Goal, t: &TownLife, net: &Net, places: &Places) -> Option<(Vec<Vec2>, f32)> {
    let step = |g: Goal| match g {
        Goal::Door(d) => {
            let d = &t.doors[d];
            (d.kerb, vec![d.at - d.out * INSIDE, d.at + d.out * 0.9])
        }
        Goal::Spot(k) => {
            let s = &places.spots[k];
            // Sat down from in front of the seat, not over its back.
            let front = if s.seat_y > 0.0 { vec![s.at, s.at + s.face * 0.1 + Vec2::new(-s.face.y, s.face.x) * 0.75] } else { vec![s.at] };
            (*front.last().unwrap_or(&s.at), front)
        }
    };
    let ((a, head), (b, tail)) = (step(from), step(to));
    let mut path = head;
    path.extend(net.path(a, b)?);
    path.extend(tail.iter().rev());
    path.dedup_by(|a, b| a.distance(*b) < 0.05);
    let len = length(&path);
    Some((path, len))
}

/// Where to next: a kind of place by the hour and by who is going, and of
/// those, one of the nearer.
#[allow(clippy::too_many_arguments)] // who, where, when, and what there is
fn choose(p: &Person, from: Vec2, now: f32, evening: bool, owl: bool, t: &TownLife, places: &Places, rng: &mut Rng) -> Option<Goal> {
    let inns = |g: &dyn Fn(Use) -> bool, rng: &mut Rng| near(rng, from, t.doors.iter().enumerate().filter(|(k, d)| *k != p.home && g(d.does)).map(|(k, d)| (Goal::Door(k), d.at)));
    for _ in 0..8 {
        // Shops, church and work; a square or a corner; seats; stalls; quay.
        let w: [f32; 5] = match (evening, p.child) {
            (true, _) if owl => [0.35, 0.35, 0.9, 0.0, 0.05],
            (true, _) => [0.2, 0.7, 0.5, 0.0, 0.1],
            (_, true) => [0.12, 1.0, 0.1, 0.2, 0.25],
            _ => [0.42, 0.75, 0.4, 0.35, 0.22],
        };
        let mut r = rng.unit() * w.iter().sum::<f32>();
        let k = w.iter().position(|x| {
            r -= x;
            r <= 0.0
        });
        let span = 60.0;
        let mut spot = |of: &dyn Fn(&Spot) -> bool| {
            let free = places.spots.iter().enumerate().filter(|(k, s)| of(s) && s.at.distance_squared(from) > 9.0 && places.free(*k, now, now + ERRAND + span));
            near(rng, from, free.map(|(k, s)| (Goal::Spot(k), s.at)))
        };
        let got = match k {
            Some(0) if owl && evening => inns(&|u| u == Use::Inn, rng),
            Some(0) => inns(&|u| !matches!(u, Use::Home), rng).or_else(|| inns(&|_| true, rng)),
            // Best where somebody else will be.
            Some(1) => spot(&|s| matches!(s.kind, Kind::Talk(g) if (!owl || !evening || s.inn) && places.company(g, now + 20.0, now + 160.0))).or_else(|| spot(&|s| matches!(s.kind, Kind::Talk(_)))),
            Some(2) => spot(&|s| s.kind == Kind::Seat && (!owl || !evening || s.inn)),
            Some(3) => spot(&|s| s.kind == Kind::Stall),
            _ => spot(&|s| s.kind == Kind::Quay),
        };
        if got.is_some() {
            return got;
        }
    }
    None
}

/// One of the six nearest places, near being blurred a little by chance.
fn near(rng: &mut Rng, from: Vec2, all: impl Iterator<Item = (Goal, Vec2)>) -> Option<Goal> {
    let mut l: Vec<(f32, Goal)> = all.map(|(g, at)| (at.distance(from) * (0.6 + 0.8 * rng.unit()), g)).collect();
    l.sort_by(|a, b| a.0.total_cmp(&b.0));
    l.retain(|x| x.0 < ERRAND);
    if l.is_empty() {
        return None;
    }
    Some(l[(rng.unit() * l.len().min(6) as f32) as usize].1)
}

#[cfg(test)]
mod tests {
    #[test]
    fn nobody_in_a_knot_stands_in_another() {
        let t = town();
        let p = Places::of(&t, &Net::of(&t), 3);
        assert!(p.spots.len() > 6);
        for (i, a) in p.spots.iter().enumerate() {
            assert!(p.spots[..i].iter().all(|b| a.at.distance(b.at) > 0.9), "{a:?}");
        }
    }

    use super::*;
    use crate::world::town::life::{Door, Walk};
    use crate::world::town::Square;

    /// A street 160 m long with a square on it, houses down one side and a
    /// shop and an inn on the other.
    pub(crate) fn town() -> TownLife {
        let door = |x: f32, z: f32, does| Door { at: Vec2::new(x, z), out: Vec2::new(0.0, -z.signum()), does, kerb: Vec2::new(x, 0.0) };
        let mut doors: Vec<Door> = (0..12).map(|k| door(6.0 + 12.0 * k as f32, 6.0, Use::Home)).collect();
        doors.push(door(40.0, -6.0, Use::Shop));
        doors.push(door(110.0, -6.0, Use::Inn));
        TownLife {
            name: "test".into(),
            radius: 90.0,
            centre: Vec2::new(80.0, 0.0),
            ways: vec![Walk { pts: vec![Vec2::ZERO, Vec2::new(160.0, 0.0)], half: 3.0, walk: 1.5, quay: false }],
            squares: vec![Square { c: Vec2::new(75.0, -12.0), u: Vec2::X, r: 10.0, w: 9.0 }],
            doors,
            ..Default::default()
        }
    }

    fn people(day: u32) -> (Vec<Person>, Hours, Clock) {
        let t = town();
        let net = Net::of(&t);
        let c = Clock::new();
        let h = Hours::today(&c);
        let mut places = Places::of(&t, &net, 3);
        let mut all: Vec<Person> = (0..30).map(|k| Person { seed: k * 17 + 1, home: k as usize % 12, pace: 1.3, ..Default::default() }).collect();
        for p in &mut all {
            plan(p, day, &t, &net, &mut places, &h);
        }
        (all, h, c)
    }

    #[test]
    fn the_clock_runs_through_the_day() {
        let c = Clock::new();
        assert_eq!(c.secs(TURN), 0.0);
        assert!(c.secs(6.0) < c.secs(12.0) && c.secs(12.0) < c.secs(23.0) && c.secs(23.0) < c.secs(1.0));
        // The whole day is the clock's own.
        assert!((c.at[96] / 60.0 - clock::DAY_MINUTES).abs() < 1.0, "{}", c.at[96] / 60.0);
    }

    #[test]
    fn everybody_sleeps_at_home_and_is_out_by_day() {
        let (all, h, c) = people(4);
        let out = |s: f32| all.iter().filter(|p| !matches!(p.at(s), Whereabouts::In(_))).count();
        assert_eq!(out(1.0), 0);
        assert!(out(h.noon) >= 8, "{} out at noon", out(h.noon));
        let last = c.secs(2.9);
        for p in &all {
            assert_eq!(p.at(last), Whereabouts::In(p.home));
            assert!(p.legs.last().is_none_or(|l| l.there < h.late + 30.0), "still out at {:?}", p.legs.last().map(|l| l.there));
            assert!(p.legs.windows(2).all(|w| w[0].there <= w[1].off), "one leg at a time");
        }
    }

    #[test]
    fn a_day_is_the_same_every_time_and_the_next_is_not() {
        let (a, h, _) = people(4);
        let (b, ..) = people(4);
        let (d, ..) = people(5);
        let when = |p: &[Person]| p.iter().map(|p| p.at(h.noon)).collect::<Vec<_>>();
        assert_eq!(when(&a), when(&b));
        assert_ne!(when(&a), when(&d));
    }

    #[test]
    fn nobody_shares_a_place() {
        let (all, h, _) = people(2);
        let mut s = h.dawn;
        while s < h.late {
            let at: Vec<usize> = all.iter().filter_map(|p| if let Whereabouts::At { spot, .. } = p.at(s) { Some(spot) } else { None }).collect();
            let mut one = at.clone();
            one.sort();
            one.dedup();
            assert_eq!(at.len(), one.len(), "at {s}");
            s += 7.0;
        }
    }
}
