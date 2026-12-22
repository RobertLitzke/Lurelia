//! Town life: the people of a world's towns, their dogs, cats and hens, the
//! sounds of the place and its chimneys' smoke (docs/TOWNS.md "Town life").
//!
//! A town's residents each have a day of their own (`day.rs`), worked out
//! from the walking network the world records (world/town/life.rs). Only
//! those out of doors near the player are here in the flesh (`Live`, at most
//! `MOST`): they follow their day's walk, step round each other and round
//! the player, stop to talk, and look up as you come by. The rest are where
//! their day says they are, and turn up there as you come near.
//!
//! They are scenery with manners. Nothing hunts them or scores them. They
//! step out of a fast car's way, and `Folk::scare` would send them in at the
//! nearest door, but nothing calls it: there are no guns while exploring.

pub mod beasts;
pub mod day;
pub mod looks;
mod pose;
mod tread;

use crate::anim::figure::{Drive, Figure, Grasp, Style};
use crate::anim::Pose;
use crate::models::Model;
use crate::noises::{emit, Cry, Kind as Sound, Noise};
use crate::util::{wrap_angle, Rng};
use crate::world::noise::hash32;
use crate::world::drawn::Instance;
use crate::world::ground::voxel_ground;
use crate::world::store::Store;
use crate::world::town::life::{Net, TownLife};
use beasts::Beast;
use day::{along, length, Goal, Kind, Person, Whereabouts};
use glam::{Quat, Vec2, Vec3};
use looks::{Cast, Look};
use tread::{flat, yaw_to, Tread};

/// The least between two people's middles, metres.
const BERTH: f32 = 0.62;
/// The most people simulated and drawn at once, and how near they must be
/// to be set down and to be kept, metres.
pub const MOST: usize = 40;
const NEAR: f32 = 120.0;
const KEEP: f32 = 140.0;
/// How far from a town's edge its days are worked out and its bells heard.
const WAKE: f32 = 220.0;
/// Nobody is set down out of doors nearer than this, once the town is
/// awake: they come out of a door, or round a far corner.
const POP: f32 = 38.0;
/// Past this their limbs move at half the rate.
const HALF_RATE: f32 = 40.0;
/// Animals are set down within this.
const BEASTS: f32 = 80.0;
/// And at most this many.
const HERD: usize = 28;

/// What the town needs to know of the player and the world this step.
pub struct Around<'a> {
    pub store: &'a Store,
    pub hour: f32,
    pub player: Vec3,
    pub player_vel: Vec3,
    /// There is somebody there to notice: not a free camera.
    pub about: bool,
    /// On a bike or in a car.
    pub riding: bool,
    /// The land is drawn smooth, so feet follow its slope.
    pub smooth: bool,
    pub models: &'a [Model],
    /// A dog has come over to the player already.
    pub greeted: bool,
    /// How cold it is, 0 to 1: more fires lit.
    pub cold: f32,
}

pub struct Town {
    pub life: TownLife,
    pub net: Net,
    places: day::Places,
    people: Vec<Person>,
    looks: Vec<Look>,
    limbs: Option<pose::Limbs>,
    /// People whose day is worked out so far.
    planned: usize,
    /// (kind, model, home)
    beasts: Vec<(beasts::Kind, usize, Vec2)>,
    /// Bricks in the air: each chimney's share of a puff so far.
    draught: Vec<f32>,
}

#[derive(Clone, Debug, PartialEq)]
enum Doing {
    /// Getting on with the day.
    Day,
    /// Stopped to talk with person `with` until `until`.
    Meet { with: usize, until: f32 },
    /// Running for the door at the end of `path`.
    Flee { path: Vec<Vec2>, s: f32 },
}

struct Live {
    who: usize,
    body: Tread,
    /// The leg of their day they are on, how far along it, and whether they
    /// have got to its end.
    leg: usize,
    s: f32,
    there: bool,
    doing: Doing,
    fig: Figure,
    pose: Pose,
    prev: Pose,
    sit: f32,
    talk: f32,
    listen: f32,
    look: (f32, f32),
    /// Watching the player until, and not again before.
    eyes: (f32, f32),
    /// No stopping to talk before this.
    chatty: f32,
    ghost: f32,
    shown: f32,
    gone: bool,
}

impl Live {
    /// The place they are in, if they have got to one.
    fn at(&self, town: &Town) -> Option<usize> {
        match town.people[self.who].legs.get(self.leg)?.to {
            Goal::Spot(s) if self.there => Some(s),
            _ => None,
        }
    }
}

pub struct Folk {
    pub on: bool,
    /// Whether its people are out, and the church bell strikes the hours for
    /// them. The animals and the smoke are there either way.
    pub people: bool,
    towns: Vec<Town>,
    here: Option<usize>,
    clock: day::Clock,
    hours: day::Hours,
    day: u32,
    hour: f32,
    live: Vec<Live>,
    beasts: Vec<Beast>,
    /// Real seconds since the town woke, which its people fidget by.
    t: f32,
    ticks: u32,
    look_in: f32,
    /// (person, until): those who ran in and have not come out.
    hidden: Vec<(usize, f32)>,
    rng: Rng,
    /// Strokes of the hour still to ring, and when the next is.
    toll: (u32, f32),
    hammer: (u32, f32),
    murmur: f32,
    crow: f32,
    /// What each step cost, milliseconds, while it is logged.
    cost: Vec<f32>,
    /// Where smoke has left a chimney this step, for the particles.
    pub puffs: Vec<Vec3>,
}

impl Default for Folk {
    fn default() -> Self {
        Folk::new(Vec::new(), &Cast::default(), &|_| None)
    }
}

