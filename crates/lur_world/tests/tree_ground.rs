//! Trees standing on air: for each tree, plant and bamboo culm in a world,
//! generate its column at full detail and look for ground under its foot.
//! Not run by default:
//!
//! LUR_WORLD=jadewater cargo test -p lur_world --release --test tree_ground -- --ignored --nocapture
//!
//! prints a count of grounded and floating plants by plant name and the
//! worst floaters with their gap in metres.

use lur_world::world::gen::{pidx, ColKey, GenScratch, Generator, TreeKind, CHUNK, M, MY, NO_PLANT, VPM};
use lur_world::world::material::AIR;
use lur_world::worldload;
use std::collections::{BTreeMap, HashMap};

#[test]
#[ignore]
fn tree_ground() {
    let name = std::env::var("LUR_WORLD").unwrap_or_else(|_| "jadewater".into());
    worldload::select(&name);
    let world = worldload::build(&name, false).expect("world loads");
    let names: Vec<String> = world.lib.plants.iter().map(|p| p.name.clone()).collect();
    // Trees by full-detail column, skipping vines and crusts, which hang.
    let mut by_col: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    for (i, t) in world.trees.iter().enumerate() {
        if matches!(t.kind, TreeKind::Vine | TreeKind::Crust | TreeKind::Bracket) {
            continue;
        }
        let (vx, vz) = ((t.pos.x * VPM).floor() as i32, (t.pos.z * VPM).floor() as i32);
        by_col.entry((vx.div_euclid(CHUNK), vz.div_euclid(CHUNK))).or_default().push(i);
    }
    let trees = world.trees.clone();
    let gen = Generator::with_world(std::sync::Arc::new(world));
    let mut scratch = GenScratch::default();
    let mut tally: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut worst: Vec<(f32, String, f32, f32, f32)> = Vec::new();
    let n = by_col.len();
    for (k, (&(cx, cz), list)) in by_col.iter().enumerate() {
        if k % 2000 == 0 {
            eprintln!("column {k} of {n}");
        }
        // Each chunk of the column, by chunk y.
        let mut chunks: HashMap<i32, Vec<u16>> = HashMap::new();
        let (_, _) = gen.gen_column_with(ColKey { lod: 0, x: cx, z: cz }, None, &mut scratch, |cy, v, _| {
            chunks.insert(cy, v.to_vec());
        });
        let solid = |x: i32, y: i32, z: i32, skip: u16| -> Option<bool> {
            let (lx, lz) = (x - cx * CHUNK, z - cz * CHUNK);
            let (cy, ly) = (y.div_euclid(CHUNK), y.rem_euclid(CHUNK));
            // A chunk not emitted is all rock (below) or all air (above).
            let v = chunks.get(&cy)?;
            let m = v[pidx(lx as usize + M, ly as usize + MY, lz as usize + M)];
            Some(m != AIR && m != skip)
        };
        for &i in list {
            let t = &trees[i];
            let (vx, vz) = ((t.pos.x * VPM).floor() as i32, (t.pos.z * VPM).floor() as i32);
            let y0 = (t.pos.y * VPM).floor() as i32;
            // Ground: anything other than the tree's own bark within 0.75 m
            // under its foot, on the trunk's axis or a voxel to a side.
            let mut gap = None;
            'down: for dy in 0..40 {
                for (dx, dz) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                    match solid(vx + dx, y0 - dy, vz + dz, t.bark) {
                        Some(true) => {
                            gap = Some(dy as f32 / VPM);
                            break 'down;
                        }
                        None if (y0 - dy).div_euclid(CHUNK) < 0 => {
                            gap = Some(dy as f32 / VPM);
                            break 'down;
                        }
                        _ => {}
                    }
                }
            }
            let g = gap.unwrap_or(10.0);
            let pname = if t.plant == NO_PLANT { format!("{:?}", t.kind) } else { names.get(t.plant as usize).cloned().unwrap_or_default() };
            let e = tally.entry(pname.clone()).or_default();
            if g > 0.75 {
                e.1 += 1;
                worst.push((g, pname, t.pos.x, t.pos.y, t.pos.z));
            } else {
                e.0 += 1;
            }
        }
    }
    println!("plant: grounded / floating (gap over 0.75 m)");
    for (k, (a, b)) in &tally {
        if *b > 0 {
            println!("  {k}: {a} / {b}");
        }
    }
    worst.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    let total: usize = tally.values().map(|v| v.1).sum();
    let all: usize = tally.values().map(|v| v.0 + v.1).sum();
    println!("{total} of {all} float");
    for w in worst.iter().take(40) {
        println!("  gap {:5.2} m  {}  at {:.1},{:.1},{:.1}", w.0, w.1, w.2, w.3, w.4);
    }
}
