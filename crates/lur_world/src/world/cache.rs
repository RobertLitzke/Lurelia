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
//! - every library folder a build reads (`lib_dirs`). This is broader than the
//!   world's reach, so an edit anywhere in those folders rebuilds every
//!   world once; a narrower key could miss what a build reads, and a wrong
//!   cache is worse than a slow load.
//!
//! The file is deflated (about a third of the size, and under half a second
//! more to read a 1536 m world), and the folder is held under a cap
//! (`evict`): 16 GB, or `VOXEL_CACHE_CAP_GB`. A file written before the
//! format last changed is stale, like one with another key.
//!
//! The library itself is not in the file: it is loaded from JSON as before,
//! which also installs the world's material table, and handed to the cached
//! world on load.

use crate::worldload::WorldFiles;
use std::path::{Path, PathBuf};

/// Library folders a world build reads from: those of the kinds that say so
/// (`Kind::BUILDS`), in the order the key has always hashed them, which is by
/// name with the structures, most of the library's bytes, after the rest.
pub fn lib_dirs() -> Vec<&'static str> {
    use crate::library::Kind;
    let structures = crate::library::StructureDef::DIR;
    let mut dirs: Vec<&'static str> = crate::library::Library::KINDS.iter().filter(|k| k.builds).map(|k| k.dir).collect();
    dirs.sort_by_key(|d| (*d == structures, *d));
    dirs
}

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
    lur_base::knob::VG_NO_CACHE.is_set()
}

/// The widest world cached, metres. A 1536 m world's file is 200-320 MB and
/// the size goes with the area, so Seattle's 5760 m would be several GB.
pub const MAX_M: f32 = 2048.0;

/// Whether world `files` is cached: the cache is on and the world is no
/// wider than `MAX_M`.
pub fn wanted(files: &WorldFiles) -> bool {
    !off() && files.world().get("size_m").and_then(|s| s.as_f64()).is_some_and(|s| s as f32 <= MAX_M)
}

