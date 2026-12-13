//! Ground corners: where the corners of sloped ground sit, the blends and
//! crisp borders of ground tops, and the height of the drawn ground under a
//! point (see the module notes of mesh/mod.rs, "Slopes" and "Blends").

use super::*;

/// How many levels up or down a column's ground may be and still count toward
/// a corner. Four reaches a staircase of two voxels per column; the padding in
/// gen.rs (`MY`) is sized for it.
pub(super) const REACH: isize = 4;

/// Height of the ground surface of column (x, z) nearest level t, within
/// `REACH` (t first, then t+1, t-1, t+2, ...): a ground voxel with air above.
pub(super) fn ground_near(at: &impl Fn(isize, isize, isize) -> Mat, x: isize, z: isize, t: isize, reach: isize) -> Option<isize> {
    for r in 0..=reach {
        for s in [t + r, t - r] {
            if smooths(at(x, s - 1, z)) && at(x, s, z) == AIR {
                return Some(s);
            }
            if r == 0 {
                break;
            }
        }
    }
    None
}

/// Offset in quarter voxels (-4 to 4) of the ground corner at lattice point
/// (x, z) on the surface at height t. Each column of the 4x4 block around the
/// corner gives its ground surface nearest t; columns with none are left out.
/// A surface of another material at t right beside the corner (a plank floor,
/// say), or a block hanging with its underside at t, pins it.
pub(super) fn corner_offset(
    at: &impl Fn(isize, isize, isize) -> Mat,
    near: &impl Fn(isize, isize, isize, isize) -> Option<isize>,
    colh: &impl Fn(isize, isize, isize) -> Option<f32>,
    x: isize,
    z: isize,
    t: isize,
) -> i32 {
    corner_raw(at, near, colh, x, z, t).0
}

/// `corner_offset`, plus the exact offset in voxels where it came from the
/// columns' true heights. `colh(x, z, s)` is the true height of the surface
/// of column (x, z) whose top voxel row is s (the generated ground's, or a
/// deck's), in the same voxel units as t, when known. Where the four columns
/// round the corner are unedited ground (each voxel surface is its true height
/// rounded) and within a voxel of each other, the corner sits at their mean
/// true height: gentle slopes come out as even ramps instead of 0.25 m steps
/// eased over a metre. Clamped to a voxel of every one of the four surfaces, so
/// the corner's absolute height is the same from each of their levels and the
/// surface stays closed.
pub(super) fn corner_raw(
    at: &impl Fn(isize, isize, isize) -> Mat,
    near: &impl Fn(isize, isize, isize, isize) -> Option<isize>,
    colh: &impl Fn(isize, isize, isize) -> Option<f32>,
    x: isize,
    z: isize,
    t: isize,
) -> (i32, Option<f32>) {
    let (mut sum, mut n) = (0i32, 0i32);
    let (mut hsum, mut natural, mut smin, mut smax) = (0.0f32, 0, isize::MAX, isize::MIN);
    for cz in z - 2..z + 2 {
        for cx in x - 2..x + 2 {
            let inner = (cx == x - 1 || cx == x) && (cz == z - 1 || cz == z);
            let (b, h) = (at(cx, t - 1, cz), at(cx, t, cz));
            // Another material's surface at t, or the underside of anything
            // hanging at t (a canopy just over the ground), right beside the
            // corner: it must not move, or the two would part.
            let floor_of_other = h == AIR && b != AIR && !smooths(b);
            let ceiling = h != AIR && b == AIR;
            if inner && (floor_of_other || ceiling) {
                return (0, None);
            }
            // Further out, only ground counts, whatever else stands there: a
            // column that counted at one level and not the next could make the
            // corner of the higher ground come out lower than the lower one's.
            if let Some(s) = near(cx, cz, t, REACH) {
                sum += (s - t) as i32;
                n += 1;
                if inner {
                    if let Some(h) = colh(cx, cz, s) {
                        if (s as f32 - h).abs() <= 0.55 {
                            hsum += h;
                            natural += 1;
                            smin = smin.min(s);
                            smax = smax.max(s);
                        }
                    }
                }
            }
        }
    }
    if natural == 4 && smax - smin <= 1 {
        let a = (hsum * 0.25).clamp(smax as f32 - 1.0, smin as f32 + 1.0);
        let q = ((4.0 * a + 0.5).floor() as i32 - 4 * t as i32).clamp(-4, 4);
        return (q, Some(a - t as f32));
    }
    if n == 0 {
        return (0, None);
    }
    // Round half up, never half away from zero: the same corner seen from the
    // level above is this value plus whole voxels, and must round the same way.
    // At most one voxel either way: the unmoved middle edges of a taller riser
    // are a voxel apart, and a corner that passed one would fold the surface
    // over itself and open a hole.
    ((8 * sum + n).div_euclid(2 * n).clamp(-4, 4), None)
}

