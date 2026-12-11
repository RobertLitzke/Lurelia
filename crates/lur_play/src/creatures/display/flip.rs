//! `flip`: a turnstone working the wrack line. It shoves its bill under a
//! stone or a clump of weed, head right down, and heaves it over with a
//! sharp upward flick to one side, looks at what was under it, takes a
//! step or two on and does the next, a few times over.
//!
//! Params: `flips` (how many), `flip_s` (seconds one takes).

use super::{Cast, Ctx, Drive, Kind, Member, Mover, Out, Overlay, Params, Run, Step};
use crate::world::noise::Rng;
use glam::Vec3;

pub const KIND: Kind = Kind {
    name: "flip",
    rate: 20.0,
    holds: 0.8,
    cast: Cast::solo,
    params: &["flips", "flip_s"],
    words: &[],
    approach: false,
    roles: &[],
    ready,
    start,
};

fn ready(m: &Member) -> bool {
    matches!(m.mover, Mover::Runner { grounded: true, .. })
}

struct Flip {
    pos: Vec3,
    yaw: f32,
    flips: u32,
    done: u32,
    flip_s: f32,
    /// Which way this one goes over: +1 to its left, -1 to its right.
    side: f32,
    t: f32,
}

fn start(cast: &[Member], p: &Params, rng: &mut Rng, _: &Ctx) -> Option<Box<dyn Run>> {
    let m = &cast[0];
    Some(Box::new(Flip {
        pos: m.pos,
        yaw: m.yaw,
        flips: p.count("flips", [2, 5], rng).max(1),
        done: 0,
        flip_s: p.num("flip_s", 1.6, rng).max(0.6),
        side: if rng.unit() < 0.5 { 1.0 } else { -1.0 },
        t: 0.0,
    }))
}

impl Run for Flip {
    fn step(&mut self, cast: &[Member], ctx: &Ctx, rng: &mut Rng) -> Step {
        let m = &cast[0];
        self.t += ctx.dt;
        let k = self.t / self.flip_s;
        if k >= 1.0 {
            self.done += 1;
            if self.done >= self.flips {
                return Step::Done;
            }
            self.t = 0.0;
            self.side = if rng.unit() < 0.6 { -self.side } else { self.side };
            // A step or two on, turning a little.
            self.yaw += (rng.unit() - 0.5) * 1.2;
            let f = Vec3::new(-self.yaw.sin(), 0.0, -self.yaw.cos());
            let to = self.pos + f * (m.half_w * 2.0 + rng.unit() * m.half_w * 4.0);
            let g = ctx.terrain.drawn(to.x, to.z, to.y + 0.5).unwrap_or(to.y);
            if (g - self.pos.y).abs() < 0.3 {
                self.pos = Vec3::new(to.x, g, to.z);
            }
            return Step::On("stepping on".into(), vec![Out { drive: Drive::Sit { pos: self.pos, yaw: self.yaw }, ..Default::default() }]);
        }
        // Bill under (0 to 0.45), the heave and flick up (to 0.6), then a
        // look at what was under it.
        let (head, turn, phase) = if k < 0.45 {
            (-1.0 + 0.1 * (k * 40.0).sin(), 0.0, "bill under")
        } else if k < 0.6 {
            let e = (k - 0.45) / 0.15;
            (-1.0 + 1.5 * e, 0.6 * self.side * e, "flipping it over")
        } else {
            (-0.7, 0.2 * self.side, "looking under it")
        };
        let out = Out { drive: Drive::Sit { pos: self.pos, yaw: self.yaw }, pose: Overlay { head, turn, ..Default::default() }, ..Default::default() };
        Step::On(format!("{phase}, {} of {}", self.done + 1, self.flips), vec![out])
    }
}
