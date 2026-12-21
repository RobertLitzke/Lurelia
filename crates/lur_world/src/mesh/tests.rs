//! Tests of the mesher.

use super::*;
use crate::world::gen::pidx;
use crate::world::material::{GRASS, LEAVES, PLANKS, SAND};

fn empty() -> Box<[Mat; PAD3]> {
    vec![0 as Mat; PAD3].into_boxed_slice().try_into().unwrap()
}

/// `bevel_steps`: the edges and corners of a box, and the foot of a wall,
/// stay square; the lips of a one-voxel staircase are bevelled.
#[test]
fn clean_corners_of_boxes_stay_square() {
    let clean = |v: &[Mat; PAD3], x, y, z| clean_axes(v, x, y, z) == [true; 3];
    let mut v = empty();
    let fill = |v: &mut [Mat; PAD3], x: std::ops::Range<isize>, y: std::ops::Range<isize>, z: std::ops::Range<isize>| {
        for yy in y.clone() {
            for zz in z.clone() {
                for xx in x.clone() {
                    v[idx(xx, yy, zz)] = PLANKS;
                }
            }
        }
    };
    // Floor up to y = 10, a 4x4x4 box on it at x, z 6..10, and a wall
    // at x 20..24 running the whole width.
    fill(&mut v, 0..PAD as isize, 0..10, 0..PAD as isize);
    fill(&mut v, 6..10, 10..14, 6..10);
    fill(&mut v, 20..24, 10..20, 0..PAD as isize);
    assert!(clean(&v, 10, 14, 10), "top corner of the box");
    assert!(clean(&v, 10, 12, 10), "vertical edge of the box");
    assert!(clean(&v, 8, 14, 6), "top edge of the box");
    assert!(clean(&v, 6, 10, 8), "foot of the box");
    assert!(clean(&v, 20, 10, 16), "foot of the wall");
    assert!(clean(&v, 14, 10, 16), "middle of the floor");
    // A staircase down in +z at x 12..16: step k is solid up to 14 - k
    // over z 12 + k.
    let mut s = empty();
    fill(&mut s, 0..PAD as isize, 0..10, 0..PAD as isize);
    for k in 0..4 {
        fill(&mut s, 12..16, 10..14 - k, 12 + k..13 + k);
    }
    assert!(!clean(&s, 14, 14, 13), "lip of the top step");
    assert!(!clean(&s, 14, 13, 13), "inside corner of a step");
    assert!(!clean(&s, 14, 13, 14), "lip of the next step");
    // An upright pillar whose outline steps one voxel at a time in plan:
    // its corners move across, never up or down.
    let mut p = empty();
    for (x, z) in [(6, 6), (7, 6), (6, 7)] {
        fill(&mut p, x..x + 1, 10..20, z..z + 1);
    }
    assert_eq!(clean_axes(&p, 7, 15, 7), [false, true, false], "stepped outline of a pillar");
}

/// Padded index of chunk voxel (x, y, z); the margins can be reached with
/// negative or >31 coordinates.
fn c(x: i32, y: i32, z: i32) -> usize {
    pidx((x + M as i32) as usize, (y + MY as i32) as usize, (z + M as i32) as usize)
}

/// Quads facing direction d (by their own direction, not their group).
fn of_dir(m: &Mesh, d: u32) -> Vec<Quad> {
    m.quads_by_id().into_iter().filter(|q| quad::dir(q) as u32 == d).collect()
}

fn top_quads(m: &Mesh) -> Vec<Quad> {
    of_dir(m, 2)
}

fn offsets(q: Quad) -> [i32; 4] {
    [0, 1, 2, 3].map(|k| (((q[2] >> (4 * k)) & 15) << 28) as i32 >> 28)
}

fn sloped(q: Quad) -> bool {
    q[2] & 0xffff != 0
}

/// Ground whose height in voxels is `h(x)` for chunk column x, the same along z.
fn ground(h: impl Fn(i32) -> i32) -> Box<[Mat; PAD3]> {
    let mut v = empty();
    for z in -(M as i32)..32 + M as i32 {
        for x in -(M as i32)..32 + M as i32 {
            for y in -(MY as i32)..h(x).min(32 + MY as i32) {
                v[c(x, y, z)] = GRASS;
            }
        }
    }
    v
}

/// Height in quarter voxels of the +Y surface at corner lattice x (any z).
fn profile(m: &Mesh) -> std::collections::BTreeMap<u32, i32> {
    let mut out = std::collections::BTreeMap::new();
    for q in top_quads(m) {
        let [x, y, _] = quad::pos(&q);
        let y = y as i32;
        let o = offsets(q);
        // +Y: u = z, v = x, so corners 0 and 1 sit at x, corners 2 and 3
        // at x + h. A merged quad (plane_merge_at) lies in one plane.
        let (_, h) = quad::size(&q);
        for j in 0..=h {
            out.insert(x + j, (y + 1) * 4 + o[0] + (o[3] - o[0]) * j as i32 / h as i32);
        }
    }
    out
}