/// Ground corner heights, memoised per (corner, surface height).
pub(super) struct Corners<'a> {
    v: &'a [Mat; PAD3],
    memo: Vec<i8>,
    /// Rounded tree corners per lattice point: 0 unknown, 1 none, else packed.
    rmemo: Vec<u16>,
    pub(super) trees: Option<TreeFields>,
    /// Ground surface heights of each padded column, lowest first, so a
    /// corner's 16 columns are a few compares each instead of voxel scans.
    /// A column with more than `SURF` keeps `SURF + 1` as its count and is
    /// scanned instead.
    surf: Vec<[u8; SURF]>,
    surf_n: Vec<u8>,
    /// True ground height of each padded column in voxels (see `corner_raw`).
    colh: Option<&'a [f32]>,
}

pub(super) const UNKNOWN: i8 = i8::MIN;
pub(super) const SURF: usize = 6;

impl<'a> Corners<'a> {
    pub(super) fn new(v: &'a [Mat; PAD3], colh: Option<&'a [f32]>) -> Self {
        let mut surf = pooled(|p| &mut p.surf, PAD * PAD, [0u8; SURF]);
        let mut surf_n = pooled(|p| &mut p.surf_n, PAD * PAD, 0u8);
        for y in 1..PADY {
            let (below, here) = (&v[(y - 1) * PAD * PAD..y * PAD * PAD], &v[y * PAD * PAD..(y + 1) * PAD * PAD]);
            for c in 0..PAD * PAD {
                if here[c] == AIR && smooths(below[c]) {
                    let n = surf_n[c] as usize;
                    if n < SURF {
                        surf[c][n] = y as u8;
                    }
                    surf_n[c] = (n + 1).min(SURF + 1) as u8;
                }
            }
        }
        let memo = pooled(|p| &mut p.memo, PAD3, UNKNOWN);
        let rmemo = pooled(|p| &mut p.rmemo, PAD3, 0u16);
        Self {
            v,
            memo,
            rmemo,
            trees: None,
            surf,
            surf_n,
            colh,
        }
    }

    /// `ground_near` from the lists: the nearest surface within reach, the
    /// upper one on a tie.
    pub(super) fn near(&self, x: isize, z: isize, t: isize, reach: isize) -> Option<isize> {
        let c = (z * PAD as isize + x) as usize;
        let n = self.surf_n[c] as usize;
        if n > SURF {
            return ground_near(&|x, y, z| self.at(x, y, z), x, z, t, reach);
        }
        let mut best: Option<isize> = None;
        for &s in &self.surf[c][..n] {
            let s = s as isize;
            let d = (s - t).abs();
            if d <= reach && best.map_or(true, |b| d <= (b - t).abs()) {
                best = Some(s);
            }
        }
        best
    }

    #[inline]
    pub(super) fn at(&self, x: isize, y: isize, z: isize) -> Mat {
        self.v[idx(x, y, z)]
    }

    /// `round_corner`, memoised; the memo holds the three 4-bit fields plus 1.
    pub(super) fn round(&mut self, x: isize, y: isize, z: isize) -> Option<[i32; 3]> {
        let key = idx(x, y, z);
        let m = self.rmemo[key];
        if m == 0 {
            let r = round_corner(self.v, &mut self.trees, x, y, z);
            self.rmemo[key] = r.map_or(1, |o| 2 | ((o[0] + 8) as u16) << 2 | ((o[1] + 8) as u16) << 6 | ((o[2] + 8) as u16) << 10);
            return r;
        }
        if m == 1 {
            return None;
        }
        Some([(m >> 2 & 15) as i32 - 8, (m >> 6 & 15) as i32 - 8, (m >> 10 & 15) as i32 - 8])
    }

    pub(super) fn get(&mut self, x: isize, z: isize, t: isize) -> i32 {
        let key = idx(x, t, z);
        if self.memo[key] == UNKNOWN {
            let v = self.v;
            let ch = self.colh;
            self.memo[key] = corner_offset(&|x, y, z| v[idx(x, y, z)], &|x, z, t, r| self.near(x, z, t, r), &|x, z, _| padded_h(ch, x, z), x, z, t) as i8;
        }
        self.memo[key] as i32
    }

