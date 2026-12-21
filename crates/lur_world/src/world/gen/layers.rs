//! The things a world draws into chunks over its ground, beside the trees:
//! tunnels, placed structures, a city's buildings and streets, ribbons and
//! bones. `gen_column_with` asks each layer in `LAYERS` what it has near the
//! column, widens the chunks it builds to hold that, and has the layer draw
//! into each chunk in turn. A new kind of drawn thing is a `ColumnLayer` in
//! its own file and a line in `LAYERS`.

use super::*;
use super::fields::World;

/// A column's padded rectangle, metres.
#[derive(Clone, Copy)]
pub(super) struct Area {
    pub x0: f32,
    pub z0: f32,
    pub x1: f32,
    pub z1: f32,
}

/// One padded chunk being filled, as a layer draws into it.
pub(super) struct Chunk<'a> {
    pub v: &'a mut [Mat; PAD3],
    /// The world position of the chunk's first padded voxel's corner.
    pub o: Vec3,
    pub vsize: f32,
    /// Each padded column's surface.
    pub info: &'a [ColInfo],
    pub sea: f32,
    /// The seed for a tunnel's rough wall.
    pub carve_seed: u32,
}

/// One kind of thing drawn into chunks (see the module notes).
pub(super) trait ColumnLayer: Sync {
    /// The items whose reach crosses `a`, as indexes into the layer's list.
    fn near(&self, w: &World, a: Area) -> Vec<u32>;
    /// Widen `lo..hi`, metres, the heights the column's chunks must span, to
    /// hold `items` (never empty).
    fn widen(&self, w: &World, items: &[u32], lo: &mut f32, hi: &mut f32);
    /// Draw `items` into the chunk. True when it set any solid voxel.
    fn draw(&self, w: &World, items: &[u32], c: &mut Chunk) -> bool;
    /// After the trees are drawn into the chunk.
    fn after_trees(&self, _items: &[u32], _v: &mut [Mat; PAD3]) {}
}

/// The layers, in drawing order: tunnels are carved first, so a structure
/// or a city stands in the hollow rather than being cut by it.
pub(super) const LAYERS: &[&dyn ColumnLayer] = &[&Tubes, &Structures, &City, &Ribbons, &Bones];

/// Lava tubes and passages (`fields::Tube`): hollows, not solids.
struct Tubes;

impl ColumnLayer for Tubes {
    fn near(&self, w: &World, a: Area) -> Vec<u32> {
        let crosses = |t: &fields::Tube| {
            let r = tube_reach(w, t) + 1.0;
            t.a.x.min(t.b.x) - r <= a.x1 && t.a.x.max(t.b.x) + r >= a.x0 && t.a.z.min(t.b.z) - r <= a.z1 && t.a.z.max(t.b.z) + r >= a.z0
        };
        w.tubes.iter().enumerate().filter(|(_, t)| crosses(t)).map(|(i, _)| i as u32).collect()
    }

    fn widen(&self, w: &World, items: &[u32], lo: &mut f32, _hi: &mut f32) {
        for &i in items {
            let t = &w.tubes[i as usize];
            *lo = lo.min(t.a.y.min(t.b.y) - t.r - 0.5);
        }
    }

    fn draw(&self, w: &World, items: &[u32], c: &mut Chunk) -> bool {
        // Tubes of a cave kind are carved by world/cave.rs, the rest the
        // old way.
        let (caved, plain): (Vec<fields::Tube>, Vec<fields::Tube>) = items.iter().map(|&i| w.tubes[i as usize]).partition(|t| t.cave != 0);
        column::carve_tubes(&plain, c.v, c.o, c.vsize, c.carve_seed);
        if caved.is_empty() {
            return false;
        }
        let ground = |x: f32, z: f32| w.f.height(x, z);
        crate::world::cave::carve(&caved, &w.caves, &w.cave_mouths, &ground, &mut c.v[..], [PAD, PADY, PAD], c.o, c.vsize, c.carve_seed)
    }
}

