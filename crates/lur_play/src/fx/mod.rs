//! Particles: short-lived bits of matter thrown up by something happening.
//! Dust off a landing, a splash, chips off a wall that was shot, smoke from a
//! muzzle, leaves coming down in autumn.
//!
//! The pool lives on the CPU (positions, velocities, ages) and is packed into
//! a storage buffer once a frame, the way world/plates.rs does it, then drawn
//! in two instanced draws (render/particles.rs, shaders/particles.wgsl): solid
//! bits that write depth, and soft bits that blend.
//!
//! What a burst looks like is a library entry under `library/fx/`, so a
//! new effect is a JSON file. Code only says where and when: `burst` for a
//! one-off, `trickle` for a steady stream, `hooks.rs` for the events the game
//! already has, `ambient.rs` for what drifts down on its own.
//!
//! Nothing here touches the simulation. The pool has its own random stream and
//! only reads the store, so a match, a bench or a seeded run is the same with
//! or without it.

pub mod ambient;
pub mod hooks;
pub mod thunk;

use crate::world::material::Mat;
use lur_scene::particles::Particle as Drawn;
/// Most particles alive at once. A burst that would go over the cap is cut
/// short; nothing already flying is dropped for it.
pub use lur_scene::particles::MAX_PARTICLES;
use crate::world::material::AIR;
use crate::world::store::Store;
use glam::Vec3;

pub use crate::defs::fx::{FxDef, Shape};

/// A burst asked for by something that has no pool of its own to hand: an
/// animal breaking the water (creatures/swim.rs). The list lives on
/// `Entities`; `Game` drains it into the pool after each step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    /// The effect (`library/fx/`).
    pub name: &'static str,
    pub at: Vec3,
    /// Particles start anywhere in a level disc this wide round `at`, metres.
    pub radius: f32,
    pub dir: Vec3,
    pub amount: f32,
}

/// Cues kept waiting; a world nobody draws keeps only the latest.
const CUES_KEPT: usize = 256;

/// Add a cue to a waiting list, dropping the oldest past `CUES_KEPT`.
pub fn cue(list: &mut Vec<Cue>, c: Cue) {
    if list.len() >= CUES_KEPT {
        list.remove(0);
    }
    list.push(c);
}

/// One particle in flight.
#[derive(Clone, Copy, Debug)]
struct Particle {
    pos: Vec3,
    vel: Vec3,
    age: f32,
    life: f32,
    /// Its own scale on the def's size.
    scale: f32,
    spin: f32,
    spin_rate: f32,
    def: u16,
    /// The material whose colour it wears; 0 for its own.
    mat: Mat,
    /// A colour in place of the def's, sRGB (`trickle_in`).
    color: Option<[u8; 3]>,
    /// Lying on the ground.
    rest: bool,
    seed: u32,
}

/// The pool, the effects it knows, and its own random stream.
pub struct Fx {
    items: Vec<Particle>,
    defs: Vec<FxDef>,
    rng: u32,
    /// Fractional particles a trickle owes, per def, so a slow stream still
    /// comes out at its rate.
    owed: Vec<f32>,
    /// How far the frame is between two steps, for drawing.
    pub alpha: f32,
    /// The wind the pool is carried by, m/s, set before each step.
    pub wind: Vec3,
    /// Level unit vector toward the world's `lure_bearing` (zero without
    /// one): an fx with `lure` drifts this way whatever the wind.
    pub lure: Vec3,
    /// The library the defs came from, so a new world's are picked up.
    lib_tag: usize,
    /// Kept between frames: the state `hooks` and `ambient` compare against.
    pub hooks: hooks::State,
    pub ambient: ambient::State,
    pub thunk: thunk::State,
    /// Off with the environment variable VOXEL_FX=0, for comparisons.
    pub on: bool,
    /// Where something that bounces (`FxDef::bounce`) struck the ground
    /// since last taken, and how fast, m/s: the game rings a casing on the
    /// floor from these (`take_clinks`). Capped at `CLINKS`.
    clinks: Vec<(Vec3, f32)>,
}

/// Bounces kept for the sound to take, and the slowest strike that bounces
/// at all, m/s; anything slower lies where it is.
const CLINKS: usize = 8;
const BOUNCE_V: f32 = 0.8;

impl Default for Fx {
    fn default() -> Self {
        Fx {
            items: Vec::new(),
            defs: Vec::new(),
            rng: 0x9e37_79b9,
            owed: Vec::new(),
            alpha: 0.0,
            wind: Vec3::ZERO,
            lure: Vec3::ZERO,
            lib_tag: 0,
            hooks: Default::default(),
            ambient: Default::default(),
            thunk: Default::default(),
            on: !lur_base::knob::VOXEL_FX.off(),
            clinks: Vec::new(),
        }
    }
}