impl Folk {
    /// The towns of a world (or an atlas's tiles, at their corners), with
    /// `model` finding a creature's model by name.
    pub fn new(towns: Vec<TownLife>, cast: &Cast, model: &dyn Fn(&str) -> Option<usize>) -> Folk {
        let clock = day::Clock::new();
        let hours = day::Hours::today(&clock);
        let towns = towns.into_iter().map(|t| Town::new(t, cast, model)).collect();
        Folk {
            on: true,
            people: true,
            towns,
            here: None,
            clock,
            hours,
            day: 1,
            hour: 0.0,
            live: Vec::new(),
            beasts: Vec::new(),
            t: 0.0,
            ticks: 0,
            look_in: 0.0,
            hidden: Vec::new(),
            rng: Rng::new(0x51f0),
            toll: (0, 0.0),
            hammer: (0, 0.0),
            murmur: 3.0,
            crow: 4.0,
            cost: Vec::new(),
            puffs: Vec::new(),
        }
    }

    /// One fixed step.
    pub fn step(&mut self, cx: &Around, dt: f32) {
        if !lur_base::knob::VG_FOLK_LOG.is_set() {
            return self.advance(cx, dt);
        }
        let t = std::time::Instant::now();
        self.advance(cx, dt);
        let ms = t.elapsed().as_secs_f32() * 1000.0;
        self.cost.push(ms);
        if self.cost.len() >= 600 {
            self.cost.sort_by(f32::total_cmp);
            let n = self.cost.len();
            println!("folk: a step takes {:.3} ms at the median, {:.3} at p95, {:.3} at p99", self.cost[n / 2], self.cost[n * 95 / 100], self.cost[n * 99 / 100]);
            self.cost.clear();
        }
    }

    fn advance(&mut self, cx: &Around, dt: f32) {
        self.puffs.clear();
        if !self.on || self.towns.is_empty() {
            return;
        }
        let p = flat(cx.player);
        let edge = |t: &Town| t.life.centre.distance(p) - t.life.radius;
        let nearest = (0..self.towns.len()).min_by(|&a, &b| edge(&self.towns[a]).total_cmp(&edge(&self.towns[b])));
        // Stay with a town until another is clearly nearer.
        let here = match (self.here, nearest) {
            (Some(h), Some(n)) if h != n && edge(&self.towns[n]) > edge(&self.towns[h]) - 20.0 => Some(h),
            (_, n) => n,
        }
        .filter(|&k| edge(&self.towns[k]) < WAKE);
        self.turn_of_day(cx.hour);
        self.ring(cx, nearest, dt);
        if here != self.here {
            self.live.clear();
            self.beasts.clear();
            self.hidden.clear();
            self.here = here;
            self.t = 0.0;
            self.look_in = 0.0;
        }
        let Some(k) = here else { return };
        self.t += dt;
        self.ticks = self.ticks.wrapping_add(1);
        let now = self.clock.secs(cx.hour);
        if self.people {
            self.towns[k].wake(self.day, &self.hours, 4);
        } else {
            self.live.clear();
            self.hidden.clear();
        }
        self.look_in -= dt;
        if self.look_in <= 0.0 {
            self.look_in = 0.25;
            self.come_and_go(k, cx, now);
        }
        self.step_people(k, cx, now, dt);
        self.step_beasts(k, cx, dt);
        if (self.t / 10.0).floor() != ((self.t - dt) / 10.0).floor() && lur_base::knob::VG_FOLK_LOG.is_set() {
            self.log(k, now);
        }
        self.noises(k, cx, now);
        self.smoke(k, cx, dt);
    }

    fn log(&self, k: usize, now: f32) {
        let town = &self.towns[k];
        let out = town.people.iter().filter(|p| !matches!(p.at(now), Whereabouts::In(_))).count();
        eprintln!("folk: {} at {now:.0} s: {} of {} out, {} here, {} of {} animals, {} doors, by day {}, {} chimneys, {} alight", town.life.name, out, town.people.len(), self.live.len(), self.beasts.len(), town.beasts.len(), town.life.doors.len(), now > self.hours.dawn && now < self.hours.dusk, town.life.chimneys.len(), town.draught.iter().filter(|d| **d > 0.0).count());
        for l in &self.live {
            let who = &town.people[l.who];
            let leg = &who.legs[l.leg];
            let to = match leg.to {
                Goal::Door(_) => "door".to_string(),
                Goal::Spot(s) => format!("{:?}", town.places.spots[s].kind),
            };
            let p = l.body.pos;
            println!("folk {:3} {:11} {:6.1},{:5.1},{:6.1} {:?} {to} {:.1}/{:.1} there {} sit {:.1} v {:.1} stuck {:.1}", l.who, looks::BODIES[town.looks[who.look].body], p.x, p.y, p.z, l.doing, l.s, leg.len, l.there, l.sit, l.body.vel.length(), l.body.stuck);
        }
        if let Some(b) = town.life.bell {
            println!("bell {:.1},{:.1},{:.1}", b.x, b.y, b.z);
        }
        for q in &town.life.squares {
            println!("square {:.0},{:.0}", q.c.x, q.c.y);
        }
        for (kind, _, at) in town.beasts.iter().filter(|b| b.0 == beasts::Kind::Cock).take(8) {
            println!("home {kind:?} {:.0},{:.0}", at.x, at.y);
        }
        for b in &self.beasts {
            let p = b.body.pos;
            println!("beast {:?} {:.1},{:.1},{:.1} {}", b.kind, p.x, p.y, p.z, b.doing());
        }
    }

    fn turn_of_day(&mut self, hour: f32) {
        let was = std::mem::replace(&mut self.hour, hour);
        let since = |h: f32| (h - day::TURN).rem_euclid(24.0);
        if since(hour) + 1.0 < since(was) {
            self.day += 1;
            // The sun has moved on with the season.
            self.clock = day::Clock::new();
            self.hours = day::Hours::today(&self.clock);
            for t in &mut self.towns {
                t.places.clear();
                t.planned = 0;
                t.people.iter_mut().for_each(|p| p.day = None);
            }
            self.live.clear();
            self.hidden.clear();
        }
        // The hour strikes as it passes, not when the clock is wound on.
        let step = (hour - was).rem_euclid(24.0);
        if step > 0.0 && step < 0.1 && hour.floor() != was.floor() && (6.0..=22.5).contains(&hour) {
            let h = hour as u32 % 12;
            self.toll = (if h == 0 { 12 } else { h }, 0.0);
        }
    }

