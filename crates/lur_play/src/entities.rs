//! Everything in the world that isn't terrain, stored in one hecs world:
//! creatures (creatures/) and pickups (items.rs). `Entities` owns the
//! hecs world and the per-world tables, and runs each step in order:
//! spawning, individual variation, walkers, herds, flocks, flitting birds,
//! swimmers, pickups, circlers, then bird wing animation.

use crate::creatures::movers::{step_through, StepCtx, MOVERS};
use crate::creatures::terrain::{voxel_ground, Terrain};
use crate::creatures::{birds, carry, census, herd, spawn, swim, walk};
use crate::models::{self, Instance, Model};
use crate::util::{FxHashMap as HashMap, FxHashSet as HashSet};
use crate::creatures::lands::Lands;
use crate::creatures::roster::{Role, Roster};
use crate::world::fields::World as Land;
use crate::world::gen::Generator;
use crate::world::noise::{hash32, Rng};
use crate::world::store::Store;
use glam::{Quat, Vec3};
use hecs::World;
use std::sync::Arc;

pub use crate::creatures::{Look, Pathing, Species};

/// A tile whose square is this near the player is near (`Role::Near`): its
/// herds move and are drawn. Past the furthest a herd is drawn (spawn.rs
/// `HERD_SEEN_M`, 350 m for big ones) with room for a herd's trip to
/// bring it into reach.
const NEAR_TILE_M: f32 = 600.0;

/// Where a tile's herds are saved: the world's save folder for a single
/// world, a folder of the tile's own under it in an atlas.
fn roster_file(lands: &Lands, dir: &std::path::Path, land: &Land) -> std::path::PathBuf {
    let dir = if lands.is_atlas() { dir.join(&land.def.name) } else { dir.to_path_buf() };
    dir.join(crate::creatures::roster::FILE)
}

pub struct Entities {
    pub world: World,
    pub gems_collected: HashSet<(i32, i32)>,
    gems_spawned: HashSet<(i32, i32)>,
    spawn_timer: f32,
    rng: Rng,
    gulls_placed: bool,
    /// Spray the animals threw up, waiting for `Game` to hand to the
    /// particle pool (fx/).
    pub cues: Vec<crate::fx::Cue>,
    /// Footfalls the walkers made this step (creatures/sign.rs), for the
    /// game to lay as marks.
    pub steps: Vec<crate::creatures::sign::Step>,
    /// Large animals remembered where the player left them
    /// (creatures/tracked.rs).
    pub tracked: crate::creatures::tracked::Tracked,
    /// The bases of shrubs big walkers are walking into this step, for the
    /// game to flatten (creatures/trample.rs).
    pub crush: Vec<Vec3>,
    pub just_collected: u32,
    /// Whether the world's collectibles (shells, finds) are lying about: only
    /// where the camera can be taken out, that is in an explore game, never
    /// in a race or a match.
    pub collectibles: bool,
    /// A chronicle-built world, or the tiles of an atlas: creatures come
    /// from their biomes and pickups from the start tile's items.
    land: Option<Arc<Lands>>,
    /// The survey graphs of an atlas's tiles as one, in atlas metres
    /// (`Graph::merged`); a single world's is its survey's own.
    graph: Option<crate::world::survey::graph::Graph>,
    /// The roosts of every tile, in atlas metres.
    roosts: Vec<crate::defs::land::RoostDef>,
    pub species: Vec<Species>,
    items: HashMap<String, crate::worldmodels::ItemModel>,
    /// The display name of the last thing collected, for the HUD.
    pub last_found: Option<String>,
    pub pathing: Pathing,
    /// Fish and whales, for the headless stats.
    pub swim: swim::Stats,
    /// What each of the world's roosts has let out this evening
    /// (creatures/roost.rs).
    roost_runs: Vec<crate::creatures::roost::RoostRun>,
    /// The world's placed plants, for creatures to find (creatures/plants.rs).
    pub plants: crate::creatures::plants::Flora,
    /// What is happening on the land now: threat, noise, scent, carrion and
    /// who is where, on an 8 m grid ticked every few seconds (world/live.rs).
    /// Laid by the game (game/live.rs); empty until a world is set.
    pub live: crate::world::live::Live,
    /// Where each prey herd is going and why (creatures/roam.rs).
    pub roam: crate::creatures::roam::Roam,
    /// What each pack is about at its quarry or its kill (creatures/pack.rs).
    pub packs: crate::creatures::pack::Packs,
    /// Every prey herd in the world, drawn or not (creatures/roster.rs):
    /// one roster for each tile of an atlas, in the tiles' order.
    pub rosters: Vec<Roster>,
    /// The time of day (world/clock.rs), set by the game each step: animals
    /// drink more at dawn and dusk.
    pub hour: f32,
    /// What kind of day it is (world/weather.rs), set by the game each step:
    /// birds keep out of the rain, and grazers lie down in it.
    pub sky: crate::world::weather::Sky,
    /// What part of the year it is (world/season.rs), set by the game each
    /// step: less is abroad in winter, as in the small hours.
    pub phase: crate::world::season::Phase,
    /// The season's name, for which plants are in flower (`set_season`).
    pub season: String,
    /// Where the player is looking (horizontal), set by the game each step:
    /// newcomers turn up out of view, not in front of you.
    pub facing: Vec3,
    /// Where the player stood at the last step, for dissolving creatures
    /// out at the far edge (`instances`).
    player: Vec3,
    /// Seconds the creatures have run, for blinking glows.
    pub clock: f32,
    /// Every creature that has lived near the player, by species, when a
    /// headless tour asks (`--tour`): how often each kind turns up.
    pub met: Option<HashMap<String, HashSet<u64>>>,
    /// The displays running and when the next may start
    /// (creatures/display).
    pub shows: crate::creatures::display::Shows,
    /// The pens, in a zoo world (creatures/zoo.rs); laid out on the first
    /// populate, once the models are to hand.
    pub zoo: Option<crate::creatures::zoo::Zoo>,
    /// Who is calling, and the calls sounding (creatures/voice.rs).
    pub voices: crate::creatures::voice::Voices,
}

