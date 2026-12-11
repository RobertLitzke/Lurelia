//! An animal a kart has hit, tumbling through the air.
//!
//! It is unharmed. While it is up, its box flies as a carcass's does
//! (`physics::tumble`) and its own mover, which still runs and keeps its
//! legs going, has its place overruled (`update`, after every mover). The
//! whole animal is drawn turning head over heels (`turned`), a whole number
//! of times over the flight, so it comes down on its feet; then it is the
//! mover's again and runs. Karts pass under it meanwhile.

use super::walk::{Critter, Mood};
use super::Look;
use crate::models::Instance;
use crate::physics::{self, Body};
use crate::world::store::Store;
use glam::{Quat, Vec3};

/// A hit's height: this fast upward, m/s, and this much more for each m/s
/// of the kart. Anything heavier than `HEAVY` kilograms goes up less, down
/// to `LEAST` of it.
const UP: f32 = 6.0;
const UP_MORE: f32 = 0.22;
const HEAVY: f32 = 800.0;
const LEAST: f32 = 0.6;
/// It is carried on at this share of the kart's speed, m/s at most, and off
/// to the side at this many.
const ON: f32 = 0.8;
const ON_MOST: f32 = 20.0;
const ASIDE: f32 = 2.5;
/// Seconds it turns over once in, about, and the longest it is kept up for.
const TURN_S: f32 = 0.45;
const LONGEST_S: f32 = 4.0;
/// Seconds it runs for once it is down.
const RUN_S: f32 = 3.0;

pub struct Tossed {
    pos: Vec3,
    body: Body,
    /// What it turns about (level, across the way it is going), how far it
    /// has turned and had a step ago, and how far it will in all.
    axis: Vec3,
    turn: f32,
    prev_turn: f32,
    turns: f32,
    /// Seconds it has been up, and how long the flight takes on the level.
    t: f32,
    flight: f32,
}

impl Tossed {
    /// An animal of `bulk` kilograms at `pos`, `half_w` by `height`, hit by a
    /// kart going at `vel`, on the side `away` (level, unit).
    pub fn new(store: &Store, pos: Vec3, (half_w, height): (f32, f32), bulk: f32, vel: Vec3, away: Vec3) -> Tossed {
        let flat = Vec3::new(vel.x, 0.0, vel.z);
        let up = (UP + UP_MORE * flat.length()) * (HEAVY / bulk.max(1.0)).sqrt().clamp(LEAST, 1.0);
        let mut body = Body::new(half_w, height);
        body.vel = (flat * ON).clamp_length_max(ON_MOST) + away * ASIDE + Vec3::Y * up;
        let g = store.gravity.pull(pos).length().max(1.0);
        let flight = (2.0 * up / g).clamp(0.2, LONGEST_S);
        let way = flat.normalize_or(away);
        Tossed { pos, body, axis: Vec3::Y.cross(way).normalize_or(Vec3::X), turn: 0.0, prev_turn: 0.0, turns: (flight / TURN_S).round().max(1.0) * std::f32::consts::TAU, t: 0.0, flight }
    }

    /// How it is turned, `alpha` of the way through the step.
    pub fn rot(&self, alpha: f32) -> Quat {
        Quat::from_axis_angle(self.axis, self.prev_turn + (self.turn - self.prev_turn) * alpha)
    }

    /// One step. False once it is down, and the right way up.
    fn step(&mut self, store: &Store, dt: f32) -> bool {
        self.t += dt;
        self.prev_turn = self.turn;
        self.turn = self.turns * (self.t / self.flight).min(1.0);
        physics::tumble(store, &mut self.pos, &mut self.body, dt);
        !(self.t >= self.flight && self.body.on_ground) && self.t < LONGEST_S
    }
}

/// Fly every tossed animal, and give those that are down back to their
/// movers. Runs after all of them.
pub fn update(world: &mut hecs::World, store: &Store, dt: f32) {
    let mut down: Vec<hecs::Entity> = Vec::new();
    for (e, look, t) in world.query::<(hecs::Entity, &mut Look, &mut Tossed)>().iter() {
        look.prev_pos = t.pos;
        if !t.step(store, dt) {
            down.push(e);
        }
        look.pos = t.pos;
        look.bob = 0.0;
        // Feet on the drawn ground are its mover's business once it is down.
        look.lift = 0.0;
        look.prev_lift = 0.0;
    }
    for e in down {
        let Ok(t) = world.remove_one::<Tossed>(e) else { continue };
        let on = Vec3::new(t.body.vel.x, 0.0, t.body.vel.z);
        if let Ok(mut b) = world.get::<&mut Body>(e) {
            b.vel = on.clamp_length_max(4.0);
        }
        if let Ok(mut c) = world.get::<&mut Critter>(e) {
            c.mood = Mood::Flee;
            c.timer = c.timer.max(RUN_S);
        }
    }
}

