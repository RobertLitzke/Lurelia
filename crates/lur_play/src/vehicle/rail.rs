//! Riding a ribbon of road that leaves the ground (a loop, a corkscrew):
//! the kart is held to it. Its place is the ribbon's middle at how far along
//! it has got, moved across by how far the driver has steered, and its
//! wheels are down on the ribbon however the ribbon rolls. The throttle and
//! the brake work along it, and gravity along it slows the kart going up
//! and speeds it coming down, but never below `RAIL_MIN`: the ribbon is
//! built for karts that arrive fast, and a kart that crawled up a loop and
//! fell off its top would only be put back. At the ribbon's end the kart is
//! let go on the road with the speed it has.
//!
//! It is not an autopilot. Across the ribbon the kart slides with what
//! pulls it across the surface: gravity where the ribbon is tipped, and the
//! push out of the turn the ribbon makes, so a wall ride taken slowly slips
//! down it and a corkscrew throws the kart one way then the other. The
//! driver steers against it; rubbing the rail at an edge costs speed. The
//! inside of a turn is the shorter way round, and lifting off the throttle
//! loses speed.

use super::{Controls, Vehicle};
use crate::world::fields::Ribbon;
use glam::{Mat3, Quat, Vec3};
use std::sync::Arc;

/// The slowest a kart goes on a ribbon, m/s.
const RAIL_MIN: f32 = 12.0;
/// The share of the kart's gravity that acts along a ribbon.
const RAIL_GRAVITY: f32 = 0.6;
/// How fast full lock moves a kart across a ribbon, m/s.
const RAIL_STEER: f32 = 4.0;
/// A kart's speed up a ribbon: the throttle's pull at a standstill and the
/// brakes', m/s².
const RAIL_PULL: f32 = 8.0;
const RAIL_BRAKE: f32 = 12.0;
/// How far inside a ribbon's edges a kart is kept, metres.
const RAIL_EDGE: f32 = 1.0;
/// How far out past a ribbon's edge a kart is still taken onto it (the
/// road onto it is wider than it is), metres, and how fast one taken on out
/// there is drawn in, m/s.
const RAIL_CATCH: f32 = 5.0;
const RAIL_DRAW_IN: f32 = 8.0;
/// How high over a ribbon's start a kart may cross it and still be taken
/// on, metres. One higher, thrown up over the start (a ripple, a bump), is
/// taken on as it comes down to within `RAIL_DOWN` m of the straight, level
/// run onto the ribbon, anywhere in its first `RAIL_LAND` m.
const RAIL_HIGH: f32 = 4.0;
const RAIL_DOWN: f32 = 1.5;
const RAIL_LAND: f32 = 20.0;
/// How far the run onto a ribbon may stray from straight and level, metres,
/// and still count as its straight run.
const RAIL_STRAY: f32 = 0.3;
/// The share of the pull across the surface (gravity, and the push out of
/// the ribbon's turn) that slides the kart across it, the most it can slide
/// a second per second, and how fast a slide dies away by itself.
const RAIL_SLIP: f32 = 0.45;
const RAIL_SLIP_MAX: f32 = 6.0;
const RAIL_SLIP_DAMP: f32 = 1.2;
/// The speed lost a second rubbing the rail at an edge, and coasting with
/// the throttle off, m/s².
const RAIL_SCRUB: f32 = 7.0;
const RAIL_COAST: f32 = 2.0;
/// The boost, seconds, for leaving a ribbon without having touched its rail.
const RAIL_CLEAN_BOOST: f32 = 1.2;

/// A kart on a ribbon.
#[derive(Clone, Debug)]
pub struct Rail {
    pub ribbon: Arc<Ribbon>,
    /// How far along it, metres, and how far right of its middle.
    pub u: f32,
    pub lat: f32,
    /// Speed along it, m/s.
    pub v: f32,
    /// How fast it is sliding across it, m/s, right positive.
    pub slide: f32,
    /// Whether it is rubbing the rail at an edge this step, and whether it
    /// has kept off the rail all the way so far.
    pub rubbing: bool,
    pub clean: bool,
    len: f32,
}

impl Rail {
    /// How far along the ribbon, as a share of it.
    pub fn share(&self) -> f32 {
        (self.u / self.len.max(1.0)).clamp(0.0, 1.0)
    }