impl Entities {
    pub fn new(collected: HashSet<(i32, i32)>, seed: u32) -> Self {
        Self {
            world: World::new(),
            gems_collected: collected,
            gems_spawned: HashSet::default(),
            spawn_timer: 0.0,
            rng: Rng::new(hash32(seed ^ 0xe7037ed1)),
            gulls_placed: false,
            cues: Vec::new(),
            steps: Vec::new(),
            tracked: Default::default(),
            crush: Vec::new(),
            just_collected: 0,
            collectibles: true,
            land: None,
            graph: None,
            roosts: Vec::new(),
            species: Vec::new(),
            items: HashMap::default(),
            last_found: None,
            pathing: Pathing::default(),
            swim: swim::Stats::default(),
            roost_runs: Vec::new(),
            plants: Default::default(),
            live: Default::default(),
            roam: Default::default(),
            packs: Default::default(),
            rosters: Vec::new(),
            hour: crate::world::clock::START,
            sky: Default::default(),
            phase: Default::default(),
            season: String::new(),
            facing: Vec3::ZERO,
            player: Vec3::ZERO,
            clock: 0.0,
            met: None,
            shows: Default::default(),
            zoo: None,
            voices: Default::default(),
        }
    }

    /// Tell the creatures the season, so hummingbirds go only to what is in
    /// flower (an ocotillo blooms in spring).
    pub fn set_season(&mut self, season: &str) {
        if self.season != season {
            self.season = season.to_string();
            if let Some(land) = &self.land {
                self.plants.set_season(land.lib(), season);
            }
        }
    }

    /// Take this world's herds from its save folder (creatures/roster.rs)
    /// rather than seeding them, when the file is there and fits; an
    /// atlas's tiles each from a folder of their own under it. The tiles
    /// read, by name.
    pub fn load_roster(&mut self, dir: &std::path::Path) -> Vec<String> {
        let Some(lands) = self.land.clone() else { return Vec::new() };
        let mut read = Vec::new();
        for (r, (land, _)) in self.rosters.iter_mut().zip(&lands.tiles) {
            if r.load(&self.species, land, &roster_file(&lands, dir, land)) {
                read.push(land.def.name.clone());
            }
        }
        read
    }

    /// Every tile's roster with its tile's world.
    pub fn roster_tiles(&self) -> impl Iterator<Item = (&Roster, &Arc<Land>)> {
        self.rosters.iter().zip(self.land.iter().flat_map(|l| l.tiles.iter().map(|(w, _)| w)))
    }

    /// The herd records of every tile.
    pub fn herds(&self) -> impl Iterator<Item = &crate::creatures::roster::Herd> {
        self.rosters.iter().flat_map(|r| r.herds.iter())
    }

    /// The start tile's roster (the one roster of a single world), for the
    /// eco map and soak, which read one world.
    pub fn main_roster(&self) -> Option<&Roster> {
        self.rosters.get(self.land.as_ref().map_or(0, |l| l.main))
    }

    /// A fast run of the herd and pack records alone (ANIMAL_SIM C5's check,
    /// `--eco-soak`): nothing drawn, the player far off the map, the clock
    /// run on for `hours` game hours in 3 s steps, as fast as it computes.
    /// Calls `report` with a JSON line every `every` game hours: each
    /// species' animals and records, and the births, kills, deaths and
    /// walk-ins so far.
    pub fn eco_soak(&mut self, store: &Store, models: &[Model], hours: f32, every: f32, mut report: impl FnMut(serde_json::Value)) {
        let Some(lands) = self.land.clone() else { return };
        let land = lands.main().clone();
        let main = lands.main;
        self.rosters[main].seed(&land, &self.species, models);
        let far = Vec3::new(-1.0e4, 0.0, -1.0e4);
        let mut world = hecs::World::new();
        let graph = land.survey.as_ref().map(|s| &s.graph);
        let (mut done, mut next) = (0.0f32, 0.0f32);
        let dt = 3.0;
        loop {
            if done >= next {
                let mut animals: std::collections::BTreeMap<String, (u32, u32)> = Default::default();
                for h in &self.rosters[main].herds {
                    let e = animals.entry(self.species[h.species].name.clone()).or_default();
                    e.0 += h.size;
                    e.1 += 1;
                }
                let targets: std::collections::BTreeMap<String, u32> = self.rosters[main].target.iter().enumerate().filter(|(_, t)| **t > 0).map(|(s, t)| (self.species[s].name.clone(), *t)).collect();
                let r = &self.rosters[main];
                report(serde_json::json!({
                    "hours": (done as f64 * 10.0).round() / 10.0,
                    "hour": (self.hour as f64 * 100.0).round() / 100.0,
                    "animals": animals.iter().map(|(k, v)| (k.clone(), v.0)).collect::<std::collections::BTreeMap<_, _>>(),
                    "records": animals.iter().map(|(k, v)| (k.clone(), v.1)).collect::<std::collections::BTreeMap<_, _>>(),
                    "target": targets,
                    "born": r.born, "killed": r.killed, "starved": r.starved, "split": r.split, "walked_in": r.walked_in, "replaced": r.replaced, "settled": crate::creatures::roam::SETTLED.load(std::sync::atomic::Ordering::Relaxed), "lost": r.lost,
                }));
                next += every;
            }
            if done >= hours {
                break;
            }
            let h2 = crate::world::clock::advance(self.hour, dt);
            done += (h2 - self.hour).rem_euclid(24.0);
            self.hour = h2;
            self.clock += dt;
            self.roam.shelter = self.sky.sheltering();
            crate::creatures::roam::update(&mut self.roam, &mut world, &self.species, graph, &self.live, far, self.hour, self.clock, dt);
            // Off the map's corner looking away from it: nothing is drawn
            // and nowhere on the map is in view.
            self.rosters[main].update(&mut world, &self.species, models, (&land, &lands, graph), store, &self.plants, &mut self.rng, &mut self.roam, &self.live, (far, Vec3::new(-1.0, 0.0, -1.0)), (Role::Active, 0), self.hour, self.clock, dt);
        }
    }

