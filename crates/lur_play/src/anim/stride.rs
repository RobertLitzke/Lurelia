//! Planted feet and a gait with weight in it (docs/ANIMATION.md "Stride"),
//! for a rig with two or four legs and a `stride` block. A leg is two bones,
//! two with a foot hinged on them that is kept level (a pterosaur's), or a
//! single bone, which can only be aimed at its foot.
//!
//! Each foot is set down on the ground and stays where it was set while the
//! body passes over it, then is lifted, carried forward in an arc and set
//! down again ahead, and the leg bends to reach it (`reach`). How long a
//! foot stays down and the order the feet come down in are the gait's: a
//! walk keeps three feet down most of the time, a trot puts diagonal pairs
//! down together, a canter goes hind, then the other hind with its diagonal
//! fore, then the lead fore, and a gallop has the body in the air. Feet
//! come down on the ground as it is drawn, so they stand on slopes, steps
//! and rocks rather than floating over them or sinking in.
//!
//! The body answers the feet: the head nods as each forefoot lands, the
//! hips roll toward the hind foot that carries them, the body leans into a
//! turn and back against slowing down, and the head is held steadier than
//! the body under it. Standing, a foot left behind by a turn on the spot is
//! stepped back under the body, and now and then it shifts its weight from
//! one foot to another.
//!
//! The motors' sine-swing gait (motors::gait) stays for every rig without
//! a `stride` block.

use super::motors::{self, Gait};
use super::{Pose, Rig, Role};
use crate::world::noise::Rng;
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// A leg the stride moves.
#[derive(Clone, Debug)]
struct Leg {
    upper: usize,
    /// The shin, unless the leg is one bone.
    lower: Option<usize>,
    /// A foot below the shin, kept level: the leg then reaches with the ankle.
    foot: Option<usize>,
    front: bool,
    left: bool,
    /// Rest vectors, model voxels: hip to knee, and knee to foot (nothing
    /// for a one-bone leg, whose thigh runs to the foot).
    thigh: Vec3,
    shin: Vec3,
    /// How high the leg's end stands off the ground: the ankle's height over
    /// a foot bone, else 0. Model voxels.
    ankle: f32,
    /// Where the foot stands at rest, and the hip, model voxels.
    rest: Vec3,
    hip: Vec3,
    /// Hip to foot with the leg straight, model voxels.
    len: f32,
    /// Which way the middle joint bends: +1 forward (a foreleg's knee),
    /// -1 back (a hock).
    bend: f32,
}

#[derive(Clone, Copy, Debug)]
enum Foot {
    /// On the ground here (creature frame, metres: see `Stride`).
    Down(Vec3),
    /// In the air: lifted at `from` (carried with the ground as a planted
    /// foot is), `t` seconds into a swing of `dur`, arcing `lift` metres up.
    Up { from: Vec3, t: f32, dur: f32, lift: f32 },
}

/// The stride of one animal: where its feet are and what its body is doing
/// about them.
///
/// Feet are kept in the creature frame, in metres: the origin where the
/// model's pivot is drawn (its position with the drawn ground's lift), x
/// to its right, y up, -z ahead. A planted foot is carried back through
/// that frame as the body moves and turns, so it stays put in the world.
#[derive(Clone, Debug)]
pub struct Stride {
    legs: Vec<Leg>,
    /// It goes on two legs; its legs are single bones.
    two: bool,
    stiff: bool,
    feet: Vec<Foot>,
    /// Where each foot is this step, creature frame, metres.
    at: Vec<Vec3>,
    /// Per leg, where it means to stand while standing, an offset from its
    /// rest, metres: a shift of weight moves it a little.
    aim: Vec<Vec3>,
    /// Origin and heading a step ago.
    last: Option<(Vec3, f32)>,
    /// The size of one model voxel on this animal, metres, and the pivot.
    vs: f32,
    pivot: Vec3,
    /// Hip height, metres.
    leg_m: f32,
    /// How far the head nods with the forefeet at a walk, radians, and how
    /// high a foot is lifted at a walk, a share of the hip height
    /// (`StrideDef`).
    nod_rad: f32,
    lift_share: f32,
    /// The head nod now, 0 to 1, kicked up as a forefoot lands.
    nod: f32,
    /// The roll of the hips toward the hind foot that carries them, radians.
    roll: f32,
    /// Speed a step ago, and how fast it is changing, m/s/s, eased.
    speed: f32,
    accel: f32,
    /// The gait's own weight on the body: 1 moving, 0 standing.
    moving: f32,
    gait: Gait,
    phase: f32,
    /// How much of each gait's sink, rise and rocking the body has now (walk,
    /// trot, canter, gallop), eased: a gait changes between two steps and the
    /// body follows it over a quarter of a second.
    share: [f32; 4],
    /// Seconds to the next shift of weight while standing.
    shift_in: f32,
    /// How far ahead of its hip a foot is set down, metres, eased so a
    /// change of gait doesn't move a foot already in the air.
    reach: f32,
    /// How fast it is turning, radians a second, eased.
    yaw_rate: f32,
    /// 1 on the ground, 0 off it (swimming, falling, in a leap), eased: off
    /// the ground the feet are let go and the motors' gait moves the legs.
    grounded: f32,
}

/// The share of a stride a foot is on the ground.
fn duty(g: Gait, two: bool) -> f32 {
    match g {
        // Running on two legs, the body is in the air between steps.
        Gait::Trot | Gait::Canter if two => 0.36,
        Gait::Gallop | Gait::Bound if two => 0.25,
        Gait::Walk => 0.6,
        Gait::Trot => 0.42,
        Gait::Canter => 0.38,
        Gait::Gallop | Gait::Bound => 0.3,
    }
}