    /// Set down those whose day has them out of doors near here, and let go
    /// of those who are far off or in.
    fn come_and_go(&mut self, k: usize, cx: &Around, now: f32) {
        let town = &self.towns[k];
        let p = flat(cx.player);
        self.hidden.retain(|h| h.1 > now);
        self.live.retain(|l| flat(l.body.pos).distance(p) < KEEP);
        let mut out: Vec<(f32, usize, usize, f32, bool)> = Vec::new();
        for (i, who) in town.people.iter().enumerate().filter(|_| self.people) {
            if self.live.iter().any(|l| l.who == i) || self.hidden.iter().any(|h| h.0 == i) {
                continue;
            }
            let (leg, s, there) = match who.at(now) {
                Whereabouts::In(_) => continue,
                Whereabouts::Walking { leg, s } => (leg, s, false),
                Whereabouts::At { leg, .. } => (leg, who.legs[leg].len, true),
            };
            let at = along(&who.legs[leg].path, s).0;
            let d = at.distance(p);
            if there && matches!(who.legs[leg].to, Goal::Spot(s) if self.taken(town, s)) {
                continue;
            }
            // Through a door is always a good way to arrive.
            let door = s < 2.0 && matches!(leg.checked_sub(1).map_or(Goal::Door(who.home), |b| who.legs[b].to), Goal::Door(_));
            if d < NEAR && (d > POP || door || self.t < 1.5) {
                out.push((d, i, leg, s, there));
            }
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, i, leg, s, there) in out {
            if self.live.len() >= MOST {
                break;
            }
            self.live.extend(town.arrive(i, leg, s, there, cx));
        }
        // The animals: hens go in at dusk, and half the dogs and cats.
        let dark = now < self.hours.dawn - 20.0 || now > self.hours.dusk + 10.0;
        self.beasts.retain(|b| flat(b.body.pos).distance(p) < BEASTS + 25.0 && !(dark && matches!(b.kind, beasts::Kind::Hen | beasts::Kind::Cock)));
        for (i, &(kind, model, home)) in town.beasts.iter().enumerate() {
            let fowl = matches!(kind, beasts::Kind::Hen | beasts::Kind::Cock);
            let d = home.distance(p);
            if self.beasts.len() >= HERD || d > BEASTS || d < 15.0 && self.t > 1.5 || dark && (fowl || i % 2 == 0) || self.beasts.iter().any(|b| b.who == i) {
                continue;
            }
            let seed = hash32(i as u32 * 131 + self.day * 17 + 3);
            let mut rng = Rng::new(seed);
            let at = home + if fowl { Vec2::new(rng.bi(), rng.bi()) * 1.6 } else { Vec2::ZERO };
            let Some(y) = stand_y(cx.store, at) else { continue };
            let bones = cx.models.get(model).and_then(|m| m.rig.as_ref()).map_or(0, |r| r.bones.len());
            if bones > 0 {
                let mut b = Beast::new(i, kind, model, home, Vec3::new(at.x, y, at.y), seed, bones);
                b.shown = if self.t < 1.5 { 1.0 } else { 0.0 };
                self.beasts.push(b);
            }
        }
    }

    /// Whether somebody here is already in place `s`.
    fn taken(&self, town: &Town, s: usize) -> bool {
        self.live.iter().any(|l| l.at(town) == Some(s))
    }

    /// Something loud at `at`, heard `reach` metres off: people run for a
    /// door and the animals scatter.
    pub fn scare(&mut self, at: Vec3, reach: f32) {
        let Some(k) = self.here else { return };
        let town = &self.towns[k];
        for l in &mut self.live {
            if l.body.pos.distance(at) > reach || matches!(l.doing, Doing::Flee { .. }) {
                continue;
            }
            if let Some(path) = town.refuge(flat(l.body.pos), flat(at)) {
                l.doing = Doing::Flee { path, s: 0.0 };
            }
        }
        for b in self.beasts.iter_mut().filter(|b| b.body.pos.distance(at) < reach) {
            b.scare(at);
        }
    }

