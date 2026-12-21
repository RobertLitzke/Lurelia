//! Monkeys in the trees (the `canopy` movement): a troop that lives in the
//! crowns of the world's placed trees (plants.rs) and comes down only when
//! it must.
//!
//! The troop follows one leader. The leader sits in a crown for a minute or
//! two at a time (howlers rest most of the day, and lie out all night), then
//! moves on to a neighbouring crown: along the limbs where the crowns touch,
//! with a short leap where they nearly do (`LEAP_M`), and down the trunk,
//! across the ground and up the next trunk only where no crown is in reach,
//! and then only now and then. Once in a while on a warm afternoon it climbs
//! down to drink at water near its trunk. The others follow it into its
//! crown a few seconds apart, so the troop strings out along the same way,
//! and in between they shift about inside the crown they are in.
//!
//! A seat is the top of a leaf or branch voxel with two voxels of air over
//! it, found by walking down a column through the crown (`ledge`), so a
//! monkey sits on the crown or in a hollow just inside it, never in the air
//! or in the wood. Where the voxels are not loaded it sits on the crown's
//! crest and finds a proper seat once they are.
//!
//! Startled (any one of the troop), the leader goes up and away from the
//! threat through the crowns, at a run and leaping gaps up to
//! `LEAP_FLEE_M`, and the rest follow at once; one caught on the ground runs
//! to the nearest trunk and climbs it. It never runs off along the ground.
//!
//! The body is the walker's (anim/life.rs): sitting, lying, feeding (the
//! graze pose) and looking while it rests, the walk and gallop on limbs and
//! the ground, and on a trunk the body tipped nose-up (`CLIMB_TILT`) with
//! the legs still striding, which is its climbing pose.
//!
//! A species with a `ground` share comes down to forage round the foot of
//! its tree for about that share of the day, hopping from spot to spot and
//! feeding; a troop's followers come down after a leader that does (langurs).
//! Night or a fright sends it back up.
//!
//! `scamper` (`solo`) is the squirrel: one to a tree, each its own leader,
//! quick about everything. Startled on the ground it runs to the nearest
//! trunk and goes up the side away from the threat, then clings there,
//! nose up, and shifts round the trunk to keep it between them while the
//! threat moves about, before it goes on up into the crown.
//!
//! Two squirrels on the ground near each other now and then chase: they tear
//! to the nearest trunk and spiral up it, the chaser a length behind; the
//! one in front goes on up into the crown and the chaser spirals back down
//! (`chase_up`).
//!
//! `lounge` (`solo` and `drops`) is the iguana: it basks alone in a crown,
//! and startled where the crown hangs over a river or lake it walks out
//! along a limb over the water and lets go, stays under for a while and
//! swims ashore, to climb back once the threat has gone (`plunge`).
//!
//! The species' own speeds set the pace: climbing is capped at one and a
//! half times its walk (or flee) speed, so a sloth creeps up a trunk; a
//! slow species (walk under 0.9 m/s) rests longer in proportion; and the
//! gap it leaps comes from its flee speed (`leap_of`): a slow climber
//! barely steps across, a spider monkey flings itself 4 m.
//!
//! `VG_CANOPY=1` prints where each monkey is and what it is doing every ten
//! seconds (`VG_CANOPY_EVERY` seconds if set); `VG_CANOPY_SCARE=x,z` stands
//! a threat at that point for every one within 25 m.

use super::plants::{Flora, PlantRef};
use super::terrain::Terrain;
use super::{Creature, Look, Species};
use crate::anim::life::{Act, Input};
use crate::anim::Anim;
use crate::util::FxHashMap as HashMap;
use crate::world::noise::{hash32, Rng};
use crate::world::store::Cell;
use glam::Vec3;
use std::f32::consts::{PI, TAU};

/// How far the body tips nose-up on a trunk, radians.
pub const CLIMB_TILT: f32 = 1.25;
/// The widest gap between crowns it leaps, metres; startled, wider.
const LEAP_M: f32 = 2.5;
const LEAP_FLEE_M: f32 = 3.5;
/// The farthest it crosses open ground to the next tree, metres.
const CROSS_M: f32 = 25.0;
/// How far from the trunk's bark its feet are when it climbs, metres.
const CLING_M: f32 = 0.26;
/// Seconds the troop stays alarmed after the threat was last near.
const ALARM_S: f32 = 8.0;
/// About how often a squirrel on the ground starts a chase, seconds.
const CHASE_EVERY_S: f32 = 240.0;

/// The widest gap it leaps unstartled, by its flee speed: the howler's and
/// squirrel's 2.5 m, a spider monkey's 4 m, a lizard's (flee under 3 m/s)
/// a metre, and a slow climber (flee under 1 m/s) only the smallest gaps.
fn leap_of(flee: f32) -> f32 {
    if flee < 1.0 {
        0.3
    } else if flee < 3.0 {
        1.0
    } else if flee >= 7.0 {
        4.0
    } else {
        LEAP_M
    }
}

/// Startled, a metre further, except for a slow climber or a lizard.
fn leap_far(leap: f32) -> f32 {
    if leap < 2.0 {
        leap
    } else {
        leap + (LEAP_FLEE_M - LEAP_M)
    }
}

/// A tree crown a monkey can live in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crown {
    /// Base of the trunk.
    pub base: Vec3,
    /// Top of the crown above the base, metres.
    pub top: f32,
    /// Crown radius, metres.
    pub r: f32,
    /// Trunk radius at the base, metres.
    pub trunk: f32,
}

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

/// The yaw that faces from `from` toward `to` (a model faces -Z).
fn face(from: Vec3, to: Vec3) -> f32 {
    let d = to - from;
    d.x.atan2(d.z) + PI
}

impl Crown {
    /// A plant big enough to carry a troop: a trunk, 5 m or more, and a
    /// crown at least 1.2 m round.
    pub fn of(p: &PlantRef) -> Option<Crown> {
        (p.trunk >= 0.1 && p.height >= 5.0 && p.crown >= 1.2).then_some(Crown {
            base: p.pos,
            top: p.height,
            r: p.crown,
            trunk: p.trunk,
        })
    }
    fn same(&self, o: &Crown) -> bool {
        flat(self.base - o.base).length_squared() < 0.01
    }
    /// The top of the crown, metres.
    fn crest(&self) -> f32 {
        self.base.y + self.top
    }
    /// About where the leaves begin, metres.
    fn low(&self) -> f32 {
        self.base.y + (self.top - (self.r * 1.6).min(self.top * 0.5)).max(2.5)
    }
    /// The open air between the two crowns' edges (negative where they
    /// overlap), metres.
    fn gap(&self, o: &Crown) -> f32 {
        flat(o.base - self.base).length() - self.r - o.r
    }
    /// Where the feet are on the trunk's bark at height `y` (metres, not
    /// above the base), on the side toward `dir`.
    fn bark(&self, y: f32, dir: Vec3) -> Vec3 {
        let h = (y - self.base.y).max(0.0);
        let r = self.trunk * (1.0 - 0.3 * (h / self.top).min(1.0)) + CLING_M;
        let d = flat(dir).normalize_or_zero();
        let d = if d == Vec3::ZERO { Vec3::X } else { d };
        Vec3::new(self.base.x + d.x * r, y, self.base.z + d.z * r)
    }
}