    /// The steering that holds the kart toward the ribbon's middle against
    /// its slide: what the race's drivers do on it.
    pub fn hold_steer(&self) -> f32 {
        (-(self.lat * 1.2 + self.slide * 1.5) / RAIL_STEER).clamp(-1.0, 1.0)
    }

    /// Where a lane `lat` right of the middle is at `u` along the ribbon.
    fn lane(&self, u: f32, lat: f32) -> Vec3 {
        let (p, along, up) = self.ribbon.frame(u.clamp(0.0, self.len));
        p + along.cross(up).normalize_or(Vec3::X) * lat
    }

    /// The way along the ribbon where the kart is, and its right across
    /// the surface: what going the right way means on it, however it rolls.
    pub fn way(&self) -> (Vec3, Vec3) {
        let (_, along, up) = self.ribbon.frame(self.u);
        (along, along.cross(up).normalize_or(Vec3::X))
    }

    /// A chase camera on the ribbon itself: `back` metres behind the kart
    /// along the ribbon and `height` over its surface there, aimed at a
    /// point `ahead` metres on along it. Measured along the ribbon, the eye
    /// stays inside a loop however tight; set straight back from the kart
    /// it would be out through the road. World points, at this step.
    pub fn view(&self, back: f32, height: f32, ahead: f32) -> (Vec3, Vec3) {
        let r = &self.ribbon;
        let at = |u: f32, h: f32| {
            let (p, along, up) = r.frame(u.clamp(0.0, self.len));
            let right = along.cross(up).normalize_or(Vec3::X);
            // Off the start or the end: straight on from it.
            let past = if u < 0.0 { u } else { (u - self.len).max(0.0) };
            p + along * past + right * self.lat + up * h
        };
        (at(self.u - back, height), at(self.u + ahead, height * 0.4))
    }
}

/// How long the run onto ribbon `r` stays straight and level with its
/// start, metres, up to `RAIL_LAND`: a loop's run in along the road, not
/// the curve up into it.
fn straight_run(r: &Ribbon) -> f32 {
    let (p0, t0, n0) = r.frame(0.0);
    let mut run = 0.0f32;
    for q in &r.pts[1..] {
        let d = Vec3::new(q[0], q[1], q[2]) - p0;
        let u = d.dot(t0);
        if u > RAIL_LAND || (d - t0 * u).length() > RAIL_STRAY || Vec3::new(q[3], q[4], q[5]).dot(n0) < 0.995 {
            break;
        }
        run = run.max(u);
    }
    run
}

/// The body's rotation for a surface going `along` with `up` its up: the
/// kart's nose is its -Z.
fn facing(along: Vec3, up: Vec3) -> Quat {
    let right = along.cross(up).normalize_or(Vec3::X);
    let up = right.cross(along).normalize_or(Vec3::Y);
    Quat::from_mat3(&Mat3::from_cols(right, up, -along)).normalize()
}

impl Vehicle {
    /// Whether it is riding a ribbon.
    pub fn riding(&self) -> bool {
        self.rail.is_some()
    }

    /// Get on ribbon `r` if this step took the kart across its start, on
    /// the road and going forward, or down onto the straight run onto it
    /// from higher than that over the start. Returns whether it did.
    pub fn board(&mut self, r: &Arc<Ribbon>) -> bool {
        if self.rail.is_some() || r.pts.len() < 2 {
            return false;
        }
        let (p0, t0, n0) = r.frame(0.0);
        let right = t0.cross(n0).normalize_or(Vec3::X);
        let (now, was) = (self.b.pos - p0, self.prev_pos - p0);
        let (u, lat, h) = (now.dot(t0), now.dot(right), now.dot(n0));
        let v = self.b.vel.dot(t0);
        let crossed = was.dot(t0) < 0.0 && u >= 0.0;
        let landed = !crossed && was.dot(n0) > RAIL_DOWN && h <= RAIL_DOWN && u >= 0.0 && u <= RAIL_LAND && u <= straight_run(r);
        if !(crossed || landed) || lat.abs() > r.half + RAIL_CATCH || !(-1.5..=RAIL_HIGH).contains(&h) || v < 1.0 {
            return false;
        }
        self.rail = Some(Rail { ribbon: r.clone(), u, lat, v: v.max(RAIL_MIN), slide: 0.0, rubbing: false, clean: true, len: r.length() });
        self.drift = None;
        self.air_time = 0.0;
        true
    }