    fn step_people(&mut self, k: usize, cx: &Around, now: f32, dt: f32) {
        let town = &self.towns[k];
        let Some(limbs) = town.limbs else { return };
        let all: Vec<(usize, Vec3, Vec2)> = self.live.iter().map(|l| (l.who, l.body.pos, l.body.vel)).collect();
        let p2 = flat(cx.player);
        let pv = flat(cx.player_vel);
        let t = self.t;
        self.meetings(k, &all);
        // Who is in which knot, for who talks to whom.
        let knots: Vec<Option<u32>> = {
            let town = &self.towns[k];
            self.live.iter().map(|l| if l.there && l.doing == Doing::Day { town.knot(l) } else { None }).collect()
        };
        let town = &self.towns[k];
        // Early for a place somebody has not left yet: wait a little off.
        let wait: Vec<bool> = self
            .live
            .iter()
            .map(|l| {
                let leg = &town.people[l.who].legs[l.leg];
                !l.there && l.s > leg.len - 3.0 && matches!(leg.to, Goal::Spot(s) if self.taken(town, s))
            })
            .collect();
        for i in 0..self.live.len() {
            let l = &mut self.live[i];
            let who = &town.people[l.who];
            let look = &town.looks[who.look];
            l.body.begin();
            let at = flat(l.body.pos);
            let to_player = p2 - at;
            let near = to_player.length();
            let mut want = Vec2::ZERO;
            let mut face: Option<Vec2> = None;
            let mut gaze: Option<Vec2> = None;
            let (mut free, mut sit, mut seat, mut talk, mut listen) = (l.ghost > t, 0.0, 0.0, 0.0, 0.0);
            let doing = l.doing.clone();
            match doing {
                Doing::Flee { path, mut s } => {
                    let len = length(&path);
                    free |= s > len - 1.7;
                    while s < len && along(&path, s).0.distance(at) < 1.1 {
                        s += 0.25;
                    }
                    if s >= len {
                        l.gone = true;
                        self.hidden.push((l.who, now + 40.0 + 40.0 * self.rng.unit()));
                    }
                    want = (along(&path, s).0 - at).normalize_or_zero() * if who.child { 3.0 } else { 3.6 };
                    l.doing = Doing::Flee { path, s };
                }
                Doing::Meet { with, until } => {
                    let other = all.iter().find(|a| a.0 == with);
                    match other {
                        Some(o) if t < until => {
                            let to = flat(o.1) - at;
                            face = Some(to);
                            gaze = Some(to);
                            // Off the middle of the street, and not nose to nose.
                            if to.length() < 0.95 {
                                want = -to.normalize_or(Vec2::X) * 0.5;
                            }
                            let turn = (t / 3.3 + (l.who.min(with) as f32) * 0.37) as u32;
                            if (hash32(turn) & 1 == 0) == (l.who < with) {
                                talk = 1.0;
                            } else {
                                listen = 1.0;
                            }
                        }
                        _ => {
                            l.doing = Doing::Day;
                            l.chatty = t + 60.0;
                        }
                    }
                }
                Doing::Day => {
                    // Where the day has them, and whether they are behind it.
                    let (due, due_s) = match who.at(now) {
                        Whereabouts::In(_) => (who.legs.iter().rposition(|x| x.off <= now).unwrap_or(0), f32::MAX),
                        Whereabouts::Walking { leg, s } => (leg, s),
                        Whereabouts::At { leg, .. } => (leg, f32::MAX),
                    };
                    if l.there && due > l.leg {
                        l.leg += 1;
                        l.s = 0.0;
                        l.there = false;
                    }
                    let leg = &who.legs[l.leg];
                    let seat_at = if let Goal::Spot(s) = leg.to { town.places.spots[s].seat_y > 0.0 } else { false };
                    let from_seat = l.leg > 0 && matches!(who.legs[l.leg - 1].to, Goal::Spot(s) if town.places.spots[s].seat_y > 0.0);
                    let from_door = l.leg == 0 || matches!(who.legs[l.leg - 1].to, Goal::Door(_));
                    let to_door = matches!(leg.to, Goal::Door(_));
                    if !l.there {
                        free |= from_door && l.s < 1.8 || from_seat && l.s < 1.4 || to_door && l.s > leg.len - 1.8 || seat_at && l.s > leg.len - 1.4;
                        // Look ahead along the walk by an arm's length, less where it is tight.
                        let reach = if free { 0.45 } else { 1.1 };
                        while l.s < leg.len && along(&leg.path, l.s).0.distance(at) < reach {
                            l.s += 0.2;
                        }
                        let behind = if due > l.leg { 60.0 } else { (due_s - l.s).clamp(-10.0, 60.0) };
                        let pace = who.pace * (1.0 + behind * 0.02).clamp(0.85, 1.45);
                        let to = along(&leg.path, l.s).0 - at;
                        want = to.normalize_or_zero() * pace;
                        let end = to.length();
                        if l.s >= leg.len && (end < 0.35 || !free && (end < 0.8 || end < 1.6 && l.body.stuck > 0.6)) {
                            l.there = true;
                            want = Vec2::ZERO;
                            if to_door {
                                l.gone = true;
                            }
                        }
                        if wait[i] {
                            want = Vec2::ZERO;
                            face = Some(to);
                        }
                        if l.sit > 0.25 {
                            // Up out of the chair first.
                            want = Vec2::ZERO;
                        }
                    } else if let Goal::Spot(k) = leg.to {
                        let spot = &town.places.spots[k];
                        match spot.kind {
                            Kind::Seat => {
                                free = true;
                                sit = 1.0;
                                seat = spot.seat_y - l.body.pos.y;
                                l.body.pos.x += (spot.at.x - at.x) * (dt * 5.0).min(1.0);
                                l.body.pos.z += (spot.at.y - at.y) * (dt * 5.0).min(1.0);
                                face = Some(spot.face);
                                // Across the table.
                                if let Some(o) = all.iter().find(|o| o.0 != l.who && flat(o.1).distance(at + spot.face * 0.9) < 0.8) {
                                    gaze = Some(flat(o.1) - at);
                                    let turn = (t / 3.7) as u32;
                                    if (hash32(turn ^ 77) & 1 == 0) == (l.who < o.0) {
                                        talk = 0.8;
                                    } else {
                                        listen = 1.0;
                                    }
                                }
                            }
                            Kind::Talk(g) => {
                                let mates: Vec<usize> = (0..all.len()).filter(|&j| j != i && knots[j] == Some(g)).collect();
                                face = Some(spot.face);
                                if !mates.is_empty() {
                                    let n = mates.len() as u32 + 1;
                                    // Turns at talking, in the order they stand in the list.
                                    let rank = mates.iter().filter(|&&j| all[j].0 < l.who).count() as u32;
                                    let turn = hash32((t / 3.4) as u32 ^ g * 31) % n;
                                    if turn == rank {
                                        talk = 1.0;
                                        gaze = Some(flat(all[mates[(t / 1.9) as usize % mates.len()]].1) - at);
                                    } else {
                                        listen = 1.0;
                                        let speaker = mates.iter().find(|&&j| mates.iter().filter(|&&m| all[m].0 < all[j].0).count() as u32 + u32::from(l.who < all[j].0) == turn);
                                        gaze = speaker.map(|&j| flat(all[j].1) - at);
                                    }
                                }
                            }
                            Kind::Stall => {
                                face = Some(spot.face);
                                talk = if (t * 0.23 + l.who as f32).sin() > 0.55 { 0.8 } else { 0.0 };
                            }
                            Kind::Quay => face = Some(spot.face),
                        }
                    }
                }
            }
            let speed = want.length();
            if !free && sit < 0.5 {
                // Give way to the right, and never stand in one another.
                let dir = if speed > 0.1 { want / speed } else { Vec2::ZERO };
                for (j, o) in all.iter().enumerate() {
                    if j == i || (o.1.y - l.body.pos.y).abs() > 1.5 {
                        continue;
                    }
                    want += give_way(at, dir, flat(o.1), o.2, 1.6, 0.5);
                }
                if cx.about {
                    want += give_way(at, dir, p2, pv, 1.9, if cx.riding { 1.4 } else { 0.8 });
                    // Out of the way of anything coming fast.
                    let rush = pv.length();
                    if rush > 4.0 && near < rush * 1.8 {
                        let way = pv / rush;
                        let ahead = (at - p2).dot(way);
                        let off = (at - p2) - way * ahead;
                        if ahead > 0.0 && off.length() < 2.2 {
                            want = off.normalize_or(Vec2::new(-way.y, way.x)) * 3.2;
                        }
                    }
                }
            }
            if l.body.stuck > 2.5 {
                // Let through what should not have been there.
                l.ghost = t + 1.2;
                l.body.stuck = 0.0;
            }
            // The player close by is worth a look.
            if cx.about && near < 3.4 && near > 0.3 && t > l.eyes.1 && l.doing == Doing::Day && (cx.player.y - l.body.pos.y).abs() < 2.0 {
                l.eyes = (t + 1.6 + 1.6 * self.rng.unit(), t + 9.0 + 14.0 * self.rng.unit());
            }
            if t < l.eyes.0 {
                gaze = Some(to_player);
            }
            l.body.step(cx.store, want, 0.22, look.height, free, cx.smooth, dt);
            let v = l.body.vel;
            let going = v.length();
            match face {
                Some(f) if going < 0.4 => l.body.face(f, 5.0, dt),
                _ if going > 0.15 => l.body.face(v, 8.0, dt),
                _ => {}
            }
            let ease = |x: &mut f32, to: f32, rate: f32| *x += (to - *x) * (dt * rate).min(1.0);
            // Down only once turned about and in place.
            let set = face.is_none_or(|f| wrap_angle(yaw_to(f) - l.body.yaw).abs() < 0.4);
            ease(&mut l.sit, if set { sit } else { 0.0 }, 3.2);
            let settled = if going < 0.4 { 1.0 } else { 0.0 };
            ease(&mut l.talk, talk * settled, 3.0);
            ease(&mut l.listen, listen * settled, 3.0);
            let (lx, ly) = gaze.map_or((0.0, 0.0), |g| {
                let turn = wrap_angle(yaw_to(g) - l.body.yaw);
                // Not over the shoulder.
                if turn.abs() > 1.9 {
                    (0.0, 0.0)
                } else {
                    let up = if t < l.eyes.0 { ((cx.player.y + 1.6 - l.body.pos.y - look.height * 0.92) / near.max(0.6)).atan() } else { 0.0 };
                    (turn.clamp(-1.1, 1.1), up.clamp(-0.5, 0.5))
                }
            });
            ease(&mut l.look.0, lx, 4.5);
            ease(&mut l.look.1, ly, 4.5);

            l.shown = (l.shown + if l.gone { -dt * 4.0 } else { dt * 2.5 }).clamp(0.0, 1.0);
            // The body: the walk the shooter's figures have, with this on it.
            // Far off, every other step.
            let far = near > HALF_RATE;
            if far && (self.ticks as usize + l.who) % 2 == 0 {
                l.prev.clone_from(&l.pose);
                continue;
            }
            let drive = Drive {
                dt: if far { dt * 2.0 } else { dt },
                vel: Vec3::new(v.x, 0.0, v.y) * if l.sit > 0.3 { 0.0 } else { 1.0 },
                yaw: l.body.yaw,
                pitch: 0.0,
                on_ground: true,
                crouch: 0.0,
                sprint: false,
                holding: false,
                grasp: GRASP,
            };
            l.fig.step(&look.rig, look.voxel, &drive);
            let mut p = l.fig.pose.clone();
            let m = pose::Manner {
                sit: l.sit,
                seat: if seat > 0.0 { seat } else { 0.5 },
                talk: l.talk,
                listen: l.listen,
                look: l.look,
                t: t + l.who as f32 * 3.7,
            };
            pose::over(&mut p, &look.rig, &limbs, look, &m);
            l.prev = std::mem::replace(&mut l.pose, p);
        }
        self.part(cx.store);
        self.live.retain(|l| !l.gone || l.shown > 0.0);
    }

