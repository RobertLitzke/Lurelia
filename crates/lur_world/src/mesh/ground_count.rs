//! How many of the far ground's quads could go, measured without changing
//! anything drawn (notes/DETAIL_AND_SPEED_IDEAS.md, idea 2). Ground tops are
//! the +Y faces of smoothing ground materials; nearly all of them carry
//! true-height corner offsets, so the mesher leaves each one 1x1.
//!
//! Two counts, per level of detail, over 7x7 columns round a spot:
//!
//! - Merged in today's quad format: rectangles of ground tops on one voxel
//!   layer whose corners all lie on one plane, with the same word1 (material
//!   and corner shading) and the same blend and border bits. "exact" needs
//!   every corner on the plane, even shading and no blend or crisp border,
//!   so the merged quad draws exactly as its cells did; "loose" ignores the shading and blend bits and
//!   allows a quarter voxel off it. Cracks against unmerged neighbours are not
//!   counted, so this is an upper bound for merging alone.
//! - A heightfield: the topmost ground top of each cell gives a grid of
//!   corner heights, simplified as a quadtree whose leaves stay within a
//!   tolerance of the bilinear surface over their corners. A cell with no
//!   ground top is a hole the voxels keep. Leaves are counted in "any
//!   material" (a splat map would colour them) and "one material" (a leaf
//!   may not span two). Stitching a restricted quadtree would add a little.
//!
//! `WORLD=kitehold AT=560,1300 cargo test --release -p lur_world ground_count -- --ignored --nocapture`

use super::*;
use crate::world::gen::{ColKey, GenScratch, Generator};
use crate::world::material::smooths;

const N: usize = 32;

/// One ground top: its voxel layer, corner heights in quarter voxels
/// (absolute, corner order as in the quad), and what keeps it apart from its
/// neighbours.
#[derive(Clone, Copy)]
struct Top {
    y: i32,
    h: [i32; 4],
    strict: (u32, u32, u32),
    mat: u32,
    /// Even corner shading and no blend or crisp border: merged, it draws
    /// exactly as its cells did.
    plain: bool,
}

/// Corners of a +Y quad: 0 (u0,v0), 1 (u1,v0), 2 (u1,v1), 3 (u0,v1), with u
/// along z and v along x (mesh.rs DIRS; dir_u/dir_v in common.wgsl).
fn tops_of(m: &Mesh, cy: i32) -> Vec<(usize, usize, Top, bool)> {
    let mut out = Vec::new();
    for q in &m.quads {
        if quad::dir(q) != 2 || quad::rounded(q) {
            continue;
        }
        let idx = (q[1] & 0xff) as usize;
        let mat = m.palette.ids.get(idx).copied().unwrap_or(0);
        if !smooths(mat) {
            continue;
        }
        let p = quad::pos(q);
        let (w, h) = quad::size(q);
        let off = quad::slope_bits(q);
        let y = cy * 32 + p[1] as i32;
        let top = (y + 1) * 4;
        let o = |k: u32| (((off >> (4 * k)) & 15) as i32) << 28 >> 28;
        let merged = w > 1 || h > 1;
        for j in 0..h {
            for i in 0..w {
                // A merged quad is flat: its cells take no offsets.
                let hh = if merged { [top; 4] } else { [top + o(0), top + o(1), top + o(2), top + o(3)] };
                let (z, x) = ((p[2] + i) as usize, (p[0] + j) as usize);
                let ao = q[1] >> 8 & 0xff;
                let plain = ao == (ao & 3) * 0x55 && q[2] >> 16 == 0 && q[3] == 0;
                out.push((x, z, Top { y, h: hh, strict: (q[1] & 0xffff, q[2] >> 16, q[3]), mat: idx as u32, plain }, merged));
            }
        }
    }
    out
}

/// Height (quarters) at grid corner (cx, cz) of the cell grid, from cell
/// (x, z)'s own corners.
fn corner_of(t: &Top, dx: usize, dz: usize) -> i32 {
    // u = z, v = x.
    match (dz, dx) {
        (0, 0) => t.h[0],
        (1, 0) => t.h[1],
        (1, 1) => t.h[2],
        _ => t.h[3],
    }
}

