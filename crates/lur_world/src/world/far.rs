//! Far copies of an atlas tile's trees (notes/UBERWORLD_PLAN.md, "Tiles in
//! memory"). From `FAR_LOD` up a voxel is 4 m or more across and takes in a
//! whole twig or a whole cluster of leaves, so most of a grown tree draws
//! nothing there. A far copy keeps only the limbs and blobs that write a voxel
//! at one of those levels in one of the four seasons, and the parts other
//! parts read: the first blob (a tree without limbs draws a spoke to every
//! blob after it), at least one limb, a conifer's blobs over its axis (its
//! coarse spine), the stems drawn as threads, and the limb a bare conifer
//! runs its trunk up to. Every part writes only into air, so a part that
//! writes nothing drawn alone writes nothing among the ground and the other
//! trees either: a far copy draws exactly what the whole tree does at those
//! levels, for a few percent of the memory.
//!
//! Every tile of an atlas draws its coarse levels from its far copies, near
//! or not, so nothing changes in the distance when a tile's whole trees are
//! read back in or let go (`Generator::set_near_trees`).

use super::gen::{Tree, TreeKind, PAD, PAD3, PADY, VOXEL};
use super::material::AIR;
use super::season::{Season, Turn};
use crate::library::Library;
use crate::util::FxHashMap as HashMap;
use glam::Vec3;

/// The finest level drawn from far copies.
pub fn far_lod() -> u8 {
    static L: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *L.get_or_init(|| std::env::var("LUR_FAR_LOD").ok().and_then(|v| v.parse().ok()).unwrap_or(2))
}

/// Whether coarse levels draw from far copies (`LUR_FAR_TREES=0` turns it
/// off, to compare against the whole trees).
pub fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("LUR_FAR_TREES").map_or(true, |v| v != "0"))
}

