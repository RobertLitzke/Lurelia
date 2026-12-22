//! Walkers: animals on the ground with a physics body (the `Walk` mover:
//! graze, hop, skulk, wade, still). They wander, notice the player and
//! flee, run from predators and chase prey, hop over small ledges, and steer
//! round trunks, walls, drops and water. Rigged ones choose their own
//! activities (anim/life.rs).

use super::affordance::Affordance;
use super::terrain::{voxel_ground, water_voxel, Terrain};
use super::{Creature, Look, Pathing, Species};
use crate::anim::life::Act;
use crate::anim::Role;
use crate::models::Model;
use crate::physics::{drawn_ground_lift, Body};
use crate::world::live::{Live, LiveChan};
use crate::world::noise::Rng;
use glam::Vec3;

/// How far a plant-eater will walk to reach leaves it can browse, metres.
/// About as far as one can see through a wood, so an animal in a meadow is
/// not pulled across it by a tree on the far side.
const BROWSE_M: f32 = 22.0;
/// How near a browse plant counts as being at it.
const AT_PLANT_M: f32 = 1.4;
/// How often a plant-eater setting off makes for browse rather than
/// wandering. Not every time: a meadow should not drain into its hedges.
const BROWSE_CHANCE: f32 = 0.55;

/// How far a burrower wanders from its hole, metres.
const BURROW_LEASH_M: f32 = 7.0;

/// How often a climber setting off heads for the steepest rock near it
/// rather than where its activity table pointed it.
const CLIFFWARD: f32 = 0.7;

/// How near the water's edge a drinker stops, metres.
const DRINK_AT: f32 = 2.5;
/// How much of what an animal plans to do becomes a rest instead when it is
/// at its drowsiest (creatures/diel.rs). Not all of it: something is always
/// stirring. Drowsiness is squared on the way in, so a deer half asleep at
/// midday beds down now and then rather than half the time.
const BEDS_DOWN: f32 = 0.85;
/// A member of a bedded herd (roam.rs, `Sleep::Bedded`) lies down this often
/// when it next chooses, and stays down this long, seconds: a long sleep with
/// the odd stretch, against a lone animal's short naps.
const BEDDED_LIES: f32 = 0.9;
const BEDDED_S: [f32; 2] = [240.0, 720.0];
/// By daylight (between first and last light) every chance of lying down
/// above is scaled by this, so animals sleep a fifth less in the day than
/// their hours alone would have them. Night sleep is untouched.
const DAY_SLEEP: f32 = 0.8;
/// How much a fully wary herd's flee distance grows (roam.rs): 1.8 times at
/// wariness 1, 0.76 times at its least, -0.3.
const WARY_REACH: f32 = 0.8;
/// With LUR_LIVE_SENSES: how much further out a prey animal minds things
/// where the live grid holds noise and scent, at full.
const LIVE_WARY: f32 = 0.6;
/// How far out a hungry hunter smells carrion, read on the live grid in
/// eight directions at each of these distances, metres.
const SMELL_RINGS_M: [f32; 3] = [24.0, 48.0, 72.0];
/// The least carrion it follows.
const SMELL_LEAST: f32 = 0.1;
/// A browser keeps this far from a kill, metres, where the carrion is at
/// least `SKIRT_LEAST`.
const SKIRT_M: f32 = 16.0;
const SKIRT_LEAST: f32 = 0.3;

/// Where a member of a herd or pack is in its night (roam.rs sets it each
/// think): going to bed, it does not lie down on the way; bedded, it lies
/// long; free, it naps by its own drowsiness as any animal does.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Sleep {
    #[default]
    Free,
    Going,
    Bedded,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood {
    Idle,
    Walk,
    Flee,
    Chase,
    /// Carrying a kill off, at a walk (creatures/carry.rs).
    Feed,
    /// Standing over a carcass with its head down, eating
    /// (creatures/carcass.rs).
    Eat,
    /// Going to its place in a hunt, or round a kill, at its part's pace
    /// (pack.rs).
    Stalk,
    /// Standing, turned toward something: a stalker in its place, or a big
    /// animal at bay.
    Watch,
}

impl Mood {
    pub fn name(self) -> &'static str {
        match self {
            Mood::Idle => "idle",
            Mood::Walk => "walk",
            Mood::Flee => "flee",
            Mood::Chase => "chase",
            Mood::Feed => "carry",
            Mood::Eat => "eat",
            Mood::Stalk => "stalk",
            Mood::Watch => "watch",
        }
    }

    /// Doing something its herd's steering has no say in (herd.rs).
    pub fn busy(self) -> bool {
        !matches!(self, Mood::Idle | Mood::Walk)
    }
}

pub struct Critter {
    pub mood: Mood,
    pub heading: f32,
    pub timer: f32,
    pub rng: Rng,
    /// Which way it last stepped round an obstacle (+1 left, -1 right), so it
    /// keeps following a wall instead of dithering at it.
    pub side: f32,
    /// Running because the herd ran (herd.rs), not from anything it sensed
    /// itself. Such a flee does not set the rest of the herd off again, or
    /// a herd's overlapping 1.4 s flees keep it running with nothing after it.
    pub herded: bool,
    /// Its herd's night (roam.rs).
    pub sleep: Sleep,
    /// Its herd's wariness (roam.rs, -0.3 to 1): how much further off it
    /// runs from people (`WARY_REACH`).
    pub wary: f32,
    /// Alarm at the player, built up at `startle::pressure` per second and
    /// spent when it bolts (creatures/startle.rs).
    pub alarm: f32,
    /// Metres walked since its last footfall was reported (creatures/sign.rs),
    /// and which foot that was.
    pub walked: f32,
    pub left: bool,
    /// Whether it stood on the generator's ground, past full detail, when
    /// it was last stepped (terrain.rs `far_ground`).
    pub far: bool,
    /// A way round something that it holds to: the heading, and seconds
    /// left before it looks again at the way it wants to go (`steer_round`).
    pub detour: Option<(f32, f32)>,
    /// Over about the last second: metres it meant to go and metres it
    /// went, each decaying, so `went / meant` is its progress (`unstick`).
    pub meant: f32,
    pub went: f32,
    /// Times it has been stuck since it last made progress. The second
    /// time it gives up what it was doing.
    pub trips: u8,
    /// How fast it is turning, radians a second, eased so a turn starts
    /// and ends gently rather than snapping (`face`).
    pub turn_v: f32,
    /// For the spin count (`Pathing::spins`).
    pub spin: Spin,
    /// How much of its body is in brush (`physics::brush`), last step.
    pub brush: f32,
    /// Seconds left in which it may scramble up a ledge as tall as
    /// `SCRAMBLE_M`: out of a hole it is stuck in (`unstick`).
    pub scramble: f32,
    /// Added to the drawn height while the body eases through a step up
    /// or down, metres, decaying to nothing (`STEP_EASE_S`).
    pub step_off: f32,
    /// The drawn ground's slope under it (physics::drawn_ground_lift), eased.
    pub ground_lift: f32,
    /// How fast it goes to its place in `Mood::Stalk`, 0 its walk to 1 its run.
    pub pace: f32,
    /// Its pack has it staying where it is (pack.rs `Job::Loiter`): the herd
    /// doesn't draw it in or send it on.
    pub held: bool,
}

/// Turning and ground covered since `from` was taken, for the spin count.
#[derive(Clone, Copy, Default)]
pub struct Spin {
    pub turned: f32,
    pub from: Vec3,
    pub t: f32,
}

/// A facing that swings faster than this, radians a second, is a snap.
pub const SNAP_RAD_S: f32 = 12.0;
/// A spin: this much turning inside `SPIN_S` seconds...
const SPIN_RAD: f32 = 1.5 * std::f32::consts::PI;
const SPIN_S: f32 = 2.0;
/// ...while getting less than this far, or its own length if longer.
const SPIN_M: f32 = 1.0;

/// A short flight from one spot to another: up, across, down.
#[derive(Clone, Copy, Debug)]
pub struct Air {
    pub from: Vec3,
    /// What its path bends toward on the way: it sets off the way it was
    /// bolting and banks round to the spot.
    pub via: Vec3,
    pub to: Vec3,
    /// How far through it is, 0 to 1, and how long it all takes, seconds.
    pub t: f32,
    pub dur: f32,
    pub height: f32,
}

/// The shares of a flight spent getting up to speed and slowing down to land.
const TAKEOFF: f32 = 0.2;
const LANDING: f32 = 0.35;

impl Air {
    /// How far along its path it is, 0 to 1: up to speed, across at one
    /// speed, and slowing to land.
    fn along(&self) -> f32 {
        let (t, v) = (self.t.clamp(0.0, 1.0), 1.0 / (1.0 - 0.5 * (TAKEOFF + LANDING)));
        if t < TAKEOFF {
            0.5 * v * t * t / TAKEOFF
        } else if t < 1.0 - LANDING {
            v * (t - 0.5 * TAKEOFF)
        } else {
            1.0 - 0.5 * v * (1.0 - t) * (1.0 - t) / LANDING
        }
    }

    /// Where it is over the ground, and which way it is going.
    fn over(&self) -> (Vec3, Vec3) {
        let s = self.along();
        let (a, b) = (self.from.lerp(self.via, s), self.via.lerp(self.to, s));
        (a.lerp(b, s), b - a)
    }
}

impl Critter {
    pub fn new(heading: f32, timer: f32, rng: u32, side: f32) -> Self {
        Critter {
            mood: Mood::Idle,
            heading,
            timer,
            rng: Rng::walker(rng),
            side,
            herded: false,
            sleep: Sleep::Free,
            wary: 0.0,
            alarm: 0.0,
            walked: 0.0,
            left: false,
            far: false,
            detour: None,
            meant: 0.0,
            went: 0.0,
            trips: 0,
            turn_v: 0.0,
            spin: Spin::default(),
            brush: 0.0,
            scramble: 0.0,
            step_off: 0.0,
            ground_lift: 0.0,
            pace: 0.0,
            held: false,
        }
    }
}

// What only some walkers do is kept off `Critter`, in a component of its
// own that `kit` gives at spawn to the animals that do it. A walker
// without one behaves as if the fields were at rest: not in the air, not
// hungry for a kill, no hole.

/// A burrower's hole (library verb `burrows`).
#[derive(Default)]
pub struct Burrow {
    /// Its own hole: where it was put down beside one, or else where it
    /// was when first stepped.
    pub home: Option<Vec3>,
    /// Seconds it has left underground; 0 while it is up.
    pub under: f32,
}

pub use super::carry::Hunter;

/// A walker that dives into the sea (a seal, a sea turtle).
#[derive(Default)]
pub struct Seagoer {
    /// A basking sea turtle on its way back to the sea, to swim off.
    pub seaward: bool,
}

/// A walker that can fly (a heron).
#[derive(Default)]
pub struct Flusher {
    /// In the air on a short flight.
    pub air: Option<Air>,
}

/// A `back_float` swimmer (an otter).
#[derive(Default)]
pub struct Floater {
    /// Idling afloat: how far over on its back it lies, 0 to 1.
    pub back: f32,
}

/// Give walker `e` of species `sp` the components for what it does. Every
/// place that spawns a `Critter` with a species calls this, so that the
/// step can take a missing component to mean the animal never does that.
/// `hole` is the burrow it was put down beside, if any.
pub fn kit(world: &mut hecs::World, e: hecs::Entity, sp: &Species, hole: Option<Vec3>) {
    let verb = sp.verb();
    if verb.burrows() {
        let _ = world.insert_one(e, Burrow { home: hole, under: 0.0 });
    }
    if !sp.hunts.is_empty() {
        let _ = world.insert_one(e, Hunter::default());
    }
    if verb.dives() {
        let _ = world.insert_one(e, Seagoer::default());
    }
    if sp.beh.fly_height > 0.0 {
        let _ = world.insert_one(e, Flusher::default());
    }
    if sp.beh.back_float {
        let _ = world.insert_one(e, Floater::default());
    }
}

/// Whether a walker is in the air on a short flight.
pub fn flying(f: Option<&Flusher>) -> bool {
    f.is_some_and(|f| f.air.is_some())
}

/// One walker's own components for the step, those it has.
pub struct Own<'a> {
    pub burrow: Option<&'a mut Burrow>,
    pub hunter: Option<&'a mut Hunter>,
    pub seagoer: Option<&'a mut Seagoer>,
    pub flusher: Option<&'a mut Flusher>,
    pub floater: Option<&'a mut Floater>,
}

impl Own<'_> {
    fn flying(&self) -> bool {
        flying(self.flusher.as_deref())
    }

    fn set_air(&mut self, a: Option<Air>) {
        if let Some(f) = self.flusher.as_deref_mut() {
            f.air = a;
        }
    }

    fn fed(&self) -> f32 {
        self.hunter.as_ref().map_or(0.0, |h| h.fed)
    }

    fn set_fed(&mut self, s: f32) {
        if let Some(h) = self.hunter.as_deref_mut() {
            h.fed = s;
        }
    }

    fn meal(&self) -> Option<hecs::Entity> {
        self.hunter.as_ref().and_then(|h| h.meal)
    }

    fn set_meal(&mut self, m: Option<hecs::Entity>) {
        if let Some(h) = self.hunter.as_deref_mut() {
            h.meal = m;
        }
    }

    fn seaward(&self) -> bool {
        self.seagoer.as_ref().is_some_and(|s| s.seaward)
    }

    fn set_seaward(&mut self, on: bool) {
        if let Some(s) = self.seagoer.as_deref_mut() {
            s.seaward = on;
        }
    }
}

/// How fast a walker small enough not to have turning inertia swings round
/// to its heading: a share of the way each second, which reads as instant.
const FREE_TURN: f32 = 8.0;
/// The height at which turning starts to take time, metres.
const TURN_FROM_M: f32 = 1.5;
/// The slowest a big walker goes while turning hard: it creeps forward
/// round the arc instead of standing to spin.
const TURN_CRAWL: f32 = 0.2;
/// The same for a small walker, which pivots on a sharp turn.
const SMALL_CRAWL: f32 = 0.25;
/// How fast a small walker turns at a walk, radians a second; bolting or
/// chasing it turns at `FREE_TURN`.
const SMALL_TURN: f32 = 6.0;
/// How much brush slows a walker that is all in it (`physics::brush`).
const BRUSH_SLOW: f32 = 0.45;
/// The deepest hole a stuck walker scrambles out of, metres (`unstick`).
const SCRAMBLE_M: f32 = 1.05;
/// How quickly the drawn body catches up with a step up or down, seconds
/// (`Critter::step_off`).
const STEP_EASE_S: f32 = 0.07;

/// How fast a walker `height` metres tall can turn, radians a second, or
/// `FREE_TURN` for one that turns at once. Falls off a little faster than
/// height: a 3 m elephant or triceratops turns about 1.6 rad/s at a walk, a
/// 6 m brachiosaur 0.6. Bolting, it throws itself round half again as hard.
fn turn_rate(height: f32, mood: Mood) -> f32 {
    if height <= TURN_FROM_M {
        return FREE_TURN;
    }
    let base = 4.5 * (TURN_FROM_M / height).powf(1.5);
    let urge = match mood {
        Mood::Flee | Mood::Chase => 1.6,
        Mood::Watch => 1.2,
        _ => 1.0,
    };
    (base * urge).clamp(0.4, FREE_TURN - 0.01)
}

/// Footfalls are only reported this close to the player: further out nobody
/// will find them before they wear away, and the walkers out there are few.
pub const MARKS_M: f32 = 90.0;

/// How far off a hunter notices what it eats: 14 m for a fox or a raptor,
/// further for a big animal whose head is high off the ground (a
/// tyrannosaur sees a hadrosaur 30 m off).
pub(super) fn hunt_sight(height: f32) -> f32 {
    (height * 8.0).max(14.0)
}

/// What a probe found along a way a walker might take (`way`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Way {
    /// Something it cannot pass: a trunk, a wall, a ledge taller than its
    /// step, a drop, deep water.
    Blocked,
    /// Brush in the way, which gives way to it (`physics::hits_firm`) but
    /// slows it: it goes round if there is a way round close by.
    Brush,
    Clear,
}

/// How much worse a way through brush scores than a clear one (`steer_round`).
const BRUSH_COST: f32 = 0.35;
/// How much worse a gap only its body's width fits through scores.
const SQUEEZE_COST: f32 = 0.25;

/// How near a bigger predator comes before a smaller one leaves it the kill,
/// metres past its own height, and how long before it is back, seconds.
const RIVAL_M: f32 = 4.0;
const DRIVEN_OFF_S: f32 = 40.0;

/// The tallest ledge a walker `height` metres tall steps up without a
/// thought, metres: half a metre for a deer or smaller, up to 0.9 for an
/// elephant. Anything taller is a wall to its steering.
pub fn step_of(height: f32) -> f32 {
    (height * 0.25).clamp(0.5, 0.9)
}

/// Can a body this size walk `dist` metres along `dir` from feet at `pos`:
/// nothing taller than `step` in the way (trunks, walls, cliffs, low
/// branches at head height), no drop deeper than 1.6 m, no river deeper
/// than `max_depth`? Brush counts against it but does not stop it, and the
/// ground under a bush is the ground, not the top of the bush.
///
/// A climber (`climbs` above 0, library `climbs`) takes rock as steep as
/// that up or down: see `climbable`.
#[allow(clippy::too_many_arguments)]
fn way(terrain: &Terrain, pos: Vec3, dir: Vec3, dist: f32, half_w: f32, height: f32, step: f32, sea: f32, max_depth: f32, climbs: f32) -> Way {
    if climbs > 0.0 {
        return if climbable(terrain, pos, dir, dist, half_w, height, sea, max_depth, climbs) { Way::Clear } else { Way::Blocked };
    }
    let store = terrain.store;
    let mut y = pos.y;
    let mut brush = false;
    let n = (dist / 0.4).ceil().max(1.0) as i32;
    for k in 1..=n {
        let p = pos + dir * (dist * k as f32 / n as f32);
        let at = Vec3::new(p.x, y + step, p.z);
        if crate::physics::hits_firm(store, at, half_w, height) {
            return Way::Blocked;
        }
        brush = brush || crate::physics::hits(store, at, half_w, height);
        let Some((gy, m)) = firm_ground(store, p.x, p.z, y + step) else {
            return Way::Blocked;
        };
        if gy < sea + 0.2 || gy < y - 1.6 || water_voxel(m) {
            return Way::Blocked;
        }
        if terrain.inland_water(p.x, p.z).is_some_and(|w| w.1 > max_depth) {
            return Way::Blocked;
        }
        y = gy;
    }
    if brush {
        Way::Brush
    } else {
        Way::Clear
    }
}

