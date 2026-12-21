//! An obstacle course for walkers (docs/ANIMATION.md "Getting about"):
//! ledges of one to four voxels, shrubs, trunks, a wall with a narrow gap
//! and a dead-end pocket, on flat ground 40 m across. Animals the size of
//! a coyote, a deer, a horse, an elk and a bison wander it, and others are
//! sent at goals behind the pocket and on top of a ledge too tall to step,
//! the way a hunt or a walk to browse sends them. The movement counters
//! (`Pathing`) then say how often they spun, snapped round, jumped, stood
//! on a bush or gave up.

use super::movers::Bench;
use super::startle::Threat;
use super::walk::{update, Critter, Mood};
use super::{Creature, Look, Pathing, Species};
use crate::physics::Body;
use crate::models::Model;
use crate::ride::Mode;
use crate::world::material::{BARK, LEAVES};
use crate::world::store::Store;
use glam::Vec3;

const V: i32 = 4;

/// (name, half width, height, walking speed m/s).
pub const SIZES: [(&str, f32, f32, f32); 5] = [("coyote", 0.2, 0.85, 1.5), ("deer", 0.28, 1.4, 1.3), ("horse", 0.35, 1.6, 1.3), ("elk", 0.45, 2.3, 1.2), ("bison", 0.63, 2.6, 0.8)];

fn fill(store: &mut Store, x: (f32, f32), y: (f32, f32), z: (f32, f32), m: crate::world::material::Mat) {
    let r = |a: f32, b: f32| (a * V as f32).round() as i32..(b * V as f32).round() as i32;
    for vx in r(x.0, x.1) {
        for vy in r(y.0, y.1) {
            for vz in r(z.0, z.1) {
                store.set(vx, vy, vz, m);
            }
        }
    }
}

/// Flat ground with its top at y = 1 m, from -2 to 42 m each way, and the
/// obstacles on it.
pub fn course() -> Store {
    let mut store = Store::default();
    for cx in -1..=5 {
        for cz in -1..=5 {
            store.insert_column(cx, cz, 2, 0, Vec::new());
        }
    }
    fill(&mut store, (-2.0, 42.0), (0.0, 1.0), (-2.0, 42.0), 1);
    // Ledges one to four voxels high, 3 m square.
    for (k, x) in [4.0f32, 9.0, 14.0, 19.0].into_iter().enumerate() {
        fill(&mut store, (x, x + 3.0), (1.0, 1.0 + 0.25 * (k + 1) as f32), (4.0, 7.0), 1);
    }
    // Shrubs, 1.2 m across and 1 m tall, solid leaf.
    for (x, z) in [(6.0, 12.0), (10.0, 14.0), (14.5, 11.0), (8.0, 18.0), (20.0, 16.0), (26.0, 10.0), (30.0, 20.0), (5.0, 28.0)] {
        fill(&mut store, (x, x + 1.25), (1.0, 2.0), (z, z + 1.25), LEAVES);
    }
    // Trunks 0.5 m square, 4 m tall.
    for (x, z) in [(12.0, 22.0), (15.0, 24.0), (18.0, 21.0), (24.0, 26.0), (27.0, 23.0), (33.0, 12.0)] {
        fill(&mut store, (x, x + 0.5), (1.0, 5.0), (z, z + 0.5), BARK);
    }
    // A wall along z = 30 with a 0.75 m gap at x = 20.
    fill(&mut store, (2.0, 20.0), (1.0, 3.0), (30.0, 30.5), 1);
    fill(&mut store, (20.75, 38.0), (1.0, 3.0), (30.0, 30.5), 1);
    // A pocket open toward -z, 4 m wide and 4 m deep, at x 30..34, z 34..38:
    // a goal at its back wall from the far side is behind it.
    fill(&mut store, (30.0, 30.5), (1.0, 3.0), (34.0, 38.0), 1);
    fill(&mut store, (34.0, 34.5), (1.0, 3.0), (34.0, 38.0), 1);
    fill(&mut store, (30.0, 34.5), (1.0, 3.0), (38.0, 38.5), 1);
    store
}

fn species(walk: f32) -> Species {
    let beh: crate::library::Behaviour = serde_json::from_value(serde_json::json!({ "movement": "graze", "wary": 0.0, "flightiness": 0.0, "walk_speed": walk })).unwrap();
    Species {
        name: "course".into(),
        model: 0,
        beh,
        flees: vec![],
        hunts: vec![],
        flees_player: false,
        like: None,
        quota: 0,
        water: None,
        is_water_form: false,
        vary: Default::default(),
        coats: vec![],
        morphs: vec![],
        ages: Default::default(),
        aged_tint: [1.0; 3],
        forms: Default::default(),
    }
}

