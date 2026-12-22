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

/// A world's folder and its two JSON files, read once and handed to
/// everything that needs them: the library (`library_for`, `reach`), the
/// build cache's key, the neighbours and the build itself.
pub struct WorldFiles {
    pub name: String,
    pub dir: std::path::PathBuf,
    world: Result<serde_json::Value, String>,
    chronicle: Result<serde_json::Value, String>,
}

impl WorldFiles {
    /// The files of world `name` (`world_dir`).
    pub fn read(name: &str) -> WorldFiles {
        let mut f = WorldFiles::at(&world_dir(name));
        f.name = name.to_string();
        f
    }

    /// The files of the world folder `dir`, named for the folder.
    pub fn at(dir: &std::path::Path) -> WorldFiles {
        let read = |f: &str| -> Result<serde_json::Value, String> {
            let text = std::fs::read_to_string(dir.join(f)).map_err(|e| format!("{f}: {e}"))?;
            serde_json::from_str(&text).map_err(|e| format!("{f}: {e}"))
        };
        WorldFiles {
            name: dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            dir: dir.to_path_buf(),
            world: read("world.json"),
            chronicle: read("chronicle.json"),
        }
    }

    /// Whether the folder holds a world: it has a chronicle.json.
    pub fn exists(&self) -> bool {
        self.dir.join("chronicle.json").exists()
    }

    /// world.json, or why it could not be read.
    pub fn world_json(&self) -> Result<&serde_json::Value, String> {
        self.world.as_ref().map_err(Clone::clone)
    }

    /// chronicle.json, or why it could not be read.
    pub fn chronicle_json(&self) -> Result<&serde_json::Value, String> {
        self.chronicle.as_ref().map_err(Clone::clone)
    }

    /// world.json, or null when it is missing or broken.
    pub fn world(&self) -> &serde_json::Value {
        self.world.as_ref().unwrap_or(&serde_json::Value::Null)
    }

    /// chronicle.json, or null when it is missing or broken.
    pub fn chronicle(&self) -> &serde_json::Value {
        self.chronicle.as_ref().unwrap_or(&serde_json::Value::Null)
    }

    /// A number from world.json, 0 when it has none.
    pub fn num(&self, key: &str) -> f32 {
        self.world().get(key).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32
    }

    /// The neighbours world.json names (`world/seam.rs`).
    pub fn neighbours(&self) -> crate::world::seam::Neighbours {
        self.world().get("neighbours").cloned().and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default()
    }
}

/// Load the library with material ids for world `files` (`reach`) and
/// install them. Reached materials that found no id are reported as errors.
pub fn library_for(files: &WorldFiles) -> (Library, Vec<String>) {
    let (mut lib, errors) = whole_library_for(files);
    if let Some(mine) = held_biomes(files) {
        lib.keep_biomes(&mine);
    }
    (lib, errors)
}

/// The biomes world `files`'s library holds: its own (`biomes_of`) and those
/// of the neighbours it names in world.json, whose biomes carry over its
/// edges (`seam::hand_over_biomes`). None when it lists none (all of them).
pub fn held_biomes(files: &WorldFiles) -> Option<std::collections::HashSet<String>> {
    let mut out = biomes_of(files)?;
    for (_, nb) in files.neighbours().list() {
        out.extend(biomes_of(&WorldFiles::read(&nb.world)).unwrap_or_default());
    }
    Some(out)
}

/// The biomes world `files` can use: its `biomes` list, its default and seabed
/// biomes, and any its chronicle pins (a tower's `biome`). None when it has
/// no world.json or lists no biomes, which means all of them. Being here
/// doesn't let a biome compete for cells: only the list does that.
pub fn biomes_of(files: &WorldFiles) -> Option<std::collections::HashSet<String>> {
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
    let world = files.world();
    let mut out: std::collections::HashSet<String> = world.get("biomes")?.as_array()?.iter().filter_map(|b| b.as_str()).map(String::from).collect();
    out.extend(["default_biome", "seabed_biome"].iter().filter_map(|k| world.get(*k)?.as_str()).map(String::from));
    pinned(files.chronicle(), &mut out);
    Some(out)
}

/// `library_for` with every biome still in it, for checking the library
/// itself (`--validate`).
pub fn whole_library_for(files: &WorldFiles) -> (Library, Vec<String>) {
    let root = library::data_root();
    let (lib, mut errors) = Library::load(&root);
    let (lib, more) = for_world(lib, &root.join("library"), files, true);
    errors.extend(more);
    crate::world::matlib::install(&lib);
    (lib, errors)
}

