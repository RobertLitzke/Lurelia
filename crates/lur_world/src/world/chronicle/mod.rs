//! A world's history and the processes it runs. `chronicle.json` lists dated
//! events (the LLM writes it from the world's story); each event kind is a
//! process that changes the world fields: raising land, carving a crater,
//! routing a river and later moving it, building and abandoning a settlement,
//! burning a slope. Events run oldest first, then biomes are read off the
//! result and plants and natural features are placed by the biome rules.
//!
//! Each event kind lives in its own file under `events/` and is listed once in
//! the registry in `events/mod.rs`.

mod classify;
mod ctx;
mod events;
mod gazetteer;
pub mod geom;
pub mod hydro;
pub mod race_track;

pub use ctx::{compile_structure, EventCtx, EventState, Process};
pub use events::defaults_used as event_defaults;
pub(crate) use events::tower::Towers;
pub(crate) use events::circuit::LAMP_POST;
pub use gazetteer::gazetteer;

use crate::world::material::Mat;
use super::fields::*;
use super::flora;
use super::noise::hash32;
use crate::library::Library;
use crate::util::name_key;
use crate::util::FxHashMap as HashMap;
use glam::{Vec2, Vec3};
use std::path::Path;

/// Parsed by `parse_chronicle`, which reports unknown keys.
#[derive(Debug, Default)]
pub struct Chronicle {
    /// Named places the events refer to, metres.
    pub places: HashMap<String, [f32; 2]>,
    pub events: Vec<Event>,
}

/// In chronicle.json each event is one object: `year`, `cause`, `event` (the
/// kind's name in the registry) and the kind's own fields.
#[derive(Debug)]
pub struct Event {
    /// Years before the present (negative); 0 is now.
    pub year: i32,
    /// Why it happened, in the story's words. Every event needs one.
    pub cause: String,
    /// The `event` name, as the registry spells it.
    pub kind: &'static str,
    /// Its place in chronicle.json's list (0 first), for errors.
    pub index: usize,
    /// Seed the event as if it stood at this place (1-based) in the sorted
    /// list: keeps its noise when events are added before it later.
    pub seed: Option<u32>,
    /// Added after a first-scheme world was laid out (`"seeds": 1`): keyed
    /// by kind and year as the second scheme keys every event, and not
    /// counted among the places the first scheme keys the others by, so
    /// adding it leaves the rest of the world as it was.
    pub late: bool,
    pub process: Box<dyn Process>,
}

/// Read chronicle.json. Each event's `event` field names its kind; the rest of
/// its fields are that kind's, and any key the kind doesn't know is reported.
/// The structures whose voxels the code builds to fit where they go: an
/// icefall down its wall (`icefall`), a circuit's start gantry and decks
/// (`circuit`), and a race track's shapes and tunnels (race_track.rs). Each
/// is in the library, with no ops, so a placement can name it, and `base:
/// rim` keeps it where it was put rather than dropping it to the ground.
pub const GENERATED_STRUCTURES: &[(&str, &[&str])] = &[
    ("icefall", &["natural"]),
    ("race_gate", &["landmark"]),
    ("race_deck", &["landmark"]),
    ("track_shape", &["landmark"]),
    ("race_tunnel", &["landmark", "bore"]),
];

/// The library entry of one of `GENERATED_STRUCTURES`.
pub fn generated_structure(name: &str, tags: &[&str]) -> crate::library::StructureDef {
    serde_json::from_value(serde_json::json!({
        "name": name,
        "size": [1, 1, 1],
        "anchor": [0, 0, 0],
        "level": false,
        "decays": false,
        "base": "rim",
        "tags": tags,
        "ops": [],
    }))
    .expect("a generated structure reads as a structure")
}

/// Every material chronicle.json's events name in fields read as materials
/// (`MatName`, `record_mats`), for `worldload::reach`. Events that don't
/// parse name none; the build reports them.
pub fn named_materials(chronicle: &serde_json::Value) -> Vec<String> {
    let mut out = Vec::new();
    for e in chronicle.get("events").and_then(|e| e.as_array()).into_iter().flatten() {
        let Some(et) = e.get("event").and_then(|t| t.as_str()).and_then(events::find) else { continue };
        let (_, seen) = crate::library::recording(|| (et.parse)(e.clone(), &mut |_| {}));
        out.extend(seen);
    }
    out
}