/// A slab is drawn half a voxel high: its top comes down two quarters,
/// the top edge of each side with it, and the bottom stays put. A full
/// voxel beside it keeps the side face the slab only half covers, and
/// one on top of it keeps its underside.
#[test]
fn a_slab_is_drawn_half_height() {
    // Any slab does, so this is the fixture's (fixture.rs).
    let (lib, _table) = crate::fixture::installed();
    let slab = lib.material("fix_pad").expect("the fixture has a slab material");
    assert!(crate::world::matlib::slab(slab));
    let mut v = empty();
    v[c(5, 5, 5)] = slab;
    let mut m = Mesh::default();
    mesh_chunk(&v, false, &mut m);
    assert_eq!(m.quads.len(), 6);
    for q in &m.quads {
        let d = quad::dir(q);
        let low = quad_corners(q).iter().map(|c| c[1]).fold(f32::MAX, f32::min);
        let high = quad_corners(q).iter().map(|c| c[1]).fold(f32::MIN, f32::max);
        let want = match d {
            2 => (5.5, 5.5),
            3 => (5.0, 5.0),
            _ => (5.0, 5.5),
        };
        assert_eq!((low, high), want, "face {d} spans {low} to {high}");
    }
    // A full voxel to the east and one on top.
    v[c(6, 5, 5)] = 1;
    v[c(5, 6, 5)] = 1;
    mesh_chunk(&v, false, &mut m);
    let has = |at: [u32; 3], d: usize| m.quads.iter().any(|q| quad::dir(q) == d && quad::pos(q) == at);
    assert!(has([6, 5, 5], 1), "the full voxel's west face is hidden by half a voxel of slab");
    assert!(has([5, 6, 5], 3), "the voxel on the slab lost its underside");
    assert!(!has([5, 5, 5], 0), "the slab's east face shows against a full voxel");
    assert!(!has([5, 5, 5], 2), "the slab's top shows under a full voxel");
    // Two slabs side by side hide each other.
    v[c(6, 5, 5)] = slab;
    v[c(5, 6, 5)] = 0;
    mesh_chunk(&v, false, &mut m);
    assert!(!m.quads.iter().any(|q| quad::pos(q) == [5, 5, 5] && quad::dir(q) == 0));
}

#[test]
fn single_voxel_has_six_faces() {
    let mut v = empty();
    v[c(5, 5, 5)] = 1;
    let mut m = Mesh::default();
    mesh_chunk(&v, false, &mut m);
    assert_eq!(m.quads.len(), 6);
    assert_eq!(m.dir_counts, [1; 6]);
}

#[test]
fn flat_floor_merges_into_one_quad_per_side() {
    let mut v = empty();
    for z in 0..32 {
        for x in 0..32 {
            v[c(x, 3, z)] = 1;
        }
    }
    let mut m = Mesh::default();
    mesh_chunk(&v, false, &mut m);
    // Top and bottom each one quad; the slab's rim touches the padding (air),
    // so each of the four sides is one 32x1 strip.
    assert_eq!((of_dir(&m, 2).len() as u32), 1);
    assert_eq!((of_dir(&m, 3).len() as u32), 1);
    assert_eq!(m.quads.len(), 6);
}

#[test]
fn padding_hides_faces_against_neighbours() {
    let v = ground(|_| 4);
    let mut m = Mesh::default();
    mesh_chunk(&v, false, &mut m);
    assert_eq!(m.quads.len(), 1, "only the top should show");
    mesh_chunk(&v, true, &mut m);
    assert_eq!(m.quads.len(), 1, "flat ground stays one quad");
}

#[test]
fn gentle_staircase_becomes_an_even_slope() {
    // One voxel up every four columns.
    let v = ground(|x| 4 + x.div_euclid(4));
    let mut m = Mesh::default();
    mesh_chunk(&v, false, &mut m);
    assert!((of_dir(&m, 1).len() as u32) > 0, "blocky: risers");
    mesh_chunk(&v, true, &mut m);
    assert_eq!((of_dir(&m, 1).len() as u32), 0, "smooth: every riser closes up");
    let p = profile(&m);
    for x in 2..30 {
        assert_eq!(p[&(x + 1)] - p[&x], 1, "a quarter voxel per column at x = {x}: {p:?}");
    }
}

/// The gentle staircase's tops lie in one plane per voxel layer, so each
/// layer merges into a few quads instead of one a column (plane_merge_at),
/// and the profile above is still exact.
#[test]
fn sloped_ground_in_one_plane_merges() {
    let v = ground(|x| 4 + x.div_euclid(4));
    let mut m = Mesh::default();
    mesh_chunk(&v, true, &mut m);
    let tops = top_quads(&m).len();
    assert!(tops > 0 && tops < 64, "{tops} top quads for 1024 columns");
}

#[test]
fn steep_staircase_becomes_an_even_slope() {
    // One voxel up every column.
    let v = ground(|x| 4 + x);
    let mut m = Mesh::default();
    mesh_chunk(&v, true, &mut m);
    assert_eq!((of_dir(&m, 1).len() as u32), 0);
    let p = profile(&m);
    for x in 3..28 {
        assert_eq!(p[&(x + 1)] - p[&x], 4, "x = {x}: {p:?}");
    }
}