    /// Offset in quarter voxels of the corner at lattice point (x, z), height h,
    /// on a side face of column X looking into the air of column Y. The edge
    /// follows Y's ground if it lies on it, X's ground top if it lies on that,
    /// and between the two if it is the middle of a two-voxel riser.
    pub(super) fn edge(&mut self, x: isize, z: isize, h: isize, xc: (isize, isize), yc: (isize, isize)) -> i32 {
        let ya = |s: &Self, k: isize| s.at(yc.0, k, yc.1);
        let xa = |s: &Self, k: isize| s.at(xc.0, k, xc.1);
        let floor = if smooths(ya(self, h - 1)) {
            Some(h)
        } else if ya(self, h - 1) == AIR && smooths(ya(self, h - 2)) {
            Some(h - 1)
        } else {
            None
        };
        let top = if smooths(xa(self, h - 1)) && xa(self, h) == AIR {
            Some(h)
        } else if smooths(xa(self, h)) && xa(self, h + 1) == AIR {
            Some(h + 1)
        } else {
            None
        };
        // Where something overhangs the edge (a canopy just above the ground, a
        // ledge), the corner may only move away from it: a floating block's edge
        // can rise to meet the ground but not hang below the block, and ground
        // cannot push its edge up into a block sitting over the air beside it.
        let x_under = xa(self, h - 1) != AIR;
        let y_open = ya(self, h) == AIR;
        match (floor, top) {
            (Some(s), _) if s == h => {
                let o = self.get(x, z, h);
                if x_under {
                    o
                } else {
                    o.max(0)
                }
            }
            (_, Some(s)) if s == h => {
                let o = self.get(x, z, h);
                if y_open {
                    o
                } else {
                    o.min(0)
                }
            }
            (Some(lo), Some(hi)) if y_open => {
                let a = 4 * lo as i32 + self.get(x, z, lo);
                let b = 4 * hi as i32 + self.get(x, z, hi);
                let (num, den) = (a * (hi - h) as i32 + b * (h - lo) as i32, (hi - lo) as i32);
                (2 * num + den).div_euclid(2 * den) - 4 * h as i32
            }
            _ => 0,
        }
    }

    /// Blend for the ground top face of column (x, z) at height t, material m:
    /// the most common other ground material among the eight columns around it
    /// (surfaces within a level), and per corner how many of the four columns
    /// meeting there have it. Returns word2's upper half and word3 (0 but for
    /// a border with a crisp material, which `crisp_edge` draws).
    pub(super) fn blend(&self, x: isize, z: isize, t: isize, m: Mat, pal: &mut Palette) -> (u32, u32) {
        let mut mats = [AIR; 9];
        for dz in 0..3 {
            for dx in 0..3 {
                let (cx, cz) = (x + dx - 1, z + dz - 1);
                mats[(dz * 3 + dx) as usize] = self.near(cx, cz, t, 1).map_or(0, |s| self.at(cx, s - 1, cz));
            }
        }
        let mut best = (0, AIR);
        for &c in &mats {
            if c != 0 && c != m {
                let n = mats.iter().filter(|&&o| o == c).count();
                if n > best.0 || (n == best.0 && c < best.1) {
                    best = (n, c);
                }
            }
        }
        if best.0 == 0 {
            return (0, 0);
        }
        // Paving, roads and kerbs keep a sharp edge, drawn straight.
        let crisp = |o: Mat| crate::world::matlib::crisp(m) || crate::world::matlib::crisp(o);
        if mats.iter().any(|&c| c != 0 && c != m && crisp(c)) {
            return self.crisp_edge(x, z, t, m, pal);
        }
        // +Y corners: k = 0 (x, z), 1 (x, z+1), 2 (x+1, z+1), 3 (x+1, z); the
        // four columns at a corner are the 2x2 of the 3x3 block nearest it.
        let weights = |other: Mat| {
            let mut w = 0u32;
            for (k, (cx, cz)) in [(0, 0), (0, 1), (1, 1), (1, 0)].into_iter().enumerate() {
                let n = (0..2).flat_map(|j| (0..2).map(move |i| (cx + i, cz + j))).filter(|&(i, j)| mats[j * 3 + i] == other).count();
                w |= (n.min(3) as u32) << (2 * k);
            }
            w
        };
        let other = best.1;
        (pal.index(other) << 16 | weights(other) << 24, 0)
    }

