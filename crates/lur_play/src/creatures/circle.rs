//! Circlers (the `Circle` mover: circle, flutter): gulls round the coast,
//! moths round a lamp. Each goes round a fixed centre; seabirds that `float`
//! now and then glide down to sit on the sea, drift, and fly back up, and
//! the ones that `plunge` (gannets) fold their wings and drop into it.
//!
//! Flutterers with a `settle` block (butterflies) now and then come down to
//! a flower, a leaf, the ground or the wet mud at the water's edge (`spot`),
//! rest there with their wings shut, and flutter up again when it is time or
//! when something comes too close. Ones that `sleeps` rest through the hours
//! they don't keep. A group (sulphurs) picks its puddle from the centre it
//! shares, so the members gather on the same patch.
//!
//! A display (creatures/display: a crow's tumble, an owl on a post) takes a
//! circler off its circle for a while: it carries a `Show` and is put where
//! the display says, and when it ends it flies back up to its circle.

use crate::world::material::Mat;
use super::affordance::Affordance;
use super::plants::Flora;
use super::terrain::Terrain;
use super::{Creature, Look};
use crate::library::{SettleDef, SettleOn};
use crate::world::noise::{hash32, Rng};
use glam::Vec3;
use std::f32::consts::{PI, TAU};

pub struct Gull {
    pub centre: Vec3,
    pub radius: f32,
    pub angle: f32,
    pub speed: f32,
    /// Seabirds that float: what it is doing off the circle.
    rest: GullRest,
    /// Seconds until it next thinks of coming down.
    next: f32,
    /// In a display last step.
    shown: bool,
    /// A settling flutterer: where it rests (or is coming down to) and the
    /// way it faces there.
    spot: Vec3,
    spot_yaw: f32,
    /// The carcass it is at, or coming down to (`scavenges`), and seconds
    /// until it next looks for one.
    meal: Option<hecs::Entity>,
    look: f32,
    /// Places looked for so far, so each look draws afresh.
    looks: u32,
    /// Put in a room under the land (a cave): its circle was fitted to the
    /// hollow when it was placed (spawn.rs `put_circle`), so it keeps that
    /// circle's height rather than the land's overhead, never comes down to
    /// settle, and takes no part in displays, which steer by the land.
    pub roofed: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum GullRest {
    Circling,
    /// Gliding from `from` down to the sea at `to`.
    Down {
        from: Vec3,
        to: Vec3,
        t: f32,
        dur: f32,
    },
    /// Sitting on the water for `left` seconds, drifting.
    Float {
        left: f32,
    },
    /// Back up to the circle.
    Up {
        from: Vec3,
        t: f32,
    },
    /// Wings folded, falling from `from` into the sea after fish, `t`
    /// seconds into the fall.
    Plunge {
        from: Vec3,
        t: f32,
    },
    /// Under the water after fish, `depth` metres at the bottom of the dive.
    Under {
        t: f32,
        dur: f32,
        depth: f32,
    },
    /// A settling flutterer fluttering down from `from` to its `spot`.
    Settle {
        from: Vec3,
        t: f32,
        dur: f32,
    },
    /// At rest on its `spot`, wings shut, for `left` seconds more.
    Rest {
        left: f32,
    },
}

impl Gull {
    /// Down beside a carcass, eating.
    pub fn eating(&self) -> bool {
        self.meal.is_some() && self.resting()
    }

    /// On the water rather than in the air.
    pub fn sitting(&self) -> bool {
        matches!(self.rest, GullRest::Float { .. })
    }

    pub fn new(centre: Vec3, radius: f32, angle: f32, speed: f32) -> Self {
        Gull {
            centre,
            radius,
            angle,
            speed,
            rest: GullRest::Circling,
            next: 20.0 + (angle * 37.0).rem_euclid(40.0),
            shown: false,
            spot: Vec3::ZERO,
            spot_yaw: 0.0,
            meal: None,
            look: 3.0 + (angle * 53.0).rem_euclid(5.0),
            looks: 0,
            roofed: false,
        }
    }

    /// A settling flutterer at rest on its spot.
    pub fn resting(&self) -> bool {
        matches!(self.rest, GullRest::Rest { .. })
    }

    /// Seconds before a new settler first thinks of coming down: anywhere
    /// in its first flight, so a few are down soon after they turn up.
    pub fn first_settle(&mut self, st: &SettleDef) {
        self.next = st.fly[1].max(0.5) * (self.angle * 0.37 + self.centre.x * 0.13).rem_euclid(1.0);
    }

