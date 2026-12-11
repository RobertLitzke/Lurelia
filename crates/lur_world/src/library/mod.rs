//! The shared library every world draws from: materials (with texture recipes),
//! plants, structures, creatures and biomes, one JSON file per entry under
//! `library/<kind>/`. Entries are data ("nouns") that choose among behaviours
//! written in Rust ("verbs"): texture patterns, tree forms, placement rules,
//! movement styles. A world adds entries here rather than keeping its own, so each
//! world enriches the pool for the next. Entries are versioned and never edited
//! in place once a world uses them; a change is a new version.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use crate::world::material::Mat;

/// Where the library and worlds live: next to the working directory if present,
/// else in the source tree.
pub fn data_root() -> PathBuf {
    let here = PathBuf::from("library");
    if here.is_dir() {
        return PathBuf::from(".");
    }
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

fn default_arc_keep() -> f32 {
    0.5
}

fn default_bounce_keep() -> f32 {
    0.45
}

fn default_one() -> f32 {
    1.0
}
fn default_version() -> u32 {
    1
}

fn default_fringe() -> f32 {
    3.0
}

mod biome;
mod collectible;
mod creature;
mod habitat;
mod substance;
mod realm;
mod look;
mod material;
mod plant;
mod shape;
mod weapon;

pub use biome::*;
pub use collectible::*;
pub use creature::*;
pub use habitat::*;
pub use substance::*;
pub use realm::*;
pub use look::*;
pub use material::*;
pub use plant::*;
pub use shape::*;
pub use weapon::*;

// ---- the library --------------------------------------------------------------

#[derive(Default, Clone)]
pub struct Library {
    pub materials: Vec<MaterialDef>,
    pub plants: Vec<PlantDef>,
    pub structures: Vec<StructureDef>,
    /// Route kits: cross-sections for roads, fences, bridges (world/route).
    pub kits: Vec<crate::world::route::kit::KitDef>,
    /// City kits: what an imported city is made of, and what to make of it
    /// instead (world/city.rs `Kit`).
    pub cities: Vec<crate::world::city::Kit>,
    pub creatures: Vec<CreatureDef>,
    /// One world's biomes once `keep_biomes` has run. A biome is stored per
    /// cell as a byte: its position here.
    pub biomes: Vec<BiomeDef>,
    /// Each biome's JSON by name with its `like` parents merged in and the
    /// `like` taken out: what `worldload::reach` follows, so a list a child
    /// replaces reaches nothing.
    pub biome_json: HashMap<String, serde_json::Value>,
    /// Each plant as it is after `like`, by name, with `like` itself taken
    /// out, for the same walk: a child that replaces its parent's bark
    /// must not reach the parent's (`worldload::reach`).
    pub plant_json: HashMap<String, serde_json::Value>,
    /// The kinds of ground biomes are instances of (`BiomeDef::habitat`).
    pub habitats: Vec<HabitatDef>,
    /// What materials are made of: how hard they break and how fast they
    /// weather (`library/substances/`, world/substance.rs).
    pub substances: Vec<SubstanceDef>,
    /// Which worlds life comes from (`realms` on species, biomes, worlds).
    pub realms: Vec<RealmDef>,
    pub collectibles: Vec<CollectibleDef>,
    /// How signs look (world/places.rs).
    pub signs: Vec<crate::world::places::SignStyle>,
    /// The guns a shooter world may hand out (combat/).
    pub weapons: Vec<WeaponDef>,
    /// Each weapon's file as written, by name: what a game's `weapon_tune`
    /// is merged onto (`crate::tune`).
    pub weapon_json: HashMap<String, serde_json::Value>,
    /// Particle effects: dust, splashes, chips, falling leaves (fx/).
    pub fx: Vec<crate::defs::fx::FxDef>,
    /// The juice layer's recipes (juice/).
    pub juice: Vec<crate::defs::recipe::RecipeDef>,
    /// How its words are lettered (juice/lettering.rs).
    pub lettering: Vec<crate::defs::lettering::StyleDef>,
    /// The library names the world being built reaches (`worldload::reach`),
    /// or None when no world is known: then every material counts.
    pub reach: Option<std::collections::HashSet<String>>,
    /// Name -> index for each kind (materials: name -> id), built once at
    /// load: worldgen looks names up for every tree and chunk.
    index: Index,
}

#[derive(Default, Clone)]
struct Index {
    materials: HashMap<String, Mat>,
    plants: HashMap<String, usize>,
    structures: HashMap<String, usize>,
    kits: HashMap<String, usize>,
    cities: HashMap<String, usize>,
    creatures: HashMap<String, usize>,
    biomes: HashMap<String, usize>,
    collectibles: HashMap<String, usize>,
    signs: HashMap<String, usize>,
    weapons: HashMap<String, usize>,
}

/// The name of material `name`'s passable copy (`Library::ghost_twins`).
pub fn ghost(name: &str) -> String {
    format!("{name}@ghost")
}

/// Name -> position, keeping the first of any duplicates (validate reports those).
fn positions<'a>(names: impl Iterator<Item = &'a String>) -> HashMap<String, usize> {
    let mut m = HashMap::new();
    for (i, n) in names.enumerate() {
        m.entry(n.clone()).or_insert(i);
    }
    m
}

