//! Finding a world's folder, loading the library for it and building it.
//! worldmodels.rs makes its creatures and moving parts, and launch.rs lists
//! the worlds and what can be played on them.

use crate::library::{self, Library};
use crate::world::chronicle;
use crate::world::fields::World;
use std::sync::Mutex;

/// The world to play, set from `--world` before the game starts and by the world
/// selector (L). "random" plays the noise-generated random island; a world that
/// fails to load is an error (shown under the title menu), never a fallback.
static WORLD: Mutex<Option<String>> = Mutex::new(None);

pub const DEFAULT_WORLD: &str = "glassfall";

pub fn selected() -> String {
    WORLD.lock().unwrap().clone().unwrap_or_else(|| DEFAULT_WORLD.to_string())
}

pub fn select(name: &str) {
    *WORLD.lock().unwrap() = Some(name.to_string());
}

/// Where world folders live, in lookup order: `worlds/` is published with the
/// game, `local/worlds/` holds worlds kept out of the repository (git ignores
/// `local/`). A name in both resolves to `worlds/`.
pub const WORLD_DIRS: [&str; 2] = ["worlds", "local/worlds"];

/// The folder of a world by name: the first of `WORLD_DIRS` that has it, or
/// `worlds/<name>` when none does (so errors name the usual place).
pub fn world_dir(name: &str) -> std::path::PathBuf {
    let root = library::data_root();
    WORLD_DIRS
        .iter()
        .map(|d| root.join(d).join(name))
        .find(|p| p.join("chronicle.json").exists())
        .unwrap_or_else(|| root.join("worlds").join(name))
}

/// Every world folder with a chronicle, in no order.
pub fn folders() -> Vec<String> {
    let root = library::data_root();
    WORLD_DIRS
        .iter()
        .filter_map(|d| std::fs::read_dir(root.join(d)).ok())
        .flat_map(|rd| {
            rd.filter_map(|e| e.ok())
                .filter(|e| e.path().join("chronicle.json").exists())
                .filter_map(|e| e.file_name().into_string().ok())
        })
        .collect()
}

/// Load the library alone, with every material counted as reached, and
/// install its materials unless a world's are installed already (the
/// renderer needs a table before any world loads; a world's own one wins).
pub fn library() -> (Library, Vec<String>) {
    let (lib, errors) = Library::load(&library::data_root());
    if !crate::world::matlib::installed() {
        crate::world::matlib::install(&lib);
    }
    (lib, errors)
}

/// Load the library with material ids for world `name` (`reach`) and install
/// them. Reached materials that found no id are reported as errors.
pub fn library_for(name: &str) -> (Library, Vec<String>) {
    let (mut lib, errors) = whole_library_for(name);
    if let Some(mine) = held_biomes(&world_dir(name)) {
        lib.keep_biomes(&mine);
    }
    (lib, errors)
}

/// The biomes world `dir`'s library holds: its own (`biomes_of`) and those
/// of the neighbours it names in world.json, whose biomes carry over its
/// edges (`seam::hand_over_biomes`). None when it lists none (all of them).
pub fn held_biomes(dir: &std::path::Path) -> Option<std::collections::HashSet<String>> {
    let mut out = biomes_of(dir)?;
    let world = std::fs::read_to_string(dir.join("world.json")).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok());
    if let Some(nb) = world.as_ref().and_then(|w| w.get("neighbours")).and_then(|v| v.as_object()) {
        for side in nb.values() {
            let Some(name) = side.get("world").and_then(|w| w.as_str()) else { continue };
            out.extend(biomes_of(&world_dir(name)).unwrap_or_default());
        }
    }
    Some(out)
}

/// The biomes world `dir` can use: its `biomes` list, its default and seabed
/// biomes, and any its chronicle pins (a tower's `biome`). None when it has
/// no world.json or lists no biomes, which means all of them. Being here
/// doesn't let a biome compete for cells: only the list does that.
pub fn biomes_of(dir: &std::path::Path) -> Option<std::collections::HashSet<String>> {
    use serde_json::Value;
    fn pinned(v: &Value, out: &mut std::collections::HashSet<String>) {
        match v {
            Value::Object(o) => {
                out.extend(o.get("biome").and_then(|b| b.as_str()).map(String::from));
                o.values().for_each(|x| pinned(x, out));
            }
            Value::Array(a) => a.iter().for_each(|x| pinned(x, out)),
            _ => {}
        }
    }
    let read = |f: &str| std::fs::read_to_string(dir.join(f)).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok());
    let world = read("world.json")?;
    let mut out: std::collections::HashSet<String> = world.get("biomes")?.as_array()?.iter().filter_map(|b| b.as_str()).map(String::from).collect();
    out.extend(["default_biome", "seabed_biome"].iter().filter_map(|k| world.get(*k)?.as_str()).map(String::from));
    if let Some(c) = read("chronicle.json") {
        pinned(&c, &mut out);
    }
    Some(out)
}

