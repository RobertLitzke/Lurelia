//! Leaf blocks: foliage meshed as 0.5 m cells instead of voxel by voxel (see
//! the module notes of mesh/mod.rs, "Leaf blocks").

use super::*;

/// Leaf blocks are on unless VOXEL_LEAF_BLOCKS=0.
pub(super) fn leaf_blocks_on() -> bool {
    !lur_base::knob::VOXEL_LEAF_BLOCKS.off()
}

/// Bark buried in leaves is left out unless VOXEL_DEEP_LEAF_CULL=0.
pub(super) fn deep_leaf_cull_on() -> bool {
    !lur_base::knob::VOXEL_DEEP_LEAF_CULL.off()
}

/// The leaf voxels of `l` with something solid two voxels out along every
/// axis (out of the array counts as open). Bark is meshed as if the leaves
/// weren't there (mod.rs, "Leaf blocks"), so every limb and trunk inside a
/// crown made faces nobody could see: in Kitehold's maple wood about a fifth of all
/// trunk and limb quads (2026-12-19). A bark face against one of these voxels
/// is at least a whole leaf cell inside the crown's surface and is dropped.
/// Two voxels, not one, because a cell needs only five of its eight voxels to
/// count as leaves, so one voxel in can still be at the surface; where a
/// limb leaves the crown its bark is in the open and keeps its faces.
pub(super) fn deep_leaves(l: &[Mat; PAD3]) -> Vec<bool> {
    let k = Kinds::new();
    let mut out = vec![false; PAD3];
    let dims = [PAD as isize, PADY as isize, PAD as isize];
    for y in 0..PADY as isize {
        for z in 0..PAD as isize {
            for x in 0..PAD as isize {
                let p = [x, y, z];
                let i = (x * STRIDE[0] + y * STRIDE[1] + z * STRIDE[2]) as usize;
                if !k.is(l[i], K_LEAF) {
                    continue;
                }
                let mut ok = true;
                'axes: for a in 0..3 {
                    for s in [-2isize, -1, 1, 2] {
                        let c = p[a] + s;
                        if c < 0 || c >= dims[a] || l[(i as isize + s * STRIDE[a]) as usize] == AIR {
                            ok = false;
                            break 'axes;
                        }
                    }
                }
                out[i] = ok;
            }
        }
    }
    out
}

/// Foliage drawn as leaf blocks: rounded leaves, not faceted rock or stems.
pub(super) fn block_leaf(m: Mat) -> bool {
    m != AIR && rounds(m) && crate::world::matlib::has(m, crate::world::matlib::flag::FOLIAGE) && !crate::world::matlib::facets(m) && !tubes(m)
}

/// Whether padded voxel (x, y, z) of `v`, meshed with slopes on (`smooth`),
/// lies in a leaf block: inside a crown's drawn surface, where a leaf sprite
/// would never be seen.
pub fn in_leaf_block(v: &[Mat; PAD3], smooth: bool, x: isize, y: isize, z: isize) -> bool {
    if !smooth || !leaf_blocks_on() || x < 0 || y < 0 || z < 0 || x as usize >= PAD || y as usize >= PADY || z as usize >= PAD {
        return false;
    }
    let (bx, by, bz) = (x & !1, y & !1, z & !1);
    let mut n = 0;
    for i in 0..8 {
        n += block_leaf(v[idx(bx + (i & 1), by + (i >> 1 & 1), bz + (i >> 2 & 1))]) as u8;
    }
    n >= BLOCK_MIN
}

/// Leaf block cells across and up the padded array.
pub(super) const BX: usize = PAD / 2;
pub(super) const BY: usize = PADY / 2;
const _: () = assert!(M % 2 == 0 && MY % 2 == 0, "leaf block cells must line up with chunks");

/// A cell with at least this many leaf voxels of its eight is leaves. Over
/// half, so the block surface sits a little inside the crown's voxels and the
/// leaf sprites on their faces make the silhouette; at 3 the surface bulged
/// past the sprites as a pale low-poly shell. (Bark is its own surface, so a
/// smaller crown opens no holes where the limbs go in.)
pub(super) const BLOCK_MIN: u8 = 5;

#[inline]
pub(super) fn bidx(x: usize, y: usize, z: usize) -> usize {
    (y * BX + z) * BX + x
}

