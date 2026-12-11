//! The build cache: a built world kept on disk, so loading it again (or
//! loading it as a neighbour or an atlas tile) is a file read rather than a
//! rebuild of four to six seconds.
//!
//! A cache file is `cache/worlds/NAME.bin` under the data root. It starts with
//! a key, and a file whose key differs from the one worked out now is never
//! read. The key hashes:
//!
//! - the build code: lur_world's and lur_base's source (`LUR_WORLD_SRC`, from
//!   build.rs);
//! - the world's own input files (world.json, chronicle.json, look.json,
//!   track.json, ground.bin and any other .json beside them, and its own
//!   `structures/`), and the same for
//!   every neighbour it names, since the seam reads their edges;
//! - every library folder a build reads (`LIB_DIRS`). This is broader than the
//!   world's reach, so an edit anywhere in those folders rebuilds every
//!   world once; a narrower key could miss what a build reads, and a wrong
//!   cache is worse than a slow load.
//!
//! The library itself is not in the file: it is loaded from JSON as before,
//! which also installs the world's material table, and handed to the cached
//! world on load.

use std::path::{Path, PathBuf};

/// Library folders a world build reads from.
pub const LIB_DIRS: [&str; 11] = ["biomes", "cities", "collectibles", "creatures", "habitats", "kits", "materials", "plants", "realms", "signs", "substances"];
/// Structures are read too, but are most of the library's bytes; they are
/// hashed the same way, listed apart only so the list above stays readable.
pub const LIB_STRUCTURES: &str = "structures";

/// Where world `name`'s cache file lives.
pub fn path(name: &str) -> PathBuf {
    crate::library::data_root().join("cache").join("worlds").join(format!("{name}.bin"))
}

/// Where world `name`'s cache file lives when it is a tile of atlas
/// `atlas`, built against the atlas's shared material table
/// (world/tiles.rs). One file per world and atlas, so changing the atlas
/// replaces it rather than leaving the old one behind.
pub fn tile_path(name: &str, atlas: &str) -> PathBuf {
    crate::library::data_root().join("cache").join("worlds").join(format!("{name}@{atlas}.bin"))
}

/// Whether the cache is turned off (`VG_NO_CACHE=1`), for timing builds and
/// for checking that a cached world matches a fresh one.
pub fn off() -> bool {
    std::env::var_os("VG_NO_CACHE").is_some()
}

/// The widest world cached, metres. A 1536 m world's file is 200-320 MB and
/// the size goes with the area, so Seattle's 5760 m would be several GB.
pub const MAX_M: f32 = 2048.0;

/// Whether world `name` is cached: the cache is on and the world is no wider
/// than `MAX_M`.
pub fn wanted(name: &str) -> bool {
    if off() {
        return false;
    }
    let size = std::fs::read_to_string(crate::worldload::world_dir(name).join("world.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.get("size_m").and_then(|s| s.as_f64()));
    size.is_some_and(|s| s as f32 <= MAX_M)
}

/// A 64-bit hash that is the same on every run and machine.
pub struct Hash(pub u64);

impl Hash {
    pub fn new() -> Hash {
        Hash(0x9e37_79b9_7f4a_7c15)
    }

    pub fn u64(&mut self, v: u64) {
        let x = (self.0 ^ v).wrapping_mul(0xff51_afd7_ed55_8ccd);
        self.0 = (x ^ (x >> 32)).wrapping_mul(0xc4ce_b9fe_1a85_ec53) ^ (x >> 29);
    }

    pub fn bytes(&mut self, b: &[u8]) {
        let mut it = b.chunks_exact(8);
        for c in &mut it {
            self.u64(u64::from_le_bytes(c.try_into().unwrap()));
        }
        let mut last = [0u8; 8];
        last[..it.remainder().len()].copy_from_slice(it.remainder());
        self.u64(u64::from_le_bytes(last) ^ (b.len() as u64) << 56);
    }

    pub fn str(&mut self, s: &str) {
        self.bytes(s.as_bytes());
    }
}

impl Default for Hash {
    fn default() -> Self {
        Self::new()
    }
}

/// Every file under `dir` (recursively), sorted, hashed with its path
/// relative to `dir`.
fn hash_tree(h: &mut Hash, dir: &Path) {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else {
                out.push(p);
            }
        }
    }
    let mut files = Vec::new();
    walk(dir, &mut files);
    files.sort();
    for f in files {
        let rel = f.strip_prefix(dir).unwrap_or(&f).to_string_lossy().replace('\\', "/");
        h.str(&rel);
        if let Ok(b) = std::fs::read(&f) {
            h.bytes(&b);
        }
    }
}