/// How it gets along one leg of a route.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    /// Along limbs through or between crowns.
    Limb,
    /// Through the air from one crown's edge to the next.
    Leap,
    /// Up a trunk.
    Up,
    /// Down a trunk.
    Down,
    /// On the ground.
    Ground,
    /// At the water's edge, drinking, for `hold` seconds.
    Drink,
    /// Holding still on a trunk's bark for `hold` seconds, nose up.
    Cling,
    /// Dropping off a limb into the water below.
    Fall,
    /// Lying under the water for `hold` seconds.
    Under,
    /// Swimming at the surface.
    Swim,
}

#[derive(Clone, Copy, Debug)]
pub struct Leg {
    pub to: Vec3,
    pub way: Way,
    /// The trunk climbed, for `Up` and `Down`.
    trunk: Vec3,
    hold: f32,
}

impl Leg {
    fn go(to: Vec3, way: Way) -> Leg {
        Leg { to, way, trunk: to, hold: 0.0 }
    }
    fn climb(to: Vec3, way: Way, c: &Crown) -> Leg {
        Leg { to, way, trunk: c.base, hold: 0.0 }
    }
}

/// Round and round the bark of `c`, `turns` times (the sign the way
/// round), from the side toward `from`, between heights `y0` and `y1`: up
/// if `y1` is higher, else down.
fn spiral(c: &Crown, y0: f32, y1: f32, from: Vec3, turns: f32) -> Vec<Leg> {
    let a0 = from.x.atan2(from.z);
    let n = ((turns.abs() * TAU) / 0.7).ceil().max(2.0) as usize;
    let way = if y1 >= y0 { Way::Up } else { Way::Down };
    (1..=n)
        .map(|i| {
            let k = i as f32 / n as f32;
            let a = a0 + turns * TAU * k;
            Leg::climb(c.bark(y0 + (y1 - y0) * k, Vec3::new(a.sin(), 0.0, a.cos())), way, c)
        })
        .collect()
}

/// Up the bark of `c` round from the side toward `from` to the side toward
/// `to`, starting at height `y` and gaining a little with each step, so the
/// way goes round the trunk and not through it.
fn around(c: &Crown, y: f32, from: Vec3, to: Vec3) -> Vec<Leg> {
    let (a0, a1) = (from.x.atan2(from.z), to.x.atan2(to.z));
    let d = (a1 - a0 + PI).rem_euclid(TAU) - PI;
    let n = (d.abs() / 0.8).ceil().max(1.0) as usize;
    let top = (c.low() - 0.3).max(y);
    (1..=n)
        .map(|i| {
            let a = a0 + d * i as f32 / n as f32;
            Leg::climb(c.bark((y + 0.25 * i as f32).min(top), Vec3::new(a.sin(), 0.0, a.cos())), Way::Up, c)
        })
        .collect()
}

#[derive(Clone, Debug)]
pub enum State {
    /// Sitting where it is, doing `act`, for `timer` seconds.
    Sit { timer: f32, act: Act },
    /// Along `path`, on leg `leg`, `s` metres from `from`.
    Go { path: Vec<Leg>, leg: usize, from: Vec3, s: f32 },
}

pub struct Canopy {
    pub state: State,
    /// The crown it is in or making for; None on the ground with no tree in
    /// reach (a zoo pen).
    pub crown: Option<Crown>,
    pub troop: u32,
    pub lead: bool,
    /// One to a tree, its own leader (`scamper`).
    solo: bool,
    /// The share of its waking hours it spends foraging on the ground.
    ground: f32,
    /// Down on the ground (as of its last step).
    down: bool,
    /// How far from `home` it forages where it has no tree: a zoo pen's
    /// 2.5 m, or 10 m for a squirrel put down where no tree grows.
    range: f32,
    /// Where the troop was put down, which the leader drifts back toward.
    home: Vec3,
    /// The leader's: seconds of alarm left.
    alarm: f32,
    /// A follower: has started after the leader's last move.
    called: bool,
    /// Sitting on a seat found in the voxels, not the crest stood in for it.
    seated: bool,
    /// The body's nose-up tip now, radians.
    tilt: f32,
    /// Lets go into water when startled (`lounge`).
    drops: bool,
    /// The widest gap it leaps unstartled, metres (`leap_of`).
    leap: f32,
    /// In a chase: going flat out though nothing alarmed it.
    racing: bool,
    /// How much longer than a howler it rests: 1, more for a slow species.
    rests: f32,
    log: f32,
    rng: Rng,
}

impl Canopy {
    pub fn moving(&self) -> bool {
        matches!(self.state, State::Go { .. })
    }
    /// Sitting in a crown, unalarmed: free for a display that keeps it
    /// where it is (a call).
    pub fn free(&self) -> bool {
        matches!(self.state, State::Sit { act, .. } if act != Act::Look) && self.crown.is_some()
    }
    /// What it is doing, in a few words.
    pub fn doing(&self) -> &'static str {
        match &self.state {
            State::Sit { act: Act::Graze, .. } if self.down => "feeding on the ground",
            State::Sit { .. } if self.down => "on the ground",
            State::Sit { act: Act::Lie, .. } => "lying in a crown",
            State::Sit { act: Act::Graze, .. } => "feeding in a crown",
            State::Sit { .. } => "sitting in a crown",
            State::Go { .. } if self.racing => "chasing round a trunk",
            State::Go { path, leg, .. } => match path.get(*leg).map(|l| l.way) {
                Some(Way::Up) => "climbing",
                Some(Way::Down) => "climbing down",
                Some(Way::Leap) => "leaping",
                Some(Way::Ground) => "crossing the ground",
                Some(Way::Drink) => "drinking",
                Some(Way::Cling) => "clinging to a trunk",
                Some(Way::Fall) => "dropping into the water",
                Some(Way::Under) => "under the water",
                Some(Way::Swim) => "swimming",
                _ => "moving through the crowns",
            },
        }
    }
}

/// The top of a leaf or branch voxel in column (x, z) between `lo` and `hi`
/// metres with two voxels of air over it: the highest if `top`, else one of
/// the first three down. None where the column is not loaded or has none.
fn ledge(t: &Terrain, x: f32, z: f32, lo: f32, hi: f32, top: bool, rng: &mut Rng) -> Option<Vec3> {
    let (vx, vz) = ((x * 4.0).floor() as i32, (z * 4.0).floor() as i32);
    let (v0, v1) = ((lo * 4.0).floor() as i32, (hi * 4.0).ceil() as i32);
    if v0 < 0 || !t.store.loaded(vx, v0, vz) || !t.store.loaded(vx, v1 + 2, vz) {
        return None;
    }
    let open = |c: Cell| matches!(c, Cell::Open | Cell::Passable);
    let (mut a1, mut a2) = (open(t.store.cell(vx, v1 + 1, vz)), open(t.store.cell(vx, v1 + 2, vz)));
    let mut found = [0i32; 3];
    let mut n = 0;
    for vy in (v0..=v1).rev() {
        let c = t.store.cell(vx, vy, vz);
        if matches!(c, Cell::Foliage | Cell::Solid) && a1 && a2 {
            found[n] = vy;
            n += 1;
            if n == found.len() || top {
                break;
            }
        }
        a2 = a1;
        a1 = open(c);
    }
    if n == 0 {
        return None;
    }
    let vy = if top { found[0] } else { found[((rng.unit() * n as f32) as usize).min(n - 1)] };
    // On leaves, on the leaf-cluster sprites drawn over them (cards up to
    // 0.8 m across), so it is not lost in them. The crown's outer surface
    // counts as leaves whatever its material says (blossom is not foliage).
    let leaves = vy == found[0] || t.store.cell(vx, vy, vz) == Cell::Foliage || t.store.get(vx, vy, vz).is_some_and(crate::mesh::sprites::leafy);
    let lift = if leaves { 0.45 } else { 0.0 };
    Some(Vec3::new(x, (vy + 1) as f32 * 0.25 + lift, z))
}

