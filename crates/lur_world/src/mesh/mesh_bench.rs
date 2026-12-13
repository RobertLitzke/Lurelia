//! Timings of the mesher, run by hand.

use super::*;
use crate::world::gen::{ColKey, Generator};
use crate::world::spec::WorldSpec;
/// Meshing time with and without slopes, single-threaded:
/// `cargo test --release mesh_bench -- --ignored --nocapture`.
#[test]
#[ignore]
fn bench() {
    let g = Generator::new(WorldSpec::default());
    let mut chunks = Vec::new();
    for x in (0..64).step_by(8) {
        for z in (0..64).step_by(8) {
            chunks.extend(g.gen_column(ColKey { lod: 0, x, z }, None).chunks.into_iter().map(|c| c.1));
        }
    }
    let mut m = Mesh::default();
    for smooth in [false, true, false, true] {
        let mut best = f64::MAX;
        for _ in 0..5 {
            let t = std::time::Instant::now();
            for v in &chunks {
                mesh_chunk(v, smooth, &mut m);
            }
            best = best.min(t.elapsed().as_secs_f64() * 1e3 / chunks.len() as f64);
        }
        println!("smooth {smooth}: {best:.3} ms/chunk over {} chunks", chunks.len());
    }
}

/// Meshing a real world's columns with their leaning stems, one thread,
/// and a hash of every quad, so a faster lean.rs can be checked to draw
/// the same stems:
/// `WORLD=saurischia AT=330,600 cargo test --release lean_world -- --ignored --nocapture`.
#[test]
#[ignore]
fn lean_world() {
    use crate::world::gen::GenScratch;
    let name = lur_base::knob::WORLD.get().unwrap_or("saurischia").to_string();
    let at: Vec<f32> = lur_base::knob::AT.get().unwrap_or("330,600").split(',').filter_map(|s| s.parse().ok()).collect();
    let _lock = crate::world::matlib::table_lock();
    crate::worldload::select(&name);
    let world = crate::worldload::build(&name, false).expect("world loads");
    let g = Generator::with_world(std::sync::Arc::new(world));
    let (cx, cz) = ((at[0] * 4.0 / 32.0).floor() as i32, (at[1] * 4.0 / 32.0).floor() as i32);
    let mut scratch = GenScratch::default();
    let mut chunks = Vec::new();
    for dz in -3..=3 {
        for dx in -3..=3 {
            let key = ColKey { lod: 0, x: cx + dx, z: cz + dz };
            let trees = g.tube_trees(key);
            g.gen_column_with(key, None, &mut scratch, |cy, padded, colh| {
                let (threads, own) = g.chunk_threads(&trees, key, cy);
                chunks.push((Box::new(*padded), colh.to_vec(), threads, own));
            });
        }
    }
    let mut m = Mesh::default();
    let (mut best, mut lean, mut hash, mut quads) = (f64::MAX, 0u64, 0u64, 0usize);
    for _ in 0..3 {
        MESH_NANOS[0].store(0, std::sync::atomic::Ordering::Relaxed);
        let t = std::time::Instant::now();
        (hash, quads) = (0xcbf2_9ce4_8422_2325, 0);
        for (v, colh, threads, own) in &chunks {
            mesh(v, &MeshOpts { colh: Some(colh), leaf_blocks: true, threads, own, ..Default::default() }, &mut m);
            quads += m.quads.len();
            for q in &m.quads {
                for &w in q {
                    hash = (hash ^ w as u64).wrapping_mul(0x100_0000_01b3);
                }
            }
        }
        let ms = t.elapsed().as_secs_f64() * 1e3;
        if ms < best {
            best = ms;
            lean = MESH_NANOS[0].load(std::sync::atomic::Ordering::Relaxed);
        }
    }
    let cols = 49.0;
    println!(
        "{name} at {at:?}: meshing {:.2} ms a column, lean {:.2} ms; {quads} quads, hash {hash:016x}",
        best / cols,
        lean as f64 / 1e6 / cols
    );
}
