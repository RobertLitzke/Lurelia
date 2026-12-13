//! A biped driven by a body rather than by an activity table.
//!
//! `life.rs` animates an animal that decides for itself what to do: it picks
//! an activity, and the pose follows from it. A fighter is the other way
//! round. Something else -- a player's keys or a brain filling in the same
//! `Pilot` -- has already decided where the body is going, and this file's
//! only job is to show that honestly: which way it is moving relative to the
//! way it is facing, whether its feet are on the ground, how far it is
//! crouched, where it is looking, whether it has a weapon up, and whether it
//! is still alive.
//!
//! So the state here is not "walking" or "idle". It is a handful of
//! continuous quantities, each smoothed toward what the body is actually
//! doing, which is what lets a bot strafe out of a sprint into a jump and
//! read as one movement rather than as three clips.
//!
//! What it draws on: `motors.rs` for the stride, the postures and the look,
//! `ragdoll.rs` for the death. Everything a shooter needs beyond that -- the
//! weapon hold, the strafe, the jump and landing, the recoil, the turn -- is
//! here, because none of it means anything to an animal.

use super::motors::{self, Gait};
pub use super::undead::Walk;
use super::{ragdoll::Ragdoll, Pose, Rig};
use crate::anim::{Plan, Role};
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::TAU;

/// Below this, the body counts as standing still.
const STILL: f32 = 0.35;
/// Seconds a landing takes to absorb.
const LAND_S: f32 = 0.32;
/// Seconds the push of a jump shows for.
const JUMP_S: f32 = 0.25;
/// The most of a dead body's own acceleration that reaches its limbs,
/// metres a second squared. The blast that throws a body changes its
/// velocity in one step, which is an acceleration of hundreds: fed in whole
/// it put every joint at its stop in that one step and the body stayed
/// arched and splayed for the rest of its flight. A jolt, not a crushing.
pub const SHAKE_MOST: f32 = 30.0;

/// What the body is doing this step. Everything the figure knows.
#[derive(Clone, Copy, Debug)]
pub struct Drive {
    pub dt: f32,
    /// World velocity, metres a second.
    pub vel: Vec3,
    /// Which way the body faces, radians.
    pub yaw: f32,
    /// Where it is looking, radians; positive is up.
    pub pitch: f32,
    pub on_ground: bool,
    /// 0 standing, 1 fully crouched.
    pub crouch: f32,
    pub sprint: bool,
    /// A weapon is out and up. A sprint drops it on its own.
    pub holding: bool,
    /// How the weapon is held.
    pub grasp: Grasp,
}

/// How a body holds what is in its hands, in metres of the gun's own frame
/// (x right, y up, -z toward the muzzle) from the foot of its grip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grasp {
    pub style: Style,
    /// The bore's height above the grip's foot.
    pub bore: f32,
    /// How far the grip is ahead of where the gun is braced: the butt in the
    /// shoulder for a long gun, the chest for a pistol held out.
    pub reach: f32,
    /// Where the left hand goes; None leaves it free.
    pub fore: Option<Vec3>,
}

/// The ways a weapon is carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// Butt in the right shoulder, left hand forward under the barrel.
    Shoulder,
    /// Over the shoulder, sighted along the top: a rocket tube.
    Tube,
    /// Both arms out, both hands round the grip.
    Pistol,
    /// The right hand only, held out and a little low: a knife.
    One,
    /// Both hands on a haft, swung: a shovel.
    Haft,
}

impl Default for Grasp {
    /// The arena's guns: shouldered, the left hand fifteen centimetres
    /// ahead of the grip under the barrel.
    fn default() -> Grasp {
        Grasp { style: Style::Shoulder, bore: GUN_BORE, reach: GUN_REACH, fore: Some(Vec3::new(-0.02, GUN_BORE - 0.06, -0.15)) }
    }
}

impl Default for Drive {
    fn default() -> Self {
        Self {
            dt: 1.0 / 30.0,
            vel: Vec3::ZERO,
            yaw: 0.0,
            pitch: 0.0,
            on_ground: true,
            crouch: 0.0,
            sprint: false,
            holding: true,
            grasp: Grasp::default(),
        }
    }
}

/// A figure's pose and the gun's place in its hands, body-local, as
/// `Figure::snap` takes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snap {
    pub pose: Pose,
    pub gun: (Vec3, Quat),
}

impl Snap {
    /// Part way from `self` to `b`.
    pub fn lerp(&self, b: &Snap, k: f32) -> Snap {
        Snap {
            pose: self.pose.lerp(&b.pose, k),
            gun: (self.gun.0.lerp(b.gun.0, k), self.gun.1.slerp(b.gun.1, k)),
        }
    }
}

/// A posed biped, and everything that is still settling.
pub struct Figure {
    pub pose: Pose,
    pub prev: Pose,
    /// How it walks: a person's walk, or one of a zombie's (`undead.rs`).
    pub walk: Walk,
    /// Where it is in the stride, in cycles.
    phase: f32,
    gait: Gait,
    from: Gait,
    /// How far the change of gait has gone, 0..1.
    mix: f32,
    /// Smoothed speed along the body's own axes: x right, y forward.
    mv: Vec2,
    /// 0 standing still, 1 striding.
    stride_w: f32,
    /// Seconds off the ground.
    air: f32,
    /// What is left of a landing and of a jump's push, 1 down to 0.
    land: f32,
    jump: f32,
    was_ground: bool,
    crouch: f32,
    /// 0 weapon down, 1 weapon up.
    hold: f32,
    /// Smoothed aim: where it is looking, and how fast it is turning.
    pitch: f32,
    turn: f32,
    last_yaw: f32,
    /// Recoil, as a spring.
    kick: f32,
    kick_v: f32,
    t: f32,
    seed: f32,
    /// Dead: nothing is holding it up any more.
    ragdoll: Option<Box<Ragdoll>>,
    /// The velocity the last step was driven with, so a corpse's limbs can
    /// be shaken by what the body itself is doing: the lurch of the blast
    /// that threw it and the stop when it meets a wall.
    last_vel: Vec3,
    /// The gun, body-local: its grip foot (metres, from a pivot at the
    /// origin, as `anim::forward` gives with `Vec3::ZERO`) and how it is
    /// turned. This step's and the last, for drawing between them.
    gun: (Vec3, Quat),
    gun_prev: (Vec3, Quat),
    /// Climbing over something, 0 to 1 through the climb, or None. The body
    /// is moved by whoever started it (the zombie round's `vault`); this is
    /// only the limbs: hands up to the top, a knee up, over on the hands,
    /// legs down for the drop.
    pub vault: Option<f32>,
}