/// The ground under (x, z) below `from_y`, through any leaves or brush on
/// it: what a walker's feet come down on (`physics::hits_firm`).
pub fn firm_ground(store: &crate::world::store::Store, x: f32, z: f32, from_y: f32) -> Option<(f32, crate::world::material::Mat)> {
    let mut from = from_y;
    for _ in 0..24 {
        let (gy, m) = voxel_ground(store, x, z, from)?;
        if !soft(m) {
            return Some((gy, m));
        }
        from = gy - 0.3;
    }
    None
}

/// Brush and leaves, which a walker's body passes through.
fn soft(m: crate::world::material::Mat) -> bool {
    crate::world::matlib::has(m, crate::world::matlib::flag::FOLIAGE) || crate::mesh::sprites::leafy(m)
}

/// The rise or drop a climber takes in one horizontal `run` of ground,
/// metres: its `climbs` slope, and never less than an ordinary step.
fn climb_rise(climbs: f32, run: f32) -> f32 {
    (climbs * run).max(0.5)
}

/// A climber's collision half-width: on a face its hooves are on a ledge
/// a hand wide, and a box as wide as its body would meet the rock above
/// it on every step.
pub(crate) fn climb_half_w(half_w: f32) -> f32 {
    (half_w * 0.45).min(0.15)
}

/// How far past its box an end of the body has to reach before `ends_hit`
/// tests it, metres: a deer's snout and rump stay within this, a
/// triceratops's head and a sauropod's neck and tail don't.
const LONG_M: f32 = 0.5;

/// Past this and 15 m more per metre of its height, an animal's feet come
/// down on the voxel under them rather than the drawn slope over it, which
/// costs several times as much to find.
const FEET_M: f32 = 25.0;

/// The rise in the ground an end may meet, per metre out from the feet: a
/// long body standing on a slope of about 20 degrees has its head that much
/// higher than its feet without being in the hill.
const END_SLOPE: f32 = 0.35;

/// How far past the box at its feet a body's snout reaches, metres, when it
/// is long enough for `ends_hit` to test; 0 for a short one.
fn snout_past(sh: &super::crowd::Shape, feet: Vec3, half_w: f32) -> f32 {
    let out = (sh.a - glam::Vec2::new(feet.x, feet.z)).length() + sh.r - half_w;
    if out > LONG_M {
        out
    } else {
        0.0
    }
}

/// Whether a long body's ends are in a trunk, a wall or a cliff. The box at
/// its feet (`Body`) keeps its middle out of the world, but a triceratops's
/// head and a sauropod's neck and tail reach metres past it
/// (`crowd::Shape`). Each end of the spine more than `LONG_M` past the box
/// is tested in a narrower box (a tail may brush a trunk; foliage gives
/// way, `physics::hits_hard`), from above the
/// ground it may stand on there to the top of the body. That floor rises
/// `END_SLOPE` a metre out from the feet, so a body on a slope is not in
/// its own hill and a long neck reaches over a low wall.
pub(crate) fn ends_hit(store: &crate::world::store::Store, sh: &super::crowd::Shape, feet: Vec3, half_w: f32) -> bool {
    let at = glam::Vec2::new(feet.x, feet.z);
    [sh.a, sh.b].into_iter().any(|e| {
        let out = (e - at).length();
        if out + sh.r - half_w <= LONG_M {
            return false;
        }
        let lift = 0.5 + END_SLOPE * out;
        let band = sh.y1 - sh.y0 - lift;
        band > 0.3 && crate::physics::hits_hard(store, Vec3::new(e.x, sh.y0 + lift, e.y), sh.r * 0.7, band)
    })
}

/// `walkable` for a climber: the ground along the line may rise or fall
/// by its `climbs` slope from one sample to the next, with room for a
/// narrow body (`climb_half_w`) on each ledge. A sheer wall steeper than
/// that, an overhang, foliage and deep water still turn it.
#[allow(clippy::too_many_arguments)]
fn climbable(terrain: &Terrain, pos: Vec3, dir: Vec3, dist: f32, half_w: f32, height: f32, sea: f32, max_depth: f32, climbs: f32) -> bool {
    let store = terrain.store;
    let mut y = pos.y;
    let n = (dist / 0.25).ceil().max(1.0) as i32;
    let run = dist / n as f32;
    let rise = climb_rise(climbs, run.max(0.25));
    let hw = climb_half_w(half_w);
    for k in 1..=n {
        let p = pos + dir * (run * k as f32);
        // Searched from the top of the steepest step it could take; ground
        // found above that is the wall itself.
        let Some((gy, m)) = voxel_ground(store, p.x, p.z, y + rise + 0.3) else {
            return false;
        };
        if gy > y + rise || gy < y - rise.max(1.6) || gy < sea + 0.2 || crate::mesh::sprites::leafy(m) || water_voxel(m) {
            return false;
        }
        // The box rests on the highest column under it, which on a face is
        // the next one up: stand it at the lowest height in reach that is
        // clear, as `move_body` steps it up.
        let mut stand = None;
        let mut h = gy + 0.02;
        while h <= y + rise + 0.02 {
            if !crate::physics::hits(store, Vec3::new(p.x, h, p.z), hw, height) {
                stand = Some(h);
                break;
            }
            h += 0.25;
        }
        let Some(h) = stand else {
            return false;
        };
        if terrain.inland_water(p.x, p.z).is_some_and(|w| w.1 > max_depth) {
            return false;
        }
        y = h;
    }
    true
}

/// How steep the bare ground is at (x, z), as rise over run across 2 m:
/// the generator's height, so it reads a cliff the same loaded or not.
fn steepness(terrain: &Terrain, x: f32, z: f32) -> f32 {
    let h = |dx: f32, dz: f32| terrain.height(x + dx, z + dz);
    match (h(1.0, 0.0), h(-1.0, 0.0), h(0.0, 1.0), h(0.0, -1.0)) {
        (Some(e), Some(w), Some(n), Some(s)) => ((e - w).powi(2) + (n - s).powi(2)).sqrt() * 0.5,
        _ => 0.0,
    }
}

/// A climber setting off: the heading, of eight `reach` metres out, that
/// ends on the steepest rock it can stand on (its `climbs` slope at most),
/// with a little chance in it so a herd does not all pick the same line.
/// None where nothing near is steeper than a hillside.
fn cliffward(terrain: &Terrain, from: Vec3, reach: f32, climbs: f32, rng: &mut Rng) -> Option<f32> {
    let mut best: Option<(f32, f32)> = None;
    let turn = rng.unit() * std::f32::consts::TAU;
    for k in 0..8 {
        let a = turn + k as f32 * std::f32::consts::TAU / 8.0;
        let q = from + Vec3::new(a.sin(), 0.0, a.cos()) * reach;
        let s = steepness(terrain, q.x, q.z);
        if s > climbs * 1.2 {
            continue;
        }
        let score = s + rng.unit() * 0.4;
        if s > 0.8 && best.is_none_or(|b| score > b.0) {
            best = Some((score, a));
        }
    }
    best.map(|b| b.1)
}

/// `walkable` for a large animal out past full detail, on the generator's
/// ground (terrain.rs `far_ground`): no climb or drop of more than 1.6 m a
/// sample, nothing under the water line or in a river deeper than
/// `max_depth`, and no tree trunk within `half_w` of the line. Voxels that
/// are loaded along the way are read as voxels.
#[allow(clippy::too_many_arguments)]
fn far_walkable(terrain: &Terrain, plants: &super::plants::Flora, pos: Vec3, dir: Vec3, dist: f32, half_w: f32, sea: f32, max_depth: f32, climbs: f32) -> bool {
    let most = if climbs > 0.0 { climb_rise(climbs, 1.0).max(1.6) } else { 1.6 };
    let store = terrain.store;
    let mut y = pos.y;
    let n = (dist / 1.0).ceil().max(1.0) as i32;
    for k in 1..=n {
        let p = pos + dir * (dist * k as f32 / n as f32);
        if !terrain.inside(p.x, p.z, 8.0) {
            return false;
        }
        let gy = match super::terrain::far_ground(store, p.x, p.z) {
            Some(g) => g,
            None => match voxel_ground(store, p.x, p.z, y + 2.0) {
                Some((g, m)) if !crate::mesh::sprites::leafy(m) && !water_voxel(m) => g,
                _ => return false,
            },
        };
        if gy < sea + 0.2 || (gy - y).abs() > most {
            return false;
        }
        if terrain.inland_water(p.x, p.z).is_some_and(|w| w.1 > max_depth) {
            return false;
        }
        if plants.near(p.x, p.z, half_w + 1.5, None).any(|t| t.trunk > super::trample::TRUNK_M && Vec3::new(t.pos.x - p.x, 0.0, t.pos.z - p.z).length() < half_w + t.trunk + 0.3) {
            return false;
        }
        y = gy;
    }
    true
}

/// What a walker needs to be given its activity scheduler.
struct Waiting {
    e: hecs::Entity,
    model: usize,
    seed: u32,
    species: Option<usize>,
    habits: crate::anim::life::Habits,
    supple: f32,
    side: f32,
}

/// Give each rigged walker without one its activity scheduler.
pub fn attach_life(world: &mut hecs::World, species: &[Species], models: &[Model]) {
    let unanimated: Vec<Waiting> = world
        .query::<(hecs::Entity, &Critter, &Look, Option<&Creature>, Option<&crate::anim::Anim>, Option<&crate::variety::Morph>)>()
        .iter()
        .filter(|(_, _, l, _, a, _)| a.is_none() && models[l.model].rig.is_some())
        .map(|(e, c, l, cr, _, m)| Waiting {
            e,
            model: l.model,
            seed: c.rng.state,
            species: cr.map(|c| c.species),
            habits: m.map_or([1.0; crate::anim::life::ACTS.len()], |m| m.habits),
            supple: m.map_or(1.0, |m| m.supple),
            side: c.side,
        })
        .collect();
    for Waiting {
        e,
        model,
        seed,
        species: s,
        habits,
        supple,
        side,
    } in unanimated
    {
        let rig = models[model].rig.as_ref().unwrap();
        let routine = s.map_or(super::locomotion::VERBS[0].routine, |s| species[s].verb().routine);
        let mut anim = crate::anim::Anim::alive(rig, rig.table(routine), seed);
        if let Some(l) = anim.life.as_mut() {
            l.habits = habits;
            l.supple = supple;
            l.on_side = s.is_some_and(|s| species[s].beh.sleeps_on_side);
            l.climbs = s.is_some_and(|s| species[s].beh.climbs > 0.0);
            l.side = side;
        }
        let _ = world.insert_one(e, anim);
    }
}

/// Step every walker: each one reads the world (`sense`), chooses what to
/// do (`decide`) and moves its body (`locomote`), in that order.
pub fn update(cx: &mut super::movers::StepCtx) {
    let (near, live, species, plants, terrain, threat, models, sky) = (cx.near, cx.live, cx.species, cx.flora, cx.terrain, cx.threat, cx.models, cx.sky);
    let (dt, slopes, hour, now) = (cx.dt, cx.slopes, cx.hour, cx.now);
    let (world, stats, cues, steps, crush) = (&mut *cx.world, &mut *cx.stats, &mut *cx.cues, &mut *cx.steps, &mut *cx.crush);
    let player = threat.pos;
    let sea = terrain.sea;
    let step = Step {
        terrain,
        live,
        plants,
        threat,
        models,
        species,
        hour,
        sky,
        thirst: thirst(hour),
        day: daytime(hour),
        dt,
        slopes,
    };
    // Scratch space for what a query of `near` finds (creatures/near.rs).
    let mut found: Vec<u32> = Vec::new();
    let mut dived: Vec<(hecs::Entity, Vec3, usize)> = Vec::new();
    // Prey caught this step: (hunter, caught).
    let mut kills: Vec<(hecs::Entity, hecs::Entity)> = Vec::new();
    // Bites given to big prey this step (pack.rs): (hunter, prey).
    let mut bitten: Vec<(hecs::Entity, hecs::Entity)> = Vec::new();
    // Mouthfuls taken this step: (carcass, eater's position, a roll for a tug).
    let mut bites: Vec<(hecs::Entity, Vec3, f32)> = Vec::new();
    for (ent, crit, body, look, mut anim, morph, me, age, show, mut kept, mut insp, (burrow, hunter, seagoer, flusher, floater, harried)) in world.query_mut::<(
        hecs::Entity,
        &mut Critter,
        &mut Body,
        &mut Look,
        Option<&mut crate::anim::Anim>,
        Option<&crate::variety::Morph>,
        Option<&Creature>,
        Option<&super::age::Age>,
        Option<&super::display::Show>,
        Option<&mut super::zoo::Kept>,
        Option<&mut super::inspect::Inspect>,
        (Option<&mut Burrow>, Option<&mut Hunter>, Option<&mut Seagoer>, Option<&mut Flusher>, Option<&mut Floater>, Option<&super::pack::Harried>),
    )>() {
        let mut own = Own { burrow, hunter, seagoer, flusher, floater };
        // The pinned animal (game/eco.rs): log what last step decided.
        if let Some(i) = insp.as_deref_mut() {
            let act = anim.as_deref().and_then(|a| a.life.as_deref()).map(|l| l.act);
            let mood = crit.mood;
            i.settle(now, (mood as u8, act.map(|a| a as u8)), || match act {
                Some(a) => format!("{}: {}", mood.name(), a.name()),
                None => mood.name().to_string(),
            });
            i.probes.clear();
            i.target = None;
        }
        let sp = me.map(|c| &species[c.species]);
        let t0 = lur_base::trace::start();
        footfall(crit, own.flying(), body, look, sp, morph, player, steps);
        look.begin_step();
        look.prev_lift = look.lift;
        look.flash = (look.flash - dt * 3.0).max(0.0);

        // The two states below are the body's alone, and both decide and
        // move in one piece that cannot be pulled apart without changing
        // what the animals do: neither goes through `decide`, and a planner
        // that replaces `decide` leaves them as they are.
        //
        // In the air on a short flight (a heron): it rides its arc down and
        // senses nothing until it lands.
        if let Some(f) = own.flusher.as_deref_mut().filter(|f| f.air.is_some()) {
            fly_on(f, crit, body, look, anim, models, terrain, dt, stats);
            continue;
        }
        // Springing at its prey (pounce.rs): likewise until it is down.
        if let Some(h) = own.hunter.as_deref_mut() {
            h.rest = (h.rest - dt).max(0.0);
            if let (Some(mut s), Some(sp)) = (h.spring, sp) {
                let (quarry, big) = (s.at, s.big);
                let fast = sp.beh.flee_speed * morph.map_or(1.0, |m| m.speed);
                let scale = morph.map_or(1.0, |m| m.scale);
                let r = super::pounce::spring_on(&mut s, crit, body, look, anim.as_deref_mut(), models, species, near, &mut found, fast, scale, terrain, player, dt);
                h.spring = (!r.over).then_some(s);
                h.fed = (h.fed - dt).max(0.0);
                if r.hit && big {
                    bitten.push((ent, quarry));
                } else if r.hit {
                    // It has it: the rest is as any catch (`hunt_and_feed`).
                    kills.push((ent, quarry));
                    h.spring = None;
                    h.meal = Some(quarry);
                    h.fed = super::carry::CARRY_S;
                    crit.mood = Mood::Feed;
                    crit.timer = super::carry::CARRY_S + 1.0;
                }
                if r.over {
                    h.rest = crate::util::lerp_range(if big { super::pounce::BITE_REST_S } else { super::pounce::REST_S }, crit.rng.unit());
                }
                stats.springs += h.spring.is_none() as u32;
                continue;
            }
        }
        let mut p = sense(&step, near, &mut found, ent, crit, &own, body, look, anim.as_deref(), sp, morph, age, show, kept.as_deref(), insp.is_some());
        if let Some(h) = harried {
            // Hurt, it is slower; at bay, it stands.
            p.fast *= 1.0 - LAMED * h.wounds.min(1.0);
            p.bay = h.bay;
        }
        stats.hiding_steps += p.hiding as u32;
        // Burrowers: down the hole, it stays there while the danger is near,
        // then comes up again at the mouth and looks about.
        if let Some(b) = own.burrow.as_deref_mut().filter(|_| p.burrows) {
            let was_down = b.under > 0.0;
            if down_the_hole(b, crit, body, look, terrain, p.dist < p.wary * 1.3 || p.hunter.is_some(), dt) {
                continue;
            }
            // Up this step: what it read from the bottom of the hole is
            // read again from the mouth, calm as it now is.
            if was_down {
                p = sense(&step, near, &mut found, ent, crit, &own, body, look, anim.as_deref(), sp, morph, age, show, kept.as_deref(), insp.is_some());
            }
        }

        let t1 = t0.elapsed();
        let life = anim.as_deref_mut().and_then(|a| a.life.as_deref_mut());
        let intent = decide(&p, crit, &mut own, life, kept.as_deref_mut(), insp.as_deref_mut(), dt, stats);
        if let Some(caught) = intent.caught {
            kills.push((ent, caught));
        }
        if let Some(prey) = intent.struck {
            bitten.push((ent, prey));
        }
        if let Some((meal, roll)) = intent.bite {
            bites.push((meal, look.pos, roll));
        }
        let t2 = t0.elapsed();
        locomote(&step, intent, &p, ent, crit, &mut own, body, look, anim, morph, me, kept.as_deref(), insp.as_deref_mut(), stats, crush, &mut dived);
        // One animal this slow is a hitch of its own: say which (VOXEL_TRACE).
        let t3 = t0.elapsed();
        if t3.as_micros() > 1500 && lur_base::knob::VOXEL_TRACE.is_set() {
            let ms = |d: std::time::Duration| d.as_secs_f32() * 1000.0;
            eprintln!(
                "slow walker {}: sense {:.1} decide {:.1} move {:.1} ms, {} at {:.0},{:.0}",
                sp.map_or("?", |s| s.name.as_str()),
                ms(t1),
                ms(t2 - t1),
                ms(t3 - t2),
                crit.mood.name(),
                look.pos.x,
                look.pos.z
            );
        }
    }
    super::carry::take(world, species, models, &kills, now);
    super::pack::bitten(world, species, models, &bitten, now);
    for (m, eater, roll) in bites {
        super::carcass::bite(world, models, m, eater, dt, now, roll);
    }
    for (e, at, s) in dived {
        let _ = world.despawn(e);
        super::swim::splash_at(cues, at, 0.7);
        // It swims on as its species' water form (its entry's `in_water`), or
        // as itself where it has none.
        let swimmer = species[s].water.unwrap_or(s);
        // It surfaces a few metres out, where the water is a metre deep.
        let out = (0..8)
            .flat_map(|r| (0..8).map(move |k| (r, k)))
            .map(|(r, k)| {
                let a = k as f32 * std::f32::consts::TAU / 8.0;
                at + Vec3::new(a.sin(), 0.0, a.cos()) * (1.0 + r as f32 * 1.5)
            })
            .find(|q| sea - terrain.bed(q.x, q.z) >= 1.0);
        if let Some(q) = out {
            super::swim::spawn_school(world, swimmer, species, models, q, sea - terrain.bed(q.x, q.z), 1, e.id() ^ 0x5ea1);
        }
    }
}