/// Like `load_dir`, but entries may name a parent with `like` (inherit.rs).
fn load_dir_inherit<T: for<'de> Deserialize<'de>>(dir: &Path, errors: &mut Vec<String>) -> Vec<(String, T)> {
    let raw: Vec<(String, serde_json::Value)> = load_dir(dir, errors);
    let resolved = crate::inherit::resolve(raw, errors);
    parse_resolved(dir, resolved, errors)
}

/// The second half of `load_dir_inherit`: entries already merged with their
/// parents, parsed.
fn parse_resolved<T: for<'de> Deserialize<'de>>(dir: &Path, resolved: Vec<(String, serde_json::Value)>, errors: &mut Vec<String>) -> Vec<(String, T)> {
    resolved
        .into_iter()
        .filter_map(|(file, v)| match parse_known::<T>(v, |k| errors.push(format!("{}: unknown key {k}", dir.join(&file).display()))) {
            Ok(t) => Some((file, t)),
            Err(e) => {
                errors.push(format!("{}: {e}", dir.join(&file).display()));
                None
            }
        })
        .collect()
}

/// Deserialize `v` as `T`, passing the path of every key `T` doesn't know to
/// `unknown`. Without this a misspelt key ("weathring") silently takes its
/// default. `notes` (read by tools/libfmt.py) and keys starting with `_` are
/// comments and pass. Keys inside internally tagged enums aren't seen here;
/// `Op` refuses them itself (`deny_unknown_fields`).
pub fn parse_known<T: serde::de::DeserializeOwned>(v: serde_json::Value, mut unknown: impl FnMut(String)) -> Result<T, serde_json::Error> {
    serde_ignored::deserialize(v, |path| {
        let p = path.to_string();
        let last = p.rsplit('.').next().unwrap_or(&p);
        if last != "notes" && !last.starts_with('_') {
            unknown(p);
        }
    })
}