    /// Whatever they were steering for, no two end a step closer than
    /// `BERTH`: the one on the move gives, or both do. Those sat down, or
    /// going through a door, stay as they are.
    fn part(&mut self, store: &Store) {
        let town = &self.towns[self.here.unwrap_or(0)];
        let fixed = |l: &Live| {
            let leg = &town.people[l.who].legs[l.leg];
            l.gone || l.sit > 0.1 || l.s < 1.0 && !l.there || matches!(leg.to, Goal::Door(_)) && l.s > leg.len - 1.8
        };
        for i in 0..self.live.len() {
            for j in 0..i {
                let (a, b) = (&self.live[i], &self.live[j]);
                let off = flat(a.body.pos - b.body.pos);
                let d = off.length();
                if d >= BERTH || (a.body.pos.y - b.body.pos.y).abs() > 1.5 {
                    continue;
                }
                let weight = |l: &Live| {
                    if fixed(l) {
                        0.0
                    } else if l.there {
                        0.15
                    } else {
                        1.0
                    }
                };
                let (wa, wb) = (weight(a), weight(b));
                if wa + wb <= 0.0 {
                    continue;
                }
                let dir = if d > 0.01 { off / d } else { Vec2::from_angle(i as f32) };
                // Gently, over a few steps.
                let push = (BERTH - d).min(0.04);
                for (k, w) in [(i, wa / (wa + wb)), (j, -wb / (wa + wb))] {
                    let body = &mut self.live[k].body;
                    let to = flat(body.pos) + dir * push * w;
                    if w != 0.0 && tread::clear(store, to, body.pos.y) {
                        body.pos.x = to.x;
                        body.pos.z = to.y;
                    }
                }
            }
        }
    }

