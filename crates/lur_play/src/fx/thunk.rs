//! Running into a tree: a woody thunk, and the crown above lets go a
//! dusting of whatever it is wearing. Snow when snow is lying; otherwise
//! leaves in the crown's own colour (green in summer, turned in autumn),
//! petals off a tree in blossom, and a few flowers off a shrub that is in
//! flower (its `flower` voxels are only there in its flowering seasons). A
//! bare winter crown has nothing to drop.
//!
//! Only a hit taken square counts. The body's collision stops it dead along
//! each axis it is blocked on (physics.rs), so the speed lost there is the
//! speed into the trunk; a glance along a trunk loses only a small share of
//! its speed and does nothing. Holding a key into the bark after a thunk
//! does not thunk again until the body has come away from it.

use super::Fx;
use crate::world::flora::Form;
use crate::world::material::{Mat, AIR};
use crate::world::matlib::{self, flag};
use crate::world::season::Season;
use crate::world::store::Store;
use glam::Vec3;

/// The slowest hit into a trunk that thunks, m/s.
pub const THUNK_V: f32 = 4.0;
/// The share of the speed that has to go into the trunk: about 37 degrees
/// or more off running along it.
pub const SQUARE: f32 = 0.6;
/// How far up from the hit the crown is looked for, and how far out. It is
/// looked for from a little below the hit, since a shrub's crown comes down
/// to the height it is struck at.
const CROWN_UP: f32 = 16.0;
const CROWN_DOWN: f32 = 0.3;
const CROWN_OUT: f32 = 2.5;

/// What the thunk remembers between steps.
#[derive(Clone, Debug)]
pub struct State {
    /// Some library plant's bark (trees only, not herbs, canes or coral).
    bark: Vec<bool>,
    /// Some library plant's `flower` (hawthorn, elder, apple).
    flower: Vec<bool>,
    /// Pressed against bark last step: no second thunk until it lets go.
    against: bool,
    /// A car's velocity last step: its collision has already changed this
    /// step's.
    car_vel: Vec3,
}

impl Default for State {
    fn default() -> Self {
        let none = vec![false; crate::world::material::IDS];
        State { bark: none.clone(), flower: none, against: false, car_vel: Vec3::ZERO }
    }
}

impl State {
    pub fn of(lib: &crate::library::Library) -> State {
        let mut s = State::default();
        for p in &lib.plants {
            let tree = !p.form.is_coral() && !matches!(p.form, Form::Herb | Form::Vine | Form::Crust | Form::Canes | Form::Cactus | Form::Kelp | Form::Pads);
            if let Some(m) = lib.material(&p.bark).filter(|&m| tree && m != AIR) {
                s.bark[m as usize] = true;
            }
            if let Some(m) = p.flower.as_deref().and_then(|n| lib.material(n)).filter(|&m| m != AIR) {
                s.flower[m as usize] = true;
            }
        }
        s
    }

    fn is_bark(&self, m: Mat) -> bool {
        m != AIR && (self.bark[m as usize] || self.bark[matlib::base(m) as usize])
    }
}

/// What a crown drops: snow lying anywhere means it is wearing snow too.
#[derive(Clone, Copy, Debug)]
pub struct Dress {
    pub season: Season,
    pub snow: bool,
}

/// A body on foot, on the bike or gliding, after one step: `vel_before`
/// going in, `vel` coming out, feet at `pos`, `half_w` and `height` its box.
pub fn body(fx: &mut Fx, store: &Store, pos: Vec3, half_w: f32, height: f32, vel_before: Vec3, vel: Vec3, dress: Dress) {
    // The axes the collision stopped it on.
    let mut into = Vec3::ZERO;
    for a in [0usize, 2] {
        if vel[a] == 0.0 && vel_before[a].abs() > 0.5 {
            into[a] = vel_before[a];
        }
    }
    let speed = Vec3::new(vel_before.x, 0.0, vel_before.z).length();
    let trunk = (into != Vec3::ZERO).then(|| trunk_at(fx, store, pos, into.normalize(), half_w + 0.2, height)).flatten();
    strike(fx, store, trunk, into.length(), speed, dress);
}

/// A car after one step: `crash` is its speed into the rock, m/s
/// (`vehicle::Events::crash`).
pub fn car(fx: &mut Fx, store: &Store, car: &crate::vehicle::Vehicle, crash: f32, dress: Dress) {
    let before = std::mem::replace(&mut fx.thunk.car_vel, car.b.vel);
    let speed = Vec3::new(before.x, 0.0, before.z).length();
    let lost = Vec3::new(before.x - car.b.vel.x, 0.0, before.z - car.b.vel.z);
    if crash <= 0.5 || lost.length() < 0.1 {
        fx.thunk.against = false;
        return;
    }
    // From the middle of the car out past its nose or side, whichever the
    // speed went into.
    let s = &car.spec;
    let reach = (s.wheelbase * 0.5 + s.wheel_radius).max((s.track + s.tyre_width) * 0.5) + 0.4;
    let foot = car.b.pos - Vec3::Y * 0.4;
    let trunk = trunk_at(fx, store, foot, lost.normalize(), reach, 1.6);
    strike(fx, store, trunk, crash, speed, dress);
}

