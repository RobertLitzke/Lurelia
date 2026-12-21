//! What lives and moves in a built world: the library's creatures as models
//! and species, its collectibles, and its platforms and doors.

use crate::entities::Species;
use crate::models::{self, Model};
use crate::world::fields::World;
use crate::world::shape;
use std::collections::HashMap;
use std::sync::Arc;

/// A collectible's model and how the game shows it.
#[derive(Clone)]
pub struct ItemModel {
    pub name: String,
    pub display: String,
    pub model: usize,
    pub spin: bool,
}

pub struct Loaded {
    /// The world, or an atlas's start tile.
    pub world: Arc<World>,
    /// An atlas's tiles (world/tiles.rs), when this is one.
    pub atlas: Option<Atlas>,
    pub items: Vec<ItemModel>,
    /// Creature models, in library order; species model indices count from 0
    /// here and are offset by the caller.
    pub models: Vec<Model>,
    pub species: Vec<Species>,
    /// The library models' palette blocks, one after another. They go in the
    /// palette straight after the fixed block (models::FIXED_SLOTS), which is
    /// where each model's `block` points.
    pub colours: Vec<[f32; 4]>,
    /// The world's platforms (platforms.rs), compiled, and where their
    /// models start in `models`.
    pub platforms: Vec<crate::platforms::Built>,
    pub platform_models: usize,
    /// The world's platforms and its generated doors, in one list: what
    /// `platforms` and the models were built from, so whoever steps them
    /// has the same list.
    pub platform_defs: Vec<crate::platforms::PlatformDef>,
}

/// Build a world by name (`worldload::build`) and everything in it. Errors
/// when its folder is missing or broken.
/// An atlas as loaded: its tiles, built against its shared table, with the
/// corner each lies at.
pub struct Atlas {
    /// The atlas's folder name.
    pub name: String,
    pub layout: crate::world::tiles::Layout,
    pub tiles: Vec<(Arc<World>, glam::Vec2)>,
    /// The start tile's index.
    pub main: usize,
    /// The whole trees of each tile but the start tile, taken out of their
    /// worlds for `Generator::atlas`, which holds them while the tile is
    /// near (world/far.rs). The start tile's entry is empty.
    pub trees: std::sync::Mutex<Vec<Vec<crate::world::gen::Tree>>>,
    /// Each tile's far copies of its trees (world/far.rs).
    pub far: std::sync::Mutex<Vec<Vec<crate::world::gen::Tree>>>,
    /// Each tile's build cache file and key, to read its whole trees back
    /// from (`cache::read_trees`); None with the cache off.
    pub cache: Vec<Option<(std::path::PathBuf, u64)>>,
    /// Each tile's overhead map (world/atlas.rs), `MAP_PX` square RGBA, for
    /// the atlas map (game/map.rs).
    pub maps: Vec<Arc<Vec<u8>>>,
}

/// Pixels across one tile's overhead map: 1.5 m a pixel on a 1536 m tile.
pub const MAP_PX: usize = 1024;

/// Every tile's overhead map: from the file beside its build cache when it
/// was written for this build, else drawn (with its far trees lent, as the
/// survey is) and written. Drawn on all cores, one tile a thread.
fn tile_maps(name: &str, layout: &crate::world::tiles::Layout, worlds: &mut [World], far: &[Vec<crate::world::gen::Tree>], cache: &[Option<(std::path::PathBuf, u64)>]) -> Vec<Arc<Vec<u8>>> {
    let path = |i: usize| crate::world::cache::tile_path(&layout.tiles[i].world, name).with_extension("map.bin");
    let key = |i: usize| cache[i].as_ref().map_or(0, |(_, k)| k ^ (MAP_PX as u64).wrapping_mul(0xc2b2_ae3d_27d4_eb4f));
    let mut out: Vec<Option<Vec<u8>>> = (0..worlds.len()).map(|i| cache[i].as_ref().and_then(|_| crate::world::cache::read_map(&path(i), key(i))).filter(|(px, _)| *px == MAP_PX).map(|(_, img)| img)).collect();
    let lent: Vec<bool> = worlds
        .iter_mut()
        .enumerate()
        .map(|(i, w)| {
            let lend = out[i].is_none() && w.trees.is_empty() && !far[i].is_empty();
            if lend {
                w.trees = far[i].clone();
            }
            lend
        })
        .collect();
    let t = std::time::Instant::now();
    let drawn: Vec<(usize, Vec<u8>)> = std::thread::scope(|sc| {
        let hs: Vec<_> = worlds.iter().enumerate().filter(|(i, _)| out[*i].is_none()).map(|(i, w)| sc.spawn(move || (i, crate::world::atlas::image(w, MAP_PX)))).collect();
        hs.into_iter().map(|h| h.join().expect("a tile's map")).collect()
    });
    if !drawn.is_empty() {
        eprintln!("atlas {name}: {} tile maps drawn in {:.0} ms", drawn.len(), t.elapsed().as_secs_f32() * 1000.0);
    }
    for (i, img) in drawn {
        if cache[i].is_some() {
            if let Err(e) = crate::world::cache::write_map(&path(i), key(i), MAP_PX, &img) {
                eprintln!("tile {}: map not written: {e}", worlds[i].def.name);
            }
        }
        out[i] = Some(img);
    }
    for (w, lend) in worlds.iter_mut().zip(lent) {
        if lend {
            w.trees = Vec::new();
        }
    }
    out.into_iter().map(|m| Arc::new(m.unwrap_or_default())).collect()
}