/// What every walker's step shares.
struct Step<'a> {
    terrain: &'a Terrain<'a>,
    /// The live grid (world/live.rs), read with LUR_LIVE_SENSES.
    live: &'a crate::world::live::Live,
    plants: &'a super::plants::Flora,
    threat: &'a super::startle::Threat,
    models: &'a [Model],
    species: &'a [Species],
    hour: f32,
    sky: &'a crate::world::weather::Sky,
    /// How thirsty animals are at this hour (`thirst`).
    thirst: f32,
    /// The sun is up: between first and last light (`daytime`).
    day: bool,
    dt: f32,
    slopes: bool,
}

/// What a walker can make out of the land round it, asked only when a
/// choice turns on it. Most of these questions are about a heading that was
/// drawn a moment before, or draw as they go, so they cannot be gathered
/// ahead of the choice without changing which numbers each animal draws.
/// `decide` reaches the land through this and nothing else.
pub struct Outlook<'a> {
    terrain: &'a Terrain<'a>,
    plants: &'a super::plants::Flora,
}

impl Outlook<'_> {
    /// The sea's level, metres.
    pub fn sea(&self) -> f32 {
        self.terrain.sea
    }

    /// The bare ground's height at (x, z); None off the map.
    pub fn height(&self, x: f32, z: f32) -> Option<f32> {
        self.terrain.height(x, z)
    }

    /// How steep the bare ground is at (x, z) (`steepness`).
    pub fn steepness(&self, x: f32, z: f32) -> f32 {
        steepness(self.terrain, x, z)
    }

    /// How far (x, z) is from the sea's edge.
    pub fn coast(&self, x: f32, z: f32) -> Option<f32> {
        self.terrain.coast(x, z)
    }

    /// How far (x, z) is from the nearest water's edge, river or shore.
    pub fn shore_dist(&self, x: f32, z: f32) -> Option<f32> {
        self.terrain.shore_dist(x, z)
    }

    /// The nearest plant with leaves in reach of a browser within
    /// `BROWSE_M` of `from`: where it stands.
    pub fn browse(&self, from: Vec3) -> Option<Vec3> {
        self.plants.nearest(from.x, from.z, BROWSE_M, Affordance::Browse).map(|p| p.pos)
    }

    /// The heading from `from` that ends on the steepest rock a climber can
    /// stand on (`cliffward`).
    pub fn cliffward(&self, from: Vec3, reach: f32, climbs: f32, rng: &mut Rng) -> Option<f32> {
        cliffward(self.terrain, from, reach, climbs, rng)
    }

    /// Where a startled flier comes down (`take_wing`).
    pub fn take_wing(&self, from: Vec3, heading: f32, wades: bool, height: f32, speed: f32, rng: &mut Rng) -> Option<Air> {
        take_wing(self.terrain, from, heading, wades, height, speed, rng)
    }
}

/// Everything a walker reads about the world in one step, gathered by
/// `sense` before it chooses anything. `decide` works from this and its own
/// memory (`Critter`) alone: it never touches the voxels, the other animals
/// or the body, so a planner can later stand in for it.
pub struct Percept<'a> {
    /// Its species; None for the random island's three animals.
    pub sp: Option<&'a Species>,
    /// Where its feet are, the yaw it faces, and whether it is on the ground.
    pub pos: Vec3,
    pub yaw: f32,
    pub on_ground: bool,
    /// Its height, and how far its snout reaches in front of its feet, metres.
    pub height: f32,
    pub snout: f32,
    /// From the player to it, and how far apart they are on the flat.
    pub to_player: Vec3,
    pub dist: f32,
    /// Its flee and walking speeds, m/s, with its own build applied.
    pub fast: f32,
    pub slow: f32,
    /// How far outside its own hours it is, 0 awake to 1 fast asleep
    /// (creatures/diel.rs), or how hard the weather is putting it down.
    pub drowsy: f32,
    /// How thirsty animals are at this hour (`thirst`).
    pub thirst: f32,
    /// The sun is up (`daytime`): it lies down less (`DAY_SLEEP`).
    pub day: bool,
    /// How far out it minds the player, metres: its nerve's distance,
    /// shorter asleep and longer in a herd that has been hunted.
    pub wary: f32,
    /// It moves by hopping.
    pub hop: bool,
    /// It never moves from where it stands.
    pub still: bool,
    /// Something that eats plants: a walker with nothing on its list of
    /// prey. The random island's three have no species, so none of them
    /// browses: there are no library plants there to browse.
    pub browses: bool,
    /// A wader, which keeps to the water's edge.
    pub wades: bool,
    pub swims: bool,
    /// A cliff climber (library `climbs`): the steepest rock it walks, as
    /// rise over run; 0 for anything else.
    pub climbs: f32,
    /// It minds the player. The zoo's animals are tame: they never do.
    pub shy: bool,
    /// It hides where it stands (a turtle into its shell) instead of running.
    pub hides: bool,
    /// A flier that walks (a heron): it takes wing when startled, as high
    /// as `fly_height`.
    pub wings: bool,
    pub fly_height: f32,
    /// How fast it flies then, metres a second.
    pub fly_speed: f32,
    /// It keeps a burrow and bolts down it.
    pub burrows: bool,
    /// It makes for the sea when startled and dives in (a seal).
    pub dives: bool,
    /// Swimming: in river water deeper than its legs (`float_at`), floating
    /// head up.
    pub afloat: bool,
    pub float_at: f32,
    /// The nearest predator it runs from: (how far, where, its velocity).
    pub hunter: Option<(f32, Vec3, Vec3)>,
    /// The nearest prey it hunts, if it is hungry: (how far, where, which).
    pub prey: Option<(f32, Vec3, hecs::Entity)>,
    /// The nearest carcass of something it hunts, if it is hungry: a kill
    /// lying there is easier than a live one.
    pub food: Option<(f32, Vec3, hecs::Entity)>,
    /// The carcass it is eating from, if that still has meat on it: where
    /// its middle is, and which.
    pub meal: Option<(Vec3, hecs::Entity)>,
    /// A bigger predator of another kind come to take that carcass from it.
    pub rival: Option<Vec3>,
    /// Brought to bay by a pack, and turned toward here (pack.rs).
    pub bay: Option<Vec3>,
    /// Hiding now: something that hides, with the player inside its distance.
    pub hiding: bool,
    /// How hard each thing presses on it, in nerve per second
    /// (creatures/startle.rs): the player, a neighbour bolting, a predator.
    pub from_player: f32,
    pub from_herd: f32,
    pub from_hunter: f32,
    /// The way to run from whichever presses hardest.
    pub away: Vec3,
    /// Whether cover from the player was looked for, for the stats.
    pub cover_ray: bool,
    /// The player's pressure by sense, for the inspector; gathered only for
    /// the pinned animal.
    pub senses: super::startle::Senses,
    /// How far it is from the nearest water's edge.
    pub water: Option<f32>,
    /// What the display it is cast in asks of it this step (creatures/display).
    pub show: Option<super::display::Out>,
    /// Where the carrion it smells is, if it is a hungry hunter with
    /// nothing in sight (LUR_LIVE_SENSES).
    pub smell_to: Option<Vec3>,
    /// The way away from a kill near it, for a browser (LUR_LIVE_SENSES).
    pub skirt: Option<Vec3>,
    /// The land round it, for the questions a choice turns on.
    pub land: Outlook<'a>,
}

/// What a walker has chosen to do this step. Its mood, heading and timer
/// are written on its `Critter`, where they last from step to step; this
/// carries what the body does about it and what it does to others.
pub struct Intent {
    pub act: Move,
    /// The prey it has just caught, for creatures/carry.rs.
    pub caught: Option<hecs::Entity>,
    /// The big animal it has just bitten (pack.rs `bitten`).
    pub struck: Option<hecs::Entity>,
    /// A mouthful from the carcass it is eating: which, and a roll for a tug.
    pub bite: Option<(hecs::Entity, f32)>,
}

/// What the body does with a choice.
pub enum Move {
    /// On its feet: walk, run or stand as its mood and heading say, held
    /// to what a display asks of it if it is in one.
    Ground { shown: Option<super::display::Out> },
    /// Take off on a short flight (a startled heron).
    Fly(Air),
    /// Go down its burrow, which it has reached.
    Under,
    /// Dive into the sea at `at` and swim on.
    Dive { at: Vec3 },
}

/// The strongest carrion a hungry hunter of species `s` at `at` smells on
/// the live grid, nearest ring first, where a carcass of something it eats
/// still lies: the smell of a kill that has gone lingers (world/live.rs
/// `Keep::Lingers`), and a hunter that followed it would circle there.
fn smell_carrion(live: &Live, near: &super::near::Nearby, found: &mut Vec<u32>, s: &Species, at: Vec3) -> Option<Vec3> {
    let mut best: Option<(f32, Vec3)> = None;
    for r in SMELL_RINGS_M {
        for k in 0..8 {
            let a = k as f32 * std::f32::consts::FRAC_PI_4;
            let p = at + Vec3::new(a.sin(), 0.0, a.cos()) * r;
            let v = live.value(LiveChan::Carrion, p.x, p.z);
            if v >= SMELL_LEAST && best.is_none_or(|b| v > b.0) {
                best = Some((v, p));
            }
        }
    }
    let (_, p) = best?;
    let reach = crate::world::live::CELL_M * 1.5;
    near.carcasses.near(p, reach, found).find(|&&(c, (cs, _, held))| !held && s.hunts.contains(&cs) && (c - p).with_y(0.0).length() < reach).map(|&(c, _)| c)
}

/// The way away from the strongest carrion round `at` within `SKIRT_M`, if
/// any is strong enough to be a kill.
fn skirt_kill(live: &Live, at: Vec3) -> Option<Vec3> {
    let mut best: Option<(f32, Vec3)> = None;
    // Its own cell, and eight ways at one and two cells out, so no cell
    // within `SKIRT_M` is stepped over.
    for k in 0..17 {
        let a = (k % 8) as f32 * std::f32::consts::FRAC_PI_4;
        let r = if k == 16 { 0.0 } else if k < 8 { SKIRT_M * 0.5 } else { SKIRT_M };
        let p = at + Vec3::new(a.sin(), 0.0, a.cos()) * r;
        let v = live.value(LiveChan::Carrion, p.x, p.z);
        if v >= SKIRT_LEAST && best.is_none_or(|b| v > b.0) {
            best = Some((v, p));
        }
    }
    // Standing on the kill itself: any way out will do, so it goes on as it was.
    best.map(|(_, p)| (at - p).with_y(0.0).normalize_or_zero()).filter(|d| *d != Vec3::ZERO)
}

/// Everything walker `ent` reads about the world this step: what it is and
/// how it feels, who is near it and what presses on it. Nothing here moves
/// it, changes what it remembers or draws a random number, so it can be
/// asked twice in a step with the same answer.
#[allow(clippy::too_many_arguments)]
fn sense<'a>(
    w: &Step<'a>,
    near: &super::near::Nearby,
    found: &mut Vec<u32>,
    ent: hecs::Entity,
    crit: &Critter,
    own: &Own,
    body: &Body,
    look: &Look,
    anim: Option<&crate::anim::Anim>,
    sp: Option<&'a Species>,
    morph: Option<&crate::variety::Morph>,
    age: Option<&super::age::Age>,
    show: Option<&super::display::Show>,
    kept: Option<&super::zoo::Kept>,
    inspected: bool,
) -> Percept<'a> {
    let (terrain, threat, models) = (w.terrain, w.threat, w.models);
    let player = threat.pos;
    let store = terrain.store;
    let to_player = look.pos - player;
    let dist = Vec3::new(to_player.x, 0.0, to_player.z).length();
    // The random island's three animals have no species, so their
    // numbers come from the table they are spawned from.
    let old_island = if sp.is_none() { super::spawn::legacy(look.model) } else { None };
    let (wary, fast, slow) = match (sp, old_island) {
        (Some(s), _) => (s.beh.wary, s.beh.flee_speed, s.beh.walk_speed),
        (None, Some(l)) => (l.wary, l.fast, l.slow),
        (None, None) => (8.0, 6.5, 1.3),
    };
    let (fast, slow) = match morph {
        Some(m) => (fast * m.speed, slow * m.speed),
        None => (fast, slow),
    };
    // How far outside its own hours it is, 0 awake to 1 fast asleep
    // (creatures/diel.rs).
    // Weather puts an animal down the way the wrong hour does: cattle
    // stand out a shower, but a downpour or driving snow has them lying
    // under the trees in the middle of the afternoon (world/weather.rs
    // `sheltering`).
    let drowsy = sp.map_or(w.sky.sheltering(), |s| super::diel::drowsy_now(s.beh.period(), w.hour, w.sky.sheltering()));
    // In the zoo (zoo.rs) only a free one keeps its hours; the rest are
    // held at what their row says.
    let drowsy = if kept.is_some_and(|k| k.lock != super::zoo::Lock::Free) { 0.0 } else { drowsy };
    // How far out it minds the player, and how readily it runs. Asleep,
    // both drop: you can walk up on bedded deer at night.
    let stage = age.map_or(super::age::Stage::Adult, |a| a.stage);
    let nerve = match sp {
        Some(s) => super::startle::Nerve::of(s, morph, stage),
        None => super::startle::Nerve::plain(wary * morph.map_or(1.0, |m| m.wary)),
    }
    .dozing(drowsy);
    // A herd that has been hunted runs from further off; one used to
    // people lets them closer (roam.rs C4).
    let nerve = {
        let mut n = nerve;
        n.dist *= (1.0 + WARY_REACH * crit.wary).max(0.5);
        n
    };
    // With LUR_LIVE_SENSES, a prey animal where the live grid holds noise
    // or scent (an alarm call of any species, footsteps, an engine, the
    // smell of a predator or the player) minds things from further off.
    let live_senses = lur_base::knob::LUR_LIVE_SENSES.on() && kept.is_none();
    let nerve = match sp {
        Some(s) if live_senses && s.hunts.is_empty() => {
            let (l, x, z) = (w.live, look.pos.x, look.pos.z);
            let mut n = nerve;
            n.dist *= 1.0 + LIVE_WARY * (l.value(LiveChan::Noise, x, z) + l.value(LiveChan::Scent, x, z)).min(1.0);
            n
        }
        _ => nerve,
    };
    let wary = nerve.dist;
    let verb = sp.map(|s| s.verb());
    let hop = verb.map_or(old_island.is_some_and(|l| l.hops), |v| v.hops());
    let still = verb.is_some_and(|v| v.still());
    // Something that eats plants: a walker with nothing on its list of
    // prey. The random island's three have no species, so none of them
    // browses -- there are no library plants there to browse.
    let browses = !still && sp.is_some_and(|s| s.hunts.is_empty());
    let wades = verb.is_some_and(|v| v.wades());
    let swims = sp.is_some_and(|s| s.beh.swims);
    // A cliff climber (library `climbs`): the steepest rock it walks.
    let climbs = sp.map_or(0.0, |s| s.beh.climbs.max(0.0));
    // Swimming: in river water deeper than its legs, floating head up.
    let float_at = body.height * 0.8;
    // The water must also stand over where it is: the field's ground can lie
    // under the drawn sand, and an otter on the bank at low water lay on its
    // back on the dry slope.
    let afloat = swims && terrain.inland_water(look.pos.x, look.pos.z).is_some_and(|w| w.1 > float_at && w.0 > look.pos.y - 0.05);
    // The zoo's animals are tame: they never mind the player.
    let shy = sp.is_none_or(|s| s.flees_player) && kept.is_none();
    let hides = verb.is_some_and(|v| v.hides());
    // Fliers that walk (herons) take wing when startled.
    let wings = sp.is_some_and(|s| s.beh.fly_height > 0.0) && models[look.model].rig.as_ref().is_some_and(|r| r.bones.iter().any(|b| b.role == Role::Wing));
    // The nearest predator it runs from, and the nearest prey it hunts.
    let mut hunter: Option<(f32, Vec3, Vec3)> = None;
    let mut prey: Option<(f32, Vec3, hecs::Entity)> = None;
    if let (Some(s), None) = (sp, kept) {
        // Nothing further off than the longer of its two reaches can
        // be either.
        for (op, (os, ov, oe)) in near.movers.near(look.pos, wary.max(hunt_sight(body.height)), found) {
            let Some(os) = os else { continue };
            let d = Vec3::new(op.x - look.pos.x, 0.0, op.z - look.pos.z).length();
            if d < 0.05 {
                continue;
            }
            if s.flees.contains(os) && d < wary && hunter.is_none_or(|t| d < t.0) {
                hunter = Some((d, *op, *ov));
            }
            // Big prey is its pack's business (pack.rs).
            if s.hunts.contains(os) && !models.get(w.species[*os].model).is_some_and(|m| super::pack::large(m, 1.0)) && d < hunt_sight(body.height) && prey.is_none_or(|t| d < t.0) && own.fed() <= 0.0 {
                prey = Some((d, *op, *oe));
            }
        }
    }
    // The nearest carcass of something it hunts, if it is hungry: a
    // kill lying there is easier than a live one.
    let mut food: Option<(f32, Vec3, hecs::Entity)> = None;
    if let (Some(s), None, true) = (sp, kept, own.fed() <= 0.0) {
        for &(at, (cs, ce, held)) in near.carcasses.near(look.pos, hunt_sight(body.height), found) {
            let d = Vec3::new(at.x - look.pos.x, 0.0, at.z - look.pos.z).length();
            if !held && s.hunts.contains(&cs) && d < hunt_sight(body.height) && food.is_none_or(|t| d < t.0) {
                food = Some((d, at, ce));
            }
        }
    }
    // Hungry with nothing in sight, a hunter follows the smell of carrion
    // on the live grid toward a kill it can't yet see (LUR_LIVE_SENSES).
    let smell_to = match sp {
        Some(s) if live_senses && food.is_none() && prey.is_none() && own.hunter.is_some() && own.fed() <= 0.0 => smell_carrion(w.live, near, found, s, look.pos),
        _ => None,
    };
    // A browser keeps clear of a kill: the way away from the strongest
    // carrion within `SKIRT_M`.
    let skirt = if live_senses && browses { skirt_kill(w.live, look.pos) } else { None };
    // The carcass it is at, while there is meat on it.
    let meal = own.meal().and_then(|m| near.carcasses.all().iter().find(|c| c.1 .1 == m)).map(|&(at, (_, m, _))| (at, m));
    // Something bigger that eats the same thing, come up to it: it gives way.
    let rival = match (sp, meal) {
        (Some(s), Some((at, _))) if crit.mood == Mood::Eat => {
            let size = |k: usize| w.models.get(w.species[k].model).map_or(0.0, |m| m.height * m.half_w);
            let (mine, reach) = (body.height * body.half_w, RIVAL_M + body.height);
            near.movers
                .near(at, reach, found)
                .filter_map(|(p, (k, _, e))| k.filter(|_| *e != ent).map(|k| (*p, k)))
                .filter(|&(p, k)| p.distance_squared(at) < reach * reach && w.species[k].name != s.name && !w.species[k].hunts.is_empty() && w.species[k].hunts.iter().any(|h| s.hunts.contains(h)) && size(k) > mine * 1.4)
                .map(|(p, _)| p)
                .next()
        }
        _ => None,
    };
    let hiding = hides && dist < wary;
    let burrows = verb.is_some_and(|v| v.burrows());
    // Alarm builds while the player (or a predator) presses on it, and it
    // bolts once a second's worth has gathered (creatures/startle.rs).
    // Cover is only looked for at close range, where one short ray is
    // cheap, and only against the player: a deer under a tree still hears
    // the wolf.
    let facing = Vec3::new(-look.yaw.sin(), 0.0, -look.yaw.cos());
    // Head down in the grass or at the water, it sees little of what
    // moves (anim/life.rs `graze_w`).
    let head_down = anim.and_then(|a| a.life.as_deref()).map_or(0.0, |l| l.graze_w);
    let cover = || {
        let from = look.pos + Vec3::Y * (body.height * 0.6).max(0.2);
        let to = player + Vec3::Y * 1.2;
        let d = to - from;
        let len = d.length();
        len > 0.1 && store.raycast(from, d / len, len).is_some()
    };
    let cover_ray = shy && !hiding && nerve.minds_people() && dist < super::startle::COVER_M;
    let from_player = if shy && !hiding { super::startle::pressure_on(&nerve, look.pos, facing, head_down, threat, cover) } else { 0.0 };
    // In a display it minds the player less, or not at all
    // (creatures/display `holds`).
    let from_player = from_player * show.map_or(1.0, |s| s.holds);
    // A neighbour bolting: the nearest one in reach, and which way it ran.
    let mut herd: Option<(f32, Vec3, Vec3)> = None;
    if crit.mood != Mood::Flee && !hiding && kept.is_none() {
        for (bp, (bv, be)) in near.bolting.near(look.pos, nerve.dist, found) {
            if *be == ent {
                continue;
            }
            let d = (*bp - look.pos).length();
            if d < nerve.dist && herd.is_none_or(|h| d < h.0) {
                herd = Some((d, *bp, *bv));
            }
        }
    }
    let from_herd = herd.map_or(0.0, |(_, bp, bv)| {
        super::startle::pressure_on(&nerve, look.pos, facing, head_down, &super::startle::Threat::alarm_of(bp, bv), || false)
    });
    let from_hunter = match hunter {
        Some((_, hp, hv)) if !hiding => {
            let t = super::startle::Threat::animal(hp, hv);
            super::startle::pressure(&nerve.hunted(), look.pos, facing, &t, || false)
        }
        _ => 0.0,
    };
    // Whichever is pressing harder is the one it runs from.
    // A herd that bolts runs the way the first one went.
    let away = if from_herd > from_player.max(from_hunter) {
        let (_, bp, bv) = herd.unwrap();
        if bv.length_squared() > 0.25 {
            Vec3::new(bv.x, 0.0, bv.z)
        } else {
            look.pos - bp
        }
    } else if from_hunter > from_player {
        let hp = hunter.map_or(player, |h| h.1);
        look.pos - hp
    } else {
        to_player
    };
    let senses = if inspected && shy && !hiding {
        super::startle::senses_on(&nerve, look.pos, facing, head_down, threat, cover)
    } else {
        Default::default()
    };
    Percept {
        sp,
        pos: look.pos,
        yaw: look.yaw,
        on_ground: body.on_ground,
        height: body.height,
        snout: models.get(look.model).map_or(0.0, |m| -m.reach[0] * morph.map_or(1.0, |m| m.scale)),
        to_player,
        dist,
        fast,
        slow,
        drowsy,
        thirst: w.thirst,
        day: w.day,
        wary,
        hop,
        still,
        browses,
        wades,
        swims,
        climbs,
        shy,
        hides,
        wings,
        fly_height: sp.map_or(6.0, |s| s.beh.fly_height),
        fly_speed: sp.and_then(|s| s.beh.fly_speed).filter(|v| *v > 0.0).unwrap_or(FLY_SPEED),
        burrows,
        dives: verb.is_some_and(|v| v.dives()),
        afloat,
        float_at,
        hunter,
        prey,
        food,
        meal,
        rival,
        bay: None,
        hiding,
        from_player,
        from_herd,
        from_hunter,
        away,
        cover_ray,
        senses,
        water: terrain.shore_dist(look.pos.x, look.pos.z),
        show: show.map(|s| s.out),
        smell_to,
        skirt,
        land: Outlook { terrain, plants: w.plants },
    }
}