/// A seat in crown `c`: near the middle and on top if `high`, else
/// anywhere in it, on top three times in four. The second value is false where the voxels are not
/// loaded and the crest stands in for it.
fn seat(t: &Terrain, c: &Crown, high: bool, rng: &mut Rng) -> (Vec3, bool) {
    for _ in 0..10 {
        let a = rng.unit() * TAU;
        let rr = c.r * if high { 0.1 + 0.35 * rng.unit() } else { 0.2 + 0.6 * rng.unit() };
        let (x, z) = (c.base.x + a.sin() * rr, c.base.z + a.cos() * rr);
        // Mostly out on top of the leaves, sometimes in a hollow inside.
        let top = high || rng.unit() < 0.75;
        if let Some(p) = ledge(t, x, z, c.low(), c.crest() + 1.0, top, rng) {
            return (p, true);
        }
    }
    let a = rng.unit() * TAU;
    let rr = c.r * 0.3 * rng.unit();
    (Vec3::new(c.base.x + a.sin() * rr, c.crest() - rr * 0.3, c.base.z + a.cos() * rr), false)
}

/// The ground at (x, z) near height `y`.
fn ground(t: &Terrain, x: f32, z: f32, y: f32) -> f32 {
    t.ground(x, z, y + 1.5).map(|g| g.0).or_else(|| t.height(x, z)).unwrap_or(y)
}

/// Where the crowns `a` and `b` come closest, on `a`'s edge (`k` 0) or
/// `b`'s (`k` 1): a seat in that column, or the crest of the lower crown.
fn edge(t: &Terrain, a: &Crown, b: &Crown, k: f32, rng: &mut Rng) -> Vec3 {
    let dir = flat(b.base - a.base).normalize_or_zero();
    let along = (flat(b.base - a.base).length() - b.r * 0.85).max(a.r * 0.5);
    let d = if k < 0.5 { (a.r * 0.85).min(along) } else { along };
    let (x, z) = (a.base.x + dir.x * d, a.base.z + dir.z * d);
    let (lo, hi) = (a.low().min(b.low()), a.crest().max(b.crest()) + 1.0);
    ledge(t, x, z, lo, hi, true, rng).unwrap_or_else(|| Vec3::new(x, a.crest().min(b.crest()) - 0.5, z))
}

/// The way from `at` in crown `from` to a seat in crown `to`: through the
/// crowns where they touch or nearly do, else down, across and up.
#[allow(clippy::too_many_arguments)]
fn route(t: &Terrain, at: Vec3, from: Option<&Crown>, to: &Crown, high: bool, fleeing: bool, leap: f32, rng: &mut Rng) -> Vec<Leg> {
    let (end, _) = seat(t, to, high, rng);
    let mut path = Vec::new();
    let reach = if fleeing { leap_far(leap) } else { leap };
    match from {
        Some(a) if a.same(to) => path.push(Leg::go(end, Way::Limb)),
        Some(a) if a.gap(to) <= 0.3 => {
            path.push(Leg::go(edge(t, a, to, 0.5, rng), Way::Limb));
            path.push(Leg::go(end, Way::Limb));
        }
        Some(a) if a.gap(to) <= reach => {
            path.push(Leg::go(edge(t, a, to, 0.0, rng), Way::Limb));
            path.push(Leg::go(edge(t, a, to, 1.0, rng), Way::Leap));
            path.push(Leg::go(end, Way::Limb));
        }
        _ => {
            // Down this trunk (if up one), across, up the next.
            let mut foot_at = at;
            if let Some(a) = from {
                let dir = to.base - a.base;
                path.push(Leg::climb(a.bark(a.low(), dir), Way::Limb, a));
                let foot = a.bark(a.base.y, dir);
                let foot = Vec3::new(foot.x, ground(t, foot.x, foot.z, a.base.y), foot.z);
                path.push(Leg::climb(foot, Way::Down, a));
                foot_at = foot;
            }
            let dir = foot_at - to.base;
            let foot = to.bark(to.base.y, dir);
            let foot = Vec3::new(foot.x, ground(t, foot.x, foot.z, to.base.y), foot.z);
            path.push(Leg::go(foot, Way::Ground));
            path.push(Leg::climb(to.bark(to.low(), dir), Way::Up, to));
            path.push(Leg::go(end, Way::Limb));
        }
    }
    path
}

/// The crown the leader goes to next from `c`: a neighbour in reach through
/// the crowns first, drifting home when far from it; with `away`, only one
/// through the crowns and away from the threat. The bool is whether it is
/// across open ground.
fn next_crown(flora: &Flora, c: &Crown, home: Vec3, away: Option<Vec3>, leap: f32, rng: &mut Rng) -> Option<(Crown, bool)> {
    let reach = if away.is_some() { leap_far(leap) } else { leap };
    let back = flat(home - c.base);
    let mut best: Option<(f32, Crown, bool)> = None;
    for p in flora.near(c.base.x, c.base.z, c.r + 14.0 + CROSS_M, None) {
        let Some(o) = Crown::of(p) else { continue };
        if o.same(c) {
            continue;
        }
        let gap = c.gap(&o);
        let canopy = gap <= reach;
        if gap > CROSS_M || (away.is_some() && !canopy) {
            continue;
        }
        let dir = flat(o.base - c.base).normalize_or_zero();
        let mut score = rng.unit() + if canopy { 3.0 } else { 0.0 } + o.top.min(30.0) * 0.03;
        if let Some(w) = away {
            if dir.dot(w) < 0.0 {
                continue;
            }
            score += dir.dot(w) * 3.0;
        }
        if back.length() > 40.0 {
            score += dir.dot(back.normalize()) * 1.5;
        }
        if best.as_ref().is_none_or(|b| score > b.0) {
            best = Some((score, o, !canopy));
        }
    }
    best.map(|b| (b.1, b.2))
}

/// The nearest crown to `at` within `r`.
fn nearest(flora: &Flora, at: Vec3, r: f32) -> Option<Crown> {
    flora
        .near(at.x, at.z, r, None)
        .filter_map(Crown::of)
        .min_by(|a, b| flat(a.base - at).length_squared().total_cmp(&flat(b.base - at).length_squared()))
}

/// Water to drink from near the foot of crown `c`: a dry spot a metre short
/// of a river or lake within 25 m.
fn water_near(t: &Terrain, c: &Crown, rng: &mut Rng) -> Option<Vec3> {
    for _ in 0..10 {
        let a = rng.unit() * TAU;
        let d = 6.0 + rng.unit() * 19.0;
        let dir = Vec3::new(a.sin(), 0.0, a.cos());
        let w = c.base + dir * d;
        if t.inland_water(w.x, w.z).is_none() {
            continue;
        }
        // Back toward the trunk until dry.
        let mut s = d;
        while s > 2.0 {
            s -= 0.5;
            let p = c.base + dir * s;
            if t.inland_water(p.x, p.z).is_none() && !t.wet(p.x, p.z) {
                return Some(Vec3::new(p.x, ground(t, p.x, p.z, c.base.y), p.z));
            }
        }
    }
    None
}