    /// Write this world's herds to its save folder, an atlas's tiles each to
    /// a folder of its own under it.
    pub fn save_roster(&self, dir: &std::path::Path) -> std::io::Result<()> {
        let Some(lands) = self.land.as_deref() else { return Ok(()) };
        if lands.main().def.zoo.is_some() {
            return Ok(());
        }
        for (r, (land, _)) in self.rosters.iter().zip(&lands.tiles) {
            if r.herds.is_empty() {
                continue;
            }
            let path = roster_file(lands, dir, land);
            if let Some(d) = path.parent() {
                std::fs::create_dir_all(d)?;
            }
            r.save(&self.world, &self.species, &self.roam, land, &path)?;
        }
        Ok(())
    }

    /// Set the world: one, or an atlas's tiles. `plants` are every tile's
    /// trees for the creatures' plant map (`Flora::build_tiles`), each
    /// tile's whole trees or their far copies.
    pub fn set_world(&mut self, lands: Lands, plants: crate::creatures::plants::Flora, species: Vec<Species>, items: Vec<crate::worldmodels::ItemModel>) {
        let land = lands.main().clone();
        self.plants = plants;
        // The live grid over the whole atlas: its tiles lie from the origin.
        let extent = lands.tiles.iter().map(|(w, at)| (at.x + w.f.size).max(at.y + w.f.size)).fold(0.0f32, f32::max);
        self.live = crate::world::live::Live::new(extent);
        if !self.season.is_empty() {
            self.plants.set_season(&land.lib, &self.season);
        }
        crate::items::upgrade_found(&mut self.gems_collected, &land);
        self.graph = if lands.is_atlas() {
            let parts: Vec<_> = lands.tiles.iter().filter_map(|(w, at)| w.survey.as_ref().map(|s| (&s.graph, *at))).collect();
            Some(crate::world::survey::graph::Graph::merged(&parts))
        } else {
            None
        };
        self.roosts = lands
            .tiles
            .iter()
            .flat_map(|(w, at)| w.roosts.iter().map(move |r| crate::defs::land::RoostDef { at: r.at + Vec3::new(at.x, 0.0, at.y), ..r.clone() }))
            .collect();
        self.rosters = lands.tiles.iter().enumerate().map(|(i, (_, at))| Roster::for_tile(i as u32, *at)).collect();
        self.land = Some(Arc::new(lands));
        self.zoo = None;
        self.species = species;
        crate::creatures::link_families(&mut self.species);
        self.items = items.into_iter().map(|i| (i.name.clone(), i)).collect();
    }

    /// Put one individual of species `s` on the ground at (x, z), the way the
    /// spawner would, for the EDIT page (src/editor): no biome quota, no
    /// group, and the roll comes from `seed` rather than from the clock.
    /// The creatures it put down, so a caller can take them away again; None
    /// when the spot won't do (the ground there has not loaded, or the
    /// species wants water and there is none).
    pub fn place_one(&mut self, s: usize, (x, z): (f32, f32), store: &Store, models: &[Model], seed: u32) -> Option<Vec<hecs::Entity>> {
        let land = self.land.clone()?;
        let mut rng = Rng::new(hash32(seed | 1));
        let before: std::collections::HashSet<hecs::Entity> = self.world.query::<(hecs::Entity, &crate::creatures::Creature)>().iter().map(|(e, _)| e).collect();
        if !spawn::place(&mut self.world, &self.species, s, &mut rng, &land, store, models, &self.plants, (x, z), 1, self.clock, None, false) {
            return None;
        }
        spawn::dress(&mut self.world, &self.species, s, None, &mut rng);
        Some(self.world.query::<(hecs::Entity, &crate::creatures::Creature)>().iter().map(|(e, _)| e).filter(|e| !before.contains(e)).collect())
    }

    pub fn has_world(&self) -> bool {
        self.land.is_some()
    }

    /// How many things of this display name have been collected.
    pub fn found_count(&self, display: &str) -> usize {
        let Some(lands) = self.land.as_ref() else { return 0 };
        lands.tiles.iter().map(|(land, _)| crate::items::found_count(&self.gems_collected, land, &self.items, display)).sum()
    }