    /// A crisp border's straight edge for the ground top face of column (x, z)
    /// at height t, material m: word2's upper half and word3, or (0, 0) to
    /// draw the cell whole. Up to three materials of the 5x5 columns around
    /// it are put in order across the border (a road, its kerb, the verge:
    /// the middle one is the one that touches both others), and each corner
    /// gets their level, 0 to 2, averaged over the 4x4 columns round it with
    /// weights 1 3 3 1 either way. That level runs nearly evenly across a
    /// straight border at any angle, so the shader, cutting it at 0.5 and
    /// 1.5, draws straight edges and a band of even width, and the 4x4 is the
    /// same from every cell at a corner, so the edges meet. A line a voxel
    /// wide of a border's outer materials, or a lone voxel, is drawn whole
    /// instead, as it was before: the level would never reach it.
    pub(super) fn crisp_edge(&self, x: isize, z: isize, t: isize, m: Mat, pal: &mut Palette) -> (u32, u32) {
        let mut g = [AIR; 25];
        for dz in -2..=2isize {
            for dx in -2..=2isize {
                let (cx, cz) = (x + dx, z + dz);
                g[((dz + 2) * 5 + dx + 2) as usize] = self.near(cx, cz, t, 1).map_or(0, |s| self.at(cx, s - 1, cz));
            }
        }
        let Some((lo, mid, hi)) = crisp_order(&g, m) else {
            return (0, 0);
        };
        let level = |c: Mat| -> Option<f32> {
            if c == 0 {
                None
            } else if c == lo {
                Some(0.0)
            } else if c == hi {
                Some(2.0)
            } else if c == mid {
                Some(1.0)
            } else {
                None
            }
        };
        const W: [f32; 4] = [1.0, 3.0, 3.0, 1.0];
        let mut ls = [0.0f32; 4];
        for (k, (cx, cz)) in [(0isize, 0isize), (0, 1), (1, 1), (1, 0)].into_iter().enumerate() {
            let (mut sw, mut sl) = (0.0, 0.0);
            for j in 0..4 {
                for i in 0..4 {
                    let (dx, dz) = (cx - 2 + i as isize, cz - 2 + j as isize);
                    if let Some(l) = level(g[((dz + 2) * 5 + dx + 2) as usize]) {
                        let w = W[i] * W[j];
                        sw += w;
                        sl += w * l;
                    }
                }
            }
            ls[k] = if sw > 0.0 { sl / sw } else { level(m).unwrap_or(0.0) };
        }
        // A line of its own material a voxel wide (others on two opposite
        // sides) or a lone voxel: the level never reaches it, so it is drawn
        // whole. A kerb between a road and the verge is the middle level and
        // is not thin in this sense.
        if crisp_thin(&g, m) && m != mid {
            return (0, 0);
        }
        let mut w3 = pal.index(hi);
        for (k, l) in ls.iter().enumerate() {
            w3 |= ((l * 31.5).round().clamp(0.0, 63.0) as u32) << (8 + 6 * k);
        }
        ((pal.index(lo) | pal.index(mid) << 8) << 16, w3)
    }
}

/// A crisp border's materials in order across it, for the 5x5 cells `g`
/// (row by row, 0 for none) round one of material `m`: (low, middle, high),
/// the middle 0 when only two meet. They are `m` and the two commonest
/// others; with three, the middle is the one that lies beside both others
/// most (a kerb between a road and its verge), and the outer two go by id,
/// so every cell along a border puts them the same way round. None with no
/// other material.
pub(crate) fn crisp_order(g: &[Mat; 25], m: Mat) -> Option<(Mat, Mat, Mat)> {
    let mut top: [(usize, Mat); 2] = [(0, 0); 2];
    for &c in g {
        if c == 0 || c == m || top.iter().any(|&(_, o)| o == c) {
            continue;
        }
        let n = g.iter().filter(|&&o| o == c).count();
        let better = |b: (usize, Mat)| n > b.0 || (n == b.0 && c < b.1);
        if better(top[0]) {
            top[1] = top[0];
            top[0] = (n, c);
        } else if better(top[1]) {
            top[1] = (n, c);
        }
    }
    if top[0].0 == 0 {
        return None;
    }
    if top[1].0 == 0 {
        return Some((m.min(top[0].1), 0, m.max(top[0].1)));
    }
    let set = [m, top[0].1, top[1].1];
    let mut adj = [[0u32; 3]; 3];
    let slot = |c: Mat| set.iter().position(|&o| o == c);
    for dz in 0..5 {
        for dx in 0..5 {
            for (nx, nz) in [(dx + 1, dz), (dx, dz + 1)] {
                if nx < 5 && nz < 5 {
                    if let (Some(i), Some(j)) = (slot(g[dz * 5 + dx]), slot(g[nz * 5 + nx])) {
                        if i != j {
                            adj[i][j] += 1;
                            adj[j][i] += 1;
                        }
                    }
                }
            }
        }
    }
    let score = |i: usize| adj[i][(i + 1) % 3].min(adj[i][(i + 2) % 3]);
    let k = (0..3).max_by_key(|&i| (score(i), std::cmp::Reverse(set[i])))?;
    let (a, b) = (set[(k + 1) % 3], set[(k + 2) % 3]);
    Some((a.min(b), set[k], a.max(b)))
}