/// A world folder's build inputs: its top-level .json files and any .bin
/// other than the survey, which is measured from the build, not read by it.
fn hash_world_dir(h: &mut Hash, dir: &Path) {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect())
        .unwrap_or_default();
    files.retain(|p| {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let ext = p.extension().and_then(|x| x.to_str()).unwrap_or("");
        (ext == "json" || ext == "bin") && name != super::survey::FILE
    });
    files.sort();
    for f in files {
        h.str(&f.file_name().unwrap_or_default().to_string_lossy());
        if let Ok(b) = std::fs::read(&f) {
            h.bytes(&b);
        }
    }
}

/// The neighbours world `name` names in its world.json, by name.
pub fn neighbour_names(name: &str) -> Vec<String> {
    let dir = crate::worldload::world_dir(name);
    std::fs::read_to_string(dir.join("world.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.get("neighbours").cloned())
        .and_then(|v| serde_json::from_value::<super::seam::Neighbours>(v).ok())
        .unwrap_or_default()
        .list()
        .into_iter()
        .map(|(_, nb)| nb.world.clone())
        .collect()
}

/// The library part of the key: the same for every world, so it is worked
/// out once per run.
fn library_key() -> u64 {
    static KEY: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *KEY.get_or_init(|| {
        let root = crate::library::data_root().join("library");
        let mut h = Hash::new();
        for d in LIB_DIRS.iter().chain(std::iter::once(&LIB_STRUCTURES)) {
            h.str(d);
            hash_tree(&mut h, &root.join(d));
        }
        h.0
    })
}

/// The key for world `name` as its files and the code stand now.
pub fn key(name: &str) -> u64 {
    let mut h = Hash::new();
    h.str(env!("LUR_WORLD_SRC"));
    h.u64(library_key());
    // The world and, recursively, the neighbours whose edges it meets; each
    // world is hashed once even where links form a loop.
    let mut seen = std::collections::BTreeSet::new();
    let mut todo = vec![name.to_string()];
    while let Some(w) = todo.pop() {
        if !seen.insert(w.clone()) {
            continue;
        }
        todo.extend(neighbour_names(&w));
    }
    for w in &seen {
        h.str(w);
        let dir = crate::worldload::world_dir(w);
        hash_world_dir(&mut h, &dir);
        // The structures it keeps for itself (`Library::add_own_structures`).
        hash_world_dir(&mut h, &dir.join("structures"));
    }
    h.0
}

/// The first bytes of a cache file. After them come the key, where the trees
/// start, the fields of `cached_fields`, and last the trees and their grid,
/// so an atlas tile far from the player can be read without its trees
/// (`read_opts`) and its trees alone read later (`read_trees`).
const MAGIC: &[u8; 8] = b"VGWCACH2";
const HEAD: usize = 24;

/// Every field of `World` the file holds before the trees, in the order it
/// holds them. The rest (`def`, `look`, `dir`, `lib`, `survey`) are read from
/// the world's folder and the library on load. Reading builds a `World`
/// literal from this list and `trees` and `tree_grid`, so a field added to
/// `World` and left out here fails to compile.
macro_rules! cached_fields {
    ($m:ident) => {
        $m!(
            f shapes placed doors placed_grid items item_keys pois areas signs lamps glows beacons vents biome_mats rock strata
            strata_level seam_rock tubes towers bones growths when shown standing city ribbons circuits cloth roosts site realm_swaps realm_mist spawn
            spawn_yaw log warnings build_ms
        )
    };
}

/// Write `w` to `path` under `key`: to a temporary file, then renamed, so a
/// run that stops halfway leaves no half file behind.
pub fn write(w: &super::fields::World, key: u64, path: &Path) -> Result<(), String> {
    use std::io::{Seek, Write};
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let file = std::fs::File::create(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
    let mut out = std::io::BufWriter::with_capacity(1 << 20, file);
    let res = (|| -> Result<(), String> {
        out.write_all(MAGIC).map_err(|e| e.to_string())?;
        out.write_all(&key.to_le_bytes()).map_err(|e| e.to_string())?;
        out.write_all(&0u64.to_le_bytes()).map_err(|e| e.to_string())?;
        macro_rules! put {
            ($($n:ident)*) => { $( bincode::serialize_into(&mut out, &w.$n).map_err(|e| format!("{}: {e}", stringify!($n)))?; )* };
        }
        cached_fields!(put);
        let at = out.stream_position().map_err(|e| e.to_string())?;
        put!(trees tree_grid);
        out.seek(std::io::SeekFrom::Start(16)).map_err(|e| e.to_string())?;
        out.write_all(&at.to_le_bytes()).map_err(|e| e.to_string())?;
        out.flush().map_err(|e| e.to_string())
    })();
    drop(out);
    if let Err(e) = res {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}

/// What `read` found.
pub enum Read {
    /// The world, read back.
    Hit(Box<super::fields::World>),
    /// No usable file, and why (missing, stale, broken); the library is
    /// handed back for the build.
    Miss(&'static str, crate::library::Library),
}

/// Read world `dir`'s cached build from `path` if its key is `key`, with
/// `lib` as its library (already loaded for this world, its material table
/// installed).
pub fn read(dir: &Path, lib: crate::library::Library, key: u64, path: &Path) -> Read {
    read_opts(dir, lib, key, path, true)
}

/// `read`, leaving the trees in the file unless `trees`: the world comes
/// back with none.
pub fn read_opts(dir: &Path, lib: crate::library::Library, key: u64, path: &Path, trees: bool) -> Read {
    use std::io::Read as _;
    let Ok(mut file) = std::fs::File::open(path) else {
        return Read::Miss("missing", lib);
    };
    let mut head = [0u8; HEAD];
    if file.read_exact(&mut head).is_err() || &head[..8] != MAGIC {
        return Read::Miss("broken", lib);
    }
    if u64::from_le_bytes(head[8..16].try_into().unwrap()) != key {
        return Read::Miss("stale", lib);
    }
    let at = u64::from_le_bytes(head[16..24].try_into().unwrap()) as usize;
    let mut data = Vec::new();
    let read = if trees { file.read_to_end(&mut data).map(|_| ()) } else { (&mut file).take(at.saturating_sub(HEAD) as u64).read_to_end(&mut data).map(|_| ()) };
    if read.is_err() || at < HEAD || data.len() < at - HEAD {
        return Read::Miss("broken", lib);
    }
    let (body, rest) = data.split_at(at - HEAD);
    match decode(dir, lib, body, trees.then_some(rest), path) {
        Ok(w) => Read::Hit(Box::new(w)),
        Err((e, lib)) => {
            eprintln!("{e}");
            Read::Miss("broken", lib)
        }
    }
}

/// The grown plants of the world cached at `path` under `key`, read without
/// the rest of the file past them: an atlas tile's whole trees, read back as
/// the player comes near (world/far.rs). The fields before them are read and
/// dropped, in `cached_fields` order. None when the file is missing, stale
/// or broken.
pub fn read_trees(path: &Path, key: u64) -> Option<Vec<super::gen::Tree>> {
    use std::io::{Read as _, Seek};
    let mut file = std::fs::File::open(path).ok()?;
    let mut head = [0u8; HEAD];
    file.read_exact(&mut head).ok()?;
    if &head[..8] != MAGIC || u64::from_le_bytes(head[8..16].try_into().unwrap()) != key {
        return None;
    }
    let at = u64::from_le_bytes(head[16..24].try_into().unwrap());
    file.seek(std::io::SeekFrom::Start(at)).ok()?;
    bincode::deserialize_from(std::io::BufReader::with_capacity(1 << 20, file)).ok()
}

const FAR_MAGIC: &[u8; 8] = b"VGWFAR01";

/// The far copies of a tile's trees (world/far.rs) kept beside its build
/// cache, for `key` (the tile's build key with the far level in it). None
/// when missing or stale.
pub fn read_far(path: &Path, key: u64) -> Option<Vec<super::gen::Tree>> {
    let data = std::fs::read(path).ok()?;
    if data.len() < 16 || &data[..8] != FAR_MAGIC || u64::from_le_bytes(data[8..16].try_into().unwrap()) != key {
        return None;
    }
    bincode::deserialize(&data[16..]).ok()
}

/// Write `trees` for `read_far`.
pub fn write_far(path: &Path, key: u64, trees: &[super::gen::Tree]) -> Result<(), String> {
    let mut out = Vec::with_capacity(1 << 20);
    out.extend_from_slice(FAR_MAGIC);
    out.extend_from_slice(&key.to_le_bytes());
    bincode::serialize_into(&mut out, trees).map_err(|e| e.to_string())?;
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(&tmp, &out).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}

const MAP_MAGIC: &[u8; 8] = b"VGWMAP01";

/// A tile's overhead map (world/atlas.rs), `px` square RGBA, from the file
/// beside its build cache, when it was written for `key`.
pub fn read_map(path: &Path, key: u64) -> Option<(usize, Vec<u8>)> {
    let data = std::fs::read(path).ok()?;
    if data.len() < 20 || &data[..8] != MAP_MAGIC || u64::from_le_bytes(data[8..16].try_into().unwrap()) != key {
        return None;
    }
    let px = u32::from_le_bytes(data[16..20].try_into().unwrap()) as usize;
    let img = miniz_oxide::inflate::decompress_to_vec(&data[20..]).ok()?;
    (img.len() == px * px * 4).then_some((px, img))
}

/// Write a tile's overhead map for `read_map`, deflated.
pub fn write_map(path: &Path, key: u64, px: usize, img: &[u8]) -> Result<(), String> {
    let mut out = Vec::with_capacity(img.len() / 4);
    out.extend_from_slice(MAP_MAGIC);
    out.extend_from_slice(&key.to_le_bytes());
    out.extend_from_slice(&(px as u32).to_le_bytes());
    out.extend_from_slice(&miniz_oxide::deflate::compress_to_vec(img, 6));
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(&tmp, &out).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The world in `body`, or the error and the library back.
/// The trees and their grid are read from `trees`, or left empty without it.
fn decode(dir: &Path, lib: crate::library::Library, body: &[u8], trees: Option<&[u8]>, path: &Path) -> Result<super::fields::World, (String, crate::library::Library)> {
    let def = std::fs::read_to_string(dir.join("world.json"))
        .map_err(|e| e.to_string())
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).map_err(|e| e.to_string()))
        .and_then(|v| crate::library::parse_known::<super::fields::WorldDef>(v, |_| {}).map_err(|e| e.to_string()));
    let def = match def {
        Ok(d) => d,
        Err(e) => return Err((format!("world.json: {e}"), lib)),
    };
    let (look, _) = crate::library::load_world_look(dir);
    let (trees, tree_grid) = match trees {
        Some(mut t) => {
            let got = (|| -> Result<_, String> {
                let trees: Vec<super::gen::Tree> = bincode::deserialize_from(&mut t).map_err(|e| format!("{}: trees: {e}", path.display()))?;
                let grid = bincode::deserialize_from(&mut t).map_err(|e| format!("{}: tree_grid: {e}", path.display()))?;
                if !t.is_empty() {
                    return Err(format!("{}: {} bytes left over", path.display(), t.len()));
                }
                Ok((trees, grid))
            })();
            match got {
                Ok(v) => v,
                Err(e) => return Err((e, lib)),
            }
        }
        None => (Vec::new(), Default::default()),
    };
    let mut r: &[u8] = body;
    // Each field is read into a local first, so a failure can still hand
    // the library back.
    macro_rules! get {
        ($($n:ident)*) => {{
            let res = (|| -> Result<_, String> {
                Ok(($( {
                    let v = bincode::deserialize_from(&mut r).map_err(|e| format!("{}: {}: {e}", path.display(), stringify!($n)))?;
                    v
                }, )*))
            })();
            match res {
                Err(e) => return Err((e, lib)),
                Ok(($($n,)*)) => super::fields::World { def, look, dir: dir.to_path_buf(), lib, survey: None, trees, tree_grid, $($n,)* },
            }
        }};
    }
    let w = cached_fields!(get);
    if !r.is_empty() {
        let lib = w.lib;
        return Err((format!("{}: {} bytes left over", path.display(), r.len()), lib));
    }
    Ok(w)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A world read back from its cache file is the world that was written:
    /// the survey key hashes its fields, structures, plants, lamps, roads and
    /// material table, and the generator's ground agrees column for column.
    #[test]
    fn a_world_reads_back_as_written() {
        let name = "porch";
        let dir = crate::worldload::world_dir(name);
        let (lib, _) = crate::worldload::library_for(name);
        let built = crate::world::chronicle::build_world(&dir, lib).expect("porch builds");
        let tmp = std::env::temp_dir().join(format!("world_cache_test_{}", std::process::id()));
        let path = tmp.join("porch.bin");
        write(&built, 42, &path).expect("written");
        let (lib, _) = crate::worldload::library_for(name);
        let lib = match read(&dir, lib, 41, &path) {
            Read::Miss("stale", lib) => lib,
            _ => panic!("a file for another key is stale"),
        };
        let back = match read(&dir, lib, 42, &path) {
            Read::Hit(w) => *w,
            Read::Miss(why, _) => panic!("not read back: {why}"),
        };
        let _ = std::fs::remove_dir_all(&tmp);
        assert_eq!(crate::world::survey::key(&built), crate::world::survey::key(&back));
        assert_eq!((built.trees.len(), built.placed.len(), built.spawn), (back.trees.len(), back.placed.len(), back.spawn));
        let (a, b) = (crate::world::gen::Generator::with_world(std::sync::Arc::new(built)), crate::world::gen::Generator::with_world(std::sync::Arc::new(back)));
        for k in 0..64 {
            let (x, z) = (k as f32 * 3.7 + 10.0, k as f32 * 2.9 + 20.0);
            assert_eq!(a.height(x, z), b.height(x, z));
        }
    }
}