/// Turn an animal's drawn parts by `by` about `middle`, all together.
pub fn turned(parts: &mut [(usize, Instance)], by: Quat, middle: Vec3) {
    for (_, i) in parts {
        let p = middle + by * (Vec3::new(i.pos_yaw[0], i.pos_yaw[1], i.pos_yaw[2]) - middle);
        (i.pos_yaw[0], i.pos_yaw[1], i.pos_yaw[2]) = (p.x, p.y, p.z);
        // A part's own turn comes before its yaw, so this one is brought
        // in under it.
        let yaw = Quat::from_rotation_y(i.pos_yaw[3]);
        let under = yaw.inverse() * by * yaw;
        let own = Quat::from_array(i.rot);
        let own = if own.length_squared() < 0.5 { Quat::IDENTITY } else { own };
        i.rot = (under * own).normalize().to_array();
        // And its parent's, kept as x, y, z with w not below zero.
        let v = Vec3::new(i.glow[1], i.glow[2], i.glow[3]);
        let parent = under * Quat::from_xyzw(v.x, v.y, v.z, (1.0 - v.length_squared()).max(0.0).sqrt());
        let parent = if parent.w < 0.0 { -parent } else { parent };
        (i.glow[1], i.glow[2], i.glow[3]) = (parent.x, parent.y, parent.z);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::material::STONE;
    use crate::world::store::Voxels;

    /// A goat, a horse and something huge hit at speed go up over a kart,
    /// stay up for a few kart lengths, and come down on their feet, on the
    /// ground and free again.
    #[test]
    fn a_tossed_animal_lands_on_its_feet() {
        let mut s = Store::default();
        for cz in -2..=2 {
            for cx in -2..=8 {
                for cy in 0..=2 {
                    s.chunks.insert((cx, cy, cz), Voxels::Uniform(0));
                }
            }
        }
        for x in -64..256 {
            for z in -64..64 {
                for y in 0..8 {
                    s.set(x, y, z, STONE);
                }
            }
        }
        for (size, bulk) in [((0.3, 0.8), 60.0f32), ((0.5, 1.6), 900.0), ((1.2, 3.0), 9000.0)] {
            let from = Vec3::new(0.0, 2.0, 0.0);
            let vel = Vec3::new(25.0, 0.0, 0.0);
            let mut world = hecs::World::new();
            let e = world.spawn((Look::new(0, from, 0.0), Body::new(size.0, size.1), Tossed::new(&s, from, size, bulk, vel, Vec3::Z)));
            let (mut steps, mut high) = (0, 0.0f32);
            let mut last = Quat::IDENTITY;
            while let Ok(r) = world.get::<&Tossed>(e).map(|t| t.rot(1.0)) {
                last = r;
                update(&mut world, &s, 1.0 / 60.0);
                steps += 1;
                let at = world.get::<&Look>(e).unwrap().pos;
                high = high.max(at.y - 2.0);
                assert!(steps < 300, "bulk {bulk}: never came down");
            }
            let at = world.get::<&Look>(e).unwrap().pos;
            let secs = steps as f32 / 60.0;
            assert!(secs * 25.0 > 6.0, "bulk {bulk}: up for only {secs:.2} s");
            if std::env::var("KTRACE").is_ok_and(|t| t == "toss") {
                eprintln!("bulk {bulk}: up {high:.1} m for {secs:.2} s, {:.0} m on", at.x);
            }
            assert!(high > if bulk < 2000.0 { 1.3 } else { 0.5 }, "bulk {bulk}: only {high:.2} m up");
            assert!((at.y - 2.0).abs() < 0.3, "bulk {bulk}: down at {:.2}", at.y);
            assert!((last * Vec3::Y).y > 0.9, "bulk {bulk}: landed tipped to {:.2}", (last * Vec3::Y).y);
        }
    }

    /// Turned parts keep their distances from the middle, and half a turn
    /// puts what was on top underneath.
    #[test]
    fn parts_turn_together() {
        let part = |y: f32| {
            (0usize, Instance { pos_yaw: [1.0, y, 0.0, 0.7], info: [0.1, 0.0, 0.0, 0.0], tint: [1.0; 4], rot: [0.0; 4], shift: [0.0; 4], flesh: [[0.0; 4]; 3], glow: [0.0; 4], fade: [0.0; 4] })
        };
        let mut parts = [part(2.0), part(1.0)];
        let middle = Vec3::new(1.0, 1.5, 0.0);
        turned(&mut parts, Quat::from_rotation_x(std::f32::consts::PI), middle);
        assert!((parts[0].1.pos_yaw[1] - 1.0).abs() < 1e-4 && (parts[1].1.pos_yaw[1] - 2.0).abs() < 1e-4);
        let i = &parts[0].1;
        let drawn = Quat::from_rotation_y(i.pos_yaw[3]) * Quat::from_array(i.rot);
        assert!((drawn * Vec3::Y).y < -0.99, "not upside down: {:?}", drawn * Vec3::Y);
    }
}