pub fn load(name: &str, survey: bool) -> Result<Loaded, String> {
    if crate::world::tiles::is_atlas(name) {
        return load_atlas(name, survey);
    }
    let world = crate::worldload::build(name, survey)?;
    let used = used_entries(&world);
    finish(name, Arc::new(world), used, None)
}

/// Load atlas `name`: every tile, the start tile's survey (kept beside its
/// build cache), and the models of every creature any tile uses. The build-only
/// fields are dropped, as the game does for a world.
pub fn load_atlas(name: &str, survey: bool) -> Result<Loaded, String> {
    use crate::world::tiles;
    let layout = tiles::layout(name)?;
    let (lib, errors) = tiles::library(&layout)?;
    for e in &errors {
        eprintln!("library: {e}");
    }
    let main = layout.index(&layout.start).ok_or("no start tile")?;
    // Only the start tile's trees are read now; the others' are read as the
    // player comes near (world/far.rs, `Game::follow_rings`).
    let mut worlds = tiles::build_some_trees(&layout, &lib, &|i| i == main)?;
    // A tile built afresh has its trees: they go to the generator, which
    // holds them while the tile is near. The start tile's stay in its world,
    // where its creatures read them.
    let trees: Vec<Vec<crate::world::gen::Tree>> = worlds
        .iter_mut()
        .enumerate()
        .map(|(i, w)| {
            if i == main {
                return Vec::new();
            }
            w.tree_grid.clear();
            std::mem::take(&mut w.trees)
        })
        .collect();
    // The far copies, from the file beside each tile's build cache when it
    // was written for this build and level, made and written when not.
    let lkey = tiles::key(&layout);
    let cache: Vec<Option<(std::path::PathBuf, u64)>> = layout
        .tiles
        .iter()
        .map(|t| crate::world::cache::key_if_wanted(&crate::worldload::WorldFiles::read(&t.world)).map(|k| (crate::world::cache::tile_path(&t.world, name), k ^ lkey.rotate_left(17))))
        .collect();
    let far: Vec<Vec<crate::world::gen::Tree>> = worlds
        .iter()
        .zip(&trees)
        .zip(&cache)
        .map(|((w, whole), c)| {
            let fkey = c.as_ref().map(|(_, k)| k ^ (crate::world::far::far_lod() as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15));
            let fpath = c.as_ref().map(|(p, _)| p.with_extension("far.bin"));
            if let (Some(p), Some(k)) = (&fpath, fkey) {
                if let Some(f) = crate::world::cache::read_far(p, k) {
                    return f;
                }
            }
            // Made from the whole trees: the ones built or read with the
            // world, or else read from its build cache for the purpose.
            let read: Vec<crate::world::gen::Tree>;
            let whole = if !whole.is_empty() {
                whole
            } else if !w.trees.is_empty() {
                &w.trees
            } else {
                read = c.as_ref().and_then(|(p, k)| crate::world::cache::read_trees(p, *k)).unwrap_or_default();
                &read
            };
            let t = std::time::Instant::now();
            let f = crate::world::far::reduce_all(whole, &w.lib, crate::world::gen::leaf_seed(w.def.seed));
            eprintln!("tile {}: far trees made in {:.0} ms", w.def.name, t.elapsed().as_secs_f32() * 1000.0);
            if let (Some(p), Some(k)) = (&fpath, fkey) {
                if let Err(e) = crate::world::cache::write_far(p, k, &f) {
                    eprintln!("tile {}: far trees not written: {e}", w.def.name);
                }
            }
            f
        })
        .collect();
    // Every tile's survey, for its herds and their trips (creatures/
    // roster.rs, roam.rs). A tile away from the start is measured with its
    // far trees, which keep every plant's place, size and kind: all the
    // survey reads of a tree, so its key and its cells are the same.
    if survey {
        for (i, w) in worlds.iter_mut().enumerate() {
            let path = crate::world::cache::tile_path(&layout.tiles[i].world, name).with_extension("survey.bin");
            let lent = w.trees.is_empty() && !far[i].is_empty();
            if lent {
                w.trees = far[i].clone();
            }
            w.survey = Some(crate::world::survey::Survey::load_or_build_at(w, &path));
            if lent {
                w.trees = Vec::new();
            }
        }
    }
    let maps = tile_maps(name, &layout, &mut worlds, &far, &cache);
    let mut used = std::collections::HashSet::new();
    for w in &mut worlds {
        used.extend(used_entries(w));
        w.f.drop_build_only();
    }
    let tiles: Vec<(Arc<World>, glam::Vec2)> = worlds.into_iter().zip(&layout.tiles).map(|(w, t)| (Arc::new(w), t.at)).collect();
    let world = tiles[main].0.clone();
    finish(name, world, used, Some(Atlas { name: name.to_string(), layout, tiles, main, trees: std::sync::Mutex::new(trees), far: std::sync::Mutex::new(far), cache, maps }))
}