    /// Creatures alive now by species, for the headless stats.
    pub fn census(&self) -> std::collections::BTreeMap<String, usize> {
        census::census(&self.world, &self.species)
    }

    /// Rigged creatures by current activity, for the headless stats.
    pub fn activities(&self) -> std::collections::BTreeMap<String, usize> {
        let mut out = census::activities(&self.world, self.land.as_deref());
        // Displays (creatures/display): running now, and started so far.
        for k in self.shows.now() {
            *out.entry(format!("display {k}")).or_insert(0) += 1;
        }
        for (k, n) in &self.shows.by_kind {
            out.insert(format!("displays started: {k}"), *n as usize);
        }
        out
    }

    pub fn critter_count(&self) -> usize {
        census::critter_count(&self.world)
    }

    /// The marks that are not footfalls (creatures/trail.rs): the trails of
    /// herds that passed near `player` out of sight, and the grass pressed flat
    /// under animals lying down now.
    pub fn lay_trails(&mut self, models: &[Model], player: Vec3, soft: f32, store: &Store, marks: &mut crate::creatures::sign::Marks) -> bool {
        let more = self.roam.lay_trails(&self.species, models, player, soft, store, marks);
        for (look, body, anim) in self.world.query::<(&crate::creatures::Look, &crate::physics::Body, &crate::anim::Anim)>().iter() {
            if anim.life.as_ref().is_some_and(|l| l.act == crate::anim::life::Act::Lie) && (look.pos - player).length() < crate::creatures::trail::LAY_M {
                let ground = crate::creatures::sign::ground_at(store, look.pos);
                marks.bed(look.pos, look.yaw, body.height, ground, 0.0);
            }
        }
        more
    }

    pub fn update(&mut self, dt: f32, store: &Store, gen: &Generator, threat: &crate::creatures::startle::Threat, slopes: bool, models: &[Model]) {
        let player = threat.pos;
        self.player = player;
        let sea = gen.spec.sea_level_m;
        self.clock += dt;
        self.spawn_timer -= dt;
        if self.spawn_timer <= 0.0 {
            self.spawn_timer = 0.5;
            let tr = lur_base::trace::start();
            self.populate(store, gen, player, models);
            lur_base::trace::end("c.populate", tr);
            if let Some(met) = self.met.as_mut() {
                for (e, c) in self.world.query::<(hecs::Entity, &crate::creatures::Creature)>().iter() {
                    met.entry(crate::creatures::display_name(&self.species, c.species).to_string()).or_default().insert(e.to_bits().get());
                }
            }
        }
        let land = self.land.clone();
        let terrain = Terrain { store, land: land.as_deref(), sea };
        let world = &mut self.world;
        let species = &self.species;

        spawn::roll_morphs(world, species, models, &self.rng);
        walk::attach_life(world, species, models);
        // Displays first, so what they ask of their cast is there for the
        // movers this step.
        let dw = crate::creatures::display::World {
            species,
            models,
            terrain: &terrain,
            flora: &self.plants,
            items: &self.items,
            player,
            facing: self.facing,
            season: &self.season,
            hour: self.hour,
            sky: &self.sky,
        };
        self.shows.update(world, &dw, dt);
        if let Some(z) = self.zoo.as_mut() {
            z.restage(world, &mut self.shows, &dw, dt);
        }
        let tr = lur_base::trace::start();
        // Who is near whom, as they stand before anyone moves this step.
        let near = crate::creatures::near::Nearby::of(world, dt);
        let mut cx = StepCtx {
            world,
            species,
            models,
            flora: &self.plants,
            terrain: &terrain,
            near: &near,
            live: &self.live,
            threat,
            sky: &self.sky,
            hour: self.hour,
            now: self.clock,
            dt,
            slopes,
            stats: &mut self.pathing,
            swim: &mut self.swim,
            cues: &mut self.cues,
            steps: &mut self.steps,
            crush: &mut self.crush,
        };
        // The movers run in the table's order (creatures/movers.rs). What
        // is not a mover keeps its place between them by name below.
        let mut rows = MOVERS.iter();
        // Packs first: what each hunter is to do is there for its step.
        crate::creatures::pack::update(&mut self.packs, &mut cx);
        step_through(&mut rows, "walk", &mut cx);
        lur_base::trace::end("c.walk", tr);
        let tr = lur_base::trace::start();
        // Herds pick where to go on the survey's graph (roam.rs) and steer
        // toward their next waypoint among themselves (herd.rs).
        let graph = self.graph.as_ref().or_else(|| land.as_deref().and_then(|l| l.main().survey.as_ref()).map(|s| &s.graph));
        self.roam.shelter = self.sky.sheltering();
        crate::creatures::roam::update(&mut self.roam, cx.world, species, graph, &self.live, player, self.hour, self.clock, dt);
        lur_base::trace::end("c.roam", tr);
        let tr = lur_base::trace::start();
        let waypoints = self.roam.waypoints();
        herd::update(cx.world, species, models, dt, &waypoints);
        lur_base::trace::end("c.herd", tr);
        cx.stats.jostled += 2 * crate::creatures::crowd::update(cx.world, models, store, dt);
        step_through(&mut rows, "canopy", &mut cx);
        census::count_sitting(cx.world, &terrain, cx.stats);
        step_through(&mut rows, "swim", &mut cx);

        for (cell, what) in crate::items::collect(cx.world, dt, player) {
            self.gems_collected.insert(cell);
            self.just_collected += 1;
            self.last_found = what;
        }

        carry::update(cx.world, models, dt, self.clock, &terrain);
        // The carcasses still in the air or still sliding, which is every
        // body a shot made until it has come to rest.
        crate::creatures::flung::update(cx.world, models, store, dt);
        // Bodies on the ground still settling, tugged at by what eats them,
        // or turning to bones (creatures/carcass.rs).
        crate::creatures::carcass::update(cx.world, models, &terrain, dt, self.clock);
        crate::creatures::carcass::marks(cx.world, species, cx.steps);
        if !self.roosts.is_empty() {
            crate::creatures::roost::release(cx.world, species, &self.roosts, &mut self.roost_runs, self.hour, dt, player, &mut self.rng);
        }
        crate::creatures::roost::rise(cx.world, dt);
        step_through(&mut rows, "circle", &mut cx);
        debug_assert!(rows.next().is_none(), "a mover after the last one stepped never runs");
        // Last of what moves them: an animal a kart has sent into the air
        // is where it was sent, wherever its mover put it.
        crate::creatures::tossed::update(cx.world, store, dt);
        let world = cx.world;
        birds::animate(world, species, dt, models);
        let now = crate::creatures::voice::Now {
            hour: self.hour,
            rain: self.sky.rain,
            shelter: self.sky.sheltering(),
            season: &self.season,
            player,
        };
        self.voices.update(world, species, models, dt, &now);
    }

