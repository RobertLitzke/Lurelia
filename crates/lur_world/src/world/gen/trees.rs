//! Trees as the generator holds them: the `Tree` type, growing the noise
//! island's own, and finding the trees near a column.

use super::*;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum TreeKind {
    Broad,
    Birch,
    Pine,
    /// Hanging vine strands (flora.rs `place_vines`): each blob is a strand's
    /// top point and its length in metres.
    Vine,
    /// A skin of moss or lichen on a trunk or a rock face (flora.rs
    /// `place_crusts`): each `branches` entry is (centre, the way the patch
    /// faces, its radius) and `blobs` is empty.
    Crust,
    /// Shelf fungus standing out from a trunk, held the same way as `Crust`.
    Bracket,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Tree {
    pub pos: Vec3,
    pub kind: TreeKind,
    pub trunk_h: f32,
    pub trunk_r: f32,
    pub blobs: Vec<super::canopy::Blob>,
    pub canopy_lo: f32,
    pub top: f32,
    pub radius: f32,
    pub leaf: Mat,
    pub bark: Mat,
    pub seed: u32,
    /// Vertical scale of leaf blobs (below 1 flattens crowns).
    pub squash: f32,
    /// Explicit limbs (start, end, radius) for branching trees; when present
    /// they replace the default spokes from the trunk top to each leaf blob.
    pub branches: Vec<(Vec3, Vec3, f32)>,
    /// Index of the library plant this tree grew from; NO_PLANT on the noise island.
    pub plant: u16,
    /// Root flare: extra trunk radius at the ground, metres (big old trees).
    pub flare: f32,
    /// This plant's autumn leaf material, 0 where it has none. A plant with
    /// one is deciduous: it wears it in autumn and loses its leaves in winter
    /// (world/season.rs, `flora::dress`). Everything evergreen has none and
    /// keeps its own leaf all year.
    pub autumn: Mat,
    /// Its flower material, 0 where it has none: the blobs wearing it are its
    /// blossom, which is stripped out of its flowering season.
    pub flower: Mat,
    /// Limbs thinner than this radius, metres, are sticks: drawn as one thin
    /// line of voxels and meshed as a smooth tube along their own line
    /// (stamp.rs, mesh/lean.rs), whatever the bark. 0 for none.
    pub sticks: f32,
    /// How much of its radius the trunk loses from its foot to the crown,
    /// 0 to 1 (`flora::TRUNK_TAPER` unless the plant sets `trunk_taper`).
    pub taper: f32,
    /// Its sticks stay smooth tubes while it is in leaf (plant
    /// `tube_limbs`); otherwise a tree in leaf hides them in a voxel line.
    pub tube_limbs: bool,
    /// In a far copy of a tree (world/far.rs), the place each of `blobs`
    /// had in the tree as grown, which seeds its lumps; empty when every
    /// blob is there.
    #[serde(default)]
    pub blob_ids: Vec<u32>,
    /// A young tree drawn as sprites at full detail (plant `sprite_crown`,
    /// flora.rs `sprite_crown`): one leaf voxel at each point, which the
    /// sprite pass grows into a cluster of leaves or a whorl of needles,
    /// on a stem and twigs drawn as sticks. Past full detail the blobs and
    /// trunk stand in for it. Empty for every other tree.
    #[serde(default)]
    pub tufts: Vec<Vec3>,
}

impl Tree {
    /// Keep the blobs `keep` says, and their places in `blob_ids`.
    pub fn retain_blobs(&mut self, keep: impl Fn(&super::canopy::Blob) -> bool) {
        if self.blob_ids.is_empty() {
            self.blobs.retain(keep);
            return;
        }
        let mut k = 0;
        let flags: Vec<bool> = self.blobs.iter().map(&keep).collect();
        self.blob_ids.retain(|_| {
            k += 1;
            flags[k - 1]
        });
        self.blobs.retain(keep);
    }
}

pub const NO_PLANT: u16 = u16::MAX;

/// The seed a world's generator presses leaves with (`S_LEAF`), for
/// drawing its trees away from a generator (world/far.rs).
pub fn leaf_seed(world_seed: u32) -> u32 {
    hash32(world_seed.wrapping_mul(0x9e37_79b9).wrapping_add((S_LEAF as u32).wrapping_mul(0x85eb_ca6b)))
}

/// `t` moved `by` metres.
pub fn shift_tree(t: &mut Tree, by: Vec3) {
    t.pos += by;
    for b in &mut t.blobs {
        b.c += by;
    }
    for q in &mut t.tufts {
        *q += by;
    }
    // A crust's or bracket's second point is the way it faces, not a place.
    let facing = matches!(t.kind, TreeKind::Crust | TreeKind::Bracket);
    for br in &mut t.branches {
        br.0 += by;
        if !facing {
            br.1 += by;
        }
    }
}

impl Generator {
    const TREE_CELL: f32 = 5.0;

    fn make_tree(&self, ci: i32, cj: i32) -> Option<Tree> {
        let sd = &self.seeds;
        let s = &self.spec;
        let h0 = hash2(ci, cj, sd[S_TREE]);
        let h1 = hash32(h0 ^ 0x51ed_270b);
        let h2 = hash32(h1 ^ 0x2545_f491);
        let tx = (ci as f32 + 0.15 + 0.7 * unit(h0)) * Self::TREE_CELL;
        let tz = (cj as f32 + 0.15 + 0.7 * unit(h1)) * Self::TREE_CELL;
        if tx < 2.0 || tz < 2.0 || tx > s.size_m - 2.0 || tz > s.size_m - 2.0 {
            return None;
        }
        let forest = fbm2(tx * 0.008 + 5.0, tz * 0.008, 3, sd[S_FOREST]) * 0.5 + 0.5;
        let mut p = (smoothstep(0.42, 0.62, forest) * 0.85 + 0.05) * s.tree_density;
        if unit(h2) > p {
            return None;
        }
        let col = self.column(tx, tz);
        if col.h < s.sea_level_m + 1.6 {
            return None;
        }
        let hx = self.height(tx + 0.75, tz);
        let hz = self.height(tx, tz + 0.75);
        let slope = ((hx - col.h).powi(2) + (hz - col.h).powi(2)).sqrt() / 0.75;
        if slope > 0.55 {
            return None;
        }
        if col.h > s.snow_line_m - 2.0 {
            p *= 0.2;
            if unit(hash32(h2)) > p {
                return None;
            }
        }

        let mut rng = Rng::walker(h2);
        let mut rnd = || rng.unit();
        let elev = col.h - s.sea_level_m;
        let pine_bias = smoothstep(16.0, 40.0, elev) + (1.0 - col.moist) * 0.3;
        let r = rnd();
        let kind = if r < pine_bias * 0.8 {
            TreeKind::Pine
        } else if r < pine_bias * 0.8 + 0.18 {
            TreeKind::Birch
        } else {
            TreeKind::Broad
        };
        let base = Vec3::new(tx, col.h - 0.1, tz);
        let seed = hash32(h0 ^ 0x1234_5678);
        let tree = match kind {
            TreeKind::Vine | TreeKind::Crust | TreeKind::Bracket => return None,
            TreeKind::Broad => {
                let trunk_h = 2.6 + 2.0 * rnd();
                let trunk_r = 0.24 + 0.14 * rnd();
                let top = base + Vec3::new(0.0, trunk_h + 1.1, 0.0);
                let main_r = 2.0 + 1.0 * rnd();
                let mut blobs = vec![Blob::ball(top, main_r)];
                let n = 3 + (rnd() * 2.0) as usize;
                let a0 = rnd() * std::f32::consts::TAU;
                for i in 0..n {
                    let a = a0 + i as f32 * std::f32::consts::TAU / n as f32 + rnd() * 0.6;
                    let d = 1.3 + 0.9 * rnd();
                    let c = top + Vec3::new(a.cos() * d, -0.6 + 1.3 * rnd(), a.sin() * d);
                    blobs.push(Blob::ball(c, 1.3 + 0.8 * rnd()));
                }
                let radius = blobs.iter().map(|b| b.reach(base, 1.0, 1.35).0).fold(0.0, f32::max);
                let top_y = blobs.iter().map(|b| b.reach(base, 1.0, 1.35).1).fold(0.0, f32::max);
                let leaf = if rnd() < 0.16 { LEAVES_AUTUMN } else { LEAVES };
                Tree {
                    flare: 0.0,
                    autumn: 0,
                    flower: 0,
                    sticks: 0.0,
                    taper: crate::world::flora::TRUNK_TAPER,
                    tube_limbs: false,
                    blob_ids: Vec::new(),
                    tufts: Vec::new(),
                    pos: base,
                    kind,
                    trunk_h,
                    trunk_r,
                    blobs,
                    canopy_lo: trunk_h - 1.5,
                    top: top_y,
                    radius,
                    leaf,
                    bark: BARK,
                    seed,
                    squash: 1.0,
                    branches: Vec::new(),
                    plant: NO_PLANT,
                }
            }
            TreeKind::Birch => {
                let trunk_h = 4.0 + 2.2 * rnd();
                let trunk_r = 0.15 + 0.05 * rnd();
                let mut blobs = Vec::new();
                for i in 0..3 {
                    let y = trunk_h - 1.6 + i as f32 * 1.1;
                    let off = Vec3::new(rnd() - 0.5, 0.0, rnd() - 0.5) * 0.8;
                    blobs.push(Blob::ball(base + Vec3::new(0.0, y, 0.0) + off, 1.5 - i as f32 * 0.25 + rnd() * 0.3));
                }
                let top_y = blobs.iter().map(|b| b.reach(base, 1.0, 1.35).1).fold(0.0, f32::max);
                Tree {
                    flare: 0.0,
                    autumn: 0,
                    flower: 0,
                    sticks: 0.0,
                    taper: crate::world::flora::TRUNK_TAPER,
                    tube_limbs: false,
                    blob_ids: Vec::new(),
                    tufts: Vec::new(),
                    pos: base,
                    kind,
                    trunk_h,
                    trunk_r,
                    blobs,
                    canopy_lo: trunk_h - 3.5,
                    top: top_y,
                    radius: 2.9,
                    leaf: BIRCH_LEAVES,
                    bark: BIRCH_BARK,
                    seed,
                    squash: 1.0,
                    branches: Vec::new(),
                    plant: NO_PLANT,
                }
            }
            TreeKind::Pine => {
                let height = 7.0 + 4.5 * rnd();
                let trunk_r = 0.22 + 0.1 * rnd();
                let rmax = 1.8 + 0.9 * rnd();
                let canopy_lo = 1.6 + rnd() * 0.8;
                // The same whorled crown the library conifers get (flora.rs).
                let (mut blobs, mut branches) = (Vec::new(), Vec::new());
                let trunk_h = crate::world::flora::conifer_crown(
                    &mut rnd,
                    base,
                    height,
                    trunk_r,
                    rmax,
                    canopy_lo,
                    crate::world::flora::CONIFER_TAPER,
                    crate::world::flora::Sweep::Level,
                    None,
                    &mut blobs,
                    &mut branches,
                );
                let radius = blobs.iter().map(|b| b.reach(base, 1.0, 1.35).0).fold(1.0, f32::max);
                let top = blobs.iter().map(|b| b.reach(base, 1.0, 1.35).1).fold(trunk_h, f32::max);
                Tree {
                    flare: 0.0,
                    autumn: 0,
                    flower: 0,
                    sticks: 0.0,
                    taper: crate::world::flora::TRUNK_TAPER,
                    tube_limbs: false,
                    blob_ids: Vec::new(),
                    tufts: Vec::new(),
                    pos: base,
                    kind,
                    trunk_h,
                    trunk_r,
                    blobs,
                    canopy_lo,
                    top,
                    radius,
                    leaf: PINE,
                    bark: BARK,
                    seed,
                    squash: 1.0,
                    branches,
                    plant: NO_PLANT,
                }
            }
        };
        Some(tree)
    }

    /// Trees whose bounds may touch the box [x0, x1] x [z0, z1] metres.
    /// Every plant standing in this box, dressed for the part of the year the
    /// world is in (`flora::dress`). The plants themselves are grown once, in
    /// summer leaf, when the world is built; the year is put on here, so a
    /// column carries whatever season it was last built in and a turn of the
    /// year is a rebuild.
    pub fn trees_near(&self, x0: f32, z0: f32, x1: f32, z1: f32) -> Vec<Tree> {
        self.trees_near_lod(x0, z0, x1, z1, 0)
    }

    /// `trees_near` for a column at level `lod`: from `far::FAR_LOD` up an
    /// atlas tile's far copies of its trees (world/far.rs), which draw the
    /// same there.
    pub fn trees_near_lod(&self, x0: f32, z0: f32, x1: f32, z1: f32, lod: u8) -> Vec<Tree> {
        if !self.tiles.is_empty() {
            let mut out = Vec::new();
            for t in &self.tiles {
                let (lx0, lz0, lx1, lz1) = (x0 - t.at.x, z0 - t.at.y, x1 - t.at.x, z1 - t.at.y);
                let side = t.size_vox as f32 / VPM;
                // Grown by a crown's reach, so a tree leaning over a seam is
                // found from the next tile too.
                if lx1 < -40.0 || lz1 < -40.0 || lx0 > side + 40.0 || lz0 > side + 40.0 {
                    continue;
                }
                let by = Vec3::new(t.at.x, 0.0, t.at.y);
                for mut tr in t.gen.trees_near_lod(lx0, lz0, lx1, lz1, lod) {
                    shift_tree(&mut tr, by);
                    out.push(tr);
                }
            }
            return out;
        }
        let mut out = self.trees_grown(x0, z0, x1, z1, lod);
        let turn = self.turn();
        if let Some(w) = &self.world {
            for t in out.iter_mut() {
                let turn = self.tree_turn(t, turn);
                super::flora::dress(t, &w.lib, turn);
            }
        }
        out
    }

    /// The part of the year tree `t` wears in a tile whose own is `own`:
    /// within `SEAM_BAND` of a seam its own tile's or a neighbour's, by its
    /// seed and how far across the band it stands, so where the seasons
    /// differ the line breaks up instead of running along the seam.
    fn tree_turn(&self, t: &Tree, own: super::season::Turn) -> super::season::Turn {
        let Some(&(at, size, _)) = self.beside.first() else { return own };
        let edge = t.pos.x.min(t.pos.z).min(size - t.pos.x).min(size - t.pos.z);
        if edge >= super::drawn::SEAM_BAND {
            return own;
        }
        let rects: Vec<(Vec2, f32)> = self.beside.iter().map(|b| (b.0, b.1)).collect();
        let shares = super::drawn::seam_shares(&rects, at + Vec2::new(t.pos.x, t.pos.z));
        let u = super::noise::unit(super::noise::hash32(t.seed ^ 0x7e55_a11e));
        let mut acc = 0.0;
        for (i, sh) in shares.iter().enumerate() {
            acc += sh;
            if u < acc {
                return if i == 0 { own } else { super::season::Turn::unpack(self.beside[i].2.load(std::sync::atomic::Ordering::Relaxed)) };
            }
        }
        own
    }

    /// Hand an atlas tile its whole trees, read back in as the player comes
    /// near, or let them go (None) as the player leaves. Columns from
    /// `far::FAR_LOD` up don't change either way; finer ones built while it
    /// had none drew from the far copies and want building again. Returns
    /// the set it held, for the caller to free somewhere it costs no frame.
    pub fn set_near_trees(&self, trees: Option<std::sync::Arc<super::far::TreeSet>>) -> Option<std::sync::Arc<super::far::TreeSet>> {
        std::mem::replace(&mut *self.near_trees.write().unwrap(), trees)
    }

    /// Whether this tile holds its whole trees: always for a single world
    /// and the start tile.
    pub fn has_near_trees(&self) -> bool {
        self.far_trees.is_none() || self.world.as_ref().is_some_and(|w| !w.trees.is_empty()) || self.near_trees.read().unwrap().is_some()
    }

    /// Memory held by this tile's far copies and its whole trees, bytes.
    pub fn tree_bytes(&self) -> (usize, usize) {
        let far = self.far_trees.as_ref().map_or(0, |f| f.bytes());
        let near = self.near_trees.read().unwrap().as_ref().map_or(0, |n| n.bytes()) + self.world.as_ref().map_or(0, |w| w.tree_bytes());
        (far, near)
    }

    /// The plants near column `key` whose stems are thin tubes (canes,
    /// spurs: a `tube` bark), for `threads`.
    pub fn tube_trees(&self, key: ColKey) -> Vec<Tree> {
        let step = 1i32 << key.lod;
        let (x0, z0) = (key.x * CHUNK * step, key.z * CHUNK * step);
        let pad = |v: i32, k: i32| (v + k * step) as f32 * VOXEL;
        let mut out = self.trees_near_lod(pad(x0, -(M as i32)), pad(z0, -(M as i32)), pad(x0, CHUNK + M as i32), pad(z0, CHUNK + M as i32), key.lod);
        out.retain(|t| (!t.branches.is_empty() && matches!(t.kind, TreeKind::Broad | TreeKind::Birch | TreeKind::Pine) && (matlib::tubes(t.bark) || t.sticks > 0.0)) || t.blobs.iter().any(|b| b.stalk().is_some()));
        out
    }

    fn trees_grown(&self, x0: f32, z0: f32, x1: f32, z1: f32, lod: u8) -> Vec<Tree> {
        // The EDIT page's plant, if it stands in this box, drawn after the
        // world's own so it is never hidden by them.
        let studio = |mut out: Vec<Tree>| -> Vec<Tree> {
            if let Some(f) = *self.studio_floor.read().unwrap() {
                // Off the cut bank as well: its ground is gone from under it.
                out.retain(|t| f.outside(t.pos.x, t.pos.z) > STUDIO_BANK_M);
            }
            let list = self.studio.read().unwrap();
            if !list.is_empty() {
                out.extend(
                    list.iter()
                        .filter(|t| t.pos.x + t.radius >= x0 && t.pos.x - t.radius <= x1 && t.pos.z + t.radius >= z0 && t.pos.z - t.radius <= z1)
                        .cloned(),
                );
            }
            out
        };
        // An atlas tile (world/far.rs): far copies for the coarse levels,
        // and for every level while its whole trees are not in.
        if let Some(far) = &self.far_trees {
            if lod >= super::far::far_lod() && super::far::on() {
                return studio(far.near(x0, z0, x1, z1));
            }
            if let Some(n) = self.near_trees.read().unwrap().as_ref() {
                return studio(n.near(x0, z0, x1, z1));
            }
            if self.world.as_ref().is_some_and(|w| w.trees.is_empty()) {
                return studio(far.near(x0, z0, x1, z1));
            }
        }
        if let Some(w) = &self.world {
            return studio(w.trees_near(x0, z0, x1, z1));
        }
        let c = Self::TREE_CELL;
        let mut out = Vec::new();
        for cj in ((z0 / c).floor() as i32 - 1)..=((z1 / c).floor() as i32 + 1) {
            for ci in ((x0 / c).floor() as i32 - 1)..=((x1 / c).floor() as i32 + 1) {
                if let Some(t) = self.make_tree(ci, cj) {
                    if t.pos.x + t.radius >= x0 && t.pos.x - t.radius <= x1 && t.pos.z + t.radius >= z0 && t.pos.z - t.radius <= z1 {
                        out.push(t);
                    }
                }
            }
        }
        studio(out)
    }

    // ---- chunks ----------------------------------------------------------
}