/// How far from its centre line a tube can reach into the chunks round it:
/// a cave tube's widest room and the formations at its edge.
fn tube_reach(w: &World, t: &fields::Tube) -> f32 {
    match crate::world::cave::of(&w.caves, t) {
        Some(k) => k.reach(t.r) + crate::world::cave::GROW_REACH,
        None => t.r * 1.2,
    }
}

/// Library structures the chronicle placed (`World::placed`).
struct Structures;

impl ColumnLayer for Structures {
    fn near(&self, w: &World, a: Area) -> Vec<u32> {
        w.placed_near(a.x0, a.z0, a.x1, a.z1)
    }

    fn widen(&self, w: &World, items: &[u32], lo: &mut f32, hi: &mut f32) {
        for &k in items {
            let p = &w.placed[k as usize];
            let sh = &w.shapes[p.shape];
            let found = w.lib.structures[p.def].foundation;
            *hi = hi.max((p.origin[1] + sh.top) as f32 * VOXEL);
            *lo = lo.min((p.origin[1] - found) as f32 * VOXEL);
        }
    }

    fn draw(&self, w: &World, items: &[u32], c: &mut Chunk) -> bool {
        draw_structures(w, items, c.v, c.o, c.vsize, c.info)
    }
}

/// A city's buildings, streets and lots (world/city.rs).
struct City;

impl ColumnLayer for City {
    fn near(&self, w: &World, a: Area) -> Vec<u32> {
        w.city.near(a.x0, a.z0, a.x1, a.z1)
    }

    fn widen(&self, w: &World, items: &[u32], lo: &mut f32, hi: &mut f32) {
        let (clo, chi) = w.city.y_range(items);
        *lo = lo.min(clo);
        *hi = hi.max(chi);
    }

    fn draw(&self, w: &World, items: &[u32], c: &mut Chunk) -> bool {
        let info = c.info;
        city::draw(&w.city, items, &mut c.v[..], c.o, c.vsize, PAD, PADY, pidx, |px, pz| info[pz * PAD + px].h)
    }
}

/// Ribbons: roads, walls, hedges and rails along a line (world/route).
struct Ribbons;

impl ColumnLayer for Ribbons {
    fn near(&self, w: &World, a: Area) -> Vec<u32> {
        w.ribbons.near(a.x0, a.z0, a.x1, a.z1)
    }

    fn widen(&self, w: &World, items: &[u32], lo: &mut f32, hi: &mut f32) {
        let (rlo, rhi, follow) = w.ribbons.y_range(items);
        *lo = lo.min(rlo);
        *hi = hi.max(rhi).max(*hi + follow);
    }

    fn draw(&self, w: &World, items: &[u32], c: &mut Chunk) -> bool {
        let info = c.info;
        route::ribbon::draw(&w.ribbons, items, &mut c.v[..], c.o, c.vsize, PAD, PADY, pidx, |px, pz| info[pz * PAD + px].h)
    }

    /// The headroom the ribbons kept clear of the trees is plain air again.
    fn after_trees(&self, _items: &[u32], v: &mut [Mat; PAD3]) {
        for m in v.iter_mut() {
            if *m == material::KEEP_AIR {
                *m = AIR;
            }
        }
    }
}

/// Skeletons (event `skeleton`): bones standing over or buried under the
/// ground.
struct Bones;

impl ColumnLayer for Bones {
    fn near(&self, w: &World, a: Area) -> Vec<u32> {
        if w.bones.is_empty() {
            return Vec::new();
        }
        w.bones.near(a.x0, a.z0, a.x1, a.z1).0
    }

    fn widen(&self, w: &World, items: &[u32], lo: &mut f32, hi: &mut f32) {
        let (blo, bhi) = w.bones.y_range(items);
        *lo = lo.min(blo);
        *hi = hi.max(bhi);
    }

    fn draw(&self, w: &World, items: &[u32], c: &mut Chunk) -> bool {
        w.bones.draw(items, &mut c.v[..], c.o, c.vsize, PAD, PADY, pidx, c.sea)
    }
}