    fn populate(&mut self, store: &Store, gen: &Generator, player: Vec3, models: &[Model]) {
        if let Some(land) = self.land.clone() {
            spawn::drop_expired(&mut self.world, self.clock);
            // A zoo puts out its own animals in place of the biomes'.
            if let Some(def) = &land.main().def.zoo {
                let zoo = self.zoo.get_or_insert_with(|| crate::creatures::zoo::Zoo::build(land.lib(), def, &self.species, models, land.main().f.size));
                zoo.populate(&mut self.world, &self.species, models, &mut self.rng, &land, store, &self.plants, player, self.clock, 0.5);
                return;
            }
            // The world's herds: drawn near the player, written back far
            // from them, moving on along their trips while not drawn.
            // Each tile's, the one under the player first and then by how
            // near, so the nearest herds get the room under the shared cap.
            let graph = self.graph.as_ref().or_else(|| land.main().survey.as_ref().map(|s| &s.graph));
            let under = land.tile_at(player.x, player.z);
            let mut order: Vec<(f32, usize)> = (0..self.rosters.len()).map(|i| (land.dist_to(i, player.x, player.z), i)).collect();
            order.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (d, i) in order {
                let role = if i == under {
                    Role::Active
                } else if d < NEAR_TILE_M {
                    Role::Near
                } else {
                    Role::Far
                };
                let tile = land.tiles[i].0.clone();
                let others: u32 = self.rosters.iter().enumerate().filter(|&(j, _)| j != i).map(|(_, r)| r.herds.iter().filter(|h| h.drawn).map(|h| h.size).sum::<u32>()).sum();
                let r = &mut self.rosters[i];
                r.seed(&tile, &self.species, models);
                r.update(
                    &mut self.world,
                    &self.species,
                    models,
                    (&tile, &land, graph),
                    store,
                    &self.plants,
                    &mut self.rng,
                    &mut self.roam,
                    &self.live,
                    (player, self.facing),
                    (role, others),
                    self.hour,
                    self.clock,
                    0.5,
                );
            }
            spawn::world_creatures(
                &mut self.world,
                &self.species,
                &mut self.rng,
                &land,
                store,
                player,
                self.facing,
                models,
                &self.plants,
                self.clock,
                self.hour,
                &self.sky,
                &self.phase,
                &mut self.tracked,
            );
            self.pathing.large_restored = self.tracked.restored;
            self.pathing.large_remembered = self.tracked.len() as u32;
            let (mut about, mut far) = (0, 0);
            for (c, l) in self.world.query::<(&crate::creatures::Creature, &crate::creatures::Look)>().iter() {
                if self.species[c.species].large(models) {
                    about += 1;
                    far += (Vec3::new(l.pos.x - player.x, 0.0, l.pos.z - player.z).length() > crate::stream::FULL_DETAIL_M) as u32;
                }
            }
            (self.pathing.large_about, self.pathing.large_far) = (about, far);
            if self.collectibles {
                // Every tile's within reach of the player (an item is put
                // down 60 m off).
                for (i, (tile, at)) in land.tiles.iter().enumerate() {
                    if land.dist_to(i, player.x, player.z) < 100.0 {
                        crate::items::world_items(&mut self.world, &mut self.gems_spawned, &self.gems_collected, tile, *at, &self.items, store, player);
                    }
                }
            }
            return;
        }
        let sea = gen.spec.sea_level_m;
        spawn::legacy_animals(&mut self.world, &mut self.rng, store, sea, player, models);
        crate::items::legacy_gems(&mut self.world, &mut self.gems_spawned, &self.gems_collected, store, gen.spec.seed, sea, player);
        if !self.gulls_placed {
            spawn::legacy_gulls(&mut self.world, &mut self.rng, gen, player);
            self.gulls_placed = true;
        }
    }