impl Figure {
    pub fn new(rig: &Rig, seed: u32) -> Self {
        let n = rig.bones.len();
        let s = (seed & 0xffff) as f32 / 65536.0;
        Self {
            pose: Pose::rest(n),
            prev: Pose::rest(n),
            walk: Walk::Upright,
            phase: s,
            gait: Gait::Walk,
            from: Gait::Walk,
            mix: 1.0,
            mv: Vec2::ZERO,
            stride_w: 0.0,
            air: 0.0,
            land: 0.0,
            jump: 0.0,
            was_ground: true,
            crouch: 0.0,
            hold: 1.0,
            pitch: 0.0,
            turn: 0.0,
            last_yaw: 0.0,
            kick: 0.0,
            kick_v: 0.0,
            t: s * 40.0,
            seed: s * 10.0,
            ragdoll: None,
            last_vel: Vec3::ZERO,
            gun: (Vec3::new(0.15, 1.1, -0.3), Quat::IDENTITY),
            gun_prev: (Vec3::new(0.15, 1.1, -0.3), Quat::IDENTITY),
            vault: None,
        }
    }

    pub fn dead(&self) -> bool {
        self.ragdoll.is_some()
    }

    /// Let go: from this moment the body falls where it stands.
    pub fn die(&mut self, rig: &Rig, voxel: f32, seed: u32) {
        if self.ragdoll.is_none() {
            self.ragdoll = Some(Box::new(Ragdoll::new(rig, voxel, seed)));
        }
    }

    /// Thrown by whatever killed it: `speed` is how fast the body is leaving
    /// the ground, metres a second. A shot that only knocks a man down
    /// leaves him where he stood; a rocket sends him over the railing.
    pub fn hurl(&mut self, rig: &Rig, speed: f32, seed: u32) {
        if let Some(r) = self.ragdoll.as_mut() {
            r.hurl(rig, speed, seed);
        }
    }

    /// Back on its feet, whole.
    pub fn revive(&mut self) {
        self.ragdoll = None;
        self.vault = None;
        self.last_vel = Vec3::ZERO;
        self.land = 0.0;
        self.jump = 0.0;
        self.kick = 0.0;
        self.kick_v = 0.0;
    }

    /// Driven back by a shot: `deg` is the weapon's kick.
    pub fn fired(&mut self, deg: f32) {
        self.kick = (self.kick + deg * 0.02).min(0.45);
    }

    /// The pose to draw between two fixed steps.
    pub fn at(&self, alpha: f32) -> Pose {
        self.prev.lerp(&self.pose, alpha)
    }

    /// What it takes to draw the figure as it is `alpha` into the step, and
    /// nothing of what is still settling: for a recording of it.
    pub fn snap(&self, alpha: f32) -> Snap {
        Snap {
            pose: self.at(alpha),
            gun: (self.gun_prev.0.lerp(self.gun.0, alpha), self.gun_prev.1.slerp(self.gun.1, alpha)),
        }
    }

    /// A figure standing still in a recorded pose, to be drawn as a live
    /// one is (at any alpha).
    pub fn posed(rig: &Rig, snap: &Snap) -> Figure {
        let mut f = Figure::new(rig, 0);
        f.pose = snap.pose.clone();
        f.prev = snap.pose.clone();
        f.gun = snap.gun;
        f.gun_prev = snap.gun;
        f
    }

    /// One fixed step.
    pub fn step(&mut self, rig: &Rig, voxel: f32, d: &Drive) {
        let dt = d.dt.max(1e-4);
        self.t += dt;
        let leg_m = (motors::hip(rig) * voxel).max(0.05);
        if let Some(r) = self.ragdoll.as_mut() {
            // What the body is doing to the limbs hanging off it, in the
            // body's own frame: its acceleration. Flying through the air
            // that is nothing much; hitting a wall at ten metres a second
            // is what throws the arms forward.
            let acc = (d.vel - self.last_vel) / dt;
            self.last_vel = d.vel;
            let (sy, cy) = d.yaw.sin_cos();
            let shake = Vec3::new(acc.x * cy - acc.z * sy, acc.y, -acc.x * sy - acc.z * cy).clamp_length_max(SHAKE_MOST);
            r.aloft(!d.on_ground);
            r.step(rig, dt, shake);
            self.prev = std::mem::replace(&mut self.pose, r.pose.clone());
            if self.prev.bones.len() != self.pose.bones.len() {
                self.prev = self.pose.clone();
            }
            return;
        }
        let k = |rate: f32| (dt * rate).min(1.0);

        // Velocity in the body's own frame: +y forward, +x to its right.
        let (sy, cy) = d.yaw.sin_cos();
        let want = Vec2::new(d.vel.x * cy - d.vel.z * sy, -d.vel.x * sy - d.vel.z * cy);
        self.mv += (want - self.mv) * k(10.0);
        let speed = self.mv.length();
        self.stride_w += ((speed / STILL).clamp(0.0, 1.0) - self.stride_w) * k(8.0);

        // Gait, and the stride itself. A body that is mostly sliding sideways
        // still takes steps, so the cycle is advanced by the whole speed and
        // only shared out between the fore-and-aft swing and the side step.
        let g = motors::gait_for(Some(Plan::Biped), speed, leg_m);
        if self.stride_w < 0.05 {
            self.gait = g;
            self.mix = 1.0;
        }
        let cadence = self.walk.stride().1;
        self.phase += speed * dt / (self.gait.cycle_for(Some(Plan::Biped)) * leg_m * cadence).max(0.05);
        if self.phase >= 1.0 {
            self.phase = self.phase.fract();
            if g != self.gait {
                self.from = self.gait;
                self.gait = g;
                self.mix = 0.0;
            }
        }
        self.mix = (self.mix + dt / 0.25).min(1.0);

        // Off the ground, and what the landing costs.
        if d.on_ground {
            if !self.was_ground {
                self.land = (self.air / 0.5).clamp(0.25, 1.0);
            }
            self.air = 0.0;
        } else {
            if self.was_ground {
                self.jump = 1.0;
            }
            self.air += dt;
        }
        self.was_ground = d.on_ground;
        self.land = (self.land - dt / LAND_S).max(0.0);
        self.jump = (self.jump - dt / JUMP_S).max(0.0);

        self.crouch += (d.crouch.clamp(0.0, 1.0) - self.crouch) * k(9.0);
        // The weapon comes down at a sprint and while falling, and back up
        // sooner than it went down: being slow to raise a gun is a death.
        let up = if d.holding && !(d.sprint && speed > 4.5) { 1.0 } else { 0.0 };
        self.hold += (up - self.hold) * k(if up > 0.0 { 9.0 } else { 5.0 });
        self.pitch += (d.pitch.clamp(-1.4, 1.4) - self.pitch) * k(12.0);
        let rate = crate::util::wrap_angle(d.yaw - self.last_yaw) / dt;
        self.last_yaw = d.yaw;
        self.turn += (rate.clamp(-4.0, 4.0) - self.turn) * k(6.0);
        let (kk, kv) = crate::player::smooth_damp(self.kick, self.kick_v, 0.12, dt);
        self.kick = kk;
        self.kick_v = kv;

        self.prev = std::mem::take(&mut self.pose);
        let (pose, gun) = self.compose(rig, voxel, leg_m, d);
        self.pose = pose;
        self.gun_prev = self.gun;
        self.gun = gun.unwrap_or(self.gun);
        if self.prev.bones.len() != self.pose.bones.len() {
            self.prev = self.pose.clone();
        }
    }