fn finish(name: &str, world: Arc<World>, used: std::collections::HashSet<String>, atlas: Option<Atlas>) -> Result<Loaded, String> {
    let (mut models, species, items, mut colours, mut problems) = creatures_using(&world, used);
    // The platforms' models go after the creatures', with their palette
    // blocks after the creatures' blocks.
    let platform_models = models.len();
    // The world's own platforms, and then a plate for every door the
    // chronicle put on the land (`platforms::doors_in`): until now a door
    // was terrain, so it could not open and digging eroded it.
    // In an atlas, every tile's doors and the start tile's own platforms,
    // each moved out to its tile's corner.
    let mut platform_defs = Vec::new();
    let tiles: Vec<(Arc<World>, glam::Vec2)> = atlas.as_ref().map_or_else(|| vec![(world.clone(), glam::Vec2::ZERO)], |a| a.tiles.clone());
    for (w, at) in &tiles {
        let mut defs = if Arc::ptr_eq(w, &world) { w.def.platforms.clone() } else { Vec::new() };
        let doors = crate::platforms::doors_in(w);
        if !doors.is_empty() {
            eprintln!("world {}: {} doors", w.def.name, doors.len());
        }
        defs.extend(doors);
        for d in &mut defs {
            d.at = [d.at[0] + at.x, d.at[1] + at.y];
        }
        platform_defs.extend(defs);
    }
    let (platforms, plats) = crate::platforms::build(&platform_defs, &world.lib, &mut colours, &mut problems);
    models.extend(plats);
    for e in &problems {
        eprintln!("world {name}: {e}");
    }
    Ok(Loaded {
        world,
        atlas,
        models,
        species,
        items,
        colours,
        platforms,
        platform_models,
        platform_defs,
    })
}