/// Where in the stride a foot comes down.
fn touchdown(g: Gait, front: bool, left: bool, two: bool) -> f32 {
    if two {
        return if left { 0.0 } else { 0.5 };
    }
    match (g, front, left) {
        // Lateral sequence: left hind, left fore, right hind, right fore.
        (Gait::Walk, false, true) => 0.0,
        (Gait::Walk, true, true) => 0.25,
        (Gait::Walk, false, false) => 0.5,
        (Gait::Walk, true, false) => 0.75,
        // Diagonal pairs.
        (Gait::Trot, true, true) | (Gait::Trot, false, false) => 0.0,
        (Gait::Trot, _, _) => 0.5,
        // On the right lead: left hind; right hind with left fore; right fore.
        (Gait::Canter, false, true) => 0.0,
        (Gait::Canter, false, false) | (Gait::Canter, true, true) => 0.25,
        (Gait::Canter, true, false) => 0.5,
        // Transverse gallop.
        (Gait::Gallop, false, true) => 0.0,
        (Gait::Gallop, false, false) => 0.1,
        (Gait::Gallop, true, true) => 0.4,
        (Gait::Gallop, true, false) => 0.5,
        (Gait::Bound, false, l) => if l { 0.0 } else { 0.03 },
        (Gait::Bound, true, l) => if l { 0.5 } else { 0.53 },
    }
}

/// How far a foot sweeps back under the body while it is down, in hip
/// heights. A rig's leg is a hip and two bones, without the shoulder blade
/// and the pelvis that let a real leg reach further, so its sweep is kept
/// to what the leg reaches with the body sunk a little (`sink`).
fn sweep(g: Gait, stiff: bool) -> f32 {
    match g {
        // A one-bone leg can't bend to reach further.
        Gait::Walk | Gait::Trot if stiff => 0.6,
        Gait::Canter | Gait::Gallop | Gait::Bound if stiff => 0.62,
        Gait::Walk => 0.7,
        Gait::Trot => 0.75,
        Gait::Canter => 0.8,
        Gait::Gallop | Gait::Bound => 0.9,
    }
}

/// The ground one stride covers, in hip heights, for a rig with planted
/// feet: what its feet sweep while down over the share of the stride they
/// are down. Shorter than the motors' `Gait::cycle`, whose swinging legs
/// never had to reach the ground.
fn cycle(g: Gait, two: bool, stiff: bool) -> f32 {
    sweep(g, stiff) / duty(g, two)
}

/// How far the body sinks while it moves, in hip heights: its legs flex
/// under it as they carry it.
fn sink(g: Gait) -> f32 {
    match g {
        Gait::Walk => 0.07,
        Gait::Trot => 0.09,
        Gait::Canter => 0.1,
        Gait::Gallop | Gait::Bound => 0.11,
    }
}

/// A gait's place in `Stride::share`.
fn slot(g: Gait) -> usize {
    match g {
        Gait::Walk => 0,
        Gait::Trot => 1,
        Gait::Canter => 2,
        Gait::Gallop | Gait::Bound => 3,
    }
}

/// How far the body is let down standing, in hip heights: a rig's legs are
/// straight at rest, and a little bend lets a foot stand off from under its
/// hip and still reach the ground.
const STAND_SINK: f32 = 0.035;

/// The share of a straight leg's length a foot is set down within.
const REACH_SHARE: f32 = 0.975;

/// How far a body on one-bone legs is let down, in hip heights: they can't
/// flex, so the feet go this far into the ground under the hips and come
/// this far off it at the ends of a stride.
const STIFF_SINK: f32 = 0.025;

/// How high a foot is lifted, against a walk's.
fn lift_of(g: Gait) -> f32 {
    match g {
        Gait::Walk => 1.0,
        Gait::Trot => 1.4,
        Gait::Canter => 1.7,
        Gait::Gallop | Gait::Bound => 1.9,
    }
}

/// How far the head nods, against a walk's: a trot carries the head
/// steady, a canter nods deep.
fn nod_of(g: Gait) -> f32 {
    match g {
        Gait::Walk => 1.0,
        Gait::Trot => 0.3,
        Gait::Canter => 1.6,
        Gait::Gallop | Gait::Bound => 1.0,
    }
}

/// How far a standing foot may be from under its hip before it steps back,
/// a share of the hip height.
const STEP_SHARE: f32 = 0.16;
/// How long a step while standing takes, seconds, for legs a metre long: a
/// longer leg swings slower (`Stride::step_s`).
const STEP_S: f32 = 0.28;
/// Seconds between shifts of weight while standing, the least and most.
const SHIFT_S: [f32; 2] = [5.0, 14.0];

