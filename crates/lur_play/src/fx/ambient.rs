//! What comes down out of the trees on its own: leaves in autumn, blossom in
//! spring, seeds on a summer breeze.
//!
//! Each try picks a column near the camera and looks down it for a crown.
//! Only a tree that is wearing the right thing drops anything: a leaf falls
//! from a voxel of some plant's autumn colour, a petal from some plant's
//! blossom, so a pine wood stays still in October and a turning wood drops
//! leaves tree by tree as the turn walks through it. The particle wears the
//! material it fell from.
//!
//! After dark on a still evening a material that `sheds` lets its fx go the
//! same way, from further off: Jokulgil's lantern seeds rising out of the
//! arolla elders. A material that `rains` lets its fx go all day in every
//! season: the petals of Xtabentun's groves, which never stop flowering.
//!
//! Further out, the wind shows on the land itself: snow smoking off the lee
//! lip of a ridge when it blows (`spindrift`), and on a hot still day a dust
//! devil wandering over dry, open ground (`dust_devil`). Both are looked for
//! well away from the camera, since they are things seen across a valley.

use super::Fx;
use crate::world::material::AIR;
use crate::world::matlib::{self, flag};
use crate::world::season::Season;
use crate::world::store::Store;
use glam::Vec3;

/// How far from the camera a leaf may start, metres.
const REACH: f32 = 18.0;
/// How far above and below the eye a column is searched, metres.
const ABOVE: f32 = 18.0;
const BELOW: f32 = 8.0;

/// How far from the camera a shedding crown may let something go, metres:
/// lantern seeds are lights, seen well past a falling leaf.
const SHED_REACH: f32 = 45.0;
/// Tries a second for shedding materials, at full dark and no wind.
const SHED_RATE: f32 = 240.0;
/// How far from the camera a raining crown may let something go, metres,
/// and tries a second: enough that a grove stands in a steady fall.
const RAIN_REACH: f32 = 24.0;
const RAIN_RATE: f32 = 160.0;

/// Tries a second in each season, before the wind has its say.
fn rate(s: Season) -> f32 {
    match s {
        Season::Autumn => 80.0,
        Season::Spring => 40.0,
        Season::Summer => 8.0,
        Season::Winter => 0.0,
    }
}

/// Which materials drop what, worked out once per library.
#[derive(Clone, Debug)]
pub struct State {
    /// Some plant's autumn leaf.
    autumn: Vec<bool>,
    /// Some plant's blossom: a leaf material, its own or a coat's, named for
    /// blossom (the cherry's `blossom_leaves`, the ipe's `ipe_blossom`).
    blossom: Vec<bool>,
    /// What a material sheds after dark (`MaterialDef::sheds`), by id.
    sheds: Vec<Option<String>>,
    /// Whether any material reached sheds at all, so the pass costs nothing
    /// in every other world.
    any_sheds: bool,
    /// What a material lets fall all day (`MaterialDef::rains`), by id.
    rains: Vec<Option<String>>,
    any_rains: bool,
    owed: f32,
    owed_shed: f32,
    owed_rain: f32,
    owed_drift: f32,
    /// Dust devils on the go.
    devils: Vec<Devil>,
    /// Lee lips blowing snow now.
    plumes: Vec<Plume>,
}

/// Snow streaming off one lee lip for a few seconds, gusting.
#[derive(Clone, Copy, Debug)]
struct Plume {
    at: Vec3,
    age: f32,
    life: f32,
}

/// A dust devil: where it stands, how it wanders, how old it is.
#[derive(Clone, Copy, Debug)]
struct Devil {
    at: Vec3,
    vel: Vec3,
    age: f32,
    life: f32,
    mat: crate::world::material::Mat,
}

impl Default for State {
    fn default() -> Self {
        State {
            autumn: vec![false; crate::world::material::IDS],
            blossom: vec![false; crate::world::material::IDS],
            sheds: vec![None; crate::world::material::IDS],
            any_sheds: false,
            rains: vec![None; crate::world::material::IDS],
            any_rains: false,
            owed: 0.0,
            owed_shed: 0.0,
            owed_rain: 0.0,
            owed_drift: 0.0,
            devils: Vec::new(),
            plumes: Vec::new(),
        }
    }
}