/// What it does sitting in a crown, and for how long.
fn rest(c: &mut Canopy, awake: bool, alarmed: bool, down: bool) -> State {
    c.racing = false;
    if alarmed {
        let timer = if c.lead { 0.3 + c.rng.unit() * 0.7 } else { 2.0 + c.rng.unit() * 3.0 };
        return State::Sit { timer, act: Act::Look };
    }
    // On the ground at dusk with a tree to go to: up it before long.
    if !awake && down && c.crown.is_some() {
        return State::Sit { timer: 0.5 + c.rng.unit(), act: Act::Look };
    }
    if !awake {
        return State::Sit { timer: (120.0 + c.rng.unit() * 280.0) * c.rests, act: Act::Lie };
    }
    // Foraging on the ground: mostly feeding, heads up now and then.
    if down {
        let r = c.rng.unit();
        let act = if r < 0.55 {
            Act::Graze
        } else if r < 0.8 {
            Act::Look
        } else {
            Act::Sit
        };
        let timer = if c.solo { 2.0 + c.rng.unit() * 8.0 } else { 8.0 + c.rng.unit() * 30.0 };
        return State::Sit { timer, act };
    }
    let r = c.rng.unit();
    let act = if r < 0.45 {
        Act::Sit
    } else if r < 0.7 {
        Act::Lie
    } else if r < 0.85 {
        Act::Graze
    } else {
        Act::Look
    };
    let timer = if c.lead { 40.0 + c.rng.unit() * 110.0 } else { 20.0 + c.rng.unit() * 70.0 };
    // A squirrel never sits as long as a howler; an iguana basks.
    let timer = if c.solo && !c.drops { timer * 0.35 } else { timer } * c.rests;
    State::Sit { timer, act }
}

/// A dry spot on the ground `lo` to `hi` metres from `centre` and no more
/// than `keep.1` from `keep.0`.
fn forage_spot(t: &Terrain, centre: Vec3, lo: f32, hi: f32, keep: (Vec3, f32), rng: &mut Rng) -> Option<Vec3> {
    for _ in 0..10 {
        let a = rng.unit() * TAU;
        let d = lo + rng.unit() * (hi - lo);
        let (x, z) = (centre.x + a.sin() * d, centre.z + a.cos() * d);
        if flat(Vec3::new(x, 0.0, z) - keep.0).length() > keep.1 || t.inland_water(x, z).is_some() || t.wet(x, z) {
            continue;
        }
        return Some(Vec3::new(x, ground(t, x, z, centre.y), z));
    }
    None
}

/// From `at` in crown `c` down its trunk to `to` on the ground.
fn climb_down(t: &Terrain, c: &Crown, to: Vec3) -> Vec<Leg> {
    let dir = to - c.base;
    let foot = c.bark(c.base.y, dir);
    let foot = Vec3::new(foot.x, ground(t, foot.x, foot.z, c.base.y), foot.z);
    vec![Leg::climb(c.bark(c.low(), dir), Way::Limb, c), Leg::climb(foot, Way::Down, c), Leg::go(to, Way::Ground)]
}

/// A squirrel startled on the ground at `at`: to the foot of `c` on its own
/// side, up and round the bark to the side away from `threat`, a hold
/// there, then on up into the crown.
fn round_trunk(t: &Terrain, at: Vec3, c: &Crown, threat: Vec3, rng: &mut Rng) -> Vec<Leg> {
    let mine = flat(at - c.base);
    let mine = if mine.length_squared() < 1e-4 { Vec3::X } else { mine };
    let far = flat(c.base - threat);
    let far = if far.length_squared() < 1e-4 { -mine } else { far };
    let foot = c.bark(c.base.y, mine);
    let foot = Vec3::new(foot.x, ground(t, foot.x, foot.z, c.base.y), foot.z);
    let y = (c.base.y + 1.0 + rng.unit() * 1.5).min(c.low() - 0.5).max(foot.y + 0.4);
    let mut path = vec![Leg::go(foot, Way::Ground), Leg::climb(c.bark(y, mine), Way::Up, c)];
    path.extend(around(c, y, mine, far));
    let hold_at = path.last().map_or(foot, |l| l.to);
    path.push(Leg { to: hold_at, way: Way::Cling, trunk: c.base, hold: 4.0 + rng.unit() * 8.0 });
    path.push(Leg::climb(c.bark(c.low(), far), Way::Up, c));
    path.push(Leg::go(seat(t, c, true, rng).0, Way::Limb));
    path
}

/// An iguana startled in crown `c`: out along a limb to a point over water
/// under the crown (the side away from the threat if it can), a drop into
/// it, a spell under, and a swim to the nearest dry bank. None where no
/// water lies under the crown.
fn plunge(t: &Terrain, c: &Crown, away: Vec3, rng: &mut Rng) -> Option<Vec<Leg>> {
    // A river or lake, or the sea's own level over a sunken swamp.
    let water = |x: f32, z: f32| t.inland_water(x, z).or_else(|| t.height(x, z).map(|h| (t.sea, t.sea - h)).filter(|w| w.1 > 0.0));
    let mut best: Option<(f32, Vec3, f32, f32)> = None;
    for i in 0..16 {
        let a = i as f32 / 16.0 * TAU + rng.unit() * 0.3;
        let dir = Vec3::new(a.sin(), 0.0, a.cos());
        for k in [0.5, 0.7, 0.9] {
            let p = c.base + dir * (c.r * k);
            let Some((level, depth)) = water(p.x, p.z) else { continue };
            if depth < 0.3 {
                continue;
            }
            let score = dir.dot(away) + k;
            if best.is_none_or(|b| score > b.0) {
                best = Some((score, Vec3::new(p.x, 0.0, p.z), level, depth));
            }
        }
    }
    let (_, p, level, depth) = best?;
    let limb = ledge(t, p.x, p.z, c.low(), c.crest() + 1.0, true, rng).unwrap_or(Vec3::new(p.x, c.low() + 0.3, p.z));
    // Down in it, short of the bottom.
    let under = Vec3::new(p.x, level - (depth * 0.6).min(0.4), p.z);
    // Ashore: on out the way it fell until dry, else back toward the trunk.
    let out = flat(p - c.base).normalize_or_zero();
    let mut bank = None;
    for (from, dir) in [(p, out), (p, -out)] {
        let mut s = 0.5;
        while s < 20.0 && bank.is_none() {
            let q = from + dir * s;
            if water(q.x, q.z).is_none() {
                bank = Some(Vec3::new(q.x, ground(t, q.x, q.z, level), q.z));
            }
            s += 0.5;
        }
    }
    let bank = bank?;
    let to_bank = flat(bank - p).normalize_or_zero();
    let edge = bank - to_bank * 0.6;
    Some(vec![
        Leg::go(limb, Way::Limb),
        Leg::go(Vec3::new(p.x, level - 0.1, p.z), Way::Fall),
        Leg { to: under, way: Way::Under, trunk: under, hold: 20.0 + rng.unit() * 40.0 },
        Leg::go(Vec3::new(edge.x, level - 0.08, edge.z), Way::Swim),
        Leg::go(bank, Way::Ground),
    ])
}