/// Whether the middle cell of the 5x5 `g` is a line one cell wide of its
/// material `m`, or a lone cell: others on two opposite sides. A smoothed
/// level across a border never reaches such a line, so it is drawn whole.
pub(crate) fn crisp_thin(g: &[Mat; 25], m: Mat) -> bool {
    let other = |dx: usize, dz: usize| g[dz * 5 + dx] != m;
    (other(1, 2) && other(3, 2)) || (other(2, 1) && other(2, 3)) || (other(1, 1) && other(3, 3)) || (other(1, 3) && other(3, 1))
}

/// A padded column's true height from a mesher height array, if any.
pub(super) fn padded_h(colh: Option<&[f32]>, x: isize, z: isize) -> Option<f32> {
    let c = colh?;
    if x < 0 || z < 0 || x >= PAD as isize || z >= PAD as isize {
        return None;
    }
    Some(c[z as usize * PAD + x as usize])
}

/// Height in voxels of the drawn ground under the point (x, z), for the ground
/// surface of that column nearest y (within two voxels), or None. Coordinates
/// are in voxels; `at` reads any voxel. It splits each cell along the same
/// diagonal as the shader, so feet stand on the slope that is drawn.
#[cfg(test)]
pub fn ground_height(at: impl Fn(isize, isize, isize) -> Mat, x: f32, z: f32, y: f32) -> Option<f32> {
    ground_height_h(at, |_, _, _| None, x, z, y)
}

/// `ground_height` with the columns' true heights (`colh`, voxels, in the same
/// coordinates as `at`): on gentle unedited ground the corners are exact, not
/// rounded to quarter voxels as drawn, so a wheel rolls a smooth grade.
pub fn ground_height_h(at: impl Fn(isize, isize, isize) -> Mat, colh: impl Fn(isize, isize, isize) -> Option<f32>, x: f32, z: f32, y: f32) -> Option<f32> {
    ground_height_with(&at, |px, pz, t| ground_corner(&at, &colh, px, pz, t), x, z, y)
}

/// The height offset in voxels of the drawn ground's corner at lattice point
/// (px, pz) on the surface at height t (`ground_height_h`'s corners).
pub fn ground_corner(at: &impl Fn(isize, isize, isize) -> Mat, colh: &impl Fn(isize, isize, isize) -> Option<f32>, px: isize, pz: isize, t: isize) -> f32 {
    let near = |x, z, t, r| ground_near(at, x, z, t, r);
    let (q, exact) = corner_raw(at, &near, colh, px, pz, t);
    exact.unwrap_or(q as f32 / 4.0)
}

/// `ground_height_h` with its corners from `corner(px, pz, t)`, which a
/// caller sampling the same ground many times can remember.
pub fn ground_height_with(at: &impl Fn(isize, isize, isize) -> Mat, corner: impl Fn(isize, isize, isize) -> f32, x: f32, z: f32, y: f32) -> Option<f32> {
    let (cx, cz) = (x.floor() as isize, z.floor() as isize);
    let t = ground_near(at, cx, cz, y.round() as isize, 2)?;
    let o = |px, pz| corner(px, pz, t);
    let (h0, h1, h2, h3) = (o(cx, cz), o(cx, cz + 1), o(cx + 1, cz + 1), o(cx + 1, cz));
    let (fx, fz) = (x - cx as f32, z - cz as f32);
    // Triangles (0, 1, 2) and (0, 2, 3), split along (x, z) - (x+1, z+1).
    let h = if fz >= fx { h0 + (h2 - h1) * fx + (h1 - h0) * fz } else { h0 + (h3 - h0) * fx + (h2 - h3) * fz };
    Some(t as f32 + h)
}

impl Drop for Corners<'_> {
    /// Hand the buffers back for the next chunk.
    fn drop(&mut self) {
        POOL.with(|p| {
            let mut p = p.borrow_mut();
            p.memo = std::mem::take(&mut self.memo);
            p.rmemo = std::mem::take(&mut self.rmemo);
            p.surf = std::mem::take(&mut self.surf);
            p.surf_n = std::mem::take(&mut self.surf_n);
            if let Some(t) = self.trees.take() {
                p.dens = t.dens;
                p.ground = t.ground;
            }
        });
    }
}