fn srgb_to_linear(c: u8) -> f32 {
    let c = c as f32 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Two directions square to `d` and to each other.
fn basis(d: Vec3) -> (Vec3, Vec3) {
    let up = if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
    let u = d.cross(up).normalize_or(Vec3::X);
    (u, d.cross(u))
}

impl Fx {
    /// Take the effects from a library. A library already taken is left
    /// alone; a different one (a new world) replaces the defs and empties
    /// the pool, since its particles named the old list.
    pub fn use_library(&mut self, lib: &crate::library::Library) {
        let tag = lib as *const _ as usize;
        if tag == self.lib_tag {
            return;
        }
        self.lib_tag = tag;
        self.defs = lib.fx.to_vec();
        self.owed = vec![0.0; self.defs.len()];
        self.items.clear();
        self.ambient = ambient::State::of(lib);
        self.thunk = thunk::State::of(lib);
    }

    #[cfg(test)]
    pub fn with_defs(defs: Vec<FxDef>) -> Fx {
        let owed = vec![0.0; defs.len()];
        Fx {
            defs,
            owed,
            on: true,
            ..Default::default()
        }
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    fn find(&self, name: &str) -> Option<usize> {
        self.defs.iter().position(|d| d.name == name)
    }

    /// 0 to 1.
    fn roll(&mut self) -> f32 {
        // xorshift32: its own stream, never the simulation's.
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }

    fn between(&mut self, r: [f32; 2]) -> f32 {
        r[0] + (r[1] - r[0]) * self.roll()
    }

    /// A direction within `half` radians of `d`.
    fn spread(&mut self, d: Vec3, half: f32) -> Vec3 {
        let (u, w) = basis(d);
        // Uniform over the cap: cos of the angle uniform between cos(half) and 1.
        let c = 1.0 - self.roll() * (1.0 - half.cos());
        let s = (1.0 - c * c).max(0.0).sqrt();
        let a = self.roll() * std::f32::consts::TAU;
        (d * c + (u * a.cos() + w * a.sin()) * s).normalize_or(d)
    }

    /// Throw a burst of the effect `name` from `at`, out along `dir`.
    /// `mat` is the material it came off, for an effect that wears one (0
    /// for none); `amount` scales the count (a harder landing throws more).
    /// An effect the library doesn't have does nothing.
    pub fn burst(&mut self, name: &str, at: Vec3, dir: Vec3, mat: Mat, amount: f32) {
        self.burst_in(name, at, 0.0, dir, mat, amount);
    }

    /// `burst`, with each particle starting anywhere in a level disc
    /// `radius` metres round `at`: a breaching whale's splash is metres wide.
    pub fn burst_in(&mut self, name: &str, at: Vec3, radius: f32, dir: Vec3, mat: Mat, amount: f32) {
        if !self.on {
            return;
        }
        let Some(i) = self.find(name) else { return };
        let [lo, hi] = self.defs[i].count;
        let n = ((lo as f32 + (hi.saturating_sub(lo) + 1) as f32 * self.roll()).floor() * amount.max(0.0)).round() as u32;
        for _ in 0..n {
            let mut from = at;
            if radius > 0.0 {
                let (a, r) = (self.roll() * std::f32::consts::TAU, radius * self.roll().sqrt());
                from += Vec3::new(a.cos() * r, 0.0, a.sin() * r);
            }
            self.spawn(i, from, dir, mat, None);
        }
    }

    /// Throw every waiting cue.
    pub fn take(&mut self, cues: &mut Vec<Cue>) {
        for c in cues.drain(..) {
            self.burst_in(c.name, c.at, c.radius, c.dir, 0, c.amount);
        }
    }

    /// A steady stream of `name` at `rate` a second, for one step of `dt`:
    /// call every step for as long as it should run.
    pub fn trickle(&mut self, name: &str, at: Vec3, dir: Vec3, mat: Mat, rate: f32, dt: f32) {
        self.stream(name, at, dir, (mat, None), rate, dt);
    }

    /// `trickle`, in the sRGB colour `color` in place of the effect's own: a
    /// kart's drift smokes and sparks in the kart's colour.
    pub fn trickle_in(&mut self, name: &str, at: Vec3, dir: Vec3, color: [u8; 3], rate: f32, dt: f32) {
        self.stream(name, at, dir, (0, Some(color)), rate, dt);
    }

    fn stream(&mut self, name: &str, at: Vec3, dir: Vec3, (mat, color): (Mat, Option<[u8; 3]>), rate: f32, dt: f32) {
        if !self.on {
            return;
        }
        let Some(i) = self.find(name) else { return };
        self.owed[i] += rate.max(0.0) * dt;
        while self.owed[i] >= 1.0 {
            self.owed[i] -= 1.0;
            self.spawn(i, at, dir, mat, color);
        }
    }

    /// The bounces since last asked: where, and how hard.
    pub fn take_clinks(&mut self) -> Vec<(Vec3, f32)> {
        std::mem::take(&mut self.clinks)
    }

    /// How many of effect `name` are alive.
    pub fn count_of(&self, name: &str) -> usize {
        self.find(name).map_or(0, |i| self.items.iter().filter(|p| p.def as usize == i).count())
    }

    /// One particle of def `i`.
    fn spawn(&mut self, i: usize, at: Vec3, dir: Vec3, mat: Mat, color: Option<[u8; 3]>) {
        let most = self.defs[i].most as usize;
        if most > 0 {
            // Its own cap: the oldest of the kind makes way.
            let mine = self.items.iter().enumerate().filter(|(_, p)| p.def as usize == i);
            let (n, oldest) = mine.fold((0usize, None::<(usize, f32)>), |(n, o), (k, p)| (n + 1, if o.is_none_or(|(_, a)| p.age > a) { Some((k, p.age)) } else { o }));
            if n >= most {
                if let Some((k, _)) = oldest {
                    self.items.swap_remove(k);
                }
            }
        }
        if self.items.len() >= MAX_PARTICLES {
            return;
        }
        let d = self.defs[i].clone();
        let dir = dir.normalize_or(Vec3::Y);
        let out = self.spread(dir, d.cone_deg.to_radians());
        let speed = self.between(d.speed);
        let life = self.between(d.life).max(0.05);
        let scale = 1.0 + d.size_jitter * (self.roll() * 2.0 - 1.0);
        let spin = self.roll() * std::f32::consts::TAU;
        // Cloth rolls slowly; a leaf or chip spins.
        let spin_rate = (self.roll() * 2.0 - 1.0) * if d.cloth { 0.35 } else { 6.0 };
        let seed = (self.roll() * 16_777_216.0) as u32;
        self.items.push(Particle {
            pos: at,
            vel: out * speed,
            age: 0.0,
            life,
            scale,
            spin,
            spin_rate,
            def: i as u16,
            mat: if d.material { mat } else { 0 },
            color,
            rest: false,
            seed,
        });
    }

    /// Move everything on by `dt`: gravity, drag, the wind, a leaf's swing,
    /// landing where the def settles. The dead go.
    pub fn step(&mut self, dt: f32, store: &Store) {
        let (wind, lure) = (self.wind, self.lure);
        let defs = &self.defs;
        let clinks = &mut self.clinks;
        self.items.retain_mut(|p| {
            p.age += dt;
            if p.age >= p.life {
                return false;
            }
            if p.rest {
                return true;
            }
            let d = &defs[p.def as usize];
            p.vel += store.gravity.drop(p.pos, d.gravity) * dt;
            // Drag pulls the particle toward moving with the air: in still
            // air it slows to a stop, in wind it drifts downwind.
            let air = wind * d.wind + lure * d.lure;
            let k = (d.drag * dt).min(1.0);
            p.vel += (air - p.vel) * Vec3::new(k, if d.gravity.abs() > 0.0 { k * 0.5 } else { k }, k);
            let mut v = p.vel;
            if d.flutter > 0.0 {
                // The swing of a falling leaf: side to side across its fall,
                // a different rhythm for each.
                let ph = p.age * (1.6 + (p.seed & 255) as f32 / 255.0) + (p.seed >> 8) as f32 * 0.001;
                v += Vec3::new(ph.sin(), 0.0, (ph * 0.7).cos()) * d.flutter;
            }
            p.spin += p.spin_rate * dt;
            let next = p.pos + v * dt;
            if d.settle && v.y < 0.0 {
                let vx = [(next.x * 4.0).floor() as i32, (next.y * 4.0).floor() as i32, (next.z * 4.0).floor() as i32];
                if let Some(m) = store.get(vx[0], vx[1], vx[2]) {
                    if m != AIR && !crate::world::matlib::has(m, crate::world::matlib::flag::WATER) && !crate::world::matlib::has(m, crate::world::matlib::flag::FOLIAGE) {
                        // Something that bounces strikes and comes up again,
                        // slower each time, until it is too slow to.
                        if d.bounce > 0.0 && -v.y > BOUNCE_V {
                            if clinks.len() < CLINKS {
                                clinks.push((p.pos, -v.y));
                            }
                            p.pos.y = (vx[1] + 1) as f32 / 4.0 + 0.01;
                            p.vel = Vec3::new(p.vel.x * 0.6, -p.vel.y * d.bounce, p.vel.z * 0.6);
                            p.spin_rate *= -0.7;
                            return true;
                        }
                        p.pos = Vec3::new(next.x, (vx[1] + 1) as f32 / 4.0 + 0.01, next.z);
                        p.vel = Vec3::ZERO;
                        p.rest = true;
                        return true;
                    }
                }
            }
            p.pos = next;
            true
        });
    }

    /// What the renderer draws: the solid particles first, then the soft ones
    /// far to near, so they blend in order. Returns how many are solid.
    pub fn pack(&self, eye: Vec3, step: f32, out: &mut Vec<Drawn>) -> u32 {
        out.clear();
        if !self.on {
            return 0;
        }
        let mut soft: Vec<(f32, Drawn)> = Vec::new();
        let ahead = self.alpha * step;
        for p in &self.items {
            let d = &self.defs[p.def as usize];
            let t = p.age / p.life;
            let pos = if p.rest { p.pos } else { p.pos + p.vel * ahead };
            let size = (d.size[0] + (d.size[1] - d.size[0]) * t) * p.scale;
            // Puffs and streaks thin out over their whole life; solid bits
            // stay solid and shrink away at the end instead.
            let (a, size) = match d.shape {
                Shape::Puff => (d.alpha * (1.0 - t) * (1.0 - t) * (t * 12.0).min(1.0), size),
                Shape::Streak => (d.alpha * (1.0 - t), size),
                Shape::Chip | Shape::Leaf => (d.alpha, size * (1.0 - ((t - 0.8) / 0.2).clamp(0.0, 1.0))),
            };
            let dist = pos.distance(eye);
            let a = a * ((dist - d.near_fade * 0.25) / (d.near_fade * 0.75).max(1e-3)).clamp(0.0, 1.0);
            if a <= 0.004 || size <= 0.001 {
                continue;
            }
            let glow = d.glow.max(0.0);
            let rgb = p.color.unwrap_or(d.color).map(srgb_to_linear);
            let k = if glow > 0.0 { glow } else { 1.0 };
            let g = Drawn {
                pos: [pos.x, pos.y, pos.z, size],
                vel: [p.vel.x, p.vel.y, p.vel.z, p.spin],
                color: [rgb[0] * k, rgb[1] * k, rgb[2] * k, a],
                // 4: a leaf drawn as cloth (particles.wgsl P_SHEET).
                info: [if d.cloth && d.shape == Shape::Leaf { 4 } else { d.shape.code() }, p.mat as u32, p.seed, (glow > 0.0) as u32],
            };
            if d.shape.solid() {
                out.push(g);
            } else {
                soft.push((dist, g));
            }
        }
        let solid = out.len() as u32;
        soft.sort_by(|a, b| b.0.total_cmp(&a.0));
        out.extend(soft.into_iter().map(|x| x.1));
        out.truncate(MAX_PARTICLES);
        solid.min(out.len() as u32)
    }
}

impl lur_scene::particles::ParticleSource for Fx {
    fn fill(&self, eye: Vec3, out: &mut lur_scene::particles::ParticleList) {
        out.solid = self.pack(eye, crate::world::clock::STEP, &mut out.items);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn def(name: &str, shape: Shape) -> FxDef {
        serde_json::from_value(serde_json::json!({
            "name": name, "shape": shape_name(shape), "count": [4, 4], "speed": [1.0, 1.0],
            "life": [1.0, 1.0], "size": [0.1, 0.1], "settle": true
        }))
        .unwrap()
    }

    /// Four empty chunks of air, 16 m across, 8 m up.
    fn open() -> Store {
        let mut s = Store::default();
        for cx in 0..2 {
            for cz in 0..2 {
                s.chunks.insert((cx, 0, cz), crate::world::store::Voxels::Uniform(AIR));
            }
        }
        s
    }

    fn shape_name(s: Shape) -> &'static str {
        match s {
            Shape::Puff => "puff",
            Shape::Chip => "chip",
            Shape::Streak => "streak",
            Shape::Leaf => "leaf",
        }
    }

    #[test]
    fn a_burst_lives_its_life_and_goes() {
        let store = open();
        let mut fx = Fx::with_defs(vec![def("grit", Shape::Chip)]);
        fx.burst("grit", Vec3::new(8.0, 8.0, 8.0), Vec3::Y, 0, 1.0);
        assert_eq!(fx.len(), 4);
        fx.burst("nothing by that name", Vec3::ZERO, Vec3::Y, 0, 1.0);
        assert_eq!(fx.len(), 4);
        for _ in 0..30 {
            fx.step(1.0 / 60.0, &store);
        }
        assert_eq!(fx.len(), 4, "gone before its life was out");
        for _ in 0..40 {
            fx.step(1.0 / 60.0, &store);
        }
        assert_eq!(fx.len(), 0, "outlived its life");
    }

    #[test]
    fn solid_bits_pack_before_soft_ones_and_soft_ones_far_to_near() {
        let store = open();
        let mut fx = Fx::with_defs(vec![def("grit", Shape::Chip), def("dust", Shape::Puff)]);
        fx.burst("dust", Vec3::new(10.0, 8.0, 8.0), Vec3::Y, 0, 1.0);
        fx.burst("grit", Vec3::new(10.0, 8.0, 8.0), Vec3::Y, 0, 1.0);
        fx.burst("dust", Vec3::new(30.0, 8.0, 8.0), Vec3::Y, 0, 1.0);
        fx.step(0.1, &store);
        let mut out = Vec::new();
        let solid = fx.pack(Vec3::new(0.0, 8.0, 8.0), 1.0 / 60.0, &mut out);
        assert_eq!(solid, 4);
        assert_eq!(out.len(), 12);
        assert!(out[..4].iter().all(|g| g.info[0] == 1));
        let far: Vec<f32> = out[4..].iter().map(|g| g.pos[0]).collect();
        assert!(far.windows(2).all(|w| w[0] >= w[1]), "soft particles not far to near: {far:?}");
    }

    #[test]
    fn a_settling_bit_comes_to_rest_on_the_ground() {
        let mut store = open();
        for x in 0..64 {
            for z in 0..64 {
                assert!(store.set(x, 3, z, crate::world::material::STONE));
            }
        }
        let mut fx = Fx::with_defs(vec![def("grit", Shape::Chip)]);
        fx.burst("grit", Vec3::new(8.0, 2.0, 8.0), Vec3::Y, 0, 1.0);
        for _ in 0..50 {
            fx.step(1.0 / 60.0, &store);
        }
        assert!(
            fx.items.iter().all(|p| p.rest && (p.pos.y - 1.01).abs() < 1e-3),
            "{:?}",
            fx.items.iter().map(|p| p.pos).collect::<Vec<_>>()
        );
    }

    /// Casings: a kind with `most` never has more than that alive, the
    /// oldest making way, and one with `bounce` comes up off the floor,
    /// ringing (`take_clinks`), before it lies still.
    #[test]
    fn a_capped_kind_keeps_to_its_cap_and_a_bouncer_bounces() {
        let mut casing: FxDef = serde_json::from_value(serde_json::json!({
            "name": "casing", "shape": "chip", "count": [1, 1], "speed": [0.0, 0.0],
            "life": [5.0, 5.0], "size": [0.02, 0.02], "settle": true, "bounce": 0.4, "most": 6, "gravity": 9.8
        }))
        .unwrap();
        let mut fx = Fx::with_defs(vec![casing.clone()]);
        let mut s = open();
        for x in 0..64 {
            for z in 0..64 {
                for y in 0..4 {
                    s.set(x, y, z, crate::world::material::STONE);
                }
            }
        }
        for _ in 0..40 {
            fx.burst("casing", Vec3::new(4.0, 3.0, 4.0), Vec3::Y, 0, 1.0);
            assert!(fx.count_of("casing") <= 6, "{} casings alive", fx.count_of("casing"));
        }
        assert_eq!(fx.count_of("casing"), 6);
        let mut clinks = 0;
        let mut top_after = 0.0f32;
        for k in 0..180 {
            fx.step(1.0 / 60.0, &s);
            let c = fx.take_clinks();
            clinks += c.len();
            if clinks > 0 && k > 0 {
                top_after = top_after.max(fx.items.iter().map(|p| p.pos.y).fold(0.0, f32::max));
            }
        }
        assert!(clinks >= 6, "only {clinks} strikes rang");
        assert!(top_after > 1.02, "nothing came up off the floor");
        assert!(fx.items.iter().all(|p| p.rest), "a casing is still bouncing after three seconds");
        // Without a bounce it lies where it lands, silent.
        casing.bounce = 0.0;
        let mut fx = Fx::with_defs(vec![casing]);
        fx.burst("casing", Vec3::new(4.0, 3.0, 4.0), Vec3::Y, 0, 1.0);
        for _ in 0..120 {
            fx.step(1.0 / 60.0, &s);
        }
        assert!(fx.take_clinks().is_empty());
    }
}