/// Two squirrels' chase round crown `c`: the way of the one in front (`lead`
/// at `at`) and of the chaser (at `behind`). Both run to the foot and
/// spiral up the trunk, the chaser on the same line a length or so back;
/// the one in front goes on into the crown, the chaser spirals back down
/// and off across the ground.
fn chase_up(t: &Terrain, c: &Crown, at: Vec3, behind: Vec3, rng: &mut Rng) -> (Vec<Leg>, Vec<Leg>) {
    let side = flat(at - c.base);
    let side = if side.length_squared() < 1e-4 { Vec3::X } else { side };
    let foot = c.bark(c.base.y, side);
    let foot = Vec3::new(foot.x, ground(t, foot.x, foot.z, c.base.y), foot.z);
    let top = (c.base.y + 2.5 + rng.unit() * 2.5).min(c.low() - 0.3).max(foot.y + 1.2);
    let turns = (1.5 + rng.unit()) * if rng.unit() < 0.5 { 1.0 } else { -1.0 };
    let up = spiral(c, foot.y + 0.3, top, side, turns);
    let high = up.last().map_or(foot, |l| l.to);
    let high_dir = flat(high - c.base);
    let mut lead = vec![Leg::go(foot, Way::Ground)];
    lead.extend(up.iter().copied());
    lead.push(Leg::climb(c.bark(c.low(), high_dir), Way::Up, c));
    lead.push(Leg::go(seat(t, c, false, rng).0, Way::Limb));
    let mut chaser = vec![Leg::go(at, Way::Ground), Leg::go(foot, Way::Ground)];
    chaser.extend(up);
    // A beat on the bark, then down the other way and off.
    chaser.push(Leg { to: high, way: Way::Cling, trunk: c.base, hold: 0.8 + rng.unit() * 1.5 });
    let down = spiral(c, top, foot.y + 0.1, high_dir, -turns * 0.6);
    let low = down.last().map_or(foot, |l| l.to);
    chaser.extend(down);
    let off = forage_spot(t, low, 2.0, 5.0, (c.base, 12.0), rng).unwrap_or(behind);
    chaser.push(Leg::go(off, Way::Ground));
    (lead, chaser)
}

/// `n` monkeys of species `s`, a troop, in the crowns round `at`. With no
/// tree within 40 m it spawns none, unless `ground` (a zoo pen), when they
/// sit on the ground.
#[allow(clippy::too_many_arguments)]
pub fn spawn(world: &mut hecs::World, s: usize, sp: &Species, flora: &Flora, t: &Terrain, at: Vec3, n: u32, seed: u32, on_ground: bool) -> bool {
    let (solo, drops) = match sp.verb().mover {
        super::locomotion::Mover::Canopy { solo, drops } => (solo, drops),
        _ => (false, false),
    };
    let crown = nearest(flora, at, 40.0);
    if crown.is_none() && !on_ground && !solo {
        return false;
    }
    // Squirrels one to a tree: the nearest trees round the spot, in turn.
    let mut trees: Vec<Crown> = if solo { flora.near(at.x, at.z, 40.0, None).filter_map(Crown::of).collect() } else { Vec::new() };
    trees.sort_by(|a, b| flat(a.base - at).length_squared().total_cmp(&flat(b.base - at).length_squared()));
    trees.dedup_by(|a, b| a.same(b));
    for k in 0..n.max(1) {
        let crown = if trees.is_empty() { crown } else { Some(trees[k as usize % trees.len()]) };
        let troop = hash32(seed ^ 0x7a0b ^ if solo { k.wrapping_mul(0x85eb_ca6b) } else { 0 }) | 1;
        let mut c = Canopy {
            state: State::Sit { timer: 0.0, act: Act::Sit },
            crown,
            troop,
            lead: solo || k == 0,
            solo,
            ground: sp.beh.ground.clamp(0.0, 1.0),
            down: false,
            range: if on_ground { 2.5 } else { 10.0 },
            home: crown.map_or(at, |c| c.base),
            alarm: 0.0,
            called: false,
            seated: false,
            tilt: 0.0,
            drops,
            leap: leap_of(sp.beh.flee_speed),
            racing: false,
            rests: (0.9 / sp.beh.walk_speed.max(0.05)).clamp(1.0, 6.0),
            log: 0.0,
            rng: Rng::new(hash32(seed ^ k.wrapping_mul(0x9e37_79b9)) | 1),
        };
        // Some of a foraging kind start on the ground.
        let go_down = c.ground > 0.0 && c.rng.unit() < c.ground;
        let start_down = crown.filter(|_| go_down).and_then(|cr| forage_spot(t, cr.base, 2.0, 7.0, (cr.base, 12.0), &mut c.rng));
        let pos = match crown {
            _ if start_down.is_some() => {
                c.seated = true;
                c.down = true;
                start_down.unwrap()
            }
            Some(cr) => {
                let (p, ok) = seat(t, &cr, false, &mut c.rng);
                c.seated = ok;
                p
            }
            None => {
                c.down = true;
                let a = c.rng.unit() * TAU;
                let r = 0.5 + c.rng.unit() * 2.5;
                let (x, z) = (at.x + a.sin() * r, at.z + a.cos() * r);
                Vec3::new(x, ground(t, x, z, at.y), z)
            }
        };
        let down = c.down;
        c.state = rest(&mut c, true, false, down);
        let yaw = c.rng.unit() * TAU;
        world.spawn((c, Creature::of(s), Look::new(sp.model, pos, yaw)));
    }
    true
}

/// What the troop knows this step: the leader's crown and whether it is
/// alarmed.
#[derive(Clone, Copy)]
struct Troop {
    crown: Option<Crown>,
    lead_on_ground: bool,
    /// Where the leader is foraging, while it is down on the ground.
    down: Option<Vec3>,
    alarm: bool,
    seen: Option<Vec3>,
}