/// Every `.json` file in `dir`, in name order, each read straight into `T`.
/// The files are read on several threads (the structures are tens of MB),
/// and the errors come back in the same order as reading them one by one.
fn load_dir<T: for<'de> Deserialize<'de> + Send>(dir: &Path, errors: &mut Vec<String>) -> Vec<(String, T)> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    paths.sort();
    let read = |p: &PathBuf| -> (Option<(String, T)>, Vec<String>) {
        let mut errs = Vec::new();
        let file = p.file_name().unwrap().to_string_lossy().to_string();
        let got = match std::fs::read_to_string(p) {
            Ok(text) => {
                let mut de = serde_json::Deserializer::from_str(&text);
                let parsed = serde_ignored::deserialize(&mut de, |path| {
                    let k = path.to_string();
                    let last = k.rsplit('.').next().unwrap_or(&k);
                    if last != "notes" && !last.starts_with('_') {
                        errs.push(format!("{}: unknown key {k}", p.display()));
                    }
                });
                match parsed.and_then(|v: T| de.end().map(|()| v)) {
                    Ok(v) => Some((file, v)),
                    Err(e) => {
                        errs.push(format!("{}: {e}", p.display()));
                        None
                    }
                }
            }
            Err(e) => {
                errs.push(format!("{}: {e}", p.display()));
                None
            }
        };
        (got, errs)
    };
    let threads = crate::world::fields::build_threads().min(paths.len());
    let mut done: Vec<(usize, (Option<(String, T)>, Vec<String>))> = if threads <= 1 {
        paths.iter().map(read).enumerate().collect()
    } else {
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|s| {
            let workers: Vec<_> = (0..threads)
                .map(|_| {
                    s.spawn(|| {
                        let mut mine = Vec::new();
                        loop {
                            let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let Some(p) = paths.get(i) else { break };
                            mine.push((i, read(p)));
                        }
                        mine
                    })
                })
                .collect();
            workers.into_iter().flat_map(|w| w.join().unwrap()).collect()
        })
    };
    done.sort_by_key(|d| d.0);
    let mut out = Vec::with_capacity(done.len());
    for (_, (got, errs)) in done {
        errors.extend(errs);
        out.extend(got);
    }
    out
}

/// Resolved entries by name, each without its `like`, for `worldload::reach`
/// to walk: following `like` would reach what a child replaced.
fn unliked(resolved: &[(String, serde_json::Value)]) -> HashMap<String, serde_json::Value> {
    let mut out = HashMap::new();
    for (_, v) in resolved {
        let mut v = v.clone();
        if let Some(o) = v.as_object_mut() {
            o.remove("like");
        }
        if let Some(n) = v.get("name").and_then(|n| n.as_str()).map(str::to_string) {
            out.entry(n).or_insert(v);
        }
    }
    out
}

/// Every entry in `dir` as written, by its `name`, for whatever merges onto
/// them later. A file that does not parse is left out here; `load_dir`
/// reports it.
fn raw_dir(dir: &Path) -> HashMap<String, serde_json::Value> {
    let mut out = HashMap::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return out;
    };
    for p in rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")) {
        let Some(v) = std::fs::read_to_string(&p).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) else { continue };
        if let Some(n) = v.get("name").and_then(|n| n.as_str()) {
            out.insert(n.to_string(), v);
        }
    }
    out
}

impl Library {
    /// A library holding nothing but these materials, for code that needs a
    /// material list in a `Library` (the EDIT page: `matlib::install` takes
    /// one, and the page's knobs read the names).
    pub fn of_materials(materials: Vec<MaterialDef>) -> Library {
        Library { materials, ..Default::default() }
    }

