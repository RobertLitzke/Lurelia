//! Tools that inspect a world without playing it: generation profile, map,
//! validation and gazetteer.

use crate::cli::Args;
use crate::{mesh, world, worldload, worldmodels};
use std::time::Instant;

/// Generate and mesh the columns round the spawn on one thread, and report
/// where the time goes. With GEN_HASH=1 it also hashes the voxels and the
/// meshes, to check that a change to the code leaves the land as it was.
pub fn profile_gen(args: &Args) {
    use std::sync::atomic::Ordering;
    use world::gen::{ColKey, GenScratch, GEN_NANOS, VPM};
    let gen = match crate::launch::load(&worldload::selected()) {
        Ok(l) => world::gen::Generator::with_world(l.world),
        Err(_) => world::gen::Generator::new(world::spec::WorldSpec::load_or_create(&args.save_dir.join("random").join("world.json")).expect("world.json")),
    };
    // Round the spawn point, or round `--ground X,Z` when given.
    let (sp, _) = gen.spawn_point();
    let (gx, gz) = args.ground.unwrap_or((sp.x, sp.z));
    let (cx, cz) = ((gx * VPM) as i32 / 32, (gz * VPM) as i32 / 32);
    let mut scratch = GenScratch::default();
    let mut m = mesh::Mesh::default();
    let (mut chunks, mut quads, mut mesh_ns) = (0u64, 0u64, 0u64);
    // The most materials one chunk's palette held, and how many fell past
    // its 255th and were drawn as another.
    let (mut widest, mut over) = (0usize, 0u64);
    let hashing = lur_base::knob::GEN_HASH.is_set();
    let (mut voxel_hash, mut mesh_hash) = (crate::util::FxHasher::default(), crate::util::FxHasher::default());
    let t = Instant::now();
    let mut n = 0;
    for dz in -8..8 {
        for dx in -9..10 {
            let key = ColKey { lod: 0, x: cx + dx, z: cz + dz };
            gen.gen_column_with(key, None, &mut scratch, |_, v, _| {
                use std::hash::Hasher;
                let tm = Instant::now();
                mesh::mesh_chunk_h(v, !args.blocky, None, true, &mut m);
                mesh_ns += tm.elapsed().as_nanos() as u64;
                chunks += 1;
                quads += m.quads.len() as u64;
                widest = widest.max(m.palette.ids.len().saturating_sub(1));
                over += m.palette.over as u64;
                if hashing {
                    // A byte a voxel while ids fit one, so the hash matches
                    // builds from before ids were two bytes.
                    let mut bytes = Vec::with_capacity(v.len());
                    for &id in v.iter() {
                        bytes.push(id as u8);
                        if id > 255 {
                            bytes.push((id >> 8) as u8);
                        }
                    }
                    voxel_hash.write(&bytes);
                    mesh_hash.write(bytemuck::cast_slice(&m.quads_by_id()));
                }
            });
            n += 1;
        }
    }
    let total = t.elapsed().as_secs_f64() * 1000.0;
    let ms = |i: usize| GEN_NANOS[i].load(Ordering::Relaxed) as f64 / 1e6;
    println!(
        "{n} columns, {chunks} chunks, {quads} quads in {total:.0} ms ({:.2} ms/column, {:.2} ms/chunk)",
        total / n as f64,
        total / chunks as f64
    );
    println!(
        "  column samples {:.0} ms | tree lookup {:.0} ms | voxel fill {:.0} ms | tree drawing {:.0} ms | meshing {:.0} ms",
        ms(0),
        ms(1),
        ms(2),
        ms(3),
        mesh_ns as f64 / 1e6
    );
    println!("  palettes: at most {widest} materials in a chunk, {over} past the 255th");
    if hashing {
        use std::hash::Hasher;
        println!("GEN_HASH voxels {:016x} meshes {:016x}", voxel_hash.finish(), mesh_hash.finish());
    }
}