/// Step every monkey.
pub fn update(cx: &mut super::movers::StepCtx) {
    let (species, models, flora, dt, threat, t, hour) = (cx.species, cx.models, cx.flora, cx.dt, cx.threat, cx.terrain, cx.hour);
    let shelter = cx.sky.sheltering();
    let world = &mut *cx.world;
    // VG_CANOPY_SCARE=x,z: a threat standing there, for every one within
    // 25 m, to watch them flee from it.
    let scare = lur_base::knob::VG_CANOPY_SCARE.get().and_then(|v| {
        let mut it = v.split(',').map(|n| n.trim().parse::<f32>().ok());
        Some(Vec3::new(it.next()??, threat.pos.y, it.next()??))
    });
    let player = scare.unwrap_or(threat.pos);
    // Bodies for the rigged ones.
    let bare: Vec<(hecs::Entity, usize, u32)> = world
        .query::<(hecs::Entity, &Canopy, &Look, &Creature)>()
        .without::<&Anim>()
        .iter()
        .filter(|(_, _, l, _)| models.get(l.model).is_some_and(|m| m.rig.is_some()))
        .map(|(e, c, l, cr)| (e, l.model, c.troop ^ cr.species as u32 ^ e.id()))
        .collect();
    for (e, model, seed) in bare {
        let rig = models[model].rig.as_ref().unwrap();
        let sp = world.get::<&Creature>(e).map(|c| c.species).ok();
        let routine = sp.map_or(super::locomotion::VERBS[0].routine, |s| species[s].verb().routine);
        let mut anim = Anim::alive(rig, rig.table(routine), seed);
        if let Some(l) = anim.life.as_mut() {
            l.on_side = sp.is_some_and(|s| species[s].beh.sleeps_on_side);
        }
        let _ = world.insert_one(e, anim);
    }

    // Who leads, and what each troop knows.
    let mut troops: HashMap<u32, Troop> = HashMap::default();
    let mut leaders: HashMap<u32, hecs::Entity> = HashMap::default();
    for (e, c, look, me, morph) in world.query::<(hecs::Entity, &Canopy, &Look, &Creature, Option<&crate::variety::Morph>)>().iter() {
        let near = match scare {
            Some(p) => flat(look.pos - p).length() < 25.0,
            None => flat(look.pos - player).length() < super::startle::sense(&species[me.species], morph, None, threat, look.pos, 4.0),
        };
        let tr = troops.entry(c.troop).or_insert(Troop { crown: None, lead_on_ground: false, down: None, alarm: false, seen: None });
        if near {
            tr.seen = Some(player);
        }
        if c.lead {
            leaders.insert(c.troop, e);
            tr.crown = c.crown;
            tr.alarm |= c.alarm > 0.0;
            tr.lead_on_ground = matches!(&c.state, State::Go { path, leg, .. } if path.get(*leg).is_some_and(|l| matches!(l.way, Way::Down | Way::Ground | Way::Drink)));
            let foraging = match &c.state {
                State::Sit { .. } => c.down,
                State::Go { path, leg, .. } => path.get(*leg).is_some_and(|l| l.way == Way::Ground) && c.down,
            };
            tr.down = (foraging && c.crown.is_some()).then_some(look.pos);
        }
    }
    // A troop whose leader has gone takes the first of the rest.
    let mut promote = Vec::new();
    for (e, c) in world.query::<(hecs::Entity, &Canopy)>().iter() {
        if !leaders.contains_key(&c.troop) {
            leaders.insert(c.troop, e);
            promote.push(e);
        }
    }
    for e in promote {
        if let Ok(mut c) = world.get::<&mut Canopy>(e) {
            c.lead = true;
            c.called = false;
        }
    }
    for tr in troops.values_mut() {
        tr.alarm |= tr.seen.is_some();
    }

    chases(world, species, flora, t, dt, hour, shelter);

    let log = lur_base::knob::VG_CANOPY.is_set();
    for (look, c, me, morph, anim, show) in world.query_mut::<(&mut Look, &mut Canopy, &Creature, Option<&crate::variety::Morph>, Option<&mut Anim>, Option<&super::display::Show>)>() {
        look.begin_step();
        let sp = &species[me.species];
        let (pace, _) = crate::variety::pace(morph);
        let tr = troops.get(&c.troop).copied().unwrap_or(Troop { crown: None, lead_on_ground: false, down: None, alarm: false, seen: None });
        if c.lead {
            if tr.seen.is_some() {
                c.alarm = ALARM_S;
            } else {
                c.alarm = (c.alarm - dt).max(0.0);
            }
        }
        let alarmed = tr.alarm || (c.lead && c.alarm > 0.0);
        let awake = super::diel::drowsy_now(sp.beh.period(), hour, shelter) < super::diel::ABOUT;
        let away = flat(look.pos - player).normalize_or_zero();
        let level = anim.as_ref().and_then(|a| a.life.as_ref()).map_or(0.0, |l| l.level);

        let state = std::mem::replace(&mut c.state, State::Sit { timer: 0.0, act: Act::Sit });
        c.state = match state {
            State::Sit { mut timer, mut act } => {
                timer -= dt;
                // In a display (a call): held where it sits, in the posture
                // the display asks for, facing where it says.
                if let Some(s) = show {
                    timer = timer.max(1.0);
                    act = s.out.act.unwrap_or(Act::Stand);
                    if let super::display::Drive::Stay { face: Some(y) } = s.out.drive {
                        look.yaw = crate::util::turn_toward(look.yaw, y, (dt * 4.0).min(1.0));
                    }
                }
                // A follower goes after its leader a few seconds behind.
                let on_ground = c.crown.is_none_or(|cr| look.pos.y < cr.low() - 1.0);
                let gone = !c.lead && !tr.lead_on_ground && tr.crown.is_some_and(|l| c.crown.is_none_or(|m| !m.same(&l)));
                // A foraging troop: down after a leader that goes down, up
                // after one that goes back up.
                let gone = gone || (!c.lead && c.ground > 0.0 && awake && !alarmed && tr.down.is_some() != on_ground);
                if gone && !c.called {
                    c.called = true;
                    let lag = if alarmed { 0.2 + c.rng.unit() * 1.3 } else { 1.0 + c.rng.unit() * 6.0 };
                    timer = timer.min(lag);
                }
                // Startled: a leader goes at once, and so does one on the ground.
                if alarmed && act != Act::Look && (c.lead || on_ground) {
                    timer = timer.min(0.2);
                }
                if timer > 0.0 {
                    // Find a proper seat once the voxels are in.
                    if !c.seated {
                        if let Some(cr) = c.crown {
                            let (p, ok) = seat(t, &cr, false, &mut c.rng);
                            if ok {
                                look.pos = p;
                                look.prev_pos = p;
                                c.seated = true;
                            }
                        }
                    }
                    if act != Act::Lie && c.rng.unit() < dt * 0.05 {
                        look.yaw += (c.rng.unit() - 0.5) * 2.0;
                    }
                    if let Some(p) = tr.seen.filter(|_| act != Act::Lie) {
                        look.yaw = crate::util::turn_toward(look.yaw, face(look.pos, p), (dt * 2.0).min(1.0));
                    }
                    State::Sit { timer, act }
                } else {
                    match decide(c, look.pos, &tr, flora, t, awake, alarmed, away, player, hour) {
                        Some(path) if !path.is_empty() => {
                            c.called = false;
                            State::Go { path, leg: 0, from: look.pos, s: 0.0 }
                        }
                        _ => rest(c, awake, alarmed, on_ground),
                    }
                }
            }
            State::Go { mut path, mut leg, mut from, mut s } => {
                // Clinging to a trunk and seen: round the bark to keep the
                // trunk between it and the threat.
                if let (Some(l), Some(pl), Some(cr)) = (path.get(leg).copied(), tr.seen, c.crown) {
                    let side = flat(look.pos - cr.base).normalize_or_zero();
                    let toward = flat(pl - cr.base).normalize_or_zero();
                    if l.way == Way::Cling && side.dot(toward) > -0.4 {
                        let round = around(&cr, look.pos.y, side, -toward);
                        let end = round.last().map_or(look.pos, |r| r.to);
                        path.splice(leg..=leg, round.into_iter().chain([Leg { to: end, ..l }]));
                        from = look.pos;
                        s = 0.0;
                    }
                }
                match path.get(leg).copied() {
                None => rest(c, awake, alarmed, c.down),
                Some(l) => {
                    let fast = alarmed || c.racing;
                    // Climbing at no more than the species' own pace allows.
                    let climb_cap = if fast { sp.beh.flee_speed.max(sp.beh.walk_speed) } else { sp.beh.walk_speed }.max(0.05) * 1.5;
                    let speed = match l.way {
                        Way::Limb if fast => sp.beh.flee_speed * 0.7,
                        Way::Limb => sp.beh.walk_speed,
                        Way::Leap => sp.beh.flee_speed.max(4.0),
                        Way::Up | Way::Down if fast => if c.solo { 3.0 } else { 1.8 },
                        Way::Up | Way::Down => if c.solo { 1.2 } else { 0.6 },
                        Way::Cling | Way::Under => 1.0,
                        Way::Fall => 6.0,
                        Way::Swim => sp.beh.walk_speed.max(0.3) * 1.2,
                        Way::Ground if fast => sp.beh.flee_speed,
                        Way::Ground => sp.beh.walk_speed * 1.4,
                        Way::Drink => 1.0,
                    }
                    .min(if matches!(l.way, Way::Up | Way::Down) { climb_cap } else { f32::MAX })
                        * pace
                        // Getting up first.
                        * if level > 0.15 { 0.15 } else { 1.0 };
                    let len = if matches!(l.way, Way::Drink | Way::Cling | Way::Under) { l.hold } else { (l.to - from).length() };
                    s += speed.max(0.05) * dt;
                    // Startled at the water, it stops drinking.
                    let k = if len > 1e-3 && !(l.way == Way::Drink && alarmed) { (s / len).min(1.0) } else { 1.0 };
                    let d = l.to - from;
                    let mut p = from.lerp(l.to, k);
                    match l.way {
                        Way::Leap => p.y += (0.3 + 0.25 * flat(d).length()) * (PI * k).sin(),
                        Way::Ground => p.y = ground(t, p.x, p.z, p.y),
                        _ => {}
                    }
                    let was = look.pos;
                    look.pos = p;
                    let want_yaw = match l.way {
                        Way::Up | Way::Down | Way::Cling => Some(face(p, l.trunk)),
                        Way::Drink | Way::Under | Way::Fall => None,
                        _ if flat(p - was).length() > 1e-4 => Some(face(was, p)),
                        _ => None,
                    };
                    if let Some(y) = want_yaw {
                        look.yaw = crate::util::turn_toward(look.yaw, y, (dt * 8.0).min(1.0));
                    }
                    if k >= 1.0 {
                        leg += 1;
                        from = l.to;
                        s = 0.0;
                    }
                    if leg >= path.len() {
                        c.seated = true;
                        let down = c.crown.is_none_or(|cr| look.pos.y < cr.low() - 1.0);
                        rest(c, awake, alarmed, down)
                    } else {
                        State::Go { path, leg, from, s }
                    }
                }
                }
            }
        };
        let clinging = matches!(&c.state, State::Go { path, leg, .. } if path.get(*leg).is_some_and(|l| matches!(l.way, Way::Up | Way::Down | Way::Cling | Way::Fall | Way::Under | Way::Swim)));
        c.down = !clinging && c.crown.is_none_or(|cr| look.pos.y < cr.low() - 1.0);

        // The body.
        let (moving, way, speed) = match &c.state {
            State::Go { path, leg, .. } => {
                let w = path.get(*leg).map_or(Way::Limb, |l| l.way);
                let v = (look.pos - look.prev_pos).length() / dt.max(1e-4);
                (!matches!(w, Way::Drink | Way::Cling | Way::Under), w, v)
            }
            State::Sit { .. } => (false, Way::Limb, 0.0),
        };
        let tilt_want = match (moving, way) {
            (true, Way::Up | Way::Down) | (false, Way::Cling) => CLIMB_TILT,
            // Head first into the water.
            (true, Way::Fall) => -0.9,
            (true, Way::Limb) => {
                let d = look.pos - look.prev_pos;
                (d.y).atan2(flat(d).length().max(1e-3)).clamp(-0.5, 0.5)
            }
            _ => 0.0,
        };
        c.tilt += (tilt_want - c.tilt) * (dt * 6.0).min(1.0);
        if let (Some(a), Some(m)) = (anim, models.get(look.model)) {
            if let (Some(rig), Some(l)) = (m.rig.as_ref(), a.life.as_mut()) {
                l.act = match &c.state {
                    State::Sit { act, .. } => *act,
                    State::Go { path, leg, .. } if path.get(*leg).is_some_and(|l| l.way == Way::Drink) => Act::Drink,
                    State::Go { path, leg, .. } if path.get(*leg).is_some_and(|l| matches!(l.way, Way::Cling | Way::Under)) => Act::Look,
                    _ => Act::Walk,
                };
                let none = |_: f32, _: f32| None;
                let inp = Input {
                    dt,
                    speed,
                    moving,
                    alarm: alarmed && moving,
                    on_ground: false,
                    pos: look.pos,
                    yaw: look.yaw,
                    player,
                    wary: sp.beh.wary,
                    ground: &none,
                    water: None,
                    hide: false,
                    pivot: m.pivot,
                    scale: morph.map_or(1.0, |m| m.scale),
                    lift: look.lift,
                    feet: None,
                };
                l.step(rig, m.voxel, &inp);
                l.tilt = c.tilt;
                a.prev = std::mem::take(&mut a.pose);
                a.pose = l.compose(rig, m.voxel);
                if let Some(s) = show {
                    let voxel = m.voxel * morph.map_or(1.0, |m| m.scale);
                    let before = a.pose.clone();
                    super::display::apply(rig, &mut a.pose, &s.out.pose, voxel);
                    super::display::keep_up(rig, &before, &mut a.pose, &s.out.pose, voxel);
                }
                if a.prev.bones.len() != a.pose.bones.len() {
                    a.prev = a.pose.clone();
                }
            }
        }

        if log {
            c.log -= dt;
            if c.log <= 0.0 {
                c.log = lur_base::knob::VG_CANOPY_EVERY.or(10.0);
                let up = look.pos.y - t.height(look.pos.x, look.pos.z).unwrap_or(look.pos.y);
                let (fx, fy, fz) = ((look.pos.x * 4.0).floor() as i32, ((look.pos.y - 0.5) * 4.0).floor() as i32, (look.pos.z * 4.0).floor() as i32);
                let under = (fy - 2..=fy + 1).map(|y| format!("{:?}", t.store.cell(fx, y, fz))).collect::<Vec<_>>().join("/");
                eprintln!(
                    "VG_CANOPY {} troop {:08x}{} at {:.1},{:.1},{:.1} ({:.1} m up, {}{}) {}{}",
                    sp.name,
                    c.troop,
                    if c.lead { " lead" } else { "" },
                    look.pos.x,
                    look.pos.y,
                    look.pos.z,
                    up,
                    under,
                    t.inland_water(look.pos.x, look.pos.z).or_else(|| t.height(look.pos.x, look.pos.z).map(|h| (t.sea, t.sea - h)).filter(|w| w.1 > 0.0)).map_or(String::new(), |(l, d)| format!(", water {l:.1} {d:.1} deep")),
                    c.doing(),
                    if alarmed { ", alarmed" } else { "" }
                );
            }
        }
    }
}