/// The key for world `files` when it is cached (`wanted`).
pub fn key_if_wanted(files: &WorldFiles) -> Option<u64> {
    wanted(files).then(|| key(files))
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

/// The library part of the key: the same for every world, so it is worked
/// out once per run.
fn library_key() -> u64 {
    static KEY: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *KEY.get_or_init(|| {
        let root = crate::library::data_root().join("library");
        let mut h = Hash::new();
        for d in lib_dirs() {
            h.str(d);
            hash_tree(&mut h, &root.join(d));
        }
        h.0
    })
}

/// The key for world `files` as its files and the code stand now.
pub fn key(files: &WorldFiles) -> u64 {
    let mut h = Hash::new();
    h.str(env!("LUR_WORLD_SRC"));
    h.u64(library_key());
    // Build switches that change what is built.
    h.str(lur_base::knob::LUR_MOSS_ASPECT.get().unwrap_or(""));
    // The world and, recursively, the neighbours whose edges it meets; each
    // world is hashed once even where links form a loop.
    let mut seen = std::collections::BTreeSet::new();
    let mut todo = vec![files.name.clone()];
    while let Some(w) = todo.pop() {
        if !seen.insert(w.clone()) {
            continue;
        }
        let near = if w == files.name { files.neighbours() } else { WorldFiles::read(&w).neighbours() };
        todo.extend(near.list().into_iter().map(|(_, nb)| nb.world.clone()));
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
/// start, and how long the two parts are unpacked; then the fields of
/// `cached_fields`, and last the trees and their grid, so an atlas tile far
/// from the player can be read without its trees (`read_opts`) and its trees
/// alone read later (`read_trees`). Both parts are deflated in blocks
/// (`Packer`): a 1536 m world's 230 MB comes to about 85.
const MAGIC: &[u8; 8] = b"VGWCACH3";
/// The files written before the body was deflated. They are never read.
const MAGIC_RAW: &[u8; 8] = b"VGWCACH2";
const HEAD: usize = 40;

/// The bytes of one deflated block before packing. Each block is deflated on
/// its own, so a file is packed and unpacked on several threads.
const BLOCK: usize = 4 << 20;

/// How many blocks are packed or unpacked at once.
fn pack_threads() -> usize {
    std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 8)
}

/// Deflates what is written to it, a block at a time: each block goes out as
/// its length, its packed length (both u32) and the packed bytes.
struct Packer<W: std::io::Write> {
    out: W,
    buf: Vec<u8>,
    /// How many bytes `buf` holds before it is packed.
    batch: usize,
    /// Bytes taken since the last `end`.
    raw: u64,
    /// Bytes written to `out`.
    written: u64,
}

impl<W: std::io::Write> Packer<W> {
    fn new(out: W) -> Self {
        let batch = BLOCK * pack_threads();
        Packer { out, buf: Vec::with_capacity(batch), batch, raw: 0, written: 0 }
    }

    fn pack(&mut self) -> std::io::Result<()> {
        let blocks: Vec<&[u8]> = self.buf.chunks(BLOCK).collect();
        let deflate = |b: &[u8]| miniz_oxide::deflate::compress_to_vec(b, 1);
        let packed: Vec<Vec<u8>> = if blocks.len() < 2 {
            blocks.iter().map(|b| deflate(b)).collect()
        } else {
            std::thread::scope(|s| {
                let jobs: Vec<_> = blocks.iter().map(|b| s.spawn(move || deflate(b))).collect();
                jobs.into_iter().map(|j| j.join().expect("deflate")).collect()
            })
        };
        for (b, p) in blocks.iter().zip(&packed) {
            self.out.write_all(&(b.len() as u32).to_le_bytes())?;
            self.out.write_all(&(p.len() as u32).to_le_bytes())?;
            self.out.write_all(p)?;
            self.written += 8 + p.len() as u64;
        }
        self.buf.clear();
        Ok(())
    }

    /// Close the part being written: how long it was before packing.
    fn end(&mut self) -> std::io::Result<u64> {
        self.pack()?;
        Ok(std::mem::take(&mut self.raw))
    }
}

impl<W: std::io::Write> std::io::Write for Packer<W> {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        let n = data.len().min(self.batch - self.buf.len());
        self.buf.extend_from_slice(&data[..n]);
        self.raw += n as u64;
        if self.buf.len() == self.batch {
            self.pack()?;
        }
        Ok(n)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.out.flush()
    }
}

/// The `raw_len` bytes `Packer` made `data` from, or None when `data` is not
/// whole blocks of that length.
fn unpack(data: &[u8], raw_len: u64) -> Option<Vec<u8>> {
    let mut blocks: Vec<(usize, &[u8])> = Vec::new();
    let (mut at, mut total) = (0usize, 0u64);
    while at < data.len() {
        let head = data.get(at..at + 8)?;
        let raw = u32::from_le_bytes(head[..4].try_into().unwrap()) as usize;
        let len = u32::from_le_bytes(head[4..].try_into().unwrap()) as usize;
        at += 8;
        // Deflate packs at most about a thousand to one, so a block that
        // claims more is not one, and the buffer below stays in proportion
        // to the file.
        if raw == 0 || raw > BLOCK || len == 0 || raw / 1100 > len {
            return None;
        }
        blocks.push((raw, data.get(at..at + len)?));
        at += len;
        total += raw as u64;
    }
    if total != raw_len {
        return None;
    }
    let mut out = vec![0u8; total as usize];
    let mut rest = out.as_mut_slice();
    let mut jobs = Vec::with_capacity(blocks.len());
    for (raw, packed) in blocks {
        let (into, after) = rest.split_at_mut(raw);
        rest = after;
        jobs.push((into, packed));
    }
    let threads = pack_threads().min(jobs.len());
    let jobs = std::sync::Mutex::new(jobs.into_iter());
    let ok = std::sync::atomic::AtomicBool::new(true);
    let work = || loop {
        let Some((into, packed)) = jobs.lock().unwrap_or_else(|e| e.into_inner()).next() else { break };
        let want = into.len();
        if miniz_oxide::inflate::decompress_slice_iter_to_slice(into, std::iter::once(packed), false, true) != Ok(want) {
            ok.store(false, std::sync::atomic::Ordering::Relaxed);
        }
    };
    if threads < 2 {
        work();
    } else {
        std::thread::scope(|s| {
            for _ in 0..threads {
                s.spawn(work);
            }
        });
    }
    ok.into_inner().then_some(out)
}

/// What a cache file's first bytes say.
struct Head {
    key: u64,
    /// Where in the file the trees' blocks start.
    trees_at: u64,
    /// The two parts' lengths unpacked.
    body_raw: u64,
    trees_raw: u64,
}

/// The head of the cache file `file`, or why there is none: "stale" for a
/// file from before the body was deflated, "broken" for anything else.
fn read_head(file: &mut std::fs::File) -> Result<Head, &'static str> {
    use std::io::Read as _;
    let mut head = [0u8; HEAD];
    let mut got = 0;
    while got < HEAD {
        match file.read(&mut head[got..]) {
            Ok(0) | Err(_) => break,
            Ok(n) => got += n,
        }
    }
    if got >= 8 && &head[..8] == MAGIC_RAW {
        return Err("stale");
    }
    if got < HEAD || &head[..8] != MAGIC {
        return Err("broken");
    }
    let num = |i: usize| u64::from_le_bytes(head[i..i + 8].try_into().unwrap());
    let h = Head { key: num(8), trees_at: num(16), body_raw: num(24), trees_raw: num(32) };
    if h.trees_at < HEAD as u64 {
        return Err("broken");
    }
    Ok(h)
}

