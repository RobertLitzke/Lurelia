//! The pounce: a small hunter springs the last few metres onto its prey.
//!
//! A library entry's `pounce` is how far it can leap, metres. A walker with
//! one that is chasing and has its quarry inside that reach gathers itself
//! for a moment (`Phase::Crouch`), goes up on an arc that comes down where
//! the quarry will be (`launch`), and either lands on it or misses and has
//! to run on (`REST_S` before it can try again). The arc is a throw of its
//! own body: it falls as everything falls and stops at walls, so a leap up a
//! bank or across a ditch needs nothing special.
//!
//! walk.rs starts one (`Hunter::spring`) and steps it here in place of the
//! ordinary sense, choose and move; the pose is laid over the walker's own
//! (`pose`), feet first for a raptor and forepaws first for a cat or a fox.

use super::near::Nearby;
use super::terrain::{voxel_ground, Terrain};
use super::walk::{Critter, Mood};
use super::Look;
use crate::anim::motors::upper_leg;
use crate::anim::{Anim, Pose, Rig, Role};
use crate::models::Model;
use crate::physics::Body;
use glam::{Vec2, Vec3};

/// Seconds between one leap and the next, shortest and longest.
pub const REST_S: [f32; 2] = [2.5, 4.5];
/// The same after a bite at big prey (pack.rs), which is worn down by turns.
pub const BITE_REST_S: [f32; 2] = [4.5, 8.0];
/// How fast a leaping body falls, m/s/s, as a walker does.
const G: f32 = 24.0;
/// The shortest and longest time in the air, seconds.
const AIR_S: [f32; 2] = [0.28, 0.75];
/// How long it takes to gather itself again where it came down, seconds.
const LAND_S: f32 = 0.24;
/// In the air longer than this it has gone over an edge: it is let go of.
const LOST_S: f32 = 1.8;
/// It only springs at what is this nearly in front of it (a dot product).
const AHEAD: f32 = 0.8;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Crouch,
    Air,
    Land,
}

/// A leap under way.
#[derive(Clone, Copy, Debug)]
pub struct Spring {
    pub at: hecs::Entity,
    /// Prey its pack is bringing down (pack.rs): the leap bites it. Anything
    /// smaller is caught.
    pub big: bool,
    pub phase: Phase,
    /// Seconds into this phase, and how long the arc should take.
    t: f32,
    air: f32,
    /// How near its mouth has to come to the quarry's middle line to have
    /// it, metres.
    grab: f32,
    hit: bool,
}

/// Whether a hunter at `from`, facing `yaw`, that leaps `reach` metres can
/// spring at something at `to`.
pub fn can(reach: f32, grab: f32, from: Vec3, yaw: f32, to: Vec3) -> bool {
    let d = (to - from).with_y(0.0);
    let far = d.length();
    let ahead = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
    // Inside its grab it only has to bite, and it does not leap at what is
    // well above its head or below its feet.
    far > grab.max(0.35) && far <= reach + grab && (to.y - from.y).abs() < reach * 0.4 && ahead.dot(d / far) > AHEAD
}

impl Spring {
    pub fn at(quarry: hecs::Entity, big: bool, grab: f32) -> Self {
        Spring { at: quarry, big, phase: Phase::Crouch, t: 0.0, air: AIR_S[0], grab, hit: false }
    }

    /// How long it gathers itself, for a body `height` metres tall.
    fn crouch_s(height: f32) -> f32 {
        0.12 + 0.1 * height.max(0.0).sqrt()
    }
}

/// The throw that carries a body from `from` to where something at `to`
/// moving at `vel` will be, at about `fast` m/s across the ground: (velocity,
/// seconds in the air).
pub fn launch(from: Vec3, to: Vec3, vel: Vec3, fast: f32) -> (Vec3, f32) {
    let vel = vel.with_y(0.0);
    let mut t = AIR_S[0];
    // Where it will be depends on how long the leap takes, which depends on
    // where it will be: twice round is near enough.
    for _ in 0..2 {
        let d = (to + vel * t - from).with_y(0.0).length();
        t = (d / (fast * 1.15).max(1.0)).clamp(AIR_S[0], AIR_S[1]);
    }
    let d = to + vel * t - from;
    (Vec3::new(d.x / t, d.y / t + 0.5 * G * t, d.z / t), t)
}

/// What a step of a leap came to.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Landed {
    /// It has its quarry this step.
    pub hit: bool,
    /// It is over: back to walking.
    pub over: bool,
}