/// What the walker does about what it sensed: the cascade from the most
/// pressing thing down (hide, bolt, hunt and eat, what its activity table
/// picks, the sea, the burrow, water to drink, the zoo's hold, a display).
/// It writes the mood, heading and timer on `crit` and says what the body
/// is to do. It reads the world only through `p`, and never moves the body.
///
/// Its random draws come in the order the branches are written, which is
/// why the questions it asks of the land (`Percept::land`) are asked here,
/// between draws, and not gathered up beforehand.
fn decide(
    p: &Percept,
    crit: &mut Critter,
    own: &mut Own,
    mut life: Option<&mut crate::anim::life::Life>,
    mut kept: Option<&mut super::zoo::Kept>,
    mut insp: Option<&mut super::inspect::Inspect>,
    dt: f32,
    stats: &mut Pathing,
) -> Intent {
    let mut intent = Intent {
        act: Move::Ground { shown: None },
        caught: None,
        struck: None,
        bite: None,
    };
    let (from_player, from_herd, from_hunter) = (p.from_player, p.from_herd, p.from_hunter);
    stats.startled += (crit.mood == Mood::Flee) as u32;
    stats.cover_rays += p.cover_ray as u32;
    stats.alarmed_by_herd += (from_herd > from_player.max(from_hunter)) as u32;
    let bolts = super::startle::bolts(&mut crit.alarm, from_player.max(from_hunter).max(from_herd), dt);
    if let Some(i) = insp.as_deref_mut() {
        i.player = p.senses;
        i.hunter = from_hunter;
        i.herd = from_herd;
        i.flee_m = p.wary;
        if bolts && !p.hiding {
            i.why(if from_herd > from_player.max(from_hunter) {
                format!("flee: a neighbour bolting, {from_herd:.1}")
            } else if from_hunter > from_player {
                format!("flee: predator {:.0} m, {from_hunter:.1}", p.hunter.map_or(0.0, |h| h.0))
            } else {
                let (k, v) = i.player.strongest();
                format!("flee: {k} {v:.1} of {from_player:.1} from player {:.0} m", p.dist)
            });
        }
    }
    if p.hiding {
        crit.mood = Mood::Idle;
        crit.timer = crit.timer.max(2.0 + crit.rng.unit() * 3.0);
    } else if let Some(at) = p.bay {
        // At bay: it stands and turns to whichever is nearest.
        if let Some(i) = insp.as_deref_mut().filter(|_| crit.mood != Mood::Watch) {
            i.why("watch: at bay".into());
        }
        let to = at - p.pos;
        crit.mood = Mood::Watch;
        crit.heading = to.x.atan2(to.z);
        crit.timer = 0.6;
        crit.alarm = 0.0;
        return intent;
    } else if bolts {
        crit.mood = Mood::Flee;
        // Set off by a neighbour bolting rather than by anything it
        // sensed itself: it does not set its own herd off (herd.rs).
        crit.herded = from_herd > from_player.max(from_hunter);
        crit.heading = p.away.x.atan2(p.away.z) + (crit.rng.unit() - 0.5) * 0.6;
        // A climber runs for the rock: of the ways that still take it
        // away, the one that ends highest, as an ibex goes up the face
        // out of reach rather than off across the fell.
        if p.climbs > 0.0 {
            let mut best = (f32::MIN, crit.heading);
            for k in -2..=2 {
                let a = crit.heading + k as f32 * 0.35;
                let q = p.pos + Vec3::new(a.sin(), 0.0, a.cos()) * 8.0;
                if let Some(h) = p.land.height(q.x, q.z) {
                    let s = p.land.steepness(q.x, q.z);
                    if s <= p.climbs * 1.2 && h > best.0 {
                        best = (h, a);
                    }
                }
            }
            crit.heading = best.1;
        }
        crit.timer = 1.5 + crit.rng.unit();
        if p.wings && p.on_ground {
            if let Some(a) = p.land.take_wing(p.pos, crit.heading, p.wades, p.fly_height, p.fly_speed, &mut crit.rng) {
                intent.act = Move::Fly(a);
                return intent;
            }
        }
    }
    if p.sp.is_some() {
        hunt_and_feed(p, crit, own, life.as_deref_mut(), insp.as_deref_mut(), &mut intent);
        // Walking near a kill, a browser bears away from it.
        if let Some(away) = p.skirt.filter(|_| crit.mood == Mood::Walk) {
            crit.heading = away.x.atan2(away.z);
        }
        if p.wades {
            keep_to_the_edge(p, crit, stats);
        }
    }
    crit.timer -= dt;
    own.set_fed((own.fed() - dt).max(0.0));
    let (slow, thirst, drowsy, water) = (p.slow, p.thirst, p.drowsy, p.water);
    if crit.timer <= 0.0 && life.is_some() {
        let l = life.as_deref_mut().unwrap();
        let was_moving = crit.mood != Mood::Idle;
        let (walk, dur, turn) = l.choose(was_moving);
        // Why, for the inspector: the activity table's pick unless
        // something below overrides it.
        let mut why = String::new();
        crit.mood = if walk { Mood::Walk } else { Mood::Idle };
        crit.timer = dur;
        crit.heading += turn;
        // Drinking keeps to dawn and dusk: midday drinks are mostly
        // skipped, and at the ends of the day a rest or a graze is now
        // and then a walk to the water instead.
        if l.act == Act::Drink && crit.rng.unit() > thirst {
            l.act = Act::Stand;
        } else if matches!(l.act, Act::Stand | Act::Graze) && crit.rng.unit() < (thirst - 0.3) * 0.35 {
            l.act = Act::Drink;
        }
        if l.act == Act::Drink {
            // Off to the water if there is some within 35 m, else not.
            match water {
                Some(d) if d < 35.0 => {
                    crit.mood = if d > DRINK_AT { Mood::Walk } else { Mood::Idle };
                    crit.timer = dur + d / slow.max(0.3);
                    why = format!("water {d:.0} m, thirst {thirst:.2}");
                }
                _ => l.act = Act::Stand,
            }
        } else if p.browses && crit.mood == Mood::Walk && crit.rng.unit() < BROWSE_CHANCE {
            // What a plant's `affords` list is for: a plant-eater setting
            // off makes for leaves and twigs it can reach rather than a
            // heading out of the hat, and stands and eats once it is
            // there. Bees look for `nectar` the same way (insects.rs).
            if let Some(near) = p.land.browse(p.pos) {
                let to = near - p.pos;
                let d = Vec3::new(to.x, 0.0, to.z).length();
                if d > AT_PLANT_M {
                    crit.heading = to.x.atan2(to.z);
                    crit.timer = dur + d / slow.max(0.3);
                    stats.browse_walks += 1;
                    why = format!("browse plant {d:.0} m");
                } else {
                    l.act = Act::Graze;
                    crit.mood = Mood::Idle;
                    stats.browse_meals += 1;
                    why = "browse plant in reach".into();
                }
            }
        }
        // Outside its hours it would rather be lying down: most of what
        // it plans to do becomes a long rest instead, so a meadow at
        // midnight is deer bedded in the grass rather than deer grazing.
        // Nothing beds down while it is running, hunting or already
        // alarmed; one that is woken gets to its feet quickly
        // (anim/life.rs raises the posture fast as the alarm rises).
        // A herd's night overrides that (roam.rs): on its way to bed
        // nobody lies down, and once bedded everyone sleeps long.
        let (chance, bout) = match crit.sleep {
            Sleep::Free => (drowsy * drowsy * BEDS_DOWN, [25.0, 95.0]),
            Sleep::Going => (0.0, [0.0, 0.0]),
            Sleep::Bedded => (BEDDED_LIES, BEDDED_S),
        };
        let chance = if p.day { chance * DAY_SLEEP } else { chance };
        if chance > 0.0 && crit.alarm < 0.2 && matches!(crit.mood, Mood::Idle | Mood::Walk) && crit.rng.unit() < chance {
            l.act = Act::Lie;
            crit.mood = Mood::Idle;
            crit.timer = bout[0] + crit.rng.unit() * (bout[1] - bout[0]);
            why = if crit.sleep == Sleep::Bedded { "beds down with its herd".to_string() } else { format!("beds down, drowsy {drowsy:.2}") };
        }
        // A climber setting off for nowhere in particular makes for the
        // steepest rock near it, so it is on the crags and ledges more
        // than the turf below them.
        if p.climbs > 0.0 && why.is_empty() && crit.mood == Mood::Walk && crit.rng.unit() < CLIFFWARD {
            if let Some(a) = p.land.cliffward(p.pos, 7.0, p.climbs, &mut crit.rng) {
                crit.heading = a;
                why = "makes for the rock".into();
            }
        }
        if let Some(i) = insp.as_deref_mut() {
            let pick = if why.is_empty() { format!("table, {:.0} s", crit.timer) } else { why };
            i.why(format!("{}: {} ({pick})", crit.mood.name(), l.act.name()));
        }
    } else if crit.timer <= 0.0 {
        if crit.mood == Mood::Walk || crit.mood == Mood::Flee || crit.rng.unit() < 0.4 {
            crit.mood = Mood::Idle;
            crit.timer = 1.0 + crit.rng.unit() * 3.5;
        } else {
            crit.mood = Mood::Walk;
            crit.heading += (crit.rng.unit() - 0.5) * 2.5;
            crit.timer = 2.0 + crit.rng.unit() * 4.0;
            if p.climbs > 0.0 && crit.rng.unit() < CLIFFWARD {
                if let Some(a) = p.land.cliffward(p.pos, 7.0, p.climbs, &mut crit.rng) {
                    crit.heading = a;
                }
            }
        }
    }
    // Eating: head down at the carcass, whatever it had planned.
    if crit.mood == Mood::Eat {
        if let Some(l) = life.as_deref_mut() {
            l.act = Act::Graze;
        }
    }
    // Sea turtles: now and then, unless hiding, crawl back to the sea.
    if p.hides && p.dives && !p.hiding && !own.seaward() && crit.rng.unit() < dt / 150.0 {
        own.set_seaward(true);
    }
    if own.seaward() && !p.hiding {
        crit.mood = Mood::Walk;
    }
    // Burrowers: startled, run for the hole and go down it; otherwise
    // never wander far from it.
    if p.burrows && run_for_the_hole(p, crit, own.burrow.as_deref_mut()) {
        intent.act = Move::Under;
        return intent;
    }
    // Seals: make for the sea when startled and dive in.
    if p.dives && (crit.mood == Mood::Flee || (own.seaward() && !p.hiding)) {
        let sea = p.land.sea();
        let mut best = (p.land.coast(p.pos.x, p.pos.z).unwrap_or(0.0), crit.heading);
        for k in 0..8 {
            let a = k as f32 * std::f32::consts::TAU / 8.0;
            let q = p.pos + Vec3::new(a.sin(), 0.0, a.cos()) * 3.0;
            if let Some(c) = p.land.coast(q.x, q.z) {
                if c < best.0 {
                    best = (c, a);
                }
            }
        }
        crit.heading = best.1;
        crit.timer = crit.timer.max(1.0);
        let ahead = p.pos + Vec3::new(crit.heading.sin(), 0.0, crit.heading.cos()) * 1.5;
        if p.land.height(ahead.x, ahead.z).is_some_and(|h| h < sea + 0.2) {
            intent.act = Move::Dive { at: Vec3::new(ahead.x, sea, ahead.z) };
            return intent;
        }
    }
    // Walking to drink: head for the nearest river or shore, stop at it.
    let drinking = life.as_deref().is_some_and(|l| l.act == Act::Drink);
    if drinking {
        if let Some(here) = water {
            if crit.mood == Mood::Walk && here <= DRINK_AT {
                crit.mood = Mood::Idle;
            } else if crit.mood == Mood::Walk {
                let mut best = (here, crit.heading);
                for k in 0..8 {
                    let a = k as f32 * std::f32::consts::TAU / 8.0;
                    let q = p.pos + Vec3::new(a.sin(), 0.0, a.cos()) * 4.0;
                    let v = p.land.shore_dist(q.x, q.z).unwrap_or(f32::MAX);
                    if v < best.0 {
                        best = (v, a);
                    }
                }
                crit.heading = best.1;
            }
            if crit.mood == Mood::Idle && here <= DRINK_AT + 1.0 {
                stats.drinking_steps += 1;
            }
        }
    }
    // Held by the zoo (zoo.rs): at home doing what its row says, pacing
    // its line, or free within its leash. A display its stage plays
    // takes over below.
    if let Some(k) = kept.as_deref_mut().filter(|_| p.show.is_none() && !own.flying()) {
        zoo_hold(k, crit, p.pos, life.as_deref_mut());
    }
    // A display has it: it stands, or walks where it is sent, and holds
    // the posture it is given, instead of what it would have chosen.
    // Anything running, hunting or carrying a kill is left to that, and
    // the display ends (creatures/display).
    let shown = p.show.filter(|_| matches!(crit.mood, Mood::Idle | Mood::Walk) && !own.flying() && !p.still);
    if let Some(out) = shown {
        crit.timer = crit.timer.max(0.5);
        if let Some(l) = life.as_deref_mut() {
            l.act = out.act.unwrap_or(Act::Stand);
        }
        crit.mood = Mood::Idle;
        match out.drive {
            super::display::Drive::Go { to, .. } => {
                let d = to - p.pos;
                if Vec3::new(d.x, 0.0, d.z).length() > 0.25 {
                    crit.mood = Mood::Walk;
                    crit.heading = d.x.atan2(d.z);
                }
            }
            // Backing up: the way behind it, still facing forward.
            super::display::Drive::Back { .. } => {
                crit.mood = Mood::Walk;
                crit.heading = p.yaw;
            }
            _ => {}
        }
    }
    intent.act = Move::Ground { shown };
    intent
}

