//! The game's own events turned into particles: a landing, going into the
//! water, a wheel on dirt, a paddle stroke, breath on a cold morning, snow
//! kicked up underfoot. Each is found by comparing the body before and after
//! a step, so nothing in player.rs or ride.rs has to know particles exist.

use crate::world::material::Mat;
use super::Fx;
pub use crate::world::ground::{ground_of, ground_under, hard};
use crate::ride::Mode;
use crate::world::material::AIR;
use crate::world::matlib::{self, flag};
use crate::world::store::Store;
use glam::Vec3;

/// Falling faster than this, m/s, throws dust on landing.
const LAND_V: f32 = 4.0;
/// Going into the water faster than this, m/s, splashes.
const SPLASH_V: f32 = 1.5;
/// A wheel throws dust above this speed over the ground, m/s.
const WHEEL_V: f32 = 2.5;
/// Feet kick snow up above this speed, m/s.
const KICK_V: f32 = 1.2;

/// What the hooks remember between steps.
#[derive(Default, Clone, Debug)]
pub struct State {
    strokes: f32,
    breath_t: f32,
}

/// The body as one step left it, and what it was before.
pub struct Body {
    pub pos: Vec3,
    pub prev_pos: Vec3,
    pub vel: Vec3,
    /// The velocity going into the step: a landing has already zeroed `vel.y`.
    pub vel_before: Vec3,
    pub on_ground: bool,
    pub was_ground: bool,
    pub swimming: bool,
    pub fly: bool,
    /// The water's surface over the body, metres.
    pub water: f32,
    pub mode: Mode,
    pub forward: Vec3,
    pub eye: Vec3,
    /// Strokes the kayak has taken (`Ride::strokes`) and which blade.
    pub strokes: f32,
    pub stroke_side: f32,
    /// Cold enough to see your breath.
    pub cold: bool,
    /// Snow lying on the ground.
    pub snow: bool,
}

fn snowy(m: Mat) -> bool {
    m == crate::world::material::SNOW || matlib::name(m).is_some_and(|n| n.contains("snow"))
}

/// Particles for one step of the player's body.
pub fn step(fx: &mut Fx, b: &Body, store: &Store, dt: f32) {
    if !fx.on || b.fly {
        return;
    }
    let fwd = Vec3::new(b.forward.x, 0.0, b.forward.z).normalize_or(Vec3::NEG_Z);
    let right = Vec3::new(-fwd.z, 0.0, fwd.x);
    let flat = Vec3::new(b.vel.x, 0.0, b.vel.z).length();

    // Into the water: a splash where the body broke the surface.
    let in_water = b.pos.y < b.water;
    if in_water && b.prev_pos.y >= b.water - 0.05 && b.vel_before.y < -SPLASH_V && b.mode != Mode::Kayak {
        let at = Vec3::new(b.pos.x, b.water + 0.02, b.pos.z);
        let amount = (-b.vel_before.y / 6.0).clamp(0.4, 2.0);
        fx.burst("splash", at, Vec3::Y, 0, amount);
        fx.burst("splash_mist", at, Vec3::Y, 0, amount);
    }

    let under = if b.on_ground { ground_under(store, b.pos) } else { AIR };
    let wet = under != AIR && matlib::has(under, flag::WATER);

    // A landing: dust off the ground it landed on, and grit with it.
    if b.on_ground && !b.was_ground && !in_water && b.vel_before.y < -LAND_V && under != AIR && !wet {
        let amount = ((-b.vel_before.y - LAND_V) / 6.0 + 0.6).min(2.0);
        let at = Vec3::new(b.pos.x, b.pos.y + 0.05, b.pos.z);
        if snowy(under) {
            fx.burst("snow_kick", at, Vec3::Y, under, amount * 2.0);
        } else {
            fx.burst("landing_dust", at, Vec3::Y, under, amount);
            fx.burst("landing_grit", at, Vec3::Y, under, amount);
        }
    }

    // The bike's back wheel on loose ground. Grass holds its dirt (and the
    // tufts would hide a puff that low anyway).
    if b.mode == Mode::Bike && b.on_ground && flat > WHEEL_V && under != AIR && !wet && !matlib::has(under, flag::UNDERSTORY) {
        let rate = 14.0 * (flat / 8.0).min(1.5);
        let at = b.pos - fwd * 0.55 + Vec3::Y * 0.06;
        let back = -fwd * 0.8 + Vec3::Y * 0.6;
        let kind = if snowy(under) { "snow_kick" } else { "wheel_dust" };
        fx.trickle(kind, at, back, under, rate, dt);
    }

    // Feet in lying snow.
    if b.mode == Mode::Foot && b.on_ground && flat > KICK_V && snowy(under) && (b.snow || under != AIR) {
        let rate = 6.0 * (flat / 5.0).min(1.6);
        fx.trickle("snow_kick", b.pos + fwd * 0.15 + Vec3::Y * 0.05, -fwd * 0.4 + Vec3::Y, under, rate, dt);
    }

    // A paddle stroke: spray off the blade as it comes out of the water.
    if b.mode == Mode::Kayak {
        if b.strokes.floor() > fx.hooks.strokes.floor() || b.strokes.floor() < fx.hooks.strokes.floor() - 1.0 {
            let side = if b.stroke_side >= 0.0 { 1.0 } else { -1.0 };
            let at = Vec3::new(b.pos.x, b.water + 0.05, b.pos.z) + right * side * 0.95 - fwd * 0.3;
            fx.burst("paddle_spray", at, Vec3::Y * 1.2 - fwd * 0.4 + right * side * 0.3, 0, 1.0);
        }
    }
    fx.hooks.strokes = b.strokes;

    // Breath: a puff every few seconds while it is cold, in front of the face.
    if b.cold && !(b.swimming && b.eye.y < b.water) {
        fx.hooks.breath_t -= dt;
        if fx.hooks.breath_t <= 0.0 {
            fx.hooks.breath_t = 3.0 + fx.roll() * 1.5;
            let look = b.forward.normalize_or(Vec3::NEG_Z);
            let at = b.eye + look * 0.32 - Vec3::Y * 0.14 + b.vel * 0.05;
            fx.burst("breath", at, look + Vec3::Y * 0.15, 0, 1.0);
        }
    }
}