/// Squirrels at play: each one sitting on the ground, awake and unalarmed,
/// now and then (about every `CHASE_EVERY_S`) goes for another of its kind
/// sitting within 8 m, and the two race round and up the nearest trunk
/// (`chase_up`). `VG_CANOPY_CHASE=1` makes it every few seconds.
fn chases(world: &mut hecs::World, species: &[Species], flora: &Flora, t: &Terrain, dt: f32, hour: f32, shelter: f32) {
    let every = if lur_base::knob::VG_CANOPY_CHASE.is_set() { 5.0 } else { CHASE_EVERY_S };
    let mut free: Vec<(hecs::Entity, usize, Vec3, bool)> = Vec::new();
    for (e, c, look, me) in world.query_mut::<(hecs::Entity, &mut Canopy, &Look, &Creature)>() {
        if !c.solo || c.drops || !c.down || c.alarm > 0.0 || !matches!(c.state, State::Sit { act, .. } if act != Act::Look) {
            continue;
        }
        if super::diel::drowsy_now(species[me.species].beh.period(), hour, shelter) >= super::diel::ABOUT {
            continue;
        }
        let starts = c.rng.unit() < dt / every;
        free.push((e, me.species, look.pos, starts));
    }
    let mut taken: Vec<hecs::Entity> = Vec::new();
    for &(a, sa, pa, starts) in &free {
        if !starts || taken.contains(&a) {
            continue;
        }
        let Some(&(b, _, pb, _)) = free
            .iter()
            .filter(|f| f.0 != a && f.1 == sa && !taken.contains(&f.0) && flat(f.2 - pa).length() < 8.0)
            .min_by(|x, y| flat(x.2 - pa).length_squared().total_cmp(&flat(y.2 - pa).length_squared()))
        else {
            continue;
        };
        let Some(tree) = nearest(flora, (pa + pb) * 0.5, 15.0) else { continue };
        // `a` goes for `b`: `b` runs in front.
        let Some((lead, chaser)) = world.get::<&mut Canopy>(a).ok().map(|mut ca| chase_up(t, &tree, pb, pa, &mut ca.rng)) else { continue };
        for (e, path, from) in [(a, chaser, pa), (b, lead, pb)] {
            if let Ok(mut c) = world.get::<&mut Canopy>(e) {
                c.crown = Some(tree);
                c.racing = true;
                c.called = false;
                c.state = State::Go { path, leg: 0, from, s: 0.0 };
            }
        }
        taken.push(a);
        taken.push(b);
    }
}