/// Every field of `World` the file holds before the trees, in the order it
/// holds them. The rest (`def`, `look`, `dir`, `lib`, `survey`) are read from
/// the world's folder and the library on load. Reading builds a `World`
/// literal from this list and `trees` and `tree_grid`, so a field added to
/// `World` and left out here fails to compile.
macro_rules! cached_fields {
    ($m:ident) => {
        $m!(
            f shapes placed doors placed_grid items item_keys pois areas signs lamps glows beacons cave_lights cave_mouths vents biome_mats rock strata
            strata_level seam_rock tubes caves towers bones growths when shown standing city towns ribbons circuits cloth roosts site realm_swaps realm_mist spawn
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
    let mut file = std::fs::File::create(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
    let res = (|| -> Result<(), String> {
        file.write_all(&[0u8; HEAD]).map_err(|e| e.to_string())?;
        let mut out = Packer::new(&mut file);
        macro_rules! put {
            ($($n:ident)*) => { $( bincode::serialize_into(&mut out, &w.$n).map_err(|e| format!("{}: {e}", stringify!($n)))?; )* };
        }
        cached_fields!(put);
        let body_raw = out.end().map_err(|e| e.to_string())?;
        let trees_at = HEAD as u64 + out.written;
        put!(trees tree_grid);
        let trees_raw = out.end().map_err(|e| e.to_string())?;
        file.seek(std::io::SeekFrom::Start(0)).map_err(|e| e.to_string())?;
        file.write_all(MAGIC).map_err(|e| e.to_string())?;
        for v in [key, trees_at, body_raw, trees_raw] {
            file.write_all(&v.to_le_bytes()).map_err(|e| e.to_string())?;
        }
        file.flush().map_err(|e| e.to_string())
    })();
    drop(file);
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

/// Read world `files`'s cached build from `path` if its key is `key`, with
/// `lib` as its library (already loaded for this world, its material table
/// installed). The trees in the file are left there unless `trees`: the
/// world comes back with none.
pub fn read_opts(files: &WorldFiles, lib: crate::library::Library, key: u64, path: &Path, trees: bool) -> Read {
    use std::io::Read as _;
    let Ok(mut file) = std::fs::File::open(path) else {
        return Read::Miss("missing", lib);
    };
    let head = match read_head(&mut file) {
        Ok(h) => h,
        Err(why) => return Read::Miss(why, lib),
    };
    if head.key != key {
        return Read::Miss("stale", lib);
    }
    let body_len = (head.trees_at - HEAD as u64) as usize;
    let mut data = Vec::new();
    let read = if trees { file.read_to_end(&mut data).map(|_| ()) } else { (&mut file).take(body_len as u64).read_to_end(&mut data).map(|_| ()) };
    drop(file);
    if read.is_err() || data.len() < body_len {
        return Read::Miss("broken", lib);
    }
    let (body, rest) = data.split_at(body_len);
    let Some(body) = unpack(body, head.body_raw) else {
        return Read::Miss("broken", lib);
    };
    let rest = match trees.then(|| unpack(rest, head.trees_raw)) {
        Some(None) => return Read::Miss("broken", lib),
        Some(Some(t)) => Some(t),
        None => None,
    };
    drop(data);
    match decode(files, lib, &body, rest.as_deref(), path) {
        Ok(w) => {
            touch(path);
            Read::Hit(Box::new(w))
        }
        Err((e, lib)) => {
            eprintln!("{e}");
            Read::Miss("broken", lib)
        }
    }
}

/// Mark `path` as used now, so the cap (`evict`) takes the files nobody has
/// read for longest first.
fn touch(path: &Path) {
    if let Ok(f) = std::fs::File::options().write(true).open(path) {
        let _ = f.set_modified(std::time::SystemTime::now());
    }
}

/// The grown plants of the world cached at `path` under `key`, read without
/// the rest of the file before them: an atlas tile's whole trees, read back
/// as the player comes near (world/far.rs). None when the file is missing,
/// stale or broken.
pub fn read_trees(path: &Path, key: u64) -> Option<Vec<super::gen::Tree>> {
    use std::io::{Read as _, Seek};
    let mut file = std::fs::File::open(path).ok()?;
    let head = read_head(&mut file).ok()?;
    if head.key != key {
        return None;
    }
    file.seek(std::io::SeekFrom::Start(head.trees_at)).ok()?;
    let mut data = Vec::new();
    file.read_to_end(&mut data).ok()?;
    let raw = unpack(&data, head.trees_raw)?;
    bincode::deserialize_from(&mut raw.as_slice()).ok()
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
fn decode(files: &WorldFiles, lib: crate::library::Library, body: &[u8], trees: Option<&[u8]>, path: &Path) -> Result<super::fields::World, (String, crate::library::Library)> {
    let dir = files.dir.as_path();
    let def = files
        .world_json()
        .and_then(|v| crate::library::parse_known::<super::fields::WorldDef>(v.clone(), |_| {}).map_err(|e| format!("world.json: {e}")));
    let def = match def {
        Ok(d) => d,
        Err(e) => return Err((e, lib)),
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

/// The most the cache folder may hold, bytes: 16 GB, or `VOXEL_CACHE_CAP_GB`
/// (0 for no cap).
pub fn cap_bytes() -> u64 {
    (lur_base::knob::VOXEL_CACHE_CAP_GB.or(16.0f64).max(0.0) * (1u64 << 30) as f64) as u64
}

/// What `evict` deleted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Evicted {
    pub files: usize,
    pub bytes: u64,
}

/// A temporary file older than this was left by a run that stopped halfway.
const TMP_OLD: std::time::Duration = std::time::Duration::from_secs(24 * 3600);

/// Bring the cache folder `dir` under `cap` bytes (0 for no cap). A world's
/// files go together: `NAME.bin` or `NAME@ATLAS.bin` and what is kept beside
/// it (`.far.bin`, `.map.bin`, `.survey.bin`). The worlds `stale` names (by
/// the file name before its first dot) go first, then the ones read longest
/// ago, until the folder is a tenth under the cap, so the next few files
/// written do not bring it straight back. Under the cap nothing is deleted
/// and `stale` is not asked.
pub fn evict(dir: &Path, cap: u64, stale: &dyn Fn(&str) -> bool) -> Evicted {
    let mut gone = Evicted::default();
    if cap == 0 {
        return gone;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return gone };
    struct Group {
        name: String,
        files: Vec<(PathBuf, u64)>,
        bytes: u64,
        used: std::time::SystemTime,
    }
    let mut groups: Vec<Group> = Vec::new();
    let now = std::time::SystemTime::now();
    for e in rd.flatten() {
        let (path, Ok(meta)) = (e.path(), e.metadata()) else { continue };
        if !meta.is_file() {
            continue;
        }
        let file = e.file_name().to_string_lossy().into_owned();
        let used = meta.modified().unwrap_or(std::time::UNIX_EPOCH);
        if file.ends_with(".tmp") {
            // Another run may be writing it now; an old one is nobody's.
            if now.duration_since(used).is_ok_and(|age| age > TMP_OLD) && std::fs::remove_file(&path).is_ok() {
                gone.files += 1;
                gone.bytes += meta.len();
            }
            continue;
        }
        if !file.ends_with(".bin") {
            continue;
        }
        let name = file.split('.').next().unwrap_or("").to_string();
        match groups.iter_mut().find(|g| g.name == name) {
            Some(g) => {
                g.files.push((path, meta.len()));
                g.bytes += meta.len();
                g.used = g.used.max(used);
            }
            None => groups.push(Group { name, files: vec![(path, meta.len())], bytes: meta.len(), used }),
        }
    }
    let mut total: u64 = groups.iter().map(|g| g.bytes).sum();
    if total <= cap {
        return gone;
    }
    let mut order: Vec<(bool, Group)> = groups.into_iter().map(|g| (!stale(&g.name), g)).collect();
    order.sort_by(|a, b| (a.0, a.1.used, &a.1.name).cmp(&(b.0, b.1.used, &b.1.name)));
    let target = cap - cap / 10;
    for (_, g) in order {
        if total <= target {
            break;
        }
        for (path, len) in g.files {
            // A file another run has open stays; it is tried again next time.
            if std::fs::remove_file(&path).is_ok() {
                gone.files += 1;
                gone.bytes += len;
                total -= len;
            }
        }
    }
    gone
}

/// Whether the cached world `group` (`NAME` or `NAME@ATLAS`) in `dir` could
/// not be read by this build with the files as they stand: its world or
/// atlas is gone, or its key is not the one worked out now.
fn stale_now(dir: &Path, group: &str) -> bool {
    let (name, atlas) = match group.split_once('@') {
        Some((n, a)) => (n, Some(a)),
        None => (group, None),
    };
    let files = WorldFiles::read(name);
    if !wanted(&files) {
        return true;
    }
    let mut want = key(&files);
    if let Some(a) = atlas {
        match super::tiles::layout(a) {
            Ok(l) => want ^= super::tiles::key(&l).rotate_left(17),
            Err(_) => return true,
        }
    }
    let Ok(mut file) = std::fs::File::open(dir.join(format!("{group}.bin"))) else {
        return true;
    };
    read_head(&mut file).map_or(true, |h| h.key != want)
}

/// Bring the world cache under its cap (`cap_bytes`), once, as the game
/// starts. Says what it deleted, if anything.
pub fn evict_at_start() {
    let cap = cap_bytes();
    if off() || cap == 0 {
        return;
    }
    let dir = crate::library::data_root().join("cache").join("worlds");
    let gone = evict(&dir, cap, &|g| stale_now(&dir, g));
    if gone.files > 0 {
        eprintln!("world cache: deleted {} files, {:.1} GB, to keep it under {:.0} GB (VOXEL_CACHE_CAP_GB)", gone.files, gone.bytes as f64 / (1u64 << 30) as f64, cap as f64 / (1u64 << 30) as f64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch folder for one test, emptied first.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("world_cache_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A file of `len` bytes in `dir`, last used `age_h` hours ago.
    fn file(dir: &Path, name: &str, len: usize, age_h: u64) {
        let path = dir.join(name);
        std::fs::write(&path, vec![7u8; len]).unwrap();
        let at = std::time::SystemTime::now() - std::time::Duration::from_secs(age_h * 3600);
        std::fs::File::options().write(true).open(&path).unwrap().set_modified(at).unwrap();
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        v.sort();
        v
    }

    /// Under the cap, and with no cap, nothing is deleted and nothing asked.
    #[test]
    fn a_cache_under_its_cap_is_left_alone() {
        let dir = scratch("under");
        file(&dir, "a.bin", 400, 9);
        file(&dir, "b.bin", 400, 1);
        let never = |_: &str| -> bool { panic!("asked what is stale under the cap") };
        assert_eq!(evict(&dir, 800, &never), Evicted::default());
        assert_eq!(evict(&dir, 0, &never), Evicted::default());
        assert_eq!(evict(&dir.join("not there"), 10, &never), Evicted::default());
        assert_eq!(names(&dir), ["a.bin", "b.bin"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Over the cap the stale worlds go first, then the ones used longest
    /// ago, and it stops a tenth under the cap.
    #[test]
    fn eviction_takes_stale_worlds_then_the_oldest() {
        let dir = scratch("order");
        file(&dir, "old.bin", 300, 50);
        file(&dir, "mid.bin", 300, 20);
        file(&dir, "new.bin", 300, 1);
        file(&dir, "stale.bin", 300, 0);
        file(&dir, "notes.txt", 5000, 90);
        // 1200 bytes of cache against a cap of 1000: down to 900 or less.
        let gone = evict(&dir, 1000, &|g| g == "stale");
        assert_eq!(gone, Evicted { files: 1, bytes: 300 });
        assert_eq!(names(&dir), ["mid.bin", "new.bin", "notes.txt", "old.bin"], "a file that is not the cache's was counted or deleted");
        // Nothing stale now: the oldest two go to get from 900 under 450.
        let gone = evict(&dir, 500, &|_| false);
        assert_eq!(gone, Evicted { files: 2, bytes: 600 });
        assert_eq!(names(&dir), ["new.bin", "notes.txt"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A world's files go together, aged by the one used last, and a
    /// temporary file is deleted only once it is old.
    #[test]
    fn eviction_keeps_a_worlds_files_together() {
        let dir = scratch("groups");
        file(&dir, "a@atlas.bin", 200, 40);
        file(&dir, "a@atlas.far.bin", 100, 2);
        file(&dir, "a@atlas.map.bin", 100, 40);
        file(&dir, "a.bin", 200, 30);
        file(&dir, "b.bin", 200, 10);
        file(&dir, "b.123.tmp", 50, 0);
        file(&dir, "c.456.tmp", 50, 48);
        let asked = std::sync::Mutex::new(Vec::new());
        // 800 bytes of cache against a cap of 500: down to 450 or less.
        let gone = evict(&dir, 500, &|g| {
            asked.lock().unwrap().push(g.to_string());
            false
        });
        // The old temporary file, then `a` (30 hours) and `b` (10 hours):
        // `a@atlas` was used 2 hours ago by its newest file.
        assert_eq!(gone, Evicted { files: 3, bytes: 450 });
        assert_eq!(names(&dir), ["a@atlas.bin", "a@atlas.far.bin", "a@atlas.map.bin", "b.123.tmp"]);
        let mut asked = asked.into_inner().unwrap();
        asked.sort();
        assert_eq!(asked, ["a", "a@atlas", "b"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Blocks unpack to what was packed, on one thread or several, and a
    /// file cut short or with a wrong length is refused, not read.
    #[test]
    fn packed_blocks_unpack_or_are_refused() {
        use std::io::Write;
        let raw: Vec<u8> = (0..BLOCK * 2 + 12345).map(|i| ((i / 7) % 251) as u8).collect();
        for part in [&raw[..], &raw[..100], &raw[..0]] {
            let mut p = Packer::new(Vec::new());
            p.write_all(part).unwrap();
            assert_eq!(p.end().unwrap(), part.len() as u64);
            let packed = std::mem::take(&mut p.out);
            assert_eq!(p.written, packed.len() as u64);
            assert_eq!(unpack(&packed, part.len() as u64).as_deref(), Some(part));
            if !part.is_empty() {
                assert!(packed.len() < part.len() / 2 + 64, "{} bytes packed to {}", part.len(), packed.len());
                assert!(unpack(&packed[..packed.len() - 1], part.len() as u64).is_none(), "a file cut short was read");
                assert!(unpack(&packed, part.len() as u64 + 1).is_none());
                let mut bad = packed.clone();
                bad[0] ^= 1;
                assert!(unpack(&bad, part.len() as u64).is_none(), "a block of the wrong length was read");
            }
        }
        assert!(unpack(&[1, 2, 3], 3).is_none());
    }

    /// A file from before the body was deflated is stale, and a file of
    /// anything else is broken; neither is read as a world.
    #[test]
    fn old_and_broken_files_are_misses() {
        let dir = scratch("old");
        let world = WorldFiles::at(&crate::fixture::world_dir());
        let miss = |bytes: &[u8]| {
            let path = dir.join("w.bin");
            std::fs::write(&path, bytes).unwrap();
            assert!(read_trees(&path, 42).is_none());
            match read_opts(&world, crate::library::Library::default(), 42, &path, true) {
                Read::Miss(why, _) => why,
                Read::Hit(_) => panic!("read a world from {} bytes", bytes.len()),
            }
        };
        let mut old = b"VGWCACH2".to_vec();
        old.extend_from_slice(&42u64.to_le_bytes());
        old.extend_from_slice(&[0u8; 400]);
        assert_eq!(miss(&old), "stale");
        assert_eq!(miss(b"VGWCACH2"), "stale");
        assert_eq!(miss(b""), "broken");
        assert_eq!(miss(b"VGWCACH3 and then not enough"), "broken");
        // A whole head for the right key with rubbish after it.
        let mut bad = MAGIC.to_vec();
        for v in [42u64, 60, 1000, 1000] {
            bad.extend_from_slice(&v.to_le_bytes());
        }
        bad.extend_from_slice(&[0xffu8; 300]);
        assert_eq!(miss(&bad), "broken");
        // And one whose trees start before the head ends.
        bad[16..24].copy_from_slice(&3u64.to_le_bytes());
        assert_eq!(miss(&bad), "broken");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The key hashes the folders it did before the list came from the
    /// library's kinds, in the same order. A new kind a build reads joins
    /// the list here, and every world's cache is rebuilt once.
    #[test]
    fn the_key_hashes_the_folders_a_build_reads() {
        assert_eq!(lib_dirs(), ["biomes", "caves", "cities", "collectibles", "creatures", "habitats", "kits", "materials", "plants", "realms", "signs", "substances", "structures"]);
    }

    /// A world read back from its cache file is the world that was written:
    /// the survey key hashes its fields, structures, plants, lamps, roads and
    /// material table, and the generator's ground agrees column for column.
    #[test]
    fn a_world_reads_back_as_written() {
        // Any world does, so this is the fixture's (fixture.rs). The lock
        // is held because the generators below ask the material table,
        // which is one per process.
        let _table = crate::world::matlib::table_lock();
        let dir = WorldFiles::at(&crate::fixture::world_dir());
        let built = crate::fixture::world();
        crate::world::matlib::install(&built.lib);
        let tmp = std::env::temp_dir().join(format!("world_cache_test_{}", std::process::id()));
        let path = tmp.join("fixture.bin");
        write(&built, 42, &path).expect("written");
        let lib = match read_opts(&dir, crate::fixture::world_library(), 41, &path, true) {
            Read::Miss("stale", lib) => lib,
            _ => panic!("a file for another key is stale"),
        };
        let back = match read_opts(&dir, lib, 42, &path, true) {
            Read::Hit(w) => *w,
            Read::Miss(why, _) => panic!("not read back: {why}"),
        };
        // The trees alone, and the world without them.
        let trees = read_trees(&path, 42).map(|t| t.len());
        let bare = match read_opts(&dir, crate::fixture::world_library(), 42, &path, false) {
            Read::Hit(w) => w.trees.len(),
            Read::Miss(why, _) => panic!("not read back without trees: {why}"),
        };
        let other = read_trees(&path, 41).is_none();
        let _ = std::fs::remove_dir_all(&tmp);
        assert_eq!((trees, bare, other), (Some(built.trees.len()), 0, true));
        assert_eq!(crate::world::survey::key(&built), crate::world::survey::key(&back));
        assert_eq!((built.trees.len(), built.placed.len(), built.spawn), (back.trees.len(), back.placed.len(), back.spawn));
        let (a, b) = (crate::world::gen::Generator::with_world(built.clone()), crate::world::gen::Generator::with_world(std::sync::Arc::new(back)));
        for k in 0..64 {
            let (x, z) = (k as f32 * 3.7 + 10.0, k as f32 * 2.9 + 20.0);
            assert_eq!(a.height(x, z), b.height(x, z));
        }
    }
}