/// `--moss-report`: how much moss a world grows. Generates every fourth
/// 8 m column across the world (a sixteenth of it) at full detail and counts
/// the voxels open to the air by what they are: moss on a host (rock, bark,
/// stone: `rock_moss`, `tree_moss`, `karst_moss`, `mossy_stone`...), moss
/// ground (a biome's mossy surface), lichen, and the moss painted over a
/// material's faces (world/moss.rs), as the faces it would cover at its
/// share. For comparing a world before and after a change to world/moss.rs.
pub fn moss_report(_args: &Args) {
    use world::gen::{pidx, ColKey, GenScratch, CHUNK, M, MY, VPM};
    let gen = match crate::launch::load(&worldload::selected()) {
        Ok(l) => world::gen::Generator::with_world(l.world),
        Err(e) => {
            eprintln!("moss-report: {e}");
            std::process::exit(1);
        }
    };
    if let Some(w) = gen.world.as_ref() {
        world::matlib::install(&w.lib);
    }
    // The painted share as the shader scales it (scene.wgsl `moss_over`).
    let paint = gen.world.as_ref().map_or(1.0, |w| world::moss::uniform(w)[3]) as f64;
    let cols = (gen.spec.size_m * VPM) as i32 / CHUNK;
    let mut scratch = GenScratch::default();
    let (mut host, mut ground, mut lichen, mut painted, mut open) = (0u64, 0u64, 0u64, 0.0f64, 0u64);
    let mut by: std::collections::BTreeMap<String, u64> = Default::default();
    let mut names: std::collections::HashMap<world::material::Mat, String> = Default::default();
    let mut all: std::collections::HashMap<String, u64> = Default::default();
    // Host moss per sampled column, with the mean spot, for aiming shots.
    let mut spots: Vec<(u64, [f64; 5])> = Vec::new();
    let t = Instant::now();
    for cz in (1..cols).step_by(4) {
        for cx in (1..cols).step_by(4) {
            let mut spot = (0u64, [0.0f64; 5]);
            gen.gen_column_with(ColKey { lod: 0, x: cx, z: cz }, None, &mut scratch, |cy, v, _| {
                for y in MY..MY + 32 {
                    for z in M..M + 32 {
                        for x in M..M + 32 {
                            let m = v[pidx(x, y, z)];
                            if m == world::material::AIR {
                                continue;
                            }
                            let air = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)]
                                .iter()
                                .any(|&(dx, dy, dz): &(i32, i32, i32)| v[pidx((x as i32 + dx) as usize, (y as i32 + dy) as usize, (z as i32 + dz) as usize)] == world::material::AIR);
                            if !air {
                                continue;
                            }
                            open += 1;
                            // Names come upper case with spaces ("ROCK MOSS").
                            let name = names.entry(m).or_insert_with(|| world::matlib::name(world::matlib::base(m)).unwrap_or("").to_lowercase().replace(' ', "_")).as_str();
                            *all.entry(if name.is_empty() { format!("#{m}") } else { name.to_string() }).or_default() += 1;
                            let p = world::matlib::moss(m) & 255;
                            if p > 0 {
                                painted += p as f64 / 100.0 * paint;
                            }
                            if name.contains("lichen") {
                                lichen += 1;
                            } else if matches!(name, "rock_moss" | "tree_moss" | "karst_moss" | "mossy_stone" | "log_moss" | "spanish_moss" | "moss_flagstone") {
                                host += 1;
                                {
                                    // Mean spot, and the mean way its faces look (x, z).
                                    let open = |dx: i32, dz: i32| (v[pidx((x as i32 + dx) as usize, y, (z as i32 + dz) as usize)] == world::material::AIR) as i32 as f64;
                                    let at = [cx * CHUNK + x as i32 - M as i32, cy * CHUNK + y as i32 - MY as i32, cz * CHUNK + z as i32 - M as i32].map(|c| c as f64 / VPM as f64);
                                    spot.0 += 1;
                                    for (a, c) in spot.1.iter_mut().zip([at[0], at[1], at[2], open(1, 0) - open(-1, 0), open(0, 1) - open(0, -1)]) {
                                        *a += c;
                                    }
                                }
                                *by.entry(name.to_string()).or_default() += 1;
                            } else if name.contains("moss") && name != "moss_campion" {
                                ground += 1;
                                *by.entry(name.to_string()).or_default() += 1;
                            }
                        }
                    }
                }
            });
            spots.push(spot);
        }
    }
    let per = |n: f64| n * 1e4 / open.max(1) as f64;
    println!(
        "moss {}: per 10k open voxels host {:.1}, ground {:.1}, lichen {:.1}, painted {:.1}; {open} open voxels in {:.0} s",
        worldload::selected(),
        per(host as f64),
        per(ground as f64),
        per(lichen as f64),
        per(painted),
        t.elapsed().as_secs_f64()
    );
    for (k, n) in by {
        println!("  {k}: {:.1}", per(n as f64));
    }
    spots.sort_by_key(|s| std::cmp::Reverse(s.0));
    for (n, p) in spots.iter().take(8).filter(|s| s.0 > 0) {
        let k = *n as f64;
        // Yaw as --look takes it (0 looks to -z, 90 to -x), for a camera on
        // the open side looking back at the moss.
        let yaw = p[3].atan2(p[4]).to_degrees().rem_euclid(360.0);
        println!("  spot {:.0},{:.0},{:.0} seen from yaw {yaw:.0}: {n} host moss voxels", p[0] / k, p[1] / k, p[2] / k);
    }
    if lur_base::knob::GEN_HASH.is_set() {
        let mut v: Vec<_> = all.into_iter().collect();
        v.sort_by_key(|e| std::cmp::Reverse(e.1));
        for (k, n) in v.into_iter().take(25) {
            println!("  all {k}: {:.1}", per(n as f64));
        }
    }
}