/// Move the body as `intent` says: off the ground, down the hole or into
/// the sea; or on its feet, steering round what is in the way, turning,
/// stepping, floating and settling its pose.
#[allow(clippy::too_many_arguments)]
fn locomote(
    w: &Step,
    intent: Intent,
    p: &Percept,
    ent: hecs::Entity,
    crit: &mut Critter,
    own: &mut Own,
    body: &mut Body,
    look: &mut Look,
    anim: Option<&mut crate::anim::Anim>,
    morph: Option<&crate::variety::Morph>,
    me: Option<&Creature>,
    kept: Option<&super::zoo::Kept>,
    mut insp: Option<&mut super::inspect::Inspect>,
    stats: &mut Pathing,
    crush: &mut Vec<Vec3>,
    dived: &mut Vec<(hecs::Entity, Vec3, usize)>,
) {
    let (terrain, plants, models, dt) = (w.terrain, w.plants, w.models, w.dt);
    let store = terrain.store;
    let player = w.threat.pos;
    let sp = p.sp;
    let (fast, slow, climbs, still, afloat) = (p.fast, p.slow, p.climbs, p.still, p.afloat);
    let shown = match intent.act {
        Move::Fly(a) => {
            own.set_air(Some(a));
            stats.flights += 1;
            if let (Some(an), Some(rig)) = (anim, models[look.model].rig.as_ref()) {
                if an.flight.is_none() {
                    let beh = &sp.unwrap().beh;
                    let pattern = beh.flight.unwrap_or(crate::anim::flight::Pattern::Flap);
                    let beat = beh.wingbeat.unwrap_or_else(|| crate::anim::flight::beat_for(rig, models[look.model].voxel));
                    let mut f = crate::anim::flight::Flight::new(pattern, beat, crit.rng.state);
                    f.fold = 1.0;
                    an.flight = Some(Box::new(f));
                }
                if let Some(f) = an.flight.as_mut() {
                    // Wings start folded, as they were on the ground.
                    f.fold = 1.0;
                }
            }
            return;
        }
        Move::Under => {
            if let Some(home) = own.burrow.as_ref().and_then(|b| b.home) {
                look.pos = home - Vec3::Y * (body.height * 3.0 + 0.6);
                look.prev_pos = look.pos;
                body.vel = Vec3::ZERO;
                stats.dives += 1;
            }
            return;
        }
        Move::Dive { at } => {
            dived.push((ent, at, me.map_or(0, |c| c.species)));
            stats.dives += 1;
            return;
        }
        Move::Ground { shown } => shown,
    };
    let backing = matches!(shown.map(|o| o.drive), Some(super::display::Drive::Back { .. }));
    let speed = match crit.mood {
        _ if still => 0.0,
        Mood::Idle => 0.0,
        Mood::Walk if own.seaward() => fast.max(slow),
        Mood::Walk => slow,
        Mood::Flee => fast,
        Mood::Chase => fast * 0.9,
        // Carrying a kill off: a steady walk, no hurry.
        Mood::Feed => slow * 0.8,
        Mood::Eat | Mood::Watch => 0.0,
        Mood::Stalk => slow + (fast * 0.9 - slow).max(0.0) * crit.pace.clamp(0.0, 1.0),
    };
    let speed = match shown.map(|o| o.drive) {
        Some(super::display::Drive::Go { to, speed: v }) if crit.mood == Mood::Walk => {
            // Slowing onto the spot rather than overshooting it.
            let d = Vec3::new(to.x - look.pos.x, 0.0, to.z - look.pos.z).length();
            v.min(fast.max(slow)).min(d * 3.0 + 0.3)
        }
        Some(super::display::Drive::Back { speed: v }) => v.min(slow.max(0.3)),
        _ => speed,
    };
    // A lying or sitting creature gets up before it moves.
    let speed = speed * anim.as_ref().map_or(1.0, |a| a.mobility());
    // A climber goes carefully on a face: half pace at its steepest.
    let speed = if climbs > 0.0 && speed > 0.0 {
        speed / (1.0 + (steepness(terrain, look.pos.x, look.pos.z) * 0.35).min(1.0))
    } else {
        speed
    };
    // Steer round trunks, walls, drops and water: if the way ahead is
    // blocked, take the nearest clear heading, trying first the side
    // it last went round.
    // A big animal walks through low brush: the shrubs on its line are
    // flattened (creatures/trample.rs) and it does not steer round them.
    // Past full detail (terrain.rs `far_ground`) there are no voxels to
    // walk on. Any walker standing out there walks the generator's
    // ground instead, keeping off drops, deep water and tree trunks.
    let far = super::terrain::far_ground(store, look.pos.x, look.pos.z).is_some();
    let was_far = std::mem::replace(&mut crit.far, far);
    // True only while a shrub ahead is one `Trample::flatten` will take
    // down (`trample::standing`), so it never holds its line into
    // something that stays.
    // The body as the world meets it past its box (`ends_hit`).
    let scale = morph.map_or(1.0, |m| m.scale);
    let reach_of = models.get(look.model).map_or([-body.half_w, body.half_w], |m| m.reach);
    let (half_w, height) = (body.half_w, body.height);
    let shape_at = |pos: Vec3, yaw: f32| super::crowd::Shape::of(pos, yaw, half_w, height, reach_of, scale);
    let shape0 = shape_at(look.pos, look.yaw);
    let long = !far && !own.flying() && snout_past(&shape0, look.pos, half_w) > 0.0;
    let ends = |pos: Vec3, yaw: f32| ends_hit(store, &shape_at(pos, yaw), pos, half_w);
    let yaw0 = look.yaw;
    let crushing = speed > 0.0
        && !far
        && sp.is_some()
        && super::trample::big(body.half_w, body.height)
        && p.dist < super::trample::NEAR_M
        && body.on_ground
        && crush_ahead(crit, body, look, morph, models, terrain, plants, speed, crush);
    if speed > 0.0 {
        steer_round(crit, body, look, insp.as_deref_mut(), terrain, plants, speed, long.then_some(&ends as &dyn Fn(Vec3, f32) -> bool), far, crushing, p.wades, p.swims, climbs, dt, stats);
    } else {
        crit.detour = None;
    }
    let speed = match crit.mood {
        Mood::Idle | Mood::Watch => 0.0,
        _ if afloat => speed.min(slow.max(0.8) * 1.2),
        _ => speed,
    };
    // Brush gives way but holds it back; a big animal trampling it hardly
    // notices.
    let speed = speed * (1.0 - crit.brush * if crushing { 0.1 } else { BRUSH_SLOW });
    let dir = Vec3::new(crit.heading.sin(), 0.0, crit.heading.cos());
    // Turning has inertia, the more so the bigger the body: a deer
    // swings round in a stride, a triceratops leans into a wide arc. A
    // big walker turns toward its heading at its own rate and goes the
    // way it faces, slowing into a sharp turn rather than pivoting on
    // the spot or sliding sideways while its body catches up. A small
    // one turns quickly but not at once, and slows while it turns, so it
    // pivots on a sharp turn rather than running a loop round it.
    let rate = turn_rate(body.height, crit.mood);
    let heavy = rate < FREE_TURN && !afloat && !own.flying() && !backing;
    let mut turned = false;
    let (dir, speed) = if heavy && speed > 0.0 {
        face(crit, &mut look.yaw, crit.heading + std::f32::consts::PI, rate, dt);
        turned = true;
        let facing = Vec3::new(-look.yaw.sin(), 0.0, -look.yaw.cos());
        let lined_up = (facing.dot(dir) + 1.0) * 0.5;
        (facing, speed * (lined_up * lined_up).max(TURN_CRAWL))
    } else if speed > 0.0 && !afloat && !own.flying() && !backing {
        let off = crate::util::wrap_angle(crit.heading + std::f32::consts::PI - look.yaw);
        (dir, speed * ((off.cos() + 1.0) * 0.5).max(SMALL_CRAWL))
    } else {
        (dir, speed)
    };
    let target = dir * speed;
    // Speeding up and slowing down take a moment: a step or two to get
    // going, a little longer for a walk than a bolt.
    let k = if !body.on_ground {
        2.0
    } else if target.length_squared() > body.vel.x * body.vel.x + body.vel.z * body.vel.z {
        if matches!(crit.mood, Mood::Flee | Mood::Chase) { 7.0 } else { 4.0 }
    } else {
        6.0
    };
    let k = (dt * k).min(1.0);
    body.vel.x += (target.x - body.vel.x) * k;
    body.vel.z += (target.z - body.vel.z) * k;
    body.vel.y = (body.vel.y - 24.0 * dt).max(-40.0);
    if p.hop && speed > 0.0 && body.on_ground {
        body.vel.y = 3.6;
    }
    if let Some(out) = shown.filter(|o| o.hop > 0.0 && body.on_ground) {
        body.vel.y = out.hop;
    }
    let before = look.pos;
    let res = if let Some(gy) = far.then(|| super::terrain::far_ground(store, look.pos.x + body.vel.x * dt, look.pos.z + body.vel.z * dt)).flatten() {
        // Out in the distance: straight along the ground, no voxels to
        // meet. The steering above has kept it off drops and trunks.
        look.pos = Vec3::new(look.pos.x + body.vel.x * dt, gy, look.pos.z + body.vel.z * dt);
        body.vel.y = 0.0;
        body.on_ground = true;
        crate::physics::MoveResult { stepped: 0.0, blocked: false }
    } else {
        // The first step on voxels after generator ground: the two can
        // differ by a step, so come up out of them rather than start
        // inside.
        if was_far && crate::physics::hits(store, look.pos, body.half_w, body.height) {
            if let Some((gy, _)) = voxel_ground(store, look.pos.x, look.pos.z, look.pos.y + 2.0) {
                if gy > look.pos.y && gy - look.pos.y < 2.0 {
                    look.pos.y = gy + 0.01;
                }
            }
        }
        // Up ledges as tall as its step (a climber's slope allows more),
        // and down them foot by foot rather than falling off each one and
        // landing: the body is drawn easing through both (`step_off`).
        // Brush gives way (`physics::hits_firm`). Stuck in a hole, it
        // scrambles out of one up to a metre deep (`unstick`).
        let (hw, grounded) = (body.half_w, body.on_ground);
        let (up, down) = if climbs > 0.0 {
            body.half_w = climb_half_w(hw);
            (climb_rise(climbs, 0.25), climb_rise(climbs, 0.3))
        } else {
            let s = step_of(body.height);
            (if crit.scramble > 0.0 { SCRAMBLE_M.max(s) } else { s }, s)
        };
        let r = crate::physics::move_body_with(store, &mut look.pos, body, body.vel * dt, up, crate::physics::hits_firm);
        if grounded && !body.on_ground && body.vel.y <= 0.0 && !afloat {
            if let Some((gy, m)) = firm_ground(store, look.pos.x, look.pos.z, look.pos.y + 0.1) {
                if gy < look.pos.y && look.pos.y - gy < down && !water_voxel(m) {
                    crit.step_off += look.pos.y - gy;
                    look.pos.y = gy;
                    body.vel.y = 0.0;
                    body.on_ground = true;
                }
            }
        }
        body.half_w = hw;
        if r.stepped > 0.0 {
            crit.step_off -= r.stepped;
            stats.jumps += (r.stepped > step_of(body.height) + 0.01) as u32;
        }
        r
    };
    // Afloat: held at the surface and carried by the current.
    if p.swims {
        if let Some((level, depth)) = terrain.inland_water(look.pos.x, look.pos.z) {
            if depth > p.float_at && look.pos.y < level - p.float_at {
                let c = terrain.current(look.pos.x, look.pos.z);
                look.pos.x += c.x * dt;
                look.pos.z += c.y * dt;
                look.pos.y = level - p.float_at;
                body.vel.y = 0.0;
                body.on_ground = true;
                stats.swimming_steps += 1;
            }
        }
    }
    // A long body's ends: a turn or a step that put the snout or the
    // tail into a trunk, a wall or a cliff is taken back (`ends_hit`):
    // the turn alone if that clears it, else the step too. One already
    // in something (the world changed round it) is let move out.
    if long && ends(look.pos, look.yaw) && !ends(before, yaw0) {
        if !ends(look.pos, yaw0) {
            look.yaw = yaw0;
        } else {
            look.pos = before;
            look.yaw = yaw0;
            body.vel.x = 0.0;
            body.vel.z = 0.0;
        }
        stats.ends_held += 1;
    }
    let yaw_moved = look.yaw;
    if speed > 0.0 {
        stats.moving += 1;
        stats.blocked += res.blocked as u32;
    }
    let moved = Vec3::new(look.pos.x - before.x, 0.0, look.pos.z - before.z).length();
    crit.scramble = (crit.scramble - dt).max(0.0);
    if let Some((_, m)) = voxel_ground(store, look.pos.x, look.pos.z, look.pos.y - 0.05).filter(|_| body.on_ground) {
        stats.on_foliage += soft(m) as u32;
    }
    crit.brush = if far { 0.0 } else { crate::physics::brush(store, look.pos, body.half_w, body.height) };
    stats.in_brush += (crit.brush > 0.05) as u32;
    if speed > 0.1 && !heavy && !backing {
        let want = dir.x.atan2(dir.z) + std::f32::consts::PI;
        let r = if matches!(crit.mood, Mood::Flee | Mood::Chase) { FREE_TURN } else { SMALL_TURN };
        face(crit, &mut look.yaw, want, r, dt);
        turned = true;
    }
    // Standing in a display, turned the way it is told: a big body at
    // its own rate, a small one quickly.
    if let Some(super::display::Drive::Stay { face: Some(want) }) = shown.map(|o| o.drive) {
        if speed <= 0.1 {
            let r = if heavy || rate < FREE_TURN { rate } else { FREE_TURN * 0.5 };
            face(crit, &mut look.yaw, want, r, dt);
            turned = true;
        }
    }
    // Eating, turned to face what it is eating.
    if matches!(crit.mood, Mood::Eat | Mood::Watch) && speed <= 0.1 {
        face(crit, &mut look.yaw, crit.heading + std::f32::consts::PI, rate.min(FREE_TURN * 0.5), dt);
        turned = true;
    }
    // A zoo animal held at home turns to face the way its pen faces.
    if let Some(k) = kept {
        let pacing = matches!(k.lock, super::zoo::Lock::Free | super::zoo::Lock::Run | super::zoo::Lock::Act(Act::Walk));
        if !pacing && shown.is_none() && speed <= 0.1 {
            let r = if heavy || rate < FREE_TURN { rate } else { FREE_TURN * 0.5 };
            face(crit, &mut look.yaw, k.yaw, r, dt);
            turned = true;
        }
    }
    if !turned {
        crit.turn_v = 0.0;
    }
    // The same for the turns above: facing the way it walks, a display,
    // its food or its pen never swings the neck or tail into a trunk.
    if long && look.yaw != yaw_moved && ends(look.pos, look.yaw) && !ends(look.pos, yaw_moved) {
        look.yaw = yaw_moved;
        stats.ends_held += 1;
    }
    let spun = count_turning(crit, look.yaw - yaw0, look.pos, (reach_of[1] - reach_of[0]) * scale, dt, stats);
    if !afloat && !own.flying() {
        unstick(crit, speed, moved, spun, dt, insp.as_deref_mut(), stats);
    }
    if !w.slopes || afloat || far {
        crit.ground_lift = 0.0;
    } else if body.on_ground {
        let target = drawn_ground_lift(store, look.pos);
        crit.ground_lift += (target - crit.ground_lift) * (dt * 20.0).min(1.0);
    }
    crit.step_off *= (-dt / STEP_EASE_S).exp();
    look.lift = crit.ground_lift + crit.step_off;
    let moving = Vec3::new(body.vel.x, 0.0, body.vel.z).length();
    look.bob = if !p.hop && body.on_ground { (moving * 0.02) * (look.pos.x + look.pos.z).sin().abs() } else { 0.0 };
    if let (Some(a), Some(rig)) = (anim, models[look.model].rig.as_ref()) {
        look.bob = 0.0;
        // A climber's forefeet can be well above its middle on a face.
        let from_y = look.pos.y + 1.5 + climbs * 0.5;
        let ground = |x: f32, z: f32| voxel_ground(store, x, z, from_y).map(|g| g.0).or_else(|| super::terrain::far_ground(store, x, z));
        // Where a planted foot comes down: the ground under any brush, as
        // it is drawn, or to the voxel where it is too far off to tell.
        let seen = (look.pos - player).length() < FEET_M + 15.0 * body.height;
        let feet = |x: f32, z: f32| match firm_ground(store, x, z, from_y) {
            Some((gy, _)) if w.slopes && seen => Some(gy + drawn_ground_lift(store, Vec3::new(x, gy, z))),
            Some((gy, _)) => Some(gy),
            None => super::terrain::far_ground(store, x, z),
        };
        a.step(
            rig,
            models[look.model].voxel,
            &crate::anim::life::Input {
                dt,
                speed: moving,
                moving: !matches!(crit.mood, Mood::Idle | Mood::Eat | Mood::Watch),
                alarm: crit.mood == Mood::Flee,
                on_ground: body.on_ground,
                pos: look.pos,
                yaw: look.yaw,
                player,
                wary: if p.shy { p.wary } else { 0.0 },
                ground: &ground,
                water: water_surface(terrain, look.pos),
                hide: p.hiding,
                pivot: models[look.model].pivot,
                scale: morph.map_or(1.0, |m| m.scale),
                lift: look.lift,
                feet: Some(&feet),
            },
        );
        if let Some(out) = shown {
            let voxel = models[look.model].voxel * morph.map_or(1.0, |m| m.scale);
            let before = a.pose.clone();
            super::display::apply(rig, &mut a.pose, &out.pose, voxel);
            super::display::keep_up(rig, &before, &mut a.pose, &out.pose, voxel);
        }
        // An otter idling or asleep in the river drifts on its back with
        // the current, and rolls over as soon as it moves off.
        if let Some(f) = own.floater.as_deref_mut().filter(|_| sp.is_some_and(|s| s.beh.back_float)) {
            let want = if afloat && crit.mood == Mood::Idle { 1.0 } else { 0.0 };
            f.back += (want - f.back).clamp(-dt * 1.5, dt * 0.5);
            super::swim::back_pose(rig, &mut a.pose, f.back, look.pos.x * 3.0 + look.pos.z * 2.0);
        }
    }
}