/// `library_for` with every biome still in it, for checking the library
/// itself (`--validate`).
pub fn whole_library_for(name: &str) -> (Library, Vec<String>) {
    let root = library::data_root();
    let (mut lib, mut errors) = Library::load(&root);
    let dir = world_dir(name);
    errors.extend(lib.add_own_structures(&dir.join("structures")));
    // The noise island has no chronicle, and draws nothing out of the
    // library: its ground is the built-in stone, dirt, sand and snow and its
    // trees the built-in bark and leaves. It reaches what the engine names
    // in code, as any world does, and nothing else (`reach` starts from
    // ENGINE_MATERIALS, and finds no world.json or chronicle.json to add to
    // it), which leaves its ids free for the woods' grain copies.
    let mut r = reach(&root.join("library"), &dir, &lib);
    lib.reach_coats(&mut r);
    lib.ghost_twins(&lamp_posts(&dir), &mut r);
    for m in lib.assign_ids(Some(r)) {
        errors.push(format!("material {m}: no voxel id left in world {name} (it reaches more than {} materials with their grain copies)", crate::world::matlib::LIB_IDS.len()));
    }
    errors.extend(round_edges_for_world(&dir, &mut lib));
    crate::world::matlib::install(&lib);
    (lib, errors)
}

/// The materials a world's race lamps stand on (`circuit::light_road`): its
/// track.json gate's post and any circuit event's, or the default post when
/// they name none. Empty for a world with no track and no circuit. Each gets
/// a passable copy (`Library::ghost_twins`) so karts drive through the posts.
pub(crate) fn lamp_posts(dir: &std::path::Path) -> Vec<String> {
    use crate::world::chronicle::LAMP_POST;
    use serde_json::Value;
    fn circuits(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::Object(o) => {
                if o.get("event").and_then(|e| e.as_str()) == Some("circuit") {
                    out.push(o.get("gate").and_then(|g| g.get("post")).and_then(|p| p.as_str()).unwrap_or(LAMP_POST).to_string());
                }
                o.values().for_each(|x| circuits(x, out));
            }
            Value::Array(a) => a.iter().for_each(|x| circuits(x, out)),
            _ => {}
        }
    }
    let read = |f: &str| std::fs::read_to_string(dir.join(f)).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok());
    let mut out = Vec::new();
    if let Some(t) = read("track.json") {
        out.push(t.get("gate").and_then(|g| g.get("post")).and_then(|p| p.as_str()).unwrap_or(LAMP_POST).to_string());
        // The props a kart smashes through are passable too: the race
        // clears them as a kart reaches them (race_track.rs).
        if let Some(Value::Array(a)) = t.get("smash") {
            out.extend(a.iter().filter_map(|s| s.get("mat").and_then(|m| m.as_str()).map(str::to_string)));
        }
    }
    if let Some(c) = read("chronicle.json") {
        circuits(&c, &mut out);
    }
    out.sort();
    out.dedup();
    out
}