/// Top-down map for tuning the generator: height-shaded colours, plus a summary.
/// `--map` for an atlas: every tile built against the atlas's table, the
/// whole atlas drawn at `VG_MAP_M` metres a pixel (default 4), and each seam
/// and four-way corner measured.
pub fn atlas_map(name: &str, path: &std::path::Path) -> i32 {
    let layout = match world::tiles::layout(name) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("atlas {name}: {e}");
            return 1;
        }
    };
    for t in &layout.tiles {
        println!("tile {:<12} at ({:>5.0}, {:>5.0}), {:.0} m", t.world, t.at.x, t.at.y, t.size);
    }
    let (lib, errors) = match world::tiles::library(&layout) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };
    for e in &errors {
        eprintln!("library: {e}");
    }
    println!(
        "atlas {}: {} tiles, {:.0} x {:.0} m, {} biomes, {} texture layers",
        layout.name,
        layout.tiles.len(),
        layout.extent.x,
        layout.extent.y,
        lib.biomes.len(),
        world::matlib::layer_count()
    );
    let worlds = match world::tiles::build_all(&layout, &lib) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("atlas {name}: {e}");
            return 1;
        }
    };
    for line in world::tiles::seam_report(&layout, &worlds) {
        println!("{line}");
    }
    let m_px = lur_base::knob::VG_MAP_M.or(4.0f32);
    let (w, h, img) = world::tiles::map_image(&layout, &worlds, m_px);
    match lur_base::util::save_png(path, w as u32, h as u32, &img) {
        Ok(()) => {
            println!("map written to {} ({w} x {h})", path.display());
            0
        }
        Err(e) => {
            eprintln!("{}: {e}", path.display());
            1
        }
    }
}

pub fn write_map(args: &Args, path: &std::path::Path) {
    let spec = world::spec::WorldSpec::load_or_create(&args.save_dir.join("random").join("world.json")).expect("world.json");
    let gen = world::gen::Generator::new(spec.clone());
    let n = 512usize;
    let cell = spec.size_m / n as f32;
    let hs = gen.height_grid(n);
    let sea = spec.sea_level_m;
    let mut img = vec![0u8; n * n * 4];
    let (mut land, mut steep, mut maxh) = (0usize, 0usize, f32::MIN);
    for z in 0..n {
        for x in 0..n {
            let h = hs[z * n + x];
            let hx = hs[z * n + (x + 1).min(n - 1)];
            let hz = hs[(z + 1).min(n - 1) * n + x];
            let slope = ((hx - h).powi(2) + (hz - h).powi(2)).sqrt() / cell;
            maxh = maxh.max(h);
            let shade = (1.0 + ((h - hx) + (h - hz)) * 0.6).clamp(0.5, 1.4);
            let c: [f32; 3] = if h < sea {
                let d = ((sea - h) / 10.0).min(1.0);
                [30.0 + 40.0 * (1.0 - d), 90.0 + 60.0 * (1.0 - d), 140.0 + 40.0 * (1.0 - d)]
            } else {
                land += 1;
                if slope > 1.0 {
                    steep += 1;
                }
                if h < sea + 1.0 {
                    [220.0, 205.0, 150.0]
                } else if slope > 1.0 {
                    [130.0, 128.0, 124.0]
                } else if h > spec.snow_line_m {
                    [240.0, 244.0, 250.0]
                } else {
                    let t = ((h - sea) / 60.0).clamp(0.0, 1.0);
                    [80.0 + 70.0 * t, 140.0 - 20.0 * t, 60.0 + 30.0 * t]
                }
            };
            let i = (z * n + x) * 4;
            for k in 0..3 {
                img[i + k] = (c[k] * shade).clamp(0.0, 255.0) as u8;
            }
            img[i + 3] = 255;
        }
    }
    let (sp, _) = gen.spawn_point();
    let (sx, sz) = ((sp.x / cell) as i32, (sp.z / cell) as i32);
    for d in -4i32..=4 {
        for (x, z) in [(sx + d, sz), (sx, sz + d)] {
            if (0..n as i32).contains(&x) && (0..n as i32).contains(&z) {
                let i = (z as usize * n + x as usize) * 4;
                img[i..i + 3].copy_from_slice(&[255, 0, 0]);
            }
        }
    }
    crate::util::save_png(path, n as u32, n as u32, &img).expect("map file");
    println!(
        "land {:.0}%  steep {:.1}% of land  highest {:.1} m (sea {:.0} m)  spawn {:.0},{:.1},{:.0}",
        land as f32 * 100.0 / (n * n) as f32,
        steep as f32 * 100.0 / land.max(1) as f32,
        maxh,
        sea,
        sp.x,
        sp.y,
        sp.z
    );
}