    fn compose(&self, rig: &Rig, voxel: f32, leg_m: f32, d: &Drive) -> (Pose, Option<(Vec3, Quat)>) {
        let mut p = motors::posture(rig, 0.0, false, leg_m);
        // How the movement is shared between walking and side-stepping. The
        // fore-and-aft cycle runs backwards when the body is backing up.
        let speed = self.mv.length();
        let (fwd, side) = if speed > 1e-3 { (self.mv.y / speed, self.mv.x / speed) } else { (1.0, 0.0) };
        let w = self.stride_w * (1.0 - self.crouch * 0.45);
        let phase = self.walk.bend(if fwd < 0.0 { -self.phase } else { self.phase });
        let amp = self.walk.stride().0;
        motors::gait(rig, &mut p, self.gait, phase, w * amp * fwd.abs() * self.mix, leg_m);
        motors::gait(rig, &mut p, self.from, phase, w * amp * fwd.abs() * (1.0 - self.mix), leg_m);
        side_step(rig, &mut p, self.phase, w * amp * side.abs(), side.signum(), leg_m);
        // Backing up: the body leans away from where it is going and the
        // steps are shorter, which is most of what tells a backpedal apart
        // from a walk seen from behind.
        if fwd < 0.0 {
            lean(rig, &mut p, 0.14 * w * fwd.abs());
        }

        crouch(rig, &mut p, self.crouch, leg_m);
        match self.vault {
            Some(v) => vault(rig, &mut p, v),
            None => {
                airborne(rig, &mut p, self.air, self.jump, d.vel.y, leg_m);
                absorb(rig, &mut p, self.land, leg_m);
            }
        }
        // Leaning into a turn, and into a hard strafe.
        p.bones[0].z += (self.turn * 0.07 + side * w * 0.10).clamp(-0.3, 0.3);

        // Where it is looking. The head carries the aim; the chest takes a
        // share of it so the whole body reads as pointed at something, and
        // the shoulders stay level with the hips while it does.
        motors::look(rig, &mut p, 0.0, self.pitch);
        let chest = (self.pitch * 0.3).clamp(-0.35, 0.35) * self.hold;
        for i in 0..rig.bones.len() {
            if rig.bones[i].role == Role::Spine {
                p.bones[i].x += chest * 0.5;
            }
        }

        // A zombie's way of walking, over all of that.
        super::undead::pose(rig, &mut p, self.walk, phase, self.stride_w, self.t, self.seed, leg_m);

        motors::breathe(&mut p, self.t, 2.2, leg_m);
        // Standing still, the weight shifts from one foot to the other: a
        // figure that holds perfectly still reads as a prop.
        let idle = (1.0 - self.stride_w) * (1.0 - self.crouch * 0.5);
        if idle > 0.0 {
            let s = (self.t * 0.6 + self.seed).sin();
            p.bones[0].z += 0.035 * s * idle;
            p.bones[0].y += 0.05 * (self.t * 0.37 + self.seed).sin() * idle;
            p.root.y -= 0.01 * leg_m * (1.0 + s) * idle;
        }
        // The gun last, once the trunk is wherever everything else put it:
        // the arms are solved onto it rather than swinging.
        let gun = d.holding.then(|| weapon(rig, &mut p, voxel, self.hold, self.pitch, self.kick, &d.grasp));
        (p, gun)
    }

    /// Where a held weapon sits, in the world: its grip point, the yaw to
    /// draw it at, and the turn that points it along the aim.
    ///
    /// Taken from the hand itself rather than from a fixed offset on the
    /// body, so the gun goes where the arms went -- down at a sprint, up
    /// into the aim, back with the recoil -- without any of that being said
    /// twice. Only the direction is the aim's, because a shot has to leave
    /// along the line the bot is actually shooting.
    #[allow(clippy::too_many_arguments)]
    pub fn grip(&self, _rig: &Rig, voxel: f32, scale: f32, pivot: Vec3, at: Vec3, yaw: f32, _pitch: f32, alpha: f32) -> (Vec3, f32, Quat) {
        let pos = self.gun_prev.0.lerp(self.gun.0, alpha) * scale - pivot * voxel * scale;
        let rot = self.gun_prev.1.slerp(self.gun.1, alpha);
        (at + Quat::from_rotation_y(yaw) * pos, yaw, rot)
    }
}

/// The bone a weapon is held in: the end of the right arm, or the deepest
/// arm bone there is on that side.
#[cfg(test)]
pub fn hand_bone(rig: &Rig) -> Option<usize> {
    (0..rig.bones.len())
        .filter(|&i| rig.bones[i].role == Role::Arm && rig.bones[i].side > 0.0)
        .max_by_key(|&i| motors::depth(rig, i))
}

/// Tip the trunk forward by `a` radians in all (backward if negative),
/// shared over the spine bones so the legs, which hang off the root, stay
/// where the gait put them. On a bone that points up, a positive x turn tips
/// it backwards; this is the one place that has to remember that.
fn lean(rig: &Rig, p: &mut Pose, a: f32) {
    let n = rig.bones.iter().filter(|b| b.role == Role::Spine).count();
    if n == 0 {
        return;
    }
    for i in 0..rig.bones.len() {
        if rig.bones[i].role == Role::Spine {
            p.bones[i].x -= a / n as f32;
        }
    }
}

/// Crouching: the knees fold, the hips drop and the back comes forward over
/// them. `w` is 0 standing, 1 all the way down.
fn crouch(rig: &Rig, p: &mut Pose, w: f32, leg_m: f32) {
    if w <= 0.0 {
        return;
    }
    for i in 0..rig.bones.len() {
        let b = &rig.bones[i];
        if b.role != Role::Leg {
            continue;
        }
        match motors::depth(rig, i) {
            0 => p.bones[i].x += 1.15 * w,
            1 => p.bones[i].x -= 2.0 * w,
            _ => p.bones[i].x += 0.85 * w,
        }
    }
    lean(rig, p, 0.35 * w);
    p.root.y -= 0.6 * leg_m * w;
}

/// Off the ground: the push of the jump, the tuck at the top, and the legs
/// reaching for the ground on the way down.
fn airborne(rig: &Rig, p: &mut Pose, air: f32, jump: f32, vy: f32, leg_m: f32) {
    if air <= 0.0 && jump <= 0.0 {
        return;
    }
    let up = (air > 0.0) as u8 as f32;
    // Rising: knees up under the body. Falling: legs down and apart, ready.
    let rise = (vy / 6.0).clamp(-1.0, 1.0);
    let tuck = (rise.max(0.0) * 0.8 + jump * 0.5) * up;
    let reach = (-rise).max(0.0) * up;
    for i in 0..rig.bones.len() {
        let b = &rig.bones[i];
        let (role, side, dep) = (b.role, b.side, motors::depth(rig, i));
        let e = &mut p.bones[i];
        match (role, dep) {
            (Role::Leg, 0) => e.x += 1.1 * tuck - 0.25 * reach,
            (Role::Leg, 1) => e.x -= 1.5 * tuck + 0.35 * reach,
            (Role::Leg, 2) => {
                e.x += 0.5 * tuck - 0.3 * reach;
                e.z += side * 0.15 * reach;
            }
            // The arms come up as it leaves the ground and out as it falls.
            (Role::Arm, 0) => {
                e.x -= 0.5 * tuck;
                e.z += side * 0.35 * reach;
            }
            (Role::Arm, 1) => e.x += 0.45 * tuck,
            _ => {}
        }
    }
    lean(rig, p, 0.18 * tuck - 0.05 * reach);
    p.root.y += 0.08 * leg_m * jump;
}