/// Bevel the materials a world's `round_edges` list names (see
/// `WorldDef::round_edges`), for this world's table only. Ground slopes are
/// turned off for them: a rounded corner with sloped ground near it stays
/// square. Returns an error for each name the library doesn't have.
pub(crate) fn round_edges_for_world(dir: &std::path::Path, lib: &mut Library) -> Vec<String> {
    let Some(names) = std::fs::read_to_string(dir.join("world.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.get("round_edges").cloned())
    else {
        return Vec::new();
    };
    let names: Vec<String> = serde_json::from_value(names).unwrap_or_default();
    let mut errors = Vec::new();
    for n in names {
        match lib.materials.iter_mut().find(|m| m.name == n) {
            Some(m) => {
                m.bevel_steps = true;
                m.smooth = false;
            }
            None => errors.push(format!("world.json round_edges: no material {n}")),
        }
    }
    errors
}

/// Library materials the engine names in code, reached by every world.
pub const ENGINE_MATERIALS: [&str; 21] = [
    "dry_bunchgrass",
    "mossy_stone",
    "basalt",
    "tuff",
    "brick_brown",
    "bridge_steel",
    "concrete",
    "door_black",
    "door_blue",
    "door_green",
    "door_red",
    "door_wood",
    "door_yellow",
    "fieldstone",
    "window_glass",
    "pavement",
    "road_asphalt",
    "sludge",
    // The colour an autumn vine's leaf cards take (mesh/sprites.rs).
    "maple_red",
    // The colour of the leaf cards along an ocotillo's canes (mesh/sprites.rs).
    "ocotillo_leaves",
    // The water a kart course's water zones fall back on (race/mod.rs).
    "river_water",
];

/// Every library name world `dir` can reach: any string in its world.json
/// and chronicle.json that names a library entry, then any string in those
/// entries' files, and so on (a biome's plants, a plant's bark, a structure's
/// slots, a sign style's post, the parent a plant names by `like`), and any string in a
/// .json data file the world names (a city import). The biomes are the
/// world's own (`biomes_of`; all of them when it lists none), read after
/// `like` is merged in. Names the engine holds in code come four
/// ways: `KART_BLOCKS` for a world with a race, `ENGINE_MATERIALS` for every world, `chronicle::event_defaults` for
/// what an event falls back on, and a city kit's own defaults. Over-counting
/// only costs ids; a material missed gets no id and is not drawn.
pub fn reach(lib_dir: &std::path::Path, dir: &std::path::Path, lib: &Library) -> std::collections::HashSet<String> {
    use serde_json::Value;
    fn strings(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::String(s) => out.push(s.clone()),
            Value::Array(a) => a.iter().for_each(|x| strings(x, out)),
            // A biome's `habitat` and any entry's `realms` name library
            // habitats and realms, which name no materials, and some share
            // a name with a biome (`beach`, `bloom`), which would reach that
            // biome's materials.
            Value::Object(o) => o.iter().filter(|(k, _)| !matches!(k.as_str(), "habitat" | "realms")).for_each(|(_, x)| strings(x, out)),
            _ => {}
        }
    }
    let read = |p: std::path::PathBuf| std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok());
    let mut todo: Vec<String> = ENGINE_MATERIALS.iter().map(|s| s.to_string()).collect();
    let world = read(dir.join("world.json")).unwrap_or(Value::Null);
    strings(&world, &mut todo);
    // The platforms the shooter stamps under its pads are named by no file:
    // they follow from each pad's kind and gun (`PickupDef::pad_material`).
    if let Some(Value::Array(pads)) = world.get("shooter").and_then(|s| s.get("pickups")) {
        for p in pads {
            if let Ok(p) = serde_json::from_value::<crate::world::fields::PickupDef>(p.clone()) {
                todo.extend(p.pad_material());
            }
        }
    }
    if let Some(c) = read(dir.join("chronicle.json")) {
        strings(&c, &mut todo);
        // What each event falls back on for the fields it leaves out is
        // named in code, not in the file.
        for e in c.get("events").and_then(|e| e.as_array()).into_iter().flatten() {
            todo.extend(chronicle::event_defaults(e, lib).into_iter().map(String::from));
        }
    }
    // The same for a race track (world.json `race.track`).
    if world.get("race").and_then(|r| r.get("track")).is_some_and(|t| !t.is_null()) {
        todo.extend(chronicle::race_track::DEFAULTS.map(String::from));
    }
    // The blocks a race's karts drop are named in code.
    if world.get("race").is_some_and(|r| !r.is_null()) {
        todo.extend(crate::defs::kart::KART_BLOCKS.map(String::from));
    }
    // A world that lists no biomes may use any of them. The noise island
    // has no world.json at all and uses none: its ground is the built-in
    // stone, dirt, sand and snow, and its trees the built-in bark and
    // leaves, so reaching every biome there only ate the ids the grain
    // copies want.
    if !world.is_null() && world.get("biomes").is_none() {
        todo.extend(lib.biomes.iter().map(|b| b.name.clone()));
    }
    // A world that draws realm looks reaches the ground its realms turn
    // ground into (`RealmDef::ground`).
    if world.get("realm_looks").and_then(|v| v.as_bool()) == Some(true) {
        for r in &lib.realms {
            todo.extend(r.ground.values().cloned());
        }
    }
    // A world may hand an event a data file of its own (a city import's
    // `city.json`), and the materials its buildings, streets and trees name
    // appear nowhere else. Read any .json the world or chronicle names,
    // relative to the world folder, so those names reach too.
    for f in todo.clone() {
        if f.ends_with(".json") {
            if let Some(v) = read(dir.join(&f)) {
                strings(&v, &mut todo);
            }
        }
    }
    // The kinds whose files can name materials or other entries.
    let kinds = ["plants", "structures", "signs", "kits", "cities"];
    // Its neighbours' biomes too: at a seam theirs carry over into this
    // world (`seam::hand_over_biomes`).
    let mine = held_biomes(dir);
    if let (Some(all), Some(own)) = (&mine, biomes_of(dir)) {
        todo.extend(all.difference(&own).cloned());
    }
    let mut seen = std::collections::HashSet::new();
    while let Some(n) = todo.pop() {
        if !seen.insert(n.clone()) {
            continue;
        }
        // A city kit's roles have defaults its file may leave out.
        if let Some(kit) = lib.city_kit(&n) {
            todo.extend(kit.names().cloned());
        }
        // Only this world's own biomes, as they are after `like`. Any other
        // name that happens to be a biome's (a town called Harlow) reaches
        // nothing.
        if let Some(b) = lib.biome_json.get(&n).filter(|_| mine.as_ref().is_none_or(|m| m.contains(&n))) {
            strings(b, &mut todo);
        }
        // A plant as it is after `like`, so the parent's own materials,
        // which a child may have replaced, are not reached through it.
        if let Some(p) = lib.plant_json.get(&n) {
            strings(p, &mut todo);
        }
        for k in kinds {
            if k == "plants" && lib.plant_json.contains_key(&n) {
                continue;
            }
            let p = lib_dir.join(k).join(format!("{n}.json"));
            if let Some(v) = read(p) {
                strings(&v, &mut todo);
            }
        }
        // A structure the world keeps in its own folder (`add_own_structures`).
        if let Some(v) = read(dir.join("structures").join(format!("{n}.json"))) {
            strings(&v, &mut todo);
        }
    }
    seen
}