/// The creatures and collectibles a built world can show: those its biomes
/// list (only biomes some cell took) and the items its events buried.
pub fn used_entries(world: &World) -> std::collections::HashSet<String> {
    let lib = &world.lib;
    let mut present = vec![false; lib.biomes.len()];
    for &b in &world.f.biome {
        present[b as usize] = true;
    }
    let mut used = std::collections::HashSet::new();
    // A zoo (creatures/zoo.rs) pens every creature it is asked for, whatever
    // the biomes list.
    if let Some(z) = &world.def.zoo {
        used.extend(lib.creatures.iter().filter(|c| crate::creatures::zoo::wanted(lib, z, &c.name)).map(|c| c.name.clone()));
    }
    for (b, def) in lib.biomes.iter().enumerate() {
        if present[b] {
            used.extend(def.creatures.iter().map(|c| c.creature.clone()));
            used.extend(def.collectibles.iter().map(|c| c.item.clone()));
        }
    }
    // The VG_SPAWN dev hook (creatures/spawn.rs) may name a creature no biome
    // here lists, to look at it before any world has it.
    if let Some(v) = lur_base::knob::VG_SPAWN.get() {
        used.extend(v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()));
    }
    // Hunters and their prey come along with whoever is listed, and rare
    // morphs with their parents (a morph of a morph too).
    for _ in 0..4 {
        for c in &lib.creatures {
            if used.contains(&c.name) {
                used.extend(c.behaviour.hunts.iter().filter(|n| *n != "player").cloned());
                // What it carries in a display (an acorn, a lizard), but not
                // what it only takes where a biome already lists it.
                used.extend(c.behaviour.displays.iter().filter(|d| !d.food_local()).filter_map(|d| d.food.clone()));
            }
            if c.rarity > 0.0 && c.like.as_ref().is_some_and(|p| used.contains(p)) {
                used.insert(c.name.clone());
            }
            // The entries its forms are drawn with: the lioness for the lion.
            if used.contains(&c.name) {
                used.extend(c.forms.each().map(|(_, f)| f.clone()));
            }
        }
    }
    used.extend(world.items.iter().map(|i| i.kind.clone()));
    used
}

/// Compile library creatures into models and resolve who flees and hunts
/// whom. Only the entries this world uses (`used_entries`) are built; the
/// others compile to empty models that are never spawned. Each built model
/// gets its own block of palette colours (models::FIXED_SLOTS), so a world
/// can use any number of colours and each model up to models::PALETTE_SLOTS.
/// Models, species and item models for the creatures and collectibles a world
/// uses, the palette colours they need, and any problems found.
pub fn creatures(world: &World) -> (Vec<Model>, Vec<Species>, Vec<ItemModel>, Vec<[f32; 4]>, Vec<String>) {
    creatures_using(world, used_entries(world))
}