/// A car's wheels: a roost off each driven wheel that is spinning or
/// sliding, the colour of what it is on, spray where they run through
/// water, and dust off every wheel when it lands hard.
pub fn vehicle(fx: &mut Fx, car: &crate::vehicle::Vehicle, ev: &crate::vehicle::Events, dt: f32) {
    use crate::world::surface::Surface;
    if !fx.on {
        return;
    }
    let up = car.up();
    let fwd = car.forward();
    let r = car.spec.wheel_radius;
    let speed = car.b.vel.length();
    for w in &car.wheels {
        let Some(c) = w.contact.filter(|_| w.down) else { continue };
        let patch = car.pos() + car.b.rot * w.mount - up * w.t - c.n * r;
        let back = -fwd * if car.v_fwd() >= 0.0 { 1.0 } else { -1.0 };
        if c.depth > 0.05 {
            // Through the shallows: a sheet of spray off each tyre.
            let rate = 30.0 * (speed / 10.0).min(2.0) * (c.depth / r).min(1.0);
            if speed > 2.0 {
                fx.trickle("paddle_spray", patch + up * 0.2, back * 0.6 + Vec3::Y * 1.2, 0, rate, dt);
            }
            continue;
        }
        if !c.surface.loose() && c.surface != Surface::Hardpack {
            continue;
        }
        // How hard the tyre is working the ground: spinning under power,
        // sliding across, or just rolling fast over loose sand.
        let roll = if c.surface.loose() { (speed / 12.0).min(1.5) * if w.rear { 0.6 } else { 0.25 } } else { 0.0 };
        let work = w.spin * 2.5 + (w.slide / 4.0).min(1.5) + roll;
        if work < 0.15 {
            continue;
        }
        let kind = if c.surface == Surface::Snow { "snow_kick" } else { "wheel_dust" };
        let throw = back * (0.8 + w.spin) + Vec3::Y * 0.9;
        fx.trickle(kind, patch + Vec3::Y * 0.08, throw, c.mat, 18.0 * work, dt);
        if w.spin > 0.3 && c.surface != Surface::Snow {
            // The roost: grit thrown well back off a spinning tyre.
            fx.trickle("landing_grit", patch + Vec3::Y * 0.1, throw * 1.6, c.mat, 14.0 * w.spin, dt);
        }
    }
    if ev.thump > 4.0 {
        for w in car.wheels.iter().filter(|w| w.down) {
            let Some(c) = w.contact else { continue };
            if c.depth > 0.05 || !c.surface.loose() {
                continue;
            }
            let at = car.pos() + car.b.rot * w.mount - up * w.t - c.n * r;
            fx.burst("landing_dust", at, Vec3::Y, c.mat, ((ev.thump - 4.0) / 5.0 + 0.5).min(2.0));
        }
    }
}