/// Over a hedge or a wall, `v` of the way through: both hands reach up to
/// the top and one knee comes up onto it, then the body goes over on its
/// hands with the legs tucked under, then the legs reach down for the drop.
fn vault(rig: &Rig, p: &mut Pose, v: f32) {
    let ease = |a: f32, b: f32| {
        let u = ((v - a) / (b - a)).clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    };
    let reach = ease(0.0, 0.15) * (1.0 - ease(0.4, 0.55));
    let knee = ease(0.08, 0.25) * (1.0 - ease(0.4, 0.55));
    let over = ease(0.35, 0.5) * (1.0 - ease(0.65, 0.8));
    let drop = ease(0.7, 0.8) * (1.0 - ease(0.92, 1.0));
    for i in 0..rig.bones.len() {
        let b = &rig.bones[i];
        let (role, side, dep) = (b.role, b.side, motors::depth(rig, i));
        // The leading leg is the right one.
        let lead = if side > 0.0 { 1.0 } else { 0.4 };
        let e = &mut p.bones[i];
        match (role, dep) {
            (Role::Arm, 0) => {
                e.x -= 2.3 * reach + 0.9 * over;
                e.z += side * 0.35 * drop;
            }
            (Role::Arm, 1) => e.x += 0.4 * reach + 0.25 * over,
            (Role::Leg, 0) => e.x += 1.4 * lead * knee + 1.5 * over + 0.3 * drop,
            (Role::Leg, 1) => e.x -= 1.8 * lead * knee + 2.0 * over + 0.25 * drop,
            (Role::Leg, 2) => e.x += 0.4 * over,
            _ => {}
        }
    }
    lean(rig, p, 0.25 * reach + 0.65 * over);
}

/// Taking a landing: the knees give, the hips drop and come back up.
fn absorb(rig: &Rig, p: &mut Pose, land: f32, leg_m: f32) {
    if land <= 0.0 {
        return;
    }
    // Hardest at the moment of contact, gone a third of a second later.
    let w = land * land;
    for i in 0..rig.bones.len() {
        if rig.bones[i].role != Role::Leg {
            continue;
        }
        match motors::depth(rig, i) {
            0 => p.bones[i].x += 0.85 * w,
            1 => p.bones[i].x -= 1.5 * w,
            _ => p.bones[i].x += 0.6 * w,
        }
    }
    lean(rig, p, 0.3 * w);
    p.root.y -= 0.45 * leg_m * w;
}

/// Stepping sideways: a cross-over, where the trailing leg passes in front
/// of the leading one and then behind it on the next step. `dir` is 1 to its
/// right, -1 to its left.
///
/// This is a carioca, which is how a person actually travels sideways at
/// speed and is nothing like what was here before. The old version rolled
/// both thighs out and in against each other and never let them meet, which
/// reads as a shuffle: a man sidling along a ledge, not a man fighting.
///
/// Three channels carry it and each does one job.
///
/// - Roll takes the leg sideways. A roll is a compass sweep in the frontal
///   plane, so it moves the foot a long way across for a small angle and
///   leaves the toes pointing dead ahead the whole time.
/// - Yaw turns the leg as it crosses, and this is the one that makes it
///   read. A leg that arrives on the far side of the body still pointing
///   forward is a splay; a leg that arrives turned has stepped over. The
///   sign is `-side`, which is inward for either leg, and the rotation is
///   composed Ry*Rx*Rz, so the pitch below is applied first and the yaw then
///   sweeps a leg that is already swung -- which is the cross-over itself.
/// - Pitch puts the crossing leg in front on one step and behind on the
///   next, which is what makes it a cycle rather than a repeated hop.
///
/// The two legs run a quarter of a cycle apart rather than a half: one is
/// crossing while the other is planted, and a half would have them trade
/// places in mid-air with nothing on the floor.
fn side_step(rig: &Rig, p: &mut Pose, phase: f32, w: f32, dir: f32, leg_m: f32) {
    if w <= 0.0 {
        return;
    }
    // How far each channel goes at full weight. `YAW` is held under the 0.8
    // where the hip socket starts to open a seam between two rigid parts.
    const ROLL: f32 = 0.42;
    const YAW: f32 = 0.55;
    const CROSS: f32 = 0.38;
    const KNEE: f32 = 0.8;
    for i in 0..rig.bones.len() {
        let b = &rig.bones[i];
        if b.role != Role::Leg {
            continue;
        }
        // The leg on the side it is going toward leads.
        let lead = b.side * dir > 0.0;
        let ph = phase + if lead { 0.0 } else { 0.25 };
        // Where the leg is across the body, -1 to 1 in the travel direction:
        // two steps to a cycle.
        let lat = (2.0 * TAU * ph).sin();
        // Which way it passes the other leg: in front for one step, behind
        // for the next, so it alternates over the full cycle.
        let cross = (TAU * ph).cos();
        // Off the floor through the middle of its swing.
        let lift = (2.0 * TAU * ph).cos().max(0.0);
        // How far it is onto the other leg's side of the body, which is the
        // only part of the swing that is a crossing.
        let over = (-b.side * dir * lat).max(0.0);
        match motors::depth(rig, i) {
            0 => {
                p.bones[i].z += dir * ROLL * lat * w;
                p.bones[i].y -= b.side * YAW * over * w;
                p.bones[i].x += CROSS * cross * lift * w;
            }
            // The knee folds while the foot is in the air and carries a
            // little bend the rest of the time, as a moving man's does.
            1 => p.bones[i].x -= (KNEE * lift + 0.1) * w,
            // The sole stays flatter to the floor than the thigh's roll
            // would leave it.
            _ => p.bones[i].z -= dir * ROLL * lat * 0.7 * w,
        }
    }
    // The hips dip under each step, which is twice a cycle, and the
    // shoulders turn against the legs.
    p.root.y -= 0.04 * leg_m * (1.0 - (4.0 * TAU * phase).cos()) * 0.5 * w;
    p.bones[0].y -= dir * 0.10 * (TAU * phase).sin() * w;
    p.bones[0].z += dir * 0.06 * w;
}