fn parse_chronicle(v: serde_json::Value, lib: &Library, warnings: &mut Vec<String>) -> Result<Chronicle, String> {
    let serde_json::Value::Object(mut top) = v else {
        return Err("chronicle.json: not an object".into());
    };
    let places = match top.remove("places") {
        Some(p) => serde_json::from_value(p).map_err(|e| format!("chronicle.json places: {e}"))?,
        None => HashMap::default(),
    };
    let Some(serde_json::Value::Array(list)) = top.remove("events") else {
        return Err("chronicle.json: no events list".into());
    };
    for k in top.keys() {
        warnings.push(format!("chronicle.json: unknown key {k}"));
    }
    let mut events = Vec::new();
    for (i, e) in list.into_iter().enumerate() {
        let serde_json::Value::Object(mut m) = e else {
            return Err(format!("chronicle.json: event {i} is not an object"));
        };
        let year = m.remove("year").and_then(|y| y.as_i64()).ok_or_else(|| format!("chronicle.json: event {i} has no year"))? as i32;
        let cause = m.remove("cause").and_then(|c| c.as_str().map(String::from)).unwrap_or_default();
        let seed = m.remove("seed").and_then(|s| s.as_u64()).map(|s| s as u32);
        let late = m.remove("late").and_then(|l| l.as_bool()).unwrap_or(false);
        let tag = m
            .remove("event")
            .and_then(|t| t.as_str().map(String::from))
            .ok_or_else(|| format!("chronicle.json: event {i} has no \"event\""))?;
        let Some(et) = events::find(&tag) else {
            return Err(format!("chronicle.json: event {i} ({tag}): {}", events::unknown(&tag)));
        };
        let (process, mats) = crate::library::recording(|| (et.parse)(serde_json::Value::Object(m), &mut |k| warnings.push(format!("chronicle.json: event {i} ({tag}): unknown key {k}"))));
        let process = process.map_err(|e| format!("chronicle.json: event {i} ({tag}): {e}"))?;
        for n in mats.iter().filter(|n| lib.material(n).is_none()) {
            warnings.push(format!("chronicle.json: event {i} ({tag}): no material {n}"));
        }
        events.push(Event {
            year,
            cause,
            kind: et.name,
            index: i,
            seed,
            late,
            process,
        });
    }
    Ok(Chronicle { places, events })
}

/// Load a world folder and build it: run the chronicle, classify biomes, place
/// plants and features.
/// What each event's own randomness is keyed by, in the order the chronicle
/// was sorted into: the `seed` it names, else its kind, its year and which of
/// that kind in that year it is.
///
/// The first scheme (`v1`, the worlds written before this) keyed an event by
/// its place in the sorted list, so adding one in the middle moved every
/// event after it onto a new seed and reshuffled half the world. A world laid
/// out that way says `"seeds": 1` in its world.json and keeps it. An event
/// added to such a world later says `"late": true`: it takes no place in that
/// count and is keyed as the second scheme would key it.
fn event_keys<'a>(events: impl Iterator<Item = (&'a str, i32, Option<u32>, bool)>, v1: bool) -> Vec<u32> {
    let mut seen: std::collections::HashMap<(&str, i32), u32> = std::collections::HashMap::new();
    let mut place = 0u32;
    events
        .map(|(kind, year, own, late)| {
            let nth = *seen.entry((kind, year)).and_modify(|n| *n += 1).or_insert(0);
            let v1 = v1 && !late;
            if v1 {
                place += 1;
            }
            match (own, v1) {
                (Some(s), _) => s,
                (None, true) => place,
                (None, false) => hash32(name_key(kind) ^ (year as u32).wrapping_mul(0x85eb_ca6b) ^ nth.wrapping_mul(0x27d4_eb2d)),
            }
        })
        .collect()
}

/// Keys for the items one event left, from the event's own key, each item's
/// kind and which of that kind it is in the event. Moving a find, or adding
/// an event anywhere else in the chronicle, leaves every key as it was; only
/// changing the event that left it (or the order it leaves things of one
/// kind) moves one.
fn item_keys_for(event: u32, items: &[super::fields::Item]) -> Vec<u32> {
    let mut seen: std::collections::HashMap<&str, u32> = std::collections::HashMap::new();
    items
        .iter()
        .map(|it| {
            let nth = *seen.entry(it.kind.as_str()).and_modify(|n| *n += 1).or_insert(0);
            // Never 0..=i32::MAX's negative half: the save keeps it as an i32.
            hash32(event ^ name_key(&it.kind).wrapping_mul(0x9e37_79b9) ^ nth.wrapping_mul(0x85eb_ca6b)) & 0x7fff_ffff
        })
        .collect()
}

/// The warnings for world.json values its types let through: weathers,
/// seasons, the plants version and the fill.
fn check_def(def: &WorldDef, warnings: &mut Vec<String>) {
    for k in crate::world::weather::Climate::unknown(&def.weather) {
        warnings.push(format!("world.json: no such weather as {k}"));
    }
    if let Some(w) = def.start_weather.as_deref() {
        if crate::world::weather::Kind::parse(w).is_none() {
            warnings.push(format!("world.json: no such weather as {w}"));
        }
    }
    if let Some(p) = def.plants.as_deref().filter(|p| !matches!(*p, "v1" | "v2")) {
        warnings.push(format!("world.json: plants is {p}, which is neither v1 nor v2; placed by list (v1)"));
    }
    if let Some(f) = def.fill.filter(|f| !(0.0..=1.0).contains(f)) {
        warnings.push(format!("world.json: fill {f} must be 0 to 1"));
    }
    for k in crate::world::season::Calendar::unknown(&def.seasons) {
        warnings.push(format!("world.json: no such season as {k}"));
    }
    if let Some(s) = def.start_season.as_deref() {
        match crate::world::season::Season::parse(s) {
            Some(k) if !def.calendar().has(k) => warnings.push(format!("world.json: starts in {s}, which is not one of its seasons")),
            Some(_) => {}
            None => warnings.push(format!("world.json: no such season as {s}")),
        }
    }
}