#[test]
fn two_voxels_a_column_becomes_an_even_slope() {
    let v = ground(|x| 4 + 2 * x);
    let mut m = Mesh::default();
    mesh_chunk(&v, true, &mut m);
    assert_eq!((of_dir(&m, 1).len() as u32), 0, "{:?}", m.dir_counts);
    let p = profile(&m);
    for x in 3..12 {
        assert_eq!(p[&(x + 1)] - p[&x], 8, "x = {x}: {p:?}");
    }
}

#[test]
fn diagonal_staircase_closes_up() {
    let mut v = empty();
    for z in -(M as i32)..32 + M as i32 {
        for x in -(M as i32)..32 + M as i32 {
            for y in -(MY as i32)..(4 + x + z).min(32 + MY as i32) {
                v[c(x, y, z)] = GRASS;
            }
        }
    }
    let mut m = Mesh::default();
    mesh_chunk(&v, true, &mut m);
    assert_eq!(((of_dir(&m, 1).len() as u32), (of_dir(&m, 5).len() as u32)), (0, 0), "{:?}", m.dir_counts);
}

/// A kerb a voxel wide between a road and sand, at an angle to the grid:
/// its cells draw the edge straight (`crisp_edge`), none whole.
#[test]
fn a_slanting_kerb_is_drawn_straight() {
    let _lock = crate::world::matlib::table_lock();
    let (_lib, _) = crate::worldload::library_for(&crate::worldload::WorldFiles::read("bonebight_bay"));
    let id = |n: &str| crate::world::matlib::id_of(n).unwrap_or_else(|| panic!("no {n}"));
    let (road, kerb, sand) = (id("bight_grit"), id("bight_kerb"), id("dune_sand"));
    assert!(crate::world::matlib::crisp(kerb) && crate::world::matlib::crisp(road));
    let mut v = ground(|_| 4);
    let (nx, nz) = (-(20f32.to_radians()).sin(), (20f32.to_radians()).cos());
    for z in -(M as i32)..32 + M as i32 {
        for x in -(M as i32)..32 + M as i32 {
            let d = (x as f32 + 0.5 - 16.0) * nx + (z as f32 + 0.5 - 16.0) * nz;
            v[c(x, 3, z)] = if d < 0.0 { road } else if d < 1.0 { kerb } else { sand };
        }
    }
    let mut m = Mesh::default();
    mesh_chunk(&v, true, &mut m);
    let (mut whole, mut straight) = (0, 0);
    for q in top_quads(&m) {
        let [x, _, z] = quad::pos(&q);
        if !(4..28).contains(&x) || !(4..28).contains(&z) || q[1] & 255 != kerb as u32 {
            continue;
        }
        if q[3] & 255 == 0 {
            whole += 1;
            eprintln!("whole kerb cell at {x},{z}: {:08x} {:08x}", q[2], q[3]);
        } else {
            straight += 1;
        }
    }
    assert!(straight > 10 && whole == 0, "{straight} drawn straight, {whole} whole");
    // A line of road a voxel wide across the sand keeps its whole voxels.
    let mut v = ground(|_| 4);
    for z in -(M as i32)..32 + M as i32 {
        for x in -(M as i32)..32 + M as i32 {
            v[c(x, 3, z)] = if x == 16 { road } else { sand };
        }
    }
    mesh_chunk(&v, true, &mut m);
    let line: Vec<Quad> = top_quads(&m).into_iter().filter(|q| q[1] & 255 == road as u32).collect();
    assert!(!line.is_empty() && line.iter().all(|q| q[3] & 255 == 0), "the line is cut");
}

#[test]
fn grass_and_sand_blend_across_their_border() {
    let mut v = ground(|_| 4);
    for z in -(M as i32)..32 + M as i32 {
        for x in 16..32 + M as i32 {
            v[c(x, 3, z)] = SAND;
        }
    }
    let mut m = Mesh::default();
    mesh_chunk(&v, false, &mut m);
    assert!(m.quads.iter().all(|q| q[2] == 0), "blocky: no blends");
    mesh_chunk(&v, true, &mut m);
    for q in top_quads(&m) {
        let [x, _, z] = quad::pos(&q);
        if z != 10 || (x != 15 && x != 16) {
            continue;
        }
        let (own, other, w) = (q[1] & 255, q[2] >> 16 & 255, q[2] >> 24);
        // Corners k = 0, 1 sit at x, corners 2, 3 at x + 1; the border is at x = 16.
        if x == 15 {
            assert_eq!((own, other), (GRASS as u32, SAND as u32));
            assert_eq!(w, 2 << 4 | 2 << 6, "half sand at the border corners, none behind");
        } else {
            assert_eq!((own, other), (SAND as u32, GRASS as u32));
            assert_eq!(w, 2 | 2 << 2);
        }
    }
}