    /// Two who pass in the street and have the time stop to talk.
    fn meetings(&mut self, k: usize, all: &[(usize, Vec3, Vec2)]) {
        let t = self.t;
        let town = &self.towns[k];
        for i in 0..self.live.len() {
            for j in i + 1..self.live.len() {
                let (a, b) = (&all[i], &all[j]);
                if a.1.distance_squared(b.1) > 5.0 || a.2.dot(b.2) > -0.5 {
                    continue;
                }
                let free = |l: &Live| l.doing == Doing::Day && !l.there && l.chatty < t && l.shown >= 1.0 && l.s > 4.0 && l.s < town.people[l.who].legs[l.leg].len - 5.0;
                if !free(&self.live[i]) || !free(&self.live[j]) {
                    continue;
                }
                let roll = hash32(hash32(a.0 as u32 * 251 + b.0 as u32 * 13) ^ self.day ^ self.live[i].leg as u32 * 77);
                let until = t + 6.0 + (roll >> 8 & 0xff) as f32 / 255.0 * 11.0;
                for (n, with) in [(i, b.0), (j, a.0)] {
                    self.live[n].chatty = t + 20.0;
                    if roll % 5 == 0 {
                        self.live[n].doing = Doing::Meet { with, until };
                    }
                }
            }
        }
    }

    fn step_beasts(&mut self, k: usize, cx: &Around, dt: f32) {
        let all: Vec<(usize, Vec3, Vec2)> = self.live.iter().map(|l| (l.who, l.body.pos, l.body.vel)).collect();
        let cx = &Around { greeted: self.beasts.iter().any(Beast::greeting), ..*cx };
        for b in &mut self.beasts {
            let Some(m) = cx.models.get(b.model) else { continue };
            let Some(rig) = m.rig.as_ref() else { continue };
            b.step(rig, m, &self.towns[k], &all, cx, dt);
        }
    }

    /// The hour from the church of the nearest town, however far.
    fn ring(&mut self, cx: &Around, nearest: Option<usize>, dt: f32) {
        let (left, at) = self.toll;
        if left == 0 {
            return;
        }
        let Some(bell) = nearest.and_then(|k| self.towns[k].life.bell).filter(|b| self.people && b.distance(cx.player) < 1200.0) else {
            self.toll.0 = 0;
            return;
        };
        // `toll.1` is the seconds left to the next stroke.
        if at > 0.0 {
            self.toll.1 = at - dt;
            return;
        }
        emit(Noise::at(Sound::Bell, bell, 0.8));
        self.toll = (left - 1, 2.1);
    }

    fn noises(&mut self, k: usize, cx: &Around, now: f32) {
        let town = &self.towns[k];
        let t = self.t;
        let h = &self.hours;
        let by_day = now > h.dawn + 25.0 && now < h.dusk - 25.0;
        if let Some(at) = town.life.smithy.filter(|a| by_day && a.distance(cx.player) < 110.0) {
            if t > self.hammer.1 {
                if self.hammer.0 == 0 {
                    self.hammer = (4 + self.rng.next() % 7, t + self.rng.range(9.0, 30.0));
                } else {
                    emit(Noise::at(Sound::Anvil, at, 0.42 + 0.12 * self.rng.unit()));
                    self.hammer = (self.hammer.0 - 1, t + 0.52 + 0.1 * self.rng.unit());
                }
            }
        }
        if t > self.murmur {
            // Voices where three or more stand or sit together.
            self.murmur = t + self.rng.range(1.6, 3.4);
            let still: Vec<Vec3> = self.live.iter().filter(|l| l.there || matches!(l.doing, Doing::Meet { .. })).map(|l| l.body.pos).filter(|p| p.distance(cx.player) < 32.0).collect();
            if still.len() >= 3 {
                let at = still[self.rng.next() as usize % still.len()] + Vec3::Y * 1.5;
                emit(Noise::at(Sound::Murmur(self.rng.next() % 6), at, 0.10 + 0.012 * still.len().min(10) as f32));
            }
        }
        if t > self.crow {
            let cock = town.beasts.iter().find(|b| b.0 == beasts::Kind::Cock);
            let dawn = now > h.dawn - 25.0 && now < h.dawn + 70.0;
            self.crow = t + if dawn { self.rng.range(9.0, 26.0) } else { self.rng.range(90.0, 260.0) };
            if let Some(b) = cock.filter(|_| dawn || by_day) {
                let at = self.beasts.iter().find(|x| x.kind == beasts::Kind::Cock).map_or(Vec3::new(b.2.x, cx.player.y, b.2.y), |x| x.body.pos);
                if at.distance(cx.player) < 260.0 {
                    emit(Noise::call(at + Vec3::Y * 0.5, Cry::Crow, 1.0, self.rng.next(), b.1 as u16, 0x7100_0001, 0.0));
                }
            }
        }
    }

    /// Which chimneys near the player are smoking, and a puff from each as
    /// it is due. Most fires are lit in the morning and the evening, and
    /// more, and for longer, in the cold.
    fn smoke(&mut self, k: usize, cx: &Around, dt: f32) {
        let h = cx.hour;
        let bump = |mid: f32, wide: f32| (1.0 - ((h - mid) / wide).powi(2)).max(0.0);
        let share = (0.10 + 0.55 * bump(7.0, 2.4) + 0.6 * bump(18.8, 3.2) + 0.12 * bump(12.2, 1.2)) * (0.65 + 0.35 * cx.cold) + 0.28 * cx.cold;
        let town = &mut self.towns[k];
        let mut near: Vec<(f32, usize)> = town.life.chimneys.iter().enumerate().map(|(i, c)| (c.distance_squared(cx.player), i)).filter(|&(d, i)| d < 130.0 * 130.0 && (hash32(i as u32 * 41 + self.day) & 0xff) as f32 / 255.0 < share).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        for &(_, i) in near.iter().take(FIRES) {
            // Each fire its own strength.
            let rate = 1.6 + 1.0 * (hash32(i as u32 * 7 + 1) & 0xff) as f32 / 255.0;
            town.draught[i] += dt * rate;
            if town.draught[i] >= 1.0 {
                town.draught[i] = 0.35 * self.rng.unit();
                self.puffs.push(town.life.chimneys[i]);
            }
        }
    }

