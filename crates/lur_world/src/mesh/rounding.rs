//! Rounding: tree and bevelled corners placed by surface nets, and the
//! smoothed normals of a crown (see the module notes of mesh/mod.rs, "Trees").

use super::*;

/// Per-chunk fields for rounding trees, built only for chunks that have them.
pub(super) struct TreeFields {
    /// Tree voxels among the 3x3x3 around each voxel (0 to 27).
    pub(super) dens: Vec<u8>,
    /// Ground anywhere in the 4x4x4 voxels around each lattice point.
    pub(super) ground: Vec<bool>,
}

impl TreeFields {
    pub(super) fn new(v: &[Mat; PAD3]) -> Self {
        let strides = [1usize, PAD * PAD, PAD];
        let dims = [PAD, PADY, PAD];
        let coord = |i: usize, a: usize| match a {
            0 => i % PAD,
            1 => i / (PAD * PAD),
            _ => (i / PAD) % PAD,
        };
        // Separable 3-wide box sums along x, y, z.
        let mut dens = pooled(|p| &mut p.dens, 0, 0u8);
        dens.extend(v.iter().map(|&m| rounds(m) as u8));
        let mut src = pooled(|p| &mut p.dens_tmp, PAD3, 0u8);
        for a in 0..3 {
            src.copy_from_slice(&dens);
            for (i, d) in dens.iter_mut().enumerate() {
                let c = coord(i, a);
                *d = if c >= 1 && c + 1 < dims[a] { src[i - strides[a]] + src[i] + src[i + strides[a]] } else { 0 };
            }
        }
        // Separable 4-wide ORs: lattice point c covers voxels c-2 ..= c+1.
        let mut ground = pooled(|p| &mut p.ground, 0, false);
        ground.extend(v.iter().map(|&m| smooths(m)));
        let mut gsrc = pooled(|p| &mut p.ground_tmp, PAD3, false);
        for a in 0..3 {
            gsrc.copy_from_slice(&ground);
            for (i, g) in ground.iter_mut().enumerate() {
                let c = coord(i, a);
                *g = c >= 2 && c + 1 < dims[a] && (0..4).any(|o| gsrc[i + o * strides[a] - 2 * strides[a]]);
            }
        }
        POOL.with(|p| {
            let mut p = p.borrow_mut();
            p.dens_tmp = src;
            p.ground_tmp = gsrc;
        });
        Self { dens, ground }
    }
}

/// Corner offset (x, y, z) in sixteenths of a voxel of the tree corner at padded
/// lattice point (x, y, z), or None when the eight voxels around it are not all
/// tree or air (or are all one of them), or ground lies within a voxel.
pub(super) fn round_corner(v: &[Mat; PAD3], f: &mut Option<TreeFields>, x: isize, y: isize, z: isize) -> Option<[i32; 3]> {
    let mut solid = [[[false; 2]; 2]; 2];
    let mut count = 0;
    let mut facet = true;
    // Bevelled where any of the eight is a built thing: where a faceted dome
    // sits on a bevelled ring, the ring's straight edge wins, not a zigzag.
    let mut steps = false;
    for (i, si) in solid.iter_mut().enumerate() {
        for (j, sj) in si.iter_mut().enumerate() {
            for (k, s) in sj.iter_mut().enumerate() {
                let m = v[idx(x - 1 + i as isize, y - 1 + j as isize, z - 1 + k as isize)];
                if m != AIR {
                    if !rounds(m) {
                        return None;
                    }
                    facet &= crate::world::matlib::facets(m);
                    steps |= crate::world::matlib::steps_only(m);
                    *s = true;
                    count += 1;
                }
            }
        }
    }
    if count == 0 || count == 8 {
        return None;
    }
    // Built things (`bevel_steps`) move a corner only along the axes where
    // the shape does not run straight on: none at the edge of a box, only
    // across at the foot of a stepped pillar, both ways at a stair's lip.
    let keep = if steps { clean_axes(v, x, y, z) } else { [false; 3] };
    if keep == [true; 3] {
        return Some([0; 3]);
    }
    let f = f.get_or_insert_with(|| TreeFields::new(v));
    // Ground in the 4x4x4 voxels around: stay square. The ground rules move a
    // corner by which face asks, which is only safe beside other vertical
    // moves; this keeps every corner next to a rounded one unmoved.
    // Built things skip it: ground among their own eight voxels already kept
    // the corner square (it doesn't round), and nearer than that no ground
    // face shares the corner. Without this a wall on a slab one voxel thick
    // kept its foot square and bevelled the row above, a row of teeth.
    if !steps && f.ground[idx(x, y, z)] {
        return None;
    }
    let dens = |i: usize, j: usize, k: usize| f.dens[idx(x - 1 + i as isize, y - 1 + j as isize, z - 1 + k as isize)] as i32;
    // Each crossing edge contributes the point where the blurred density
    // (tree share of 27) passes the half-way level, kept on the edge's middle
    // half so the vertex stays well inside its cell; the vertex is their mean.
    // Positions are in 64ths of a voxel from the lattice point.
    // Faceted rock takes each crossing at the edge's middle (plain surface
    // nets): a one-voxel step becomes one flat slanted face, not a rounded lump.
    let cross = |da: i32, db: i32| -> i32 {
        if facet {
            return 0;
        }
        let t = if da == db { 32 } else { ((27 - 2 * da) * 64 / (2 * (db - da))).clamp(16, 48) };
        t - 32
    };
    let (mut sum, mut n) = ([0i32; 3], 0i32);
    for a in 0..2 {
        for b in 0..2 {
            let (ha, hb) = (64 * a as i32 - 32, 64 * b as i32 - 32);
            if solid[0][a][b] != solid[1][a][b] {
                sum[0] += cross(dens(0, a, b), dens(1, a, b));
                sum[1] += ha;
                sum[2] += hb;
                n += 1;
            }
            if solid[a][0][b] != solid[a][1][b] {
                sum[0] += ha;
                sum[1] += cross(dens(a, 0, b), dens(a, 1, b));
                sum[2] += hb;
                n += 1;
            }
            if solid[a][b][0] != solid[a][b][1] {
                sum[0] += ha;
                sum[1] += hb;
                sum[2] += cross(dens(a, b, 0), dens(a, b, 1));
                n += 1;
            }
        }
    }
    // Mean in eighths (8 64ths each), rounded half up, then doubled into the
    // sixteenths the packing holds: tree corners keep the eighth-voxel grid
    // they have always rounded to.
    let mut o = sum.map(|s| 2 * (2 * s + 8 * n).div_euclid(16 * n).clamp(-4, 4));
    for a in 0..3 {
        if keep[a] {
            o[a] = 0;
        }
    }
    Some(o)
}