/// `lib`, loaded from `lib_dir`, made ready for world `files` without
/// installing its table: the world's own structures added, ids given to the
/// materials it reaches (with their coats and the passable copies of race
/// posts), its `round_edges` bevelled and, unless `whole`, only the biomes
/// it holds kept. Tests call this with their own library.
pub fn for_world(mut lib: Library, lib_dir: &std::path::Path, files: &WorldFiles, whole: bool) -> (Library, Vec<String>) {
    let mut errors = lib.add_own_structures(&files.dir.join("structures"));
    // The noise island has no chronicle, and draws nothing out of the
    // library: its ground is the built-in stone, dirt, sand and snow and its
    // trees the built-in bark and leaves. It reaches what the engine names
    // in code, as any world does, and nothing else (`reach` starts from
    // ENGINE_MATERIALS, and finds no world.json or chronicle.json to add to
    // it), which leaves its ids free for the woods' grain copies.
    let mut r = reach(lib_dir, files, &lib);
    lib.reach_coats(&mut r);
    lib.ghost_twins(&lamp_posts(files), &mut r);
    for m in lib.assign_ids(Some(r)) {
        errors.push(format!("material {m}: no voxel id left in world {} (it reaches more than {} materials with their grain copies)", files.name, crate::world::matlib::LIB_IDS.len()));
    }
    errors.extend(round_edges_for_world(files, &mut lib));
    if !whole {
        if let Some(mine) = held_biomes(files) {
            lib.keep_biomes(&mine);
        }
    }
    (lib, errors)
}

/// The materials a world's race lamps stand on (`circuit::light_road`): its
/// track.json gate's post and any circuit event's, or the default post when
/// they name none. Empty for a world with no track and no circuit. Each gets
/// a passable copy (`Library::ghost_twins`) so karts drive through the posts.
pub(crate) fn lamp_posts(files: &WorldFiles) -> Vec<String> {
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
    let mut out = Vec::new();
    if let Some(t) = std::fs::read_to_string(files.dir.join("track.json")).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
        out.push(t.get("gate").and_then(|g| g.get("post")).and_then(|p| p.as_str()).unwrap_or(LAMP_POST).to_string());
        // The props a kart smashes through are passable too: the race
        // clears them as a kart reaches them (race_track.rs).
        if let Some(Value::Array(a)) = t.get("smash") {
            out.extend(a.iter().filter_map(|s| s.get("mat").and_then(|m| m.as_str()).map(str::to_string)));
        }
    }
    circuits(files.chronicle(), &mut out);
    out.sort();
    out.dedup();
    out
}