    /// Everybody as they are `alpha` into the step.
    pub fn instances(&self, alpha: f32, models: &[Model], seen: &dyn Fn(Vec3, f32) -> bool, pose: &mut Pose, fk: &mut Vec<(Vec3, Quat)>, out: &mut Vec<(usize, Instance)>) {
        let Some(town) = self.here.and_then(|k| self.towns.get(k)) else { return };
        for l in &self.live {
            let at = l.body.prev.lerp(l.body.pos, alpha) + Vec3::Y * l.body.lift;
            if !seen(at + Vec3::Y * 0.9, 1.2) {
                continue;
            }
            let look = &town.looks[town.people[l.who].look];
            let rig = look.seated.as_ref().filter(|_| l.sit > 0.5).unwrap_or(&look.rig);
            l.prev.lerp_into(&l.pose, alpha, pose);
            let yaw = l.body.prev_yaw + wrap_angle(l.body.yaw - l.body.prev_yaw) * alpha;
            // Nobody quite the height or the shade of the next.
            let h = hash32(l.who as u32 * 73 + 11);
            let scale = 0.95 + 0.09 * (h & 0xff) as f32 / 255.0;
            let shade = 0.93 + 0.13 * (h >> 8 & 0xff) as f32 / 255.0;
            let first = out.len();
            crate::anim::push_parts(rig, pose, models, look.voxel, scale, 1.0, look.pivot, at, yaw, [shade, shade, shade, 0.0], [0.0; 3], fk, out);
            out[first..].iter_mut().for_each(|(_, i)| i.fade[0] = 1.0 - l.shown);
        }
        for b in &self.beasts {
            let Some(m) = models.get(b.model) else { continue };
            let Some(rig) = m.rig.as_ref() else { continue };
            let at = b.body.prev.lerp(b.body.pos, alpha) + Vec3::Y * b.body.lift;
            if !seen(at + Vec3::Y * 0.3, 0.9) {
                continue;
            }
            b.prev.lerp_into(&b.pose, alpha, pose);
            let yaw = b.body.prev_yaw + wrap_angle(b.body.yaw - b.body.prev_yaw) * alpha;
            let first = out.len();
            crate::anim::push_parts(rig, pose, models, m.voxel, b.scale(), 1.0, m.pivot, at, yaw, [1.0, 1.0, 1.0, 0.0], [0.0; 3], fk, out);
            out[first..].iter_mut().for_each(|(_, i)| i.fade[0] = 1.0 - b.shown);
        }
    }
}

/// The most chimneys smoking at once.
const FIRES: usize = 14;

/// Empty hands.
const GRASP: Grasp = Grasp { style: Style::Pistol, bore: 0.0, reach: 0.3, fore: None };

/// How much to swerve or step back for a body at `o` moving at `v`: aside
/// where it lies ahead, by the right unless it is well over to the right
/// already, and straight off it inside `least`.
fn give_way(at: Vec2, dir: Vec2, o: Vec2, v: Vec2, reach: f32, least: f32) -> Vec2 {
    let to = o - at;
    let d = to.length();
    if d > reach || d < 1e-3 {
        return Vec2::ZERO;
    }
    let mut out = Vec2::ZERO;
    if dir != Vec2::ZERO && to.dot(dir) > 0.0 && v.dot(dir) < 1.0 {
        let right = Vec2::new(-dir.y, dir.x);
        let side = if to.dot(right) > 0.25 { -1.0 } else { 1.0 };
        out += right * side * (reach - d) / reach * 1.3;
    }
    if d < least {
        out -= to / d * (least - d) * 4.0;
    }
    out
}

/// The top of the street or the deck at `p`, looking from over the land's
/// own height, under any roof.
fn stand_y(store: &Store, p: Vec2) -> Option<f32> {
    let (vx, vz) = ((p.x * 4.0).floor() as i32, (p.y * 4.0).floor() as i32);
    let g = store.ground_vox(vx, vz)? / 4.0;
    // A bridge or a boardwalk lies over the land, and a cellar does not.
    let mut best = None;
    for from in [g + 1.2, g + 3.0] {
        if let Some((y, m)) = voxel_ground(store, p.x, p.y, from) {
            if !crate::world::matlib::has(m, crate::world::matlib::flag::WATER) {
                best = Some(y);
                break;
            }
        }
    }
    best
}