#[test]
fn feet_stand_on_the_drawn_slope() {
    // The gentle staircase: the drawn ground rises a quarter voxel per column.
    let v = ground(|x| 4 + x.div_euclid(4));
    let at = |x: isize, y: isize, z: isize| v[idx(x, y, z)];
    let base = ground_height(at, (10 + M) as f32, (10 + M) as f32, (4 + 2 + MY) as f32).unwrap();
    for i in 1..12 {
        let x = 10.0 + i as f32 * 0.5;
        let h = ground_height(at, x + M as f32, (10 + M) as f32, base + i as f32 * 0.125).unwrap();
        assert!((h - base - i as f32 * 0.125).abs() < 1e-4, "x = {x}: {h} vs {base}");
    }
}

#[test]
fn two_voxel_risers_close_up() {
    // Two voxels up every four columns.
    let v = ground(|x| 4 + 2 * x.div_euclid(4));
    let mut m = Mesh::default();
    mesh_chunk(&v, true, &mut m);
    assert_eq!((of_dir(&m, 1).len() as u32), 0, "{:?}", m.dir_counts);
}

/// Corners in sixteenths of a voxel, chunk units, in winding order.
fn corners(q: Quad) -> [[i32; 3]; 4] {
    let p = quad::pos(&q).map(|c| c as i32);
    let d = quad::dir(&q);
    let (w, h) = quad::size(&q);
    let (w, h) = (w as i32, h as i32);
    let rounded = quad::rounded(&q);
    let o = offsets(q);
    let packed = quad::round_bits(&q);
    let sx = |v: u64, n: u32| ((v << (64 - n)) as i64 >> (64 - n)) as i32;
    let (na, sign, ua, va) = DIRS[d];
    [0, 1, 2, 3].map(|k| {
        let mut c = p;
        if sign > 0 {
            c[na] += 1;
        }
        c[ua] += if k == 1 || k == 2 { w } else { 0 };
        c[va] += if k >= 2 { h } else { 0 };
        if rounded {
            let b = packed >> (16 * k);
            let s = quad::round_scale(&q) as i32;
            [c[0] * 16 + sx(b & 31, 5) * s, c[1] * 16 + sx(b >> 5 & 63, 6) * s, c[2] * 16 + sx(b >> 11 & 31, 5) * s]
        } else {
            [c[0] * 16, c[1] * 16 + 4 * o[k], c[2] * 16]
        }
    })
}

/// Edges of the surface that nothing closes, away from the chunk's sides.
/// Non-vertical edges must meet a reversed twin exactly; along each vertical
/// lattice line the upward and downward edges must cover the same heights.
fn open_edges(m: &Mesh) -> Vec<String> {
    use std::collections::HashMap;
    let mut flat: HashMap<([i32; 3], [i32; 3]), i32> = HashMap::new();
    let mut lines: HashMap<(i32, i32), Vec<(i32, i32)>> = HashMap::new();
    for &q in &m.quads {
        let c = corners(q);
        for k in 0..4 {
            let (a, b) = (c[k], c[(k + 1) % 4]);
            if a == b {
                continue;
            }
            // Keep away from the chunk's sides, where the surface carries on
            // in the neighbour; vertical edges are clipped rather than
            // dropped, since the two sides of one may be split differently.
            let (lo, hi) = (24, 232);
            let across = |p: [i32; 3]| (12..252).contains(&p[0]) && (12..252).contains(&p[2]);
            if !across(a) || !across(b) {
                continue;
            }
            if a[0] == b[0] && a[2] == b[2] {
                let (ya, yb) = (a[1].clamp(lo, hi), b[1].clamp(lo, hi));
                if ya != yb {
                    lines.entry((a[0], a[2])).or_default().push((ya, yb));
                }
            } else if (lo..=hi).contains(&a[1]) && (lo..=hi).contains(&b[1]) {
                *flat.entry((a, b)).or_default() += 1;
                *flat.entry((b, a)).or_default() -= 1;
            }
        }
    }
    let mut out = Vec::new();
    for ((a, b), n) in &flat {
        if *n > 0 {
            out.push(format!("edge {a:?} -> {b:?} x{n}"));
        }
    }
    for ((x, z), segs) in &lines {
        let mut ev: Vec<(i32, i32)> = Vec::new();
        for &(a, b) in segs {
            let s = if b > a { 1 } else { -1 };
            ev.push((a.min(b), s));
            ev.push((a.max(b), -s));
        }
        ev.sort();
        let mut sum = 0;
        let mut i = 0;
        while i < ev.len() {
            let y = ev[i].0;
            while i < ev.len() && ev[i].0 == y {
                sum += ev[i].1;
                i += 1;
            }
            if sum != 0 && i < ev.len() {
                out.push(format!("line ({x}, {z}) at y {}..{} net {sum}", y, ev[i].0));
            }
        }
    }
    out.sort();
    out
}