/// The events that build for people: towns and what they stand on, roads
/// and paths, placed structures (bridges among them), fields, stairs and
/// the small things set out beside them. Settlement is built on settled
/// water (`run_events`): it reads the water's final shape and level, and a
/// later settle leaves the ground it graded alone (`river::Keep`).
pub const SETTLEMENT: &[&str] = &[
    "town",
    "city",
    "village",
    "settlement",
    "canopy_town",
    "road",
    "route",
    "path",
    "network",
    "place",
    "fields",
    "stairs",
    "ribbon",
    "seat",
    "abandon",
    "sign",
    "lamp",
    "flags",
    "kites",
    "area",
];

/// Whether events of kind `kind` are settlement (`SETTLEMENT`).
pub fn is_settlement(kind: &str) -> bool {
    SETTLEMENT.contains(&kind)
}

#[cfg(test)]
thread_local! {
    /// Settle the water this many more times after each settle, for the
    /// test that settling again changes nothing.
    static EXTRA_SETTLES: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Settle the lakes, rivers and cenotes now (`river::Settled`), borrowing
/// their records from the events' state.
fn settle_now(cx: &mut EventCtx) {
    let mut st = cx.state.take::<events::river::Settled>();
    let lakes = cx.state.take::<events::lake::Lakes>();
    let rivers = cx.state.take::<events::river::Rivers>();
    let cenotes = cx.state.take::<events::cenote::Cenotes>();
    // No water yet: nothing to settle, and no copies of the fields to keep
    // (a city's world is 40 million cells).
    if st.count == 0 && lakes.0.is_empty() && rivers.0.is_empty() && cenotes.0.is_empty() {
        *cx.state.get::<events::river::Settled>() = st;
        return;
    }
    st.settle(&mut cx.f, &lakes, &rivers, &cenotes);
    #[cfg(test)]
    for _ in 0..EXTRA_SETTLES.with(|e| e.get()) {
        st.settle(&mut cx.f, &lakes, &rivers, &cenotes);
    }
    *cx.state.get::<events::lake::Lakes>() = lakes;
    *cx.state.get::<events::river::Rivers>() = rivers;
    *cx.state.get::<events::cenote::Cenotes>() = cenotes;
    *cx.state.get::<events::river::Settled>() = st;
}

/// Run the chronicle's events in order (`events` sorted by year, `keys`
/// their `event_keys`), logging what each did and cost. The item keys of
/// everything they placed (`item_keys_for`).
///
/// Unless `late`, the water is settled before each settlement event
/// (`is_settlement`) that has any other event since the last settle (or no
/// settle yet) before it, and the event reads the settled water
/// (`Fields::settled`). With `late` it is settled once, after every event,
/// and every event reads the flagged channel, as before.
fn run_events(cx: &mut EventCtx, events: &[Event], keys: &[u32], world_seed: u32, late: bool, log: &mut Vec<String>) -> Result<Vec<u32>, String> {
    let mut item_keys: Vec<u32> = Vec::new();
    // Whether an event other than settlement has run since the last
    // settle, and whether settlement has run since.
    let (mut other_since, mut built_since) = (true, false);
    for (k, ev) in events.iter().enumerate() {
        let cause = (k + 1) as u16;
        if ev.cause.trim().is_empty() {
            cx.warnings.push(format!("event {k} ({}) has no cause", ev.kind));
        }
        let settlement = !late && is_settlement(ev.kind);
        if !late {
            if settlement && other_since {
                let t = std::time::Instant::now();
                settle_now(cx);
                log.push(format!("{:>6}  {:<10} {:>7.0} ms  water settled for the {} after it", ev.year, "settle", t.elapsed().as_secs_f32() * 1000.0, ev.kind));
                other_since = false;
            } else if !settlement && built_since {
                cx.state.get::<events::river::Settled>().mark_settlement(&cx.f);
                built_since = false;
            }
            if settlement {
                built_since = true;
            } else {
                other_since = true;
            }
        }
        // Read the settled water, if there is any water yet.
        cx.f.settled = settlement && cx.state.get::<events::river::Settled>().count > 0;
        // The world seed and the event's key (above).
        cx.year = ev.year;
        cx.cause = cause;
        cx.seed = hash32(world_seed ^ keys[k].wrapping_mul(0x9e37_79b9));
        let before = (cx.placed.len(), cx.items.len());
        let t_ev = std::time::Instant::now();
        let msg = ev.process.apply(cx).map_err(|e| format!("chronicle.json: event {} ({}, year {}): {e}", ev.index, ev.kind, ev.year))?;
        cx.f.settled = false;
        item_keys.extend(item_keys_for(keys[k], &cx.items[before.1.min(cx.items.len())..]));
        // What each event cost, so a world that takes a quarter of a minute
        // to build says which event spent it.
        let ms = t_ev.elapsed().as_secs_f32() * 1000.0;
        log.push(format!(
            "{:>6}  {:<10} {:>7.0} ms  {}{}",
            ev.year,
            ev.kind,
            ms,
            msg,
            if cx.placed.len() > before.0 || cx.items.len() > before.1 {
                format!(" [+{} structures, +{} items]", cx.placed.len() - before.0, cx.items.len() - before.1)
            } else {
                String::new()
            }
        ));
    }
    // The last settlement events' ground is theirs before anything after
    // the chronicle (the seam's blend) changes it.
    if !late && built_since {
        cx.state.get::<events::river::Settled>().mark_settlement(&cx.f);
    }
    Ok(item_keys)
}

/// The world's rock: formations by height (`strata`, `strata_level`), the
/// bedrock bands, and each neighbour's rock in this world's materials.
#[allow(clippy::type_complexity)]
fn rock_layers(def: &WorldDef, lib: &Library, edges: &[super::seam::Edge], warnings: &mut Vec<String>) -> (Vec<(Mat, f32)>, Vec<(Mat, f32)>, Vec<Mat>, Vec<super::fields::SeamRock>) {
    // Rock formations by height.
    let mut strata = Vec::new();
    for (name, base) in &def.strata {
        match lib.material(name) {
            Some(m) => strata.push((m, *base)),
            None => warnings.push(format!("world strata: unknown material {name}")),
        }
    }
    strata.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    let strata_level: Vec<Mat> = def.strata_level.iter().filter_map(|n| lib.material(n)).collect();

    // Bedrock bands.
    let total: f32 = def.rock.iter().map(|r| r.1).sum::<f32>().max(1e-6);
    let mut acc = 0.0;
    let mut rock = Vec::new();
    for (name, w) in &def.rock {
        acc += w / total;
        match lib.material(name) {
            Some(m) => rock.push((m, acc)),
            None => warnings.push(format!("world rock: unknown material {name}")),
        }
    }

    // Each neighbour's rock in this world's materials, for the cliffs near
    // the seam (`World::rock_near`). Left out where this world's library
    // lacks a material it names: half a neighbour's beds would be worse
    // than this world's own.
    let seam_rock: Vec<super::fields::SeamRock> = edges
        .iter()
        .filter_map(|e| {
            let mut strata = e.strata.iter().map(|(n, b)| Some((lib.material(n)?, *b))).collect::<Option<Vec<_>>>()?;
            strata.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
            let strata_level = e.strata_level.iter().map(|n| lib.material(n)).collect::<Option<Vec<_>>>()?;
            let total: f32 = e.rock.iter().map(|r| r.1).sum::<f32>().max(1e-6);
            let mut acc = 0.0;
            let rock = e
                .rock
                .iter()
                .map(|(n, w)| {
                    acc += w / total;
                    Some((lib.material(n)?, acc))
                })
                .collect::<Option<Vec<_>>>()?;
            Some(super::fields::SeamRock { side: e.side, rock, strata, strata_level, strata_swell: e.strata_swell })
        })
        .collect();
    (rock, strata, strata_level, seam_rock)
}

/// Build the world in folder `dir` with `lib`, meeting no neighbours.
pub fn build_world(dir: &Path, lib: Library) -> Result<World, String> {
    build_world_with(&crate::worldload::WorldFiles::at(dir), lib, &[])
}

/// `build_world`, meeting the neighbours' edges (`world/seam.rs`): the
/// strips are taken by the caller, from neighbours built first
/// (`worldload::edges_for`), since building one installs its own
/// material table.
pub fn build_world_with(files: &crate::worldload::WorldFiles, lib: Library, edges: &[super::seam::Edge]) -> Result<World, String> {
    let t0 = std::time::Instant::now();
    let dir = files.dir.as_path();
    let mut warnings = Vec::new();
    let def: WorldDef = crate::library::parse_known(files.world_json()?.clone(), |k| warnings.push(format!("world.json: unknown key {k}"))).map_err(|e| format!("world.json: {e}"))?;
    check_def(&def, &mut warnings);
    let mut chron = parse_chronicle(files.chronicle_json()?.clone(), &lib, &mut warnings)?;
    let mut log = Vec::new();
    let mut events = std::mem::take(&mut chron.events);
    events.sort_by_key(|e| e.year);
    let mut cx = EventCtx::new(&lib, &chron.places, dir, Fields::new(def.size_m, def.sea_level_m), warnings);
    cx.noise_at = Vec2::from(def.noise_at);
    // A race track (world.json `race.track`): read now so events can place
    // things by lap distance, stamped after the chronicle (race_track.rs).
    let track = match def.race.as_ref().and_then(|r| r.track.as_deref()) {
        Some(file) => match race_track::load(dir, file) {
            Ok(t) => {
                cx.track = Some(race_track::TrackLine::of(&t));
                Some(t)
            }
            Err(e) => {
                cx.warnings.push(e);
                None
            }
        },
        None => None,
    };
    let keys = event_keys(events.iter().map(|e| (e.kind, e.year, e.seed, e.late)), def.seeds_v1());
    // With a tide the rivers run on across the flats it uncovers, down to low
    // water (river.rs `extend_to_low`). Set before the events, which may
    // settle the water; no event reads it.
    if let Some(t) = def.tide {
        cx.f.low_water = def.sea_level_m - t.range.max(0.0);
    }
    // VG_SETTLE_LATE=1: the water settles once, after every event, and
    // settlement reads the flagged channel, as before settlement was built
    // on settled water.
    let late = lur_base::knob::VG_SETTLE_LATE.on();
    let item_keys = run_events(&mut cx, &events, &keys, def.seed, late, &mut log)?;
    // What a river carved after it was built ran away with (`river::sweep`).
    log.extend(events::river::remove_swept(&mut cx));
    // The stages after the chronicle, timed the same way the events are: on a
    // big world most of the build is here, not in the events.
    let mut stages: Vec<(&str, f32)> = Vec::new();
    let mut stage = {
        let mut last = std::time::Instant::now();
        move |name: &'static str, into: &mut Vec<(&'static str, f32)>| {
            into.push((name, last.elapsed().as_secs_f32() * 1000.0));
            last = std::time::Instant::now();
        }
    };
    // The land along each neighbour's edge, blended to meet it.
    for (side, nb) in def.neighbours.list() {
        if !edges.iter().any(|e| e.side == side) {
            log.push(format!("  seam  built without its {} neighbour ({}): the edge is left as the chronicle made it", side.name(), nb.world));
        }
    }
    let misses = super::seam::blend_all(&mut cx.f, &lib, edges, hash32(def.seed ^ 0x5ea3));
    for (e, m) in edges.iter().zip(misses) {
        log.push(format!(
            "  seam  {} edge against {}: before blending the land missed by {:.2} m at worst, {:.2} m on average; sea and land disagreed on {} of {} cells",
            e.side.name(),
            e.world,
            m.max_step,
            m.mean_step,
            m.coast_cells,
            m.cells
        ));
    }
    // A spawn on land the generator shaped is given by name (`spawn_at`).
    let spawn_at = match &def.spawn_at {
        Some(p) => Some((cx.pos(p).map_err(|e| format!("world.json spawn_at: {e}"))?, cx.turn(p))),
        None => None,
    };
    if late {
        let rivers = cx.state.take::<events::river::Rivers>();
        let lakes = cx.state.take::<events::lake::Lakes>();
        events::river::settle_water(&mut cx.f, &lakes, &rivers);
        let cenotes = cx.state.take::<events::cenote::Cenotes>();
        events::cenote::settle(&mut cx.f, &cenotes);
    } else {
        // Once more after the last event, over everything since the last
        // settle; settlement's ground is left as it was built.
        settle_now(&mut cx);
        // Its copies of the fields are not needed past here.
        drop(cx.state.take::<events::river::Settled>());
    }
    // Rivers were carved just now, after the blend: lay each crossing onto
    // the neighbour's channel.
    for (e, k) in edges.iter().zip(super::seam::stitch(&mut cx.f, edges)) {
        if k > 0 {
            log.push(format!("  seam  {k} cells of river crossing laid onto {}'s over the {} edge", e.world, e.side.name()));
        }
    }
    stage("water settling", &mut stages);
    // Every bridge, and each town's streets and buildings, measured against
    // the water's final shape (crossing.rs): notes, not warnings.
    let world_name = dir.file_name().map_or_else(|| def.name.clone(), |n| n.to_string_lossy().into_owned());
    let tubes = cx.state.get::<events::lava_tube::Tubes>().0.clone();
    log.extend(super::crossing::audit(&mut cx, &world_name, &tubes));
    // Where each plan 2 town's roads out lead (`town::exits`).
    log.extend(events::town::check_exits(&mut cx));
    stage("bridge audit", &mut stages);
    // The race track over all of it: whatever the world did, the road and
    // its corridor are the track's.
    if let Some(t) = &track {
        cx.year = i32::MAX;
        cx.cause = (events.len() + 1).min(u16::MAX as usize) as u16;
        cx.seed = hash32(def.seed ^ 0x7ac4_0001);
        let world_placed = cx.placed.len();
        let t_ev = std::time::Instant::now();
        let msg = race_track::stamp(&mut cx, t, world_placed).map_err(|e| format!("track.json: {e}"))?;
        log.push(format!("{:>6}  {:<10} {:>7.0} ms  {msg}", "last", "track", t_ev.elapsed().as_secs_f32() * 1000.0));
        stage("track", &mut stages);
    }
    cx.f.derive();
    for e in edges {
        super::seam::fix_distances(&mut cx.f, e);
    }
    if let Some(t) = def.tide {
        cx.f.start_tide(t.range);
        if t.range > 0.0 && !cx.f.tide.on() {
            cx.warnings.push("world.json: a tide, but no open sea reaches the edge of the map, so the water stays still".to_string());
        }
        if t.period_h < 1.0 {
            cx.warnings.push(format!("world.json: tide period_h is {}; an hour is the least", t.period_h));
        }
    }
    if let Some(s) = def.surf {
        cx.f.shore = crate::world::surf::Shore::build(&cx.f, &s, crate::world::drawn::HEIGHTS_N as usize);
    }
    stage("fields derive", &mut stages);
    let mut cx_when = std::mem::take(&mut cx.when);
    let EventCtx {
        state,
        mut f,
        shapes: world_shapes,
        placed,
        items,
        pois,
        areas,
        signs,
        lamps,
        vents,
        mut warnings,
        ..
    } = cx;

    // Biomes. A cell holds one as a byte, so a 257th would come out as the first.
    if lib.biomes.len() > 256 {
        return Err(format!("{} biomes, and a world can hold 256: list its own in world.json `biomes`", lib.biomes.len()));
    }
    let biome_default = lib.biome(&def.default_biome).ok_or(format!("default biome {} not in the library", def.default_biome))?;
    let seabed = def.seabed_biome.as_ref().and_then(|b| lib.biome(b));
    // The world's own biome list; without one every library biome competes.
    let allowed: Vec<bool> = match &def.biomes {
        Some(list) => {
            for n in list {
                if lib.biome(n).is_none() {
                    warnings.push(format!("world biomes: unknown biome {n}"));
                }
            }
            if !list.contains(&def.default_biome) {
                warnings.push(format!("world biomes: the default biome {} is not in the list", def.default_biome));
            }
            for b in lib.biomes.iter().filter(|b| b.is_abstract && list.contains(&b.name)) {
                warnings.push(format!("world biomes: {} is abstract, a parent that is never placed", b.name));
            }
            lib.biomes.iter().map(|b| list.contains(&b.name) && !b.is_abstract).collect()
        }
        None => lib.biomes.iter().map(|b| !b.is_abstract).collect(),
    };
    classify::classify(&mut f, &lib, biome_default, seabed, &allowed);
    for e in edges {
        let k = super::seam::hand_over_biomes(&mut f, &lib, e, hash32(def.seed ^ 0xb10e));
        log.push(format!("  seam  {k} cells take {}'s biomes over the {} edge", e.world, e.side.name()));
    }
    stage("biome classify", &mut stages);
    let biome_mats: Vec<BiomeMats> = lib
        .biomes
        .iter()
        .map(|b| BiomeMats {
            surface: lib.material(&b.surface).unwrap_or(1),
            subsurface: lib.material(&b.subsurface).unwrap_or(2),
            rock: b.rock.as_ref().and_then(|r| lib.material(r)).unwrap_or(0),
            fringe: b.fringe.max(0.0),
            far: b.far_cover.as_ref().map(|c| FarCard::new(c, lib.material(&b.surface).unwrap_or(1), |n| lib.material(n))),
        })
        .collect();

    let (rock, strata, strata_level, seam_rock) = rock_layers(&def, &lib, edges, &mut warnings);

    // This world's own grading, if it has any (library::WorldLook); the
    // renderer puts it over each style's look when the world is shown.
    let (look, look_problems) = crate::library::load_world_look(dir);
    warnings.extend(look_problems);

    let doors = lib.materials.iter().filter(|m| m.is_door()).filter_map(|m| lib.material(&m.name)).collect();
    let mut world = World {
        doors,
        towns: Vec::new(),
        spawn: Vec3::ZERO,
        spawn_yaw: 0.0,
        def,
        look,
        dir: dir.to_path_buf(),
        lib,
        f,
        shapes: world_shapes,
        placed,
        placed_grid: HashMap::default(),
        trees: Vec::new(),
        tree_grid: HashMap::default(),
        items,
        item_keys,
        pois,
        areas,
        signs,
        lamps,
        glows: Vec::new(),
        cave_lights: Vec::new(),
        cave_mouths: Vec::new(),
        beacons: Vec::new(),
        vents,
        biome_mats,
        rock,
        strata,
        strata_level,
        seam_rock,
        tubes: Vec::new(),
        caves: Vec::new(),
        towers: Vec::new(),
        bones: Default::default(),
        growths: Vec::new(),
        when: std::mem::take(&mut cx_when),
        shown: Vec::new(),
        standing: Vec::new(),
        city: Default::default(),
        ribbons: Default::default(),
        circuits: Vec::new(),
        cloth: Default::default(),
        roosts: Vec::new(),
        survey: None,
        site: None,
        realm_swaps: Vec::new(),
        realm_mist: Vec::new(),
        log,
        warnings,
        build_ms: 0.0,
    };
    // What the events kept between them: tunnels, towers, bones, a city,
    // ribbons and the rest (`EventState::finish`).
    state.finish(&mut world);
    if !world.caves.is_empty() {
        let n = world.tubes.iter().filter(|t| t.cave != 0).count();
        let kinds: Vec<&str> = world.caves.iter().map(|c| c.name.as_str()).collect();
        world.log.push(format!("caves: {n} tube segments of {} ({})", kinds.len(), kinds.join(", ")));
    }
    stage("world assembly", &mut stages);
    flora::reseat_features(&mut world);
    flora::place_features(&mut world);
    stage("features", &mut stages);
    // Decay and gravity, once per structure, before the vines look for walls.
    let maps: Vec<_> = world.placed.iter().map(|p| super::gen::standing_map(&world, p)).collect();
    let (fell, rebuilt, from) = maps.iter().fold((0, 0, 0), |(n, r, k), m| (n + m.1, r + m.2, k + (m.1 + m.2 > 0) as usize));
    if fell + rebuilt > 0 {
        world
            .log
            .push(format!("gravity: {fell} voxels fell and {rebuilt} were put back to hold up the rest, in {from} decayed structures"));
    }
    world.standing = maps.into_iter().map(|m| m.0).collect();
    stage("decay and gravity", &mut stages);
    world.site = Some(super::site::Site::build(&world));
    world.realm_looks();
    stage("site fields", &mut stages);
    flora::place_plants(&mut world);
    for e in edges {
        let gone = super::seam::clear_trees(&mut world.trees, e);
        if gone > 0 {
            world.log.push(format!("  seam  {gone} trees taken out of {}'s crowns along the {} edge", e.world, e.side.name()));
        }
    }
    stage("plants", &mut stages);
    // City street trees, at the positions the import gave. Growing one is
    // pure -- the library, a spot and a seed in, a tree out -- and a city has
    // ninety thousand of them, so they are grown in bands across the
    // machine's cores. Which tree goes where is still decided here, in order,
    // so the world comes out the same whatever the band split.
    world.city.index();
    let planted: Vec<(usize, usize, Vec2)> = {
        let mut out = Vec::new();
        for (k, (p, name)) in std::mem::take(&mut world.city.trees).into_iter().enumerate() {
            if world.city.under_deck(p, 6.0) || world.city.near_building(p, 2.0) {
                continue;
            }
            match world.lib.plant(&name) {
                Some(pi) => out.push((k, pi, p)),
                None => world.warnings.push(format!("city tree: unknown plant {name}")),
            }
        }
        out
    };
    {
        let threads = crate::world::fields::build_threads();
        let per = planted.len().div_ceil(threads).max(1);
        let (lib, def, f) = (&world.lib, &world.def, &world.f);
        let mut grown: Vec<Vec<super::gen::Tree>> = Vec::new();
        std::thread::scope(|sc| {
            let mut handles = Vec::new();
            for band in planted.chunks(per) {
                handles.push(sc.spawn(move || {
                    band.iter()
                        .map(|&(k, pi, p)| {
                            let base = Vec3::new(p.x, f.height(p.x, p.y) - 0.1, p.y);
                            flora::grow(
                                lib,
                                &lib.plants[pi],
                                base,
                                hash32(def.seed ^ 0x7bee ^ (k as u32).wrapping_mul(0x9e37_79b9)),
                                flora::coat_at(lib, pi, None, p.x, p.y, def.seed),
                            )
                        })
                        .collect::<Vec<_>>()
                }));
            }
            grown = handles.into_iter().map(|h| h.join().expect("a band of city trees")).collect();
        });
        world.trees.extend(grown.into_iter().flatten());
    }
    stage("city trees", &mut stages);
    flora::place_collectibles(&mut world);
    stage("collectibles", &mut stages);
    world.shown = (0..world.placed.len()).map(|_| std::sync::atomic::AtomicBool::new(true)).collect();
    // Spawn: where the world says, else the first settlement or the centre.
    let sp = spawn_at.map(|s| s.0).or(world.def.spawn.map(|s| Vec2::new(s[0], s[1]))).unwrap_or(Vec2::splat(world.def.size_m * 0.5));
    world.spawn = Vec3::new(sp.x, world.f.height(sp.x, sp.y) + world.def.spawn_up, sp.y);
    // Yaw 0 looks north and turns toward the west as it grows: yaw = -bearing.
    world.spawn_yaw = -(world.def.spawn_bearing + 90.0 * spawn_at.map_or(0, |s| s.1) as f32).to_radians();
    world.index();
    (world.glows, world.beacons) = super::glow::lights(&world);
    let halls: Vec<_> = world.city.buildings.iter().flat_map(super::city::hall_lights).collect();
    world.lamps.extend(halls.into_iter().map(|(pos, reach)| super::fields::WorldLamp { pos, reach, colour: [1.0, 0.62, 0.32], strength: 1.7, after_dark: false }));
    let doors: Vec<_> = world.city.buildings.iter().filter_map(super::city::door_lamp).collect();
    world.lamps.extend(doors.into_iter().map(|pos| super::fields::WorldLamp { pos, reach: 7.0, colour: [1.0, 0.6, 0.28], strength: 0.9, after_dark: true }));
    world.cave_lights = super::glow::lining_lights(&world);
    world.cave_mouths = super::cave::mouths(&world.tubes);
    if !world.cave_lights.is_empty() {
        world.log.push(format!("  cave lights: {} from glowing linings", world.cave_lights.len()));
    }
    if !world.glows.is_empty() || !world.beacons.is_empty() {
        world.log.push(format!("  night lights: {} from glowing things, {} beacons", world.glows.len(), world.beacons.len()));
    }
    stage("night lights", &mut stages);
    for (name, ms) in stages {
        if ms >= 1.0 {
            world.log.push(format!("        {name:<18} {ms:>7.0} ms"));
        }
    }
    world.build_ms = t0.elapsed().as_secs_f32() * 1000.0;
    Ok(world)
}