impl Town {
    fn new(life: TownLife, cast: &Cast, model: &dyn Fn(&str) -> Option<usize>) -> Town {
        let net = Net::of(&life);
        let seed = hash32(life.centre.x.to_bits() ^ life.centre.y.to_bits().rotate_left(9));
        let places = day::Places::of(&life, &net, seed);
        let looks = cast.of(&life.folk).to_vec();
        let mut homes: Vec<usize> = (0..life.doors.len()).filter(|&i| life.doors[i].does == crate::world::town::life::Use::Home).collect();
        if homes.is_empty() {
            homes = (0..life.doors.len()).collect();
        }
        let n = ((homes.len() as f32 * life.folk.per_house) as usize).min(life.folk.most as usize);
        let mut rng = Rng::new(seed);
        // Homes in a shuffled order, gone round as often as it takes.
        for i in (1..homes.len()).rev() {
            homes.swap(i, rng.next() as usize % (i + 1));
        }
        let people = if looks.is_empty() || homes.is_empty() {
            Vec::new()
        } else {
            (0..n)
                .map(|i| {
                    let look = rng.next() as usize % looks.len();
                    let pace = match looks[look].body {
                        2 => rng.range(1.2, 1.6),
                        3 | 4 => rng.range(0.75, 0.95),
                        _ => rng.range(1.1, 1.45),
                    };
                    Person { seed: hash32(seed ^ (i as u32 * 2_654_435)), home: homes[i % homes.len()], look, pace, child: looks[look].body == 2, day: None, legs: Vec::new() }
                })
                .collect()
        };
        let beasts = life
            .folk
            .animals
            .iter()
            .filter_map(|(name, n)| Some((name, model(name)?, *n)))
            // The kit's count is for a town of forty doors; a city has more,
            // though not as many a door.
            .map(|(name, m, n)| (name, m, (n as f32 * (life.doors.len() as f32 / 40.0).max(1.0).powf(0.65)) as u32))
            .flat_map(|(name, m, n)| beasts::homes(&life, name, n, seed).into_iter().map(move |at| (beasts::Kind::of(name), m, at)).collect::<Vec<_>>())
            .collect();
        let limbs = looks.first().map(|l| pose::Limbs::of(&l.rig));
        let draught = (0..life.chimneys.len()).map(|_| 0.0).collect();
        Town { life, net, places, people, looks, limbs, planned: 0, beasts, draught }
    }

    /// Work out the day of up to `n` more of its people.
    fn wake(&mut self, day: u32, hours: &day::Hours, n: usize) {
        for p in self.people.iter_mut().skip(self.planned).take(n) {
            day::plan(p, day, &self.life, &self.net, &mut self.places, hours);
            self.planned += 1;
        }
    }

    fn knot(&self, l: &Live) -> Option<u32> {
        match self.people[l.who].legs.get(l.leg)?.to {
            Goal::Spot(s) => match self.places.spots[s].kind {
                Kind::Talk(g) => Some(g),
                _ => None,
            },
            Goal::Door(_) => None,
        }
    }

    /// Person `i` in the flesh, `s` metres along leg `leg` of their day.
    fn arrive(&self, i: usize, leg: usize, s: f32, there: bool, cx: &Around) -> Option<Live> {
        let who = &self.people[i];
        let look = self.looks.get(who.look)?;
        let l = &who.legs[leg];
        let (at, dir) = along(&l.path, s);
        let spot = if let (true, Goal::Spot(k)) = (there, l.to) { Some(&self.places.spots[k]) } else { None };
        // By the seat, not on it: its top is no ground to stand on.
        let ground = match spot.filter(|p| p.seat_y > 0.0) {
            Some(p) => p.seat_y - 0.5,
            None => stand_y(cx.store, if s < 1.5 { along(&l.path, 1.6).0 } else { at })?,
        };
        let yaw = yaw_to(spot.map_or(dir, |p| p.face));
        let n = look.rig.bones.len();
        let sit = if spot.is_some_and(|p| p.seat_y > 0.0) { 1.0 } else { 0.0 };
        Some(Live {
            who: i,
            body: Tread::at(Vec3::new(at.x, ground, at.y), yaw),
            leg,
            s,
            there,
            doing: Doing::Day,
            fig: Figure::new(&look.rig, who.seed),
            pose: Pose::rest(n),
            prev: Pose::rest(n),
            sit,
            talk: 0.0,
            listen: 0.0,
            look: (0.0, 0.0),
            eyes: (0.0, 0.0),
            chatty: 0.0,
            ghost: 0.0,
            shown: 0.0,
            gone: false,
        })
    }

    /// The way in at a door that is not toward `from`.
    fn refuge(&self, at: Vec2, from: Vec2) -> Option<Vec<Vec2>> {
        let mut doors: Vec<(f32, usize)> = self.life.doors.iter().enumerate().map(|(i, d)| {
                // One that way counts as up to three times as far.
                let toward = (d.at - at).normalize_or_zero().dot((from - at).normalize_or_zero()).max(0.0);
                (d.at.distance(at) * (1.0 + 2.0 * toward), i)
            })
            .collect();
        doors.sort_by(|a, b| a.0.total_cmp(&b.0));
        doors.iter().take(4).find_map(|&(_, i)| {
            let d = &self.life.doors[i];
            let step = d.at + d.out * 0.9;
            let mut path = if at.distance(step) < 7.0 { vec![at] } else { self.net.path(at, d.kerb)? };
            path.extend([step, d.at - d.out * day::INSIDE]);
            Some(path)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::town::life::{Door, FolkKit, Use, Walk};

    fn town() -> Town {
        let door = |x: f32| Door { at: Vec2::new(x, 5.0), out: Vec2::new(0.0, -1.0), does: Use::Home, kerb: Vec2::new(x, 0.0) };
        let life = TownLife { ways: vec![Walk { pts: vec![Vec2::ZERO, Vec2::new(100.0, 0.0)], half: 3.0, walk: 0.0, quay: false }], doors: vec![door(10.0), door(90.0)], folk: FolkKit::default(), ..Default::default() };
        Town::new(life, &Cast::default(), &|_| None)
    }

    #[test]
    fn they_run_from_a_bang_to_a_door_away_from_it() {
        let t = town();
        let to = |from: f32| t.refuge(Vec2::new(50.0, 0.0), Vec2::new(from, 0.0)).unwrap().pop().unwrap().x;
        assert_eq!((to(40.0), to(60.0)), (90.0, 10.0));
    }

    #[test]
    fn walkers_pass_on_the_right_and_nobody_stands_in_another() {
        let ahead = give_way(Vec2::ZERO, Vec2::X, Vec2::new(1.0, 0.0), -Vec2::X, 1.6, 0.5);
        // Going east, right is south (+z).
        assert!(ahead.y > 0.2 && ahead.x.abs() < 1e-4, "{ahead}");
        let off = give_way(Vec2::ZERO, Vec2::ZERO, Vec2::new(0.2, 0.0), Vec2::ZERO, 1.6, 0.5);
        assert!(off.x < -0.5);
    }
}