impl Stride {
    /// The stride for `rig`, if it has a `stride` block and two or four legs
    /// to stride on.
    pub fn new(rig: &Rig, seed: u32) -> Option<Stride> {
        let def = rig.stride.as_ref()?;
        let mut legs = Vec::new();
        for i in 0..rig.bones.len() {
            if !motors::upper_leg(rig, i) {
                continue;
            }
            let below = |i: usize| rig.bones.iter().position(|b| b.parent == Some(i) && b.role == Role::Leg);
            let lower = below(i);
            let foot = lower.and_then(below);
            let hip = rig.bones[i].joint;
            let front = rig.bones[i].pair == 0;
            let left = rig.bones[i].side <= 0.0;
            let Some(low) = lower else {
                // One bone, from the hip to the lowest point of its hull.
                let rest = rig.bones[i].hull.iter().copied().min_by(|a, b| a.y.total_cmp(&b.y)).unwrap_or(Vec3::new(hip.x, rig.floor, hip.z));
                let rest = Vec3::new(hip.x, rest.y, rest.z);
                legs.push(Leg { upper: i, lower, foot, front, left, thigh: rest - hip, shin: Vec3::ZERO, ankle: 0.0, rest, hip, len: (rest - hip).length(), bend: 1.0 });
                continue;
            };
            let knee = rig.bones[low].joint;
            // The foot: the lowest point of the lower part's hull, else
            // straight under the knee on the model's floor.
            let rest = rig.bones[low].hull.iter().copied().min_by(|a, b| a.y.total_cmp(&b.y)).unwrap_or(Vec3::new(knee.x, rig.floor, knee.z));
            let rest = Vec3::new(knee.x, rest.y, rest.z);
            let rest = foot.map_or(rest, |f| rig.bones[f].joint);
            let ang = |v: Vec3| (-v.z).atan2(-v.y);
            let lean = ang(knee - hip) - ang(rest - hip);
            let bend = if lean.abs() > 0.02 { lean.signum() } else if front { 1.0 } else { -1.0 };
            legs.push(Leg {
                upper: i,
                lower,
                foot,
                front,
                left,
                thigh: knee - hip,
                shin: rest - knee,
                ankle: foot.map_or(0.0, |_| rest.y - rig.floor),
                rest,
                hip,
                len: (knee - hip).length() + (rest - knee).length(),
                bend,
            });
        }
        let two = legs.len() == 2;
        let stiff = legs.iter().all(|l| l.lower.is_none());
        if !two && legs.len() != 4 || !stiff && legs.iter().any(|l| l.lower.is_none()) {
            return None;
        }
        if two {
            legs.iter_mut().for_each(|l| l.front = false);
        }
        let n = legs.len();
        let mut rng = Rng::walker(seed | 1);
        Some(Stride {
            legs,
            two,
            stiff,
            feet: vec![Foot::Down(Vec3::ZERO); n],
            at: vec![Vec3::ZERO; n],
            aim: vec![Vec3::ZERO; n],
            last: None,
            vs: 0.0,
            pivot: Vec3::ZERO,
            leg_m: 0.0,
            nod_rad: def.nod.unwrap_or(0.07),
            lift_share: def.lift.unwrap_or(0.12),
            nod: 0.0,
            roll: 0.0,
            speed: 0.0,
            accel: 0.0,
            moving: 0.0,
            gait: Gait::Walk,
            phase: 0.0,
            share: [1.0, 0.0, 0.0, 0.0],
            shift_in: SHIFT_S[0] + rng.unit() * (SHIFT_S[1] - SHIFT_S[0]),
            reach: 0.0,
            yaw_rate: 0.0,
            grounded: 1.0,
        })
    }

    /// The gait for a speed.
    pub fn gait_at(&self, speed: f32, leg_m: f32) -> Gait {
        if self.two {
            motors::gait_for(Some(super::Plan::Biped), speed, leg_m)
        } else {
            motors::gait_with_canter(speed, leg_m)
        }
    }

    /// The ground a stride of this gait covers, in hip heights.
    pub fn cycle(&self, g: Gait) -> f32 {
        cycle(g, self.two, self.stiff)
    }