/// Greedy merge of one layer's 1x1 tops into planar rectangles. Returns the
/// number of quads.
fn merge_layer(cells: &[Option<Top>], loose: bool) -> usize {
    let tol = if loose { 1.0 + 1e-4 } else { 1e-4 };
    let key = |t: &Top| if loose { (t.mat, 0, 0) } else { t.strict };
    let mut used = vec![false; N * N];
    let mut quads = 0;
    // Planar: every corner of every cell in the rectangle on the plane
    // through the rectangle's three corners, within tol.
    let planar = |x0: usize, z0: usize, w: usize, h: usize| -> bool {
        let at = |x: usize, z: usize| -> i32 {
            // Corner (x, z) of the grid as seen from a cell of the rectangle.
            let cx = x.min(x0 + h - 1);
            let cz = z.min(z0 + w - 1);
            corner_of(cells[cx * N + cz].as_ref().unwrap(), x - cx, z - cz)
        };
        let h00 = at(x0, z0) as f32;
        let a = (at(x0, z0 + w) as f32 - h00) / w as f32;
        let b = (at(x0 + h, z0) as f32 - h00) / h as f32;
        for x in x0..x0 + h {
            for z in z0..z0 + w {
                let t = cells[x * N + z].as_ref().unwrap();
                for (dx, dz) in [(0, 0), (0, 1), (1, 1), (1, 0)] {
                    let p = h00 + a * (z + dz - z0) as f32 + b * (x + dx - x0) as f32;
                    if (corner_of(t, dx, dz) as f32 - p).abs() > tol {
                        return false;
                    }
                }
            }
        }
        true
    };
    for x0 in 0..N {
        for z0 in 0..N {
            let Some(t0) = cells[x0 * N + z0] else { continue };
            if used[x0 * N + z0] {
                continue;
            }
            if !loose && !t0.plain {
                used[x0 * N + z0] = true;
                quads += 1;
                continue;
            }
            let k = key(&t0);
            let same = |x: usize, z: usize| !used[x * N + z] && cells[x * N + z].as_ref().is_some_and(|t| key(t) == k && (loose || t.plain));
            let mut w = 1;
            while z0 + w < N && same(x0, z0 + w) && planar(x0, z0, w + 1, 1) {
                w += 1;
            }
            let mut h = 1;
            while x0 + h < N && (z0..z0 + w).all(|z| same(x0 + h, z)) && planar(x0, z0, w, h + 1) {
                h += 1;
            }
            for x in x0..x0 + h {
                for z in z0..z0 + w {
                    used[x * N + z] = true;
                }
            }
            quads += 1;
        }
    }
    quads
}

/// Quadtree leaves over a column's ground: `ground[x][z]` the topmost ground
/// top of each cell. `tol` in quarter voxels; `one_mat` keeps a leaf to one
/// material.
fn quadtree(ground: &[Option<Top>], x0: usize, z0: usize, s: usize, tol: f32, one_mat: bool) -> usize {
    let cells = || (x0..x0 + s).flat_map(move |x| (z0..z0 + s).map(move |z| (x, z)));
    let present = cells().filter(|&(x, z)| ground[x * N + z].is_some()).count();
    if present == 0 {
        return 0;
    }
    if s == 1 {
        return 1;
    }
    if present == s * s {
        let c = |x: usize, z: usize| -> f32 {
            let cx = x.min(x0 + s - 1);
            let cz = z.min(z0 + s - 1);
            corner_of(ground[cx * N + cz].as_ref().unwrap(), x - cx, z - cz) as f32
        };
        let (h00, h01, h10, h11) = (c(x0, z0), c(x0, z0 + s), c(x0 + s, z0), c(x0 + s, z0 + s));
        let m0 = ground[x0 * N + z0].unwrap().mat;
        let mut fits = true;
        'cells: for (x, z) in cells() {
            let t = ground[x * N + z].as_ref().unwrap();
            if one_mat && t.mat != m0 {
                fits = false;
                break;
            }
            for (dx, dz) in [(0, 0), (0, 1), (1, 1), (1, 0)] {
                let (fx, fz) = ((x + dx - x0) as f32 / s as f32, (z + dz - z0) as f32 / s as f32);
                let p = h00 * (1.0 - fx) * (1.0 - fz) + h01 * (1.0 - fx) * fz + h10 * fx * (1.0 - fz) + h11 * fx * fz;
                if (corner_of(t, dx, dz) as f32 - p).abs() > tol + 1e-4 {
                    fits = false;
                    break 'cells;
                }
            }
        }
        if fits {
            return 1;
        }
    }
    let h = s / 2;
    quadtree(ground, x0, z0, h, tol, one_mat) + quadtree(ground, x0 + h, z0, h, tol, one_mat) + quadtree(ground, x0, z0 + h, h, tol, one_mat) + quadtree(ground, x0 + h, z0 + h, h, tol, one_mat)
}

