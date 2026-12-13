//! A small library and one small world for tests, under
//! `crates/lur_world/tests/fixture/`: nine materials, a tree and a herb, a
//! land biome and a seabed, two habitats, one animal, one structure, and a
//! 256 m island that uses only those.
//!
//! The shipped library takes most of a second to load and a shipped world
//! seconds to build, and a test that only needs a library or a world to
//! hand to the code under test should not pay for either, or break when
//! shipped content changes. A test that asserts something about shipped
//! content (a named material, a real world's hash) stays on the shipped
//! library.
//!
//! Every fixture entry is named `fix_*`, so none can be taken for a shipped
//! entry. Nothing here writes to disk: the world is built with
//! `chronicle::build_world`, which goes round the build cache, and no survey
//! is measured.

use crate::library::Library;
use crate::world::fields::World;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

/// The folder holding the fixture's `library/` and `worlds/`: what
/// `Library::load` takes as its root.
pub fn root() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixture"))
}

/// The fixture world's folder.
pub fn world_dir() -> PathBuf {
    root().join("worlds").join("fixture")
}

/// The fixture library as `Library::load` gives it, with a voxel id for
/// every material. Loaded once for the test binary.
pub fn library() -> &'static Library {
    static LIB: OnceLock<Library> = OnceLock::new();
    LIB.get_or_init(|| {
        let (lib, errors) = Library::load(&root());
        assert!(errors.is_empty(), "the fixture library has errors: {errors:#?}");
        lib
    })
}

/// The fixture library installed as the material table, and the lock that
/// keeps it installed: hold the guard for as long as the test asks the
/// table about a fixture material's id (`matlib::table_lock`).
pub fn installed() -> (&'static Library, crate::world::matlib::TableGuard) {
    let table = crate::world::matlib::table_lock();
    let lib = library();
    crate::world::matlib::install(lib);
    (lib, table)
}

/// A copy of the fixture library as the game loads one for a world
/// (`worldload::whole_library_for` and `library_for`): ids for the materials
/// the fixture world reaches, and only its biomes. It does not install the
/// material table; a test that asks the table questions takes
/// `matlib::table_lock` and installs this itself.
pub fn world_library() -> Library {
    let files = crate::worldload::WorldFiles::at(&world_dir());
    let (lib, errors) = crate::worldload::for_world(library().clone(), &root().join("library"), &files, false);
    assert!(errors.is_empty(), "the fixture world's library: {errors:?}");
    lib
}

/// The fixture world, built once for the test binary with `world_library`.
pub fn world() -> Arc<World> {
    static WORLD: OnceLock<Arc<World>> = OnceLock::new();
    WORLD
        .get_or_init(|| {
            let world = crate::world::chronicle::build_world(&world_dir(), world_library()).unwrap_or_else(|e| panic!("the fixture world does not build: {e}"));
            Arc::new(world)
        })
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fixture is worth using only while it is a whole, clean world: it
    /// loads with no errors, builds with no warnings, and has the land, sea,
    /// plants and biomes a test would expect to find in a world.
    #[test]
    fn the_fixture_loads_and_builds_cleanly() {
        let lib = library();
        assert!(lib.materials.iter().all(|m| m.name.starts_with("fix_")), "a fixture material without the fix_ prefix");
        assert!(lib.materials.iter().all(|m| lib.material(&m.name).is_some()), "a fixture material has no id");
        let w = world();
        assert!(w.warnings.is_empty(), "{:#?}", w.warnings);
        let sea = w.def.sea_level_m;
        let (mut land, mut water) = (0, 0);
        for h in &w.f.h {
            if *h > sea {
                land += 1;
            } else {
                water += 1;
            }
        }
        assert!(land > 0 && water > 0, "{land} cells of land and {water} of sea");
        assert_eq!(w.lib.biomes.len(), 2, "the land biome and the seabed");
        assert!(!w.trees.is_empty(), "no plant was placed");
        assert_eq!((w.placed.len(), w.lamps.len()), (1, 1), "the cairn and its lamp");
        for name in ["fix_turf", "fix_soil", "fix_rock", "fix_sand", "fix_bark", "fix_leaf"] {
            assert!(w.lib.material(name).is_some(), "the fixture world does not reach {name}");
        }
    }

    /// The fixture shares no entry name with the shipped library, so the
    /// two can never be confused if both are ever loaded.
    #[test]
    fn no_fixture_entry_has_a_shipped_name() {
        let shipped = crate::library::data_root().join("library");
        let mut clashes = Vec::new();
        for kind in std::fs::read_dir(root().join("library")).expect("the fixture library").flatten() {
            for entry in std::fs::read_dir(kind.path()).expect("a kind's folder").flatten() {
                if shipped.join(kind.file_name()).join(entry.file_name()).exists() {
                    clashes.push(entry.path().display().to_string());
                }
            }
        }
        assert!(clashes.is_empty(), "{clashes:#?}");
        assert!(!crate::library::data_root().join("worlds").join("fixture").exists(), "a shipped world is called fixture");
    }
}