/// `creatures`, for the entries in `used` (an atlas's tiles' together).
pub fn creatures_using(world: &World, used: std::collections::HashSet<String>) -> (Vec<Model>, Vec<Species>, Vec<ItemModel>, Vec<[f32; 4]>, Vec<String>) {
    let lib = &world.lib;
    let mut problems = Vec::new();
    let mut colours: Vec<[f32; 4]> = Vec::new();
    let mut models_out = Vec::new();
    let mut parts_out: Vec<Model> = Vec::new();
    // Which creatures ended up with a skeleton worth drawing.
    let mut has_bones: std::collections::HashSet<String> = Default::default();
    // Faceted animals (anim/facets.rs), to put on their parts after the bake:
    // the first part's model, the rig's bone names, the mesh, and its
    // colours' slots.
    let mut faceted_parts: Vec<(usize, Vec<String>, crate::anim::facets::Faceted, Vec<u8>, f32)> = Vec::new();
    // Creatures first, then collectibles, one model each.
    struct Src<'a> {
        name: &'a str,
        colors: &'a HashMap<String, Vec<f32>>,
        ops: &'a [crate::library::Op],
        voxel: f32,
        grid: [i32; 3],
        half_w: f32,
        height: f32,
        rig: Option<&'a crate::anim::RigDef>,
        /// Leaves a skeleton, so one is derived for it (creatures::age).
        bones: bool,
        /// Its entry asked for bones outright, rather than getting them from
        /// its size: worth a complaint if they don't read.
        bones_asked: bool,
        /// Never baked smooth (`CreatureDef::blocky`).
        blocky: bool,
    }
    let srcs: Vec<Src> = lib
        .creatures
        .iter()
        .map(|c| Src {
            name: &c.name,
            colors: &c.colors,
            ops: &c.ops,
            voxel: c.voxel,
            grid: c.grid,
            half_w: c.half_w,
            height: c.height,
            rig: c.rig.as_ref(),
            bones: crate::creatures::age::Stages::resolve(&c.ages, c.height).bones,
            bones_asked: c.ages.bones.as_deref() == Some("full"),
            blocky: c.blocky,
        })
        .chain(lib.collectibles.iter().map(|c| Src {
            name: &c.name,
            colors: &c.colors,
            ops: &c.ops,
            voxel: c.voxel,
            grid: [32, 32, 32],
            half_w: 0.15,
            height: 0.2,
            rig: None,
            bones: false,
            bones_asked: false,
            blocky: false,
        }))
        .collect();
    for (k, c) in srcs.iter().enumerate() {
        let creature = k < lib.creatures.len();
        let mut slot: HashMap<String, u8> = HashMap::new();
        if !used.contains(c.name) {
            models_out.push(models::from_cells(&[0u8; 32 * 32 * 32], c.voxel, c.half_w, c.height));
            continue;
        }
        // This model's block of the palette: its colours, then the two bone
        // colours if it may leave a skeleton (anim/bones.rs). Its part and
        // skeleton models use the same block.
        let start = colours.len();
        let block = (models::FIXED_SLOTS + start) as u32;
        let mut names: Vec<&String> = c.colors.keys().collect();
        names.sort();
        for name in names {
            let s = models::block_slot(&mut colours, start, models::linear_colour(&c.colors[name]));
            slot.insert(name.clone(), s);
        }
        // A faceted animal's colours share the block with its entry's own.
        let faceted = if creature && c.rig.is_some() && !c.blocky {
            crate::anim::facets::load(c.name).unwrap_or_else(|e| {
                problems.push(e);
                None
            })
        } else {
            None
        };
        let facet_slots: Vec<u8> = faceted.as_ref().map_or(Vec::new(), |f| f.colours.iter().map(|rgb| models::block_slot(&mut colours, start, models::linear_colour(&rgb[..]))).collect());
        let named = colours.len();
        let (bone_slot, bone_dark_slot) = if c.bones {
            (
                models::block_slot(&mut colours, start, models::linear_colour(&[238.0, 232.0, 214.0])),
                models::block_slot(&mut colours, start, models::linear_colour(&[186.0, 176.0, 152.0])),
            )
        } else {
            (0, 0)
        };
        problems.extend(models::block_problem(c.name, colours.len() - start));
        let resolve = |n: &str| -> Option<u8> {
            if n == "air" {
                return Some(0);
            }
            slot.get(n).copied()
        };
        let dims = crate::anim::slice::Dims(c.grid);
        let (_, cells) = shape::compile_slots(c.ops, c.grid, &resolve);
        let mut model = models::from_grid(&cells, dims, c.voxel, c.half_w, c.height);
        // A creature without a rig is drawn whole, so the whole model gets
        // the levels of detail; a rigged one's parts get them instead.
        // A blocky one gets none: it is drawn as its voxels at every distance.
        if creature && !c.blocky && c.rig.is_none() && dims == crate::anim::slice::Dims::CUBE {
            model = model.for_lod(&cells);
        }
        model.block = block;
        model.reach = crate::creatures::crowd::measure_reach(&cells, dims, c.voxel, c.half_w);
        if let Some(def) = c.rig {
            // Part models go after every whole model (see below).
            let sliced = crate::anim::slice::slice(def, c.ops, &cells, dims, &|n| resolve(n).is_some(), c.voxel, c.half_w, c.height);
            problems.extend(sliced.oversize.iter().map(|b| crate::anim::slice::oversize_problem(&c.name, b)));
            model.reach = crate::creatures::crowd::trunk_reach(model.reach, &sliced.rig, dims.pivot().z, c.voxel, c.half_w);
            let base = sliced.rig.clone();
            // Anything big enough to leave bones gets the skeleton inside it
            // derived from the same voxels (anim/bones.rs).
            // A skeleton nobody could read is no skeleton: a thin creature
            // can be tall and still come out with a dozen voxels of bone.
            let skeleton = c
                .bones
                .then(|| crate::anim::bones::skeletonise(&sliced, bone_slot, bone_dark_slot, c.voxel, c.half_w, c.height))
                .and_then(|(cells, parts)| {
                    let n = crate::anim::bones::voxels(&cells);
                    if n >= crate::anim::bones::MIN_BONE_VOXELS {
                        Some((crate::anim::bones::hulls(&sliced, &cells), parts))
                    } else {
                        if c.bones_asked {
                            problems.push(format!("{}: asked for bones but only {n} voxels of them read; set \"ages\": {{\"bones\": \"none\"}}", c.name));
                        }
                        None
                    }
                });
            let mut rig = base.clone();
            if let Some(f) = &faceted {
                crate::anim::facets::bind(f, &mut rig, c.voxel, dims.pivot(), &mut problems);
            }
            let first = srcs.len() + parts_out.len();
            rig.offset_models(first);
            // The parts' smooth meshes are baked from the whole body at once,
            // so they are one surface with seams that follow the joints.
            let body = models::BodyBake {
                cells: cells.clone(),
                dims: c.grid,
                owner: sliced.owner.clone(),
                parent: sliced.rig.bones.iter().map(|b| b.parent).collect(),
                loose: sliced.rig.bones.iter().map(|b| b.loose).collect(),
                origins: sliced.origins.clone(),
                parts: (first..first + sliced.parts.len()).collect(),
            };
            // A blocky creature's parts keep their voxels (and the coarse
            // far mesh), with no smooth body baked over them.
            if !c.blocky && faceted.is_none() {
                model.lod = Some(Box::new(models::Lods { body: Some(body), ..Default::default() }));
            }
            if let Some(f) = faceted {
                faceted_parts.push((first, rig.bones.iter().map(|b| b.name.clone()).collect(), f, facet_slots, c.voxel));
            }
            parts_out.extend(sliced.parts.into_iter().map(|mut m| {
                m.block = block;
                if let Some(l) = m.lod.as_mut() {
                    l.of_body = true;
                }
                m
            }));
            model.rig = Some(rig);
            if let Some((hulls, parts)) = skeleton {
                let mut srig = base;
                // Bones do not sag, and lie on bone rather than on flesh.
                srig.soft = None;
                crate::anim::bones::set_hulls(&mut srig, hulls);
                srig.offset_models(srcs.len() + parts_out.len());
                parts_out.extend(parts.into_iter().map(|mut m| {
                    m.block = block;
                    m
                }));
                model.skeleton = Some(srig);
            }
        }
        if model.skeleton.is_some() {
            has_bones.insert(c.name.to_string());
        } else {
            // No skeleton came of it, so the bone colours are not wanted.
            colours.truncate(named);
        }
        models_out.push(model);
    }
    models_out.extend(parts_out);
    // The decimated and coarse meshes of every creature model and part in
    // use (docs/CREATURES.md "Model resolution and decimation").
    let t0 = std::time::Instant::now();
    models::bake_all(&mut models_out);
    // A faceted animal's parts draw its triangles; a bone the file has none
    // for draws nothing, since its voxels sit where the old joint was.
    for (first, bones, f, slots, voxel) in &faceted_parts {
        for (b, name) in bones.iter().enumerate() {
            let Some(m) = models_out.get_mut(first + b) else { continue };
            let joint = f.joints.get(name).map_or(glam::Vec3::ZERO, |j| glam::Vec3::from(*j));
            let pivot = m.pivot;
            let pack = |p: Option<&crate::anim::facets::Part>| p.map_or(Vec::new(), |p| crate::anim::facets::pack(p, joint, pivot, *voxel, slots));
            let (near, far) = (pack(f.near.get(name)), pack(f.far.get(name)));
            if near.is_empty() {
                m.mesh.quads.clear();
            }
            let l = m.lod.get_or_insert_with(Default::default);
            l.coarse = Default::default();
            l.near = near;
            l.far = far;
            l.faceted = true;
            // Its feather cards: a model of its own on the same joint and
            // instance, drawn by the feather pipeline (render `cards`).
            if let Some(cards) = f.feathers.as_ref().and_then(|x| x.get(name)).filter(|c| !c.is_empty() && !m.mesh.quads.is_empty()) {
                let near = crate::anim::facets::pack_feathers(cards, f.near.get(name), joint, m.pivot, *voxel, slots);
                let twin = Model {
                    mesh: m.mesh.clone(),
                    voxel: m.voxel,
                    pivot: m.pivot,
                    half_w: m.half_w,
                    height: m.height,
                    reach: m.reach,
                    rig: None,
                    skeleton: None,
                    block: m.block,
                    lod: Some(Box::new(models::Lods { near, faceted: true, cards: true, ..Default::default() })),
                };
                models_out.push(twin);
                let k = models_out.len() - 1;
                if let Some(l) = models_out[first + b].lod.as_mut() {
                    l.feathers = Some(k - (first + b));
                }
            }
            let Some(m) = models_out.get_mut(first + b) else { continue };
            // A wing's folded twin: a model of its own on the same joint,
            // drawn instead of the wing as it folds (anim/mod.rs).
            let Some(fold) = f.folded.as_ref().filter(|x| x.near.contains_key(name)) else { continue };
            let (fnear, ffar) = (pack(fold.near.get(name)), pack(fold.far.get(name)));
            let twin = Model {
                mesh: m.mesh.clone(),
                voxel: m.voxel,
                pivot: m.pivot,
                half_w: m.half_w,
                height: m.height,
                reach: m.reach,
                rig: None,
                skeleton: None,
                block: m.block,
                lod: Some(Box::new(models::Lods { near: fnear, far: ffar, faceted: true, ..Default::default() })),
            };
            if twin.mesh.quads.is_empty() {
                // push_parts_at skips a part with no quads; the twin's own
                // triangles are what it draws
                continue;
            }
            models_out.push(twin);
            let k = models_out.len() - 1;
            if let Some(l) = models_out[first + b].lod.as_mut() {
                l.folded = Some(k - (first + b));
            }
        }
    }
    if lur_base::knob::LOD_TIMES.is_set() {
        eprintln!("creature levels of detail baked in {:.0} ms", t0.elapsed().as_secs_f64() * 1000.0);
        // Creatures in use that would draw as voxels even in smooth mode.
        // A part with no voxels of its own draws nothing in either mode.
        let smooth = |k: usize| models_out.get(k).is_some_and(|m| m.mesh.quads.is_empty() || m.lod.as_ref().is_some_and(|l| !l.near.is_empty()));
        let square: Vec<&str> = srcs[..lib.creatures.len()]
            .iter()
            .enumerate()
            .filter(|(_, c)| used.contains(c.name))
            .filter(|&(k, _)| match &models_out[k].rig {
                Some(r) => !r.bones.iter().all(|b| smooth(b.model)),
                None => !smooth(k),
            })
            .map(|(_, c)| c.name)
            .collect();
        let n = srcs[..lib.creatures.len()].iter().filter(|c| used.contains(c.name)).count();
        eprintln!("{} of {n} creatures in use have smooth meshes; without: {square:?}", n - square.len());
    }
    let mut species: Vec<Species> = lib
        .creatures
        .iter()
        .enumerate()
        .map(|(k, c)| Species {
            name: c.name.clone(),
            model: k,
            beh: c.behaviour.clone(),
            flees: c.behaviour.flees_from.iter().filter_map(|n| lib.creature(n)).collect(),
            hunts: c.behaviour.hunts.iter().filter_map(|n| lib.creature(n)).collect(),
            flees_player: c.behaviour.flees_from.iter().any(|n| n == "player"),
            like: c.like.clone(),
            quota: k,
            water: None,
            is_water_form: false,
            vary: c.vary.clone(),
            coats: crate::variety::wears(&lib.creature_coats(k), &c.colors),
            morphs: lib.creature_morphs(k),
            ages: {
                let mut a = crate::creatures::age::Stages::resolve(&c.ages, c.height);
                a.bones &= has_bones.contains(&c.name);
                a
            },
            aged_tint: crate::variety::aged_tint(&c.colors.values().map(|v| [0, 1, 2].map(|i| models::linear_colour(v)[i])).collect::<Vec<_>>()),
            forms: Default::default(),
        })
        .collect();
    // Each species' forms, as model indices (each entry's model is at its
    // own index).
    for (k, c) in lib.creatures.iter().enumerate() {
        let f = &c.forms;
        let at = |n: &Option<String>| n.as_deref().and_then(|n| lib.creature(n));
        species[k].forms = crate::creatures::Forms {
            female: at(&f.female),
            male: at(&f.male),
            juvenile: at(&f.juvenile),
        };
    }
    water_forms(&mut species, lib);
    let n = lib.creatures.len();
    let items = lib
        .collectibles
        .iter()
        .enumerate()
        .map(|(k, c)| ItemModel {
            name: c.name.clone(),
            display: c.display.clone(),
            model: n + k,
            spin: c.spin,
        })
        .collect();
    (models_out, species, items, colours, problems)
}