/// Mesh the leaves of `v` as 0.5 m blocks (see the module notes) into `out`.
/// Every input is a count over cells this chunk and its neighbour both hold
/// in their padding, so corners on a chunk's side come out the same in both.
pub(super) fn leaf_blocks(v: &[Mat; PAD3], out: &mut Mesh) {
    const N: usize = BX * BY * BX;
    let mut count = [0u8; N];
    let mut mat = [AIR; N];
    // Something in the cell nobody draws: air, a sprite marker (meshed as
    // air), or leaf voxels too few to make a block. A leaf face toward such a
    // cell must be drawn. Hiding it beside leaves that fell short of a block
    // opened holes through a crown wherever another tree's leaves of a
    // non-foliage material shared its cells (a conifer beside an autumn
    // maple, 2026-11-17): neither surface was drawn there.
    let mut air = [false; N];
    // Something solid that isn't tree (ground, a wall): corners there stay square.
    let mut hard = [false; N];
    let k = Kinds::new();
    for y in 0..PADY {
        for z in 0..PAD {
            for x in 0..PAD {
                let m = v[idx(x as isize, y as isize, z as isize)];
                let b = bidx(x / 2, y / 2, z / 2);
                if m == AIR || k.is(m, K_MARKER) {
                    air[b] = true;
                } else if k.is(m, K_LEAF) {
                    count[b] += 1;
                    if mat[b] == AIR {
                        mat[b] = m;
                    }
                } else if !k.is(m, K_ROUNDS) {
                    hard[b] = true;
                }
            }
        }
    }
    let leaf = |b: usize| count[b] >= BLOCK_MIN;
    // Offset of the cell grid's lattice point l (its cells l-1 and l along
    // each axis) in quarter voxels: surface nets, each crossing edge giving
    // the point where the count passes the threshold, kept to the edge's
    // middle half; cell centres are 4 quarters from the lattice point.
    let corner = |l: [usize; 3]| -> [i32; 3] {
        let cell = |i: usize, j: usize, k: usize| bidx(l[0] - 1 + i, l[1] - 1 + j, l[2] - 1 + k);
        let mut any_hard = false;
        for i in 0..8 {
            any_hard |= hard[cell(i & 1, i >> 1 & 1, i >> 2 & 1)];
        }
        if any_hard {
            return [0; 3];
        }
        let cross = |a: usize, b: usize| -> f32 {
            let (ca, cb) = (count[a] as f32, count[b] as f32);
            let t = (BLOCK_MIN as f32 - 0.5 - ca) / (cb - ca);
            (-4.0 + 8.0 * t).clamp(-2.0, 2.0)
        };
        let (mut sum, mut n) = ([0f32; 3], 0.0);
        for a in 0..2 {
            for b in 0..2 {
                let (ha, hb) = (8.0 * a as f32 - 4.0, 8.0 * b as f32 - 4.0);
                if leaf(cell(0, a, b)) != leaf(cell(1, a, b)) {
                    sum[0] += cross(cell(0, a, b), cell(1, a, b));
                    sum[1] += ha;
                    sum[2] += hb;
                    n += 1.0;
                }
                if leaf(cell(a, 0, b)) != leaf(cell(a, 1, b)) {
                    sum[0] += ha;
                    sum[1] += cross(cell(a, 0, b), cell(a, 1, b));
                    sum[2] += hb;
                    n += 1.0;
                }
                if leaf(cell(a, b, 0)) != leaf(cell(a, b, 1)) {
                    sum[0] += ha;
                    sum[1] += hb;
                    sum[2] += cross(cell(a, b, 0), cell(a, b, 1));
                    n += 1.0;
                }
            }
        }
        if n == 0.0 {
            return [0; 3];
        }
        sum.map(|s| ((s / n).round() as i32).clamp(-7, 7))
    };
    // The cell's outward normal from the counts one cell either way.
    let normal = |c: [usize; 3]| -> Option<[f32; 3]> {
        let mut g = [0f32; 3];
        for a in 0..3 {
            let (b, d) = ((a + 1) % 3, (a + 2) % 3);
            let mut s = 0i32;
            for j in 0..3 {
                for k in 0..3 {
                    let mut hi = c;
                    let mut lo = c;
                    hi[a] += 1;
                    lo[a] -= 1;
                    hi[b] = c[b] + j - 1;
                    lo[b] = c[b] + j - 1;
                    hi[d] = c[d] + k - 1;
                    lo[d] = c[d] + k - 1;
                    s += count[bidx(hi[0], hi[1], hi[2])] as i32 - count[bidx(lo[0], lo[1], lo[2])] as i32;
                }
            }
            g[a] = -(s as f32);
        }
        unit3(g)
    };
    let (m0, my0) = (M / 2, MY / 2);
    for cy in my0..my0 + 16 {
        for cz in m0..m0 + 16 {
            for cx in m0..m0 + 16 {
                let b = bidx(cx, cy, cz);
                if !leaf(b) {
                    continue;
                }
                let c = [cx, cy, cz];
                let mut lit = None;
                for (d, &(na, sign, ua, va)) in DIRS.iter().enumerate() {
                    let mut o = c;
                    o[na] = (c[na] as isize + sign as isize) as usize;
                    let nb = bidx(o[0], o[1], o[2]);
                    // Beside more leaves, or a cell the voxel mesher draws all
                    // of (no air, and no stray leaves of its own): hidden.
                    if leaf(nb) || !(air[nb] || count[nb] > 0) {
                        continue;
                    }
                    let mut pos = [0u32; 3];
                    for a in 0..3 {
                        let off = if a == 1 { MY } else { M };
                        pos[a] = (2 * c[a] - off) as u32;
                    }
                    if sign > 0 {
                        pos[na] += 1;
                    }
                    let mut offs = [[0i32; 3]; 4];
                    for (k, ok) in offs.iter_mut().enumerate() {
                        let mut l = c;
                        if sign > 0 {
                            l[na] += 1;
                        }
                        l[ua] += (k == 1 || k == 2) as usize;
                        l[va] += (k >= 2) as usize;
                        *ok = corner(l);
                    }
                    let (w2, w3) = pack_round(&offs);
                    let n = *lit.get_or_insert_with(|| normal(c));
                    let w0 = quad::word0(pos, 1, 1, d, true) | 1 << quad::BLOCK_BIT | n.map_or(0, quad::normal_bits);
                    let l = out.palette.index(mat[b]);
                    out.quads.push([w0, l | 0xff << 8, w2, w3]);
                }
            }
        }
    }
}