/// Ground meshed with the generator's true column heights (even gentle
/// slopes) must stay closed too, and gentle ground must come out smoother:
/// fewer distinct corner steps along a slope than with the 4x4 mean.
#[test]
fn generated_ground_with_heights_is_closed() {
    use crate::world::gen::{ColKey, GenScratch, Generator};
    use crate::world::spec::WorldSpec;
    let g = Generator::new(WorldSpec::default());
    let mut m = Mesh::default();
    let mut bad = Vec::new();
    let mut checked = 0;
    let mut scratch = GenScratch::default();
    let mut keys: Vec<ColKey> = Vec::new();
    for x in [5, 12, 20, 30, 38, 46, 55] {
        for z in [12, 30, 50] {
            keys.push(ColKey { lod: 0, x, z });
        }
    }
    keys.push(ColKey { lod: 1, x: 10, z: 20 });
    keys.push(ColKey { lod: 2, x: 6, z: 9 });
    let mut exact = 0;
    for key in keys {
        let (x, z) = (key.x, key.z);
        g.gen_column_with(key, None, &mut scratch, |cy, v, colh| {
            mesh_core(v, None, &MeshOpts { merge: false, colh: Some(colh), ..Default::default() }, &mut m);
            checked += m.quads.len();
            for e in open_edges(&m) {
                bad.push(format!("chunk ({x}, {cy}, {z}): {e}"));
            }
            // The generator's heights agree with the full-detail lookup.
            if key.lod == 0 {
                for (pz, px) in [(5usize, 7usize), (20, 13), (30, 31)] {
                    let wx = x * 32 - M as i32 + px as i32;
                    let wz = z * 32 - M as i32 + pz as i32;
                    let want = g.ground_vox(wx, wz) - (cy * 32 - MY as i32) as f32;
                    assert!((colh[pz * PAD + px] - want).abs() < 1e-3, "height mismatch {} vs {want}", colh[pz * PAD + px]);
                    exact += 1;
                }
            }
        });
    }
    assert!(exact > 0);
    assert!(checked > 10000, "too little ground checked: {checked}");
    assert!(bad.is_empty(), "{} open edges, first: {:#?}", bad.len(), &bad[..bad.len().min(12)]);
}

/// A long gentle ramp (1 in 16) with its true heights: the ground height
/// along it rises steadily instead of in quarter-voxel jumps.
#[test]
fn gentle_ramp_with_heights_is_even() {
    let truth = |x: f32| 6.0 + x / 16.0;
    let v = ground(|x| truth(x as f32).round() as i32);
    let mut colh = vec![0f32; PAD * PAD];
    for z in 0..PAD {
        for x in 0..PAD {
            colh[z * PAD + x] = truth(x as f32 - M as f32) + MY as f32;
        }
    }
    let at = |x: isize, y: isize, z: isize| {
        if x < 0 || y < 0 || z < 0 || x >= PAD as isize || y >= PADY as isize || z >= PAD as isize {
            AIR
        } else {
            v[idx(x, y, z)]
        }
    };
    let ch = |x: isize, z: isize, _: isize| {
        if x < 0 || z < 0 || x >= PAD as isize || z >= PAD as isize {
            None
        } else {
            Some(colh[z as usize * PAD + x as usize])
        }
    };
    let zp = (PAD / 2) as f32;
    let mut prev: Option<f32> = None;
    let mut worst: f32 = 0.0;
    for k in 0..100 {
        let xp = (M + 3) as f32 + k as f32 * 0.25;
        let y = truth(xp - M as f32).round() + MY as f32;
        let h = ground_height_h(at, ch, xp, zp, y).unwrap();
        if let Some(p) = prev {
            assert!(h >= p - 1e-4, "ramp goes down at {xp}: {p} -> {h}");
            worst = worst.max(h - p);
        }
        prev = Some(h);
    }
    // 1 in 16 over a quarter voxel is 1/64 voxel a step.
    assert!(worst < 0.03, "steepest step along the ramp {worst} voxels");
}

#[test]
fn generated_ground_is_closed() {
    use crate::world::gen::{ColKey, Generator};
    use crate::world::spec::WorldSpec;
    let g = Generator::new(WorldSpec::default());
    let mut m = Mesh::default();
    let mut bad = Vec::new();
    let mut checked = 0;
    let mut keys: Vec<ColKey> = Vec::new();
    for x in [5, 12, 20, 30, 38, 46, 55] {
        for z in [12, 30, 50] {
            keys.push(ColKey { lod: 0, x, z });
        }
    }
    keys.push(ColKey { lod: 1, x: 10, z: 20 });
    keys.push(ColKey { lod: 2, x: 6, z: 9 });
    for key in keys {
        let (x, z) = (key.x, key.z);
        let col = g.gen_column(key, None);
        for (cy, v) in &col.chunks {
            mesh_core(v, None, &MeshOpts { merge: false, ..Default::default() }, &mut m);
            checked += m.quads.len();
            for e in open_edges(&m) {
                bad.push(format!("chunk ({x}, {cy}, {z}): {e}"));
            }
        }
    }
    assert!(checked > 10000, "too little ground checked: {checked}");
    assert!(bad.is_empty(), "{} open edges, first: {:#?}", bad.len(), &bad[..bad.len().min(12)]);
}

