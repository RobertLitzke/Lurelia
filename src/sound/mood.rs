//! What the music makes of the game: the one place that turns what is going
//! on into the score's few numbers (`lur_audio::score::Mood`).
//!
//! Out in a world the place says most of it. The habitat picks the
//! instrument and the key, the hour and the weather how bright it is, and
//! what you are riding and how fast how much there is of it. In a match the
//! gunfire near you is the energy and your health the tension; in a race it
//! is your speed, and the last lap; among zombies, how many are after you.
//!
//! It is read ten times a second and every number eases to where it is
//! going, so stepping over a biome's edge or letting go of a pedal for a
//! moment does not take a part away.

use super::bed::Why;
use super::{Heard, Kind, Noise};
use crate::game::Game;
use crate::ride::Mode;
use crate::util::name_key;
use crate::world::clock;
use glam::Vec3;
use lur_audio::score::{Lead, Mood, Scene};

/// Seconds between readings.
const EVERY: f32 = 0.1;
/// Gunfire further than this is somebody else's fight.
const FIGHT_M: f32 = 45.0;
/// Seconds the heat of a fight takes to die down by two thirds.
const COOL_S: f32 = 7.0;
/// How far off a hunt is something you are in the middle of.
const HUNT_M: f32 = 50.0;

/// What a kind of country gives the music: who has the tune, how much
/// brighter than elsewhere, how much livelier, and how often a piece there is
/// a long build (`lur_audio::score::swell`): the barer and wider, the more.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Country {
    lead: Lead,
    bright: f32,
    energy: f32,
    wide: f32,
}

fn country(habitat: &str) -> Country {
    let c = |lead, bright, energy, wide| Country { lead, bright, energy, wide };
    match habitat {
        "settlement" => c(Lead::Guitar, 0.08, 0.14, 0.05),
        "garden" | "parkland" | "field_crop" | "pasture" => c(Lead::Piano, 0.08, 0.06, 0.1),
        "meadow" | "wet_meadow" | "riparian" => c(Lead::Piano, 0.05, 0.04, 0.2),
        "broadleaf_forest" | "open_pine" => c(Lead::Piano, 0.0, 0.0, 0.2),
        "conifer_forest" => c(Lead::Piano, -0.1, 0.0, 0.35),
        "dry_grassland" | "dry_woodland" | "desert_scrub" => c(Lead::Guitar, 0.0, 0.04, 0.3),
        "dunes" | "salt_flat" | "bare_rock" => c(Lead::Guitar, -0.08, 0.0, 0.5),
        "tropical_forest" | "cloud_forest" | "mangrove" | "hammock" => c(Lead::Kalimba, 0.05, 0.1, 0.1),
        "marsh" | "salt_marsh" | "swamp_forest" | "mudflat" => c(Lead::Flute, -0.12, -0.02, 0.4),
        "bog" | "heath_moor" => c(Lead::Flute, -0.12, -0.02, 0.7),
        "volcanic_barren" => c(Lead::Flute, -0.25, 0.0, 0.6),
        "alpine_fell" => c(Lead::Glass, 0.0, -0.02, 0.75),
        "beach" => c(Lead::Kalimba, 0.08, 0.04, 0.2),
        "rocky_shore" => c(Lead::Kalimba, 0.08, 0.04, 0.5),
        "coral_reef" | "kelp_forest" | "seagrass" | "sea_floor" | "shallow_water_bed" => c(Lead::Glass, 0.0, 0.0, 0.35),
        _ => c(Lead::Piano, 0.0, 0.0, 0.2),
    }
}

/// How bright a sky is: the sun's height in degrees, then what the weather
/// takes off it.
fn light(sun: f32, sky: &crate::world::weather::Sky) -> f32 {
    let day = ((sun + 7.0) / 22.0).clamp(0.0, 1.0);
    0.28 + 0.44 * day - 0.18 * sky.rain - 0.1 * sky.overcast.min(1.0) - 0.12 * sky.mist.min(1.0) - 0.12 * sky.lightning
}

#[derive(Default)]
pub struct Feel {
    pub mood: Mood,
    since: f32,
    /// How hot the fight round the player is, 0 to 1.
    heat: f32,
    begun: bool,
}

impl Feel {
    /// Take in what was posted this frame.
    pub fn hear(&mut self, noises: &[Noise], eye: Vec3) {
        for n in noises {
            let k = match n.kind {
                Kind::Burst(_) => 0.09,
                Kind::Hurt(share) => 0.15 + 0.4 * share,
                Kind::Kill => 0.15,
                Kind::Whizz { .. } => 0.05,
                Kind::Shot(_) => 0.03,
                Kind::Beam(_) => 0.006,
                _ => continue,
            };
            let near = n.at.map_or(1.0, |at| (1.0 - at.distance(eye) / FIGHT_M).max(0.0));
            // Each adds less the hotter it already is.
            self.heat += k * near * (1.0 - self.heat);
        }
    }