#[cfg(test)]
mod key_tests {
    use super::event_keys;

    /// What a chronicle hands `event_keys`: kind, year, and the seed the event
    /// asked for, if any.
    const RIVER: &str = "river";

    fn keys(rows: &[(&'static str, i32, Option<u32>)], v1: bool) -> Vec<u32> {
        event_keys(rows.iter().map(|&(k, y, s)| (k, y, s, false)), v1)
    }

    /// Under the first scheme a late event takes no place in the count, so
    /// the events after it keep their keys.
    #[test]
    fn a_late_event_moves_nothing_under_the_first_scheme() {
        let before = [("landmass", -9000, None, false), (RIVER, -3000, None, false), ("lake", -500, None, false)];
        let after = [("landmass", -9000, None, false), ("mesa", -4000, None, true), (RIVER, -3000, None, false), ("lake", -500, None, false)];
        let (a, b) = (event_keys(before.iter().copied(), true), event_keys(after.iter().copied(), true));
        assert_eq!((a[0], a[1], a[2]), (b[0], b[2], b[3]));
        assert!(![1, 2, 3].contains(&b[1]), "the late event took a place in the count");
    }

    /// Adding an event to the middle of a chronicle leaves every other
    /// event's seed where it was, which is the whole point of the second
    /// scheme: a new event should change what it does, not the world around
    /// it.
    #[test]
    fn an_event_added_in_the_middle_moves_nothing_else() {
        let before = [("landmass", -9000, None), (RIVER, -3000, None), ("lake", -500, None)];
        let after = [("landmass", -9000, None), ("mesa", -4000, None), (RIVER, -3000, None), ("lake", -500, None)];
        let (a, b) = (keys(&before, false), keys(&after, false));
        assert_eq!(a[0], b[0], "the landmass moved");
        assert_eq!(a[1], b[2], "the river moved");
        assert_eq!(a[2], b[3], "the lake moved");
        // And under the first scheme it moved everything after it, which is
        // why the worlds already made are pinned to it.
        let (a, b) = (keys(&before, true), keys(&after, true));
        assert_eq!(a[1], 2);
        assert_eq!(b[2], 3, "the first scheme counts places, not events");
    }

    /// Two events of the same kind in the same year still get their own
    /// seeds, in the order the chronicle sorted them into.
    #[test]
    fn events_of_a_kind_in_a_year_differ() {
        let k = keys(&[("bloom", -30, None), ("bloom", -30, None), ("bloom", -30, None)], false);
        assert_ne!(k[0], k[1]);
        assert_ne!(k[1], k[2]);
        assert_ne!(k[0], k[2]);
    }

    /// An event that names its own seed gets it, whichever scheme is in use.
    #[test]
    fn a_named_seed_wins() {
        for v1 in [false, true] {
            assert_eq!(keys(&[(RIVER, 0, Some(77))], v1), vec![77]);
        }
    }

    /// The kind and the year both tell events apart.
    #[test]
    fn kind_and_year_both_count() {
        let a = keys(&[(RIVER, -3000, None)], false)[0];
        assert_ne!(a, keys(&[("lake", -3000, None)], false)[0]);
        assert_ne!(a, keys(&[(RIVER, -2999, None)], false)[0]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::fields::Item;

    fn item(kind: &str, x: f32) -> Item {
        Item {
            kind: kind.into(),
            pos: Vec3::new(x, 0.0, 0.0),
            size: 1.0,
            cause: 1,
            surface: true,
        }
    }

    /// Built with the water settled three more times after every settle,
    /// two small worlds with rivers, lakes, falls and settlement come out as
    /// they do built normally.
    #[test]
    fn settling_again_changes_no_world() {
        let root = crate::library::data_root();
        let (base, _) = crate::library::Library::load(&root);
        for name in ["hemlow_lanes", "cinderhorn_falls"] {
            let files = crate::worldload::WorldFiles::at(&root.join("worlds").join(name));
            let build = |extra: u32| {
                EXTRA_SETTLES.with(|e| e.set(extra));
                let (lib, _) = crate::worldload::for_world(base.clone(), &root.join("library"), &files, false);
                let w = build_world_with(&files, lib, &[]).unwrap_or_else(|e| panic!("{name}: {e}"));
                EXTRA_SETTLES.with(|e| e.set(0));
                w
            };
            let (a, b) = (build(0), build(3));
            assert!(a.log.iter().any(|l| l.contains("water settled for the")), "{name}: the water was never settled before settlement");
            assert!(!a.f.inland.is_empty(), "{name}: no water");
            let worst = a.f.h.iter().zip(&b.f.h).map(|(x, y)| (x - y).abs()).fold(0.0f32, f32::max);
            assert!(worst <= 1e-3, "{name}: heights moved by {worst} m");
            assert_eq!(a.f.inland.len(), b.f.inland.len(), "{name}: water cells");
            for (i, w) in &a.f.inland {
                let o = b.f.inland.get(i).unwrap_or_else(|| panic!("{name}: no water at {i}"));
                assert!((w.level - o.level).abs() <= 1e-3, "{name}: level at {i}: {} then {}", w.level, o.level);
            }
        }
    }

    /// A find keeps its key when it moves, and when another kind of thing
    /// is added to the same event before it.
    #[test]
    fn item_keys_survive_moves_and_other_kinds() {
        let a = item_keys_for(7, &[item("skystone", 1.0), item("skystone", 2.0)]);
        let moved = item_keys_for(7, &[item("skystone", 40.0), item("skystone", 2.0)]);
        let more = item_keys_for(7, &[item("cache", 0.0), item("skystone", 1.0), item("skystone", 2.0)]);
        assert_eq!(a, moved);
        assert_eq!(a[..], more[1..]);
        assert_ne!(a[0], a[1]);
        assert_ne!(a, item_keys_for(8, &[item("skystone", 1.0), item("skystone", 2.0)]));
        assert!(a.iter().all(|&k| k <= i32::MAX as u32));
    }
}