/// A ball of leaves in the air meshes as leaf blocks into a closed
/// surface with about a quarter of the quads.
#[test]
fn leaf_blocks_close_and_cost_less() {
    let mut v = [AIR; PAD3];
    let centre = [17.3f32, 19.6, 15.8];
    for y in 0..PADY {
        for z in 0..PAD {
            for x in 0..PAD {
                let d = [x as f32 + 0.5 - centre[0], y as f32 + 0.5 - centre[1], z as f32 + 0.5 - centre[2]];
                if d[0] * d[0] + d[1] * d[1] * 1.6 + d[2] * d[2] < 64.0 {
                    v[idx(x as isize, y as isize, z as isize)] = LEAVES;
                }
            }
        }
    }
    let mut fine = Mesh::default();
    mesh_chunk_h(&v, true, None, false, &mut fine);
    let mut blocks = Mesh::default();
    mesh_chunk_h(&v, true, None, true, &mut blocks);
    assert!(blocks.quads.iter().all(quad::block), "only leaf blocks expected");
    assert!(blocks.quads.iter().all(|q| q[0] >> quad::NORMAL_BIT & 1 == 1), "every leaf block face lit smooth");
    assert!(blocks.quads.len() * 3 < fine.quads.len(), "{} blocks vs {} fine", blocks.quads.len(), fine.quads.len());
    let open = open_edges(&blocks);
    assert!(open.is_empty(), "{} open edges, first: {:?}", open.len(), &open[..open.len().min(6)]);
}

/// Two trees' crowns sharing cells: where a leaf cell meets cells that
/// hold some of its leaves and some other rounded voxels (an autumn
/// maple's non-foliage leaves, bark), the leaf surface stays closed. It
/// used to be hidden toward any cell with no air, which left the needles
/// in those cells drawn by nobody: a hole through the crown.
#[test]
fn a_crown_stays_closed_where_another_plant_shares_its_cells() {
    let mut v = [AIR; PAD3];
    let centre = [17.3f32, 19.6, 15.8];
    for y in 0..PADY {
        for z in 0..PAD {
            for x in 0..PAD {
                let d = [x as f32 + 0.5 - centre[0], y as f32 + 0.5 - centre[1], z as f32 + 0.5 - centre[2]];
                if d[0] * d[0] + d[1] * d[1] * 1.6 + d[2] * d[2] < 64.0 {
                    // A slab of cells through the middle, half leaves and
                    // half bark: short of a leaf block, and no air.
                    let slab = (18..20).contains(&y);
                    v[idx(x as isize, y as isize, z as isize)] = if slab && x % 2 == 0 { crate::world::material::BARK } else { LEAVES };
                }
            }
        }
    }
    let mut m = Mesh::default();
    mesh_chunk_h(&v, true, None, true, &mut m);
    let blocks = Mesh {
        quads: m.quads.iter().copied().filter(quad::block).collect(),
        ..Default::default()
    };
    let open = open_edges(&blocks);
    assert!(open.is_empty(), "{} open leaf-block edges round the shared cells, first: {:?}", open.len(), &open[..open.len().min(6)]);
}

#[test]
fn plank_floor_pins_the_ground_beside_it() {
    // A one-voxel step at x = 16, with one plank voxel replacing the top of
    // the low ground right against the step.
    let mut v = ground(|x| if x < 16 { 4 } else { 5 });
    v[c(15, 3, 10)] = PLANKS;
    let mut m = Mesh::default();
    mesh_chunk(&v, true, &mut m);
    for q in top_quads(&m) {
        let [x, _, z] = quad::pos(&q);
        if q[1] & 255 == PLANKS as u32 {
            assert!(!sloped(q), "plank tops stay flat");
        }
        // Grass at (15, 9) shares the plank's corner (16, 10), which the step
        // would otherwise pull up; +Y corner 2 is (x + 1, z + 1).
        if (x, z) == (15, 9) {
            assert!(sloped(q), "the grass still slopes");
            assert_eq!(offsets(q)[2], 0, "but not at the plank's corner");
        }
    }
}

/// FNV-1a over everything the mesher wrote: the quads in their final
/// order, the group counts and tails, and the palette. `ids` leaves the
/// palette's ids out for chunks of library materials, whose ids move
/// when the library grows.
fn mesh_hash(m: &Mesh, ids: bool) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    let mut put = |w: u64| hash = (hash ^ w).wrapping_mul(0x100_0000_01b3);
    put(m.quads.len() as u64);
    for q in &m.quads {
        for &w in q {
            put(w as u64);
        }
    }
    for &c in &m.dir_counts {
        put(c as u64);
    }
    for t in m.tails.iter().chain(&m.rtails) {
        for &c in t {
            put(c as u64);
        }
    }
    put(m.sprites.len() as u64);
    put(m.palette.identity as u64);
    put(m.palette.ids.len() as u64);
    put(m.palette.over as u64);
    if ids {
        for &i in &m.palette.ids {
            put(i as u64);
        }
    }
    hash
}

/// Several meshes' hashes folded into one, in order.
fn fold(hashes: impl IntoIterator<Item = u64>) -> u64 {
    hashes.into_iter().fold(0xcbf2_9ce4_8422_2325u64, |a, h| (a ^ h).wrapping_mul(0x100_0000_01b3))
}