/// Count snaps and spins (`Pathing::snaps`, `spins`) from how far a walker
/// turned this step, `turn` radians, and where it now stands.
fn count_turning(crit: &mut Critter, turn: f32, pos: Vec3, length: f32, dt: f32, stats: &mut Pathing) -> bool {
    let turn = crate::util::wrap_angle(turn).abs();
    if dt > 0.0 && turn / dt > SNAP_RAD_S {
        stats.snaps += 1;
    }
    let s = &mut crit.spin;
    if s.t == 0.0 {
        s.from = pos;
    }
    s.turned += turn;
    s.t += dt;
    let mut spun = false;
    if s.t >= SPIN_S {
        let got = Vec3::new(pos.x - s.from.x, 0.0, pos.z - s.from.z).length();
        if s.turned > SPIN_RAD && got < SPIN_M.max(length) {
            stats.spins += 1;
            spun = true;
        }
        *s = Spin::default();
    }
    spun
}

/// Seconds over which a walker's progress is judged (`unstick`).
const PROGRESS_S: f32 = 1.0;

/// Judge a walker's progress over about the last second, and do something
/// about it when it has been pushing without getting anywhere or has spun
/// round on the spot. The first time it takes a way well off to one side
/// and holds it, scrambling out if it is in a hole; the second time it
/// gives up what it was doing: a walk ends and it stands, and a flight, a
/// chase or a kill carried off takes another way.
fn unstick(crit: &mut Critter, speed: f32, moved: f32, spun: bool, dt: f32, insp: Option<&mut super::inspect::Inspect>, stats: &mut Pathing) {
    use std::f32::consts::{FRAC_PI_2, PI};
    let fade = (-dt / PROGRESS_S).exp();
    crit.meant = crit.meant * fade + speed * dt;
    crit.went = crit.went * fade + moved;
    let stuck = (crit.meant > 0.35 && crit.went < 0.2 * crit.meant) || spun;
    if !stuck {
        if crit.meant > 0.35 && crit.went > 0.6 * crit.meant {
            crit.trips = 0;
        }
        return;
    }
    stats.stuck += 1;
    crit.meant = 0.0;
    crit.went = 0.0;
    crit.trips += 1;
    let why = if crit.trips == 1 {
        let a = crit.heading + crit.side * FRAC_PI_2 * (1.0 + 0.5 * crit.rng.unit());
        crit.heading = a;
        crit.detour = Some((a, 1.5));
        crit.scramble = 3.0;
        "stuck: takes another way"
    } else {
        crit.trips = 0;
        crit.side = -crit.side;
        stats.gave_up += 1;
        if crit.mood == Mood::Walk {
            crit.detour = None;
            crit.mood = Mood::Idle;
            crit.timer = 1.5 + crit.rng.unit() * 2.0;
            "stuck twice: gives up and stands"
        } else {
            let a = crit.heading + crit.side * PI * (0.6 + 0.4 * crit.rng.unit());
            crit.heading = a;
            crit.detour = Some((a, 2.0));
            "stuck twice: another way entirely"
        }
    };
    if let Some(i) = insp {
        i.why(why.into());
    }
}

/// How hard a walker turns toward the way it wants to face: radians a
/// second for each radian it is off, up to its rate.
const TURN_GAIN: f32 = 7.0;
/// How quickly its turning speed follows that, per second: a turn starts
/// and ends over about a tenth of a second.
const TURN_EASE: f32 = 12.0;

/// Turn `yaw` toward `want` at up to `rate` radians a second, the turning
/// speed eased (`Critter::turn_v`) so it never snaps round.
fn face(crit: &mut Critter, yaw: &mut f32, want: f32, rate: f32, dt: f32) {
    let off = crate::util::wrap_angle(want - *yaw);
    let v = (off * TURN_GAIN).clamp(-rate, rate);
    crit.turn_v += (v - crit.turn_v) * (dt * TURN_EASE).min(1.0);
    let d = crit.turn_v * dt;
    *yaw += if d * off > 0.0 && d.abs() > off.abs() { off } else { d };
}

/// A footfall each stride on the ground, for the marks it leaves
/// (creatures/sign.rs): one print per stride, the hind foot coming
/// down in the front one's print the way a walking deer's does,
/// alternating left and right of the line.
fn footfall(crit: &mut Critter, flying: bool, body: &Body, look: &Look, sp: Option<&Species>, morph: Option<&crate::variety::Morph>, player: Vec3, steps: &mut Vec<super::sign::Step>) {
    if !body.on_ground || flying {
        return;
    }
    let d = look.pos - look.prev_pos;
    let moved = Vec3::new(d.x, 0.0, d.z).length();
    if moved < 1.0 {
        crit.walked += moved;
        let stride = (body.height * 0.75).clamp(0.25, 1.6);
        if crit.walked >= stride {
            crit.walked = 0.0;
            if (look.pos - player).length() < MARKS_M {
                crit.left = !crit.left;
                let fwd = Vec3::new(-look.yaw.sin(), 0.0, -look.yaw.cos());
                let across = Vec3::new(-fwd.z, 0.0, fwd.x) * body.half_w * 0.7 * if crit.left { 1.0 } else { -1.0 };
                let foot = sp.map_or(super::sign::Foot::Paw, |s| super::sign::Foot::of(&s.name, s.beh.fly_height > 0.0));
                steps.push(super::sign::Step {
                    pos: look.pos + across,
                    yaw: look.yaw,
                    foot,
                    height: body.height,
                    // Only the big ones shake the ground: the
                    // square root of height times breadth, 1 for
                    // an elephant.
                    weight: if super::trample::big(body.half_w, body.height) {
                        (body.height * body.half_w / 2.4).sqrt() * morph.map_or(1.0, |m| m.scale)
                    } else {
                        0.0
                    },
                });
                // Now and then a grazer leaves droppings.
                let at = look.pos.x.to_bits() ^ look.pos.z.to_bits().rotate_left(13);
                if sp.is_some_and(|s| s.hunts.is_empty()) && crate::world::noise::hash32(at) % 90 == 0 {
                    steps.push(super::sign::Step {
                        pos: look.pos,
                        yaw: look.yaw,
                        foot: super::sign::Foot::Dung,
                        height: body.height,
                        weight: 0.0,
                    });
                }
            }
        }
    }
}

/// A hop or flight under way (`Critter::air`): along its arc, up over the
/// ground between and down onto the spot, landing at the end.
#[allow(clippy::too_many_arguments)]
fn fly_on(flusher: &mut Flusher, crit: &mut Critter, body: &mut Body, look: &mut Look, anim: Option<&mut crate::anim::Anim>, models: &[Model], terrain: &Terrain, dt: f32, stats: &mut Pathing) {
    let Some(mut a) = flusher.air else { return };
    a.t = (a.t + dt / a.dur).min(1.0);
    let t = a.t;
    let (flat, way) = a.over();
    // Up over the ground between, then down onto the spot.
    let under = terrain.surface(flat.x, flat.z).unwrap_or(flat.y);
    let ease = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let arc = ease(t / 0.35) * ease((1.0 - t) / 0.45);
    let y = (flat.y.max(under * arc + flat.y * (1.0 - arc)) + a.height * arc).max(under.min(flat.y + a.height));
    look.pos = Vec3::new(flat.x, y, flat.z);
    look.yaw = crate::util::turn_toward(look.yaw, way.x.atan2(way.z) + std::f32::consts::PI, (dt * 4.0).min(1.0));
    body.vel = Vec3::ZERO;
    stats.flying_steps += 1;
    if t >= 1.0 {
        flusher.air = None;
        crit.mood = Mood::Idle;
        crit.timer = 3.0 + crit.rng.unit() * 3.0;
    } else {
        flusher.air = Some(a);
    }
    if let (Some(an), Some(rig)) = (anim, models[look.model].rig.as_ref()) {
        let vel = (look.pos - look.prev_pos) / dt.max(1e-4);
        an.step_flight(
            rig,
            models[look.model].voxel,
            &crate::anim::flight::Input {
                dt,
                vel,
                yaw: look.yaw,
                perched: t > 0.97,
                landing: t > 0.8,
                cling: false,
                afloat: false,
            },
        );
    }
}

/// A burrower down its hole stays there while the danger is near (`near`),
/// then comes up again at the mouth and looks about. True while it is
/// still down.
fn down_the_hole(burrow: &mut Burrow, crit: &mut Critter, body: &mut Body, look: &mut Look, terrain: &Terrain, near: bool, dt: f32) -> bool {
    let home = *burrow.home.get_or_insert(look.pos);
    if burrow.under > 0.0 {
        burrow.under -= dt;
        if burrow.under <= 0.0 && near {
            burrow.under = 2.0 + crit.rng.unit() * 4.0;
        }
        if burrow.under > 0.0 {
            look.pos = home - Vec3::Y * (body.height * 3.0 + 0.6);
            look.prev_pos = look.pos;
            body.vel = Vec3::ZERO;
            return true;
        }
        let up = terrain.surface(home.x, home.z).unwrap_or(home.y);
        look.pos = Vec3::new(home.x, up, home.z);
        look.prev_pos = look.pos;
        crit.mood = Mood::Idle;
        crit.alarm = 0.0;
        crit.timer = 3.0 + crit.rng.unit() * 4.0;
    }
    false
}

/// Waders keep to the water's edge: one that strays more than a few
/// metres heads for the water, and one standing idle well inland sets off
/// for it.
fn keep_to_the_edge(p: &Percept, crit: &mut Critter, stats: &mut Pathing) {
    if let Some(here) = p.water {
        stats.wader_steps += 1;
        stats.wader_by_water += (here <= 4.0) as u32;
        // Drawn back to the bank: a wader that strays
        // more than a few metres heads for the water, and
        // one standing idle well inland sets off for it.
        if here > 8.0 && crit.mood == Mood::Idle {
            crit.mood = Mood::Walk;
            crit.timer = crit.timer.max(4.0);
        }
        if here > 3.0 && crit.mood == Mood::Walk {
            let mut best = (here, crit.heading);
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::TAU / 8.0;
                let q = p.pos + Vec3::new(a.sin(), 0.0, a.cos()) * 4.0;
                let v = p.land.shore_dist(q.x, q.z).unwrap_or(f32::MAX);
                if v < best.0 {
                    best = (v, a);
                }
            }
            crit.heading = best.1;
        }
    }
}

/// Chasing prey and taking it, walking to a kill lying on the ground and
/// eating it, and putting a carried kill down to eat (creatures/carry.rs,
/// carcass.rs). `Percept::prey` and `food` are the nearest of each it could
/// go for. A catch and a mouthful go on `intent`.
fn hunt_and_feed(p: &Percept, crit: &mut Critter, own: &mut Own, life: Option<&mut crate::anim::life::Life>, mut insp: Option<&mut super::inspect::Inspect>, intent: &mut Intent) {
    crit.held = false;
    let part = own.hunter.as_ref().and_then(|h| h.part);
    if let Some(part) = part.filter(|_| !p.hides && !matches!(crit.mood, Mood::Flee | Mood::Feed)) {
        play_part(p, part, crit, own, life, insp, intent);
        return;
    }
    // Chase prey, unless something is being run from.
    if p.hides || crit.mood == Mood::Flee {
        // Hiding or running, not hunting.
    } else if crit.mood == Mood::Eat {
        // Head down over the carcass until it is picked clean or it
        // has had its fill (`crit.timer`).
        match p.meal {
            // Driven off it: away a little and back later, if there is
            // anything left.
            Some(_) if p.rival.is_some() => {
                let from = p.pos - p.rival.unwrap_or(p.pos);
                crit.mood = Mood::Walk;
                crit.heading = from.x.atan2(from.z);
                crit.timer = 6.0;
                own.set_meal(None);
                own.set_fed(DRIVEN_OFF_S);
                if let Some(i) = insp.as_deref_mut() {
                    i.why("walk: driven off its kill".into());
                }
                if lur_base::knob::VG_CATCH_M.is_set() {
                    eprintln!("VG_CATCH: driven off a kill at {:.1},{:.1},{:.1}", p.pos.x, p.pos.y, p.pos.z);
                }
            }
            Some((at, m)) if crit.timer > 0.0 => {
                let to = at - p.pos;
                crit.heading = to.x.atan2(to.z);
                intent.bite = Some((m, crit.rng.unit()));
            }
            _ => {
                crit.mood = Mood::Walk;
                own.set_meal(None);
                crit.timer = 2.0 + crit.rng.unit() * 3.0;
            }
        }
    } else if let Some((d, pp, pe)) = p.prey.filter(|q| p.food.is_none_or(|f| q.0 < f.0)) {
        if crit.mood != Mood::Flee {
            let to = pp - p.pos;
            if let Some(i) = insp.as_deref_mut() {
                i.target = Some(format!("prey {d:.0} m"));
                if crit.mood != Mood::Chase {
                    i.why(format!("chase: prey at {d:.0} m"));
                }
            }
            crit.mood = Mood::Chase;
            crit.heading = to.x.atan2(to.z);
            crit.timer = crit.timer.max(0.6);
            seize(p, crit, own, insp, intent, pp, pe);
        }
    } else if let Some(at) = p.smell_to.filter(|_| matches!(crit.mood, Mood::Walk | Mood::Idle) && p.drowsy < super::diel::ABOUT) {
        // The smell of a kill out of sight: up and toward it at a walk,
        // until it can see it (`food`).
        let to = at - p.pos;
        crit.heading = to.x.atan2(to.z);
        if let Some(i) = insp.as_deref_mut() {
            i.target = Some(format!("carrion smell {:.0} m", to.with_y(0.0).length()));
            if crit.mood != Mood::Walk {
                i.why("walk: smells carrion".into());
            }
        }
        crit.mood = Mood::Walk;
        crit.timer = crit.timer.max(0.6);
    } else if let Some((d, at, ce)) = p.food {
        // A kill lying on the ground: it makes for it at a walk and
        // eats when its mouth is over it.
        let to = at - p.pos;
        crit.heading = to.x.atan2(to.z);
        if let Some(i) = insp.as_deref_mut() {
            i.target = Some(format!("carcass {d:.0} m"));
            if !matches!(crit.mood, Mood::Walk | Mood::Eat) {
                i.why(format!("walk: carcass at {d:.0} m"));
            }
        }
        if d < p.snout.max(0.2) + 0.4 {
            if lur_base::knob::VG_CATCH_M.is_set() {
                eprintln!("VG_CATCH: eating a found kill at {:.1},{:.1},{:.1}", p.pos.x, p.pos.y, p.pos.z);
            }
            crit.mood = Mood::Eat;
            own.set_meal(Some(ce));
            crit.timer = super::carry::EAT_S;
            own.set_fed(super::carry::FULL_S);
        } else {
            crit.mood = Mood::Walk;
            crit.timer = crit.timer.max(0.6);
        }
    }
    if crit.mood == Mood::Feed && own.fed() <= 0.0 {
        // Carried far enough: it puts the kill down where it stands
        // (carry.rs lets go when the mood changes) and eats it, and is
        // not hungry again for a while after.
        if lur_base::knob::VG_CATCH_M.is_set() {
            eprintln!("VG_CATCH: eating at {:.1},{:.1},{:.1}", p.pos.x, p.pos.y, p.pos.z);
        }
        crit.mood = Mood::Eat;
        crit.timer = super::carry::EAT_S;
        own.set_fed(super::carry::FULL_S);
    }
}

/// How near its prey a hunter has to be to have it, metres.
fn grab_m(height: f32) -> f32 {
    super::carry::catch_m().max(height * 0.6)
}

/// Chasing small prey `e` that is at `at`: take it if it is in reach, or
/// spring the last of the way (pounce.rs).
fn seize(p: &Percept, crit: &mut Critter, own: &mut Own, insp: Option<&mut super::inspect::Inspect>, intent: &mut Intent, at: Vec3, e: hecs::Entity) {
    if !p.on_ground {
        return;
    }
    let grab = grab_m(p.height);
    // In the predator's mouth from here (creatures/carry.rs).
    if (at - p.pos).with_y(0.0).length() < grab {
        if let Some(i) = insp {
            i.why("kill: caught, carrying it off".into());
        }
        intent.caught = Some(e);
        crit.mood = Mood::Feed;
        own.set_meal(Some(e));
        own.set_fed(super::carry::CARRY_S);
        // A second over, so the carry runs out on `fed` and not on the
        // timer, which would have it pick something else to do and walk off.
        crit.timer = super::carry::CARRY_S + 1.0;
    } else {
        spring_at(p, crit, own, at, e, false, grab);
    }
}

/// Leap at `e`, if this animal leaps and `at` is within its leap.
fn spring_at(p: &Percept, crit: &Critter, own: &mut Own, at: Vec3, e: hecs::Entity, big: bool, grab: f32) {
    let reach = p.sp.map_or(0.0, |s| s.beh.pounce);
    if reach <= 0.0 || crit.far || p.afloat || !p.on_ground {
        return;
    }
    if let Some(h) = own.hunter.as_deref_mut().filter(|h| h.rest <= 0.0 && h.spring.is_none()) {
        if super::pounce::can(reach, grab, p.pos, p.yaw, at) {
            h.spring = Some(super::pounce::Spring::at(e, big, grab));
        }
    }
}

/// How near its place a hunter has to be to be in it, metres.
const IN_PLACE_M: f32 = 0.45;
/// A bitten animal's run is this much slower when it is about to go down.
const LAMED: f32 = 0.45;

