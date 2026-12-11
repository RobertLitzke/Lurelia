//! `chase_off`: a hummingbird drives another off its flowers. The first of
//! the cast (the owner, out working flowers) goes for the second; the
//! intruder bolts, jinking side to side and climbing, with the owner on its
//! tail a body's length or two behind, for 15 to 30 metres. Then the chase
//! breaks off and each darts back to its own twig (hummer.rs takes them
//! back).
//!
//! The cast is two of one species (`from: same`): a display's cast can't
//! mix species yet, so an Anna's chases Anna's and a rufous chases rufous.
//!
//! Params: `dist` (metres the chase runs), `chase_s` (seconds it lasts).

use super::{heading, Cast, Ctx, Drive, From, Kind, Member, Mover, Out, Overlay, Params, Run, Step};
use crate::world::noise::Rng;
use glam::Vec3;
use std::f32::consts::TAU;

pub const KIND: Kind = Kind {
    name: "chase_off",
    rate: 10.0,
    holds: 0.3,
    cast,
    params: &["dist", "chase_s"],
    words: &[],
    approach: false,
    roles: &[],
    ready,
    start,
};

fn cast() -> Cast {
    Cast { from: From::Same, count: [2, 2], range: 18.0, members: Vec::new() }
}

/// Any hummingbird, perched or at a flower.
fn ready(m: &Member) -> bool {
    matches!(m.mover, Mover::Hummer { .. })
}

struct ChaseOff {
    /// Where each member was when it began, for easing onto the course.
    from: [Vec3; 2],
    /// The start of the course (by the intruder), the way it runs, and the
    /// way across it.
    origin: Vec3,
    dir: Vec3,
    side: Vec3,
    dist: f32,
    climb: f32,
    dur: f32,
    /// How the jinks go: their rate and phase.
    jink: f32,
    phase: f32,
    t: f32,
}

fn start(cast: &[Member], p: &Params, rng: &mut Rng, _: &Ctx) -> Option<Box<dyn Run>> {
    let (owner, intruder) = (&cast[0], &cast[1]);
    // Away from the owner, give or take.
    let away = (intruder.pos - owner.pos).with_y(0.0);
    let away = if away.length_squared() < 0.01 { intruder.facing() } else { away.normalize() };
    let a = (rng.unit() - 0.5) * 0.9;
    let dir = Vec3::new(away.x * a.cos() - away.z * a.sin(), 0.0, away.x * a.sin() + away.z * a.cos());
    let dist = p.num("dist", 15.0 + rng.unit() * 15.0, rng);
    Some(Box::new(ChaseOff {
        from: [owner.pos, intruder.pos],
        origin: intruder.pos,
        dir,
        side: Vec3::new(-dir.z, 0.0, dir.x),
        dist,
        climb: 2.0 + rng.unit() * 4.0,
        dur: p.num("chase_s", dist / 7.0, rng).max(1.5),
        jink: 2.5 + rng.unit() * 1.5,
        phase: rng.unit() * TAU,
        t: 0.0,
    }))
}

impl ChaseOff {
    /// The point `u` (0 to 1) along the course: out along `dir`, climbing,
    /// swinging side to side.
    fn course(&self, u: f32) -> Vec3 {
        let u = u.clamp(0.0, 1.0);
        let swing = (self.phase + u * self.dur * self.jink).sin() * 1.6 * (u * 4.0).min(1.0);
        self.origin + self.dir * self.dist * u + self.side * swing + Vec3::Y * (self.climb * u + 0.8 * (u * 9.0).sin().abs() * u)
    }
}

impl Run for ChaseOff {
    fn step(&mut self, cast: &[Member], ctx: &Ctx, _: &mut Rng) -> Step {
        self.t += ctx.dt;
        let u = self.t / self.dur;
        if u >= 1.0 {
            return Step::Done;
        }
        // The owner a quarter second behind on the same course.
        let lag = 0.25 / self.dur;
        // Both ease onto the course over the first half second.
        let ease = (self.t / 0.5).min(1.0);
        let ease = ease * ease * (3.0 - 2.0 * ease);
        let mut outs = Vec::with_capacity(2);
        for (i, m) in cast.iter().enumerate().take(2) {
            let on = self.course(if i == 0 { u - lag } else { u });
            let pos = self.from[i].lerp(on, ease);
            let yaw = heading(m.pos, pos, m.yaw);
            // The owner's tail fanned and spread at the intruder.
            let tail = if i == 0 { 0.5 } else { 0.0 };
            outs.push(Out { drive: Drive::Place { pos, yaw }, pose: Overlay { tail, ..Default::default() }, ..Default::default() });
        }
        let phase = if u < 0.15 { "going for it" } else { "chasing it off" };
        Step::On(phase.to_string(), outs)
    }
}