fn model(half_w: f32, height: f32) -> Model {
    let len = height * 1.2;
    Model {
        mesh: Default::default(),
        voxel: 0.0625,
        pivot: Vec3::ZERO,
        half_w,
        height,
        reach: [-len * 0.5, len * 0.5],
        rig: None,
        skeleton: None,
        block: 0,
        lod: None,
    }
}

/// What the course did to one size of animal.
#[derive(Debug, Default, Clone, Copy)]
pub struct Run {
    pub stats: Pathing,
    /// Goal-seekers that ended within 2 m of a reachable goal.
    pub arrived: u32,
    pub seekers: u32,
    /// Seconds simulated, all animals together.
    pub animal_s: f32,
}

/// Run one size: `wanderers` left to themselves, and goal-seekers sent
/// each step toward their goal (re-aimed every step, as a hunt re-aims).
pub fn run(size: usize, wanderers: usize, seconds: f32) -> Run {
    let (_, half_w, height, walk) = SIZES[size];
    let store = course();
    let terrain = super::terrain::Terrain {
        store: &store,
        land: None,
        sea: -100.0,
    };
    let species = vec![species(walk)];
    let models = vec![model(half_w, height)];
    let threat = Threat::new(Vec3::new(-200.0, 1.0, -200.0), Vec3::ZERO, Mode::Foot);
    let mut world = hecs::World::new();
    let starts = [(3.0, 2.0), (12.0, 9.0), (22.0, 12.0), (28.0, 4.0), (8.0, 25.0), (36.0, 26.0), (16.0, 34.0), (2.0, 36.0)];
    for i in 0..wanderers {
        let (x, z) = starts[i % starts.len()];
        let mut c = Critter::new(i as f32 * 1.7, 0.5, 11 + i as u32 * 7, if i % 2 == 0 { 1.0 } else { -1.0 });
        c.mood = Mood::Walk;
        world.spawn((c, Body::new(half_w, height), Look::new(0, Vec3::new(x, 1.0, z), 0.0), Creature::of(0)));
    }
    // (start, goal, counted): behind the pocket from outside it, through
    // the gap in the wall, past the trunks, and up onto the 1 m ledge. Only
    // the trunks count toward `arrived`: the pocket and the ledge cannot be
    // reached, and finding the gap from off to one side of it takes a path
    // rather than steering, which walkers do not plan.
    let goals = [
        (Vec3::new(32.25, 1.0, 26.0), Vec3::new(32.25, 1.0, 39.5), false),
        (Vec3::new(20.4, 1.0, 26.0), Vec3::new(20.4, 1.0, 36.0), false),
        (Vec3::new(10.0, 1.0, 20.0), Vec3::new(30.0, 1.0, 26.0), true),
        (Vec3::new(20.5, 1.0, 1.5), Vec3::new(20.5, 2.0, 5.5), false),
    ];
    let mut seekers = Vec::new();
    for (k, &(at, goal, ok)) in goals.iter().enumerate() {
        let mut c = Critter::new(0.0, 999.0, 101 + k as u32, 1.0);
        c.mood = Mood::Walk;
        let e = world.spawn((c, Body::new(half_w, height), Look::new(0, at, std::f32::consts::PI), Creature::of(0)));
        seekers.push((e, goal, ok));
    }
    let dt = 1.0 / 30.0;
    let mut bench = Bench::new();
    let steps = (seconds / dt) as usize;
    for step in 0..steps {
        for &(e, goal, _) in &seekers {
            let pos = world.get::<&Look>(e).unwrap().pos;
            let mut c = world.get::<&mut Critter>(e).unwrap();
            let d = goal - pos;
            if Vec3::new(d.x, 0.0, d.z).length() > 1.0 {
                c.heading = d.x.atan2(d.z);
                c.mood = Mood::Walk;
            } else {
                c.mood = Mood::Idle;
            }
            c.timer = 999.0;
        }
        update(&mut bench.cx(&mut world, &species, &models, &terrain, &threat, dt, step as f32 * dt));
    }
    let mut arrived = 0;
    let mut reachable = 0;
    for &(e, goal, ok) in &seekers {
        let pos = world.get::<&Look>(e).unwrap().pos;
        if ok {
            reachable += 1;
            let d = Vec3::new(goal.x - pos.x, 0.0, goal.z - pos.z).length();
            arrived += (d < 2.0) as u32;
            if d >= 2.0 && lur_base::knob::COURSE_DEBUG.is_set() {
                eprintln!("{}: goal {goal} missed, ended at {pos}", SIZES[size].0);
            }
        }
    }
    Run {
        stats: bench.stats,
        arrived,
        seekers: reachable,
        animal_s: seconds * (wanderers + seekers.len()) as f32,
    }
}