/// A weapon in both hands. `w` is 0 lowered (a sprint), 1 up and ready;
/// `pitch` is the aim and `kick` what the last shot did. Returns where the
/// gun is, body-local (see `Figure::gun`).
///
/// The gun is placed first and the arms are solved onto it, the way a
/// person holds one: the stock in the pocket of the right shoulder, the
/// barrel along the aim, the right hand round the grip and the left under
/// the barrel. Setting the arms' angles and hanging the gun off the hand,
/// which is what this did before, left the gun level whatever the arms
/// were doing and the forearms low, and any change to the body moved the
/// gun off the line it shoots along.
fn weapon(rig: &Rig, p: &mut Pose, voxel: f32, w: f32, pitch: f32, kick: f32, h: &Grasp) -> (Vec3, Quat) {
    let mut fk = Vec::new();
    super::forward(rig, p, voxel, Vec3::ZERO, &mut fk);
    // The arm bones by side and depth: 0 the upper arm, 2 the hand.
    let arm = |right: bool, d: u32| (0..rig.bones.len()).find(|&i| rig.bones[i].role == Role::Arm && (rig.bones[i].side > 0.0) == right && motors::depth(rig, i) == d);
    let chest = (0..rig.bones.len()).filter(|&i| rig.bones[i].role == Role::Spine).next_back();
    let (Some(sr), Some(chest)) = (arm(true, 0), chest) else {
        return (Vec3::new(0.15, 1.1, -0.3), Quat::IDENTITY);
    };
    let cq = fk[chest].1;
    // The shoulder pocket, in from the right shoulder joint and in front of
    // the chest. Lowered when the gun is down.
    let low = 1.0 - w;
    // Where the gun is braced: the shoulder pocket for a long gun, higher
    // for a tube laid over the shoulder, and for a pistol or a blade the
    // middle of the chest, from which the arms push it out.
    let brace = match h.style {
        Style::Shoulder => Vec3::new(-GUN_IN, -0.03 - 0.10 * low, -0.13),
        Style::Tube => Vec3::new(-GUN_IN * 0.5, 0.06 - 0.10 * low, -0.10),
        Style::Pistol => Vec3::new(-0.17, -0.08 - 0.12 * low, -0.12),
        Style::One => Vec3::new(-0.02, -0.18 - 0.10 * low, -0.10),
        Style::Haft => Vec3::new(-0.08, -0.22 - 0.10 * low, -0.12),
    };
    let pocket = fk[sr].0 + cq * brace;
    // Along the aim, or pointed at the floor ahead at a sprint, and kicked
    // up and back by a shot.
    // A blade or a bat has no recoil to take: the same spring is its swing,
    // a chop down and across the body to the left, pushed out at the arm's
    // full reach, and back.
    let swung = matches!(h.style, Style::One | Style::Haft);
    let swing = if swung { (kick * 30.0).min(1.0) } else { 0.0 };
    let recoil = if swung { 0.0 } else { kick };
    // Between swings a blade or a haft rests raised, ready to come down.
    let rest = if swung { 0.8 * w } else { 0.0 };
    let aim = pitch * w + LOW_READY * low + recoil * 0.5 + rest - swing * (1.3 + rest);
    let g = Quat::from_rotation_y(swing * 0.7) * Quat::from_rotation_x(aim);
    let grip = pocket + g * Vec3::new(0.0, -h.bore, -h.reach - swing * 0.12 + recoil * 0.25);
    // The wrists: the right one at the top of the grip so the hand hangs
    // down it, the left under the barrel with the hand pointing along it.
    let right = (grip + g * Vec3::new(0.0, WRIST_UP, 0.0), g);
    // A pistol's left hand closes round the right one, under and to the left.
    let left = h.fore.map(|f| {
        let turn = if h.style == Style::Pistol { Quat::from_rotation_z(-0.6) } else { Quat::from_rotation_x(1.1) };
        (grip + g * f, g * turn)
    });
    for (side, (target, hand)) in [(true, Some(right)), (false, left)].into_iter().filter_map(|(s, t)| t.map(|t| (s, t))) {
        let (Some(a0), Some(a1), Some(a2)) = (arm(side, 0), arm(side, 1), arm(side, 2)) else { continue };
        let pole = if side { Vec3::new(0.8, -1.0, 0.25) } else { Vec3::new(-0.6, -1.0, 0.15) };
        let parent = rig.bones[a0].parent.map_or(Quat::IDENTITY, |k| fk[k].1);
        two_bone(rig, p, voxel, [a0, a1, a2], fk[a0].0, parent, target, hand, pole);
    }
    // The shoulders take the shot too.
    lean(rig, p, (swing * 0.3 - recoil * 0.2) * w);
    (grip, g)
}

/// Where the gun's grip foot sits below its bore, and how far ahead of the
/// shoulder pocket, metres; and how far the pocket is in from the shoulder
/// joint. The guns' models have the bore about 13 of their voxels above the
/// grip's foot (`combat::viewmodel`).
const GUN_BORE: f32 = 0.2;
const GUN_REACH: f32 = 0.24;
const GUN_IN: f32 = 0.1;
/// The wrist above the grip's foot: a hand's length, so the hand covers the
/// grip.
const WRIST_UP: f32 = 0.17;
/// The gun's pitch at a sprint: down at the ground ahead.
const LOW_READY: f32 = -0.85;