/// A chunk of the built-in materials with most of what the mesher does
/// to terrain in it: stepped ground of several materials, a plank box
/// and a brick wall on it, a tree and a pine crown that runs into the
/// padding. `colh` is a true height near each column's voxel height.
fn hash_terrain() -> (Box<[Mat; PAD3]>, Vec<f32>) {
    use crate::world::material::{BARK, BRICK, GRAVEL, PINE, STONE};
    let h = |x: i32, z: i32| 8 + x.div_euclid(3) + (z * z).div_euclid(40) % 3;
    let mut v = empty();
    let mut colh = vec![0f32; PAD * PAD];
    for z in -(M as i32)..32 + M as i32 {
        for x in -(M as i32)..32 + M as i32 {
            let top = h(x, z);
            for y in -(MY as i32)..top.min(32 + MY as i32) {
                v[c(x, y, z)] = if y < top - 3 {
                    STONE
                } else if z < 10 {
                    SAND
                } else if (14..17).contains(&z) {
                    GRAVEL
                } else {
                    GRASS
                };
            }
            let frac = (x * 7 + z * 3).rem_euclid(5) as f32 * 0.1 - 0.3;
            colh[(z + M as i32) as usize * PAD + (x + M as i32) as usize] = (top + MY as i32) as f32 + frac;
        }
    }
    for y in 0..4 {
        for z in 20..24 {
            for x in 4..8 {
                v[c(x, h(4, 20) + y, z)] = PLANKS;
            }
        }
        for x in 10..18 {
            v[c(x, h(x, 27) + y, 27)] = BRICK;
        }
    }
    let foot = h(22, 20);
    for y in 0..9 {
        v[c(22, foot + y, 20)] = BARK;
    }
    let ball = |v: &mut [Mat; PAD3], centre: [f32; 3], r2: f32, m: Mat| {
        for y in -(MY as i32)..32 + MY as i32 {
            for z in -(M as i32)..32 + M as i32 {
                for x in -(M as i32)..32 + M as i32 {
                    let d = [x as f32 + 0.5 - centre[0], y as f32 + 0.5 - centre[1], z as f32 + 0.5 - centre[2]];
                    if d[0] * d[0] + d[1] * d[1] * 1.4 + d[2] * d[2] < r2 && v[c(x, y, z)] == AIR {
                        v[c(x, y, z)] = m;
                    }
                }
            }
        }
    };
    ball(&mut v, [22.3, foot as f32 + 11.2, 20.1], 30.0, LEAVES);
    ball(&mut v, [31.6, 24.3, 5.2], 20.0, PINE);
    (v, colh)
}

/// The mesher's output, hashed, for chunks and models of the built-in
/// materials: generated ground at three levels of detail the way
/// stream.rs meshes it, a built chunk each way terrain is meshed, and a
/// model plain and bevelled. World caches and pixel comparisons depend
/// on these bits, so a change to the mesher that moves a hash has
/// changed what is drawn.
#[test]
fn mesh_hashes_stay_the_same() {
    use crate::world::gen::{ColKey, GenScratch, Generator};
    use crate::world::material::PALETTE_BASE;
    use crate::world::spec::WorldSpec;
    // No library materials, whatever table an earlier test left.
    let _table = crate::world::matlib::table_lock();
    crate::world::matlib::install(&crate::library::Library::default());
    let mut m = Mesh::default();
    let mut got = Vec::new();

    let g = Generator::new(WorldSpec::default());
    let mut scratch = GenScratch::default();
    for key in [ColKey { lod: 0, x: 20, z: 30 }, ColKey { lod: 0, x: 38, z: 12 }, ColKey { lod: 1, x: 10, z: 20 }, ColKey { lod: 2, x: 6, z: 9 }] {
        let trees = g.tube_trees(key);
        let mut hashes = Vec::new();
        let mut quads = 0;
        g.gen_column_with(key, None, &mut scratch, |cy, padded, colh| {
            let (threads, own) = g.chunk_threads(&trees, key, cy);
            mesh(padded, &MeshOpts { colh: Some(colh), leaf_blocks: key.lod <= 1, threads: &threads, own: &own, lod: key.lod, ..Default::default() }, &mut m);
            quads += m.quads.len();
            hashes.push(mesh_hash(&m, true));
        });
        assert!(quads > 300, "too little ground at {key:?}: {quads} quads");
        got.push(fold(hashes));
    }

    let (v, colh) = hash_terrain();
    mesh_chunk_h(&v, true, Some(&colh), true, &mut m);
    got.push(mesh_hash(&m, true));
    mesh_chunk_h(&v, true, None, false, &mut m);
    got.push(mesh_hash(&m, true));
    mesh_chunk(&v, false, &mut m);
    got.push(mesh_hash(&m, true));
    mesh_core(&v, None, &MeshOpts { merge: false, colh: Some(&colh), ..Default::default() }, &mut m);
    got.push(mesh_hash(&m, true));

    // A model as models.rs builds one: palette voxels, a stepped
    // pyramid, a box and a rod with its thread (`Grid::rod`).
    let mut model = empty();
    for k in 0..6 {
        for z in 8 + k..24 - k {
            for x in 8 + k..24 - k {
                model[c(x, 4 + k, z)] = PALETTE_BASE + 1;
            }
        }
    }
    for y in 2..7 {
        for z in 2..6 {
            for x in 2..6 {
                model[c(x, y, z)] = PALETTE_BASE + 2;
            }
        }
    }
    let (a, b) = (glam::Vec3::new(4.5, 12.5, 26.5), glam::Vec3::new(20.5, 24.5, 28.5));
    for y in 0..32 {
        for z in 0..32 {
            for x in 0..32 {
                let pt = glam::Vec3::new(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5);
                let t = (pt - a).dot(b - a) / (b - a).length_squared();
                if (0.0..=1.0).contains(&t) && (a + (b - a) * t - pt).length() <= 0.8 {
                    model[c(x, y, z)] = PALETTE_BASE + 3;
                }
            }
        }
    }
    let off = glam::Vec3::new(M as f32, MY as f32, M as f32);
    let threads = [Thread { a: a + off, b: b + off, r: 0.8, hull: 0.8, mat: PALETTE_BASE + 3, lone: false, owned: false }];
    mesh(&model, &MeshOpts::model(&threads), &mut m);
    got.push(mesh_hash(&m, true));
    mesh(&model, &MeshOpts::model(&[]), &mut m);
    got.push(mesh_hash(&m, true));
    let ids = [PALETTE_BASE as u8 + 1, PALETTE_BASE as u8 + 2];
    crate::world::matlib::with_model_bevel(&ids[..1], &ids[1..], || mesh(&model, &MeshOpts::model_bevel(&threads), &mut m));
    got.push(mesh_hash(&m, true));

    let want: [u64; 11] = [
        0xe5eea2a47a4c526d,
        0x66603bbcbe1079f6,
        0xf14e4990ca18f4d6,
        0x59930d70a3304389,
        0x36364410e5a64cf6,
        0xd9aa5dba825aec1f,
        0xaf2fbb641f47667b,
        0x270c1cd7b2f6d144,
        0x12b1f77e15aa2b28,
        0x125fc9fb1d52c397,
        0x0b0b1756f9fd01c0,
    ];
    assert_eq!(got, want, "mesh hashes moved: {got:#018x?}");
}