/// Dust thrown in a ring off a landing car's wheels, per wheel: how many
/// puffs, and the strike (m/s) that throws twice as many.
const RING_PUFFS: usize = 4;
const RING_FULL: f32 = 6.0;

/// A car coming down after a flight (`Events::landed`): a low ring of dust
/// rolling out from each wheel on the ground, in the colour of what it is
/// on, fuller the harder it struck. Not off water, which splashes instead.
pub fn landing(fx: &mut Fx, car: &crate::vehicle::Vehicle, landed: Option<crate::vehicle::Landed>) {
    let Some(l) = landed.filter(|_| fx.on) else { return };
    let up = car.up();
    let r = car.spec.wheel_radius;
    let amount = (l.impact / RING_FULL).clamp(0.5, 1.5) * if l.clean { 1.0 } else { 1.25 };
    let n = (RING_PUFFS as f32 * amount).round() as usize;
    for (k, w) in car.wheels.iter().enumerate() {
        let Some(c) = w.contact.filter(|c| c.depth <= 0.05) else { continue };
        let at = crate::vehicle::draw::drawn_at(car, car.pos() + car.b.rot * w.mount - up * w.t - c.n * r) + Vec3::Y * 0.06;
        for i in 0..n {
            // Round the wheel, each wheel's ring turned a little from the
            // last, so four rings do not line up into spokes.
            let a = (i as f32 + 0.37 * k as f32) / n as f32 * std::f32::consts::TAU;
            let out = Vec3::new(a.cos(), 0.08, a.sin());
            fx.burst("landing_ring", at, out, c.mat, 1.0);
        }
    }
}

/// A kart drifting, in colour `colour` (vehicle/draw.rs): smoke off its back
/// wheels that thickens with each level of boost the drift has charged,
/// going from grey through a tint of the kart's colour to all of it, with
/// sparks that brighten the same way once it has charged any, so you can
/// read how big the boost will be.
pub fn drift(fx: &mut Fx, car: &crate::vehicle::Vehicle, colour: usize, dt: f32) {
    if !fx.on || car.drift.is_none() || car.b.vel.length() < 4.0 {
        return;
    }
    let up = car.up();
    let back = -car.forward();
    let r = car.spec.wheel_radius;
    let tier = car.drift_tier();
    let shade = crate::vehicle::draw::drift_colour(colour, tier);
    // Smoke, its puffs a second, and sparks, by level.
    let (smoke, rate, sparks) = match tier {
        0 => ("drift_smoke", 16.8, None),
        1 => ("drift_smoke_1", 28.8, Some(("drift_sparks", 30.0))),
        2 => ("drift_smoke_2", 38.4, Some(("drift_sparks_hot", 40.0))),
        _ => ("drift_smoke_3", 48.0, Some(("drift_sparks_top", 50.0))),
    };
    for w in car.wheels.iter().filter(|w| w.rear && w.down) {
        let patch = car.pos() + car.b.rot * w.mount - up * (w.t + r);
        let throw = back * 0.8 + Vec3::Y * 0.6;
        fx.trickle_in(smoke, patch + Vec3::Y * 0.1, throw, shade, rate, dt);
        if let Some((name, n)) = sparks {
            fx.trickle_in(name, patch + Vec3::Y * 0.05, back + Vec3::Y * 0.5, shade, n, dt);
        }
    }
}

/// A kart's boost flame off its exhaust: tongues a second off each pipe,
/// the big flame while a big boost (`BIG_BOOST` seconds or more) is fresh,
/// fewer as the boost runs down. While a kart drifts with a tier charged,
/// its pipes puff in the drift's colour instead.
const FLAME_RATE: f32 = 70.0;
const CORE_RATE: f32 = 45.0;
const BIG_BOOST: f32 = 1.0;
const FRESH_S: f32 = 0.35;
const PUFF_RATE: [f32; 3] = [8.0, 12.0, 16.0];