    pub fn read(&mut self, g: &Game, why: &Why, heard: &Heard, dt: f32) {
        self.since += dt;
        if self.since < EVERY && self.begun {
            return;
        }
        let dt = std::mem::take(&mut self.since).min(1.0);
        self.heat *= (-dt / COOL_S).exp();
        let to = self.look(g, why, heard);
        if !self.begun || to.scene != self.mood.scene {
            self.begun = true;
            self.mood = to;
            return;
        }
        // Up quickly and down slowly: a lull is not the end of it.
        let ease = |v: f32, to: f32, up: f32, down: f32| v + (to - v) * (1.0 - (-dt / if to > v { up } else { down }).exp());
        let m = self.mood;
        self.mood = Mood {
            energy: ease(m.energy, to.energy, 1.0, 5.0),
            tension: ease(m.tension, to.tension, 0.6, 4.0),
            bright: ease(m.bright, to.bright, 6.0, 6.0),
            strange: ease(m.strange, to.strange, 4.0, 4.0),
            hollow: ease(m.hollow, to.hollow, 2.0, 2.0),
            ..to
        };
    }

    fn look(&self, g: &Game, why: &Why, heard: &Heard) -> Mood {
        let (eye, _) = g.listener();
        let sky = g.sky();
        let here = g.generator().world_at(eye.x, eye.z);
        let mut mood = Mood {
            scene: Scene::Explore,
            under: heard.under,
            hollow: (why.walled * (1.0 - why.open) * 1.5).clamp(0.0, 1.0),
            place: 1,
            ..Mood::default()
        };
        let mut land = country("");
        if let Some((w, at)) = &here {
            mood.place = name_key(&w.def.name);
            let (x, z) = (eye.x - at.x, eye.z - at.y);
            let f = &w.f;
            if x >= 0.0 && z >= 0.0 && x < f.size && z < f.size {
                let i = f.idx(x, z);
                mood.strange = f.strange.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
                if let Some(h) = w.lib.biomes.get(f.biome[i] as usize).and_then(|b| b.habitat.as_deref()) {
                    land = country(h);
                    mood.ground = name_key(h);
                }
            }
        }
        let white = sky.snow > 0.3 || g.year.lying() > 0.15;
        mood.lead = if white { Lead::Glass } else { land.lead };
        mood.wide = land.wide + if white { 0.25 } else { 0.0 } + if g.ride.mode == Mode::Wing { 0.15 } else { 0.0 };
        mood.bright = (light(clock::sun_elevation(g.hour), &sky) + land.bright - 0.4 * mood.hollow).clamp(0.0, 1.0);

        let act = g.activity.as_deref();
        if let Some(sh) = act.and_then(|a| a.shooter()) {
            self.fight(sh, eye, &mut mood);
        } else if let Some(p) = act.and_then(|a| a.race()).map(|r| r.pulse()) {
            race(&p, &mut mood);
        } else {
            explore(g, eye, land, heard, &mut mood);
        }
        mood
    }

    fn fight(&self, sh: &crate::shooter::Shooter, eye: Vec3, m: &mut Mood) {
        let hurt = 1.0 - (sh.me.health / sh.me.full_health.max(1.0)).clamp(0.0, 1.0);
        if sh.zombie_round().is_some() {
            if let Some(won) = sh.zombies_made() {
                m.scene = Scene::Over { won };
                return;
            }
            let near = |k: usize| (1.0 - sh.bots[k].body.pos.distance(eye) / 60.0).max(0.0);
            let after: f32 = (0..sh.bots.len()).filter(|&k| sh.zombie_chasing(k) == Some(true)).map(near).sum();
            m.scene = Scene::Dread;
            m.energy = (0.1 + 0.16 * after + 0.35 * self.heat).clamp(0.0, 1.0);
            m.tension = (0.25 + 0.12 * after + 0.5 * hurt).clamp(0.0, 1.0);
            return;
        }
        if let Some(won) = sh.ended() {
            m.scene = Scene::Over { won };
            return;
        }
        // The last half minute of a match with a clock.
        let late = sh.time_left().map_or(0.0, |t| (1.0 - t / 30.0).clamp(0.0, 1.0));
        m.scene = Scene::Fight;
        m.energy = if sh.alive() { (0.42 + 0.5 * self.heat + 0.12 * late).clamp(0.0, 1.0) } else { 0.35 };
        m.tension = (0.8 * hurt + 0.3 * late).clamp(0.0, 1.0);
    }

    /// The readout's line (F9, and a bake's).
    pub fn line(&self, on: bool) -> String {
        if !on {
            return "MUSIC OFF".into();
        }
        let m = &self.mood;
        format!(
            "MUSIC {} ON {}  ENERGY {:.2}  TENSION {:.2}  BRIGHT {:.2}  STRANGE {:.2}  HOLLOW {:.2}  WIDE {:.2}",
            m.scene.name().to_uppercase(),
            m.lead.name().to_uppercase(),
            m.energy,
            m.tension,
            m.bright,
            m.strange,
            m.hollow,
            m.wide
        )
    }
}