/// The neighbours a world names in its world.json (`world/seam.rs`), each
/// built on its own with its own library, so their edges can be taken. Call
/// this before `library_for(name)`: building a neighbour installs the
/// neighbour's material table, and the world's own must be installed last.
/// A neighbour that fails to build is reported and left out.
pub fn neighbours_of(name: &str) -> (Vec<(crate::world::seam::Side, f32, World)>, Vec<String>) {
    let dir = world_dir(name);
    let def = std::fs::read_to_string(dir.join("world.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.get("neighbours").cloned())
        .and_then(|v| serde_json::from_value::<crate::world::seam::Neighbours>(v).ok())
        .unwrap_or_default();
    let (mut out, mut problems) = (Vec::new(), Vec::new());
    for (side, nb) in def.list() {
        match built(&nb.world) {
            Ok(w) => out.push((side, nb.offset, w)),
            Err(e) => problems.push(format!("neighbour {} ({}): {e}", nb.world, side.name())),
        }
    }
    (out, problems)
}

std::thread_local! {
    /// The worlds `built` is in the middle of on this thread, so a loop of
    /// neighbours is reported rather than recursing for ever.
    static BUILDING: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// World `name` as it builds, its seams met: read from the build cache
/// (world/cache.rs) when the cache holds this build, else built against its
/// neighbours (themselves from the cache when they can be) and written to the
/// cache. Leaves `name`'s own material table installed. No survey.
pub fn built(name: &str) -> Result<World, String> {
    use crate::world::cache;
    let dir = world_dir(name);
    if !dir.join("chronicle.json").exists() {
        return Err(format!("no world at {}", dir.display()));
    }
    if BUILDING.with(|b| b.borrow().iter().any(|n| n == name)) {
        return Err(format!("{name} is its own neighbour, through {}", BUILDING.with(|b| b.borrow().join(" -> "))));
    }
    let t = std::time::Instant::now();
    let key = cache::wanted(name).then(|| cache::key(name));
    let t_key = t.elapsed().as_secs_f32() * 1000.0;
    let (lib, errors) = library_for(name);
    let t_lib = t.elapsed().as_secs_f32() * 1000.0 - t_key;
    for e in &errors {
        eprintln!("library: {e}");
    }
    let (lib, why) = match key {
        Some(k) => match cache::read(&dir, lib, k, &cache::path(name)) {
            cache::Read::Hit(w) => {
                let ms = t.elapsed().as_secs_f32() * 1000.0;
                eprintln!("world {name}: read from the build cache in {ms:.0} ms (key {t_key:.0}, library {t_lib:.0}, file {:.0})", ms - t_key - t_lib);
                return Ok(*w);
            }
            cache::Read::Miss(why, lib) => (lib, why),
        },
        None => (lib, "off"),
    };
    BUILDING.with(|b| b.borrow_mut().push(name.to_string()));
    let (edges, seam_problems) = edges_for(name);
    BUILDING.with(|b| b.borrow_mut().pop());
    for e in &seam_problems {
        eprintln!("world {name}: {e}");
    }
    // The neighbours installed their own tables.
    if !edges.is_empty() || !seam_problems.is_empty() {
        crate::world::matlib::install(&lib);
    }
    let world = chronicle::build_world_with(&dir, lib, &edges)?;
    if let Some(k) = key {
        let tw = std::time::Instant::now();
        match cache::write(&world, k, &cache::path(name)) {
            Ok(()) => eprintln!("world {name}: build cache {why}; built in {:.0} ms, written in {:.0} ms", world.build_ms, tw.elapsed().as_secs_f32() * 1000.0),
            Err(e) => eprintln!("world {name}: build cache {why}; could not write it: {e}"),
        }
    }
    Ok(world)
}

/// The strips off each neighbour's edge that world `name` is built to meet.
pub fn edges_for(name: &str) -> (Vec<crate::world::seam::Edge>, Vec<String>) {
    let (near, problems) = neighbours_of(name);
    let def = std::fs::read_to_string(world_dir(name).join("world.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok());
    let num = |k: &str| def.as_ref().and_then(|v| v.get(k)).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
    let (n, sea) = ((num("size_m") / crate::world::fields::CELL).round() as usize, num("sea_level_m"));
    let edges = near.iter().map(|(side, off, w)| crate::world::seam::Edge::take(w, *side, *off, n, sea)).collect();
    (edges, problems)
}

/// World `name` as a tile of atlas `atlas` (world/tiles.rs): built, or read
/// from the build cache, with `lib`, the atlas's shared library, so its
/// material ids and biome indexes are the atlas's. `atlas_key` is
/// `tiles::key` of the layout. Leaves the atlas's table installed. Without
/// `trees`, a world read from the cache comes back without its trees
/// (`cache::read_opts`).
pub fn built_tile(name: &str, lib: &Library, atlas: &str, atlas_key: u64, trees: bool) -> Result<World, String> {
    use crate::world::cache;
    let dir = world_dir(name);
    if !dir.join("chronicle.json").exists() {
        return Err(format!("no world at {}", dir.display()));
    }
    let t = std::time::Instant::now();
    crate::world::matlib::install(lib);
    let key = cache::wanted(name).then(|| cache::key(name) ^ atlas_key.rotate_left(17));
    let path = cache::tile_path(name, atlas);
    let (lib, why) = match key {
        Some(k) => match cache::read_opts(&dir, lib.clone(), k, &path, trees) {
            cache::Read::Hit(w) => {
                eprintln!("tile {name}: read from the build cache in {:.0} ms", t.elapsed().as_secs_f32() * 1000.0);
                return Ok(*w);
            }
            cache::Read::Miss(why, lib) => (lib, why),
        },
        None => (lib.clone(), "off"),
    };
    let (edges, seam_problems) = edges_for(name);
    for e in &seam_problems {
        eprintln!("tile {name}: {e}");
    }
    crate::world::matlib::install(&lib);
    let world = chronicle::build_world_with(&dir, lib, &edges)?;
    if let Some(k) = key {
        match cache::write(&world, k, &path) {
            Ok(()) => eprintln!("tile {name}: build cache {why}; built in {:.0} ms", world.build_ms),
            Err(e) => eprintln!("tile {name}: build cache {why}; could not write it: {e}"),
        }
    }
    Ok(world)
}

/// Build a world by name. Errors when the folder is missing or broken.
/// `survey` is for a world that can be explored: its survey (world/survey)
/// is read from its survey.bin when that was measured from this same world,
/// and measured and written back when not.
pub fn build(name: &str, survey: bool) -> Result<World, String> {
    if name == "random" {
        return Err("random island selected".into());
    }
    let dir = world_dir(name);
    let mut world = built(name)?;
    if survey {
        world.survey = Some(crate::world::survey::Survey::load_or_build(&world, &dir));
    }
    for w in &world.warnings {
        eprintln!("world {name}: {w}");
    }
    Ok(world)
}