/// Heightfield rectangles over one chunk's tops (`grid[x * N + z]`, None
/// where a column has no top or more than one), crossing voxel layers. A
/// rectangle holds only plain cells of one material and shading whose
/// shared corners agree (the surface is closed inside it); every lattice
/// point on its edges lies exactly on the edge line, so whatever is beside
/// it meets it without a crack; inside, every point is within `tol`
/// quarters of its two triangles (split 0-2, as the shader splits sloped
/// quads). Returns the quads for the chunk's tops.
fn edge_rects(grid: &[Option<Top>], tol: i32) -> usize {
    let mut used = vec![false; N * N];
    let ok = |used: &[bool], x0: usize, z0: usize, hx: usize, wz: usize| -> bool {
        let t0 = grid[x0 * N + z0].unwrap();
        let mut lat = vec![None::<i32>; (hx + 1) * (wz + 1)];
        for x in x0..x0 + hx {
            for z in z0..z0 + wz {
                let Some(t) = grid[x * N + z] else { return false };
                if used[x * N + z] || !t.plain || t.strict.0 != t0.strict.0 {
                    return false;
                }
                for (dx, dz) in [(0, 0), (0, 1), (1, 1), (1, 0)] {
                    let l = &mut lat[(x - x0 + dx) * (wz + 1) + (z - z0 + dz)];
                    let h = corner_of(&t, dx, dz);
                    match *l {
                        None => *l = Some(h),
                        Some(o) if o != h => return false,
                        _ => {}
                    }
                }
            }
        }
        let at = |x: usize, z: usize| lat[x * (wz + 1) + z].unwrap();
        let (h, w) = (hx as i32, wz as i32);
        let (c0, c1, c2, c3) = (at(0, 0), at(0, wz), at(hx, wz), at(hx, 0));
        let (lo, hi) = (c0.min(c1).min(c2).min(c3), c0.max(c1).max(c2).max(c3));
        if hi - lo > 120 {
            return false;
        }
        for x in 0..=hx {
            for z in 0..=wz {
                let l = at(x, z);
                let (xi, zi) = (x as i32, z as i32);
                let edge = if x == 0 {
                    Some((l - c0) * w == (c1 - c0) * zi)
                } else if x == hx {
                    Some((l - c3) * w == (c2 - c3) * zi)
                } else if z == 0 {
                    Some((l - c0) * h == (c3 - c0) * xi)
                } else if z == wz {
                    Some((l - c1) * h == (c2 - c1) * xi)
                } else {
                    None
                };
                match edge {
                    Some(true) => {}
                    Some(false) => return false,
                    None => {
                        let (fu, fv) = (zi as f32 / w as f32, xi as f32 / h as f32);
                        let p = if fu >= fv {
                            c0 as f32 + (c1 - c0) as f32 * fu + (c2 - c1) as f32 * fv
                        } else {
                            c0 as f32 + (c2 - c3) as f32 * fu + (c3 - c0) as f32 * fv
                        };
                        if (l as f32 - p).abs() > tol as f32 + 1e-4 {
                            return false;
                        }
                    }
                }
            }
        }
        true
    };
    let mut quads = 0;
    for x0 in 0..N {
        for z0 in 0..N {
            let Some(t) = grid[x0 * N + z0] else { continue };
            if used[x0 * N + z0] {
                continue;
            }
            let (mut hx, mut wz) = (1, 1);
            if t.plain {
                while z0 + wz < N && ok(&used, x0, z0, 1, wz + 1) {
                    wz += 1;
                }
                while x0 + hx < N && ok(&used, x0, z0, hx + 1, wz) {
                    hx += 1;
                }
            }
            for x in x0..x0 + hx {
                for z in z0..z0 + wz {
                    used[x * N + z] = true;
                }
            }
            quads += 1;
        }
    }
    quads
}

#[derive(Default)]
struct Counts {
    edges: [usize; 2],
    all: usize,
    tops: usize,
    tops_sloped: usize,
    flat: usize,
    sides: usize,
    exact: usize,
    loose: usize,
    hf_any: [usize; 3],
    hf_mat: usize,
    holes: usize,
}