/// Do what its pack has given it to do (pack.rs) in place of choosing.
fn play_part(p: &Percept, part: super::pack::Part, crit: &mut Critter, own: &mut Own, life: Option<&mut crate::anim::life::Life>, insp: Option<&mut super::inspect::Inspect>, intent: &mut Intent) {
    use super::pack::Job;
    let (to, face) = (part.to - p.pos, part.face - p.pos);
    let d = to.with_y(0.0).length();
    let was = crit.mood;
    crit.pace = part.pace;
    // How far off its place it lets itself be before it moves again.
    let slack = |moving: bool, near: f32, far: f32| if moving { near } else { far };
    let go = |crit: &mut Critter| {
        crit.mood = Mood::Stalk;
        crit.heading = to.x.atan2(to.z);
        crit.timer = crit.timer.clamp(0.6, 2.0);
    };
    let watch = |crit: &mut Critter| {
        crit.mood = Mood::Watch;
        crit.heading = face.x.atan2(face.z);
        crit.timer = crit.timer.clamp(0.6, 2.0);
    };
    match part.job {
        Job::Stalk => {
            if d > slack(was == Mood::Stalk, IN_PLACE_M, 1.2 + p.height) {
                go(crit);
            } else {
                watch(crit);
            }
        }
        Job::Rush => {
            crit.mood = Mood::Chase;
            crit.timer = crit.timer.max(0.6);
            crit.heading = to.x.atan2(to.z);
            if let Some(e) = part.at {
                // Near it, straight at it rather than at where it is going.
                if face.with_y(0.0).length() < 4.0 {
                    crit.heading = face.x.atan2(face.z);
                }
                seize(p, crit, own, None, intent, part.face, e);
            }
        }
        Job::Strike => {
            crit.mood = Mood::Chase;
            crit.timer = crit.timer.max(0.6);
            crit.heading = to.x.atan2(to.z);
            if let Some(e) = part.at.filter(|_| p.on_ground) {
                if d < part.reach {
                    if own.hunter.as_ref().is_some_and(|h| h.rest <= 0.0) {
                        intent.struck = Some(e);
                        if let Some(h) = own.hunter.as_deref_mut() {
                            h.rest = crate::util::lerp_range(super::pounce::BITE_REST_S, crit.rng.unit());
                        }
                    }
                } else {
                    spring_at(p, crit, own, part.to, e, true, part.reach);
                }
            }
        }
        Job::Eat => {
            if d > slack(was != Mood::Eat, IN_PLACE_M, 0.9 + p.height * 0.3) {
                go(crit);
            } else {
                crit.mood = Mood::Eat;
                crit.heading = face.x.atan2(face.z);
                crit.timer = 1.0;
                own.set_meal(part.at);
                own.set_fed(super::carry::FULL_S);
                if let Some(m) = part.at {
                    intent.bite = Some((m, crit.rng.unit()));
                }
            }
        }
        Job::Loiter => {
            crit.held = true;
            // Having come to its place it takes its ease there, and is let
            // shift about a little.
            if d > slack(was == Mood::Stalk, IN_PLACE_M + 0.3, 2.5 + p.height) {
                go(crit);
            } else if was.busy() {
                crit.mood = Mood::Idle;
                crit.heading = face.x.atan2(face.z);
                let r = crit.rng.unit();
                crit.timer = 12.0 + 25.0 * crit.rng.unit();
                if let Some(l) = life {
                    l.act = if r < 0.45 { Act::Lie } else if r < 0.6 { Act::Look } else { Act::Stand };
                }
            }
        }
    }
    if let Some(i) = insp {
        i.target = Some(format!("{:?} {d:.0} m", part.job));
        if crit.mood != was {
            i.why(format!("{}: {:?} with its pack", crit.mood.name(), part.job));
        }
    }
}

/// A burrower, startled, runs for the hole; otherwise it never wanders far
/// from it. True once it is at the mouth and going down, with how long it
/// will stay under already drawn; `locomote` puts the body there.
fn run_for_the_hole(p: &Percept, crit: &mut Critter, burrow: Option<&mut Burrow>) -> bool {
    if let Some((burrow, home)) = burrow.and_then(|b| b.home.map(|h| (b, h))) {
        let to = home - p.pos;
        let d = Vec3::new(to.x, 0.0, to.z).length();
        if crit.mood == Mood::Flee {
            if d < 0.8 {
                burrow.under = 8.0 + crit.rng.unit() * 12.0;
                return true;
            }
            crit.heading = to.x.atan2(to.z);
            crit.timer = crit.timer.max(0.5);
        } else if d > BURROW_LEASH_M && crit.mood == Mood::Walk {
            crit.heading = to.x.atan2(to.z);
        }
    }
    false
}

/// Held by the zoo (zoo.rs): at home doing what its row says, pacing its
/// line, or free within its leash. `pos` is where it stands.
fn zoo_hold(k: &mut super::zoo::Kept, crit: &mut Critter, pos: Vec3, life: Option<&mut crate::anim::life::Life>) {
    use super::zoo::Lock;
    let to_xz = |q: Vec3| Vec3::new(q.x - pos.x, 0.0, q.z - pos.z);
    let home = to_xz(k.home);
    crit.alarm = 0.0;
    match k.lock {
        Lock::Free => {
            if matches!(crit.mood, Mood::Flee | Mood::Chase | Mood::Feed | Mood::Eat) {
                crit.mood = Mood::Walk;
            }
            if home.length() > k.leash.max(1.0) {
                if crit.mood == Mood::Idle {
                    crit.mood = Mood::Walk;
                    crit.timer = crit.timer.max(2.0);
                    if let Some(l) = life {
                        l.act = Act::Walk;
                    }
                }
                crit.heading = home.x.atan2(home.z);
            }
        }
        Lock::Act(Act::Walk) | Lock::Run => {
            let goal = to_xz(if k.outward { k.to } else { k.home });
            if goal.length() < 0.8 {
                k.outward = !k.outward;
            }
            crit.mood = if k.lock == Lock::Run { Mood::Flee } else { Mood::Walk };
            crit.heading = goal.x.atan2(goal.z);
            crit.timer = 1.0;
            if let Some(l) = life {
                l.act = Act::Walk;
            }
        }
        Lock::Act(_) | Lock::Display(_) => {
            let act = match k.lock {
                Lock::Act(a) => a,
                _ => Act::Stand,
            };
            crit.timer = 1.0;
            if home.length() > 0.4 {
                crit.mood = Mood::Walk;
                crit.heading = home.x.atan2(home.z);
            } else {
                crit.mood = Mood::Idle;
                if let Some(l) = life {
                    l.act = act;
                }
            }
        }
    }
}

/// A big animal walks through low brush: the shrubs on its line are
/// flattened (creatures/trample.rs; their bases go to `crush`) and it
/// does not steer round them. True only while a shrub ahead is one
/// `Trample::flatten` will take down (`trample::standing`), so it never
/// holds its line into something that stays.
#[allow(clippy::too_many_arguments)]
fn crush_ahead(crit: &Critter, body: &Body, look: &Look, morph: Option<&crate::variety::Morph>, models: &[Model], terrain: &Terrain, plants: &super::plants::Flora, speed: f32, crush: &mut Vec<Vec3>) -> bool {
    let store = terrain.store;
    let mut crushing = false;
    let reach = (0.8 + speed * 0.45).clamp(1.2, 3.5);
    let tall = super::trample::shoulder(body.height);
    let sh = super::crowd::Shape::of_walker(look, body, models, morph);
    let way = glam::Vec2::new(crit.heading.sin(), crit.heading.cos());
    // The end of its spine toward where it is going, run on by the
    // distance it looks ahead.
    let (tip, tail) = if (sh.a - sh.mid()).dot(way) >= 0.0 { (sh.a, sh.b) } else { (sh.b, sh.a) };
    let path = super::crowd::Shape {
        a: tail,
        b: tip + way * reach,
        ..sh
    };
    let mid = path.mid();
    for p in plants.near(mid.x, mid.y, path.bound() + super::trample::TALL_M, None) {
        if p.height > tall || p.trunk > super::trample::TRUNK_M || (p.pos.y - look.pos.y).abs() > 1.0 {
            continue;
        }
        let q = glam::Vec2::new(p.pos.x, p.pos.z);
        if path.spine_dist(q) > sh.r + p.crown * 0.6 {
            continue;
        }
        let bark = super::trample::bark_of(terrain.land.map(|l| l.lib()), p.plant);
        if !super::trample::standing(store, p.pos, p.height, p.crown, bark) {
            continue;
        }
        crush.push(p.pos);
        // Only a shrub ahead of the body is a reason to keep the
        // line: one already under it is being walked off.
        crushing |= (q - tip).dot(way) > -sh.r;
    }
    crushing
}

/// How many ways round `steer_round` scores, evenly round the circle.
const WAYS: usize = 16;
/// Seconds a walker holds a way it chose before it looks again, the
/// shortest and the longest: long enough that two ways round a trunk
/// scoring alike do not swap every step.
const HOLD_S: [f32; 2] = [0.6, 1.0];

/// Steer round trunks, walls, drops, water and brush. If the way it wants
/// (`crit.heading`, which what it is doing sets) is not clear, it scores
/// `WAYS` headings: toward the way it wants, less for brush, a little more
/// for the way it already faces and the side it last went round. The
/// winner is held for `HOLD_S` (`crit.detour`), even while a hunt or a
/// herd re-aims it every step, until the way it wants is clear again. Past
/// full detail (`far`) it reads the generator's ground. `crushing` holds
/// its line into a shrub that is being trampled. A long body also asks
/// `ends` (`ends_hit` for its feet and facing) whether its head or tail
/// would be in a trunk, a wall or a cliff once it had walked that far, so
/// it turns before its head is in the trunk, not after.
#[allow(clippy::too_many_arguments)]
fn steer_round(crit: &mut Critter, body: &Body, look: &Look, mut insp: Option<&mut super::inspect::Inspect>, terrain: &Terrain, plants: &super::plants::Flora, speed: f32, ends: Option<&dyn Fn(Vec3, f32) -> bool>, far: bool, crushing: bool, wades: bool, swims: bool, climbs: f32, dt: f32, stats: &mut Pathing) {
    use std::f32::consts::{PI, TAU};
    let wrap = crate::util::wrap_angle;
    let sea = terrain.sea;
    let reach = (0.8 + speed * 0.45).clamp(1.2, 3.5);
    // The collision box is a square the width of the body; a long
    // animal's head and rump reach past it, so look wider -- but only
    // half as wide again, or a giraffe treats itself as a three-metre
    // blob and finds every village and wood impassable.
    let wide = body.half_w.max((body.height * 0.35).min(body.half_w * 1.5));
    // Anything will wade to about a third of its own height, so a
    // rabbit keeps to the edge and an elephant crosses a channel;
    // waders go deeper still, and swimmers over their heads.
    let wade_m = (body.height * 0.35).max(0.3).max(if wades { 0.6 } else { 0.0 });
    let water_line = sea - (wade_m - 0.2).max(0.0);
    let max_depth = if swims { f32::INFINITY } else { wade_m };
    // The probes cast, kept for the inspector's world lines.
    let probed = std::cell::RefCell::new(Vec::new());
    let inspected = insp.is_some();
    let step = if crit.scramble > 0.0 { SCRAMBLE_M.max(step_of(body.height)) } else { step_of(body.height) };
    let probe_up = |a: f32, reach: f32, wide: f32, step: f32| {
        let d = Vec3::new(a.sin(), 0.0, a.cos());
        let w = if far {
            if far_walkable(terrain, plants, look.pos, d, reach + body.half_w, body.half_w, water_line, max_depth, climbs) {
                Way::Clear
            } else {
                Way::Blocked
            }
        } else {
            match way(terrain, look.pos, d, reach, wide, body.height, step, water_line, max_depth, climbs) {
                Way::Blocked => Way::Blocked,
                _ if ends.is_some_and(|hit| hit(look.pos + d * reach, a + PI)) => Way::Blocked,
                w => w,
            }
        };
        if inspected {
            probed.borrow_mut().push((a, reach, w != Way::Blocked));
        }
        w
    };
    let probe = |a: f32, reach: f32, wide: f32| probe_up(a, reach, wide, step);
    let want = crit.heading;
    let mut chosen = None;
    // Holding a way it chose: back to the way it wants once that is clear,
    // a fresh look once the hold runs out or the held way shuts.
    if let Some((h, left)) = crit.detour.take() {
        let left = left - dt;
        let back = crushing || (wrap(h - want).abs() > 0.01 && probe(want, reach, wide) == Way::Clear);
        if !back && left > 0.0 && probe(h, reach, wide) != Way::Blocked {
            crit.detour = Some((h, left));
            chosen = Some(h);
        }
    }
    if chosen.is_none() && !crushing {
        let ahead = probe(want, reach, wide);
        if ahead != Way::Clear {
            stats.turned += 1;
            let facing = look.yaw - PI;
            let mut best: Option<(f32, f32)> = None;
            for k in 0..WAYS {
                let off = wrap(k as f32 * TAU / WAYS as f32);
                let a = want + off;
                let mut w = if k == 0 { ahead } else { probe(a, reach, wide) };
                // Straight ahead, a gap its body fits through but its wider
                // look does not (`wide`): it squeezes through, at a cost.
                let mut squeeze = 0.0;
                if k == 0 && w == Way::Blocked && wide > body.half_w {
                    w = probe(a, reach, body.half_w);
                    squeeze = SQUEEZE_COST;
                }
                if w == Way::Blocked {
                    continue;
                }
                let score = off.cos() - squeeze - if w == Way::Brush { BRUSH_COST } else { 0.0 } + 0.15 * wrap(a - facing).cos() + if off * crit.side > 0.0 { 0.1 } else { 0.0 };
                if best.is_none_or(|b| score > b.0) {
                    best = Some((score, a));
                }
            }
            let mut found = best.map(|b| b.1);
            let mut scramble = false;
            if found.is_none() {
                // Nothing clear at arm's length. Try again at half the
                // reach and the body's own width: an animal that has
                // walked into a gap between two trees can creep out of
                // it instead of spinning on the spot.
                'tight: for k in 1..=9 {
                    for s in [crit.side, -crit.side] {
                        let a = want + s * k as f32 * 0.35;
                        if probe(a, reach * 0.5, body.half_w) != Way::Blocked {
                            found = Some(a);
                            break 'tight;
                        }
                    }
                }
            }
            if found.is_none() && !far && climbs == 0.0 && step < SCRAMBLE_M {
                // Still nothing: in a hole. The nearest way up a ledge it
                // can scramble.
                found = (0..WAYS).map(|k| want + wrap(k as f32 * TAU / WAYS as f32)).find(|&a| probe_up(a, reach * 0.5, body.half_w, SCRAMBLE_M) != Way::Blocked);
                scramble = found.is_some();
            }
            match found {
                Some(a) => {
                    let off = wrap(a - want);
                    if off.abs() > 0.01 {
                        crit.side = off.signum();
                    }
                    crit.detour = Some((a, HOLD_S[0] + crit.rng.unit() * (HOLD_S[1] - HOLD_S[0])));
                    if scramble {
                        crit.scramble = 3.0;
                    }
                    chosen = Some(a);
                }
                // Boxed in: stop, face back the way it came, think
                // again. It keeps turning the same way while it is
                // stuck, so it works round whatever has it rather than
                // flipping end for end every frame.
                None => {
                    crit.detour = None;
                    crit.heading += crit.side * (2.0 + crit.rng.unit() * 0.6);
                    if crit.mood == Mood::Walk {
                        crit.mood = Mood::Idle;
                        crit.timer = 0.8 + crit.rng.unit() * 1.5;
                        if let Some(i) = insp.as_deref_mut() {
                            i.why("idle: boxed in, every probe blocked".into());
                        }
                    }
                }
            }
        }
    }
    if let Some(a) = chosen {
        crit.heading = a;
    }
    if let Some(i) = insp.as_deref_mut() {
        i.probes = probed.into_inner();
    }
}

/// The water surface standing at `pos`: a river or lake if there is one over
/// the ground here, else the sea where the ground is below it. None on dry
/// land. A drinking animal lowers its mouth to this rather than to the bed.
fn water_surface(terrain: &Terrain, pos: Vec3) -> Option<f32> {
    if let Some((level, _)) = terrain.inland_water(pos.x, pos.z) {
        return Some(level);
    }
    let sea = terrain.sea_at(pos.x, pos.z);
    (pos.y < sea).then_some(sea)
}

/// How thirsty animals are at `hour`: 1 at dawn and dusk, falling to 0.3
/// two and a half hours either side, so at midday and in the middle of the
/// night too (world/clock.rs: day from 5.2 to 18.8). The share of planned
/// drinks they keep, and what sends a herd to water (roam.rs).
pub(crate) fn thirst(hour: f32) -> f32 {
    let off = |edge: f32| {
        let x = (hour - edge).rem_euclid(24.0);
        x.min(24.0 - x)
    };
    let from_end = off(crate::world::clock::dawn()).min(off(crate::world::clock::dusk()));
    1.0 - 0.7 * (from_end / 2.5).clamp(0.0, 1.0)
}

/// Whether `hour` is between first and last light today (world/clock.rs).
pub(crate) fn daytime(hour: f32) -> bool {
    let (dawn, dusk) = (crate::world::clock::dawn(), crate::world::clock::dusk());
    if dawn <= dusk {
        hour >= dawn && hour < dusk
    } else {
        hour >= dawn || hour < dusk
    }
}

/// How fast a startled walker flies when its species names no `fly_speed`,
/// metres a second.
const FLY_SPEED: f32 = 6.5;

/// Where a startled flier goes: 25-50 m away, further for a fast one (a
/// giant pterosaur would be down again before it was up), roughly away from
/// the threat, onto dry open ground (by the water for a wader).
fn take_wing(terrain: &Terrain, from: Vec3, heading: f32, wades: bool, height: f32, speed: f32, rng: &mut Rng) -> Option<Air> {
    // Under a roof the flight would arc over the land laid on top of it, so
    // it goes on foot (#377).
    if terrain.roof(from).is_some() {
        return None;
    }
    let mut best: Option<(f32, Vec3)> = None;
    let far = (speed / FLY_SPEED).max(1.0).powf(1.4);
    for k in 0..24 {
        // Nowhere to land out there (or the land isn't loaded): nearer.
        let near = if k < 12 { 1.0 } else { 0.5 };
        if k == 12 && (best.is_some() || far <= 1.0) {
            break;
        }
        let a = heading + (rng.unit() - 0.5) * 1.6;
        let r = (25.0 + rng.unit() * 25.0) * (far * near).max(1.0);
        let (x, z) = (from.x + a.sin() * r, from.z + a.cos() * r);
        if !terrain.inside(x, z, 8.0) {
            continue;
        }
        let Some((gy, m)) = terrain.ground(x, z, terrain.store.top_m()) else {
            continue;
        };
        if gy < terrain.sea + 0.4 || crate::mesh::sprites::leafy(m) || water_voxel(m) || terrain.height(x, z).is_some_and(|h| (h - gy).abs() > 1.0) {
            continue;
        }
        let score = if wades { terrain.shore_dist(x, z).unwrap_or(0.0) } else { 0.0 };
        if wades && score > 5.0 {
            continue;
        }
        if best.is_none_or(|b| score < b.0) {
            best = Some((score, Vec3::new(x, gy + 0.01, z)));
        }
    }
    let (_, to) = best?;
    let dist = (to - from).with_y(0.0).length();
    Some(Air {
        from,
        via: from + Vec3::new(heading.sin(), 0.0, heading.cos()) * dist * 0.4 + Vec3::Y * (to.y - from.y) * 0.5,
        to,
        t: 0.0,
        // Slower over the takeoff and the landing (`Air::along`).
        dur: (dist / (speed * (1.0 - 0.5 * (TAKEOFF + LANDING)))).max(3.0),
        height: height.max(3.0),
    })
}

#[cfg(test)]
mod thirst_tests {
    use super::thirst;
    use crate::world::clock::{dawn, dusk};

