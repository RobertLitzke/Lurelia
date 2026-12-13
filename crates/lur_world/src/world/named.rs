//! What a material or a plant is by its name, where its file does not say
//! (notes/INTERACTIONS_PLAN.md phase 4).
//!
//! Many properties began as a word in the name: a ground is grass if it says
//! "grass", bare rock if it says "granite" and not "cobble". Each now has an
//! optional field in the entry's file, resolved when the library loads
//! (world/matlib.rs `install` for materials); the rule below is only the
//! default when the field is left out. `report` lists every value a world's
//! library takes from a name, which `--validate` prints, so a name that reads
//! wrong (a "grassland_rock") shows up as a value to set rather than a
//! surprise in the picture.

use crate::library::Library;

/// Grows the grass understory (`understory`): its name says grass.
pub fn understory(name: &str) -> bool {
    name.to_ascii_lowercase().contains("grass")
}

/// Flashes in the sun (`glints`): its name says glass.
pub fn glints(name: &str) -> bool {
    name.to_ascii_lowercase().contains("glass")
}

/// Leaves or needles (`foliage`), for a rounded plant material: its name
/// says leaf, needle, frond, canopy, bush or shrub.
pub fn leafy(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    ["leaf", "leaves", "needle", "frond", "canopy", "bush", "shrub"].iter().any(|k| n.contains(k))
}

/// Bare rock to the site's eye (`rock`): a granite dome, a basalt flow, not
/// a built surface (paving, cobbles).
pub fn rock(name: &str) -> bool {
    const ROCK: [&str; 14] = ["granite", "basalt", "bedrock", "slate", "marble", "limestone", "sandstone", "obsidian", "tuff", "gneiss", "schist", "lava", "rock", "stone"];
    const BUILT: [&str; 11] = ["cobble", "brick", "pav", "flag", "block", "carved", "tile", "temple", "weapon", "wall", "field"];
    ROCK.iter().any(|w| name.contains(w)) && !BUILT.iter().any(|w| name.contains(w))
}

/// Volcanic ground (`volcanic`): cinders, ash, lava crust, pahoehoe, scoria.
pub fn volcanic(name: &str) -> bool {
    const WORDS: [&str; 7] = ["cinder", "cinders", "ash", "lava", "pahoehoe", "scoria", "tephra"];
    name.split(|c: char| c == '_' || c == '-').any(|w| WORDS.contains(&w))
}

/// A big tree a ruin's widest terrace takes before anything else
/// (`ruin_giant`): a strangler fig or a kapok.
pub fn ruin_giant(plant: &str) -> bool {
    plant.contains("fig") || plant.contains("kapok")
}

/// The classes a material's `tread` may name (creatures/sign.rs
/// `tread_of_name`), each read as the name it stands for.
pub const TREADS: [&str; 11] = ["snow", "mud", "sand", "litter", "needles", "moss", "wood", "gravel", "grass", "stone", "soil"];

/// Every value the library's entries take from their names, as
/// (property, entry names), for `--validate`. A rule that comes out false
/// is not listed: that is the default anyway.
pub fn report(lib: &Library) -> Vec<(&'static str, Vec<String>)> {
    let mut out: Vec<(&'static str, Vec<String>)> = Vec::new();
    let mut add = |prop: &'static str, name: &str| match out.iter_mut().find(|(p, _)| *p == prop) {
        Some((_, v)) => v.push(name.to_string()),
        None => out.push((prop, vec![name.to_string()])),
    };
    for m in &lib.materials {
        let named = m.coat_of.as_ref().unwrap_or(&m.name);
        if m.understory.is_none() && understory(named) {
            add("understory", &m.name);
        }
        if m.glints.is_none() && glints(named) {
            add("glints", &m.name);
        }
        if m.foliage.is_none() && leafy(named) {
            add("foliage", &m.name);
        }
        if m.rock.is_none() && rock(&m.name) {
            add("rock", &m.name);
        }
        if m.volcanic.is_none() && volcanic(&m.name) {
            add("volcanic", &m.name);
        }
        if m.surface.is_none() {
            add("surface", &m.name);
        }
        if m.tread.is_none() {
            add("tread", &m.name);
        }
        if m.sprites.is_none() && crate::mesh::sprites::guess(&named.to_uppercase().replace('_', " ")).is_some() {
            add("sprites", &m.name);
        }
    }
    for p in &lib.plants {
        if p.ruin_giant.is_none() && ruin_giant(&p.name) {
            add("ruin_giant", &p.name);
        }
    }
    out
}