/// For each axis, whether the shape at lattice point (x, y, z) runs straight
/// on along it: the 2x2 slab of voxels one further out on either side matches
/// the slab next to the point. All three hold at the edge or corner of a box
/// two voxels or more across, a wall corner, the foot of a wall and the middle
/// of a flat face, so every face meeting there runs flat for two voxels; none
/// at the lip of a staircase of one-voxel steps; only the vertical one along
/// the stepped outline of an upright pillar.
pub(super) fn clean_axes(v: &[Mat; PAD3], x: isize, y: isize, z: isize) -> [bool; 3] {
    let solid = |p: [isize; 3]| {
        if p[0] < 0 || p[1] < 0 || p[2] < 0 || p[0] as usize >= PAD || p[1] as usize >= PADY || p[2] as usize >= PAD {
            return None;
        }
        Some(v[idx(p[0], p[1], p[2])] != AIR)
    };
    let c = [x, y, z];
    let mut out = [true; 3];
    for (a, keep) in out.iter_mut().enumerate() {
        let (b, d) = ((a + 1) % 3, (a + 2) % 3);
        for i in -1..=0isize {
            for j in -1..=0isize {
                let at = |k: isize| {
                    let mut p = c;
                    p[a] += k;
                    p[b] += i;
                    p[d] += j;
                    solid(p)
                };
                // Outside the padded array: count it as running on.
                let (o, n, n2, o2) = (at(-2), at(-1), at(0), at(1));
                if o.is_some() && o != n || o2.is_some() && o2 != n2 {
                    *keep = false;
                }
            }
        }
    }
    out
}

/// Pack four corner offsets (sixteenths, quarters for a leaf block) into
/// word2 and word3 of a rounded quad: x:5 y:6 z:5 each, corner k at bit 16k.
pub(crate) fn pack_round(c: &[[i32; 3]; 4]) -> (u32, u32) {
    let mut v = 0u64;
    for (k, o) in c.iter().enumerate() {
        let bits = (o[0] as u64 & 31) | (o[1] as u64 & 63) << 5 | (o[2] as u64 & 31) << 11;
        v |= bits << (16 * k);
    }
    ((v >> 32) as u32, v as u32)
}

/// The outward normal of the tree surface at voxel `i` (padded index), from
/// the slope of the blurred tree density two voxels either way over a 3x3
/// cross-section: smooth across a crown, so its faces light as one volume.
/// None where the density is flat.
pub(super) fn smoothed(dens: &[u8], i: isize) -> Option<[f32; 3]> {
    let at = |o: isize| -> i32 {
        let k = i + o;
        if k >= 0 && (k as usize) < dens.len() {
            dens[k as usize] as i32
        } else {
            0
        }
    };
    let mut g = [0f32; 3];
    for a in 0..3 {
        let (b, c) = (STRIDE[(a + 1) % 3], STRIDE[(a + 2) % 3]);
        let mut s = 0;
        for j in -1..=1isize {
            for k in -1..=1isize {
                let side = j * b + k * c;
                s += at(2 * STRIDE[a] + side) - at(-2 * STRIDE[a] + side);
            }
        }
        g[a] = -(s as f32);
    }
    unit3(g)
}

pub(super) fn unit3(g: [f32; 3]) -> Option<[f32; 3]> {
    let l = (g[0] * g[0] + g[1] * g[1] + g[2] * g[2]).sqrt();
    (l > 1.0).then(|| g.map(|x| x / l))
}