pub fn exhaust(fx: &mut Fx, car: &crate::vehicle::Vehicle, colour: usize, dt: f32) {
    use crate::vehicle::draw;
    if !fx.on || car.spec.model != "kart" {
        return;
    }
    let tier = car.drift_tier();
    let drifting = car.drift.is_some() && tier > 0;
    if car.kick_t <= 0.0 && !drifting {
        return;
    }
    let back = -car.forward();
    let up = car.up();
    let fresh = car.surge < FRESH_S;
    // How strong the boost is now: its size as it began, while it is fresh,
    // then what is left of it.
    let strength = if fresh { car.surge_k.max(car.kick_t) } else { car.kick_t };
    let big = fresh && strength >= BIG_BOOST;
    let k = (strength / BIG_BOOST).clamp(0.35, 1.0);
    for p in draw::exhaust_points(draw::design_of(&car.spec.name)) {
        let at = draw::drawn_at(car, car.pos() + car.b.rot * p);
        if car.kick_t > 0.0 {
            let name = if big { "boost_flame_big" } else { "boost_flame" };
            fx.trickle(name, at, back + up * 0.08, 0, FLAME_RATE * k, dt);
            fx.trickle("boost_flame_core", at, back, 0, CORE_RATE * k, dt);
        } else {
            let shade = draw::drift_colour(colour, tier);
            fx.trickle_in("exhaust_puff", at, back + up * 0.4, shade, PUFF_RATE[(tier as usize - 1).min(2)], dt);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fx::FxDef;
    use crate::world::store::Voxels;

    fn defs() -> Vec<FxDef> {
        ["landing_dust", "landing_grit", "splash", "splash_mist", "breath"]
            .iter()
            .map(|n| serde_json::from_value(serde_json::json!({"name": n, "count": [5, 5], "life": [1.0, 1.0], "size": [0.1, 0.1]})).unwrap())
            .collect()
    }

    /// Stone floor at y 1 m (voxels 0..4), air above, 16 m square.
    fn floor() -> Store {
        let mut s = Store::default();
        for cx in 0..2 {
            for cz in 0..2 {
                s.chunks.insert((cx, 0, cz), Voxels::Uniform(AIR));
            }
        }
        for x in 0..64 {
            for z in 0..64 {
                for y in 0..4 {
                    s.set(x, y, z, crate::world::material::STONE);
                }
            }
        }
        s
    }

    fn body() -> Body {
        Body {
            pos: Vec3::new(8.0, 1.0, 8.0),
            prev_pos: Vec3::new(8.0, 1.1, 8.0),
            vel: Vec3::ZERO,
            vel_before: Vec3::new(0.0, -7.0, 0.0),
            on_ground: true,
            was_ground: false,
            swimming: false,
            fly: false,
            water: -10.0,
            mode: Mode::Foot,
            forward: Vec3::NEG_Z,
            eye: Vec3::new(8.0, 2.6, 8.0),
            strokes: 0.0,
            stroke_side: 1.0,
            cold: false,
            snow: false,
        }
    }

    #[test]
    fn a_hard_landing_throws_dust_and_a_soft_one_none() {
        let store = floor();
        let mut fx = Fx::with_defs(defs());
        step(&mut fx, &body(), &store, 1.0 / 60.0);
        assert!(fx.len() >= 10, "a 7 m/s landing threw {}", fx.len());
        let mut fx = Fx::with_defs(defs());
        step(
            &mut fx,
            &Body {
                vel_before: Vec3::new(0.0, -2.0, 0.0),
                ..body()
            },
            &store,
            1.0 / 60.0,
        );
        assert_eq!(fx.len(), 0, "a step down threw dust");
        let mut fx = Fx::with_defs(defs());
        step(&mut fx, &Body { fly: true, ..body() }, &store, 1.0 / 60.0);
        assert_eq!(fx.len(), 0, "the free camera threw dust");
    }

    #[test]
    fn going_into_the_water_splashes() {
        let store = floor();
        let mut fx = Fx::with_defs(defs());
        let b = Body {
            pos: Vec3::new(8.0, 4.9, 8.0),
            prev_pos: Vec3::new(8.0, 5.1, 8.0),
            on_ground: false,
            water: 5.0,
            ..body()
        };
        step(&mut fx, &b, &store, 1.0 / 60.0);
        assert!(fx.len() >= 5, "no splash: {}", fx.len());
    }

    #[test]
    fn breath_comes_every_few_seconds_while_cold() {
        let store = floor();
        let mut fx = Fx::with_defs(defs());
        let b = Body {
            cold: true,
            was_ground: true,
            vel_before: Vec3::ZERO,
            ..body()
        };
        for _ in 0..600 {
            step(&mut fx, &b, &store, 1.0 / 60.0);
            fx.step(1.0 / 60.0, &store);
        }
        // Ten seconds: two or three breaths of five puffs, a second each.
        assert!(fx.len() <= 5, "breaths pile up: {}", fx.len());
        let mut n = 0;
        for _ in 0..600 {
            let before = fx.len();
            step(&mut fx, &b, &store, 1.0 / 60.0);
            n += (fx.len() > before) as usize;
        }
        assert!((2..=4).contains(&n), "{n} breaths in ten seconds");
    }
}