/// Build the second form of every species whose entry has an `in_water`
/// block, and link the two. The water form shares the land form's model,
/// colours, variation and ages, and fills its quota, so one library entry and
/// one name covers an animal on the bank and in the water: a biome lists
/// `alligator`, and where it lands decides which form it is.
///
/// A rare morph inherits `in_water` with the rest of its parent, so it gets a
/// water form too; the water form's morph list points at those, so Old Pale
/// can be met swimming or hauled out.
fn water_forms(species: &mut Vec<Species>, lib: &crate::library::Library) {
    let mut made: Vec<(usize, usize)> = Vec::new();
    for k in 0..species.len() {
        let Some(beh) = lib.creatures[k].in_water.clone() else {
            continue;
        };
        let land = &species[k];
        let twin = Species {
            name: format!("{}@water", land.name),
            model: land.model,
            flees: beh.flees_from.iter().filter_map(|n| lib.creature(n)).collect(),
            hunts: beh.hunts.iter().filter_map(|n| lib.creature(n)).collect(),
            flees_player: beh.flees_from.iter().any(|n| n == "player"),
            beh,
            like: land.like.clone(),
            quota: land.quota,
            water: Some(k),
            is_water_form: true,
            vary: land.vary.clone(),
            // The same animal, so the same coats: an albino alligator is
            // albino among the knees as well as on the bank.
            coats: land.coats.clone(),
            morphs: Vec::new(),
            ages: land.ages,
            aged_tint: land.aged_tint,
            forms: land.forms,
        };
        made.push((k, species.len()));
        species.push(twin);
    }
    for &(land, twin) in &made {
        species[land].water = Some(twin);
    }
    // A water form's morphs are its land form's morphs' own water forms; a
    // morph without one cannot swim, so it is left out rather than dropped
    // into the water moving like a land animal.
    for &(land, twin) in &made {
        let morphs: Vec<(usize, f32)> = species[land].morphs.clone().into_iter().filter_map(|(m, chance)| species[m].water.map(|mw| (mw, chance))).collect();
        species[twin].morphs = morphs;
    }
}