impl State {
    pub fn of(lib: &crate::library::Library) -> State {
        let mut s = State::default();
        for (pi, p) in lib.plants.iter().enumerate() {
            if let Some(m) = p.autumn.as_deref().and_then(|n| lib.material(n)) {
                s.autumn[m as usize] = true;
            }
            // A plant whose coats turn different colours (crimson, orange and
            // gold maples) drops leaves of each.
            for (which, c) in lib.plant_coats(pi).iter().enumerate() {
                for k in 0..c.shades.max(1) {
                    if let Some(m) = lib.worn(pi, which, k).get("autumn") {
                        s.autumn[m as usize] = true;
                    }
                }
                for (slot, paint) in &c.paint {
                    if let (true, crate::library::Paint::Material(n)) = (slot == "leaf", paint) {
                        if let Some(m) = lib.material(n).filter(|_| n.contains("blossom")) {
                            s.blossom[m as usize] = true;
                        }
                    }
                }
            }
            if let Some(m) = p.leaf.as_deref().filter(|n| n.contains("blossom")).and_then(|n| lib.material(n)) {
                s.blossom[m as usize] = true;
            }
        }
        for m in &lib.materials {
            if let (Some(fx), Some(id)) = (m.sheds.as_ref(), lib.material(&m.name)) {
                if id != AIR {
                    s.sheds[id as usize] = Some(fx.clone());
                    s.any_sheds = true;
                }
            }
            if let (Some(fx), Some(id)) = (m.rains.as_ref(), lib.material(&m.name)) {
                if id != AIR {
                    s.rains[id as usize] = Some(fx.clone());
                    s.any_rains = true;
                }
            }
        }
        s
    }

    /// Whether `m` is some plant's blossom.
    pub fn blossom(&self, m: crate::world::material::Mat) -> bool {
        self.blossom[m as usize]
    }
}

/// One step of falling leaves round the eye. `wind` is the weather's
/// multiplier (about 0 to 1.5); `dark` is how far into the evening it is, 0
/// in daylight to 1 at full night; `heat` the weather's heat and `wet` how
/// much rain is falling, 0 to 1. `water` gives the water surface over a
/// spot, metres (`Game::water_at`): the sea is a plane, not voxels, so the
/// store alone shows a seabed as dry ground.
#[allow(clippy::too_many_arguments)]
pub fn step(fx: &mut Fx, store: &Store, water: &dyn Fn(Vec3) -> f32, eye: Vec3, season: Season, wind: f32, dark: f32, heat: f32, wet: f32, dt: f32) {
    if !fx.on {
        return;
    }
    shed(fx, store, eye, wind, dark, dt);
    rain(fx, store, eye, wind, dt);
    spindrift(fx, store, eye, wind, dt);
    devils(fx, store, water, eye, wind, dark, heat, wet, dt);
    let r = rate(season) * (0.5 + 0.5 * wind.clamp(0.0, 2.0));
    fx.ambient.owed += r * dt;
    // A frame that came late does not dump a pile of leaves at once.
    fx.ambient.owed = fx.ambient.owed.min(8.0);
    while fx.ambient.owed >= 1.0 {
        fx.ambient.owed -= 1.0;
        let (a, d) = (fx.roll() * std::f32::consts::TAU, REACH * fx.roll().sqrt());
        let (x, z) = (eye.x + a.cos() * d, eye.z + a.sin() * d);
        let (vx, vz) = ((x * 4.0).floor() as i32, (z * 4.0).floor() as i32);
        let top = ((eye.y + ABOVE) * 4.0) as i32;
        let bottom = ((eye.y - BELOW) * 4.0) as i32;
        // Every other voxel down the column: a crown is never one voxel thick.
        let mut vy = top;
        while vy > bottom {
            let Some(m) = store.get(vx, vy, vz) else {
                vy -= 32;
                continue;
            };
            if m == AIR {
                vy -= 2;
                continue;
            }
            let at = Vec3::new(x, vy as f32 / 4.0 - 0.1, z);
            let down = Vec3::NEG_Y;
            match season {
                Season::Autumn if fx.ambient.autumn[m as usize] => fx.burst("leaf_fall", at, down, m, 1.0),
                Season::Spring if fx.ambient.blossom[m as usize] => fx.burst("petal_fall", at, down, m, 1.0),
                Season::Summer if matlib::has(m, flag::FOLIAGE) || matlib::has(m, flag::GROWS) => fx.burst("seed_drift", at, down, 0, 1.0),
                _ => {}
            }
            break;
        }
    }
}