/// One step of a leap. `quarry` is where the quarry is and how it is moving,
/// if it is still there to be had; `gap` how far a point on the flat is from
/// its middle line.
#[allow(clippy::too_many_arguments)]
fn step(s: &mut Spring, body: &mut Body, look: &mut Look, fast: f32, quarry: Option<(Vec3, Vec3)>, gap: impl Fn(Vec2) -> f32, terrain: &Terrain, dt: f32) -> Landed {
    let store = terrain.store;
    let mut out = Landed::default();
    s.t += dt;
    let settle = |body: &mut Body, pos: &mut Vec3| {
        let keep = (1.0 - dt * 9.0).max(0.0);
        body.vel = Vec3::new(body.vel.x * keep, (body.vel.y - G * dt).max(-40.0), body.vel.z * keep);
        crate::physics::move_body_with(store, pos, body, body.vel * dt, super::walk::step_of(body.height), crate::physics::hits_firm);
    };
    match s.phase {
        Phase::Crouch => {
            let Some((at, vel)) = quarry else {
                out.over = true;
                return out;
            };
            let d = at - look.pos;
            look.yaw = crate::util::turn_toward(look.yaw, d.x.atan2(d.z) + std::f32::consts::PI, (dt * 12.0).min(1.0));
            settle(body, &mut look.pos);
            if s.t >= Spring::crouch_s(body.height) {
                // Onto it, at about the height of its own chest.
                let (v, air) = launch(look.pos, at, vel, fast);
                body.vel = v;
                body.on_ground = false;
                s.air = air;
                s.phase = Phase::Air;
                s.t = 0.0;
            }
        }
        Phase::Air => {
            body.vel.y = (body.vel.y - G * dt).max(-40.0);
            let r = crate::physics::move_body_with(store, &mut look.pos, body, body.vel * dt, 0.0, crate::physics::hits_firm);
            if r.blocked {
                body.vel.x *= 0.2;
                body.vel.z *= 0.2;
            }
            // It has it from the top of the arc on, not on the way up.
            if let Some((at, _)) = quarry.filter(|_| !s.hit && s.t > s.air * 0.45) {
                if gap(Vec2::new(look.pos.x, look.pos.z)) < s.grab && look.pos.y - at.y < body.height.max(1.0) * 1.6 {
                    s.hit = true;
                    out.hit = true;
                    body.vel.x *= 0.35;
                    body.vel.z *= 0.35;
                }
            }
            if (body.on_ground && s.t > 0.1) || s.t > LOST_S {
                s.phase = Phase::Land;
                s.t = 0.0;
            }
        }
        Phase::Land => {
            settle(body, &mut look.pos);
            out.over = s.t >= LAND_S;
        }
    }
    out
}

