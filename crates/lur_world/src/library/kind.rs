//! The kinds of library entry, and the table each is loaded into.
//!
//! A kind is one folder under `library/` and the type its files are read
//! as. Everything that has to know every kind goes through one list,
//! `library_kinds!` below: the `Library` struct and its loader (mod.rs), the
//! folders the build cache hashes (world/cache.rs), the folders a world's
//! reach follows names into (worldload.rs), and the checks `--validate` runs
//! (src/libcheck.rs). Adding a kind is an `impl Kind` for its type and a line
//! in that list; the game will not compile until src/libcheck.rs says how to
//! check it.

use super::*;
use crate::inherit::Rules;
use std::ops::{Deref, DerefMut};

/// One kind of library entry.
pub trait Kind: for<'de> Deserialize<'de> + Send {
    /// Its folder under `library/`.
    const DIR: &'static str;
    /// What a message calls one entry of it ("city kit", "material").
    const WHAT: &'static str;
    /// Whether an entry may name a parent with `like` (inherit.rs).
    const INHERITS: bool = false;
    /// How a child's keys combine with its parent's, for a kind that
    /// inherits: only the keys this kind has (inherit.rs).
    const RULES: Rules = Rules::PLAIN;
    /// Whether a world build reads the folder, so the build cache's key
    /// hashes it (world/cache.rs). False for what only the game reads once
    /// the world is built: weapons, effects, the juice layer.
    const BUILDS: bool = true;
    /// Whether its files name materials or other entries, so a world's reach
    /// follows a name into the file of that name (`worldload::reach`).
    const NAMES_OTHERS: bool = false;
    /// Whether the table keeps each entry's JSON as it is after `like`
    /// (`Table::json`), for reach to walk in place of the file.
    const KEEPS_JSON: bool = false;

    fn name(&self) -> &str;
}

/// What code that is not generic over the kind needs to know of one.
#[derive(Clone, Copy, Debug)]
pub struct KindInfo {
    pub dir: &'static str,
    pub what: &'static str,
    pub inherits: bool,
    pub builds: bool,
    pub names_others: bool,
}

impl KindInfo {
    pub const fn of<T: Kind>() -> KindInfo {
        KindInfo { dir: T::DIR, what: T::WHAT, inherits: T::INHERITS, builds: T::BUILDS, names_others: T::NAMES_OTHERS }
    }
}

/// The entries of one kind, in file-name order, and where each name is.
/// Reads as a slice of the entries. Entries are added and removed through
/// the table's own methods, which keep the index in step.
#[derive(Clone)]
pub struct Table<T> {
    items: Vec<T>,
    /// Name -> position, the first of any duplicates (validate reports
    /// those), built once at load: worldgen looks names up for every tree
    /// and chunk.
    index: HashMap<String, usize>,
    /// Each entry's JSON by name with its `like` parents merged in and the
    /// `like` taken out, for a kind that keeps it (`Kind::KEEPS_JSON`): what
    /// `worldload::reach` follows, so a list a child replaces, or a bark it
    /// swaps for its own, reaches nothing. Empty for the other kinds.
    pub json: HashMap<String, serde_json::Value>,
}

impl<T> Default for Table<T> {
    fn default() -> Self {
        Table { items: Vec::new(), index: HashMap::new(), json: HashMap::new() }
    }
}

impl<T> Deref for Table<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.items
    }
}

impl<T> DerefMut for Table<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        &mut self.items
    }
}

impl<'a, T> IntoIterator for &'a Table<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

impl<'a, T> IntoIterator for &'a mut Table<T> {
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.items.iter_mut()
    }
}

impl<T: Kind> From<Vec<T>> for Table<T> {
    fn from(items: Vec<T>) -> Self {
        Table::new(items)
    }
}

impl<T: Kind> Table<T> {
    pub fn new(items: Vec<T>) -> Table<T> {
        let mut t = Table { items, index: HashMap::new(), json: HashMap::new() };
        t.reindex();
        t
    }

    /// The entries as a slice, for code written when the table was a `Vec`.
    pub fn as_slice(&self) -> &[T] {
        &self.items
    }

    /// Where the entry called `name` is.
    pub fn at(&self, name: &str) -> Option<usize> {
        self.index.get(name).copied()
    }

    /// The entry called `name`.
    pub fn named(&self, name: &str) -> Option<&T> {
        self.at(name).map(|i| &self.items[i])
    }