/// One line per size, per animal-minute where it is a rate.
pub fn report(runs: &[Run]) -> String {
    let mut s = String::from("size     spins/min snaps/min scrambles brush/min foliage/min stuck  gave_up  arrived\n");
    for (k, r) in runs.iter().enumerate() {
        let m = r.animal_s / 60.0;
        let st = &r.stats;
        s += &format!(
            "{:<8} {:>9.2} {:>9.2} {:>9} {:>9.1} {:>11.1} {:>5} {:>8} {:>5}/{}\n",
            SIZES[k].0,
            st.spins as f32 / m,
            st.snaps as f32 / m,
            st.jumps as f32,
            st.in_brush as f32 / m,
            st.on_foliage as f32 / m,
            st.stuck,
            st.gave_up,
            r.arrived,
            r.seekers
        );
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No size of walker spins, snaps round, jumps, stands on a bush or
    /// gives up on the course, and each gets past the trunks to its goal.
    #[test]
    fn walkers_cross_the_course_without_spinning_snapping_or_hopping() {
        for k in 0..SIZES.len() {
            let r = run(k, 4, 60.0);
            let st = &r.stats;
            let name = SIZES[k].0;
            assert_eq!(st.spins, 0, "{name} spun\n{}", report(&[r]));
            assert_eq!(st.snaps, 0, "{name} snapped round");
            assert_eq!(st.on_foliage, 0, "{name} stood on a bush");
            assert_eq!(st.gave_up, 0, "{name} gave up");
            assert_eq!(r.arrived, r.seekers, "{name} did not get past the trunks");
        }
    }

    /// One walker on `store`, set walking along +Z from `at` for `seconds`:
    /// its drawn height each step (feet plus `Look::lift`) and where it ended.
    fn walk_on(store: &Store, at: Vec3, seconds: f32) -> (Vec<f32>, Vec3) {
        let terrain = super::super::terrain::Terrain { store, land: None, sea: -100.0 };
        let species = vec![species(1.3)];
        let models = vec![model(0.28, 1.4)];
        let threat = Threat::new(Vec3::new(-200.0, 1.0, -200.0), Vec3::ZERO, Mode::Foot);
        let mut world = hecs::World::new();
        let mut c = Critter::new(0.0, 999.0, 5, 1.0);
        c.mood = Mood::Walk;
        let e = world.spawn((c, Body::new(0.28, 1.4), Look::new(0, at, std::f32::consts::PI), Creature::of(0)));
        let dt = 1.0 / 30.0;
        let mut bench = Bench::new();
        let mut drawn = Vec::new();
        for step in 0..(seconds / dt) as usize {
            update(&mut bench.cx(&mut world, &species, &models, &terrain, &threat, dt, step as f32 * dt));
            let l = world.get::<&Look>(e).unwrap();
            drawn.push(l.pos.y + l.lift);
        }
        let end = world.get::<&Look>(e).unwrap().pos;
        (drawn, end)
    }

    /// Up a half-metre ledge, the body is drawn easing up rather than
    /// jumping the whole step at once, and it ends on top.
    #[test]
    fn a_step_up_is_drawn_eased() {
        let mut store = course();
        fill(&mut store, (35.0, 41.0), (1.0, 1.5), (8.0, 20.0), 1);
        let (drawn, end) = walk_on(&store, Vec3::new(38.0, 1.0, 4.0), 6.0);
        assert!(end.y > 1.4 && end.z > 9.0, "did not get up the ledge: {end}");
        let most = drawn.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        assert!(most < 0.25, "the drawn body moved {most} m in one step");
    }

    /// Fallen into a hole 0.75 m deep, too deep to step out of, a walker
    /// scrambles out once it finds it is stuck.
    #[test]
    fn a_walker_scrambles_out_of_a_hole() {
        let mut store = course();
        fill(&mut store, (35.0, 38.0), (0.25, 1.0), (35.0, 38.0), crate::world::material::AIR);
        let (_, end) = walk_on(&store, Vec3::new(36.5, 0.25, 36.0), 20.0);
        assert!(end.y > 0.9, "still in the hole at {end}");
    }

    /// The numbers, for reading: `cargo test -p lur_play course_report -- --nocapture --ignored`.
    #[test]
    #[ignore]
    fn course_report() {
        let runs: Vec<Run> = (0..SIZES.len()).map(|k| run(k, 6, 180.0)).collect();
        eprintln!("{}", report(&runs));
    }
}