/// `mesh_hashes_stay_the_same` for what only library materials do: a
/// slab, a crisp border, and tube stems upright and leaning, with and
/// without a thread along the leaning one, and past the level of detail
/// that draws tubes.
#[test]
fn mesh_hashes_of_library_materials_stay_the_same() {
    // Only these three get ids, so the ids don't move when the library
    // grows.
    let _table = crate::world::matlib::table_lock();
    let (mut lib, _) = crate::library::Library::load(&crate::library::data_root());
    let names = ["pickup_pad_health", "palm_petiole", "canyon_hardpack"];
    lib.assign_ids(Some(names.iter().map(|n| n.to_string()).collect()));
    crate::world::matlib::install(&lib);
    let [slab, tube, kerb] = names.map(|n| lib.material(n).expect("a material of the library"));
    assert!(crate::world::matlib::slab(slab) && tubes(tube) && crate::world::matlib::crisp(kerb) && smooths(kerb));
    let mut v = ground(|x| if x < 20 { 6 } else { 7 });
    for z in -(M as i32)..32 + M as i32 {
        for x in 8..12 {
            v[c(x, 5, z)] = if z < 16 || x < 10 { kerb } else { SAND };
        }
        v[c(12, 5, z)] = SAND;
    }
    for z in 4..8 {
        for x in 14..18 {
            v[c(x, 6, z)] = slab;
        }
    }
    v[c(16, 7, 6)] = PLANKS;
    // An upright culm on the ground, and one leaning a voxel every
    // three, clear of it.
    for y in 7..20 {
        v[c(24, y, 10)] = tube;
    }
    for k in 0..12 {
        v[c(4 + k / 3, 9 + k, 24)] = tube;
    }
    let off = glam::Vec3::new(M as f32, MY as f32, M as f32);
    let threads = [Thread { a: glam::Vec3::new(4.5, 9.0, 24.5) + off, b: glam::Vec3::new(8.5, 21.0, 24.5) + off, r: 0.4, hull: 0.5, mat: 0, lone: false, owned: false }];
    let mut m = Mesh::default();
    let mut got = Vec::new();
    mesh_chunk_h(&v, true, None, true, &mut m);
    got.push(mesh_hash(&m, false));
    let stems = MeshOpts { leaf_blocks: true, threads: &threads, ..Default::default() };
    mesh(&v, &stems, &mut m);
    got.push(mesh_hash(&m, false));
    mesh_chunk(&v, false, &mut m);
    got.push(mesh_hash(&m, false));
    mesh(&v, &MeshOpts { lod: 1, ..stems }, &mut m);
    got.push(mesh_hash(&m, false));
    let want: [u64; 4] = [0xeaf5937452b2234d, 0xd786f0566ce8f146, 0x2214630bfbcc3a51, 0xd9a1427135026551];
    assert_eq!(got, want, "mesh hashes moved: {got:#018x?}");
}