    pub fn push(&mut self, item: T) {
        let i = self.items.len();
        self.index.entry(item.name().to_string()).or_insert(i);
        self.items.push(item);
    }

    pub fn extend(&mut self, items: impl IntoIterator<Item = T>) {
        for item in items {
            self.push(item);
        }
    }

    /// Keep the entries `keep` passes, in their order.
    pub fn retain(&mut self, keep: impl FnMut(&T) -> bool) {
        self.items.retain(keep);
        self.reindex();
    }

    /// Work the index out again, after an entry was renamed in place.
    pub fn reindex(&mut self) {
        self.index.clear();
        for (i, item) in self.items.iter().enumerate() {
            self.index.entry(item.name().to_string()).or_insert(i);
        }
    }
}

/// Every kind of library entry: the field of `Library` that holds it and
/// the type its files are read as, in the order they load. Calls the macro
/// named with the whole list, so each user makes of it what it needs.
#[macro_export]
macro_rules! library_kinds {
    ($with:ident) => {
        $with! {
            materials: $crate::library::MaterialDef,
            plants: $crate::library::PlantDef,
            structures: $crate::library::StructureDef,
            /// Route kits: cross-sections for roads, fences, bridges (world/route).
            kits: $crate::world::route::kit::KitDef,
            /// City kits: what an imported city is made of, and what to make of it
            /// instead (world/city.rs `Kit`).
            cities: $crate::world::city::Kit,
            creatures: $crate::library::CreatureDef,
            /// One world's biomes once `keep_biomes` has run. A biome is stored per
            /// cell as a byte: its position here.
            biomes: $crate::library::BiomeDef,
            /// Cave kinds: what a hollow under the land is like (library/cave.rs).
            caves: $crate::library::CaveDef,
            /// The kinds of ground biomes are instances of (`BiomeDef::habitat`).
            habitats: $crate::library::HabitatDef,
            /// What materials are made of: how hard they break and how fast they
            /// weather (`library/substances/`, world/substance.rs).
            substances: $crate::library::SubstanceDef,
            /// Which worlds life comes from (`realms` on species, biomes, worlds).
            realms: $crate::library::RealmDef,
            collectibles: $crate::library::CollectibleDef,
            /// How signs look (world/places.rs).
            signs: $crate::world::places::SignStyle,
            /// The guns a shooter world may hand out (combat/).
            weapons: $crate::library::WeaponDef,
            /// Particle effects: dust, splashes, chips, falling leaves (fx/).
            fx: $crate::defs::fx::FxDef,
            /// How its words are lettered (juice/lettering.rs).
            lettering: $crate::defs::lettering::StyleDef,
            /// The juice layer's recipes (juice/).
            juice: $crate::defs::recipe::RecipeDef,
        }
    };
}

// Materials inherit (`"like": "quartzite", "shade": 0.78`), so a variant of
// a texture is a few lines.
impl Kind for MaterialDef {
    const DIR: &'static str = "materials";
    const WHAT: &'static str = "material";
    const INHERITS: bool = true;
    const RULES: Rules = Rules {
        merged: &["texture", "top", "bottom"],
        merged_inner: &["calm"],
        recipes: &["texture", "top", "bottom"],
        own: &["name", "version", "introduced_by", "notes", "like", "id", "was"],
        ..Rules::PLAIN
    };
    fn name(&self) -> &str {
        &self.name
    }
}

impl Kind for PlantDef {
    const DIR: &'static str = "plants";
    const WHAT: &'static str = "plant";
    const INHERITS: bool = true;
    const RULES: Rules = Rules {
        own: &["name", "version", "introduced_by", "notes", "like", "rarity", "morphs"],
        scaled: &["height", "trunk_radius", "crown_radius"],
        ..Rules::PLAIN
    };
    const NAMES_OTHERS: bool = true;
    const KEEPS_JSON: bool = true;
    fn name(&self) -> &str {
        &self.name
    }
}

impl Kind for StructureDef {
    const DIR: &'static str = "structures";
    const WHAT: &'static str = "structure";
    const NAMES_OTHERS: bool = true;
    fn name(&self) -> &str {
        &self.name
    }
}

impl Kind for crate::world::route::kit::KitDef {
    const DIR: &'static str = "kits";
    const WHAT: &'static str = "kit";
    const NAMES_OTHERS: bool = true;
    fn name(&self) -> &str {
        &self.name
    }
}

