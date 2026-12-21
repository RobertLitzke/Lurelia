//! Planted feet and a gait with weight in it (docs/ANIMATION.md "Stride"),
//! for a four-legged rig with two-bone legs and a `stride` block.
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

/// A leg the stride moves: two bones off the body.
#[derive(Clone, Debug)]
struct Leg {
    upper: usize,
    lower: usize,
    front: bool,
    left: bool,
    /// Rest vectors, model voxels: hip to knee, and knee to foot.
    thigh: Vec3,
    shin: Vec3,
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
fn duty(g: Gait) -> f32 {
    match g {
        Gait::Walk => 0.6,
        Gait::Trot => 0.42,
        Gait::Canter => 0.38,
        Gait::Gallop | Gait::Bound => 0.3,
    }
}

/// Where in the stride a foot comes down.
fn touchdown(g: Gait, front: bool, left: bool) -> f32 {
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
fn sweep(g: Gait) -> f32 {
    match g {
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
pub fn cycle(g: Gait) -> f32 {
    sweep(g) / duty(g)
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

/// How far the body is let down standing, in hip heights: a rig's legs are
/// straight at rest, and a little bend lets a foot stand off from under its
/// hip and still reach the ground.
const STAND_SINK: f32 = 0.035;

/// The share of a straight leg's length a foot is set down within.
const REACH_SHARE: f32 = 0.975;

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
/// How long a step while standing takes, seconds.
const STEP_S: f32 = 0.28;
/// Seconds between shifts of weight while standing, the least and most.
const SHIFT_S: [f32; 2] = [5.0, 14.0];

impl Stride {
    /// The stride for `rig`, if it has a `stride` block and four two-bone
    /// legs to stride on.
    pub fn new(rig: &Rig, seed: u32) -> Option<Stride> {
        let def = rig.stride.as_ref()?;
        let mut legs = Vec::new();
        for i in 0..rig.bones.len() {
            if !motors::upper_leg(rig, i) {
                continue;
            }
            let lower = rig.bones.iter().position(|b| b.parent == Some(i) && b.role == Role::Leg)?;
            let (hip, knee) = (rig.bones[i].joint, rig.bones[lower].joint);
            // The foot: the lowest point of the lower part's hull, else
            // straight under the knee on the model's floor.
            let rest = rig.bones[lower].hull.iter().copied().min_by(|a, b| a.y.total_cmp(&b.y)).unwrap_or(Vec3::new(knee.x, rig.floor, knee.z));
            let rest = Vec3::new(knee.x, rest.y, rest.z);
            let ang = |v: Vec3| (-v.z).atan2(-v.y);
            let lean = ang(knee - hip) - ang(rest - hip);
            let front = rig.bones[i].pair == 0;
            let bend = if lean.abs() > 0.02 { lean.signum() } else if front { 1.0 } else { -1.0 };
            legs.push(Leg {
                upper: i,
                lower,
                front,
                left: rig.bones[i].side <= 0.0,
                thigh: knee - hip,
                shin: rest - knee,
                rest,
                hip,
                len: (knee - hip).length() + (rest - knee).length(),
                bend,
            });
        }
        if legs.len() != 4 {
            return None;
        }
        let n = legs.len();
        let mut rng = Rng::walker(seed | 1);
        Some(Stride {
            legs,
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
            shift_in: SHIFT_S[0] + rng.unit() * (SHIFT_S[1] - SHIFT_S[0]),
            reach: 0.0,
            yaw_rate: 0.0,
            grounded: 1.0,
        })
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
        self.phase = phase;
        self.moving = moving;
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
                let far = ((REACH_SHARE * l.len * vs).powi(2) - h * h).max(0.0).sqrt();
                ((l.hip.z - self.pivot.z) * vs, far)
            })
            .collect();
        // Under each hip, on the ground.
        let neutral: Vec<Vec3> = (0..self.legs.len())
            .map(|i| {
                let l = (self.legs[i].rest - self.pivot) * vs + self.aim[i] * (1.0 - moving);
                Vec3::new(l.x, ground(l), l.z)
            })
            .collect();
        // Moved further than a stride in a step (set down somewhere new), it
        // stands afresh.
        let lost = self.feet.iter().zip(&neutral).any(|(f, n)| match f {
            Foot::Down(at) | Foot::Up { from: at, .. } => Vec3::new(at.x - n.x, 0.0, at.z - n.z).length() > 3.0 * self.leg_m,
        });
        if first || lost {
            for (f, n) in self.feet.iter_mut().zip(&neutral) {
                *f = Foot::Down(*n);
            }
        }
        // Where a foot in the air is going: ahead of its hip by half the
        // ground it will pass over while down, on the ground there.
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
        let mut out: Vec<(f32, usize)> = Vec::new();
        if !striding {
            // Turning on the spot, a foot steps as soon as it would be out of
            // place by the end of a step.
            let ahead = Quat::from_rotation_y(-(self.yaw_rate * STEP_S).clamp(-0.5, 0.5));
            for i in 0..self.legs.len() {
                if let Foot::Down(at) = self.feet[i] {
                    let soon = ahead * at;
                    let off = Vec3::new(soon.x - neutral[i].x, 0.0, soon.z - neutral[i].z).length();
                    let gone = off > (STEP_SHARE * self.leg_m).min(0.8 * limit[i].1) || behind(i, at) || at.z < limit[i].0 - limit[i].1;
                    let shift = off > 0.03 * self.leg_m && self.aim[i] != Vec3::ZERO && moving < 0.05;
                    if gone || shift {
                        out.push((off, i));
                    }
                }
            }
            out.sort_by(|a, b| b.0.total_cmp(&a.0));
        }
        for (_, i) in out {
            if stepping >= 2 {
                break;
            }
            if let Foot::Down(at) = self.feet[i] {
                stepping += 1;
                self.feet[i] = Foot::Up { from: at, t: 0.0, dur: STEP_S, lift: lift * 0.6 };
            }
        }
        for i in 0..self.legs.len() {
            let leg = &self.legs[i];
            let foot = self.feet[i];
            self.feet[i] = match foot {
                Foot::Up { from, t, dur, lift } => {
                    let t = t + dt;
                    if t >= dur {
                        if leg.front {
                            self.nod = 1.0;
                        }
                        let lead = if striding { 0.0 } else { 0.5 * STEP_S };
                        Foot::Down(Quat::from_rotation_y((self.yaw_rate * lead).clamp(-0.5, 0.5)) * target(i))
                    } else {
                        Foot::Up { from, t, dur, lift }
                    }
                }
                Foot::Down(at) if striding => {
                    let u = (phase - touchdown(gait, leg.front, leg.left)).rem_euclid(1.0);
                    if u >= duty(gait) || behind(i, at) {
                        // Lifted late (a change of gait or speed), it lands a
                        // little late rather than being flung forward.
                        let swing = (1.0 - duty(gait)) * cycle_s;
                        let dur = if u >= duty(gait) { (1.0 - u) * cycle_s } else { swing };
                        let dur = dur.max(0.7 * swing).clamp(0.12, 0.8);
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
                    let lead = left + if striding { 0.0 } else { 0.5 * STEP_S };
                    let land = Quat::from_rotation_y((self.yaw_rate * lead).clamp(-0.5, 0.5)) * target(i) + Vec3::new(0.0, 0.0, -inp.speed * moving * left);
                    let arc = (PI * u).sin();
                    from.lerp(land, s) + Vec3::Y * lift * arc * arc
                }
            };
        }
        // The body's answers.
        self.nod *= (-dt / 0.16).exp();
        let hind = |left: bool| self.legs.iter().zip(&self.feet).any(|(l, f)| !l.front && l.left == left && matches!(f, Foot::Down(_)));
        let roll_want = if striding && gait == Gait::Walk { 0.035 * ((hind(true) as i32 - hind(false) as i32) as f32) } else { 0.0 };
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
        match self.gait {
            Gait::Walk => pose.root.y -= 0.025 * leg_m * (2.0 * ph).sin().abs() * m * w,
            Gait::Trot => pose.root.y -= 0.035 * leg_m * (2.0 * ph).sin().abs() * m * w,
            // Rocking, kept small, and the rise and fall below the height
            // the feet were reckoned from, so planted feet are still reached.
            Gait::Canter => {
                pose.bones[0].x += 0.05 * (ph + 1.2).sin() * m * w;
                pose.root.y += 0.03 * leg_m * ((ph + 0.6).sin() - 1.0) * m * w;
            }
            Gait::Gallop | Gait::Bound => {
                pose.bones[0].x += 0.07 * (ph + 1.2).sin() * m * w;
                pose.root.y += 0.04 * leg_m * ((ph + 0.6).sin() - 1.0) * m * w;
            }
        }
        // Leaning: into a turn, forward speeding up, back slowing down; the
        // hips rolling over the hind foot that carries them; and standing,
        // a slow sway of its weight.
        let lean_roll = (turn * self.speed * 0.045).clamp(-0.12, 0.12);
        let lean_pitch = (-self.accel * 0.02).clamp(-0.07, 0.07);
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
        pose.root.y -= rise;
        // The legs reach their feet.
        let mut fk = Vec::with_capacity(rig.bones.len());
        super::forward(rig, pose, self.vs, self.pivot, &mut fk);
        for (i, leg) in self.legs.iter().enumerate() {
            let (hip, _) = fk[leg.upper];
            let parent = rig.bones[leg.upper].parent.map_or(Quat::IDENTITY, |p| fk[p].1);
            let to = parent.inverse() * (self.at[i] - hip);
            let (p1, r1, p2) = reach(leg.thigh * self.vs, leg.shin * self.vs, to, leg.bend);
            let (u, l) = (&mut pose.bones[leg.upper], leg.lower);
            u.x += (p1 - u.x) * w;
            u.z += (r1 - u.z) * w;
            pose.bones[l].x += (p2 - pose.bones[l].x) * w;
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

    /// How far the body is let down, metres: more as it goes faster.
    fn drop(&self) -> f32 {
        (sink(self.gait) * self.moving + STAND_SINK * (1.0 - self.moving)) * self.leg_m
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

/// The turns that put a two-bone leg's foot at `to` (from the hip, in the
/// parent's frame, metres): the upper bone's pitch and roll and the lower
/// bone's pitch, each from rest. `thigh` and `shin` are the rest vectors
/// (metres, parent frame), `bend` which way the middle joint bends. A foot
/// out of reach is reached for as far as the leg goes.
pub fn reach(thigh: Vec3, shin: Vec3, to: Vec3, bend: f32) -> (f32, f32, f32) {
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
    fn creature(name: &str) -> (Rig, f32, Vec3, super::super::life::Table) {
        use crate::library::Library;
        use crate::world::shape;
        let (lib, _) = Library::load(&crate::library::data_root());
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
    fn the_graceful_five_keep_their_feet_through_every_gait() {
        for name in ["deer", "elk", "coyote", "bison", "horse"] {
            if lur_base::knob::STRIDE_ONLY.get().is_some_and(|o| o != name) {
                continue;
            }
            keeps_its_feet(name);
        }
    }

    fn keeps_its_feet(name: &str) {
        use super::super::life::{Input, Life};
        let (rig, voxel, pivot, table) = creature(name);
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
                        if d > 0.6 && lur_base::knob::STRIDE_TRACE.is_set() {
                            let k = s.legs.iter().position(|l| l.upper == i || l.lower == i);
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
                        let (j, q) = fk[leg.lower];
                        let drawn = j + q * (leg.shin * voxel);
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
        assert!(gaits.contains(&Gait::Canter), "{name} never cantered: {gaits:?}");
        for (k, (j, f)) in &by {
            // A galloping deer's knee folds and unfolds in a fifth of a
            // second, so fast gaits move a joint further in a step.
            let most = if k.starts_with("Gallop") { 0.8 } else if k.starts_with("Canter") { 0.65 } else { 0.42 };
            assert!(*j < most, "{name} {k}: a joint jumped {j:.3} rad");
            // A planted foot is drawn within 5% of the hip height of where
            // it was set (the leg can't quite reach at the ends of a stride).
            assert!(*f < 0.05 * hip, "{name} {k}: a planted foot was drawn {f:.3} m off");
        }
        assert!(stepped_round, "the {name} turned on the spot without a step");
        let s = life.stride.as_ref().unwrap();
        assert!(s.feet.iter().all(|f| matches!(f, Foot::Down(_))), "a foot still in the air after standing");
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