/// Point a three-bone arm (upper, fore, hand) at `target` with the wrist,
/// the elbow bending toward `pole`, and the hand turned to `hand`. Positions
/// and turns are in the frame `anim::forward` works in; `parent` is the turn
/// of the bone the arm hangs off, `shoulder` where the arm's joint is. The
/// rest pose of every arm bone hangs straight down.
#[allow(clippy::too_many_arguments)]
fn two_bone(rig: &Rig, p: &mut Pose, voxel: f32, b: [usize; 3], shoulder: Vec3, parent: Quat, target: Vec3, hand: Quat, pole: Vec3) {
    let l1 = (rig.bones[b[1]].joint - rig.bones[b[0]].joint).length() * voxel;
    let l2 = (rig.bones[b[2]].joint - rig.bones[b[1]].joint).length() * voxel;
    let to = target - shoulder;
    let d = to.length().clamp((l1 - l2).abs() + 1e-3, (l1 + l2) * 0.999);
    let n = to.normalize_or(Vec3::NEG_Y);
    // The angle at the shoulder between the reach and the upper arm.
    let cos_a = ((l1 * l1 + d * d - l2 * l2) / (2.0 * l1 * d)).clamp(-1.0, 1.0);
    let side = (pole - n * pole.dot(n)).normalize_or(Vec3::NEG_Y);
    let up_dir = n * cos_a + side * (1.0 - cos_a * cos_a).sqrt();
    let elbow = shoulder + up_dir * l1;
    let wrist = shoulder + n * d;
    let qu = Quat::from_rotation_arc(Vec3::NEG_Y, up_dir);
    let qf = Quat::from_rotation_arc(Vec3::NEG_Y, (wrist - elbow).normalize_or(up_dir));
    let local = |q: Quat| {
        let (y, x, z) = q.normalize().to_euler(glam::EulerRot::YXZ);
        Vec3::new(x, y, z)
    };
    p.bones[b[0]] = local(parent.inverse() * qu);
    p.bones[b[1]] = local(qu.inverse() * qf);
    p.bones[b[2]] = local(qf.inverse() * hand);
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::library::Library;

    /// The humanoid's pivot: the bottom centre of its 40x96x40 grid.
    const PIVOT: Vec3 = Vec3::new(20.0, 0.0, 20.0);

    /// The humanoid's rig, sliced from the library as the loader does it.
    pub(crate) fn robot() -> (Rig, f32) {
        let (lib, errors) = Library::load(&crate::library::data_root());
        assert!(errors.is_empty(), "{errors:?}");
        let c = lib.creatures.iter().find(|c| c.name == "humanoid").expect("humanoid");
        let names: Vec<&String> = c.colors.keys().collect();
        let resolve = |n: &str| {
            if n == "air" {
                Some(0u8)
            } else {
                names.iter().position(|x| x.as_str() == n).map(|k| k as u8 + 1)
            }
        };
        let whole = crate::world::shape::compile_slots(&c.ops, c.grid, &resolve).1;
        let s = crate::anim::slice::slice(c.rig.as_ref().expect("rig"), &c.ops, &whole, crate::anim::slice::Dims(c.grid), &|n| resolve(n).is_some(), c.voxel, c.half_w, c.height);
        (s.rig, c.voxel)
    }

    fn run(f: &mut Figure, rig: &Rig, voxel: f32, d: Drive, steps: u32) -> Vec<Pose> {
        (0..steps)
            .map(|_| {
                f.step(rig, voxel, &d);
                f.pose.clone()
            })
            .collect()
    }

    /// The rig is the one the motors expect: two three-bone legs, two
    /// three-bone arms, and a trunk between them.
    #[test]
    fn the_humanoid_is_rigged_as_a_biped() {
        let (rig, voxel) = robot();
        assert_eq!(rig.plan, Some(Plan::Biped));
        let legs: Vec<usize> = (0..rig.bones.len()).filter(|&i| rig.bones[i].role == Role::Leg).collect();
        let arms: Vec<usize> = (0..rig.bones.len()).filter(|&i| rig.bones[i].role == Role::Arm).collect();
        assert_eq!(legs.len(), 6, "a biped has two legs of three bones");
        assert_eq!(arms.len(), 6, "and two arms of three");
        for (what, v) in [("leg", &legs), ("arm", &arms)] {
            for d in 0..3 {
                let n = v.iter().filter(|&&i| motors::depth(&rig, i) == d).count();
                assert_eq!(n, 2, "{what}s: {n} bones at depth {d}, want one a side");
            }
            assert_eq!(v.iter().filter(|&&i| rig.bones[i].side < 0.0).count(), 3);
            assert_eq!(v.iter().filter(|&&i| rig.bones[i].side > 0.0).count(), 3);
        }
        // Hips about half way up a 1.75 m body, which is what every motor
        // scales its amplitudes by.
        let hip = motors::hip(&rig) * voxel;
        assert!((0.8..1.0).contains(&hip), "hips at {hip} m");
        // No part model is empty: every bone owns some of the body.
        assert!(rig.bones.iter().all(|b| b.model < 64));
    }

    /// Walking, the legs swing in opposition and the arms against them, and
    /// nothing jumps between one step and the next.
    #[test]
    fn a_walk_is_a_walk() {
        let (rig, voxel) = robot();
        let mut f = Figure::new(&rig, 5);
        let d = Drive {
            vel: Vec3::new(0.0, 0.0, -2.6),
            ..Default::default()
        };
        let poses = run(&mut f, &rig, voxel, d, 300);
        let thigh = |s: f32| {
            (0..rig.bones.len())
                .find(|&i| rig.bones[i].role == Role::Leg && rig.bones[i].side == s && motors::depth(&rig, i) == 0)
                .unwrap()
        };
        let (tl, tr) = (thigh(-1.0), thigh(1.0));
        let arm = |s: f32| {
            (0..rig.bones.len())
                .find(|&i| rig.bones[i].role == Role::Arm && rig.bones[i].side == s && motors::depth(&rig, i) == 0)
                .unwrap()
        };
        let (al, ar) = (arm(-1.0), arm(1.0));
        let late = &poses[150..];
        let (mut opposed, mut both) = (0, 0);
        for p in late {
            let (l, r) = (p.bones[tl].x, p.bones[tr].x);
            if (l - r).abs() > 0.05 {
                both += 1;
                if l * r < 0.0 {
                    opposed += 1;
                }
            }
        }
        assert!(both > 100 && opposed * 4 > both * 3, "legs rarely opposed: {opposed} of {both}");
        // The hands are on a weapon, so the arms are not swinging: the test
        // of counter-swing belongs to a figure with nothing in its hands.
        let mut g = Figure::new(&rig, 5);
        let empty = Drive { holding: false, ..d };
        let poses = run(&mut g, &rig, voxel, empty, 300);
        let swing: f32 = poses[150..].iter().map(|p| (p.bones[al].x - p.bones[ar].x).abs()).sum::<f32>() / 150.0;
        assert!(swing > 0.15, "arms barely swing: {swing}");
        for p in poses[150..].iter() {
            // An arm swings against the leg on its own side.
            let (leg, armx) = (p.bones[tl].x, p.bones[al].x);
            if leg.abs() > 0.2 {
                assert!(leg * armx <= 0.06, "left arm swinging with the left leg: {leg} {armx}");
            }
        }
        // Smooth, once the arms have finished coming down. A knee at a jog
        // covers a quarter of a radian in a thirtieth of a second, so the
        // test is on the second difference: the pose may move fast, but it
        // may not change speed in one step.
        for w in poses[150..].windows(3) {
            for i in 0..rig.bones.len() {
                let (a, b, c) = (w[0].bones[i], w[1].bones[i], w[2].bones[i]);
                assert!((a - b * 2.0 + c).abs().max_element() < 0.15, "bone {i} jumped: {a:?} {b:?} {c:?}");
            }
            let (a, b, c) = (w[0].root, w[1].root, w[2].root);
            assert!((a - b * 2.0 + c).abs().max_element() < 0.05, "the body jumped: {a:?} {b:?} {c:?}");
        }
    }

    /// Strafing is not walking: the legs go out to the side, and the figure
    /// keeps facing the way it was facing.
    #[test]
    fn strafing_steps_sideways() {
        let (rig, voxel) = robot();
        let fwd = {
            let mut f = Figure::new(&rig, 1);
            run(
                &mut f,
                &rig,
                voxel,
                Drive {
                    vel: Vec3::new(0.0, 0.0, -3.0),
                    ..Default::default()
                },
                240,
            )
        };
        let side = {
            let mut f = Figure::new(&rig, 1);
            run(
                &mut f,
                &rig,
                voxel,
                Drive {
                    vel: Vec3::new(3.0, 0.0, 0.0),
                    ..Default::default()
                },
                240,
            )
        };
        let thighs: Vec<usize> = (0..rig.bones.len()).filter(|&i| rig.bones[i].role == Role::Leg && motors::depth(&rig, i) == 0).collect();
        // Where a foot is, which is the thing being asserted. An earlier
        // version of this measured the thighs' roll, which named the channel
        // rather than the property, and so failed the day the sidestep
        // became a cross-over and started carrying most of the motion in
        // yaw -- while being strictly more sideways than before.
        let feet = |p: &Pose| -> Vec<Vec3> {
            let mut fk = Vec::new();
            crate::anim::forward(&rig, p, voxel, PIVOT, &mut fk);
            (0..rig.bones.len())
                .filter(|&i| rig.bones[i].role == Role::Leg && motors::depth(&rig, i) == 2)
                .map(|i| fk[i].0)
                .collect()
        };
        // How far across the body each foot travels over the cycle. Not the
        // mean distance from the middle, which a cross-over actually lowers:
        // a foot that sweeps from one side to the other spends its time near
        // the midline.
        let sweep = |ps: &[Pose]| -> f32 {
            let n = feet(&ps[0]).len();
            (0..n)
                .map(|k| {
                    let xs: Vec<f32> = ps[120..].iter().map(|p| feet(p)[k].x).collect();
                    xs.iter().copied().fold(f32::MIN, f32::max) - xs.iter().copied().fold(f32::MAX, f32::min)
                })
                .sum::<f32>()
                / n as f32
        };
        assert!(sweep(&side) > sweep(&fwd) * 3.0, "strafe {} vs walk {}", sweep(&side), sweep(&fwd));
        // And they cross: at some point in the cycle a foot is on the other
        // leg's side of the body. Walking never does this.
        let crossed = |ps: &[Pose]| -> bool {
            ps[120..].iter().any(|p| {
                let f = feet(p);
                thighs.iter().enumerate().any(|(k, &i)| rig.bones[i].side * f[k].x < -0.02)
            })
        };
        assert!(crossed(&side), "the legs never crossed, so it is still a shuffle");
        assert!(!crossed(&fwd), "walking crossed its legs");
    }

    /// A jump reads as a jump: the knees come up off the ground and the
    /// landing is taken in the legs.
    #[test]
    fn a_jump_tucks_and_the_landing_gives() {
        let (rig, voxel) = robot();
        let mut f = Figure::new(&rig, 3);
        let shin = (0..rig.bones.len()).find(|&i| rig.bones[i].role == Role::Leg && motors::depth(&rig, i) == 1).unwrap();
        let ground = Drive::default();
        run(&mut f, &rig, voxel, ground, 30);
        let standing = f.pose.bones[shin].x;
        let rising = Drive {
            vel: Vec3::new(0.0, 5.0, 0.0),
            on_ground: false,
            ..Default::default()
        };
        run(&mut f, &rig, voxel, rising, 10);
        let tucked = f.pose.bones[shin].x;
        assert!(tucked < standing - 0.5, "knees did not come up: {standing} -> {tucked}");
        // Down again: the first steps back on the ground give at the knee.
        run(
            &mut f,
            &rig,
            voxel,
            Drive {
                vel: Vec3::new(0.0, -8.0, 0.0),
                on_ground: false,
                ..Default::default()
            },
            20,
        );
        f.step(&rig, voxel, &ground);
        let landed = f.pose.bones[shin].x;
        assert!(landed < standing - 0.4, "landing was not absorbed: {standing} -> {landed}");
        // And it comes back out of it.
        run(&mut f, &rig, voxel, ground, 40);
        assert!((f.pose.bones[shin].x - standing).abs() < 0.2, "still crouched after landing");
    }

    /// Aiming up puts the gun up: the right hand rises with the aim, and the
    /// grip the shooter draws the weapon at comes from the hand itself.
    #[test]
    fn the_aim_carries_the_hands() {
        let (rig, voxel) = robot();
        let pivot = PIVOT;
        let hand = |pitch: f32| -> Vec3 {
            let mut f = Figure::new(&rig, 2);
            let d = Drive { pitch, ..Default::default() };
            run(&mut f, &rig, voxel, d, 90);
            let (at, _, _) = f.grip(&rig, voxel, 1.0, pivot, Vec3::ZERO, 0.0, pitch, 1.0);
            at
        };
        let (down, level, up) = (hand(-0.9), hand(0.0), hand(0.9));
        assert!(up.y > level.y + 0.1 && level.y > down.y + 0.1, "hand height {down:?} {level:?} {up:?}");
        // The weapon is out in front of the body, not inside it.
        assert!(level.z < -0.1, "the gun is not held in front: {level:?}");
        assert!(level.y > 0.9 && level.y < 1.6, "held at {} m", level.y);
    }

    /// A body thrown by a blast turns in the air, and once it is down it
    /// goes over and lies on the floor like any other corpse. Printed so a
    /// failure says where in the flight it went wrong.
    #[test]
    fn a_thrown_body_lands_and_lies_down() {
        let (rig, voxel) = robot();
        for air in [2, 10, 40] {
            let mut f = Figure::new(&rig, 4);
            run(&mut f, &rig, voxel, Drive::default(), 30);
            f.die(&rig, voxel, 7);
            f.hurl(&rig, 9.0, 7);
            let flying = Drive {
                vel: Vec3::new(9.0, 3.0, 0.0),
                on_ground: false,
                ..Default::default()
            };
            run(&mut f, &rig, voxel, flying, air);
            // Down: on the floor from here on.
            let down = Drive {
                on_ground: true,
                ..Default::default()
            };
            run(&mut f, &rig, voxel, down, 30);
            let over = f.pose.bones[0].x.abs().max(f.pose.bones[0].z.abs());
            let mut fk = Vec::new();
            crate::anim::forward(&rig, &f.pose, voxel, PIVOT, &mut fk);
            let high = fk.iter().map(|(p, _)| p.y).fold(f32::MIN, f32::max);
            let low = fk.iter().map(|(p, _)| p.y).fold(f32::MAX, f32::min);
            assert!(over > 0.8, "{air} steps in the air: still upright a second and a half after landing ({:?})", f.pose.bones[0]);
            // Looser than a body that was dropped: a tumble can leave a
            // knee or an elbow up, which is what a sprawl looks like.
            assert!(high < 1.0, "{air} steps in the air: standing after landing, highest joint {high:.2} m");
            assert!(low > -0.05 && low < 0.45, "{air} steps in the air: lying {low:.2} m off the floor");
        }
    }

    /// Dying hands the body to the ragdoll and it settles and stays down.
    #[test]
    fn the_dead_fall_over_and_stay_there() {
        let (rig, voxel) = robot();
        let mut f = Figure::new(&rig, 4);
        run(&mut f, &rig, voxel, Drive::default(), 30);
        let standing = f.pose.clone();
        f.die(&rig, voxel, 7);
        run(&mut f, &rig, voxel, Drive::default(), 400);
        assert!(f.dead());
        // Over, by whichever channel it went over on: a body that falls on
        // its face is as dead as one that falls on its side, and naming the
        // channel here is what made this fail when forwards became possible.
        let over = f.pose.bones[0].x.abs().max(f.pose.bones[0].z.abs());
        assert!(over > 0.8, "the body did not go over: {:?}", f.pose.bones[0]);
        // Where the body ends up, said in the only terms that matter: a
        // corpse lies ON the floor it fell on. The old version of this
        // pinned `root.y < -0.3`, which is a number off the drop that was
        // there at the time and says nothing about whether the body is in
        // the ground -- and a body in the ground passed it comfortably.
        let mut fk = Vec::new();
        crate::anim::forward(&rig, &f.pose, voxel, PIVOT, &mut fk);
        let low = fk.iter().map(|(p, _)| p.y).fold(f32::MAX, f32::min);
        let high = fk.iter().map(|(p, _)| p.y).fold(f32::MIN, f32::max);
        assert!(low > -0.05, "the body settled {low} m into the floor");
        assert!(low < 0.45, "the body is lying {low} m above the floor");
        assert!(high < 0.9, "it is still standing up: its highest joint is at {high} m");
        let settled = f.pose.clone();
        run(&mut f, &rig, voxel, Drive::default(), 60);
        assert_eq!(settled.bones, f.pose.bones, "a settled body is still moving");
        f.revive();
        run(&mut f, &rig, voxel, Drive::default(), 60);
        assert!(!f.dead());
        assert!((f.pose.root.y - standing.root.y).abs() < 0.1, "it did not get back up");
    }

    /// A runner leans into the run: the head ends up ahead of the hips, not
    /// behind them. On a bone that points up a positive x turn tips it
    /// backwards, and every trunk lean in this file once had it the wrong
    /// way round, so bots ran leaning back like a man pulled by a rope.
    #[test]
    fn a_runner_leans_forward() {
        let (rig, voxel) = robot();
        let head = rig.bones.iter().position(|b| b.role == Role::Head).expect("a head");
        let pivot = PIVOT;
        for (what, d) in [
            (
                "running",
                Drive {
                    vel: Vec3::new(0.0, 0.0, -6.0),
                    ..Default::default()
                },
            ),
            ("crouching", Drive { crouch: 1.0, ..Default::default() }),
        ] {
            let mut f = Figure::new(&rig, 1);
            run(&mut f, &rig, voxel, d, 60);
            let mut fk = Vec::new();
            crate::anim::forward(&rig, &f.at(1.0), voxel, pivot, &mut fk);
            // The model faces -z.
            assert!(fk[head].0.z < fk[0].0.z - 0.03, "{what}: the head is not ahead of the hips: {:?} vs {:?}", fk[head].0, fk[0].0);
        }
    }

    /// Each zombie walk reads as itself: a crawler is down on its front
    /// with its head low and ahead of its hips and its hands out in front, a
    /// lurcher has both hands out ahead at shoulder height, and a shambler's
    /// head hangs ahead of its hips with the hands at its sides.
    #[test]
    fn the_zombie_walks_are_what_they_say() {
        let (rig, voxel) = robot();
        let head = rig.bones.iter().position(|b| b.role == Role::Head).expect("a head");
        let hands: Vec<usize> = (0..rig.bones.len()).filter(|&i| rig.bones[i].role == Role::Arm && motors::depth(&rig, i) == 2).collect();
        let foot_of = |w: Walk, speed: f32| {
            let mut f = Figure::new(&rig, 3);
            f.walk = w;
            let d = Drive { vel: Vec3::new(0.0, 0.0, -speed), holding: false, ..Default::default() };
            run(&mut f, &rig, voxel, d, 70);
            let mut fk = Vec::new();
            crate::anim::forward(&rig, &f.at(1.0), voxel, PIVOT, &mut fk);
            assert!(fk.iter().all(|(p, q)| p.is_finite() && q.is_finite()), "{w}: a bone went off to infinity");
            fk
        };
        for speed in [0.0, 0.8] {
            let fk = foot_of(Walk::Crawler, speed);
            assert!(fk[head].0.y < 0.6, "crawler at {speed}: head {} m up", fk[head].0.y);
            assert!(fk[head].0.z < fk[0].0.z - 0.3, "crawler at {speed}: head not ahead of the hips");
            for &h in &hands {
                assert!(fk[h].0.z < fk[0].0.z - 0.2, "crawler at {speed}: a hand is not out ahead");
                assert!(fk[h].0.y > -0.05, "crawler at {speed}: a hand {} m into the floor", fk[h].0.y);
            }
        }
        let fk = foot_of(Walk::Lurch, 1.6);
        for &h in &hands {
            assert!(fk[h].0.z < fk[0].0.z - 0.35, "lurch: a hand is not held out ahead");
            assert!(fk[h].0.y > 1.0, "lurch: a hand hangs at {} m", fk[h].0.y);
        }
        let fk = foot_of(Walk::Shamble, 1.1);
        assert!(fk[head].0.z < fk[0].0.z - 0.06, "shamble: the head does not hang forward");
        for &h in &hands {
            assert!(fk[h].0.y < 1.0, "shamble: a hand is raised to {} m", fk[h].0.y);
        }
    }

    /// The gun is held, not hung: the right wrist ends up on the top of the
    /// grip, the left one near the barrel, and the gun points along the aim.
    #[test]
    fn both_hands_are_on_the_gun() {
        let (rig, voxel) = robot();
        let pivot = PIVOT;
        let arm = |right: bool| {
            (0..rig.bones.len())
                .filter(|&i| rig.bones[i].role == Role::Arm && (rig.bones[i].side > 0.0) == right)
                .max_by_key(|&i| motors::depth(&rig, i))
                .expect("a hand")
        };
        for pitch in [-0.5f32, 0.0, 0.6] {
            let mut f = Figure::new(&rig, 3);
            run(&mut f, &rig, voxel, Drive { pitch, ..Default::default() }, 90);
            let (grip, _, rot) = f.grip(&rig, voxel, 1.0, pivot, Vec3::ZERO, 0.0, pitch, 1.0);
            let mut fk = Vec::new();
            crate::anim::forward(&rig, &f.at(1.0), voxel, pivot, &mut fk);
            let wrist = fk[arm(true)].0;
            let want = grip + rot * Vec3::new(0.0, WRIST_UP, 0.0);
            assert!(wrist.distance(want) < 0.03, "pitch {pitch}: the right wrist is {} m off the grip", wrist.distance(want));
            let left = fk[arm(false)].0;
            assert!(
                // 0.06: the 2026-11-24 humanoid's forearms are shorter
                // against its upper arms than the old figurine's were.
                left.distance(grip) < 0.45 && (left - grip).dot(rot * Vec3::NEG_Z) > 0.06,
                "pitch {pitch}: the left hand is not out along the barrel: {left:?} vs grip {grip:?}"
            );
            let muzzle = rot * Vec3::NEG_Z;
            assert!((muzzle.y.asin() - pitch).abs() < 0.05, "pitch {pitch}: the gun points at {}", muzzle.y.asin());
        }
    }
}