    /// One of each model standing in a row in front of `eye`, for screenshots.
    pub fn showcase(&mut self, store: &Store, eye: Vec3, yaw: f32) {
        let fwd = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
        let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
        let models = [models::DEER_M, models::FOX_M, models::RABBIT_M, models::GEM_M, models::GULL_M];
        for (i, &model) in models.iter().enumerate() {
            let p = eye + fwd * 4.0 + right * ((i as f32 - 2.0) * 1.3);
            let gy = voxel_ground(store, p.x, p.z, eye.y + 2.0).map(|g| g.0).unwrap_or(eye.y - 1.6);
            let y = if model == models::GULL_M {
                gy + 1.2
            } else if model == models::GEM_M {
                gy + 0.35
            } else {
                gy
            };
            // Face the camera, turned a little so the side shows.
            let face = yaw + std::f32::consts::PI + 0.6;
            self.world.spawn((Look::new(model, Vec3::new(p.x, y, p.z), face),));
        }
    }

    /// The model a collectible kind is drawn with, and its display name.
    pub fn item_model(&self, kind: &str) -> Option<(usize, String)> {
        self.items.get(kind).map(|m| (m.model, m.display.clone()))
    }

    /// The creature under a ray, nearest first: (distance, display name).
    pub fn identify(&self, models: &[Model], origin: Vec3, dir: Vec3, max: f32) -> Option<(f32, String)> {
        census::identify(&self.world, &self.species, models, origin, dir, max)
    }

    /// `identify`, with a second line on the individual: sex, age and what it
    /// is doing (census.rs `doing`), and the entity itself.
    pub fn identify_one(&self, models: &[Model], origin: Vec3, dir: Vec3, max: f32) -> Option<(f32, String, String, hecs::Entity)> {
        let (t, name, e) = census::identify_one(&self.world, &self.species, models, origin, dir, max)?;
        Some((t, name, census::doing(&self.world, e), e))
    }