    /// Load every entry under `root/library`. Entries that fail to parse are
    /// reported in the returned list and skipped.
    pub fn load(root: &Path) -> (Library, Vec<String>) {
        let lib_dir = root.join("library");
        let mut errors = Vec::new();
        let weapon_json = raw_dir(&lib_dir.join("weapons"));
        // Biomes inherit (`"like": "city_park"`), lists replaced whole.
        let biome_dir = lib_dir.join("biomes");
        let biome_raw: Vec<(String, serde_json::Value)> = load_dir(&biome_dir, &mut errors);
        let biome_raw = crate::inherit::resolve(biome_raw, &mut errors);
        let biome_json = unliked(&biome_raw);
        let plant_dir = lib_dir.join("plants");
        let plant_raw: Vec<(String, serde_json::Value)> = load_dir(&plant_dir, &mut errors);
        let plant_raw = crate::inherit::resolve(plant_raw, &mut errors);
        let plant_json = unliked(&plant_raw);
        let mut lib = Library {
            weapon_json,
            biome_json,
            plant_json,
            index: Index::default(),
            reach: None,
            // Materials inherit (`"like": "quartzite", "shade": 0.78`), so a
            // variant of a texture is a few lines.
            materials: load_dir_inherit::<MaterialDef>(&lib_dir.join("materials"), &mut errors).into_iter().map(|x| x.1).collect(),
            plants: parse_resolved::<PlantDef>(&plant_dir, plant_raw, &mut errors).into_iter().map(|x| x.1).collect(),
            structures: load_dir::<StructureDef>(&lib_dir.join("structures"), &mut errors).into_iter().map(|x| x.1).collect(),
            kits: load_dir::<crate::world::route::kit::KitDef>(&lib_dir.join("kits"), &mut errors).into_iter().map(|x| x.1).collect(),
            // City kits inherit (`"like": "modern"`), so a theme is a short file.
            cities: load_dir_inherit::<crate::world::city::Kit>(&lib_dir.join("cities"), &mut errors).into_iter().map(|x| x.1).collect(),
            creatures: load_dir_inherit::<CreatureDef>(&lib_dir.join("creatures"), &mut errors).into_iter().map(|x| x.1).collect(),
            biomes: parse_resolved::<BiomeDef>(&biome_dir, biome_raw, &mut errors).into_iter().map(|x| x.1).collect(),
            habitats: load_dir::<HabitatDef>(&lib_dir.join("habitats"), &mut errors).into_iter().map(|x| x.1).collect(),
            substances: load_dir::<SubstanceDef>(&lib_dir.join("substances"), &mut errors).into_iter().map(|x| x.1).collect(),
            realms: load_dir::<RealmDef>(&lib_dir.join("realms"), &mut errors).into_iter().map(|x| x.1).collect(),
            collectibles: load_dir::<CollectibleDef>(&lib_dir.join("collectibles"), &mut errors).into_iter().map(|x| x.1).collect(),
            signs: load_dir::<crate::world::places::SignStyle>(&lib_dir.join("signs"), &mut errors).into_iter().map(|x| x.1).collect(),
            weapons: load_dir::<WeaponDef>(&lib_dir.join("weapons"), &mut errors).into_iter().map(|x| x.1).collect(),
            fx: load_dir::<crate::defs::fx::FxDef>(&lib_dir.join("fx"), &mut errors).into_iter().map(|x| x.1).collect(),
            lettering: load_dir::<crate::defs::lettering::StyleDef>(&lib_dir.join("lettering"), &mut errors).into_iter().map(|x| x.1).collect(),
            juice: load_dir::<crate::defs::recipe::RecipeDef>(&lib_dir.join("juice"), &mut errors).into_iter().map(|x| x.1).collect(),
        };
        lib.index = Index {
            materials: HashMap::new(),
            plants: positions(lib.plants.iter().map(|x| &x.name)),
            structures: positions(lib.structures.iter().map(|x| &x.name)),
            kits: positions(lib.kits.iter().map(|x| &x.name)),
            cities: positions(lib.cities.iter().map(|x| &x.name)),
            creatures: positions(lib.creatures.iter().map(|x| &x.name)),
            biomes: positions(lib.biomes.iter().map(|x| &x.name)),
            collectibles: positions(lib.collectibles.iter().map(|x| &x.name)),
            signs: positions(lib.signs.iter().map(|x| &x.name)),
            weapons: positions(lib.weapons.iter().map(|x| &x.name)),
        };
        lib.coat_materials();
        lib.assign_ids(None);
        (lib, errors)
    }

    /// Add the structures a world folder keeps for itself (`<world>/structures/`),
    /// one of the library's own name being replaced. Imported maps keep their
    /// geometry there, so a hundred of them do not load in every other world.
    pub fn add_own_structures(&mut self, dir: &Path) -> Vec<String> {
        let mut errors = Vec::new();
        for (_, s) in load_dir::<StructureDef>(dir, &mut errors) {
            match self.structures.iter().position(|x| x.name == s.name) {
                Some(i) => self.structures[i] = s,
                None => self.structures.push(s),
            }
        }
        self.index.structures = positions(self.structures.iter().map(|x| &x.name));
        errors
    }