    /// One step held to the ribbon.
    pub(super) fn rail_step(&mut self, c: &Controls, dt: f32) {
        let Some(mut rail) = self.rail.take() else { return };
        let s = &self.spec;
        let (_, along, up0) = rail.ribbon.frame(rail.u);
        let right0 = along.cross(up0).normalize_or(Vec3::X);
        let top = s.top_speed + if self.boosting { s.boost_speed } else { 0.0 } + if self.fast_t > 0.0 { s.top_speed * super::FAST_TOP } else { 0.0 };
        let pull = c.throttle.max(0.0) * RAIL_PULL * (1.0 - rail.v / top.max(1.0)).max(0.0);
        let brake = c.brake.max(0.0) * RAIL_BRAKE;
        let coast = if c.throttle > 0.05 { 0.0 } else { RAIL_COAST };
        let scrub = if rail.rubbing { RAIL_SCRUB } else { 0.0 };
        let over = (rail.v - top).max(0.0) * 0.5;
        let g = s.gravity * self.gravity_k * RAIL_GRAVITY;
        rail.v = (rail.v + (pull - brake - coast - scrub - over - g * along.y) * dt).max(RAIL_MIN);
        // What pulls it across the surface: gravity, and the push out of
        // the ribbon's turn (its way along turning toward the inside).
        let (_, ahead, _) = rail.ribbon.frame((rail.u + 1.0).min(rail.len));
        let turn = ahead - along;
        let across = (Vec3::NEG_Y * s.gravity * self.gravity_k - turn * rail.v * rail.v).dot(right0);
        rail.slide = (rail.slide + (across * RAIL_SLIP).clamp(-RAIL_SLIP_MAX, RAIL_SLIP_MAX) * dt) * (1.0 - RAIL_SLIP_DAMP * dt).max(0.0);
        let edge = (rail.ribbon.half - RAIL_EDGE).max(0.0);
        // Steered across and sliding, and drawn in from outside the edges
        // where it came on; at an edge it rubs the rail.
        let was = rail.lat;
        let lat = rail.lat + (c.steer.clamp(-1.0, 1.0) * RAIL_STEER + rail.slide) * dt;
        rail.rubbing = false;
        rail.lat = if lat.abs() <= edge {
            lat
        } else if was.abs() > edge {
            lat.signum() * (lat.abs() - RAIL_DRAW_IN * dt).max(edge).min(was.abs().max(edge))
        } else {
            rail.rubbing = true;
            rail.clean = false;
            if rail.slide * lat > 0.0 {
                rail.slide = 0.0;
            }
            lat.signum() * edge
        };
        // Along its own lane: the inside of a turn is the shorter way.
        let stretch = (rail.lane(rail.u + 0.5, rail.lat) - rail.lane(rail.u, rail.lat)).length() / 0.5;
        rail.u += rail.v * dt / stretch.clamp(0.6, 1.6);
        let done = rail.u >= rail.len;
        rail.u = rail.u.min(rail.len);

        let (p, along, up) = rail.ribbon.frame(rail.u);
        let right = along.cross(up).normalize_or(Vec3::X);
        let ride = s.wheel_radius + s.com_height;
        self.b.pos = p + right * rail.lat + up * ride;
        self.b.rot = facing(along, up);
        self.b.vel = along * rail.v;
        self.b.ang = Vec3::ZERO;

        // The wheels down on it, turning, and the front ones steered.
        self.steer = -c.steer.clamp(-1.0, 1.0) * self.lock() * 0.5;
        for w in &mut self.wheels {
            w.down = true;
            w.roll += rail.v * dt / s.wheel_radius.max(0.05);
        }
        self.grounded = 4;
        self.air_time = 0.0;
        self.rpm = (rail.v / top.max(1.0)).min(1.0);
        self.load = c.throttle.max(0.0);
        self.braking = c.brake > 0.0;
        self.kick_t = (self.kick_t - dt).max(0.0);
        self.fast_t = (self.fast_t - dt).max(0.0);
        if !done {
            self.rail = Some(rail);
        } else if rail.clean {
            // Off it clean: away with a boost.
            self.boost_for(RAIL_CLEAN_BOOST);
        }
    }
}