/// The first bark voxel along `dir` from `pos` out to `reach`, at a few
/// heights up to `height`: the voxel and its centre.
fn trunk_at(fx: &Fx, store: &Store, pos: Vec3, dir: Vec3, reach: f32, height: f32) -> Option<Vec3> {
    let dir = Vec3::new(dir.x, 0.0, dir.z).normalize_or_zero();
    let mut d = 0.1;
    while d <= reach {
        for k in 1..=4 {
            let p = pos + dir * d + Vec3::Y * (height * k as f32 / 5.0);
            let v = (p * 4.0).floor().as_ivec3();
            if store.get(v.x, v.y, v.z).is_some_and(|m| fx.thunk.is_bark(m)) {
                return Some((v.as_vec3() + 0.5) / 4.0);
            }
        }
        d += 0.125;
    }
    None
}

/// A hit `into` m/s into the trunk at `trunk` (None: not a tree), out of
/// `speed` m/s in all.
fn strike(fx: &mut Fx, store: &Store, trunk: Option<Vec3>, into: f32, speed: f32, dress: Dress) {
    let Some(at) = trunk.filter(|_| into > 0.5) else {
        fx.thunk.against = false;
        return;
    };
    let was = std::mem::replace(&mut fx.thunk.against, true);
    if was || into < THUNK_V || into < SQUARE * speed {
        return;
    }
    // Slight: a walk into a tree is barely there, a hard run a firm knock.
    let k = ((into - THUNK_V) / 8.0).clamp(0.0, 1.0);
    crate::noises::emit(crate::noises::Noise::at(crate::noises::Kind::Thunk(into), at, 0.35 + 0.45 * k));
    shake(fx, store, at, 0.4 + 0.8 * k, dress);
}

/// The crown over a trunk struck at `at` lets go: `amount` 1 is a firm hit.
fn shake(fx: &mut Fx, store: &Store, at: Vec3, amount: f32, dress: Dress) {
    let tries = (22.0 * amount).round() as usize;
    let top = ((at.y + CROWN_UP) * 4.0) as i32;
    let bottom = ((at.y - CROWN_DOWN) * 4.0) as i32;
    for _ in 0..tries {
        let (a, d) = (fx.roll() * std::f32::consts::TAU, CROWN_OUT * fx.roll().sqrt());
        let (x, z) = (at.x + a.cos() * d, at.z + a.sin() * d);
        let (vx, vz) = ((x * 4.0).floor() as i32, (z * 4.0).floor() as i32);
        // Down the column to the first thing in it: the crown's top, or
        // nothing if it is not leaf.
        let mut vy = top;
        while vy > bottom {
            match store.get(vx, vy, vz) {
                None => vy -= 8,
                Some(AIR) => vy -= 1,
                Some(m) => {
                    if matlib::has(m, flag::FOLIAGE | flag::GROWS) || fx.thunk.flower[m as usize] {
                        // Under the crown's surface, where the shaken stuff
                        // comes out of it.
                        let p = Vec3::new(x, vy as f32 / 4.0 - 0.3 - fx.roll() * 0.6, z);
                        drop_from(fx, p, m, dress);
                    }
                    break;
                }
            }
        }
    }
}