    /// Keep only the biomes named, for one world (`worldload::biomes_of`).
    /// They stay in library order, because the first of equal priority wins
    /// a cell. Parents are merged in at load, so one the world doesn't use
    /// itself can go. Validate the library before this, not after.
    pub fn keep_biomes(&mut self, names: &std::collections::HashSet<String>) {
        self.biomes.retain(|b| names.contains(&b.name));
        self.index.biomes = positions(self.biomes.iter().map(|b| &b.name));
    }

    /// Give materials voxel ids (`matlib::LIB_IDS`) for one world, or one
    /// atlas: what one world reaches (`reach`, all of them when None).
    /// Reached materials keep the id their file asks for, then the rest of the
    /// reached ones take the lowest free ids; the ids left over go to the
    /// grain copies of the reached woods (`matlib::install`). Unreached
    /// materials get none.
    /// Returns the reached materials left without an id.
    pub fn assign_ids(&mut self, reach: Option<std::collections::HashSet<String>>) -> Vec<String> {
        let mut taken = vec![false; crate::world::material::IDS];
        let reached: Vec<bool> = self
            .materials
            .iter()
            .map(|m| reach.as_ref().is_none_or(|r| r.contains(&m.name) || m.was.iter().any(|w| r.contains(w))))
            .collect();
        let mut ids: Vec<Mat> = vec![0; self.materials.len()];
        let own = |m: &MaterialDef| m.file_id.filter(|&i| crate::world::matlib::LIB_IDS.contains(&(i as usize))).map(|i| i as usize);
        // Reached: own ids, then free ones.
        for (k, m) in self.materials.iter().enumerate() {
            if let Some(i) = own(m).filter(|&i| reached[k] && !taken[i]) {
                taken[i] = true;
                ids[k] = i as Mat;
            }
        }
        let mut missing = Vec::new();
        for (k, m) in self.materials.iter().enumerate() {
            if reached[k] && ids[k] == 0 {
                match crate::world::matlib::LIB_IDS.clone().find(|&i| !taken[i]) {
                    Some(i) => {
                        taken[i] = true;
                        ids[k] = i as Mat;
                    }
                    None => missing.push(m.name.clone()),
                }
            }
        }
        // A material the world cannot reach keeps no id at all: it is never
        // drawn here, so it costs neither an id nor a texture layer
        // (`matlib::install` skips it), and the ids it leaves go to the
        // reached woods' grain copies. A world with no chronicle (the random
        // island) reaches everything, as before.
        for (m, id) in self.materials.iter_mut().zip(ids) {
            m.id = id;
        }
        self.index.materials = self.materials.iter().rev().filter(|m| m.id != 0).map(|m| (m.name.clone(), m.id)).collect();
        // A merged material answers to the names it had (`was`), behind any
        // material that has that name now.
        for m in self.materials.iter().filter(|m| m.id != 0) {
            for w in &m.was {
                self.index.materials.entry(w.clone()).or_insert(m.id);
            }
        }
        self.reach = reach;
        missing
    }

    /// Material id by name: library materials first, then the built-in ones.
    pub fn material(&self, name: &str) -> Option<Mat> {
        if name == "air" {
            return Some(0);
        }
        self.index.materials.get(name).copied().or_else(|| crate::world::matlib::builtin_id(name))
    }

    /// Rare morphs of plant `pi`: (plant index, chance).
    pub fn plant_morphs(&self, pi: usize) -> Vec<(usize, f32)> {
        let name = &self.plants[pi].name;
        self.plants
            .iter()
            .enumerate()
            .filter(|(_, p)| p.rarity > 0.0 && p.like.as_ref() == Some(name))
            .map(|(i, p)| (i, p.rarity))
            .collect()
    }