// City kits inherit (`"like": "modern"`), so a theme is a short file. A
// child's keys replace its parent's whole, which is the plain rules.
impl Kind for crate::world::city::Kit {
    const DIR: &'static str = "cities";
    const WHAT: &'static str = "city kit";
    const INHERITS: bool = true;
    const NAMES_OTHERS: bool = true;
    fn name(&self) -> &str {
        &self.name
    }
}

impl Kind for CreatureDef {
    const DIR: &'static str = "creatures";
    const WHAT: &'static str = "creature";
    const INHERITS: bool = true;
    const RULES: Rules = Rules {
        merged: &["colors", "behaviour", "in_water", "vary"],
        own: &["name", "version", "introduced_by", "notes", "like", "rarity", "morphs", "forms"],
        scaled: &["voxel", "half_w", "height"],
        scaled_in: &[("behaviour", "fly_height")],
        voiced: &["behaviour", "in_water"],
        extra_ops: true,
        folded: &[("in_water", "behaviour")],
        ..Rules::PLAIN
    };
    fn name(&self) -> &str {
        &self.name
    }
}

// Biomes inherit (`"like": "city_park"`), lists replaced whole. Reach walks
// a biome's kept JSON and never its file (`worldload::reach`), so the kind
// does not set `NAMES_OTHERS`.
impl Kind for BiomeDef {
    const DIR: &'static str = "biomes";
    const WHAT: &'static str = "biome";
    const INHERITS: bool = true;
    const RULES: Rules = Rules {
        own: &["name", "version", "introduced_by", "notes", "like", "abstract"],
        lists: &crate::inherit::LISTS,
        ..Rules::PLAIN
    };
    const KEEPS_JSON: bool = true;
    fn name(&self) -> &str {
        &self.name
    }
}

// Cave kinds inherit (`"like": "limestone_cave"`), their shape, pacing and
// light merged key by key, so a new kind is a few lines over an old one.
impl Kind for CaveDef {
    const DIR: &'static str = "caves";
    const WHAT: &'static str = "cave kind";
    const INHERITS: bool = true;
    const RULES: Rules = Rules { merged: &["shape", "pacing", "light"], ..Rules::PLAIN };
    const NAMES_OTHERS: bool = true;
    fn name(&self) -> &str {
        &self.name
    }
}

impl Kind for HabitatDef {
    const DIR: &'static str = "habitats";
    const WHAT: &'static str = "habitat";
    fn name(&self) -> &str {
        &self.name
    }
}

impl Kind for SubstanceDef {
    const DIR: &'static str = "substances";
    const WHAT: &'static str = "substance";
    fn name(&self) -> &str {
        &self.name
    }
}

impl Kind for RealmDef {
    const DIR: &'static str = "realms";
    const WHAT: &'static str = "realm";
    fn name(&self) -> &str {
        &self.name
    }
}

impl Kind for CollectibleDef {
    const DIR: &'static str = "collectibles";
    const WHAT: &'static str = "collectible";
    fn name(&self) -> &str {
        &self.name
    }
}

impl Kind for crate::world::places::SignStyle {
    const DIR: &'static str = "signs";
    const WHAT: &'static str = "sign";
    const NAMES_OTHERS: bool = true;
    fn name(&self) -> &str {
        &self.name
    }
}

impl Kind for WeaponDef {
    const DIR: &'static str = "weapons";
    const WHAT: &'static str = "weapon";
    const BUILDS: bool = false;
    fn name(&self) -> &str {
        &self.name
    }
}

impl Kind for crate::defs::fx::FxDef {
    const DIR: &'static str = "fx";
    const WHAT: &'static str = "effect";
    const BUILDS: bool = false;
    fn name(&self) -> &str {
        &self.name
    }
}

impl Kind for crate::defs::lettering::StyleDef {
    const DIR: &'static str = "lettering";
    const WHAT: &'static str = "lettering style";
    const BUILDS: bool = false;
    fn name(&self) -> &str {
        &self.name
    }
}

impl Kind for crate::defs::recipe::RecipeDef {
    const DIR: &'static str = "juice";
    const WHAT: &'static str = "juice recipe";
    const BUILDS: bool = false;
    fn name(&self) -> &str {
        &self.name
    }
}
