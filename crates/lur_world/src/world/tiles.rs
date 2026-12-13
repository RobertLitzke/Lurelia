//! An atlas: worlds joined at their edges and walked as one (notes/UBERWORLD_PLAN.md).
//!
//! An atlas is a folder under `worlds/` with an `atlas.json` and no
//! chronicle. It names a root world; every world reachable from the root over
//! `neighbours` links (in either direction) is a tile, placed where the links
//! put it, unless `leave_out` names it. Each tile is the world as it builds on
//! its own, except that every tile in an atlas shares one material table and
//! one biome list (`library`), so a material id or a biome index means the same
//! thing in every tile. Tiles are built against that table and cached apart
//! from the standalone worlds (`worldload::built_tile`).

use crate::library::Library;
use glam::Vec2;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// The file that makes a folder an atlas.
pub const FILE: &str = "atlas.json";

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct AtlasDef {
    /// The name the launch screen shows.
    pub name: String,
    /// The world the layout starts from, at the atlas origin before shifting.
    pub root: String,
    /// Where a fresh game starts.
    pub start: StartDef,
    /// Linked worlds kept out of the atlas.
    #[serde(default)]
    pub leave_out: Vec<String>,
    #[serde(default)]
    pub notes: Option<String>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct StartDef {
    /// The world whose spawn a fresh game starts at.
    pub world: String,
}

/// One world placed in the atlas.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    pub world: String,
    /// The tile's north-west corner, atlas metres.
    pub at: Vec2,
    /// Its side, metres.
    pub size: f32,
}

impl Tile {
    /// Whether atlas point (x, z) lies in this tile.
    pub fn holds(&self, x: f32, z: f32) -> bool {
        x >= self.at.x && z >= self.at.y && x < self.at.x + self.size && z < self.at.y + self.size
    }
}

/// Where every tile goes.
#[derive(Clone, Debug)]
pub struct Layout {
    /// The atlas's folder name.
    pub folder: String,
    /// The name the launch screen shows.
    pub name: String,
    pub tiles: Vec<Tile>,
    /// The atlas rectangle, metres: from the origin to here.
    pub extent: Vec2,
    pub start: String,
}

impl Layout {
    /// The tile holding atlas point (x, z), if any.
    pub fn tile_at(&self, x: f32, z: f32) -> Option<usize> {
        self.tiles.iter().position(|t| t.holds(x, z))
    }

    pub fn index(&self, world: &str) -> Option<usize> {
        self.tiles.iter().position(|t| t.world == world)
    }
}

/// The folder of atlas `name`.
pub fn dir(name: &str) -> PathBuf {
    crate::library::data_root().join("worlds").join(name)
}

/// Whether `name` is an atlas rather than a world.
pub fn is_atlas(name: &str) -> bool {
    dir(name).join(FILE).exists()
}

/// Every atlas, by folder name.
pub fn folders() -> Vec<String> {
    let root = crate::library::data_root().join("worlds");
    let mut out: Vec<String> = std::fs::read_dir(root)
        .map(|rd| rd.flatten().filter(|e| e.path().join(FILE).exists()).filter_map(|e| e.file_name().into_string().ok()).collect())
        .unwrap_or_default();
    out.sort();
    out
}

