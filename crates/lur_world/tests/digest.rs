//! A digest of every shipped world as it generates, for checking that a
//! refactor leaves the worlds as they were. Not run by default:
//!
//! VG_NO_CACHE=1 LUR_DIGEST_OUT=path cargo test -p lur_world --release --test digest -- --ignored --nocapture
//!
//! writes one line per world (`name digest counts`) to `path` and each world's
//! warnings to `path.warnings`. Material ids are hashed by name, so a change
//! in which ids a world's materials get does not show; a change in what is
//! drawn does. `LUR_DIGEST_WORLDS=a,b` limits it to some worlds.

use lur_world::world::chronicle;
use lur_world::world::gen::{ColKey, GenScratch, Generator, CHUNK};
use lur_world::world::matlib;
use lur_world::worldload;
use std::hash::{Hash, Hasher};

fn mat_key(m: u16) -> (Option<&'static str>, u8) {
    (matlib::key(matlib::base(m)), matlib::grain_axis(m) as u8)
}

#[test]
#[ignore]
fn digest_worlds() {
    let out = std::env::var("LUR_DIGEST_OUT").expect("LUR_DIGEST_OUT");
    let only: Option<Vec<String>> = std::env::var("LUR_DIGEST_WORLDS").ok().map(|s| s.split(',').map(String::from).collect());
    let mut names = worldload::folders();
    names.sort();
    let mut lines = String::new();
    let mut warn = String::new();
    for name in names {
        if only.as_ref().is_some_and(|o| !o.contains(&name)) {
            continue;
        }
        let t = std::time::Instant::now();
        let files = worldload::WorldFiles::read(&name);
        let (edges, _) = worldload::edges_for(&files);
        let (lib, _) = worldload::library_for(&files);
        let world = match chronicle::build_world_with(&files, lib, &edges) {
            Ok(w) => w,
            Err(e) => {
                lines.push_str(&format!("{name} ERROR {e}\n"));
                continue;
            }
        };
        let mut h = std::collections::hash_map::DefaultHasher::new();
        // Fields, with materials by name.
        let f = &world.f;
        for v in &f.h {
            v.to_bits().hash(&mut h);
        }
        f.water.hash(&mut h);
        f.biome.hash(&mut h);
        for &s in &f.surface {
            mat_key(s).hash(&mut h);
        }
        // Placed structures and the spawn.
        for p in &world.placed {
            (world.lib.structures.get(p.def).map(|s| s.name.as_str()), p.origin, p.rot, p.age.to_bits(), p.seed).hash(&mut h);
        }
        (world.spawn.x.to_bits(), world.spawn.y.to_bits(), world.spawn.z.to_bits(), world.spawn_yaw.to_bits()).hash(&mut h);
        for it in &world.items {
            (&it.kind, it.pos.x.to_bits(), it.pos.y.to_bits(), it.pos.z.to_bits()).hash(&mut h);
        }
        world.item_keys.hash(&mut h);
        for t in &world.trees {
            (t.pos.x.to_bits(), t.pos.y.to_bits(), t.pos.z.to_bits(), t.top.to_bits(), mat_key(t.leaf), mat_key(t.bark), t.seed, t.blobs.len()).hash(&mut h);
        }
        let (nplaced, ntrees) = (world.placed.len(), world.trees.len());
        let mut warnings = world.warnings.clone();
        warnings.sort();
        let size = world.def.size_m;
        let anchors: Vec<[i32; 3]> = world.placed.iter().step_by((world.placed.len() / 40).max(1)).map(|p| p.origin).collect();
        // Voxels: a coarse grid of the whole world, and full detail at a
        // spread of placed structures.
        let gen = Generator::with_world(std::sync::Arc::new(world));
        let mut scratch = GenScratch::default();
        let mut vox = |key: ColKey, h: &mut std::collections::hash_map::DefaultHasher| {
            let mut sum = std::collections::hash_map::DefaultHasher::new();
            let r = gen.gen_column_with(key, None, &mut scratch, |cy, v, _| {
                cy.hash(&mut sum);
                for &m in v.iter() {
                    mat_key(m).hash(&mut sum);
                }
            });
            (key.lod, key.x, key.z, r, sum.finish()).hash(h);
        };
        let span = (CHUNK << 2) as f32 * 0.25;
        let n = (size / span).ceil() as i32;
        for z in (0..n).step_by(2) {
            for x in (0..n).step_by(2) {
                vox(ColKey { lod: 2, x, z }, &mut h);
            }
        }
        for a in anchors {
            vox(ColKey { lod: 0, x: a[0].div_euclid(CHUNK), z: a[2].div_euclid(CHUNK) }, &mut h);
        }
        let line = format!("{name} {:016x} placed={nplaced} trees={ntrees} warnings={}\n", h.finish(), warnings.len());
        print!("{line}  ({:.1} s)\n", t.elapsed().as_secs_f32());
        lines.push_str(&line);
        warn.push_str(&format!("== {name}\n"));
        for w in warnings {
            warn.push_str(&w);
            warn.push('\n');
        }
    }
    std::fs::write(&out, lines).unwrap();
    std::fs::write(format!("{out}.warnings"), warn).unwrap();
}