/// The far copy of `t`, a tree of a world built with `lib`, whose generator
/// presses leaves with `leaf_seed` (`gen::S_LEAF`).
pub fn reduce(t: &Tree, lib: &Library, leaf_seed: u32) -> Tree {
    if !matches!(t.kind, TreeKind::Broad | TreeKind::Birch | TreeKind::Pine) || !t.blob_ids.is_empty() {
        return t.clone();
    }
    let mut limbs = vec![false; t.branches.len()];
    let mut blobs = vec![false; t.blobs.len()];
    let mut buf = vec![AIR; PAD3];
    let buf: &mut [super::material::Mat; PAD3] = buf.as_mut_slice().try_into().expect("a padded chunk");
    let mut base = t.clone();
    base.blob_ids = (0..t.blobs.len() as u32).collect();
    for s in [Season::Spring, Season::Summer, Season::Autumn, Season::Winter] {
        let mut d = base.clone();
        super::flora::dress(&mut d, lib, Turn::settled(s, 0));
        for lod in far_lod()..=super::gen::ATLAS_LOD {
            let vsize = VOXEL * (1u32 << lod) as f32;
            // Padded chunks on the generator's own lattice (whole voxels
            // from the origin at every level), side by side over everything
            // the tree can reach, so no part is cut off at a chunk's edge.
            // Which part draws a voxel depends only on which parts before
            // it cover that voxel, so the chunks can fall anywhere.
            let reach = d.radius + 2.0 * vsize;
            let (lo, hi) = (d.pos - Vec3::new(reach, 2.0 + 2.0 * vsize, reach), d.pos + Vec3::new(reach, d.top + 2.0 * vsize, reach));
            let (sx, sy) = (PAD as f32 * vsize, PADY as f32 * vsize);
            let mut oy = (lo.y / vsize).floor() * vsize;
            while oy < hi.y {
                let mut oz = (lo.z / vsize).floor() * vsize;
                while oz < hi.z {
                    let mut ox = (lo.x / vsize).floor() * vsize;
                    while ox < hi.x {
                        buf.fill(AIR);
                        let w = super::stamp::record(&d, buf, Vec3::new(ox, oy, oz), vsize, leaf_seed);
                        for (i, &x) in w.limbs.iter().enumerate() {
                            limbs[i] |= x;
                        }
                        for (i, &x) in w.blobs.iter().enumerate() {
                            if x {
                                blobs[d.blob_ids[i] as usize] = true;
                            }
                        }
                        ox += sx;
                    }
                    oz += sx;
                }
                oy += sy;
            }
        }
    }
    let far = VOXEL * (1u32 << far_lod()) as f32;
    let tube = super::matlib::tubes(t.bark);
    // Threads (`Generator::threads`): a stem shorter than a voxel is left out
    // past the first two levels.
    for (i, &(a, b, r)) in t.branches.iter().enumerate() {
        if (tube || r < t.sticks) && a.distance(b) >= far * 0.999 {
            limbs[i] = true;
        }
    }
    // A bare deciduous conifer runs its trunk up to its highest whorl.
    if t.kind == TreeKind::Pine && t.autumn != AIR {
        if let Some((i, _)) = t.branches.iter().enumerate().max_by(|a, b| a.1 .0.y.total_cmp(&b.1 .0.y)) {
            limbs[i] = true;
        }
    }
    if !t.branches.is_empty() && !limbs.iter().any(|&x| x) {
        limbs[0] = true;
    }
    if !blobs.is_empty() {
        blobs[0] = true;
    }
    for (i, b) in t.blobs.iter().enumerate() {
        if b.stalk().is_some_and(|s| s.length() >= far * 0.999) {
            blobs[i] = true;
        }
        // A conifer's coarse spine asks whether any blob covers its axis.
        if t.kind == TreeKind::Pine {
            let (lo, hi) = b.bounds(t.squash, 1.0);
            let (lo, hi) = (b.c + lo, b.c + hi);
            if t.pos.x >= lo.x && t.pos.x <= hi.x && t.pos.z >= lo.z && t.pos.z <= hi.z {
                blobs[i] = true;
            }
        }
    }
    let mut out = t.clone();
    out.branches = t.branches.iter().zip(&limbs).filter(|(_, &k)| k).map(|(l, _)| *l).collect();
    out.blobs = t.blobs.iter().zip(&blobs).filter(|(_, &k)| k).map(|(b, _)| *b).collect();
    out.blob_ids = blobs.iter().enumerate().filter(|(_, &k)| k).map(|(i, _)| i as u32).collect();
    out.branches.shrink_to_fit();
    out.blobs.shrink_to_fit();
    out
}

/// Far copies of every tree in `trees`, in the same order, on all cores.
pub fn reduce_all(trees: &[Tree], lib: &Library, leaf_seed: u32) -> Vec<Tree> {
    let threads = super::fields::build_threads();
    let per = trees.len().div_ceil(threads).max(1);
    let mut out = Vec::with_capacity(trees.len());
    std::thread::scope(|sc| {
        let handles: Vec<_> = trees.chunks(per).map(|band| sc.spawn(move || band.iter().map(|t| reduce(t, lib, leaf_seed)).collect::<Vec<_>>())).collect();
        for h in handles {
            out.extend(h.join().expect("a band of far trees"));
        }
    });
    out
}

/// A tile's trees with a grid to find them by place, as `World` keeps its
/// own (`World::trees_near`).
pub struct TreeSet {
    pub trees: Vec<Tree>,
    grid: HashMap<(i32, i32), Vec<u32>>,
}

impl TreeSet {
    pub fn new(trees: Vec<Tree>) -> Self {
        let mut grid: HashMap<(i32, i32), Vec<u32>> = HashMap::default();
        let b = |v: f32| (v / super::fields::BUCKET).floor() as i32;
        for (k, t) in trees.iter().enumerate() {
            for bz in b(t.pos.z - t.radius)..=b(t.pos.z + t.radius) {
                for bx in b(t.pos.x - t.radius)..=b(t.pos.x + t.radius) {
                    grid.entry((bx, bz)).or_default().push(k as u32);
                }
            }
        }
        Self { trees, grid }
    }