/// Bevel the materials a world's `round_edges` list names (see
/// `WorldDef::round_edges`), for this world's table only. Ground slopes are
/// turned off for them: a rounded corner with sloped ground near it stays
/// square. Returns an error for each name the library doesn't have.
pub(crate) fn round_edges_for_world(files: &WorldFiles, lib: &mut Library) -> Vec<String> {
    let Some(names) = files.world().get("round_edges").cloned() else {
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
pub use crate::world::matlib::ENGINE_MATERIALS;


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
pub fn reach(lib_dir: &std::path::Path, files: &WorldFiles, lib: &Library) -> std::collections::HashSet<String> {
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
    let dir = &files.dir;
    let mut todo: Vec<String> = ENGINE_MATERIALS.iter().map(|s| s.to_string()).collect();
    // Names whose library entries are read but which are not themselves
    // reached (see the chronicle below).
    let mut entries_only: Vec<String> = Vec::new();
    let world = files.world();
    strings(world, &mut todo);
    // The platforms the shooter stamps under its pads are named by no file:
    // they follow from each pad's kind and gun (`PickupDef::pad_material`).
    if let Some(Value::Array(pads)) = world.get("shooter").and_then(|s| s.get("pickups")) {
        for p in pads {
            if let Ok(p) = serde_json::from_value::<crate::world::fields::PickupDef>(p.clone()) {
                todo.extend(p.pad_material());
            }
        }
    }
    if let Ok(c) = files.chronicle_json() {
        // A string in the chronicle that names a material reaches it only
        // where an event reads it as one (`chronicle::named_materials`): a
        // region called ash is not ash. The same string may still name a
        // structure or a plant (the titan's tooth is both), so its entries
        // are read all the same (`entries_only`).
        let mut found = Vec::new();
        strings(c, &mut found);
        let mats: std::collections::HashSet<&str> = lib.materials.iter().map(|m| m.name.as_str()).collect();
        for s in found {
            if mats.contains(s.as_str()) {
                entries_only.push(s);
            } else {
                todo.push(s);
            }
        }
        todo.extend(chronicle::named_materials(c));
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
    let kinds: Vec<&str> = Library::KINDS.iter().filter(|k| k.names_others).map(|k| k.dir).collect();
    // Its neighbours' biomes too: at a seam theirs carry over into this
    // world (`seam::hand_over_biomes`).
    let mine = held_biomes(files);
    if let (Some(all), Some(own)) = (&mine, biomes_of(files)) {
        todo.extend(all.difference(&own).cloned());
    }
    let plants = <crate::library::PlantDef as crate::library::Kind>::DIR;
    let mut seen = std::collections::HashSet::new();
    let mut swept = std::collections::HashSet::new();
    loop {
        let n = match (todo.pop(), entries_only.pop()) {
            (Some(n), e) => {
                entries_only.extend(e);
                if !seen.insert(n.clone()) {
                    continue;
                }
                n
            }
            (None, Some(n)) => n,
            (None, None) => break,
        };
        if !swept.insert(n.clone()) {
            continue;
        }
        // A city kit's roles have defaults its file may leave out.
        if let Some(kit) = lib.city_kit(&n) {
            todo.extend(kit.names().cloned());
            // The structures and signs of its streets, which it may have
            // from the kit it is `like`.
            let d = &kit.dress;
            todo.extend(d.lamp.iter().chain(&d.cafes).chain([&d.fascia, &d.hanging, &d.board].into_iter().flatten()).cloned());
        }
        // Only this world's own biomes, as they are after `like`. Any other
        // name that happens to be a biome's (a town called Harlow) reaches
        // nothing.
        if let Some(b) = lib.biomes.json.get(&n).filter(|_| mine.as_ref().is_none_or(|m| m.contains(&n))) {
            strings(b, &mut todo);
        }
        // A plant as it is after `like`, so the parent's own materials,
        // which a child may have replaced, are not reached through it.
        if let Some(p) = lib.plants.json.get(&n) {
            strings(p, &mut todo);
        }
        for &k in &kinds {
            if k == plants && lib.plants.json.contains_key(&n) {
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
/// this before `library_for`: building a neighbour installs the neighbour's
/// material table, and the world's own must be installed last. A neighbour
/// that fails to build is reported and left out.
pub fn neighbours_of(files: &WorldFiles) -> (Vec<(crate::world::seam::Side, f32, World)>, Vec<String>) {
    let (mut out, mut problems) = (Vec::new(), Vec::new());
    for (side, nb) in files.neighbours().list() {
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
    let files = WorldFiles::read(name);
    if !files.exists() {
        return Err(format!("no world at {}", files.dir.display()));
    }
    if BUILDING.with(|b| b.borrow().iter().any(|n| n == name)) {
        return Err(format!("{name} is its own neighbour, through {}", BUILDING.with(|b| b.borrow().join(" -> "))));
    }
    let t = std::time::Instant::now();
    let key = crate::world::cache::key_if_wanted(&files);
    let (lib, errors) = library_for(&files);
    for e in &errors {
        eprintln!("library: {e}");
    }
    cached_or_built(&files, lib, key, &crate::world::cache::path(name), true, "world", t)
}

/// The strips off each neighbour's edge that world `files` is built to meet.
pub fn edges_for(files: &WorldFiles) -> (Vec<crate::world::seam::Edge>, Vec<String>) {
    BUILDING.with(|b| b.borrow_mut().push(files.name.clone()));
    let (near, problems) = neighbours_of(files);
    BUILDING.with(|b| b.borrow_mut().pop());
    let (n, sea) = ((files.num("size_m") / crate::world::fields::CELL).round() as usize, files.num("sea_level_m"));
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
    let files = WorldFiles::read(name);
    if !files.exists() {
        return Err(format!("no world at {}", files.dir.display()));
    }
    let t = std::time::Instant::now();
    crate::world::matlib::install(lib);
    let key = crate::world::cache::key_if_wanted(&files).map(|k| k ^ atlas_key.rotate_left(17));
    cached_or_built(&files, lib.clone(), key, &crate::world::cache::tile_path(name, atlas), trees, "tile", t)
}

/// The world in `files` read from the build cache at `path` when `key` is
/// there, else built against its neighbours with `lib` and written there.
/// `lib`'s table is installed again before the build, since building the
/// neighbours installs theirs. `label` starts each line it prints, and `t`
/// is when the load began.
fn cached_or_built(files: &WorldFiles, lib: Library, key: Option<u64>, path: &std::path::Path, trees: bool, label: &str, t: std::time::Instant) -> Result<World, String> {
    use crate::world::cache;
    let name = &files.name;
    let (lib, why) = match key {
        Some(k) => match cache::read_opts(files, lib, k, path, trees) {
            cache::Read::Hit(w) => {
                eprintln!("{label} {name}: read from the build cache in {:.0} ms", t.elapsed().as_secs_f32() * 1000.0);
                return Ok(*w);
            }
            cache::Read::Miss(why, lib) => (lib, why),
        },
        None => (lib, "off"),
    };
    let (edges, seam_problems) = edges_for(files);
    for e in &seam_problems {
        eprintln!("{label} {name}: {e}");
    }
    crate::world::matlib::install(&lib);
    let world = chronicle::build_world_with(files, lib, &edges)?;
    if let Some(k) = key {
        let tw = std::time::Instant::now();
        match cache::write(&world, k, path) {
            Ok(()) => eprintln!("{label} {name}: build cache {why}; built in {:.0} ms, written in {:.0} ms", world.build_ms, tw.elapsed().as_secs_f32() * 1000.0),
            Err(e) => eprintln!("{label} {name}: build cache {why}; could not write it: {e}"),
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
    let mut world = built(name)?;
    if survey {
        world.survey = Some(crate::world::survey::Survey::load_or_build(&world, &world_dir(name)));
    }
    for w in &world.warnings {
        eprintln!("world {name}: {w}");
    }
    Ok(world)
}