/// Step the leap walker `ent` is making. True beside what came of it.
#[allow(clippy::too_many_arguments)]
pub fn spring_on(
    s: &mut Spring,
    crit: &mut Critter,
    body: &mut Body,
    look: &mut Look,
    anim: Option<&mut Anim>,
    models: &[Model],
    species: &[super::Species],
    near: &Nearby,
    found: &mut Vec<u32>,
    fast: f32,
    scale: f32,
    terrain: &Terrain,
    player: Vec3,
    dt: f32,
) -> Landed {
    let reach = 16.0;
    let it = near.movers.near(look.pos, reach, found).find(|m| m.1 .2 == s.at).copied();
    let quarry = it.map(|(p, (_, v, _))| (p, v));
    // A long quarry's middle line is not its feet: it is had anywhere along.
    let half = it.and_then(|(_, (k, _, _))| models.get(species.get(k?)?.model)).map_or(0.0, |m| ((m.reach[1] - m.reach[0]) * 0.45 - m.half_w).max(0.0));
    let along = quarry.map_or(Vec3::Z, |(_, v)| v.with_y(0.0).normalize_or(Vec3::Z));
    let gap = |q: Vec2| {
        quarry.map_or(f32::MAX, |(p, _)| {
            let d = q - Vec2::new(p.x, p.z);
            if half > 0.5 {
                // Which way it faces is not known here: its length is
                // allowed along the way it runs, and half of it across.
                let a = Vec2::new(along.x, along.z);
                let (on, off) = (d.dot(a), d.perp_dot(a).abs());
                Vec2::new((on.abs() - half).max(0.0), (off - half * 0.3).max(0.0)).length()
            } else {
                d.length()
            }
        })
    };
    let out = step(s, body, look, fast, quarry, gap, terrain, dt);
    crit.mood = Mood::Chase;
    crit.heading = look.yaw + std::f32::consts::PI;
    crit.timer = crit.timer.max(0.6);
    look.lift *= (1.0 - dt * 10.0).max(0.0);
    crit.ground_lift = look.lift;
    crit.step_off = 0.0;
    if let (Some(a), Some(rig)) = (anim, models[look.model].rig.as_ref()) {
        let store = terrain.store;
        let from_y = look.pos.y + 1.5;
        let ground = |x: f32, z: f32| voxel_ground(store, x, z, from_y).map(|g| g.0);
        a.step(
            rig,
            models[look.model].voxel,
            &crate::anim::life::Input {
                dt,
                speed: 0.0,
                moving: false,
                alarm: false,
                on_ground: s.phase != Phase::Air,
                pos: look.pos,
                yaw: look.yaw,
                player,
                wary: 0.0,
                ground: &ground,
                water: None,
                hide: false,
                pivot: models[look.model].pivot,
                scale,
                lift: look.lift,
                feet: None,
            },
        );
        let k = match s.phase {
            Phase::Crouch => s.t / Spring::crouch_s(body.height),
            Phase::Air => s.t / s.air,
            Phase::Land => s.t / LAND_S,
        };
        pose(rig, &mut a.pose, s.phase, k.clamp(0.0, 1.0));
    }
    out
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Lay the leap over a standing pose: `k` is how far through the phase it is.
pub fn pose(rig: &Rig, pose: &mut Pose, phase: Phase, k: f32) {
    let two = !rig.bones.iter().any(|b| b.role == Role::Leg && b.pair > 0);
    let last = rig.bones.iter().filter(|b| b.role == Role::Leg).map(|b| b.pair).max().unwrap_or(0);
    // The body's pitch (+ nose up), the hind and the fore legs' swing (+
    // forward), the arms' reach, the jaw, the tail (+ up) and the head's
    // own pitch against the body's.
    let mix = |a: [f32; 7], b: [f32; 7], t: f32| std::array::from_fn::<f32, 7, _>(|i| a[i] + (b[i] - a[i]) * t);
    const STOOD: [f32; 7] = [0.0; 7];
    // [body, hind, fore, arms, jaw, tail, head]
    let (low, rise, fall) = if two {
        // A raptor goes up nose high with its legs trailing and comes down
        // feet first, leaning back, arms out and jaws open.
        ([-0.16, 0.0, 0.0, 0.2, 0.0, 0.25, 0.14], [0.35, -0.75, 0.0, 0.5, 0.25, -0.15, -0.2], [0.5, 0.95, 0.0, 1.1, 0.5, 0.35, -0.55])
    } else {
        // A cat or a fox goes up off its hind legs and comes down on its
        // forepaws, back arched over.
        ([-0.1, 0.0, 0.0, 0.0, 0.0, 0.1, 0.1], [0.42, -0.85, 0.65, 0.0, 0.1, 0.1, -0.25], [-0.42, -0.35, 0.95, 0.0, 0.4, 0.45, 0.2])
    };
    let v = match phase {
        Phase::Crouch => mix(STOOD, low, ease(k * 1.4)),
        Phase::Air if k < 0.35 => mix(low, rise, ease(k / 0.35)),
        Phase::Air => mix(rise, fall, ease((k - 0.35) / 0.5)),
        Phase::Land => mix(fall, STOOD, ease(k * 1.2)),
    };
    let [tip, hind, fore, arms, jaw, tail, head] = v;
    crate::anim::motors::look(rig, pose, 0.0, head);
    if let Some(b) = pose.bones.first_mut() {
        b.x += tip;
    }
    let tails = rig.bones.iter().filter(|b| b.role == Role::Tail).count().max(1) as f32;
    // On the ground the legs stay under it however the body tips.
    let planted = if phase == Phase::Air { 0.0 } else { tip };
    for (i, b) in rig.bones.iter().enumerate() {
        match b.role {
            Role::Leg if upper_leg(rig, i) => pose.bones[i].x += if b.pair == last { hind } else { fore } - planted,
            Role::Tail => pose.bones[i].x -= tail / tails,
            Role::Jaw => pose.bones[i].x -= jaw,
            Role::Arm if b.parent.is_none_or(|q| rig.bones[q].role != Role::Arm) => {
                pose.bones[i].x += arms;
                pose.bones[i].z += b.side * arms * 0.35;
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Follow a throw until it comes back to the height it was aimed at.
    fn thrown(from: Vec3, v: Vec3, t: f32) -> Vec3 {
        from + v * t + Vec3::NEG_Y * (0.5 * G * t * t)
    }

    #[test]
    fn a_leap_comes_down_where_the_quarry_will_be() {
        for (to, vel) in [(Vec3::new(4.0, 0.0, 0.0), Vec3::ZERO), (Vec3::new(3.0, 0.5, 2.0), Vec3::new(4.0, 0.0, -3.0)), (Vec3::new(-2.0, -0.6, 1.0), Vec3::new(0.0, 0.0, 6.0))] {
            let (v, t) = launch(Vec3::ZERO, to, vel, 10.0);
            let end = thrown(Vec3::ZERO, v, t);
            assert!(end.distance(to + vel * t) < 0.02, "{end:?} against {:?}", to + vel * t);
            assert!(v.y > 0.0 && (AIR_S[0]..=AIR_S[1]).contains(&t));
        }
    }

    #[test]
    fn it_springs_at_what_is_ahead_and_in_reach() {
        let go = |to: Vec3| can(4.0, 0.5, Vec3::ZERO, 0.0, to);
        // Yaw 0 faces -z.
        assert!(go(Vec3::new(0.0, 0.0, -3.0)));
        assert!(!go(Vec3::new(0.0, 0.0, 3.0)), "behind it");
        assert!(!go(Vec3::new(0.0, 0.0, -9.0)), "too far");
        assert!(!go(Vec3::new(0.0, 0.0, -0.3)), "near enough to bite");
        assert!(!go(Vec3::new(0.0, 3.0, -3.0)), "over its head");
    }
}