    /// Step the feet. `vs` is a model voxel on this animal in metres,
    /// `phase` and `gait` the stride's, `cycle_m` the ground one stride
    /// covers, `moving` how much it is walking (Life's `gait_w`).
    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, rig: &Rig, inp: &super::life::Input, vs: f32, phase: f32, gait: Gait, cycle_m: f32, moving: f32, rng: &mut Rng) {
        let dt = inp.dt.max(1e-4);
        self.vs = vs;
        self.pivot = inp.pivot;
        self.leg_m = motors::hip(rig) * vs;
        self.gait = gait;
        self.moving = moving;
        // Its clock is put back to nothing as it stops. The body's rise and
        // fall hold where they were and fade instead: near full stretch a
        // finger's breadth of height is half a radian at the knee.
        if moving > 0.3 && inp.speed > 0.05 || moving < 0.02 {
            self.phase = phase;
        }
        for (k, s) in self.share.iter_mut().enumerate() {
            let on = if k == slot(gait) { 1.0 } else { 0.0 };
            *s += (on - *s).clamp(-dt / 0.25, dt / 0.25);
        }
        let step_s = STEP_S * self.leg_m.sqrt().clamp(0.75, 1.9);
        let toward = if inp.on_ground { 1.0 } else { 0.0 };
        self.grounded += (toward - self.grounded).clamp(-dt / 0.15, dt / 0.15);
        if !inp.on_ground {
            // Off the ground: when it lands, its feet are set down afresh
            // under it.
            self.last = None;
            self.at.iter_mut().for_each(|a| *a = Vec3::ZERO);
            return;
        }
        let origin = inp.pos + Vec3::Y * inp.lift;
        let yq = Quat::from_rotation_y(inp.yaw);
        let to_world = |l: Vec3| origin + yq * l;
        let ground = |l: Vec3| {
            let w = to_world(l);
            inp.feet.and_then(|f| f(w.x, w.z)).map_or(0.0, |g| g - origin.y)
        };
        // Carry what is on the ground (and where a lifted foot left it)
        // back through the frame as the body moves.
        let first = self.last.is_none();
        if let Some((o0, y0)) = self.last {
            let d = (inp.yaw - y0 + PI).rem_euclid(TAU) - PI;
            self.yaw_rate += (d / dt - self.yaw_rate) * (dt / 0.1).min(1.0);
            let q0 = Quat::from_rotation_y(y0);
            let carry = |l: Vec3| yq.inverse() * (o0 + q0 * l - origin);
            for f in &mut self.feet {
                match f {
                    Foot::Down(at) => *at = carry(*at),
                    Foot::Up { from, .. } => *from = carry(*from),
                }
            }
        }
        self.last = Some((origin, inp.yaw));
        // How far ahead of or behind its hip each foot can stand and still be
        // reached, with the body let down as `apply` lets it down.
        let drop = self.drop();
        let limit: Vec<(f32, f32)> = self
            .legs
            .iter()
            .map(|l| {
                let h = (l.hip.y - l.rest.y) * vs - drop;
                let far = if self.stiff { 0.35 * h } else { ((REACH_SHARE * l.len * vs).powi(2) - h * h).max(0.0).sqrt() };
                ((l.hip.z - self.pivot.z) * vs, far)
            })
            .collect();
        // Under each hip, level with the body's origin: the ground there is
        // looked up only where a foot is set down (`target`), which is most of
        // what a step costs.
        let neutral: Vec<Vec3> = (0..self.legs.len())
            .map(|i| {
                let l = (self.legs[i].rest - self.pivot) * vs + self.aim[i] * (1.0 - moving);
                Vec3::new(l.x, 0.0, l.z)
            })
            .collect();
        // Moved further than a stride in a step (set down somewhere new), it
        // stands afresh.
        // Where a foot in the air was lifted from trails by the ground its
        // swing covers, over three hip heights on a runner with two legs.
        let lost = self.feet.iter().zip(&neutral).any(|(f, n)| {
            let (at, most) = match f {
                Foot::Down(at) => (at, 3.0),
                Foot::Up { from, .. } => (from, 6.0),
            };
            Vec3::new(at.x - n.x, 0.0, at.z - n.z).length() > most * self.leg_m
        });
        if first || lost {
            for (f, n) in self.feet.iter_mut().zip(&neutral) {
                *f = Foot::Down(Vec3::new(n.x, ground(*n), n.z));
            }
        }
        // Where a foot in the air is going: ahead of its hip by half the
        // ground it will pass over while down, on the ground there.
        let (two, stiff) = (self.two, self.stiff);
        let duty = |g: Gait| duty(g, two);
        let want = duty(gait) * cycle_m * 0.5 * moving;
        self.reach += (want - self.reach) * (dt / 0.15).min(1.0);
        let reach = self.reach;
        let target = |i: usize| {
            let mut l = neutral[i] + Vec3::new(0.0, 0.0, -reach);
            l.z = l.z.max(limit[i].0 - limit[i].1);
            Vec3::new(l.x, ground(l), l.z)
        };
        // A foot left further behind than it can be reached is lifted
        // whatever the gait says (a change of gait or speed mid-stride).
        let behind = |i: usize, at: Vec3| at.z > limit[i].0 + limit[i].1;
        let striding = moving > 0.3 && inp.speed > 0.05 && inp.on_ground;
        let cycle_s = (cycle_m / inp.speed.max(0.05)).min(3.0);
        let lift = self.lift_share * self.leg_m * lift_of(gait);
        let any_up = self.feet.iter().any(|f| matches!(f, Foot::Up { .. }));
        // Standing, now and then one foot is set down a little elsewhere.
        if !striding {
            self.shift_in -= dt;
            if self.shift_in <= 0.0 && !any_up {
                self.shift_in = SHIFT_S[0] + rng.unit() * (SHIFT_S[1] - SHIFT_S[0]);
                let i = (rng.unit() * self.legs.len() as f32) as usize % self.legs.len();
                self.aim[i] = Vec3::new((rng.unit() - 0.5) * 0.12, 0.0, (rng.unit() - 0.5) * 0.2) * self.leg_m;
            }
        }
        // Standing, a foot left out from under its hip (by a turn on the
        // spot, a stop or a shift of weight) steps back: the one furthest
        // out first, and at most two lifted at once.
        let mut stepping = self.feet.iter().filter(|f| matches!(f, Foot::Up { .. })).count();
        let mut out: Vec<(f32, bool, usize)> = Vec::new();
        if !striding {
            // Turning on the spot, a foot steps as soon as it would be out of
            // place by the end of a step.
            let ahead = Quat::from_rotation_y(-(self.yaw_rate * step_s).clamp(-0.5, 0.5));
            for i in 0..self.legs.len() {
                if let Foot::Down(at) = self.feet[i] {
                    let soon = ahead * at;
                    let off = Vec3::new(soon.x - neutral[i].x, 0.0, soon.z - neutral[i].z).length();
                    // Past what the leg reaches, out to the side and ahead together.
                    let over = (soon.x - neutral[i].x).hypot(soon.z - limit[i].0) > limit[i].1;
                    let gone = over || off > (STEP_SHARE * self.leg_m).min(0.8 * limit[i].1) || behind(i, at) || at.z < limit[i].0 - limit[i].1;
                    let shift = off > 0.03 * self.leg_m && self.aim[i] != Vec3::ZERO && moving < 0.05;
                    if gone || shift {
                        out.push((off, over, i));
                    }
                }
            }
            out.sort_by(|a, b| b.0.total_cmp(&a.0));
        }
        for (_, over, i) in out {
            // Out past what the leg can reach, it goes whatever the rest do.
            if stepping >= if two { 1 } else { 2 } && !over {
                break;
            }
            if let Foot::Down(at) = self.feet[i] {
                stepping += 1;
                self.feet[i] = Foot::Up { from: at, t: 0.0, dur: step_s, lift: lift * 0.6 };
            }
        }
        for i in 0..self.legs.len() {
            let leg = &self.legs[i];
            let foot = self.feet[i];
            self.feet[i] = match foot {
                Foot::Up { from, t, dur, lift } => {
                    let t = t + dt;
                    if t >= dur {
                        if leg.front || two {
                            self.nod = 1.0;
                        }
                        let lead = if striding { 0.0 } else { 0.5 * step_s };
                        Foot::Down(Quat::from_rotation_y((self.yaw_rate * lead).clamp(-0.5, 0.5)) * target(i))
                    } else {
                        Foot::Up { from, t, dur, lift }
                    }
                }
                Foot::Down(at) if striding => {
                    let u = (phase - touchdown(gait, leg.front, leg.left, two)).rem_euclid(1.0);
                    if u >= duty(gait) || behind(i, at) {
                        // Lifted late (a change of gait or speed), it lands a
                        // little late rather than being flung forward.
                        let swing = (1.0 - duty(gait)) * cycle_s;
                        let dur = if u >= duty(gait) { (1.0 - u) * cycle_s } else { swing };
                        let dur = dur.max(0.7 * swing).clamp(if stiff { 0.05 } else { 0.12 }, 0.8);
                        Foot::Up { from: at, t: 0.0, dur, lift: lift * if leg.front { 1.15 } else { 1.0 } }
                    } else {
                        foot
                    }
                }
                Foot::Down(_) => foot,
            };
        }
        for i in 0..self.legs.len() {
            self.at[i] = match self.feet[i] {
                Foot::Down(at) => at,
                Foot::Up { from, t, dur, lift } => {
                    // Toward where the target will be when it lands, so the
                    // foot leaves the ground and comes down on it at rest in
                    // the world, and it is lifted and set down gently.
                    let u = (t / dur).clamp(0.0, 1.0);
                    let s = u * u * (3.0 - 2.0 * u);
                    // Turning, it is set down ahead of the turn, so the turn
                    // carries it back under the hip and past.
                    let left = (dur - t).max(0.0);
                    let lead = left + if striding { 0.0 } else { 0.5 * step_s };
                    let land = Quat::from_rotation_y((self.yaw_rate * lead).clamp(-0.5, 0.5)) * target(i) + Vec3::new(0.0, 0.0, -inp.speed * moving * left);
                    let arc = (PI * u).sin();
                    from.lerp(land, s) + Vec3::Y * lift * arc * arc
                }
            };
        }
        // The body's answers.
        self.nod *= (-dt / 0.16).exp();
        let hind = |left: bool| self.legs.iter().zip(&self.feet).any(|(l, f)| !l.front && l.left == left && matches!(f, Foot::Down(_)));
        let roll_want = if striding && (gait == Gait::Walk || two) { (if two { 0.05 } else { 0.035 }) * ((hind(true) as i32 - hind(false) as i32) as f32) } else { 0.0 };
        self.roll += (roll_want - self.roll) * (dt * 6.0).min(1.0);
        let a = (inp.speed - self.speed) / dt;
        self.speed = inp.speed;
        self.accel += (a - self.accel) * (dt * 4.0).min(1.0);
    }

    /// Put the stride into `pose`, `w` of the way (1 standing up, less as
    /// it lies down). `turn` is how fast it is turning, radians a second;
    /// `graze` how far its head is down; `t` its clock.
    pub fn apply(&self, rig: &Rig, pose: &mut Pose, w: f32, turn: f32, graze: f32, t: f32, seed: f32) {
        let w = w * self.grounded;
        if w <= 0.0 || self.vs <= 0.0 || self.last.is_none() {
            return;
        }
        let leg_m = self.leg_m;
        let m = self.moving;
        // The body's rise and fall over the stride.
        let ph = TAU * self.phase;
        pose.root.y -= self.drop() * w;
        let pitch0 = pose.bones[0].x;
        let [walk, trot, canter, gallop] = self.share.map(|s| s * m * w);
        let twice = (2.0 * ph).sin().abs();
        // On two legs a run bounds from step to step, level.
        let (rock, bound) = if self.two { (0.0, canter + gallop) } else { (1.0, 0.0) };
        // One-bone legs can't give, so the body over them stays steadier.
        let give = if self.stiff { 0.3 } else { 1.0 };
        let rock = rock * give;
        let (canter, gallop) = (canter * rock, gallop * rock);
        pose.root.y -= (0.025 * walk + 0.035 * trot + 0.05 * bound) * give * leg_m * twice;
        // Rocking, kept small, and the rise and fall below the height the
        // feet were reckoned from, so planted feet are still reached. A leg of
        // one bone can't shorten, so over those it goes both ways.
        pose.bones[0].x += (0.05 * canter + 0.07 * gallop) * (ph + 1.2).sin();
        pose.root.y += (0.03 * canter + 0.04 * gallop) * leg_m * ((ph + 0.6).sin() - if self.stiff { 0.0 } else { 1.0 });
        // Leaning: into a turn, forward speeding up, back slowing down; the
        // hips rolling over the hind foot that carries them; and standing,
        // a slow sway of its weight.
        let lean_roll = (turn * self.speed * 0.045).clamp(-0.12, 0.12);
        let lean_pitch = (-self.accel * 0.02).clamp(-0.07, 0.07);
        // A long body on short stiff legs would tip its feet into the ground.
        let (lean_roll, lean_pitch) = (lean_roll * give, if self.stiff { 0.0 } else { lean_pitch });
        let sway = (1.0 - m) * 0.012 * (0.45 * t + seed).sin();
        pose.bones[0].z += (self.roll + lean_roll + sway) * w;
        pose.bones[0].x += lean_pitch * w;
        pose.root.x += (1.0 - m) * 0.01 * leg_m * (0.6 * t + seed * 1.7).sin() * w;
        // Rocking and leaning pitch the body about its middle; it is let
        // down by as much as that lifts the higher hips, so they never rise
        // above where the feet were reckoned to be reached from (`step`).
        let pitch = pose.bones[0].x - pitch0;
        let mid = rig.bones[0].joint.z;
        let rise = self.legs.iter().map(|l| pitch * (mid - l.hip.z) * self.vs).fold(0.0f32, f32::max);
        if !self.stiff {
            pose.root.y -= rise;
        }
        // The legs reach their feet.
        let mut fk = Vec::with_capacity(rig.bones.len());
        super::forward(rig, pose, self.vs, self.pivot, &mut fk);
        for (i, leg) in self.legs.iter().enumerate() {
            let (hip, _) = fk[leg.upper];
            let parent = rig.bones[leg.upper].parent.map_or(Quat::IDENTITY, |p| fk[p].1);
            let to = parent.inverse() * (self.at[i] + Vec3::Y * leg.ankle * self.vs - hip);
            let Some(l) = leg.lower else {
                let (p, r) = aim(leg.thigh * self.vs, to);
                let u = &mut pose.bones[leg.upper];
                u.x += (p - u.x) * w;
                u.z += (r - u.z) * w;
                continue;
            };
            let (p1, r1, p2) = reach(leg.thigh * self.vs, leg.shin * self.vs, to, leg.bend);
            let u = &mut pose.bones[leg.upper];
            u.x += (p1 - u.x) * w;
            u.z += (r1 - u.z) * w;
            pose.bones[l].x += (p2 - pose.bones[l].x) * w;
            if let Some(f) = leg.foot {
                // Flat on the ground, and hanging a little as it is carried.
                let hang = match self.feet[i] {
                    Foot::Up { t, dur, .. } => 0.35 * (PI * (t / dur).clamp(0.0, 1.0)).sin(),
                    Foot::Down(_) => 0.0,
                };
                let level = -(pose.bones[0].x + pose.bones[leg.upper].x + pose.bones[l].x) - hang;
                pose.bones[f].x += (level - pose.bones[f].x) * w;
            }
        }
        // The head: nodding as a forefoot lands, held steadier than the body
        // under it, and a sniff at the grass as it goes down to graze.
        let body_pitch = pose.bones[0].x;
        let nod = self.nod_rad * nod_of(self.gait) * self.nod * m;
        let sniff = 0.05 * (graze * (1.0 - graze) * 4.0) * (16.0 * t).sin();
        let necks: Vec<usize> = (0..rig.bones.len()).filter(|&i| rig.bones[i].role == Role::Neck).collect();
        let head = rig.bones.iter().position(|b| b.role == Role::Head);
        let share = 1.0 / necks.len().max(1) as f32;
        for &k in &necks {
            pose.bones[k].x -= (nod + 0.45 * body_pitch * (1.0 - graze)) * share * w;
        }
        if let Some(h) = head {
            pose.bones[h].x += sniff * w;
            if necks.is_empty() {
                pose.bones[h].x -= (nod + 0.45 * body_pitch) * w;
            }
        }
    }

    /// 1 on the ground, 0 off it, eased.
    pub fn grounded(&self) -> f32 {
        self.grounded
    }

    /// How far the body sinks at the gaits it has shares of (`sink`).
    fn sunk(&self) -> f32 {
        if self.stiff {
            // A leg that slants at rest is longer than its hip is high: the
            // body rides up as it passes over the foot.
            let slant = self.legs.iter().map(|l| l.len / (l.hip.y - l.rest.y).max(1e-3) - 1.0).fold(0.0f32, f32::max);
            return STIFF_SINK - 0.6 * slant.min(0.15);
        }
        let all: f32 = self.share.iter().sum();
        [Gait::Walk, Gait::Trot, Gait::Canter, Gait::Gallop].into_iter().zip(self.share).map(|(g, s)| sink(g) * s).sum::<f32>() / all.max(1e-3)
    }

    /// How far the body is let down, metres: more as it goes faster.
    fn drop(&self) -> f32 {
        let stand = if self.stiff { 0.0 } else { STAND_SINK };
        (self.sunk() * self.moving + stand * (1.0 - self.moving)) * self.leg_m
    }

    /// Where each foot is, creature frame, metres (for tests and the anim
    /// sheet): (upper leg bone, foot).
    pub fn feet(&self) -> impl Iterator<Item = (usize, Vec3)> + '_ {
        self.legs.iter().zip(&self.at).map(|(l, a)| (l.upper, *a))
    }

    /// Whether each foot is on the ground, by upper leg bone.
    pub fn down(&self) -> impl Iterator<Item = (usize, bool)> + '_ {
        self.legs.iter().zip(&self.feet).map(|(l, f)| (l.upper, matches!(f, Foot::Down(_))))
    }
}