/// `--gazetteer` and `--validate`: build the selected world and report on it and
/// the library. Returns the exit code (1 when anything is wrong).
pub fn check_world(args: &Args) -> i32 {
    let name = worldload::selected();
    let files = worldload::WorldFiles::read(&name);
    let (edges, seam_problems) = worldload::edges_for(&files);
    // Every entry is checked, and then the world is built as the game
    // builds it, with only its own biomes and its neighbours'.
    let (mut lib, errors) = worldload::whole_library_for(&files);
    let mut problems: Vec<String> = errors;
    problems.extend(seam_problems);
    problems.extend(crate::libcheck::validate(&lib));
    for m in &lib.materials {
        if let Some(t) = m.tread.as_deref().filter(|t| !world::named::TREADS.contains(t)) {
            problems.push(format!("material {}: no tread class called {t} ({})", m.name, world::named::TREADS.join(", ")));
        }
    }
    // Values the library takes from entries' names (world/named.rs): each
    // is a field the entry could set instead.
    for (prop, names) in world::named::report(&lib) {
        let shown: Vec<&str> = names.iter().take(12).map(String::as_str).collect();
        let more = if names.len() > shown.len() { format!(" and {} more", names.len() - shown.len()) } else { String::new() };
        println!("from names: {prop} for {}: {}{more}", names.len(), shown.join(", "));
    }
    let summary = lib.summary();
    if let Some(mine) = worldload::held_biomes(&files) {
        lib.keep_biomes(&mine);
    }
    problems.extend(crate::brain::avatar::build(Some(&lib), &mut crate::models::palette()).problems);
    println!("library: {summary}; {} biomes and {} texture layers for this world", lib.biomes.len(), world::matlib::layer_count());
    match world::chronicle::build_world_with(&files, lib, &edges) {
        Ok(w) => {
            if args.gazetteer {
                println!("{}", world::chronicle::gazetteer(&w));
            }
            problems.extend(w.warnings.iter().map(|x| format!("world {name}: {x}")));
            problems.extend(w.def.gravity.problem().map(|x| format!("world {name}: {x}")));
            if crate::launch::explorable(&name) {
                problems.extend(world::survey::Survey::check(&w, &files.dir).map(|x| format!("world {name}: {x}")));
            }
            if let Some(sh) = w.def.shooter.as_ref() {
                problems.extend(crate::shooter::teams::check(sh).into_iter().map(|x| format!("world {name}: {x}")));
                // Every fighter its own spawn: the player and the most bots
                // the launch screen offers.
                if let Some(most) = sh.max_bots {
                    if most + 1 > sh.spawns.len() {
                        problems.push(format!("world {name}: max_bots {most} with the player is {} fighters for {} spawns", most + 1, sh.spawns.len()));
                    }
                    if most > crate::launch::BOT_NAMES.len() {
                        problems.push(format!("world {name}: max_bots {most}, and there are names for only {}", crate::launch::BOT_NAMES.len()));
                    }
                }
            }
            let (_, species, _, colours, colour_problems) = worldmodels::creatures(&w);
            problems.extend(colour_problems.iter().map(|x| format!("world {name}: {x}")));
            // What a new world feature can still spend: voxel ids
            // (`matlib::LIB_IDS`, grain copies included). Creature colours have no
            // budget (each model has a palette block of its own), so they
            // are only counted.
            let ids = world::matlib::LIB_IDS.map(|m| m as world::material::Mat).filter(|&m| world::matlib::key(m).is_some() || world::matlib::faces(m).is_some()).count();
            let short = world::matlib::grainless();
            println!(
                "world {name}: budgets: {ids} of {} material ids{}; {} creature and collectible colours",
                world::matlib::LIB_IDS.len(),
                if short > 0 {
                    format!(" ({short} woods drawn without grain: no ids left for it)")
                } else {
                    String::new()
                },
                colours.len()
            );
            let used = worldmodels::used_entries(&w);
            println!(
                "world {name}: built in {:.0} ms; {} of {} creature species used",
                w.build_ms,
                species.iter().filter(|s| used.contains(&s.name)).count(),
                species.len()
            );
            for fall in &w.f.falls {
                println!(
                    "waterfall: lip ({:.0}, {:.1}, {:.0}), drop {:.1} m, {:.1} m wide, lands at ({:.0}, {:.0})",
                    fall.lip.x,
                    fall.lip.y,
                    fall.lip.z,
                    fall.lip.y - fall.foot,
                    fall.width,
                    fall.splash.x,
                    fall.splash.z
                );
            }
        }
        Err(e) => problems.push(format!("world {name}: {e}")),
    }
    for p in &problems {
        println!("problem: {p}");
    }
    if problems.is_empty() {
        println!("no problems");
        0
    } else {
        1
    }
}