    /// Everything drawn as model instances, in no order: the renderer sorts
    /// what it is given by model (render/mod.rs).
    ///
    /// `ground` is the height of the surface under (x, z), land or sea, when
    /// it is known: a creature's shadow fades with its height above it.
    ///
    /// `seen` says whether a ball (centre, radius) could be drawn this
    /// frame, in the view or casting a shadow into it. It is asked once for
    /// each animal, of a ball that holds every part of it, before the animal
    /// is posed, so one out of view costs that test and nothing more.
    pub fn instances(&self, alpha: f32, models: &[Model], ground: &dyn Fn(f32, f32) -> Option<f32>, seen: &dyn Fn(Vec3, f32) -> bool, scratch: &mut Scratch, out: &mut Vec<(usize, Instance)>) {
        out.clear();
        let Scratch { pose, fk, chain } = scratch;
        for (e, look, anim, morph, cr, age, appear, (show, tossed, carcass)) in self
            .world
            .query::<(
                hecs::Entity,
                &Look,
                Option<&crate::anim::Anim>,
                Option<&crate::variety::Morph>,
                Option<&crate::creatures::Creature>,
                Option<&crate::creatures::age::Age>,
                Option<&spawn::Appear>,
                (Option<&crate::creatures::display::Show>, Option<&crate::creatures::tossed::Tossed>, Option<&crate::creatures::carcass::Carcass>),
            )>()
            .iter()
        {
            let m = &models[look.model];
            let p = look.prev_pos.lerp(look.pos, alpha);
            let lift = look.prev_lift + (look.lift - look.prev_lift) * alpha;
            let at = Vec3::new(p.x, p.y + look.bob + lift, p.z);
            // The deceased are drawn with the bones inside them, in the bones'
            // own colours, once the body has gone.
            let bones = age.is_some_and(|a| a.boned(self.clock));
            let skeleton = bones.then(|| m.skeleton.as_ref()).flatten();
            let rig = skeleton.or(m.rig.as_ref());
            let food = show.filter(|s| s.out.held).and_then(|s| s.food);
            // One a kart has sent spinning is turned about its middle after
            // it is posed, and food in a mouth is a model of its own, so the
            // ball below holds neither: those few are always drawn.
            if tossed.is_none() && food.is_none() {
                let (scale, head) = morph.map_or((1.0, 1.0), |m| (m.scale, m.head));
                let r = match rig {
                    Some(rig) => rig_ball(rig, anim, models, m, scale, head, chain),
                    None => ball(m, scale),
                };
                if !seen(at, r) {
                    continue;
                }
            }
            let (scale, tint, shift) = morph.map_or((1.0, [1.0; 3], [0.0; 3]), |m| (m.scale, m.tint, m.shift));
            // A coat's gain on the glow, less one (models.rs `Instance::glow`).
            let gain = morph.map_or(0.0, |m| m.glow - 1.0);
            let head = morph.map_or(1.0, |m| m.head);
            // tint.w: above 0 a white flash (startled); below 0 how far its
            // glowing colours are dimmed (scene.wgsl fs_entity), for blinkers.
            let blink = cr.map_or(0.0, |c| self.species[c.species].beh.blink);
            // A display (fireflies flashing together) sets the glow itself.
            let told = show.map(|s| s.out);
            let shown = told.and_then(|o| o.flash);
            let pale = told.map_or(0.0, |o| o.pale);
            let flash = if pale > 0.0 {
                look.flash.max(pale)
            } else if look.flash > 0.0 || blink <= 0.0 && shown.is_none() {
                look.flash
            } else if let Some(on) = shown {
                -(1.0 - on).max(0.02)
            } else {
                let phase = (hash32(e.id()) & 0xffff) as f32 / 65536.0;
                let rate = blink * (0.8 + 0.4 * phase);
                let t = (self.clock * rate + phase * 7.0).fract();
                // A short soft flash, then dark for the rest of the cycle.
                let on = if t < 0.22 { (t / 0.22 * std::f32::consts::PI).sin() } else { 0.0 };
                -(1.0 - on).max(0.02)
            };
            let yaw = look.prev_yaw + crate::util::wrap_angle(look.yaw - look.prev_yaw) * alpha;
            let fade = ground(p.x, p.z).map_or(1.0, |g| shadow_fade(p.y + look.bob + lift - g, m.voxel * scale * 32.0));
            // Dissolving in after it was set down, or out at the far edge of
            // where it is kept in view (spawn.rs `dissolved`).
            let gone = cr.map_or(0.0, |c| {
                let d = Vec3::new(p.x - self.player.x, 0.0, p.z - self.player.z).length();
                spawn::dissolved(appear.map(|a| self.clock - a.0), d, spawn::reach(&self.species[c.species], models).1)
            });
            let first = out.len();
            let tossed = tossed.map(|t| t.rot(alpha));
            let middle = Vec3::new(p.x, p.y + m.height * scale * 0.5, p.z);
            if let Some(rig) = rig {
                // Rigged creatures draw one instance per part (anim/). The
                // pose between steps is written over one kept from call to
                // call, not made anew for each animal.
                match anim {
                    Some(a) => a.prev.lerp_into(&a.pose, alpha, pose),
                    None => pose.set_rest(rig.bones.len()),
                }
                // Bones are their own colours: no coat, no tint.
                let (tint, shift) = if skeleton.is_some() { ([1.0; 3], [0.0; 3]) } else { (tint, shift) };
                // A big carcass part eaten: its bones, in what is left of it.
                let eaten = carcass.filter(|c| c.big && skeleton.is_none()).map_or(0.0, |c| lur_base::knob::VG_EATEN.or(c.eaten()));
                let inside = m.skeleton.as_ref().filter(|s| eaten > 0.02 && s.bones.len() == rig.bones.len());
                if let Some(s) = inside {
                    crate::anim::push_parts(s, pose, models, m.voxel, scale, head, m.pivot, at, yaw, [1.0; 4], [0.0; 3], fk, out);
                }
                let flesh = out.len();
                crate::anim::push_parts(rig, pose, models, m.voxel, scale, head, m.pivot, at, yaw, [tint[0], tint[1], tint[2], flash], shift, fk, out);
                if inside.is_some() {
                    strip_flesh(rig, eaten, flesh, out);
                }
                if fade < 1.0 {
                    out[first..].iter_mut().for_each(|(_, i)| i.shift[3] = -fade);
                }
                out[first..].iter_mut().for_each(|(_, i)| {
                    i.glow[0] = gain;
                    i.fade[0] = gone;
                });
                if let Some(by) = tossed {
                    crate::creatures::tossed::turned(&mut out[first..], by, middle);
                }
                if let (Some(f), false) = (food, skeleton.is_some()) {
                    let mouth = at + Quat::from_rotation_y(yaw) * mouth_at(rig, fk, m.voxel * scale * head, m.height * scale);
                    push_food(models, f, m.height * scale, mouth, yaw, gone, out);
                }
                continue;
            }
            out.push((
                look.model,
                Instance {
                    pos_yaw: [p.x, p.y + look.bob + lift, p.z, yaw],
                    info: [m.voxel * scale, m.pivot.x, m.pivot.y, m.pivot.z],
                    tint: [tint[0], tint[1], tint[2], flash],
                    rot: [0.0; 4],
                    shift: [shift[0], shift[1], shift[2], if fade < 1.0 { -fade } else { 0.0 }],
                    flesh: [[0.0; 4]; 3],
                    glow: [gain, 0.0, 0.0, 0.0],
                    fade: [gone, 0.0, 0.0, 0.0],
                },
            ));
            if let Some(by) = tossed {
                crate::creatures::tossed::turned(&mut out[first..], by, middle);
            }
        }
    }
}

/// Take off the flesh of a carcass (`out[from..]`, its parts) that is
/// `eaten`, 0 to 1: the trunk first, the legs and neck after it, the head
/// last and never all of it. The shader drops each part's faces by the share
/// of it that has gone (scene.wgsl `fs_entity_fade`).
fn strip_flesh(rig: &crate::anim::Rig, eaten: f32, from: usize, out: &mut Vec<(usize, Instance)>) {
    use crate::anim::Role;
    let mut k = from;
    while k < out.len() {
        let role = rig.bones.iter().find(|b| b.model == out[k].0).map_or(Role::Root, |b| b.role);
        let (a, b) = match role {
            Role::Leg | Role::Arm | Role::Wing => (0.3, 1.0),
            Role::Neck => (0.35, 1.0),
            Role::Head | Role::Jaw | Role::Ear => (0.6, 1.4),
            Role::Tail => (0.45, 1.1),
            _ => (0.0, 0.75),
        };
        let gone = ((eaten - a) / (b - a)).clamp(0.0, 1.0);
        if gone >= 0.99 {
            out.remove(k);
            continue;
        }
        out[k].1.fade[2] = gone;
        k += 1;
    }
}