/// The share of a leg's full reach over which it eases to straight (`reach`).
const SOFT: f32 = 0.06;

/// The pitch and roll that point a one-bone leg at `to` (from the hip, in the
/// parent's frame, metres), from its rest vector `leg`.
fn aim(leg: Vec3, to: Vec3) -> (f32, f32) {
    let ang = |v: Vec3| (-v.z).atan2(-v.y);
    let roll = ((to.x - leg.x) / to.y.hypot(to.z).max(1e-4)).clamp(-0.5, 0.5).asin();
    (ang(to) - ang(leg), roll)
}

/// The turns that put a two-bone leg's foot at `to` (from the hip, in the
/// parent's frame, metres): the upper bone's pitch and roll and the lower
/// bone's pitch, each from rest. `thigh` and `shin` are the rest vectors
/// (metres, parent frame), `bend` which way the middle joint bends. A foot
/// out of reach is reached for as far as the leg goes.
pub fn reach(thigh: Vec3, shin: Vec3, to: Vec3, bend: f32) -> (f32, f32, f32) {
    let got = reach_flat(thigh, shin, to, bend);
    let out = thigh.x + shin.x;
    if got.1.abs() < 0.02 || out.abs() < 0.05 * (thigh + shin).length() {
        return got;
    }
    // A leg that stands splayed (a pterosaur's arm) lifts or lowers its foot
    // as it rolls: reach again for as much lower or higher.
    let end = |r: f32| {
        let up = super::bone_rot(Vec3::new(got.0, 0.0, r));
        up * (thigh + super::bone_rot(Vec3::new(got.2, 0.0, 0.0)) * shin)
    };
    reach_flat(thigh, shin, to + (end(0.0) - end(got.1)).with_x(0.0), bend)
}