    /// On the water, under it or plunging into it: wings folded each way.
    pub fn floating(&self) -> bool {
        matches!(self.rest, GullRest::Float { .. } | GullRest::Under { .. } | GullRest::Plunge { .. })
    }

    /// Going round its circle, free for a display (not still in one, or
    /// just out of one and not yet back up).
    pub fn circling(&self) -> bool {
        matches!(self.rest, GullRest::Circling) && !self.shown && !self.roofed
    }

    pub fn landing(&self) -> bool {
        matches!(self.rest, GullRest::Down { t, .. } | GullRest::Settle { t, .. } if t > 0.7)
    }
}

/// How far round itself a scavenger sees a carcass, metres.
const SCAVENGE_M: f32 = 120.0;
/// Over this height a circler holds its own level; under it the circle rides
/// over the ground (see `update`).
const LOW_FLY: f32 = 8.0;
/// How fast a low flyer climbs and comes down, metres a second.
const CLIMB: f32 = 8.0;
const SINK: f32 = 2.5;
/// How fast a plunging bird gathers speed, metres a second a second: more
/// than falling, since it drives down with its last wingbeats.
const PLUNGE_G: f32 = 14.0;
/// How fast it keeps going forward as it drops, metres a second.
const PLUNGE_ON: f32 = 3.0;
/// Least water under a plunge, metres: it goes in at speed.
const PLUNGE_ROOM: f32 = 2.5;

/// Height of a plunging bird `t` seconds after it folded at `from_y`.
fn plunge_y(from_y: f32, t: f32) -> f32 {
    from_y - 0.5 * PLUNGE_G * t * t
}

/// Step every circler. Legacy gulls have no `Creature` and never float.
pub fn update(cx: &mut super::movers::StepCtx) {
    let (species, terrain, flora, hour, dt, threat) = (cx.species, cx.terrain, cx.flora, cx.hour, cx.dt, cx.threat);
    let shelter = cx.sky.sheltering();
    let (world, stats, cues) = (&mut *cx.world, &mut *cx.stats, &mut *cx.cues);
    let player = threat.pos;
    let sea = terrain.sea;
    let mut found = Vec::new();
    let mut pecks: Vec<(hecs::Entity, Vec3)> = Vec::new();
    for (gull, look, me, morph, show) in world.query_mut::<(&mut Gull, &mut Look, Option<&Creature>, Option<&crate::variety::Morph>, Option<&super::display::Show>)>() {
        look.begin_step();
        gull.angle += gull.speed * dt / gull.radius;
        // In a display: where it says. Afterwards, back up to the circle.
        // Only a display that puts it somewhere takes it over; one that
        // only sets its glow (fireflies flashing together) leaves it flying.
        let show = show.filter(|s| s.out.drive.placed().is_some());
        if let Some(s) = show {
            if let Some((pos, yaw)) = s.out.drive.placed() {
                look.pos = pos;
                look.yaw = yaw;
            }
            gull.rest = GullRest::Circling;
            gull.shown = true;
            continue;
        }
        if std::mem::take(&mut gull.shown) {
            gull.rest = GullRest::Up { from: look.pos, t: 0.0 };
        }
        let (s, c) = gull.angle.sin_cos();
        let on_circle = gull.centre + Vec3::new(c * gull.radius, (gull.angle * 0.7).sin() * 1.5, s * gull.radius);
        // Tangent direction, banking ignored.
        let t = Vec3::new(-s, 0.0, c) * gull.speed.signum();
        let circle_yaw = t.x.atan2(t.z) + std::f32::consts::PI;
        let sp = me.map(|c| &species[c.species]);
        let floats = sp.is_some_and(|s| s.beh.floats);
        let plunges = floats && sp.is_some_and(|s| s.beh.plunge);
        let wary = match sp {
            Some(s) => super::startle::sense(s, morph, None, threat, look.pos, 6.0),
            None => 8.0 * crate::variety::pace(morph).1,
        };
        let near = Vec3::new(look.pos.x - player.x, 0.0, look.pos.z - player.z).length() < wary;
        // Each gull's own clock for drift and bobbing.
        let h = gull.centre.x * 0.37 + gull.radius;
        // Butterflies that come down to rest, and whether it is the part of
        // the day one that `sleeps` spends resting.
        let settle = sp.and_then(|s| s.beh.settle.as_ref());
        let sleepy = settle.is_some_and(|st| st.sleeps) && sp.is_some_and(|s| crate::creatures::diel::drowsy_now(s.beh.period(), hour, shelter) > 0.4);
        // A draw from 0 to 1 of its own, fresh at each call.
        let r0 = hash32(gull.looks.wrapping_mul(0x9e37_79b9) ^ (h * 1000.0) as u32);
        let roll = |k: u32| crate::world::noise::unit(hash32(r0 ^ k.wrapping_mul(0x85eb_ca6b)));
        match gull.rest {
            GullRest::Circling => {
                let was = look.pos.y;
                look.pos = on_circle;
                // A low flyer (a skate over the grass, a moth, an owl
                // quartering a meadow) keeps its height over the ground under
                // it, not over the point it started from: otherwise a rise
                // walks up into the circle and the creature disappears into
                // the hill. Over water it keeps clear of the surface instead.
                // It reads the ground a few seconds ahead so it climbs before
                // a rise, and changes height at a bird's rate: set straight to
                // the ground's height, a cormorant leaving a cliff top dropped
                // the cliff in one step.
                let low = sp.map_or(0.0, |s| s.beh.fly_height);
                if (0.0..=LOW_FLY).contains(&low) && low > 0.0 && !gull.roofed {
                    let bob = (on_circle.y - gull.centre.y) * 0.4;
                    let step = t * gull.speed.abs();
                    look.pos.y = low_flight_y(was, look.pos, step, low, bob, on_circle.y, sea, |x, z| terrain.height(x, z), dt);
                }
                look.yaw = circle_yaw;
                gull.next -= dt;
                // A crow sees a carcass from the air and comes down beside it.
                gull.look -= dt;
                if gull.look <= 0.0 && !gull.roofed && !near && sp.is_some_and(|s| s.beh.scavenges) {
                    gull.look = 4.0 + roll(7) * 4.0;
                    gull.looks = gull.looks.wrapping_add(1);
                    if let Some((e, at)) = super::carcass::table(cx.near, terrain, look.pos, SCAVENGE_M, r0 >> 8, &mut found) {
                        gull.meal = Some(e);
                        gull.spot = at;
                        let d = look.pos - at;
                        gull.spot_yaw = d.x.atan2(d.z);
                        let dur = (d.length() / 6.0).clamp(1.5, 14.0);
                        gull.rest = GullRest::Settle { from: look.pos, t: 0.0, dur };
                        continue;
                    }
                }
                if let Some(st) = settle.filter(|_| (gull.next <= 0.0 || sleepy) && !gull.roofed) {
                    gull.looks = gull.looks.wrapping_add(1);
                    let group = sp.and_then(|s| s.beh.group.as_ref());
                    // Never somewhere the player would put it straight up again.
                    let clear = |p: Vec3| Vec3::new(p.x - player.x, 0.0, p.z - player.z).length() > wary + 0.5;
                    match find_spot(gull, st, group, flora, terrain, &clear).filter(|_| !near) {
                        Some((at, yaw)) => {
                            gull.spot = at;
                            gull.spot_yaw = yaw;
                            let dur = ((at - look.pos).length() / sp.map_or(1.5, |s| s.beh.walk_speed).max(0.5)).clamp(1.2, 8.0);
                            gull.rest = GullRest::Settle { from: look.pos, t: 0.0, dur };
                        }
                        None => {
                            if lur_base::knob::VG_SETTLE.is("2") {
                                eprintln!("VG_SETTLE: {} found nowhere near {:.1},{:.1},{:.1}", sp.map_or("?", |s| s.name.as_str()), gull.centre.x, gull.centre.y, gull.centre.z);
                            }
                            gull.next = 2.0 + roll(1) * 4.0
                        }
                    }
                } else if plunges && gull.next <= 0.0 {
                    // Straight down from where it is, if there is the water
                    // for it; otherwise look again in a few seconds.
                    let room = sea - terrain.bed(look.pos.x, look.pos.z);
                    if terrain.deep(look.pos.x, look.pos.z) && room > PLUNGE_ROOM && !near {
                        gull.rest = GullRest::Plunge { from: look.pos, t: 0.0 };
                    } else {
                        gull.next = 3.0 + (h * 13.0).rem_euclid(5.0);
                    }
                } else if floats && gull.next <= 0.0 {
                    // Come down a little way ahead, if that is open water.
                    let ahead = gull.angle + gull.speed.signum() * 0.6;
                    let to = gull.centre + Vec3::new(ahead.cos() * gull.radius, 0.0, ahead.sin() * gull.radius);
                    if terrain.deep(to.x, to.z) && !near {
                        let to = Vec3::new(to.x, sea - 0.26, to.z);
                        let dur = ((to - on_circle).length() / 5.0).clamp(2.0, 6.0);
                        gull.rest = GullRest::Down { from: on_circle, to, t: 0.0, dur };
                    } else {
                        gull.next = 5.0 + (h * 13.0).rem_euclid(10.0);
                    }
                }
            }
            GullRest::Down { from, to, t, dur } => {
                let t = (t + dt / dur).min(1.0);
                let e = t * t * (3.0 - 2.0 * t);
                look.pos = from.lerp(to, e) + Vec3::Y * (1.0 - t) * t * 2.0;
                let d = to - from;
                look.yaw = d.x.atan2(d.z) + std::f32::consts::PI;
                gull.rest = if t >= 1.0 {
                    GullRest::Float {
                        left: 15.0 + (h * 7.0).rem_euclid(30.0),
                    }
                } else {
                    GullRest::Down { from, to, t, dur }
                };
            }
            GullRest::Plunge { from, t } => {
                let t = t + dt;
                let fwd = Vec3::new(-look.yaw.sin(), 0.0, -look.yaw.cos());
                let y = plunge_y(from.y, t);
                look.pos = Vec3::new(from.x, y, from.z) + fwd * PLUNGE_ON * t;
                let surface = sea - 0.26;
                gull.rest = if y <= surface {
                    look.pos.y = surface;
                    super::swim::splash_at(cues, Vec3::new(look.pos.x, sea, look.pos.z), 0.6);
                    let room = sea - terrain.bed(look.pos.x, look.pos.z) - 0.6;
                    let max = sp.and_then(|s| s.beh.dive_depth).unwrap_or(3.0);
                    GullRest::Under {
                        t: 0.0,
                        dur: 3.0 + (h * 5.0).rem_euclid(3.0),
                        depth: max.min(room).max(0.5),
                    }
                } else {
                    GullRest::Plunge { from, t }
                };
            }
            GullRest::Float { left } => {
                let left = left - dt;
                // Drift slowly the way it faces, turning now and then, bobbing.
                look.yaw += (gull.angle * 0.9 + h).sin() * 0.25 * dt;
                let fwd = Vec3::new(-look.yaw.sin(), 0.0, -look.yaw.cos());
                let next = look.pos + fwd * 0.12 * dt;
                if terrain.deep(next.x, next.z) {
                    look.pos = next;
                }
                look.pos.y = sea - 0.26 + 0.03 * (gull.angle * 4.0 + h).sin();
                gull.rest = if left <= 0.0 || near { GullRest::Up { from: look.pos, t: 0.0 } } else { GullRest::Float { left } };
                // A diver goes under every few seconds while it sits, where
                // there is the water for it.
                if let (Some(max), GullRest::Float { .. }) = (sp.and_then(|s| s.beh.dive_depth), gull.rest) {
                    gull.next -= dt;
                    let room = sea - terrain.bed(look.pos.x, look.pos.z) - 0.6;
                    if gull.next <= 0.0 {
                        gull.next = 6.0 + (h * 17.0 + left).rem_euclid(8.0);
                        if room > 1.0 {
                            let dur = 12.0 + (h * 5.0 + left).rem_euclid(10.0);
                            gull.rest = GullRest::Under { t: 0.0, dur, depth: max.min(room) };
                        }
                    }
                }
            }
            GullRest::Under { t, dur, depth } => {
                // Down in a curve, weaving after fish, and up again further on.
                let t = (t + dt / dur).min(1.0);
                look.yaw += (gull.angle * 1.7 + h + t * 9.0).sin() * 0.7 * dt;
                let fwd = Vec3::new(-look.yaw.sin(), 0.0, -look.yaw.cos());
                let next = look.pos + fwd * 1.5 * dt;
                if terrain.deep(next.x, next.z) {
                    look.pos.x = next.x;
                    look.pos.z = next.z;
                } else {
                    look.yaw += std::f32::consts::PI * dt;
                }
                let dive = (t * std::f32::consts::PI).sin().sqrt();
                look.pos.y = (sea - 0.26 - depth * dive).max(terrain.bed(look.pos.x, look.pos.z) + 0.3);
                gull.rest = if t >= 1.0 {
                    GullRest::Float {
                        left: 6.0 + (h * 3.0).rem_euclid(14.0),
                    }
                } else {
                    GullRest::Under { t, dur, depth }
                };
            }
            GullRest::Settle { from, t, dur } => {
                // Down in a loose, wavering line, the last of it slow.
                let t = (t + dt / dur).min(1.0);
                let e = t * t * (3.0 - 2.0 * t);
                let d = gull.spot - from;
                let side = Vec3::new(d.z, 0.0, -d.x).normalize_or_zero();
                let waver = (t * PI).sin() * (0.25 * (t * 13.0 + h).sin() * side + Vec3::Y * 0.4);
                look.pos = from.lerp(gull.spot, e) + waver;
                if t < 0.8 && d.with_y(0.0).length() > 0.05 {
                    look.yaw = d.x.atan2(d.z) + PI;
                } else {
                    look.yaw = gull.spot_yaw;
                }
                gull.rest = if near {
                    GullRest::Up { from: look.pos, t: 0.0 }
                } else if t >= 1.0 {
                    // Dev hook: VG_SETTLE=1 says where each settler comes down.
                    static LOG: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
                    if *LOG.get_or_init(|| lur_base::knob::VG_SETTLE.is_set()) {
                        eprintln!("VG_SETTLE: {} down at {:.2},{:.2},{:.2}", sp.map_or("?", |s| s.name.as_str()), gull.spot.x, gull.spot.y, gull.spot.z);
                    }
                    let st = settle.map_or([6.0, 30.0], |s| s.rest);
                    GullRest::Rest {
                        left: st[0] + roll(3) * (st[1] - st[0]).max(0.0),
                    }
                } else {
                    GullRest::Settle { from, t, dur }
                };
            }
            GullRest::Rest { left } => {
                look.pos = gull.spot;
                look.yaw = gull.spot_yaw;
                // One that sleeps away the wrong hours stays down through them.
                let mut left = if sleepy { left } else { left - dt };
                if let Some(e) = gull.meal {
                    // At a carcass it stays while there is meat on it.
                    if super::carcass::has_meat(cx.near, e) {
                        pecks.push((e, look.pos));
                        left = left.max(1.0);
                    } else {
                        left = 0.0;
                    }
                }
                gull.rest = if near || left <= 0.0 {
                    if lur_base::knob::VG_SETTLE.is_set() {
                        eprintln!("VG_SETTLE: {} up from {:.2},{:.2},{:.2}{}", sp.map_or("?", |s| s.name.as_str()), gull.spot.x, gull.spot.y, gull.spot.z, if near { " (startled)" } else { "" });
                    }
                    GullRest::Up { from: look.pos, t: 0.0 }
                } else {
                    GullRest::Rest { left }
                };
            }
            GullRest::Up { from, t } => {
                gull.meal = None;
                let t = (t + dt / 3.0).min(1.0);
                let e = t * t;
                look.pos = from.lerp(on_circle, e);
                let d = on_circle - look.pos;
                look.yaw = if t > 0.8 { circle_yaw } else { d.x.atan2(d.z) + std::f32::consts::PI };
                if t >= 1.0 {
                    gull.rest = GullRest::Circling;
                    gull.next = match settle {
                        Some(st) => st.fly[0] + roll(2) * (st.fly[1] - st.fly[0]).max(0.0),
                        None if plunges => 12.0 + (h * 11.0).rem_euclid(20.0),
                        None => 30.0 + (h * 11.0).rem_euclid(60.0),
                    };
                } else {
                    gull.rest = GullRest::Up { from, t };
                }
            }
        }
        if look.prev_pos == Vec3::ZERO {
            look.begin_step();
        }
        stats.gull_steps += 1;
        stats.gull_floating += gull.floating() as u32;
    }
    super::carcass::pecks(world, cx.models, &pecks, dt, cx.now);
}

/// How far from its circle's centre a settler looks for somewhere to rest,
/// metres, and for a puddle, which is scarcer.
const SETTLE_REACH: f32 = 9.0;
const PUDDLE_REACH: f32 = 16.0;

/// Somewhere for a settling flutterer to come down and the way it faces
/// there, of `st.on` in a random order, near its circle; None if a dozen
/// looks find nothing. A group's members look for a puddle from the centre
/// they share, so they find the same patch, and each sits a little apart.
fn find_spot(g: &Gull, st: &SettleDef, group: Option<&crate::defs::group::Group>, flora: &Flora, t: &Terrain, good: &dyn Fn(Vec3) -> bool) -> Option<(Vec3, f32)> {
    let own = hash32(g.looks.wrapping_mul(0x2545_f491) ^ g.centre.x.to_bits() ^ g.radius.to_bits());
    let mut rng = Rng::new(own | 1);
    let face = rng.unit() * TAU;
    let mut kinds: Vec<SettleOn> = st.on.clone();
    // A random order, except that a puddler goes to its puddle first more
    // often than not.
    for i in (1..kinds.len()).rev() {
        kinds.swap(i, (rng.unit() * (i + 1) as f32) as usize % (i + 1));
    }
    if let Some(k) = kinds.iter().position(|k| *k == SettleOn::Puddle).filter(|_| rng.unit() < 0.6) {
        kinds.swap(0, k);
    }
    let c = g.centre;
    let ground_y = |x: f32, z: f32| t.height(x, z).unwrap_or(c.y);
    let shaded = |p: Vec3| in_shade(flora, t, p);
    for kind in kinds {
        match kind {
            SettleOn::Flower => {
                let lib = t.land.map(|l| l.lib());
                let open = |p: u16| flora.blooming.get(p as usize).copied().unwrap_or(true);
                let flowery = |p: &&super::plants::PlantRef| {
                    open(p.plant) && (p.affords.has(Affordance::Nectar) || lib.is_some_and(|l| l.plants.get(p.plant as usize).is_some_and(|d| d.flower.is_some())))
                };
                let plants: Vec<_> = flora.near(c.x, c.z, SETTLE_REACH, None).filter(flowery).filter(|p| p.height < 6.0).collect();
                for _ in 0..4 {
                    let Some(p) = (!plants.is_empty()).then(|| plants[(rng.unit() * plants.len() as f32) as usize % plants.len()]) else { break };
                    let a = rng.unit() * TAU;
                    let r = p.crown.min(1.0) * 0.5 * rng.unit();
                    let (x, z) = (p.pos.x + a.sin() * r, p.pos.z + a.cos() * r);
                    let top = p.pos.y + p.height.max(0.3) * (0.85 + 0.15 * rng.unit());
                    // A shrub drawn in voxels: on its top, not inside it.
                    let y = t.perch(x, z, top + 1.0).map_or(top, |v| v.max(top).min(top + 0.6));
                    let at = Vec3::new(x, y, z);
                    if (!st.shade || shaded(at)) && good(at) {
                        return Some((at, face));
                    }
                }
                // Meadow wildflowers.
                for _ in 0..6 {
                    let (x, z) = around(&mut rng, c, SETTLE_REACH);
                    let Some((gy, m)) = t.ground(x, z, ground_y(x, z) + 3.0) else { continue };
                    if crate::mesh::sprites::bloom_at(m, x, z) > 0.04 && !t.wet(x, z) {
                        let at = Vec3::new(x, t.drawn(x, z, gy + 0.5).unwrap_or(gy) + 0.3, z);
                        if (!st.shade || shaded(at)) && good(at) {
                            return Some((at, face));
                        }
                    }
                }
            }
            SettleOn::Leaf => {
                for _ in 0..6 {
                    let (x, z) = around(&mut rng, c, SETTLE_REACH);
                    let base = ground_y(x, z);
                    // In shade: the low leaves under the trees, not their crowns.
                    let from = base + if st.shade { 2.5 } else { 7.0 };
                    let Some((y, m)) = open_top(t, x, z, from, base + 0.3) else { continue };
                    let rise = y - base;
                    if crate::mesh::sprites::leafy(m) && (0.3..6.5).contains(&rise) && y > t.sea + 0.5 {
                        let at = Vec3::new(x, y + 0.3, z);
                        if (!st.shade || shaded(at)) && good(at) {
                            return Some((at, face));
                        }
                    }
                }
            }
            SettleOn::Ground => {
                for _ in 0..4 {
                    let (x, z) = around(&mut rng, c, SETTLE_REACH);
                    let base = ground_y(x, z);
                    let Some((y, m)) = t.ground(x, z, base + 2.0) else { continue };
                    if crate::mesh::sprites::leafy(m) || t.wet(x, z) || (y - base).abs() > 0.6 {
                        continue;
                    }
                    // On the tops of the blades where grass grows, not down
                    // in it out of sight.
                    let lift = if grassy(m) { 0.3 } else { 0.0 };
                    let at = Vec3::new(x, t.drawn(x, z, y + 0.5).unwrap_or(y) + lift, z);
                    if (!st.shade || shaded(at)) && good(at) {
                        return Some((at, face));
                    }
                }
            }
            SettleOn::Puddle => {
                // From the shared centre for a group, so they all find it.
                let mut prng = if group.is_some() { Rng::new(hash32(c.x.to_bits() ^ c.z.to_bits().rotate_left(13)) | 1) } else { Rng::new(rng.state ^ 0x51 | 1) };
                for _ in 0..16 {
                    let (x, z) = around(&mut prng, c, PUDDLE_REACH);
                    let Some(at) = puddle_at(t, x, z).or_else(|| up_the_beach(t, x, z)) else { continue };
                    // Each member a little apart from the patch's middle.
                    let spread = group.map_or(0.0, |gr| gr.spacing.max(0.1) * 1.5);
                    for _ in 0..3 {
                        let a = rng.unit() * TAU;
                        let r = spread * rng.unit().sqrt();
                        if let Some(p) = puddle_at(t, at.x + a.sin() * r, at.z + a.cos() * r).filter(|p| good(*p)) {
                            return Some((p, face));
                        }
                    }
                    if good(at) {
                        return Some((at, face));
                    }
                }
            }
        }
    }
    None
}

/// The highest surface under `from` at (x, z) with open air over it, down
/// to `floor`: the top of a crown or of a shrub under it, never a leaf
/// inside the bottom of a crown.
fn open_top(t: &Terrain, x: f32, z: f32, from: f32, floor: f32) -> Option<(f32, Mat)> {
    let mut from = from;
    for _ in 0..24 {
        let (y, m) = t.ground(x, z, from)?;
        if y < floor {
            return None;
        }
        if t.ground(x, z, y + 0.8).is_some_and(|g| g.0 <= y + 0.05) {
            return Some((y, m));
        }
        from = y - 0.26;
    }
    None
}

/// A point within `r` of `c`, flat.
fn around(rng: &mut Rng, c: Vec3, r: f32) -> (f32, f32) {
    let a = rng.unit() * TAU;
    let d = r * rng.unit().sqrt();
    (c.x + a.sin() * d, c.z + a.cos() * d)
}

/// Wet sand or mud at (x, z): bare sandy or muddy ground within a few
/// metres of a river or the sea and a little above the water, where
/// butterflies drink. The point to sit on.
fn puddle_at(t: &Terrain, x: f32, z: f32) -> Option<Vec3> {
    if t.shore_dist(x, z).is_none_or(|d| d > 3.5) {
        return None;
    }
    let base = t.height(x, z)?;
    let (y, m) = t.ground(x, z, base + 1.5)?;
    if crate::mesh::sprites::leafy(m) || (y - base).abs() > 0.5 || !muddy(m) {
        return None;
    }
    let water = t.inland_water(x, z).map_or(t.sea_at(x, z).max(t.water_edge(x, z, 0.0)), |w| w.0);
    let y = t.drawn(x, z, y + 0.5).unwrap_or(y);
    (y > water + 0.08 && y < water + 1.2).then_some(Vec3::new(x, y, z))
}

/// From a point in the sea or low on a beach, the first puddle spot up the
/// beach from it (against `Terrain::seaward`), within ten metres.
fn up_the_beach(t: &Terrain, x: f32, z: f32) -> Option<Vec3> {
    let down = t.seaward(x, z)?;
    (1..=20).find_map(|k| {
        let d = k as f32 * 0.5;
        let (px, pz) = (x - down.x * d, z - down.z * d);
        if t.height(px, pz)? < t.sea + 0.08 {
            return None;
        }
        puddle_at(t, px, pz)
    })
}

/// Sand, mud, silt or clay, by the material's name or the surface it
/// declares.
fn muddy(m: Mat) -> bool {
    use crate::world::surface::Surface;
    if matches!(crate::world::matlib::surface(m), Some(Surface::SandWet | Surface::SandSoft | Surface::Mud)) {
        return true;
    }
    crate::world::matlib::key(m).is_some_and(|n| ["sand", "mud", "silt", "clay", "shingle"].iter().any(|w| n.contains(w)))
}

/// Ground that grows grass tufts (its `sprites` rule is a grass).
fn grassy(m: Mat) -> bool {
    crate::world::matlib::sprites(m).is_some_and(|(r, _)| r.contains("grass") || r == "prairie" || r == "wildflower" || r == "forest floor")
}

/// Under a tree's crown or some other roof, out of the sun.
fn in_shade(flora: &Flora, t: &Terrain, p: Vec3) -> bool {
    flora.near(p.x, p.z, 12.0, None).any(|q| q.trunk > 0.0 && q.pos.y + q.height > p.y + 1.5 && (q.pos - p).with_y(0.0).length() < q.crown * 0.9) || t.roof(p).is_some()
}

/// The height a low flyer at `pos` flies at this step, from the height it
/// was at: `low` over the ground (or the sea), reading the ground up to five
/// seconds ahead along `step` (its velocity) so it climbs before a rise, and
/// moving at most `CLIMB` up or `SINK` down a second. Never under half a
/// metre over the ground beneath it.
#[allow(clippy::too_many_arguments)]
fn low_flight_y(was: f32, pos: Vec3, step: Vec3, low: f32, bob: f32, circle_y: f32, sea: f32, ground: impl Fn(f32, f32) -> Option<f32>, dt: f32) -> f32 {
    let over = |p: Vec3| match ground(p.x, p.z) {
        Some(g) if g > sea => g + low,
        _ => sea + low,
    };
    let ahead = (1..=5).map(|k| over(pos + step * k as f32)).fold(over(pos), f32::max);
    let want = if ground(pos.x, pos.z).is_some_and(|g| g > sea) { ahead + bob } else { ahead.max(circle_y) };
    let y = if want > was { (was + CLIMB * dt).min(want) } else { (was - SINK * dt).max(want) };
    y.max(over(pos) - low + 0.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 30 m cliff top at x < 0 over the sea (level 0). Flying off it at
    /// 10 m/s, a low flyer glides down, and flying in towards it, it has
    /// climbed clear before it gets there.
    #[test]
    fn a_low_flyer_glides_off_a_cliff_and_climbs_before_one() {
        let ground = |x: f32, _: f32| Some(if x < 0.0 { 30.0 } else { -5.0 });
        let dt = 1.0 / 60.0;
        let (low, sea) = (5.0, 0.0);
        let mut pos = Vec3::new(-20.0, 35.0, 0.0);
        let step = Vec3::new(10.0, 0.0, 0.0);
        let mut worst_drop = 0.0f32;
        for _ in 0..1200 {
            let was = pos.y;
            pos += step * dt;
            pos.y = low_flight_y(was, pos, step, low, 0.0, 0.0, sea, ground, dt);
            worst_drop = worst_drop.max(was - pos.y);
        }
        assert!(worst_drop <= SINK * dt + 1e-4, "dropped {worst_drop} m in one step");
        assert!((pos.y - (sea + low)).abs() < 0.01, "should end {low} m over the sea, is at {}", pos.y);

        let mut pos = Vec3::new(40.0, sea + low, 0.0);
        let step = -step;
        // Stop short of the edge: over the top the floor rule would lift it anyway.
        while pos.x > 0.3 {
            let was = pos.y;
            pos += step * dt;
            pos.y = low_flight_y(was, pos, step, low, 0.0, 0.0, sea, ground, dt);
        }
        assert!(pos.y >= 30.5, "reached the cliff edge at {} m, under its top", pos.y);
    }

    /// A gannet folding 25 m up hits the water in about two seconds, going
    /// faster all the way down.
    #[test]
    fn a_plunge_gathers_speed_and_reaches_the_sea_quickly() {
        let (top, sea) = (25.0, 0.0);
        let dt = 1.0 / 60.0;
        let (mut t, mut last_drop) = (0.0f32, 0.0f32);
        while plunge_y(top, t) > sea {
            let drop = plunge_y(top, t) - plunge_y(top, t + dt);
            assert!(drop >= last_drop, "slowed down at {t:.2} s");
            last_drop = drop;
            t += dt;
        }
        assert!((1.5..2.5).contains(&t), "took {t:.2} s to fall {top} m");
    }
}