#[cfg(test)]
mod tests {
    use crate::library::{data_root, Library};

    /// A species with an `in_water` block gets a second form at load, sharing
    /// its model and its place in a biome's quota, so one entry and one name
    /// covers the animal on the bank and in the water.
    #[test]
    fn a_water_form_is_the_same_animal() {
        let (lib, errs) = Library::load(&data_root());
        assert!(errs.is_empty(), "{errs:#?}");
        // No world should still be reaching for a separate swimming entry.
        assert!(!lib.creatures.iter().any(|c| c.name.starts_with("swimming_")), "swimming_X entries are gone");
        // Loading a world installs its material table, which is one per
        // process (`matlib::table_lock`).
        let _table = crate::world::matlib::table_lock();
        let world = super::load("lowmouth", false).expect("lowmouth builds");
        let species = &world.species;
        let find = |n: &str| species.iter().position(|s| s.name == n).unwrap_or_else(|| panic!("no {n}"));
        let gator = find("alligator");
        let swimming = species[gator].water.expect("an alligator can swim");
        assert!(species[swimming].is_water_form);
        assert_eq!(species[swimming].name, "alligator@water");
        assert_eq!(species[swimming].model, species[gator].model, "the same animal, so the same model");
        assert_eq!(species[swimming].quota, gator, "it fills the alligator's place in the biome");
        assert_eq!(species[swimming].water, Some(gator), "and points back, so it can haul out");
        assert_eq!(species[swimming].beh.movement, crate::library::Movement::School);
        assert_eq!(species[gator].beh.movement, crate::library::Movement::Haulout);
        // Old Pale is a morph of the alligator itself now, so it can be met
        // basking as well as swimming: both forms carry it.
        let pale = find("old_pale");
        assert!(species[gator].morphs.iter().any(|&(m, _)| m == pale), "a morph of the animal on the bank");
        let pale_water = species[pale].water.expect("Old Pale can swim");
        assert!(species[swimming].morphs.iter().any(|&(m, _)| m == pale_water), "and of the one in the water");
    }
}