fn race(p: &crate::race::Pulse, m: &mut Mood) {
    if p.home {
        m.scene = Scene::Over {
            won: p.place <= 3.min(p.field.div_ceil(2)),
        };
        return;
    }
    m.scene = Scene::Race;
    m.energy = if p.begun { 0.58 + 0.27 * p.pace + if p.last_lap { 0.15 } else { 0.0 } } else { 0.3 };
    m.tension = if p.last_lap { 0.4 } else { 0.1 };
    m.lift = if p.last_lap { 2 } else { 0 };
}

fn explore(g: &Game, eye: Vec3, land: Country, heard: &Heard, m: &mut Mood) {
    let v = g.ride.speed(&g.player);
    let at = |full: f32| (v / full).clamp(0.0, 1.0);
    let (energy, tension) = match g.ride.mode {
        _ if g.player.fly => (0.12, 0.0),
        Mode::Foot => (0.08 + 0.08 * at(8.0), 0.0),
        Mode::Climb => (0.18, 0.25),
        Mode::Swing => (0.4, 0.1),
        Mode::Kayak => (0.16 + 0.4 * heard.flow * at(4.0), 0.25 * heard.flow),
        Mode::Bike => (0.18 + 0.42 * at(18.0), 0.0),
        Mode::Drive => (0.2 + 0.4 * at(28.0), 0.0),
        Mode::Wing => (0.3 + 0.3 * at(35.0), 0.0),
    };
    m.energy = (energy + land.energy).clamp(0.0, 0.75);
    m.tension = (tension + 0.4 * g.sky().lightning + 0.25 * m.hollow).clamp(0.0, 1.0);
    // High up in the open things look brighter.
    if g.ride.mode == Mode::Wing {
        m.bright = (m.bright + 0.12).min(1.0);
    }
    // Something close by is running something else down.
    let chase = g
        .ents
        .world
        .query::<(&crate::creatures::walk::Critter, &crate::creatures::Look)>()
        .iter()
        .any(|(c, l)| c.mood == crate::creatures::walk::Mood::Chase && l.pos.distance(eye) < HUNT_M);
    if chase {
        m.energy = (m.energy + 0.25).min(0.75);
        m.tension = (m.tension + 0.45).min(1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::weather::Sky;

    #[test]
    fn a_fight_heats_up_and_dies_down() {
        let mut f = Feel::default();
        let far = Noise::at(Kind::Burst(4.0), Vec3::new(80.0, 0.0, 0.0), 1.0);
        f.hear(&[far; 20], Vec3::ZERO);
        assert_eq!(f.heat, 0.0);
        for _ in 0..40 {
            f.hear(&[Noise::at(Kind::Burst(4.0), Vec3::new(8.0, 0.0, 0.0), 1.0)], Vec3::ZERO);
        }
        assert!(f.heat > 0.8 && f.heat <= 1.0, "{}", f.heat);
    }

    #[test]
    fn day_is_brighter_than_night_and_rain_dulls_it() {
        let clear = Sky::default();
        let rain = Sky { rain: 1.0, overcast: 1.0, ..clear };
        assert!(light(50.0, &clear) > light(2.0, &clear) && light(2.0, &clear) > light(-20.0, &clear));
        assert!(light(50.0, &rain) < light(50.0, &clear) - 0.2);
    }

    /// A habitat this file has not heard of still plays, but every one in
    /// the library ought to be here by name.
    #[test]
    fn every_habitat_has_its_instrument() {
        let src = include_str!("mood.rs");
        for e in std::fs::read_dir("library/habitats").unwrap().flatten() {
            let name = e.path().file_stem().unwrap().to_string_lossy().into_owned();
            assert!((0.05..=0.75).contains(&country(&name).wide), "{name}");
            if name != "none" {
                assert!(src.contains(&format!("\"{name}\"")), "no music for {name}");
            }
        }
    }

    #[test]
    fn the_last_lap_lifts_a_race() {
        let p = crate::race::Pulse {
            begun: true,
            home: false,
            last_lap: false,
            place: 2,
            field: 8,
            pace: 0.9,
        };
        let of = |p: &crate::race::Pulse| {
            let mut m = Mood::default();
            race(p, &mut m);
            m
        };
        let (mid, last, grid) = (of(&p), of(&crate::race::Pulse { last_lap: true, ..p }), of(&crate::race::Pulse { begun: false, ..p }));
        assert!(last.energy > mid.energy && last.lift == 2 && mid.lift == 0 && grid.energy < 0.4);
        assert_eq!(of(&crate::race::Pulse { home: true, ..p }).scene, Scene::Over { won: true });
        assert_eq!(of(&crate::race::Pulse { home: true, place: 7, ..p }).scene, Scene::Over { won: false });
    }
}