    #[test]
    fn thirst_peaks_at_dawn_and_dusk_and_not_through_the_night() {
        assert!((thirst(dawn()) - 1.0).abs() < 1e-4);
        assert!((thirst(dusk()) - 1.0).abs() < 1e-4);
        assert!((thirst(12.0) - 0.3).abs() < 1e-4, "midday");
        assert!((thirst(0.0) - 0.3).abs() < 1e-4, "midnight");
        assert!(thirst(dusk() + 3.0) < 0.75, "a herd beds down rather than walking to water all night");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creatures::movers::Bench;
    use crate::creatures::startle::Threat;
    use crate::ride::Mode;

    /// A startled flier crosses at its species' speed, never backs up, and
    /// is slow at both ends; a fast one goes further than a slow one.
    #[test]
    fn a_startled_flier_goes_at_its_own_speed() {
        let store = flat(24);
        let terrain = Terrain {
            store: &store,
            land: None,
            sea: -100.0,
        };
        let from = Vec3::new(95.0, 1.0, 4.0);
        let mut far = Vec::new();
        for speed in [FLY_SPEED, 16.0] {
            let mut rng = Rng::walker(5);
            let Some(mut a) = take_wing(&terrain, from, 0.0, false, 10.0, speed, &mut rng) else { panic!("nowhere to land at {speed} m/s") };
            let dt = 1.0 / 60.0;
            let (mut at, mut fastest, mut last) = (from, 0.0f32, 0.0f32);
            let mut first = None;
            while a.t < 1.0 {
                a.t = (a.t + dt / a.dur).min(1.0);
                let (p, _) = a.over();
                last = (p - at).with_y(0.0).length() / dt;
                first.get_or_insert(last);
                fastest = fastest.max(last);
                at = p;
            }
            assert!(at.distance(a.to) < 0.01, "it came down at {at}, not {}", a.to);
            assert!(fastest > speed * 0.8 && fastest < speed * 1.5, "{fastest} m/s, not {speed}");
            assert!(first.unwrap() < speed * 0.2 && last < speed * 0.2, "off at {first:?}, down at {last}");
            far.push((a.to - from).length());
        }
        assert!(far[1] >= far[0], "{far:?}");
    }

    /// Midday is day and midnight is not, whatever the world's latitude
    /// does to first and last light.
    #[test]
    fn daytime_midday_not_midnight() {
        assert!(daytime(12.0));
        assert!(!daytime(0.0));
    }

    /// A hungry fox smells a kill 48 m off on the live grid and is pointed
    /// at the carcass itself; where the smell lingers with the carcass gone
    /// it is not; a deer beside the kill is turned away from it.
    #[test]
    fn carrion_is_smelt_where_a_kill_lies_and_skirted() {
        use super::super::carcass::Carcass;
        use super::super::tests::sp;
        // 0 rabbit, 1 fox hunting rabbits.
        let species = vec![sp("rabbit", None, vec![], vec![]), sp("fox", None, vec![0], vec![])];
        let kill = Vec3::new(148.0, 0.0, 100.0);
        let mut live = Live::new(300.0);
        live.count(LiveChan::Carrion, kill, 1.0);
        let _ = live.due(crate::world::live::TICK_S);
        live.tick(glam::Vec2::ZERO);
        let mut world = hecs::World::new();
        let c = world.spawn((
            Creature::of(0),
            Carcass {
                meat: 10.0,
                full: 10.0,
                big: false,
                at: kill,
                bones: false,
                struck: None,
            },
        ));
        let mut found = Vec::new();
        let fox_at = Vec3::new(100.0, 0.0, 100.0);
        let near = super::super::near::Nearby::of(&world, 1.0 / 60.0);
        assert_eq!(smell_carrion(&live, &near, &mut found, &species[1], fox_at), Some(kill), "follows the smell to the kill");
        let _ = world.despawn(c);
        let near = super::super::near::Nearby::of(&world, 1.0 / 60.0);
        assert_eq!(smell_carrion(&live, &near, &mut found, &species[1], fox_at), None, "the smell of a kill that is gone");
        let away = skirt_kill(&live, kill + Vec3::new(-12.0, 0.0, 0.0)).expect("beside the kill");
        assert!(away.x < -0.9, "turned away from the kill: {away}");
        assert!(skirt_kill(&live, kill + Vec3::new(-60.0, 0.0, 0.0)).is_none(), "far from it");
    }

    /// A flat world of solid ground 1 m thick, 40 m on a side. Its chunks
    /// are loaded first: `Store::set` drops a voxel in a chunk that is not,
    /// and an unloaded chunk reads as solid.
    fn flat_store() -> crate::world::store::Store {
        flat(5)
    }

    /// Flat ground out to chunk `far` each way from a chunk short of the origin.
    fn flat(far: i32) -> crate::world::store::Store {
        // A wide field is loaded up to the sky, for a search from the top.
        let (end, tall) = if far == 5 { (168, 2) } else { (far * 32, 16) };
        let mut store = crate::world::store::Store::default();
        for cx in -1..=far {
            for cz in -1..=far {
                store.insert_column(cx, cz, tall, 0, Vec::new());
            }
        }
        for vx in -8..end {
            for vz in -8..end {
                for vy in 0..4 {
                    store.set(vx, vy, vz, 1);
                }
            }
        }
        store
    }

    /// A long body (half_w 1, 4 m tall, 12 m from snout to tail) with its
    /// feet at x 14, z 10 on the flat store, facing +x when `yaw` is
    /// -pi/2: its snout's spine end is at x 18.4.
    fn long_body(store: &crate::world::store::Store, yaw: f32) -> bool {
        let feet = Vec3::new(14.0, 1.0, 10.0);
        let sh = super::super::crowd::Shape::of(feet, yaw, 1.0, 4.0, [-6.0, 6.0], 1.0);
        ends_hit(store, &sh, feet, 1.0)
    }

    /// Solid voxels over x0..x1, z0..z1, y0..y1 metres.
    fn fill(store: &mut crate::world::store::Store, x: [f32; 2], y: [f32; 2], z: [f32; 2]) {
        let v = |m: f32| (m * 4.0) as i32;
        for vx in v(x[0])..v(x[1]) {
            for vy in v(y[0])..v(y[1]) {
                for vz in v(z[0])..v(z[1]) {
                    store.set(vx, vy, vz, 1);
                }
            }
        }
    }

    #[test]
    fn a_long_bodys_head_meets_the_trunk_its_feet_are_clear_of() {
        let mut store = flat_store();
        let east = -std::f32::consts::FRAC_PI_2;
        assert!(!long_body(&store, east), "nothing in the way yet");
        fill(&mut store, [18.5, 19.0], [1.0, 9.0], [9.75, 10.25]);
        let feet = Vec3::new(14.0, 1.0, 10.0);
        assert!(!crate::physics::hits(&store, feet, 1.0, 4.0), "the box at the feet is clear");
        assert!(long_body(&store, east), "the head is in the trunk");
        assert!(!long_body(&store, 0.0), "turned across it, the head is clear");
    }

    #[test]
    fn a_long_bodys_head_rides_over_a_slope_and_a_low_wall() {
        let mut store = flat_store();
        let east = -std::f32::consts::FRAC_PI_2;
        // Ground 1.5 m higher under the head: a slope of about 20 degrees.
        fill(&mut store, [17.0, 20.0], [1.0, 2.5], [8.0, 12.0]);
        assert!(!long_body(&store, east), "a rise under the head is not a wall");
        fill(&mut store, [18.0, 18.5], [2.5, 7.0], [8.0, 12.0]);
        assert!(long_body(&store, east), "a wall over its head is");
    }

    #[test]
    fn a_short_body_is_left_to_its_box() {
        let mut store = flat_store();
        fill(&mut store, [14.6, 15.0], [1.0, 5.0], [9.75, 10.25]);
        let feet = Vec3::new(14.0, 1.0, 10.0);
        let sh = super::super::crowd::Shape::of(feet, -std::f32::consts::FRAC_PI_2, 0.28, 1.4, [-0.8, 0.8], 1.0);
        assert!(!ends_hit(&store, &sh, feet, 0.28));
    }

    fn one_model() -> Model {
        Model {
            mesh: Default::default(),
            voxel: 0.0625,
            pivot: Vec3::ZERO,
            half_w: 0.28,
            height: 1.4,
            reach: [-0.28, 0.28],
            rig: None,
            skeleton: None,
            block: 0,
            lod: None,
        }
    }

    fn one_species(flightiness: f32, wary: f32) -> Species {
        let beh: crate::library::Behaviour = serde_json::from_value(serde_json::json!({ "movement": "graze", "wary": wary, "flightiness": flightiness, "flees_from": ["player"] })).unwrap();
        Species {
            name: "test".into(),
            model: 0,
            beh,
            flees: vec![],
            hunts: vec![],
            flees_player: true,
            like: None,
            quota: 0,
            water: None,
            is_water_form: false,
            vary: Default::default(),
            coats: vec![],
            morphs: vec![],
            ages: Default::default(),
            aged_tint: [1.0; 3],
            forms: Default::default(),
        }
    }

    /// Seconds before the animal bolts, stepping the real mover at 1/30 s,
    /// with the player held at `from` and travelling at `vel` in `mode`.
    fn until_flight(flightiness: f32, at: Vec3, from: Vec3, vel: Vec3, mode: Mode) -> Option<f32> {
        let store = flat_store();
        let species = vec![one_species(flightiness, 10.0)];
        let models = vec![one_model()];
        let mut world = hecs::World::new();
        // Facing +Z, away from a player who stands at the origin.
        let e = world.spawn((Critter::new(0.0, 99.0, 7, 1.0), Body::new(0.28, 1.4), Look::new(0, at, std::f32::consts::PI), Creature::of(0)));
        let terrain = Terrain {
            store: &store,
            land: None,
            sea: -100.0,
        };
        let threat = Threat::new(from, vel, mode);
        let dt = 1.0 / 30.0;
        let mut bench = Bench::new();
        for step in 0..600 {
            update(&mut bench.cx(&mut world, &species, &models, &terrain, &threat, dt, step as f32 * dt));
            if world.get::<&Critter>(e).unwrap().mood == Mood::Flee {
                return Some(step as f32 * dt);
            }
        }
        None
    }

    #[test]
    fn a_walker_bolts_from_a_bike_and_ignores_a_wingsuit_overhead() {
        let at = Vec3::new(0.0, 1.0, 6.0);
        let ground = Vec3::new(0.0, 1.0, 0.0);
        let walk = until_flight(1.2, at, ground, Vec3::new(0.0, 0.0, 1.4), Mode::Foot).expect("walker");
        let bike = until_flight(1.2, at, ground, Vec3::new(0.0, 0.0, 8.0), Mode::Bike).expect("bike");
        assert!(bike < walk * 0.6, "bike {bike}s, on foot {walk}s");
        // A glider eight metres up and a long way out, closing fast: it is
        // outside the flee distance because height counts, and quiet enough
        // not to matter once it is inside.
        let wing = until_flight(1.2, at, Vec3::new(0.0, 9.0, 0.0), Vec3::new(0.0, 0.0, 14.0), Mode::Wing);
        assert!(wing.is_none_or(|w| w > walk * 2.0), "wingsuit {wing:?}, on foot {walk}s");
    }

    #[test]
    fn a_walker_holds_its_ground_against_a_still_player_and_an_indifferent_one_never_moves() {
        let at = Vec3::new(0.0, 1.0, 6.0);
        // Standing still at six metres of a ten-metre flee distance presses
        // so little that the alarm settles (startle.rs `QUIET`): it may watch,
        // and need never run.
        let still = until_flight(1.2, at, Vec3::new(0.0, 1.0, 0.0), Vec3::ZERO, Mode::Foot);
        let walk = until_flight(1.2, at, Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.4), Mode::Foot).expect("walker");
        assert!(still.is_none_or(|s| s > walk * 1.5), "standing {still:?}s, walking {walk}s");
        assert!(until_flight(0.0, at, Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.4), Mode::Foot).is_none());
    }

    #[test]
    fn a_walker_runs_from_a_predator_that_closes_on_it() {
        let store = flat_store();
        // 0 rabbit, which flees 1 fox; the player is far away and standing.
        let mut rabbit = one_species(1.8, 10.0);
        rabbit.flees = vec![1];
        let fox = one_species(0.9, 10.0);
        let species = vec![rabbit, fox];
        let models = vec![one_model()];
        let terrain = Terrain {
            store: &store,
            land: None,
            sea: -100.0,
        };
        let threat = super::super::startle::Threat::new(Vec3::new(200.0, 1.0, 200.0), Vec3::ZERO, Mode::Foot);
        let dt = 1.0 / 30.0;
        let run = |fox_at: Option<Vec3>| {
            let mut world = hecs::World::new();
            let at = Vec3::new(0.0, 1.0, 0.0);
            let e = world.spawn((Critter::new(0.0, 99.0, 3, 1.0), Body::new(0.2, 0.35), Look::new(0, at, 0.0), Creature::of(0)));
            if let Some(f) = fox_at {
                let mut c = Critter::new(0.0, 99.0, 5, 1.0);
                c.mood = Mood::Idle;
                world.spawn((c, Body::new(0.2, 0.7), Look::new(0, f, 0.0), Creature::of(1)));
            }
            let mut bench = Bench::new();
            for step in 0..300 {
                update(&mut bench.cx(&mut world, &species, &models, &terrain, &threat, dt, step as f32 * dt));
                if world.get::<&Critter>(e).unwrap().mood == Mood::Flee {
                    return Some(step as f32 * dt);
                }
            }
            None
        };
        assert!(run(None).is_none(), "nothing near it and it ran anyway");
        let near = run(Some(Vec3::new(0.0, 1.0, 4.0))).expect("fox four metres off");
        let far = run(Some(Vec3::new(0.0, 1.0, 9.5))).unwrap_or(f32::MAX);
        assert!(near < 2.0, "fox at 4 m took {near}s");
        assert!(far > near, "fox at 9.5 m {far}s, at 4 m {near}s");
    }

    /// A walker `half_w` by `height` set walking +Z for five seconds at a
    /// shrub 7 m ahead: a 1.5 m bush of solid leaf voxels 1.6 m across. How
    /// far it got, whether it asked for the shrub to be flattened, and how
    /// many times it turned aside.
    fn walk_at_a_shrub(half_w: f32, height: f32, length: f32) -> (f32, usize, u32) {
        let mut store = flat_store();
        let shrub = Vec3::new(0.0, 1.0, 5.0);
        for vy in 4..10 {
            for vz in 17..23 {
                for vx in -3..3 {
                    store.set(vx, vy, vz, crate::world::material::LEAVES);
                }
            }
        }
        let flora = crate::creatures::plants::Flora::from_refs(vec![crate::creatures::plants::PlantRef {
            pos: shrub,
            plant: 0,
            height: 1.5,
            crown: 0.8,
            trunk: 0.0,
            affords: Default::default(),
        }]);
        let species = vec![one_species(0.0, 0.0)];
        let mut model = one_model();
        (model.half_w, model.height, model.reach) = (half_w, height, [-length * 0.5, length * 0.5]);
        let models = vec![model];
        let mut world = hecs::World::new();
        let mut c = Critter::new(0.0, 99.0, 7, 1.0);
        c.mood = Mood::Walk;
        let e = world.spawn((c, Body::new(half_w, height), Look::new(0, Vec3::new(0.0, 1.0, -2.0), std::f32::consts::PI), Creature::of(0)));
        let terrain = Terrain {
            store: &store,
            land: None,
            sea: -100.0,
        };
        let threat = Threat::new(Vec3::new(0.0, 1.0, -30.0), Vec3::ZERO, Mode::Foot);
        let dt = 1.0 / 30.0;
        let mut bench = Bench::new();
        bench.flora = flora;
        for step in 0..150 {
            update(&mut bench.cx(&mut world, &species, &models, &terrain, &threat, dt, step as f32 * dt));
        }
        let z = world.get::<&Look>(e).unwrap().pos.z;
        (z, bench.crush.len(), bench.stats.turned)
    }

    #[test]
    fn a_big_walker_keeps_its_line_through_a_shrub_and_a_deer_goes_round() {
        let (_, crushed, turned) = walk_at_a_shrub(1.1, 3.0, 8.0);
        assert!(crushed > 0, "a triceratops asked for nothing to be flattened");
        assert_eq!(turned, 0, "a triceratops steered round a bush");
        let (z, crushed, turned) = walk_at_a_shrub(0.28, 1.4, 1.6);
        assert_eq!(crushed, 0, "a deer flattened a bush");
        assert!(turned > 0 && z < 4.0, "a deer walked into a bush: at z {z}, turned {turned} times");
    }

    /// Heading the opposite way to where it faces, a big walker swings
    /// round over a second or more and keeps creeping forward as it does;
    /// a small one is round at once.
    #[test]
    fn a_big_walker_turns_in_an_arc_and_a_small_one_on_the_spot() {
        let store = flat_store();
        let terrain = Terrain {
            store: &store,
            land: None,
            sea: -100.0,
        };
        let species = vec![one_species(0.0, 0.0)];
        let threat = Threat::new(Vec3::new(0.0, 1.0, -30.0), Vec3::ZERO, Mode::Foot);
        let dt = 1.0 / 30.0;
        let turn = |half_w: f32, height: f32| {
            let mut model = one_model();
            (model.half_w, model.height) = (half_w, height);
            let models = vec![model];
            let mut world = hecs::World::new();
            // Facing +Z (yaw PI), told to walk -Z.
            let mut c = Critter::new(std::f32::consts::PI, 99.0, 7, 1.0);
            c.mood = Mood::Walk;
            let e = world.spawn((c, Body::new(half_w, height), Look::new(0, Vec3::new(10.0, 1.0, 10.0), std::f32::consts::PI), Creature::of(0)));
            let mut bench = Bench::new();
            let mut quickest = 0.0f32;
            for step in 0..30 {
                let before = world.get::<&Look>(e).unwrap().yaw;
                update(&mut bench.cx(&mut world, &species, &models, &terrain, &threat, dt, step as f32 * dt));
                let after = world.get::<&Look>(e).unwrap().yaw;
                quickest = quickest.max(crate::util::wrap_angle(after - before).abs() / dt);
            }
            let yaw = world.get::<&Look>(e).unwrap().yaw;
            (quickest, crate::util::wrap_angle(yaw).abs())
        };
        let (big_rate, big_yaw) = turn(1.1, 3.0);
        assert!(big_rate < 2.0, "a triceratops turned at {big_rate} rad/s");
        assert!(big_yaw > 1.0, "a triceratops came round in a second");
        let (_, small_yaw) = turn(0.28, 1.4);
        assert!(small_yaw < 0.2, "a deer was still {small_yaw} rad off after a second");
    }

    #[test]
    fn a_walker_is_slower_to_bolt_from_someone_behind_it() {
        // It faces +Z. Standing it six metres ahead of the player puts the
        // player behind it; six metres behind puts the player in front.
        let behind = until_flight(1.2, Vec3::new(0.0, 1.0, 6.0), Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.4), Mode::Foot).expect("behind");
        let front = until_flight(1.2, Vec3::new(0.0, 1.0, -6.0), Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, -1.4), Mode::Foot).expect("front");
        assert!(behind > front, "from behind {behind}s, from in front {front}s");
    }
}