    /// Trees whose bounds may touch the box, in a fixed order (see
    /// `World::trees_near`).
    pub fn near(&self, x0: f32, z0: f32, x1: f32, z1: f32) -> Vec<Tree> {
        let mut ks = Vec::new();
        let b = |v: f32| (v / super::fields::BUCKET).floor() as i32;
        for bz in b(z0)..=b(z1) {
            for bx in b(x0)..=b(x1) {
                if let Some(list) = self.grid.get(&(bx, bz)) {
                    ks.extend_from_slice(list);
                }
            }
        }
        ks.sort_unstable();
        ks.dedup();
        ks.into_iter()
            .map(|k| &self.trees[k as usize])
            .filter(|t| t.pos.x + t.radius >= x0 && t.pos.x - t.radius <= x1 && t.pos.z + t.radius >= z0 && t.pos.z - t.radius <= z1)
            .cloned()
            .collect()
    }

    /// Memory held by the trees, their blobs and limbs, bytes.
    pub fn bytes(&self) -> usize {
        let blob = std::mem::size_of::<super::canopy::Blob>();
        let limb = std::mem::size_of::<(Vec3, Vec3, f32)>();
        self.trees.capacity() * std::mem::size_of::<Tree>()
            + self.trees.iter().map(|t| t.blobs.capacity() * blob + t.branches.capacity() * limb + t.blob_ids.capacity() * 4).sum::<usize>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::flora::{dress, grow};

    /// A far copy draws exactly what the whole tree does at every far level,
    /// in every season, wherever the generator's chunks fall across it.
    #[test]
    fn a_far_copy_draws_what_the_whole_tree_does() {
        let _guard = crate::world::matlib::table_lock();
        let (lib, errs) = Library::load(&crate::library::data_root());
        assert!(errs.is_empty(), "{errs:?}");
        crate::world::matlib::install(&lib);
        let leaf_seed = 0x5eed_1eaf;
        let mut buf_a = vec![AIR; PAD3];
        let mut buf_b = vec![AIR; PAD3];
        let a: &mut [crate::world::material::Mat; PAD3] = buf_a.as_mut_slice().try_into().unwrap();
        let b: &mut [crate::world::material::Mat; PAD3] = buf_b.as_mut_slice().try_into().unwrap();
        let (mut kept, mut all, mut tried) = (0usize, 0usize, 0usize);
        for (pi, p) in lib.plants.iter().enumerate() {
            let t = grow(&lib, p, Vec3::new(13.37, 40.2, -7.9), 0x9e37 ^ pi as u32, Default::default());
            if !matches!(t.kind, TreeKind::Broad | TreeKind::Birch | TreeKind::Pine) {
                continue;
            }
            tried += 1;
            let far = reduce(&t, &lib, leaf_seed);
            kept += far.blobs.len() + far.branches.len();
            all += t.blobs.len() + t.branches.len();
            for s in [Season::Spring, Season::Summer, Season::Autumn, Season::Winter] {
                let (mut whole, mut copy) = (t.clone(), far.clone());
                dress(&mut whole, &lib, Turn::settled(s, 0));
                dress(&mut copy, &lib, Turn::settled(s, 0));
                for lod in far_lod()..=crate::world::gen::ATLAS_LOD {
                    let vsize = VOXEL * (1u32 << lod) as f32;
                    // Chunks put down at a few places across the tree.
                    for k in 0..4 {
                        let o = Vec3::new(((t.pos.x / vsize).floor() - 30.0 + 11.0 * k as f32) * vsize, ((t.pos.y / vsize).floor() - 3.0 - 9.0 * (k % 2) as f32) * vsize, ((t.pos.z / vsize).floor() - 7.0 - 8.0 * k as f32) * vsize);
                        a.fill(AIR);
                        b.fill(AIR);
                        crate::world::stamp::record(&whole, a, o, vsize, leaf_seed);
                        crate::world::stamp::record(&copy, b, o, vsize, leaf_seed);
                        assert!(a[..] == b[..], "{} in {} at level {lod}, chunk {k}: the far copy draws differently", p.name, s.name());
                    }
                }
            }
        }
        assert!(tried > 20, "only {tried} woody plants");
        eprintln!("far copies keep {kept} of {all} parts over {tried} plants");
    }
}