#[test]
#[ignore]
fn ground_count() {
    let name = std::env::var("WORLD").unwrap_or_else(|_| "kitehold".into());
    let at: Vec<f32> = std::env::var("AT").unwrap_or_else(|_| "560,1300".into()).split(',').filter_map(|s| s.parse().ok()).collect();
    let _lock = crate::world::matlib::table_lock();
    crate::worldload::select(&name);
    let world = crate::worldload::build(&name, false).expect("world loads");
    let g = Generator::with_world(std::sync::Arc::new(world));
    let mut scratch = GenScratch::default();
    let mut m = Mesh::default();
    println!("{name} at {at:?}, 7x7 columns a level");
    println!("lod voxel |   quads    tops   sides | merged exact   loose | heightfield 0q      1q      2q 1q 1-mat | edges 0q   1q | holes");
    for lod in 1u8..=4 {
        let span = 8.0 * (1u32 << lod) as f32;
        let (cx, cz) = ((at[0] / span).floor() as i32, (at[1] / span).floor() as i32);
        let mut c = Counts::default();
        crate::mesh::set_mesh_lod(lod);
        for dz in -3..=3 {
            for dx in -3..=3 {
                let key = ColKey { lod, x: cx + dx, z: cz + dz };
                let mut ground: Vec<Option<Top>> = vec![None; N * N];
                let mut layers: crate::util::FxHashMap<i32, Vec<Option<Top>>> = Default::default();
                g.gen_column_with(key, None, &mut scratch, |cy, padded, colh| {
                    mesh_chunk_t(padded, true, Some(colh), lod <= 1, &[], &[], &mut m);
                    c.all += m.quads.len();
                    // One chunk's tops for the heightfield rectangles; a
                    // column with two tops keeps them as they are.
                    let mut grid: Vec<Option<Top>> = vec![None; N * N];
                    let mut twice = vec![false; N * N];
                    let tops = tops_of(&m, cy);
                    for &(x, z, t, _) in &tops {
                        if grid[x * N + z].is_some() {
                            twice[x * N + z] = true;
                        }
                        grid[x * N + z] = Some(t);
                    }
                    let kept = twice.iter().filter(|&&t| t).count() * 2;
                    for (i, g) in grid.iter_mut().enumerate() {
                        if twice[i] {
                            *g = None;
                        }
                    }
                    for (i, tol) in [0, 1].into_iter().enumerate() {
                        c.edges[i] += edge_rects(&grid, tol) + kept;
                    }
                    for (x, z, t, merged) in tops {
                        c.tops += 1;
                        if merged {
                            // Already merged flat: counted once per quad below.
                        } else {
                            c.tops_sloped += 1;
                            layers.entry(t.y).or_insert_with(|| vec![None; N * N])[x * N + z] = Some(t);
                        }
                        let slot = &mut ground[x * N + z];
                        if slot.is_none_or(|s| s.y < t.y) {
                            *slot = Some(t);
                        }
                    }
                    // Flat merged tops stay one quad each.
                    let flat_quads = m.quads.iter().filter(|q| quad::dir(q) == 2 && !quad::rounded(q) && {
                        let (w, h) = quad::size(q);
                        (w > 1 || h > 1) && smooths(m.palette.ids.get((q[1] & 0xff) as usize).copied().unwrap_or(0))
                    }).count();
                    c.flat += flat_quads;
                    c.exact += flat_quads;
                    c.loose += flat_quads;
                    // Ground sides (risers and cliff faces): a heightfield
                    // draws them as its steep cells.
                    c.sides += m.quads.iter().filter(|q| {
                        let d = quad::dir(q);
                        d != 2 && d != 3 && !quad::rounded(q) && smooths(m.palette.ids.get((q[1] & 0xff) as usize).copied().unwrap_or(0))
                    }).count();
                });
                for cells in layers.values() {
                    c.exact += merge_layer(cells, false);
                    c.loose += merge_layer(cells, true);
                }
                for (i, tol) in [0.0, 1.0, 2.0].into_iter().enumerate() {
                    c.hf_any[i] += quadtree(&ground, 0, 0, N, tol, false);
                }
                c.hf_mat += quadtree(&ground, 0, 0, N, 1.0, true);
                c.holes += ground.iter().filter(|t| t.is_none()).count();
            }
        }
        println!(
            "{lod:>3} {:>4.2}m | {:>7} {:>7} ({:>7}) | {:>7} {:>7} | {:>7} {:>7} {:>7} {:>7} | {:>7} {:>7} | {:>5.1}%",
            0.25 * (1u32 << lod) as f32,
            c.all,
            c.tops_sloped + c.flat,
            c.sides,
            c.exact,
            c.loose,
            c.hf_any[0],
            c.hf_any[1],
            c.hf_any[2],
            c.hf_mat,
            c.edges[0],
            c.edges[1],
            100.0 * c.holes as f32 / (49 * N * N) as f32
        );
    }
}