    /// Give every coat of every plant the materials it needs. A creature's
    /// coat is a tint over its model, which costs nothing; a plant's colour
    /// is a texture, so a coat that paints a slot needs a material of its
    /// own, generated here from the plant's own one with the recipe's colours
    /// carried by the same multiply, so the pattern stays the pattern.
    ///
    /// A coat that names an existing material in a slot generates nothing:
    /// that material is used as it is (what `leaf_alt` always did).
    fn coat_materials(&mut self) {
        let mut made: Vec<MaterialDef> = Vec::new();
        for pi in 0..self.plants.len() {
            let coats = self.plant_coats(pi);
            let plant = self.plants[pi].name.clone();
            for c in &coats {
                for (slot, paint) in &c.paint {
                    let Some((lo, hi)) = paint.ends() else { continue };
                    let Some(base) = self.plant_slot(pi, slot) else { continue };
                    let Some(src) = self.materials.iter().find(|m| &m.name == base) else { continue };
                    for k in 0..c.shades {
                        // Where in the range this shade sits: the one end for
                        // a single shade, the two ends and the steps between
                        // for more.
                        let t = if c.shades <= 1 { 0.5 } else { k as f32 / (c.shades - 1) as f32 };
                        let want: Vec<f32> = (0..lo.len().min(hi.len())).map(|i| lo[i] + (hi[i] - lo[i]) * t).collect();
                        let mut m = src.clone();
                        m.name = coat_material(&plant, slot, &c.name, k, c.shades);
                        m.file_id = None;
                        m.id = 0;
                        m.coat_of = Some(src.name.clone());
                        m.coat_plant = Some(plant.clone());
                        repaint_recipe(&mut m.texture, &want);
                        for r in [m.top.as_mut(), m.bottom.as_mut()].into_iter().flatten() {
                            repaint_recipe(r, &want);
                        }
                        // A fourth value is a glow, as everywhere else.
                        if let Some(g) = want.get(3) {
                            m.glow = *g;
                        }
                        made.push(m);
                    }
                }
            }
        }
        self.materials.extend(made);
    }

    /// Widen a world's reach to the coat materials of the plants it reaches.
    /// They are generated, so no file names them and `reach` cannot find them
    /// by walking the JSON.
    pub fn reach_coats(&self, reach: &mut std::collections::HashSet<String>) {
        let names: Vec<String> = self
            .materials
            .iter()
            .filter(|m| m.coat_plant.as_ref().is_some_and(|p| reach.contains(p)))
            .map(|m| m.name.clone())
            .collect();
        reach.extend(names);
    }

    /// Passable copies of the reached materials in `bases`, named
    /// `<name>@ghost` (`ghost`): drawn like the original, but nothing
    /// collides with them. Race lamp posts are built of them so a kart
    /// drives through a post. Widens `reach` to each copy made.
    pub fn ghost_twins(&mut self, bases: &[String], reach: &mut std::collections::HashSet<String>) {
        for b in bases {
            let name = ghost(b);
            if !reach.contains(b) || self.materials.iter().any(|m| m.name == name) {
                continue;
            }
            let Some(m) = self.materials.iter().find(|m| &m.name == b) else { continue };
            let mut g = m.clone();
            g.name = name.clone();
            g.file_id = None;
            g.was.clear();
            g.passable = true;
            self.materials.push(g);
            reach.insert(name);
        }
    }

    /// The material a plant draws one of its colour slots in, before any coat.
    pub fn plant_slot(&self, pi: usize, slot: &str) -> Option<&String> {
        let p = &self.plants[pi];
        match slot {
            "bark" => Some(&p.bark),
            "leaf" => p.leaf.as_ref(),
            "flower" => p.flower.as_ref(),
            "autumn" => p.autumn.as_ref(),
            "stalk" => p.stalk.as_ref().map(|(m, _)| m),
            _ => None,
        }
    }

    /// The materials plant `pi` wears in coat `which` at shade `k`: the coat's
    /// own material where it names one, the generated one where it paints a
    /// colour, and nothing for a slot it leaves alone.
    pub fn worn(&self, pi: usize, which: usize, k: u32) -> Worn {
        let mut out = Worn::default();
        let coats = self.plant_coats(pi);
        let Some(c) = coats.get(which) else { return out };
        for (slot, paint) in &c.paint {
            let Some(i) = PLANT_SLOTS.iter().position(|s| s == slot) else { continue };
            out.0[i] = match paint {
                Paint::Material(n) => self.material(n),
                _ => self.material(&coat_material(&self.plants[pi].name, slot, &c.name, k, c.shades)),
            };
        }
        out
    }