/// After dark on a still evening, what shedding materials let go: each try
/// picks a column within `SHED_REACH` and looks down it for the first solid
/// voxel; if that sheds, its fx is let go from just above it.
fn shed(fx: &mut Fx, store: &Store, eye: Vec3, wind: f32, dark: f32, dt: f32) {
    if !fx.ambient.any_sheds || dark <= 0.0 {
        fx.ambient.owed_shed = 0.0;
        return;
    }
    // Most on a still evening: a fair day's wind (1) lets three quarters
    // go, a gale (2.5) none.
    let still = (1.25 - 0.5 * wind).clamp(0.0, 1.0);
    fx.ambient.owed_shed = (fx.ambient.owed_shed + SHED_RATE * dark * still * dt).min(8.0);
    while fx.ambient.owed_shed >= 1.0 {
        fx.ambient.owed_shed -= 1.0;
        let (a, d) = (fx.roll() * std::f32::consts::TAU, SHED_REACH * fx.roll().sqrt());
        let (x, z) = (eye.x + a.cos() * d, eye.z + a.sin() * d);
        let (vx, vz) = ((x * 4.0).floor() as i32, (z * 4.0).floor() as i32);
        let top = ((eye.y + 30.0) * 4.0) as i32;
        let bottom = ((eye.y - 30.0) * 4.0) as i32;
        let mut vy = top;
        while vy > bottom {
            let Some(m) = store.get(vx, vy, vz) else {
                vy -= 32;
                continue;
            };
            if m == AIR {
                vy -= 2;
                continue;
            }
            if let Some(name) = fx.ambient.sheds[m as usize].clone() {
                fx.burst(&name, Vec3::new(x, vy as f32 / 4.0 + 0.3, z), Vec3::Y, m, 1.0);
            }
            break;
        }
    }
}

/// What raining materials let fall, day and night in every season: each
/// try picks a column within `RAIN_REACH` and looks down it for the first
/// solid voxel; if that rains, its fx falls from just under it. A wind
/// shakes more down.
fn rain(fx: &mut Fx, store: &Store, eye: Vec3, wind: f32, dt: f32) {
    if !fx.ambient.any_rains {
        return;
    }
    let shake = 0.6 + 0.4 * wind.clamp(0.0, 2.0);
    fx.ambient.owed_rain = (fx.ambient.owed_rain + RAIN_RATE * shake * dt).min(12.0);
    while fx.ambient.owed_rain >= 1.0 {
        fx.ambient.owed_rain -= 1.0;
        let (a, d) = (fx.roll() * std::f32::consts::TAU, RAIN_REACH * fx.roll().sqrt());
        let (x, z) = (eye.x + a.cos() * d, eye.z + a.sin() * d);
        let (vx, vz) = ((x * 4.0).floor() as i32, (z * 4.0).floor() as i32);
        let top = ((eye.y + ABOVE) * 4.0) as i32;
        let bottom = ((eye.y - BELOW) * 4.0) as i32;
        let mut vy = top;
        while vy > bottom {
            let Some(m) = store.get(vx, vy, vz) else {
                vy -= 32;
                continue;
            };
            if m == AIR {
                vy -= 2;
                continue;
            }
            if let Some(name) = fx.ambient.rains[m as usize].clone() {
                fx.burst(&name, Vec3::new(x, vy as f32 / 4.0 - 0.1, z), Vec3::NEG_Y, m, 1.0);
            }
            break;
        }
    }
}

/// Where spindrift and dust devils are looked for: far enough off to be seen
/// across the land, near enough to be streamed in at full detail.
const FAR_NEAR: f32 = 30.0;
const FAR_REACH: f32 = 150.0;

/// Tries a second for a lee lip to blow snow off, in a fair day's wind; it
/// rises fast with more.
const DRIFT_RATE: f32 = 12.0;
/// How far the ground must fall in the 6 m downwind of a spot for snow to
/// blow off it there, metres (about 8 degrees).
const LEE_DROP: f32 = 0.85;

/// The ground at (x, z): its height in metres, from the generated land, and
/// the material on top of it if that column is streamed in.
fn far_ground(store: &Store, x: f32, z: f32) -> Option<(f32, crate::world::material::Mat)> {
    let h = store.ground_vox((x * 4.0).floor() as i32, (z * 4.0).floor() as i32)? / 4.0;
    let (top, m) = crate::world::ground::voxel_ground(store, x, z, h + 2.0)?;
    // A tree or a roof is not the ground the wind is lifting off.
    ((top - h).abs() < 1.0).then_some((top, m))
}

/// Whether `m` is one of `any`, going by what its JSON says or else its name
/// (`Surface::of`), the way the wheels decide what they throw up.
fn surface_is(m: crate::world::material::Mat, any: &[crate::world::surface::Surface]) -> bool {
    any.contains(&crate::world::surface::Surface::of(m))
}

