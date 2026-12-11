//! What a material is made of, as the things that break, dig and wear it
//! see it: how hard it is (`hardness`, packed soil 1) and how fast it
//! weathers (`weathering`, timber 1). Defined in `library/substances/`
//! (library/substance.rs); each material is given one when the material
//! table is installed (`matlib::install`), and read here per voxel at the
//! moment it is edited or decayed, never while it is drawn.
//!
//! A material is the substance that names it in `materials`; else the one
//! with the longest `match` fragment in its name; else the one its class
//! falls to: leaves and flowers `foliage`, grass `turf`, and by how it
//! drives (world/surface.rs) `soil`, `sand`, `mud`, `snow`, `ice` or
//! `stone`. One with no substance at all (a library without the folder)
//! is hardness 1, weathering 1.

use crate::library::SubstanceDef;
use crate::world::material::{Mat, AIR};
use crate::world::matlib;
use crate::world::surface::Surface;

/// One substance as the game reads it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Substance {
    pub name: &'static str,
    /// Packed soil 1; infinite when nothing breaks it.
    pub hardness: f32,
    /// Timber 1.
    pub weathering: f32,
}

impl Substance {
    pub fn of(d: &SubstanceDef) -> Substance {
        Substance {
            name: Box::leak(d.name.clone().into_boxed_str()),
            hardness: if d.unbreakable { f32::INFINITY } else { d.hardness.max(0.01) },
            weathering: d.weathering.max(0.0),
        }
    }
}

/// The force of a shovel, the player's pick (`Game::dig`): packed soil
/// comes away as far as the blade reaches, harder ground less.
pub const SHOVEL: f32 = 1.0;
/// A tool driven by a motor or a charge: the arena's drill and digger
/// (`Combat::bite`, `Combat::pit`). Brick and sandstone come away whole.
pub const DRILL: f32 = 2.5;
/// A blast or a bore (`Combat::crater`, `Combat::bore`): anything up to
/// concrete and plain stone goes as far as the blast reaches; granite and
/// iron hold back a little.
pub const BLAST: f32 = 4.0;

/// The substance a material named `name` (lower case) is, by the rules in
/// the module notes: an index into `defs`. `fallback` is the class name it
/// falls to when no substance names or matches it.
pub fn resolve(defs: &[SubstanceDef], name: &str, fallback: &str) -> Option<usize> {
    if let Some(i) = defs.iter().position(|d| d.materials.iter().any(|m| m == name)) {
        return Some(i);
    }
    let mut best: Option<(usize, usize)> = None;
    for (i, d) in defs.iter().enumerate() {
        for k in &d.names {
            if name.contains(k.as_str()) && best.is_none_or(|(len, _)| k.len() > len) {
                best = Some((k.len(), i));
            }
        }
    }
    best.map(|b| b.1).or_else(|| defs.iter().position(|d| d.name == fallback))
}

/// The class a material falls to when no substance names or matches it.
pub fn fallback(surface: Surface, foliage: bool, understory: bool) -> &'static str {
    if foliage {
        return "foliage";
    }
    if understory {
        return "turf";
    }
    match surface {
        Surface::Grass => "turf",
        Surface::Mud => "mud",
        Surface::Snow => "snow",
        Surface::SandSoft | Surface::SandWet => "sand",
        Surface::Hardpack => "soil",
        Surface::Ice => "ice",
        Surface::Rock => "stone",
    }
}

/// How far, as a share of a blow's own reach, a blow of `force` takes
/// material `m` away: 1 for anything as soft as the force or softer, the
/// cube root of force over hardness for harder (a ball with that share of
/// the radius holds force / hardness of the volume), 0 for what nothing
/// breaks. Air gives way entirely.
pub fn reach(m: Mat, force: f32) -> f32 {
    if m == AIR {
        return 1.0;
    }
    share(matlib::hardness(m), force)
}

/// `reach` for a substance of hardness `h`.
pub fn share(h: f32, force: f32) -> f32 {
    if h.is_infinite() {
        0.0
    } else {
        (force / h).cbrt().min(1.0)
    }
}

/// Whether anything breaks material `m` at all: a tear or a single bite
/// takes any voxel but one that is `unbreakable`.
pub fn breaks(m: Mat) -> bool {
    matlib::hardness(m).is_finite()
}

/// Whether a blow of `force` reaching `r` takes material `m` at distance
/// `d` from where it struck (any unit, the same for both).
pub fn gives_way(m: Mat, force: f32, d: f32, r: f32) -> bool {
    d <= r * reach(m, force)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn def(name: &str, materials: &[&str], names: &[&str]) -> SubstanceDef {
        serde_json::from_value(serde_json::json!({"name": name, "materials": materials, "match": names})).unwrap()
    }

    #[test]
    fn named_beats_the_longest_fragment_and_that_beats_the_class() {
        let defs = vec![def("stone", &[], &["stone"]), def("sandstone", &[], &["sandstone"]), def("timber", &["cedar_shingle_red"], &["plank"]), def("soil", &[], &[])];
        assert_eq!(resolve(&defs, "navajo_sandstone", "stone"), Some(1));
        assert_eq!(resolve(&defs, "lichened_stone", "stone"), Some(0));
        assert_eq!(resolve(&defs, "cedar_shingle_red", "stone"), Some(2));
        assert_eq!(resolve(&defs, "path_dirt", "soil"), Some(3));
        assert_eq!(resolve(&defs, "path_dirt", "nothing"), None);
    }

    #[test]
    fn a_harder_substance_gives_way_less_far_and_an_unbreakable_one_not_at_all() {
        let soft = Substance::of(&serde_json::from_value(serde_json::json!({"name": "soil", "hardness": 1.0})).unwrap());
        let hard = Substance::of(&serde_json::from_value(serde_json::json!({"name": "granite", "hardness": 8.0})).unwrap());
        let stand = Substance::of(&serde_json::from_value(serde_json::json!({"name": "stand", "unbreakable": true})).unwrap());
        assert_eq!(share(soft.hardness, SHOVEL), 1.0);
        assert!((share(hard.hardness, SHOVEL) - 0.5).abs() < 1e-6, "an eighth of the volume is half the radius");
        assert_eq!(share(hard.hardness, BLAST * 2.0), 1.0);
        assert_eq!(share(stand.hardness, BLAST), 0.0);
    }
}