/// Where it goes when its rest is over: the route, or None to rest again.
#[allow(clippy::too_many_arguments)]
fn decide(c: &mut Canopy, at: Vec3, tr: &Troop, flora: &Flora, t: &Terrain, awake: bool, alarmed: bool, away: Vec3, threat: Vec3, hour: f32) -> Option<Vec<Leg>> {
    let here = c.crown;
    let on_ground = here.is_none_or(|cr| at.y < cr.low() - 1.0);
    if on_ground {
        // A squirrel startled: up the far side of the nearest trunk.
        if alarmed && c.solo {
            if let Some(to) = nearest(flora, at, 30.0) {
                c.crown = Some(to);
                return Some(round_trunk(t, at, &to, threat, &mut c.rng));
            }
            // No tree: off along the ground, away from it.
            let to = at + away * (4.0 + c.rng.unit() * 4.0);
            return forage_spot(t, to, 0.0, 1.5, (c.home, c.range + 8.0), &mut c.rng).map(|p| vec![Leg::go(p, Way::Ground)]);
        }
        // Foraging on: a hop to another spot near its tree (or near a
        // leader that is down), or with no tree (a zoo pen), near home.
        if awake && !alarmed && c.ground > 0.0 {
            let follower = !c.lead && !c.solo;
            let stay = if follower { tr.down.is_some() } else { c.rng.unit() < c.ground.powf(0.3) };
            if stay {
                let keep = here.map_or((c.home, c.range), |cr| (cr.base, 14.0));
                let (centre, lo, hi) = match tr.down.filter(|_| follower) {
                    Some(p) => (p, 0.8, 4.0),
                    None if here.is_none() => (at, 0.5, c.range.min(4.0) * 0.6),
                    None => (at, 1.0, if c.solo { 4.0 } else { 3.0 }),
                };
                if let Some(p) = forage_spot(t, centre, lo, hi, keep, &mut c.rng) {
                    return Some(vec![Leg::go(p, Way::Ground)]);
                }
            }
        }
        // Up: a follower after its leader, else its own tree if near, else
        // the nearest.
        let lead_tree = tr.crown.filter(|_| !c.lead && !c.solo);
        let own = here.filter(|cr| !alarmed && flat(cr.base - at).length() < 30.0);
        let to = lead_tree.or(own).or_else(|| nearest(flora, at, 30.0))?;
        c.crown = Some(to);
        return Some(route(t, at, None, &to, alarmed, alarmed, c.leap, &mut c.rng));
    }
    let cr = here?;
    if c.lead {
        if alarmed {
            // An iguana over water lets go.
            if c.drops {
                if let Some(path) = plunge(t, &cr, away, &mut c.rng) {
                    return Some(path);
                }
            }
            let w = Some(away);
            return Some(match next_crown(flora, &cr, c.home, w, c.leap, &mut c.rng) {
                Some((to, _)) => {
                    c.crown = Some(to);
                    route(t, at, Some(&cr), &to, true, true, c.leap, &mut c.rng)
                }
                // Nowhere to go through the crowns: up to the top of this one.
                None => vec![Leg::go(seat(t, &cr, true, &mut c.rng).0, Way::Limb)],
            });
        }
        if !awake {
            return None;
        }
        // Now and then on a warm afternoon, down to drink.
        if (12.0..17.0).contains(&hour) && c.rng.unit() < 0.06 {
            if let Some(w) = water_near(t, &cr, &mut c.rng) {
                let dir = w - cr.base;
                let foot = cr.bark(cr.base.y, dir);
                let foot = Vec3::new(foot.x, ground(t, foot.x, foot.z, cr.base.y), foot.z);
                let hold = 8.0 + c.rng.unit() * 10.0;
                return Some(vec![
                    Leg::climb(cr.bark(cr.low(), dir), Way::Limb, &cr),
                    Leg::climb(foot, Way::Down, &cr),
                    Leg::go(w, Way::Ground),
                    Leg { to: w, way: Way::Drink, trunk: w, hold },
                    Leg::go(foot, Way::Ground),
                    Leg::climb(cr.bark(cr.low(), dir), Way::Up, &cr),
                    Leg::go(seat(t, &cr, false, &mut c.rng).0, Way::Limb),
                ]);
            }
        }
        // A foraging kind: down to the ground round its foot.
        if c.ground > 0.0 && c.rng.unit() < c.ground.sqrt() {
            if let Some(p) = forage_spot(t, cr.base, 2.0, 7.0, (cr.base, 12.0), &mut c.rng) {
                return Some(climb_down(t, &cr, p));
            }
        }
        // Mostly on to the next crown; sometimes a shift within this one.
        if c.rng.unit() < 0.7 {
            if let Some((to, across)) = next_crown(flora, &cr, c.home, None, c.leap, &mut c.rng) {
                // Across open ground only when it must, and not every time.
                if !across || c.rng.unit() < 0.3 {
                    c.crown = Some(to);
                    return Some(route(t, at, Some(&cr), &to, false, false, c.leap, &mut c.rng));
                }
            }
        }
        return (c.rng.unit() < 0.5).then(|| vec![Leg::go(seat(t, &cr, false, &mut c.rng).0, Way::Limb)]);
    }
    // A follower: down after a leader foraging on the ground.
    if let Some(p) = tr.down.filter(|_| c.ground > 0.0 && awake && !alarmed) {
        if let Some(p) = forage_spot(t, p, 1.0, 4.0, (cr.base, 18.0), &mut c.rng) {
            return Some(climb_down(t, &cr, p));
        }
    }
    // A follower: into the leader's crown, else a shift now and then.
    if let Some(l) = tr.crown.filter(|l| !l.same(&cr) && !tr.lead_on_ground) {
        c.crown = Some(l);
        return Some(route(t, at, Some(&cr), &l, alarmed, alarmed, c.leap, &mut c.rng));
    }
    if alarmed {
        return (c.rng.unit() < 0.5).then(|| vec![Leg::go(seat(t, &cr, true, &mut c.rng).0, Way::Limb)]);
    }
    (awake && c.rng.unit() < 0.3).then(|| vec![Leg::go(seat(t, &cr, false, &mut c.rng).0, Way::Limb)])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn crown(x: f32, z: f32, r: f32) -> Crown {
        Crown { base: Vec3::new(x, 0.0, z), top: 12.0, r, trunk: 0.3 }
    }

    #[test]
    fn gaps_decide_the_way() {
        let a = crown(0.0, 0.0, 3.0);
        assert!(a.gap(&crown(5.0, 0.0, 3.0)) < 0.0, "overlapping crowns touch");
        assert!((a.gap(&crown(8.0, 0.0, 3.0)) - 2.0).abs() < 1e-4);
        let b = a.bark(5.0, Vec3::X);
        assert!(b.x > a.trunk && b.y == 5.0, "on the bark, outside the trunk: {b}");
        assert!(a.low() > 2.0 && a.low() < a.crest());
    }
}