    /// The coats plant `pi` comes in, weights normalised. Empty where it has
    /// one colouring. `leaf_alt` is the older way of saying the same thing, so
    /// it compiles into two coats here and nothing downstream reads it.
    pub fn plant_coats(&self, pi: usize) -> Vec<Coat> {
        let p = &self.plants[pi];
        if !p.morphs.is_empty() {
            return coats(&p.morphs);
        }
        match &p.leaf_alt {
            Some((mat, share)) if *share > 0.0 && *share < 1.0 => coats(&[
                MorphDef {
                    name: "leaf".into(),
                    weight: 1.0 - share,
                    shades: 1,
                    colors: HashMap::new(),
                    notes: String::new(),
                },
                MorphDef {
                    name: "leaf_alt".into(),
                    weight: *share,
                    shades: 1,
                    colors: HashMap::from([("leaf".to_string(), Paint::Material(mat.clone()))]),
                    notes: String::new(),
                },
            ]),
            _ => Vec::new(),
        }
    }

    /// The coats creature `ci` comes in, weights normalised.
    pub fn creature_coats(&self, ci: usize) -> Vec<Coat> {
        coats(&self.creatures[ci].morphs)
    }

    /// Rare morphs of creature `ci`: (creature index, chance).
    pub fn creature_morphs(&self, ci: usize) -> Vec<(usize, f32)> {
        let name = &self.creatures[ci].name;
        self.creatures
            .iter()
            .enumerate()
            .filter(|(_, c)| c.rarity > 0.0 && c.like.as_ref() == Some(name))
            .map(|(i, c)| (i, c.rarity))
            .collect()
    }

    /// Whether this creature entry is another's form (`Forms`): drawn as a
    /// lioness or a fawn of its species, and never spawned or penned as an
    /// animal of its own.
    pub fn is_form(&self, name: &str) -> bool {
        self.creatures.iter().any(|c| c.forms.each().any(|(_, f)| f == name))
    }

    pub fn plant(&self, name: &str) -> Option<usize> {
        self.index.plants.get(name).copied()
    }
    pub fn structure(&self, name: &str) -> Option<usize> {
        self.index.structures.get(name).copied()
    }
    pub fn kit(&self, name: &str) -> Option<usize> {
        self.index.kits.get(name).copied()
    }

    /// The city kit called `name`.
    pub fn city_kit(&self, name: &str) -> Option<&crate::world::city::Kit> {
        self.index.cities.get(name).map(|&i| &self.cities[i])
    }
    pub fn creature(&self, name: &str) -> Option<usize> {
        self.index.creatures.get(name).copied()
    }
    pub fn biome(&self, name: &str) -> Option<usize> {
        self.index.biomes.get(name).copied()
    }
    /// The habitat a biome is an instance of (`BiomeDef::habitat`). Few, so
    /// looked up by scanning.
    pub fn habitat_of(&self, bi: usize) -> Option<&HabitatDef> {
        let name = self.biomes.get(bi)?.habitat.as_ref()?;
        self.habitats.iter().find(|h| &h.name == name)
    }
    pub fn collectible(&self, name: &str) -> Option<usize> {
        self.index.collectibles.get(name).copied()
    }
    pub fn sign_style(&self, name: &str) -> Option<usize> {
        self.index.signs.get(name).copied()
    }
    pub fn weapon(&self, name: &str) -> Option<usize> {
        self.index.weapons.get(name).copied()
    }

    pub fn summary(&self) -> String {
        format!(
            "{} materials, {} plants, {} structures, {} kits, {} creatures, {} biomes, {} collectibles, {} weapons",
            self.materials.len(),
            self.plants.len(),
            self.structures.len(),
            self.kits.len(),
            self.creatures.len(),
            self.biomes.len(),
            self.collectibles.len(),
            self.weapons.len()
        )
    }
}

#[cfg(test)]
mod tests;