/// What `Entities::instances` works in, kept by its caller from frame to
/// frame so the draw path allocates nothing once it has run.
#[derive(Default)]
pub struct Scratch {
    /// The pose between two steps of the animal being drawn.
    pose: crate::anim::Pose,
    /// Where its bones came out (anim `forward`).
    fk: Vec<(Vec3, Quat)>,
    /// How far each bone's joint can be from the pivot (`rig_ball`).
    chain: Vec<f32>,
}

/// The radius of the ball about an instance's position that the game tests
/// against the view (src/game.rs `cull_instances`): the model's own size at
/// scale `s`, and half a metre.
fn ball(m: &Model, s: f32) -> f32 {
    let s = if m.voxel > 0.0 { s.abs().max(0.01) } else { 1.0 };
    (m.half_w.max(m.height) * s + 0.5).max(0.5)
}

/// The radius of a ball about a rigged animal's pivot that holds the ball
/// of every one of its parts, however it is posed. A joint is no further
/// from its parent's than the rig sets it (`forward` in anim/, which also
/// draws a tucked joint in toward the root's), so the lengths down a chain
/// add up to the furthest a joint can be, and the root itself is moved by
/// no more than the further of the two poses it is drawn between.
fn rig_ball(rig: &crate::anim::Rig, anim: Option<&crate::anim::Anim>, models: &[Model], m: &Model, scale: f32, head: f32, chain: &mut Vec<f32>) -> f32 {
    let root = anim.map_or(0.0, |a| a.prev.root.length().max(a.pose.root.length()));
    let voxel = m.voxel * scale;
    // The head, jaw and ears are drawn `head` times larger again; every
    // part is given the larger of the two scales.
    let part = scale * head.max(1.0);
    chain.clear();
    let mut far = 0.0f32;
    for (i, b) in rig.bones.iter().enumerate() {
        let d = match b.parent.filter(|&p| p < i) {
            None => (b.joint - m.pivot).length(),
            Some(p) => {
                let from = rig.bones[p].joint;
                chain[p] + (b.joint - from).length().max((rig.bones[0].joint - from).length())
            }
        };
        chain.push(d);
        far = far.max(d * voxel + models.get(b.model).map_or(0.5, |pm| ball(pm, part)));
    }
    // A centimetre over, so rounding never leaves a part's ball outside.
    far + root + 0.01
}

/// Where a rigged creature's mouth is, from its posed parts `fk` (model
/// space, unturned): the point of its jaw, or of its head when it has no
/// jaw, furthest along the way the head faces. `voxel` is the head's own
/// voxel size, `height` the creature's, for a rig with no hull.
fn mouth_at(rig: &crate::anim::Rig, fk: &[(Vec3, Quat)], voxel: f32, height: f32) -> Vec3 {
    use crate::anim::Role;
    let bone = rig.bones.iter().position(|b| b.role == Role::Jaw).or_else(|| rig.bones.iter().position(|b| b.role == Role::Head));
    let Some((i, &(p, q))) = bone.and_then(|i| fk.get(i).map(|f| (i, f))) else {
        return Vec3::Y * height * 0.7;
    };
    let b = &rig.bones[i];
    let ahead = q * Vec3::NEG_Z;
    b.hull.iter().map(|h| p + q * ((*h - b.joint) * voxel)).max_by(|a, c| a.dot(ahead).total_cmp(&c.dot(ahead))).unwrap_or(p + ahead * height * 0.35)
}

/// Draw the food model `f` held at `mouth`, across the mouth of a creature
/// `height` tall facing `yaw`: no bigger than a third of the creature, and a
/// rigged one (a lizard, a fish) in its rest pose.
fn push_food(models: &[Model], f: usize, height: f32, mouth: Vec3, yaw: f32, gone: f32, out: &mut Vec<(usize, Instance)>) {
    let Some(fm) = models.get(f) else { return };
    let s = (height * 0.35 / fm.height.max(0.01)).min(1.0);
    let across = yaw + std::f32::consts::FRAC_PI_2;
    let at = mouth - Vec3::Y * fm.height * s * 0.5;
    let first = out.len();
    if let Some(rig) = fm.rig.as_ref() {
        let mut fk = Vec::new();
        crate::anim::push_parts(rig, &crate::anim::Pose::rest(rig.bones.len()), models, fm.voxel, s, 1.0, fm.pivot, at, across, [1.0, 1.0, 1.0, 0.0], [0.0; 3], &mut fk, out);
    } else {
        out.push((
            f,
            Instance {
                pos_yaw: [at.x, at.y, at.z, across],
                info: [fm.voxel * s, fm.pivot.x, fm.pivot.y, fm.pivot.z],
                tint: [1.0, 1.0, 1.0, 0.0],
                rot: [0.0; 4],
                shift: [0.0; 4],
                flesh: [[0.0; 4]; 3],
                glow: [0.0; 4],
                fade: [0.0; 4],
            },
        ));
    }
    out[first..].iter_mut().for_each(|(_, i)| i.fade[0] = gone);
}

/// How much of its shadow a creature `height` m above the ground casts, for a
/// model `span` m across (its 32-voxel grid). The sun is half a degree wide,
/// so a shadow blurs by about a hundredth of the height it falls; a small
/// bird's is gone a few times its size up, and a low sun stretches what is
/// left into a long dark smear far from the bird. Full up to three spans
/// (and four metres), gone by twelve.
pub fn shadow_fade(height: f32, span: f32) -> f32 {
    let near = (span * 3.0).max(4.0);
    let far = (span * 12.0).max(near + 8.0);
    (1.0 - (height - near) / (far - near)).clamp(0.0, 1.0)
}