/// Open dry ground a dust devil can lift: loose sand, or bare earth that is
/// not a forest's duff, a road or gravel.
fn dusty(m: crate::world::material::Mat) -> bool {
    use crate::world::surface::Surface;
    match Surface::of(m) {
        Surface::SandSoft => true,
        Surface::Hardpack => !matlib::name(m).is_some_and(|n| {
            let n = n.to_ascii_lowercase();
            ["duff", "litter", "road", "path", "track", "gravel", "shingle", "cobble", "paving"].iter().any(|k| n.contains(k))
        }),
        _ => false,
    }
}

/// Whether the ground at (x, top, z) lies under the sea, a lake or a river.
fn under_water(water: &dyn Fn(Vec3) -> f32, x: f32, top: f32, z: f32) -> bool {
    water(Vec3::new(x, top, z)) > top - 0.05
}

/// Snow smoking off the lip of a ridge: each try picks a spot well out from
/// the camera and lets a plume go if the ground there is snow, the land
/// falls away downwind of it (the lee lip, where a cornice builds) and does
/// not rise much upwind (a crest, not the foot of a slope). Only once the
/// wind is up; a still day lifts nothing.
/// `VG_FX_TRACE=1`: print what the far-wind passes tried and let go, every
/// few hundred tries, to see why a place has none.
fn trace() -> bool {
    lur_base::knob::VG_FX_TRACE.is_set()
}

static TRACE: [std::sync::atomic::AtomicU32; 6] = [const { std::sync::atomic::AtomicU32::new(0) }; 6];

fn count(i: usize) {
    if !trace() {
        return;
    }
    use std::sync::atomic::Ordering::Relaxed;
    let n = TRACE[i].fetch_add(1, Relaxed) + 1;
    if i == 0 && n % 100 == 0 {
        let c: Vec<u32> = TRACE.iter().map(|a| a.load(Relaxed)).collect();
        eprintln!("far wind: {} tries, {} no ground, {} not a lee lip, {} not loaded, {} not snow, {} plumes", c[0], c[1], c[2], c[3], c[4], c[5]);
    }
}

fn spindrift(fx: &mut Fx, store: &Store, eye: Vec3, wind: f32, dt: f32) {
    let strength = ((wind - 0.7) / 0.6).clamp(0.0, 1.5);
    let blow = fx.wind;
    if strength <= 0.0 || blow.length_squared() < 1e-4 {
        fx.ambient.owed_drift = 0.0;
        fx.ambient.plumes.clear();
        return;
    }
    let down = blow.normalize();
    fx.ambient.owed_drift = (fx.ambient.owed_drift + DRIFT_RATE * strength * dt).min(4.0);
    while fx.ambient.owed_drift >= 1.0 {
        fx.ambient.owed_drift -= 1.0;
        count(0);
        let (a, d) = (fx.roll() * std::f32::consts::TAU, FAR_NEAR + (FAR_REACH - FAR_NEAR) * fx.roll().sqrt());
        let (x, z) = (eye.x + a.cos() * d, eye.z + a.sin() * d);
        let gv = |x: f32, z: f32| store.ground_vox((x * 4.0).floor() as i32, (z * 4.0).floor() as i32).map(|v| v / 4.0);
        let (Some(h), Some(lee), Some(up)) = (gv(x, z), gv(x + down.x * 6.0, z + down.z * 6.0), gv(x - down.x * 6.0, z - down.z * 6.0)) else {
            count(1);
            continue;
        };
        if h - lee < LEE_DROP || up - h > 0.8 {
            count(2);
            continue;
        }
        let Some((top, m)) = far_ground(store, x, z) else {
            count(3);
            continue;
        };
        if !surface_is(m, &[crate::world::surface::Surface::Snow]) {
            count(4);
            continue;
        }
        count(5);
        if fx.ambient.plumes.len() < PLUMES {
            let life = 5.0 + 7.0 * fx.roll();
            if trace() {
                eprintln!("far wind: a plume at {x:.0},{:.0},{z:.0}, eye {eye:.0}, down {down:.2}, {} particles", top, fx.items.len());
            }
            fx.ambient.plumes.push(Plume { at: Vec3::new(x, top + 0.3, z), age: 0.0, life });
        }
    }
    // Each lip streams snow while it lasts, in gusts.
    let mut list = std::mem::take(&mut fx.ambient.plumes);
    list.retain_mut(|p| {
        p.age += dt;
        if p.age >= p.life || strength <= 0.0 {
            return false;
        }
        let k = (p.age / 1.5).min(1.0) * ((p.life - p.age) / 2.0).min(1.0);
        let gust = 0.55 + 0.45 * (p.age * 1.7 + p.life * 3.1).sin().max(0.0);
        let spread = Vec3::new(fx.roll() - 0.5, 0.0, fx.roll() - 0.5) * 6.0;
        fx.trickle("spindrift", p.at + spread, down + Vec3::Y * 0.6, 0, PLUME_PUFFS * k * gust * (0.6 + 0.4 * strength), dt);
        true
    });
    fx.ambient.plumes = list;
}