pub fn load_def(name: &str) -> Result<AtlasDef, String> {
    let path = dir(name).join(FILE);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

fn world_json(name: &str) -> Option<serde_json::Value> {
    std::fs::read_to_string(crate::worldload::world_dir(name).join("world.json")).ok().and_then(|t| serde_json::from_str(&t).ok())
}

/// Lay atlas `name` out.
pub fn layout(name: &str) -> Result<Layout, String> {
    let def = load_def(name)?;
    let mut l = layout_of(&def)?;
    l.folder = name.to_string();
    Ok(l)
}

/// Lay `def` out: every world reachable from its root over `neighbours`
/// links, in either direction, each where its links put it. An error names
/// two links that disagree, two tiles that overlap, or a start that isn't a
/// tile.
pub fn layout_of(def: &AtlasDef) -> Result<Layout, String> {
    // Every link between worlds, both ways round: (from, to, the corner of
    // `to` in `from`'s coordinates). A neighbour to the south with offset o
    // has its corner at (o, size of from); see seam.rs `Edge::take`.
    let size_of = |w: &str| world_json(w).and_then(|v| v.get("size_m").and_then(|s| s.as_f64())).map(|s| s as f32);
    let mut links: HashMap<String, Vec<(String, Vec2)>> = HashMap::new();
    for w in crate::worldload::folders() {
        let Some(v) = world_json(&w) else { continue };
        let Some(nb) = v.get("neighbours").cloned().and_then(|n| serde_json::from_value::<super::seam::Neighbours>(n).ok()) else { continue };
        let Some(size) = size_of(&w) else { continue };
        for (side, d) in nb.list() {
            let Some(far) = size_of(&d.world) else { continue };
            let o = d.offset;
            let corner = match side {
                super::seam::Side::South => Vec2::new(o, size),
                super::seam::Side::North => Vec2::new(o, -far),
                super::seam::Side::East => Vec2::new(size, o),
                super::seam::Side::West => Vec2::new(-far, o),
            };
            links.entry(w.clone()).or_default().push((d.world.clone(), corner));
            links.entry(d.world.clone()).or_default().push((w.clone(), -corner));
        }
    }
    let left_out: HashSet<&str> = def.leave_out.iter().map(|s| s.as_str()).collect();
    let root_size = size_of(&def.root).ok_or(format!("root world {} has no world.json with a size_m", def.root))?;
    let mut tiles = vec![Tile { world: def.root.clone(), at: Vec2::ZERO, size: root_size }];
    let mut k = 0;
    while k < tiles.len() {
        let (from, at) = (tiles[k].world.clone(), tiles[k].at);
        for (to, corner) in links.get(&from).cloned().unwrap_or_default() {
            if left_out.contains(to.as_str()) {
                continue;
            }
            let p = at + corner;
            match tiles.iter().find(|t| t.world == to) {
                Some(t) if (t.at - p).length() > 0.5 => {
                    return Err(format!("{to} is at ({:.0}, {:.0}) by one link and ({:.0}, {:.0}) by its link with {from}", t.at.x, t.at.y, p.x, p.y));
                }
                Some(_) => {}
                None => {
                    let size = size_of(&to).ok_or(format!("{to} has no world.json with a size_m"))?;
                    tiles.push(Tile { world: to, at: p, size });
                }
            }
        }
        k += 1;
    }
    for (i, a) in tiles.iter().enumerate() {
        for b in &tiles[i + 1..] {
            let w = (a.at.x + a.size).min(b.at.x + b.size) - a.at.x.max(b.at.x);
            let h = (a.at.y + a.size).min(b.at.y + b.size) - a.at.y.max(b.at.y);
            if w > 0.5 && h > 0.5 {
                return Err(format!("{} and {} overlap by {w:.0} x {h:.0} m", a.world, b.world));
            }
        }
    }
    let lo = tiles.iter().fold(Vec2::splat(f32::MAX), |m, t| m.min(t.at));
    for t in &mut tiles {
        t.at -= lo;
    }
    let extent = tiles.iter().fold(Vec2::ZERO, |m, t| m.max(t.at + Vec2::splat(t.size)));
    if !tiles.iter().any(|t| t.world == def.start.world) {
        return Err(format!("start world {} is not a tile", def.start.world));
    }
    Ok(Layout { folder: String::new(), name: def.name.clone(), tiles, extent, start: def.start.world.clone() })
}

/// The library every tile of `layout` is built with: material ids for every
/// material any tile reaches, and the union of the tiles' biomes, installed as
/// the material table. An error when the tiles reach more materials than a
/// voxel byte has ids for (#283).
pub fn library(layout: &Layout) -> Result<(Library, Vec<String>), String> {
    use crate::worldload as wl;
    let root = crate::library::data_root();
    let (mut lib, mut errors) = Library::load(&root);
    let mut reach = HashSet::new();
    let mut posts = Vec::new();
    let mut biomes: Option<HashSet<String>> = Some(HashSet::new());
    for t in &layout.tiles {
        let files = wl::WorldFiles::read(&t.world);
        reach.extend(wl::reach(&root.join("library"), &files, &lib));
        posts.extend(wl::lamp_posts(&files));
        match (wl::held_biomes(&files), biomes.as_mut()) {
            (Some(b), Some(all)) => all.extend(b),
            _ => biomes = None,
        }
    }
    lib.reach_coats(&mut reach);
    posts.sort();
    posts.dedup();
    lib.ghost_twins(&posts, &mut reach);
    let missing = lib.assign_ids(Some(reach));
    if !missing.is_empty() {
        return Err(format!(
            "atlas {}: its tiles reach {} materials more than the {} voxel ids hold (with their grain copies), among them {}",
            layout.name,
            missing.len(),
            crate::world::matlib::LIB_IDS.len(),
            missing.iter().take(6).cloned().collect::<Vec<_>>().join(", ")
        ));
    }
    for t in &layout.tiles {
        errors.extend(wl::round_edges_for_world(&wl::WorldFiles::read(&t.world), &mut lib));
    }
    crate::world::matlib::install(&lib);
    if let Some(b) = biomes {
        lib.keep_biomes(&b);
    }
    Ok((lib, errors))
}

/// A hash of what makes `layout`'s shared library: its tiles, in order.
pub fn key(layout: &Layout) -> u64 {
    let mut h = super::cache::Hash::new();
    h.str(&layout.folder);
    for t in &layout.tiles {
        h.str(&t.world);
    }
    h.0
}

/// Every tile of `layout`, built against the atlas library (from the build
/// cache where it can be), in the layout's order. The atlas table is left
/// installed.
pub fn build_all(layout: &Layout, lib: &Library) -> Result<Vec<super::fields::World>, String> {
    build_some_trees(layout, lib, &|_| true)
}

/// `build_all`, with trees only in the tiles `trees` says (by index) where
/// a tile is read from the build cache; a tile built afresh has its trees.
/// The game reads the others' trees as the player comes near (world/far.rs).
pub fn build_some_trees(layout: &Layout, lib: &Library, trees: &dyn Fn(usize) -> bool) -> Result<Vec<super::fields::World>, String> {
    let lkey = key(layout);
    let mut out = Vec::new();
    for (i, t) in layout.tiles.iter().enumerate() {
        out.push(crate::worldload::built_tile(&t.world, lib, &layout.folder, lkey, trees(i))?);
    }
    crate::world::matlib::install(lib);
    Ok(out)
}

/// The whole atlas as one map image, `m_px` metres a pixel: each tile's map
/// (world/atlas.rs) set at its place, the rim left dark.
pub fn map_image(layout: &Layout, worlds: &[super::fields::World], m_px: f32) -> (usize, usize, Vec<u8>) {
    let (w, h) = ((layout.extent.x / m_px).ceil() as usize, (layout.extent.y / m_px).ceil() as usize);
    let mut img = vec![0u8; w * h * 4];
    for px in img.chunks_exact_mut(4) {
        px.copy_from_slice(&[22, 30, 40, 255]);
    }
    for (t, world) in layout.tiles.iter().zip(worlds) {
        let side = (t.size / m_px).round() as usize;
        let tile = super::atlas::image(world, side);
        let (x0, y0) = ((t.at.x / m_px).round() as usize, (t.at.y / m_px).round() as usize);
        for y in 0..side.min(h.saturating_sub(y0)) {
            let n = side.min(w.saturating_sub(x0)) * 4;
            img[((y0 + y) * w + x0) * 4..][..n].copy_from_slice(&tile[y * side * 4..][..n]);
        }
    }
    (w, h, img)
}

/// What the seams of an atlas look like as built: for each pair of tiles that
/// share an edge, the height step across it (worst and mean over the shared
/// cells) and how many cells disagree on land and sea; and for each point
/// where four tiles meet, the spread of their heights there.
pub fn seam_report(layout: &Layout, worlds: &[super::fields::World]) -> Vec<String> {
    let mut out = Vec::new();
    let cell = super::fields::CELL;
    for i in 0..layout.tiles.len() {
        for j in 0..layout.tiles.len() {
            let (a, b) = (&layout.tiles[i], &layout.tiles[j]);
            // a's east edge against b's west, or a's south edge against b's north.
            let east = (a.at.x + a.size - b.at.x).abs() < 0.5;
            let south = (a.at.y + a.size - b.at.y).abs() < 0.5;
            if !east && !south {
                continue;
            }
            let (lo, hi) = if east { (a.at.y.max(b.at.y), (a.at.y + a.size).min(b.at.y + b.size)) } else { (a.at.x.max(b.at.x), (a.at.x + a.size).min(b.at.x + b.size)) };
            if hi - lo < cell {
                continue;
            }
            let (fa, fb) = (&worlds[i].f, &worlds[j].f);
            let (mut worst, mut sum, mut n, mut coast) = (0.0f32, 0.0f32, 0usize, 0usize);
            let mut s = lo + cell * 0.5;
            while s < hi {
                // The last cell row of a and the first of b, at atlas s along the edge.
                let (pa, pb) = if east {
                    (Vec2::new(a.size - cell * 0.5, s - a.at.y), Vec2::new(cell * 0.5, s - b.at.y))
                } else {
                    (Vec2::new(s - a.at.x, a.size - cell * 0.5), Vec2::new(s - b.at.x, cell * 0.5))
                };
                let (ha, hb) = (fa.h[fa.idx(pa.x, pa.y)], fb.h[fb.idx(pb.x, pb.y)]);
                let d = (ha - hb).abs();
                worst = worst.max(d);
                sum += d;
                n += 1;
                if (ha < fa.sea) != (hb < fb.sea) {
                    coast += 1;
                }
                s += cell;
            }
            out.push(format!(
                "seam {} | {} ({}): height step {:.2} m at worst, {:.3} m on average over {n} cells; land and sea disagree on {coast}",
                a.world,
                b.world,
                if east { "east-west" } else { "north-south" },
                worst,
                sum / n.max(1) as f32
            ));
        }
    }
    // Corners where four tiles meet.
    let mut corners: Vec<Vec2> = layout.tiles.iter().flat_map(|t| [t.at, t.at + Vec2::new(t.size, 0.0), t.at + Vec2::new(0.0, t.size), t.at + Vec2::splat(t.size)]).collect();
    corners.sort_by(|a, b| (a.x, a.y).partial_cmp(&(b.x, b.y)).unwrap());
    corners.dedup_by(|a, b| (*a - *b).length() < 0.5);
    for c in corners {
        let near: Vec<(usize, f32)> = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)]
            .iter()
            .filter_map(|&(dx, dz)| {
                let p = c + Vec2::new(dx, dz) * cell * 0.5;
                let k = layout.tile_at(p.x, p.y)?;
                let f = &worlds[k].f;
                let q = p - layout.tiles[k].at;
                Some((k, f.h[f.idx(q.x, q.y)]))
            })
            .collect();
        if near.len() == 4 {
            let (lo, hi) = near.iter().fold((f32::MAX, f32::MIN), |m, n| (m.0.min(n.1), m.1.max(n.1)));
            let names: Vec<&str> = near.iter().map(|n| layout.tiles[n.0].world.as_str()).collect();
            out.push(format!("corner of {} at ({:.0}, {:.0}): heights spread {:.2} m", names.join(", "), c.x, c.y, hi - lo));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn def(root: &str, leave_out: &[&str]) -> AtlasDef {
        AtlasDef { name: "test".into(), root: root.into(), start: StartDef { world: root.into() }, leave_out: leave_out.iter().map(|s| s.to_string()).collect(), notes: None }
    }

    /// The linked worlds as they stood on 2026-12-06: a 3x3 grid with the
    /// north-east and south-east corners empty, whichever world the layout
    /// starts from.
    #[test]
    fn the_linked_worlds_lay_out_as_a_grid() {
        for root in ["ribshore", "kitehold", "jokulgil"] {
            let l = layout_of(&def(root, &[])).expect("lays out");
            let at = |w: &str| l.tiles.iter().find(|t| t.world == w).map(|t| (t.at.x / 1536.0, t.at.y / 1536.0));
            assert_eq!(at("hemlow"), Some((0.0, 0.0)));
            assert_eq!(at("saurischia"), Some((1.0, 0.0)));
            assert_eq!(at("gannet"), Some((0.0, 1.0)));
            assert_eq!(at("kitehold"), Some((1.0, 1.0)));
            assert_eq!(at("jokulgil"), Some((2.0, 1.0)));
            assert_eq!(at("ribshore"), Some((0.0, 2.0)));
            assert_eq!(at("bonebight"), Some((1.0, 2.0)));
            assert_eq!(l.extent, Vec2::splat(4608.0));
        }
    }

    #[test]
    fn a_world_left_out_takes_only_what_it_links() {
        let l = layout_of(&def("ribshore", &["hemlow", "kitehold", "saurischia", "jokulgil", "bonebight"])).expect("lays out");
        let names: Vec<&str> = l.tiles.iter().map(|t| t.world.as_str()).collect();
        assert_eq!(names, ["ribshore", "gannet"]);
        assert_eq!(l.extent, Vec2::new(1536.0, 3072.0));
        assert_eq!(l.tile_at(10.0, 10.0), l.index("gannet"));
        assert_eq!(l.tile_at(10.0, 1600.0), l.index("ribshore"));
        assert_eq!(l.tile_at(1600.0, 10.0), None);
    }
}