fn drop_from(fx: &mut Fx, at: Vec3, m: Mat, dress: Dress) {
    if dress.snow {
        fx.burst("tree_snow", at, Vec3::NEG_Y, 0, 1.0);
    } else if fx.thunk.flower[m as usize] {
        fx.burst("petal_fall", at, Vec3::NEG_Y, m, 1.0);
    } else if dress.season == Season::Spring && fx.ambient.blossom(m) {
        fx.burst("petal_fall", at, Vec3::NEG_Y, m, 1.0);
    } else if fx.roll() < 0.6 {
        // Fewer leaves than tries: a dusting, not a shower.
        fx.burst("leaf_fall", at, Vec3::NEG_Y, m, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::material::{BARK, LEAVES, STONE};
    use crate::world::store::Voxels;

    fn fx(name: &str) -> Fx {
        let d = serde_json::from_value(serde_json::json!({
            "name": name, "shape": "puff", "count": [1, 1], "speed": [0.0, 0.0],
            "life": [5.0, 5.0], "size": [0.1, 0.1]
        }))
        .unwrap();
        let mut fx = Fx::with_defs(vec![d]);
        fx.thunk.bark[BARK as usize] = true;
        fx
    }

    /// A trunk half a metre square at x, z = 8 to 8.5 m, 10 m tall, under a
    /// crown of leaves 3 m across from 6 m up; or a stone pillar there.
    fn grove(trunk: Mat) -> Store {
        let mut s = Store::default();
        for cx in 0..2 {
            for cy in 0..2 {
                for cz in 0..2 {
                    s.chunks.insert((cx, cy, cz), Voxels::Uniform(AIR));
                }
            }
        }
        for x in 26..40 {
            for z in 26..40 {
                for y in 24..40 {
                    s.set(x, y, z, LEAVES);
                }
            }
        }
        for x in 32..34 {
            for z in 32..34 {
                for y in 0..40 {
                    s.set(x, y, z, trunk);
                }
            }
        }
        s
    }

    /// A hawthorn: a stem under a low, round crown of leaves dotted with
    /// flowers, from 0.75 m up.
    fn hawthorn(flower: Mat) -> Store {
        let mut s = grove(AIR);
        for x in 26..40 {
            for z in 26..40 {
                for y in 3..40 {
                    let m = if y >= 12 { AIR } else if (x + y + z) % 3 == 0 { flower } else { LEAVES };
                    s.set(x, y, z, m);
                }
            }
        }
        for x in 32..34 {
            for z in 32..34 {
                for y in 0..12 {
                    s.set(x, y, z, BARK);
                }
            }
        }
        s
    }

    const SUMMER: Dress = Dress { season: Season::Summer, snow: false };
    const WINTER: Dress = Dress { season: Season::Winter, snow: true };

    /// Up against the trunk's west face, as the collision leaves a body.
    fn run(fx: &mut Fx, store: &Store, before: Vec3, after: Vec3, dress: Dress) -> usize {
        let n = fx.len();
        body(fx, store, Vec3::new(7.69, 0.5, 8.25), 0.3, 1.8, before, after, dress);
        fx.len() - n
    }

    #[test]
    fn a_run_into_a_trunk_shakes_the_crown() {
        let s = grove(BARK);
        let mut f = fx("leaf_fall");
        assert!(run(&mut f, &s, Vec3::new(6.0, 0.0, 0.0), Vec3::ZERO, SUMMER) > 0);
        let mut f = fx("tree_snow");
        assert!(run(&mut f, &s, Vec3::new(6.0, 0.0, 0.0), Vec3::ZERO, WINTER) > 0);
        // Snow lying: snow comes down, not leaves.
        let mut f = fx("leaf_fall");
        assert_eq!(run(&mut f, &s, Vec3::new(6.0, 0.0, 0.0), Vec3::ZERO, WINTER), 0);
    }

    #[test]
    fn a_shrub_in_flower_drops_flowers() {
        // Any id past the built-ins will do for the flower.
        let flower: Mat = 40;
        let mut f = fx("petal_fall");
        f.thunk.flower[flower as usize] = true;
        let spring = Dress { season: Season::Spring, snow: false };
        assert!(run(&mut f, &hawthorn(flower), Vec3::new(6.0, 0.0, 0.0), Vec3::ZERO, spring) > 0);
        // Out of flower its crown is all leaf: nothing for petals.
        let mut f = fx("petal_fall");
        f.thunk.flower[flower as usize] = true;
        assert_eq!(run(&mut f, &hawthorn(LEAVES), Vec3::new(6.0, 0.0, 0.0), Vec3::ZERO, spring), 0);
    }

    #[test]
    fn a_glance_a_stroll_or_a_rock_does_nothing() {
        let s = grove(BARK);
        let mut f = fx("leaf_fall");
        // Along the trunk with a little into it: 5 m/s in, out of 11.
        assert_eq!(run(&mut f, &s, Vec3::new(5.0, 0.0, 10.0), Vec3::new(0.0, 0.0, 10.0), SUMMER), 0);
        let mut f = fx("leaf_fall");
        assert_eq!(run(&mut f, &s, Vec3::new(3.0, 0.0, 0.0), Vec3::ZERO, SUMMER), 0);
        let mut f = fx("leaf_fall");
        assert_eq!(run(&mut f, &grove(STONE), Vec3::new(6.0, 0.0, 0.0), Vec3::ZERO, SUMMER), 0);
    }

    #[test]
    fn pressing_on_after_a_thunk_does_not_thunk_again() {
        let s = grove(BARK);
        let mut f = fx("leaf_fall");
        let hit = Vec3::new(6.0, 0.0, 0.0);
        assert!(run(&mut f, &s, hit, Vec3::ZERO, SUMMER) > 0);
        assert_eq!(run(&mut f, &s, hit, Vec3::ZERO, SUMMER), 0);
        // Let go of the trunk, then run at it again.
        run(&mut f, &s, Vec3::ZERO, Vec3::ZERO, SUMMER);
        assert!(run(&mut f, &s, hit, Vec3::ZERO, SUMMER) > 0);
    }
}