/// Spots tried for a dust devil when one is due.
const DEVIL_TRIES: u32 = 12;
/// Most lee lips blowing at once.
const PLUMES: usize = 6;
/// Puffs a second off a blowing lip.
const PLUME_PUFFS: f32 = 26.0;

/// Chances a second of a new dust devil starting, at full heat with none
/// about.
const DEVIL_RATE: f32 = 1.0 / 20.0;
/// Most dust devils at once.
const DEVILS: usize = 2;
/// Puffs a second each devil lifts.
const DEVIL_PUFFS: f32 = 32.0;

/// Dust devils: on a dry, sunny day with little wind, now and then one
/// starts on open, flat, dry ground (sand or hardpack) out from the camera,
/// wanders downwind lifting a column of the ground's own dust, and dies
/// away. Not in rain, not after dark, not in a gale (which tears them up).
#[allow(clippy::too_many_arguments)]
fn devils(fx: &mut Fx, store: &Store, water: &dyn Fn(Vec3) -> f32, eye: Vec3, wind: f32, dark: f32, heat: f32, wet: f32, dt: f32) {
    let fair = (1.0 - dark * 4.0).clamp(0.0, 1.0) * (1.0 - wet * 8.0).clamp(0.0, 1.0) * (1.0 - ((wind - 1.1) / 0.3).clamp(0.0, 1.0));
    let chance = DEVIL_RATE * (0.35 + heat) * fair * dt;
    // When one is due, a few spots are tried for it, so a world with only a
    // little open sand still gets its share there.
    if fx.ambient.devils.len() < DEVILS && fx.roll() < chance {
        for _ in 0..DEVIL_TRIES {
            let (a, d) = (fx.roll() * std::f32::consts::TAU, 50.0 + (FAR_REACH - 50.0) * fx.roll().sqrt());
            let (x, z) = (eye.x + a.cos() * d, eye.z + a.sin() * d);
            let Some((top, m)) = far_ground(store, x, z) else { continue };
            let flat = [(5.0, 0.0), (-5.0, 0.0), (0.0, 5.0), (0.0, -5.0)].iter().all(|(ox, oz)| {
                store.ground_vox(((x + ox) * 4.0).floor() as i32, ((z + oz) * 4.0).floor() as i32).is_some_and(|v| (v / 4.0 - top).abs() < 0.8)
            });
            if flat && dusty(m) && !under_water(water, x, top, z) {
                let life = 14.0 + 16.0 * fx.roll();
                if trace() {
                    eprintln!("far wind: a dust devil at {x:.0},{top:.0},{z:.0} on {}", matlib::name(m).unwrap_or("?"));
                }
                fx.ambient.devils.push(Devil { at: Vec3::new(x, top, z), vel: Vec3::ZERO, age: 0.0, life, mat: m });
                break;
            }
        }
    }
    let blow = fx.wind;
    let mut list = std::mem::take(&mut fx.ambient.devils);
    list.retain_mut(|dv| {
        dv.age += dt;
        if dv.age >= dv.life || fair <= 0.0 {
            return false;
        }
        // Carried by the breeze, wandering off it.
        let wander = Vec3::new((dv.age * 0.31 + dv.life).sin(), 0.0, (dv.age * 0.23 + dv.life * 1.7).cos()) * 1.2;
        dv.vel += (blow * 0.6 + wander - dv.vel) * (dt * 0.5).min(1.0);
        let next = dv.at + dv.vel * dt;
        let Some((top, m)) = far_ground(store, next.x, next.z) else { return false };
        // Off the dry ground (onto grass, rock or water) it dies.
        if !dusty(m) || under_water(water, next.x, top, next.z) {
            return false;
        }
        dv.at = Vec3::new(next.x, top, next.z);
        dv.mat = m;
        // Grows in, holds, then fades.
        let k = (dv.age / 3.0).min(1.0) * ((dv.life - dv.age) / 4.0).min(1.0);
        fx.trickle("dust_devil", dv.at + Vec3::Y * 0.2, Vec3::Y, dv.mat, DEVIL_PUFFS * k, dt);
        fx.trickle("dust_devil_skirt", dv.at + Vec3::Y * 0.1, Vec3::Y, dv.mat, DEVIL_PUFFS * 0.4 * k, dt);
        true
    });
    fx.ambient.devils = list;
}