/// `reach` for a leg straight below its hip.
fn reach_flat(thigh: Vec3, shin: Vec3, to: Vec3, bend: f32) -> (f32, f32, f32) {
    // The pitch of an offset seen from the side, from straight down,
    // positive toward -z: a positive pitch swings a foot forward.
    let ang = |v: Vec3| (-v.z).atan2(-v.y);
    let l1 = thigh.y.hypot(thigh.z).max(1e-4);
    let l2 = shin.y.hypot(shin.z).max(1e-4);
    let yz = to.y.hypot(to.z).max(1e-4);
    // Out to the side: a roll of the whole leg.
    let roll = ((to.x - thigh.x - shin.x) / yz).clamp(-0.5, 0.5).asin();
    // Near full stretch the knee's angle swings a long way for a little
    // reach, so the last few percent are eased in: the leg comes to
    // straight gently and falls a hair short, rather than snapping
    // between bent and straight.
    let most = l1 + l2;
    let soft = SOFT * most;
    let d = if yz > most - soft { most - soft + soft * (1.0 - (-(yz - most + soft) / soft).exp()) } else { yz };
    let d = d.max((l1 - l2).abs() + 1e-3);
    let at = ang(to);
    let a = ((l1 * l1 + d * d - l2 * l2) / (2.0 * l1 * d)).clamp(-1.0, 1.0).acos();
    let t1 = at + bend * a;
    let mid = Vec3::new(0.0, -t1.cos(), -t1.sin()) * l1;
    let tip = Vec3::new(0.0, -at.cos(), -at.sin()) * d;
    let t2 = ang(tip - mid);
    let (r1, r2) = (ang(thigh), ang(shin));
    (t1 - r1, roll, (t2 - r2) - (t1 - r1))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The foot a pose of `reach`'s puts at the end of the leg, as
    /// anim::forward does it.
    fn foot(thigh: Vec3, shin: Vec3, (p1, r1, p2): (f32, f32, f32)) -> Vec3 {
        let up = super::super::bone_rot(Vec3::new(p1, 0.0, r1));
        let low = super::super::bone_rot(Vec3::new(p2, 0.0, 0.0));
        up * thigh + up * low * shin
    }

    #[test]
    fn a_leg_reaches_its_foot() {
        // A foreleg straight down and a hind leg with its hock behind.
        let legs = [(Vec3::new(0.0, -0.45, 0.0), Vec3::new(0.0, -0.45, 0.0), 1.0), (Vec3::new(0.0, -0.43, 0.15), Vec3::new(0.0, -0.45, -0.05), -1.0)];
        for (thigh, shin, bend) in legs {
            let len = thigh.length() + shin.length();
            for to in [Vec3::new(0.0, -0.8, -0.2), Vec3::new(0.0, -0.75, 0.25), Vec3::new(0.05, -0.7, 0.0), Vec3::new(-0.06, -0.6, -0.3), Vec3::new(0.0, -0.5, 0.1)] {
                let got = foot(thigh, shin, reach(thigh, shin, to, bend));
                assert!(got.distance(to) < 0.02 * len, "foot at {got} for {to}");
            }
            // At rest the foot stays where it is, or at full stretch a hair
            // short of it.
            let got = foot(thigh, shin, reach(thigh, shin, thigh + shin, bend));
            assert!(got.distance(thigh + shin) < 0.03 * len, "rest foot at {got}");
        }
    }

    /// A library creature's rig as worldload slices it, its voxel size and
    /// pivot, and its activity table.
    fn creature(name: &str, lib: &crate::library::Library) -> (Rig, f32, Vec3, super::super::life::Table) {
        use crate::world::shape;
        let c = lib.creatures.iter().find(|c| c.name == name).expect(name);
        let names: Vec<&String> = c.colors.keys().collect();
        let resolve = |n: &str| if n == "air" { Some(0) } else { names.iter().position(|x| x.as_str() == n).map(|k| k as u8 + 1) };
        let whole = shape::compile_slots(&c.ops, c.grid, &resolve).1;
        let dims = crate::anim::slice::Dims(c.grid);
        let mut s = crate::anim::slice::slice(c.rig.as_ref().expect("rig"), &c.ops, &whole, dims, &|n| resolve(n).is_some(), c.voxel, c.half_w, c.height);
        // As the game draws it: a faceted animal's mesh moves the joints.
        if !c.blocky {
            if let Some(f) = crate::anim::facets::load(&c.name).expect("mesh loads") {
                let mut problems = Vec::new();
                crate::anim::facets::bind(&f, &mut s.rig, c.voxel, dims.pivot(), &mut problems);
                assert!(problems.is_empty(), "{name}: {problems:?}");
            }
        }
        let routine = crate::creatures::locomotion::verb(c.behaviour.movement).routine;
        let table = s.rig.table(routine);
        (s.rig, c.voxel, dims.pivot(), table)
    }

    /// A deer walked, trotted, cantered and galloped across flat ground and
    /// then turned on the spot: the drawn feet stay where the stride set
    /// them down, no joint jumps from one step to the next, it canters on
    /// the way, and turning on the spot it steps round.
    #[test]
    fn striders_keep_their_feet_through_every_gait() {
        let (lib, _) = crate::library::Library::load(&crate::library::data_root());
        // Every animal whose rig has a stride, its own or one it is `like`:
        // a mesh of its own moves the joints.
        let names: Vec<String> = lib.creatures.iter().filter(|c| c.rig.as_ref().is_some_and(|r| r.stride.is_some())).map(|c| c.name.clone()).collect();
        assert!(names.len() > 20, "only {names:?}");
        let names: Vec<String> = names.into_iter().filter(|n| lur_base::knob::STRIDE_ONLY.get().is_none_or(|o| &o == n)).collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let bad: Vec<String> = std::thread::scope(|sc| {
            let hs: Vec<_> = (0..8)
                .map(|_| {
                    sc.spawn(|| {
                        let mut bad = Vec::new();
                        while let Some(n) = names.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                            if std::panic::catch_unwind(|| keeps_its_feet(n, &lib)).is_err() {
                                bad.push(n.clone());
                            }
                        }
                        bad
                    })
                })
                .collect();
            hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        assert!(bad.is_empty(), "{} of {}: {bad:?}", bad.len(), names.len());
    }

    fn keeps_its_feet(name: &str, lib: &crate::library::Library) {
        use super::super::life::{Input, Life};
        let (rig, voxel, pivot, table) = creature(name, lib);
        assert!(rig.stride.is_some(), "the {name}'s rig has no stride block");
        // Speeds by Froude number, so each animal walks, trots, canters and
        // gallops at its own size.
        let hip = motors::hip(&rig) * voxel;
        let at = |fr: f32| (fr * 9.8 * hip).sqrt();
        let mut life = Life::new(table, 9);
        let flat = |_: f32, _: f32| Some(0.0);
        let dt = 1.0 / 60.0;
        let (mut pos, mut yaw, mut speed) = (Vec3::ZERO, 0.0f32, 0.0f32);
        let mut prev: Option<Pose> = None;
        let (mut worst_joint, mut worst_foot) = ((0.0f32, String::new()), (0.0f32, String::new()));
        let mut gaits = std::collections::HashSet::new();
        let mut stepped_round = false;
        let mut fk = Vec::new();
        let mut by: std::collections::BTreeMap<String, (f32, f32)> = Default::default();
        // (seconds, speed m/s, turn rad/s)
        let plan = [(4.0, at(0.25), 0.0), (4.0, at(1.2), 0.0), (4.0, at(2.6), 0.3), (3.0, at(7.0), 0.0), (3.0, 0.0, 0.0), (3.0, 0.0, 1.2), (2.0, 0.0, 0.0)];
        let mut t_s = 0.0f32;
        for (secs, want, turn) in plan {
            for _ in 0..(secs / dt) as usize {
                t_s += dt;
                speed += (want - speed) * (dt * 3.0);
                yaw += turn * dt;
                pos += Quat::from_rotation_y(yaw) * Vec3::new(0.0, 0.0, -speed * dt);
                let inp = Input {
                    dt,
                    speed,
                    moving: want > 0.0,
                    alarm: false,
                    on_ground: true,
                    pos,
                    yaw,
                    player: Vec3::new(500.0, 0.0, 0.0),
                    wary: 0.0,
                    ground: &flat,
                    water: None,
                    hide: false,
                    pivot,
                    scale: 1.0,
                    lift: 0.0,
                    feet: Some(&flat),
                };
                life.act = if want > 0.0 { crate::anim::life::Act::Walk } else { crate::anim::life::Act::Stand };
                life.step(&rig, voxel, &inp);
                let pose = life.compose(&rig, voxel);
                let s = life.stride.as_ref().expect("no stride made");
                gaits.insert(s.gait);
                if want == 0.0 && turn > 0.0 {
                    stepped_round |= s.feet.iter().any(|f| matches!(f, Foot::Up { .. }));
                }
                let key = format!("{:?}{}", s.gait, if want > 0.0 { "" } else { " standing" });
                if let Some(p) = &prev {
                    for (i, (a, b)) in pose.bones.iter().zip(&p.bones).enumerate() {
                        let d = (*a - *b).abs().max_element();
                        if d > 0.4 && lur_base::knob::STRIDE_TRACE.is_set() {
                            let k = s.legs.iter().position(|l| l.upper == i || l.lower == Some(i) || l.foot == Some(i));
                            println!("{:>6.2}s {} {d:.2} {:?} {:.2} m/s ph {:.2} foot {:?} at {:?}", t_s, rig.bones[i].name, s.gait, speed, life.phase, k.map(|k| s.feet[k]), k.map(|k| s.at[k]));
                        }
                        let e = by.entry(key.clone()).or_insert((0.0f32, 0.0f32));
                        e.0 = e.0.max(d);
                        if d > worst_joint.0 {
                            worst_joint = (d, format!("{} at {:?} {:.1} m/s", rig.bones[i].name, s.gait, speed));
                        }
                    }
                }
                // The drawn foot of each planted leg against where it was set.
                super::super::forward(&rig, &pose, voxel, pivot, &mut fk);
                for (k, leg) in s.legs.iter().enumerate() {
                    if let Foot::Down(at) = s.feet[k] {
                        let (j, q) = fk[leg.lower.unwrap_or(leg.upper)];
                        let end = if leg.lower.is_some() { leg.shin } else { leg.thigh };
                        let drawn = j + q * (end * voxel) - Vec3::Y * leg.ankle * voxel;
                        let off = drawn.distance(at);
                        if off > 0.05 * hip && lur_base::knob::STRIDE_TRACE.is_set() {
                            println!("{:>6.2}s foot {} off {off:.3} {:?} {:.2} m/s drawn {drawn:.3} at {at:.3}", t_s, rig.bones[leg.upper].name, s.gait, speed);
                        }
                        let e = by.entry(key.clone()).or_insert((0.0f32, 0.0f32));
                        e.1 = e.1.max(off);
                        if off > worst_foot.0 {
                            worst_foot = (off, format!("{} at {:?} {:.1} m/s", rig.bones[leg.upper].name, s.gait, speed));
                        }
                    }
                }
                prev = Some(pose);
            }
        }
        println!("{name}: joint {:.3} rad ({}); foot {:.3} m ({})", worst_joint.0, worst_joint.1, worst_foot.0, worst_foot.1);
        for (k, (j, f)) in &by {
            println!("  {k:<16} joint {j:.3} rad  foot {f:.3} m");
        }
        let s = life.stride.as_ref().unwrap();
        let (two, stiff) = (s.two, s.stiff);
        assert!(gaits.contains(if two { &Gait::Gallop } else { &Gait::Canter }), "{name} never changed up: {gaits:?}");
        for (k, (j, f)) in &by {
            // A galloping deer's knee folds and unfolds in a fifth of a
            // second, so fast gaits move a joint further in a step.
            // A short leg swings quicker, by the root of its length.
            let quick = (0.75 / hip).sqrt().clamp(1.0, 1.5);
            // A pterosaur takes off rather than run flat out.
            let quick = if rig.spreads() { quick * 1.3 } else { quick };
            let most = quick * if k.starts_with("Gallop") { 0.8 } else if k.starts_with("Canter") { 0.65 } else { 0.42 };
            assert!(*j < most, "{name} {k}: a joint jumped {j:.3} rad");
            // A planted foot is drawn within 5% of the hip height of where
            // it was set (the leg can't quite reach at the ends of a stride).
            // Nor can a one-bone leg shorten to pass over its foot: at a gallop
            // the feet dip into the ground, without slipping along it.
            assert!(*f < if stiff { 0.1 } else { 0.05 } * hip, "{name} {k}: a planted foot was drawn {f:.3} m off");
        }
        assert!(stepped_round, "the {name} turned on the spot without a step");
        let s = life.stride.as_ref().unwrap();
        assert!(s.feet.iter().filter(|f| matches!(f, Foot::Up { .. })).count() <= 1, "still stepping after standing");
    }

    #[test]
    fn the_knee_bends_the_way_the_leg_does() {
        let thigh = Vec3::new(0.0, -0.45, 0.0);
        let shin = Vec3::new(0.0, -0.45, 0.0);
        let to = Vec3::new(0.0, -0.6, 0.0);
        // A foreleg's knee goes forward (-z), a hind leg's back.
        let (p1, _, _) = reach(thigh, shin, to, 1.0);
        assert!(p1 > 0.1, "foreleg thigh pitch {p1}");
        let (p1, _, _) = reach(thigh, shin, to, -1.0);
        assert!(p1 < -0.1, "hind thigh pitch {p1}");
    }
}