/// `--seam out.png`: build the selected world against its neighbours, say how
/// each edge meets, and write a map of the world and its neighbours side by
/// side at half a pixel a metre (`VG_MAP_PX_PER_M` changes it).
pub fn seam(path: &std::path::Path) -> i32 {
    use glam::Vec2;
    use world::seam::{Edge, Side};
    let name = worldload::selected();
    let files = worldload::WorldFiles::read(&name);
    let (near, problems) = worldload::neighbours_of(&files);
    for p in &problems {
        eprintln!("{p}");
    }
    if near.is_empty() {
        eprintln!("world {name} names no neighbours that build");
        return 1;
    }
    let (size, sea) = (files.num("size_m"), files.num("sea_level_m"));
    let n = (size / world::fields::CELL).round() as usize;
    let edges: Vec<Edge> = near.iter().map(|(s, o, w)| Edge::take(w, *s, *o, n, sea)).collect();
    let (lib, _) = worldload::library_for(&files);
    let w = match world::chronicle::build_world_with(&files, lib, &edges) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("world {name}: {e}");
            return 1;
        }
    };
    for l in w.log.iter().filter(|l| l.contains("seam")) {
        println!("{}", l.trim());
    }
    for e in &edges {
        println!("{}", world::seam::report(&w, e));
    }
    // Each world's corner in this world's metres, then one canvas round all.
    let per_m: f32 = lur_base::knob::VG_MAP_PX_PER_M.or(0.5);
    let mut tiles: Vec<(Vec2, &world::fields::World)> = vec![(Vec2::ZERO, &w)];
    for (side, off, far) in &near {
        let fs = far.f.size;
        let at = match side {
            Side::South => Vec2::new(*off, size),
            Side::North => Vec2::new(*off, -fs),
            Side::East => Vec2::new(size, *off),
            Side::West => Vec2::new(-fs, *off),
        };
        tiles.push((at, far));
    }
    let lo = tiles.iter().fold(Vec2::splat(f32::MAX), |a, (p, _)| a.min(*p));
    let hi = tiles.iter().fold(Vec2::splat(f32::MIN), |a, (p, t)| a.max(*p + Vec2::splat(t.f.size)));
    let (cw, ch) = (((hi.x - lo.x) * per_m) as usize, ((hi.y - lo.y) * per_m) as usize);
    let mut canvas = vec![0u8; cw * ch * 4];
    for (at, t) in &tiles {
        let px = (t.f.size * per_m) as usize;
        let img = world::atlas::image(t, px);
        let (ox, oy) = (((at.x - lo.x) * per_m) as usize, ((at.y - lo.y) * per_m) as usize);
        for y in 0..px.min(ch.saturating_sub(oy)) {
            let row = &img[y * px * 4..(y + 1) * px * 4];
            let start = ((oy + y) * cw + ox) * 4;
            let len = (px * 4).min((cw - ox) * 4);
            canvas[start..start + len].copy_from_slice(&row[..len]);
        }
    }
    if let Err(e) = crate::util::save_png(path, cw as u32, ch as u32, &canvas) {
        eprintln!("{}: {e}", path.display());
        return 1;
    }
    println!("wrote {} ({cw} x {ch})", path.display());
    0
}
