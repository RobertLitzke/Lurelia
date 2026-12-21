//! Full-detail voxel data near the player, for physics, ray casts and edits.
//! Coarser levels of detail are never stored: they are generated, meshed and dropped.

use crate::world::material::Mat;
use super::gen::{cidx, pidx, CHUNK3, M, MY, PAD, PAD3, PADY};
use super::material::{AIR, STONE};
use crate::util::FxHashMap as HashMap;

/// Materials bodies move through: thin growth such as vines, and herb
/// markers, which are drawn only as sprites.
#[inline]
pub fn passable(m: Mat) -> bool {
    super::matlib::passable(m) || crate::mesh::sprites::marker(m)
}

/// How a voxel behaves for something moving through it. Every body, ride
/// and creature asks this rather than reading materials itself.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cell {
    /// Air, or unloaded space above the world.
    Open,
    /// Vines and herb markers: nothing collides with them.
    Passable,
    /// Leaves and needles: the player stands on them; animals on foot
    /// (`physics::hits_firm`) and the bike brush through.
    Foliage,
    /// Water drawn as voxels: a filled pool in an imported map. A swimmer
    /// passes through it (`physics::hits_wet`); everything else -- walkers,
    /// the bike, a lift -- stands on it as it always did.
    Water,
    /// Everything else, and unloaded space inside the world (so nothing
    /// falls out while it streams in).
    Solid,
}

/// A ray's first hit: the voxel, the open voxel before it, the distance in
/// metres, the face it entered through and its material. Part of the query
/// API for modes; digging uses only the voxels so far.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct Hit {
    pub voxel: [i32; 3],
    pub prev: [i32; 3],
    pub t: f32,
    pub normal: glam::Vec3,
    pub mat: Mat,
}

pub enum Voxels {
    Uniform(Mat),
    Data(Box<[Mat; CHUNK3]>),
}

impl Voxels {
    pub fn from_padded(p: &[Mat; PAD3]) -> Voxels {
        let first = p[pidx(M, MY, M)];
        let uniform = (0..32).all(|y| {
            (0..32).all(|z| {
                let s = pidx(M, y + MY, z + M);
                p[s..s + 32].iter().all(|&m| m == first)
            })
        });
        if uniform {
            return Voxels::Uniform(first);
        }
        let mut data: Box<[Mat; CHUNK3]> = vec![0 as Mat; CHUNK3].into_boxed_slice().try_into().unwrap();
        for y in 0..32 {
            for z in 0..32 {
                let src = pidx(M, y + MY, z + M);
                let dst = cidx(0, y, z);
                data[dst..dst + 32].copy_from_slice(&p[src..src + 32]);
            }
        }
        Voxels::Data(data)
    }

    #[inline]
    pub fn get(&self, x: usize, y: usize, z: usize) -> Mat {
        match self {
            Voxels::Uniform(m) => *m,
            Voxels::Data(d) => d[cidx(x, y, z)],
        }
    }
}

/// The generated ground height of a full-detail voxel column, in voxels.
pub type GroundFn = std::sync::Arc<dyn Fn(i32, i32) -> f32 + Send + Sync>;
/// A column's deck surface nearest a height, voxels (`Store::decks`).
pub type DeckFn = std::sync::Arc<dyn Fn(i32, i32, f32) -> Option<f32> + Send + Sync>;

#[derive(Default)]
pub struct Store {
    pub chunks: HashMap<(i32, i32, i32), Voxels>,
    /// The generator's ground heights, so feet and wheels follow gentle slopes
    /// exactly (see `mesh::ground_height_h`). Set by the streamer.
    pub ground: Option<GroundFn>,
    /// The true heights of a circuit's decks (`Fields::deck_tops`), so a
    /// wheel rolls a sloping deck as smoothly as the ground. Set by the
    /// streamer.
    pub decks: Option<DeckFn>,
    /// The world's height in voxels; unloaded space below it counts as solid
    /// and space above it as open. 0 means 512 (128 m), which tests use.
    pub height_vox: i32,
    /// The world's width in voxels: it runs from 0 to this in x and z, and
    /// nothing outside ever streams in. 0 means no edge, which tests use.
    pub world_vox: i32,
    /// Moving platforms, as the boxes they stand in right now
    /// (platforms.rs). Not in the chunks, because a chunk that changed
    /// has to be remeshed and a lift changes every frame; so this is a short
    /// list that every voxel read consults, and it is empty in a world
    /// without them. The mesher reads the chunks directly and never sees
    /// these: a platform is drawn as a model, not as terrain.
    pub platforms: Vec<Slab>,
    /// `platforms` by the chunks each one's box reaches into (`index_platforms`),
    /// so a read away from every platform costs one lookup rather than a scan
    /// of them all: a world with a hundred and eighty doors read every voxel
    /// against every door. None scans the list, for a store whose
    /// `platforms` were set without indexing (tests).
    pub plate_index: Option<HashMap<(i32, i32, i32), Vec<u16>>>,
    /// How hard this world pulls and which way (world/gravity.rs). It is
    /// here because everything that falls is already handed the store.
    pub gravity: crate::world::gravity::Gravity,
}

/// A moving platform's box, in voxel coordinates (`hi` is past the end), and
/// the material it is solid as. `platforms.rs` owns these and rewrites
/// the list every step.
///
/// Two boxes, because two kinds of thing ask. A voxel read (a shot, the nav
/// graph, a creature's feet) gets the cells wholly inside the plate. A body
/// box (`physics::hits`) gets the plate exactly where it is drawn, `lo_m` to
/// `hi_m` in metres: a plate in flight is between voxels nearly all the
/// time, and a rider colliding with the voxel copy of it lands up to a
/// quarter metre below the deck it can see, is set back on the deck, falls
/// again, and rides the lift as a judder.
#[derive(Clone, Copy, Debug)]
pub struct Slab {
    pub lo: [i32; 3],
    pub hi: [i32; 3],
    pub mat: Mat,
    pub lo_m: glam::Vec3,
    pub hi_m: glam::Vec3,
}

impl Slab {
    #[inline]
    pub fn holds(&self, x: i32, y: i32, z: i32) -> bool {
        x >= self.lo[0] && x < self.hi[0] && y >= self.lo[1] && y < self.hi[1] && z >= self.lo[2] && z < self.hi[2]
    }

    /// Does the box `lo`..`hi`, metres, overlap the plate by more than `tol`
    /// on every axis? Touching is not overlapping: a rider's feet sit
    /// exactly on the deck.
    #[inline]
    pub fn meets(&self, lo: glam::Vec3, hi: glam::Vec3, tol: f32) -> bool {
        hi.x > self.lo_m.x + tol && lo.x < self.hi_m.x - tol && hi.y > self.lo_m.y + tol && lo.y < self.hi_m.y - tol && hi.z > self.lo_m.z + tol && lo.z < self.hi_m.z - tol
    }
}

impl Store {
    /// The world's height in voxels.
    #[inline]
    pub fn top_vox(&self) -> i32 {
        if self.height_vox > 0 {
            self.height_vox
        } else {
            512
        }
    }

    /// The world's height in metres.
    pub fn top_m(&self) -> f32 {
        self.top_vox() as f32 * 0.25
    }

    /// The highest non-air voxel at or below `from_vy` in column (x, z), and its
    /// material. None if nothing is there or a chunk on the way isn't loaded.
    /// Chunks of uniform air are skipped whole.
    pub fn top_below(&self, x: i32, z: i32, from_vy: i32) -> Option<(i32, Mat)> {
        let mut vy = from_vy.min(self.top_vox() - 1);
        while vy >= 0 {
            let c = self.chunks.get(&(x >> 5, vy >> 5, z >> 5))?;
            if let Voxels::Uniform(AIR) = c {
                vy = (vy & !31) - 1;
                continue;
            }
            let m = c.get((x & 31) as usize, (vy & 31) as usize, (z & 31) as usize);
            if m != AIR {
                return Some((vy, m));
            }
            vy -= 1;
        }
        None
    }

    /// Generated ground height of voxel column (x, z) in voxels, when known.
    pub fn ground_vox(&self, x: i32, z: i32) -> Option<f32> {
        self.ground.as_ref().map(|g| g(x, z))
    }

    /// The true height, voxels, of the surface of column (x, z) whose top
    /// voxel row is `s`: a deck's or a tunnel floor's laid there
    /// (`Fields::deck_tops`), otherwise the generated ground's where that
    /// is the surface, when known. The laid surface comes first: at a
    /// tunnel's mouth it is laid over the land, and the land's height can
    /// be half a voxel off it.
    pub fn surface_vox(&self, x: i32, z: i32, s: f32) -> Option<f32> {
        if let Some(d) = self.decks.as_ref().and_then(|d| d(x, z, s)) {
            return Some(d);
        }
        self.ground_vox(x, z).filter(|g| (s - g).abs() <= 0.55)
    }

    /// The material of the platform standing over a voxel, if one is.
    #[inline]
    fn platform_at(&self, x: i32, y: i32, z: i32) -> Option<Mat> {
        match &self.plate_index {
            Some(ix) => ix.get(&(x >> 5, y >> 5, z >> 5))?.iter().filter_map(|&i| self.platforms.get(i as usize)).find(|s| s.holds(x, y, z)).map(|s| s.mat),
            None => self.platforms.iter().find(|s| s.holds(x, y, z)).map(|s| s.mat),
        }
    }

    /// Index `platforms` by chunk (`plate_index`). Whoever rewrites
    /// `platforms` calls this after.
    pub fn index_platforms(&mut self) {
        let mut ix: HashMap<(i32, i32, i32), Vec<u16>> = self.plate_index.take().unwrap_or_default();
        ix.clear();
        for (i, s) in self.platforms.iter().enumerate() {
            let (lo, hi) = Self::plate_chunks(s);
            for cy in lo[1]..=hi[1] {
                for cz in lo[2]..=hi[2] {
                    for cx in lo[0]..=hi[0] {
                        ix.entry((cx, cy, cz)).or_default().push(i as u16);
                    }
                }
            }
        }
        self.plate_index = Some(ix);
    }

    /// The chunks a platform's boxes reach into, both ends inclusive: its
    /// cells and its exact box in metres.
    fn plate_chunks(s: &Slab) -> ([i32; 3], [i32; 3]) {
        let v = super::gen::VOXEL;
        let lo_m = (s.lo_m / v).floor();
        let hi_m = (s.hi_m / v).floor();
        let lo = [0, 1, 2].map(|a| s.lo[a].min(lo_m[a] as i32) >> 5);
        let hi = [0, 1, 2].map(|a| (s.hi[a] - 1).max(hi_m[a] as i32).max(s.lo[a]) >> 5);
        (lo, hi)
    }

    /// Could a platform meet the box `lo`..`hi`, metres? False only when
    /// none reaches into any chunk the box does, so a body far from every
    /// platform skips testing them one by one.
    pub fn plates_near(&self, lo: glam::Vec3, hi: glam::Vec3) -> bool {
        if self.platforms.is_empty() {
            return false;
        }
        let Some(ix) = &self.plate_index else { return true };
        let v = super::gen::VOXEL;
        let c = |m: glam::Vec3| -> glam::IVec3 { (m / v).floor().as_ivec3() >> glam::IVec3::splat(5) };
        let (a, b) = (c(lo.min(hi)), c(hi.max(lo)));
        // A box bigger than a few chunks each way: not worth walking.
        if (b - a).max_element() > 4 {
            return true;
        }
        (a.y..=b.y).any(|cy| (a.z..=b.z).any(|cz| (a.x..=b.x).any(|cx| ix.contains_key(&(cx, cy, cz)))))
    }

    #[inline]
    pub fn get(&self, x: i32, y: i32, z: i32) -> Option<Mat> {
        if !self.platforms.is_empty() {
            if let Some(m) = self.platform_at(x, y, z) {
                return Some(m);
            }
        }
        let k = (x >> 5, y >> 5, z >> 5);
        self.chunks.get(&k).map(|c| c.get((x & 31) as usize, (y & 31) as usize, (z & 31) as usize))
    }

    /// How voxel (x, y, z) behaves for movement (see `Cell`).
    #[inline]
    pub fn cell(&self, x: i32, y: i32, z: i32) -> Cell {
        if y < 0 {
            return Cell::Solid;
        }
        self.cell_of(y, self.get(x, y, z))
    }

    /// How a voxel at height `y` holding `m` (None: not loaded) behaves.
    #[inline]
    pub fn cell_of(&self, y: i32, m: Option<Mat>) -> Cell {
        match m {
            None if y < self.top_vox() => Cell::Solid,
            None | Some(AIR) => Cell::Open,
            Some(m) if passable(m) => Cell::Passable,
            Some(m) if super::matlib::has(m, super::matlib::flag::WATER) => Cell::Water,
            Some(m) if super::matlib::has(m, super::matlib::flag::FOLIAGE) => Cell::Foliage,
            Some(_) => Cell::Solid,
        }
    }

    /// Solid for a body on foot: everything but open and passable voxels.
    /// Water is in it -- a body that cannot swim stands on a pool rather
    /// than sinking into it. `physics::hits_wet` is the swimmer's answer.
    #[inline]
    pub fn solid(&self, x: i32, y: i32, z: i32) -> bool {
        matches!(self.cell(x, y, z), Cell::Solid | Cell::Foliage | Cell::Water)
    }

    /// Is voxel (x, y, z) a slab, solid in its lower half only
    /// (`matlib::slab`)? Physics stands a body on its middle.
    #[inline]
    pub fn slab(&self, x: i32, y: i32, z: i32) -> bool {
        self.get(x, y, z).is_some_and(super::matlib::slab)
    }

    pub fn loaded(&self, x: i32, y: i32, z: i32) -> bool {
        self.chunks.contains_key(&(x >> 5, y >> 5, z >> 5))
    }

    /// Whether voxel column (x, z) is past the world's edge, where nothing
    /// will ever load.
    pub fn outside(&self, x: i32, z: i32) -> bool {
        self.world_vox > 0 && (x < 0 || z < 0 || x >= self.world_vox || z >= self.world_vox)
    }

    /// Set one voxel; returns false if its chunk isn't loaded.
    pub fn set(&mut self, x: i32, y: i32, z: i32, m: Mat) -> bool {
        let k = (x >> 5, y >> 5, z >> 5);
        let Some(c) = self.chunks.get_mut(&k) else {
            return false;
        };
        let (lx, ly, lz) = ((x & 31) as usize, (y & 31) as usize, (z & 31) as usize);
        if let Voxels::Uniform(u) = c {
            if *u == m {
                return true;
            }
            let d: Box<[Mat; CHUNK3]> = vec![*u; CHUNK3].into_boxed_slice().try_into().unwrap();
            *c = Voxels::Data(d);
        }
        if let Voxels::Data(d) = c {
            d[cidx(lx, ly, lz)] = m;
        }
        true
    }

    /// Insert a full-detail column: generated chunks plus uniform fill above and below.
    pub fn insert_column(&mut self, cx: i32, cz: i32, count: i32, solid_below: i32, chunks: Vec<(i32, Voxels)>) {
        for cy in 0..count {
            let fill = if cy < solid_below { STONE } else { AIR };
            self.chunks.insert((cx, cy, cz), Voxels::Uniform(fill));
        }
        for (cy, v) in chunks {
            self.chunks.insert((cx, cy, cz), v);
        }
    }

    /// Chunks held as full voxel arrays and as one material (uniform).
    pub fn census(&self) -> (usize, usize) {
        let data = self.chunks.values().filter(|v| matches!(v, Voxels::Data(_))).count();
        (data, self.chunks.len() - data)
    }

    /// Remove a column's chunks, handing their voxels to `out` rather than
    /// freeing them here (see stream.rs `free_later`).
    pub fn take_column(&mut self, cx: i32, cz: i32, count: i32, out: &mut Vec<Voxels>) {
        for cy in 0..count {
            if let Some(v) = self.chunks.remove(&(cx, cy, cz)) {
                out.push(v);
            }
        }
    }

    /// Padded copy of a chunk and its neighbours' borders, for remeshing after an edit.
    /// Missing neighbours read as air.
    /// The 27 chunks around this one are looked up once and copied a row at a time.
    pub fn padded(&self, cx: i32, cy: i32, cz: i32) -> Box<[Mat; PAD3]> {
        const _: () = assert!(M <= 32 && MY <= 32, "padding reaches past the next chunk");
        let mut out: Box<[Mat; PAD3]> = vec![AIR; PAD3].into_boxed_slice().try_into().unwrap();
        let mut near: [[[Option<&Voxels>; 3]; 3]; 3] = [[[None; 3]; 3]; 3];
        for (dy, plane) in near.iter_mut().enumerate() {
            for (dz, row) in plane.iter_mut().enumerate() {
                for (dx, c) in row.iter_mut().enumerate() {
                    *c = self.chunks.get(&(cx + dx as i32 - 1, cy + dy as i32 - 1, cz + dz as i32 - 1));
                }
            }
        }
        // Padded x runs split into the parts that fall in the chunks at dx = -1, 0, +1.
        let runs = [(0usize, M, 32 - M), (M, 32, 0), (M + 32, M, 0)];
        for py in 0..PADY {
            let y = py as i32 - MY as i32;
            let (dy, ly) = ((y.div_euclid(32) + 1) as usize, y.rem_euclid(32) as usize);
            for pz in 0..PAD {
                let z = pz as i32 - M as i32;
                let (dz, lz) = ((z.div_euclid(32) + 1) as usize, z.rem_euclid(32) as usize);
                for (dx, &(p0, len, lx0)) in runs.iter().enumerate() {
                    let dst = pidx(p0, py, pz);
                    match near[dy][dz][dx] {
                        None => {}
                        Some(Voxels::Uniform(m)) => out[dst..dst + len].fill(*m),
                        Some(Voxels::Data(d)) => {
                            let src = cidx(lx0, ly, lz);
                            out[dst..dst + len].copy_from_slice(&d[src..src + len]);
                        }
                    }
                }
            }
        }
        out
    }

    /// Step through voxels along a ray (metres in, voxel coordinates out). Returns the
    /// first solid voxel and the empty voxel just before it.
    pub fn raycast(&self, origin: glam::Vec3, dir: glam::Vec3, max_m: f32) -> Option<([i32; 3], [i32; 3])> {
        self.ray(origin, dir, max_m, |m| m != AIR).map(|h| (h.voxel, h.prev))
    }

    /// Step along a ray (metres) to the first loaded voxel whose material
    /// `stop` accepts, within `max_m`.
    pub fn ray(&self, origin: glam::Vec3, dir: glam::Vec3, max_m: f32, stop: impl Fn(Mat) -> bool) -> Option<Hit> {
        let o = origin * 4.0;
        let d = dir.normalize_or_zero();
        if d == glam::Vec3::ZERO {
            return None;
        }
        let mut cell = [o.x.floor() as i32, o.y.floor() as i32, o.z.floor() as i32];
        let step = [d.x.signum() as i32, d.y.signum() as i32, d.z.signum() as i32];
        let inv = [1.0 / d.x.abs().max(1e-9), 1.0 / d.y.abs().max(1e-9), 1.0 / d.z.abs().max(1e-9)];
        let oa = [o.x, o.y, o.z];
        let da = [d.x, d.y, d.z];
        let mut tmax = [0.0f32; 3];
        for a in 0..3 {
            let next = if da[a] > 0.0 { cell[a] as f32 + 1.0 - oa[a] } else { oa[a] - cell[a] as f32 };
            tmax[a] = next * inv[a];
        }
        let mut prev = cell;
        let max_t = max_m * 4.0;
        // The axis of the last step and the distance to it, for the hit face.
        let (mut axis, mut t) = (usize::MAX, 0.0);
        loop {
            if let Some(m) = self.get(cell[0], cell[1], cell[2]) {
                if stop(m) {
                    let mut normal = glam::Vec3::ZERO;
                    if axis < 3 {
                        normal[axis] = -step[axis] as f32;
                    }
                    return Some(Hit {
                        voxel: cell,
                        prev,
                        t: t / 4.0,
                        normal,
                        mat: m,
                    });
                }
            }
            let a = if tmax[0] < tmax[1] {
                if tmax[0] < tmax[2] {
                    0
                } else {
                    2
                }
            } else if tmax[1] < tmax[2] {
                1
            } else {
                2
            };
            if tmax[a] > max_t {
                return None;
            }
            prev = cell;
            cell[a] += step[a];
            (axis, t) = (a, tmax[a]);
            tmax[a] += inv[a];
        }
    }
}


/// Reading voxels for movement: the store itself, or a `Window` copied out
/// of it. Physics that reads the same few thousand voxels many times a step
/// (a car's wheels) takes either.
pub trait VoxelRead {
    fn get(&self, x: i32, y: i32, z: i32) -> Option<Mat>;
    fn store(&self) -> &Store;
    /// How voxel (x, y, z) behaves for movement (see `Cell`).
    #[inline]
    fn cell(&self, x: i32, y: i32, z: i32) -> Cell {
        if y < 0 {
            return Cell::Solid;
        }
        self.store().cell_of(y, self.get(x, y, z))
    }
    #[inline]
    fn ground_vox(&self, x: i32, z: i32) -> Option<f32> {
        self.store().ground_vox(x, z)
    }
    /// `Store::surface_vox`.
    #[inline]
    fn surface_vox(&self, x: i32, z: i32, s: f32) -> Option<f32> {
        self.store().surface_vox(x, z, s)
    }
    /// The drawn ground's height under (x, z) near y, all in voxels
    /// (`mesh::ground_height_h`).
    fn ground_height(&self, x: f32, z: f32, y: f32) -> Option<f32> {
        let at = |x: isize, y: isize, z: isize| self.get(x as i32, y as i32, z as i32).unwrap_or(AIR);
        crate::mesh::ground_height_h(at, |x, z, s| self.surface_vox(x as i32, z as i32, s as f32), x, z, y)
    }
}

impl VoxelRead for Store {
    #[inline]
    fn get(&self, x: i32, y: i32, z: i32) -> Option<Mat> {
        Store::get(self, x, y, z)
    }
    #[inline]
    fn store(&self) -> &Store {
        self
    }
}

/// A box of the store's voxels copied into one flat array, so reading one
/// is an index rather than a hash lookup. Reads outside the box, and inside
/// it where a chunk isn't loaded, go to the store, so a window answers
/// exactly as the store does and its size only decides how fast. It is
/// left empty where there are moving platforms, which the chunks don't hold.
pub struct Window<'a> {
    store: &'a Store,
    lo: [i32; 3],
    dim: [u32; 3],
    vox: Vec<Mat>,
    /// Chunks in the box that aren't loaded.
    missing: Vec<(i32, i32, i32)>,
    /// The drawn ground's corners worked out so far, per lattice point of
    /// the box's columns: the surface height they are for, and the offset.
    /// Neighbouring ground samples share most of their corners, and each
    /// corner reads sixteen columns.
    corners: std::cell::RefCell<Vec<(i32, f32)>>,
}

/// A `Window`'s buffers, kept for the next one.
#[derive(Default)]
pub struct WindowBuf {
    vox: Vec<Mat>,
    corners: Vec<(i32, f32)>,
}

/// A corner not yet worked out.
const NO_CORNER: i32 = i32::MIN;

impl<'a> Window<'a> {
    /// The voxels from `lo` to `hi` inclusive, copied into `buf`, which is
    /// reused: `into_buf` hands it back.
    pub fn new(store: &'a Store, lo: [i32; 3], hi: [i32; 3], bufs: WindowBuf) -> Self {
        let WindowBuf { vox: mut buf, mut corners } = bufs;
        buf.clear();
        corners.clear();
        let mut w = Window { store, lo, dim: [0; 3], vox: Vec::new(), missing: Vec::new(), corners: Default::default() };
        // Only a platform in the box itself keeps it from being copied: the
        // copy is the chunks, which never hold one.
        let plate_in = store.platforms.iter().any(|s| (0..3).all(|a| s.lo[a] <= hi[a] && s.hi[a] > lo[a]));
        if plate_in || (0..3).any(|a| hi[a] < lo[a]) {
            w.vox = buf;
            w.corners = corners.into();
            return w;
        }
        let dim = [0, 1, 2].map(|a| (hi[a] - lo[a] + 1) as usize);
        buf.resize(dim[0] * dim[1] * dim[2], AIR);
        for cy in lo[1] >> 5..=hi[1] >> 5 {
            for cz in lo[2] >> 5..=hi[2] >> 5 {
                for cx in lo[0] >> 5..=hi[0] >> 5 {
                    let Some(c) = store.chunks.get(&(cx, cy, cz)) else {
                        w.missing.push((cx, cy, cz));
                        continue;
                    };
                    // This chunk's part of the box, a row along x at a time.
                    let (x0, x1) = ((cx << 5).max(lo[0]), ((cx << 5) + 31).min(hi[0]));
                    let n = (x1 - x0 + 1) as usize;
                    for y in (cy << 5).max(lo[1])..=((cy << 5) + 31).min(hi[1]) {
                        for z in (cz << 5).max(lo[2])..=((cz << 5) + 31).min(hi[2]) {
                            let i = ((y - lo[1]) as usize * dim[2] + (z - lo[2]) as usize) * dim[0] + (x0 - lo[0]) as usize;
                            let row = &mut buf[i..i + n];
                            match c {
                                Voxels::Uniform(m) => row.fill(*m),
                                Voxels::Data(d) => {
                                    let s = cidx((x0 & 31) as usize, (y & 31) as usize, (z & 31) as usize);
                                    row.copy_from_slice(&d[s..s + n]);
                                }
                            }
                        }
                    }
                }
            }
        }
        w.dim = dim.map(|d| d as u32);
        w.vox = buf;
        corners.resize(dim[0] * dim[2], (NO_CORNER, 0.0));
        w.corners = corners.into();
        w
    }

    /// Water in the window read as air: for a vehicle that wades (a kart in
    /// a ford), whose wheels and chassis go through water voxels to the bed.
    pub fn dry(&mut self) {
        for v in &mut self.vox {
            if *v != AIR && super::matlib::has(*v, super::matlib::flag::WATER) {
                *v = AIR;
            }
        }
    }

    /// The buffers, for the next window.
    pub fn into_buf(self) -> WindowBuf {
        WindowBuf { vox: self.vox, corners: self.corners.into_inner() }
    }
}

impl VoxelRead for Window<'_> {
    #[inline]
    fn get(&self, x: i32, y: i32, z: i32) -> Option<Mat> {
        let (i, j, k) = (x.wrapping_sub(self.lo[0]) as u32, y.wrapping_sub(self.lo[1]) as u32, z.wrapping_sub(self.lo[2]) as u32);
        if i < self.dim[0] && j < self.dim[1] && k < self.dim[2] && (self.missing.is_empty() || !self.missing.contains(&(x >> 5, y >> 5, z >> 5))) {
            return Some(self.vox[(j as usize * self.dim[2] as usize + k as usize) * self.dim[0] as usize + i as usize]);
        }
        self.store.get(x, y, z)
    }
    #[inline]
    fn store(&self) -> &Store {
        self.store
    }
    fn ground_height(&self, x: f32, z: f32, y: f32) -> Option<f32> {
        let at = |x: isize, y: isize, z: isize| self.get(x as i32, y as i32, z as i32).unwrap_or(AIR);
        let colh = |x: isize, z: isize, s: isize| self.surface_vox(x as i32, z as i32, s as f32);
        let corner = |px: isize, pz: isize, t: isize| {
            let (i, k) = ((px as i32).wrapping_sub(self.lo[0]) as u32, (pz as i32).wrapping_sub(self.lo[2]) as u32);
            if i >= self.dim[0] || k >= self.dim[2] {
                return crate::mesh::ground_corner(&at, &colh, px, pz, t);
            }
            let slot = k as usize * self.dim[0] as usize + i as usize;
            let (mt, v) = self.corners.borrow()[slot];
            if mt == t as i32 {
                return v;
            }
            let v = crate::mesh::ground_corner(&at, &colh, px, pz, t);
            self.corners.borrow_mut()[slot] = (t as i32, v);
            v
        };
        crate::mesh::ground_height_with(&at, corner, x, z, y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ray reports the voxel it hit, how far away, and the face it entered.
    #[test]
    fn ray_reports_distance_and_face() {
        let mut s = Store::default();
        s.chunks.insert((0, 0, 0), Voxels::Uniform(AIR));
        s.set(10, 4, 3, STONE);
        // From x = 1 m (voxel 4) toward +x: enters voxel 10 through its -x face, 1.5 m on.
        let h = s.ray(glam::Vec3::new(1.0, 1.1, 0.8), glam::Vec3::X, 10.0, |m| m != AIR).unwrap();
        assert_eq!(h.voxel, [10, 4, 3]);
        assert_eq!(h.prev, [9, 4, 3]);
        assert!((h.t - 1.5).abs() < 1e-4, "t = {}", h.t);
        assert_eq!(h.normal, glam::Vec3::NEG_X);
        assert_eq!(h.mat, STONE);
        assert_eq!(s.cell(10, 4, 3), Cell::Solid);
        assert_eq!(s.cell(11, 4, 3), Cell::Open);
        assert_eq!(s.cell(40, 4, 3), Cell::Solid, "unloaded inside the world");
    }

    /// The row-copying padded() matches reading every voxel with get().
    #[test]
    fn padded_matches_voxel_reads() {
        let mut s = Store::default();
        let mut seed = 12345u32;
        for cy in -1..=2 {
            for cz in 2..=4 {
                for cx in -2..=0 {
                    if (cx + cy + cz) % 3 == 0 {
                        s.chunks.insert((cx, cy, cz), Voxels::Uniform(7));
                        continue;
                    }
                    let mut d: Box<[Mat; CHUNK3]> = vec![0 as Mat; CHUNK3].into_boxed_slice().try_into().unwrap();
                    for v in d.iter_mut() {
                        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        *v = (seed >> 27) as Mat;
                    }
                    s.chunks.insert((cx, cy, cz), Voxels::Data(d));
                }
            }
        }
        s.chunks.remove(&(0, 2, 4));
        let p = s.padded(-1, 1, 3);
        let (bx, by, bz) = (-32 - M as i32, 32 - MY as i32, 96 - M as i32);
        for py in 0..PADY {
            for pz in 0..PAD {
                for px in 0..PAD {
                    let want = s.get(bx + px as i32, by + py as i32, bz + pz as i32).unwrap_or(AIR);
                    assert_eq!(p[pidx(px, py, pz)], want, "at {px},{py},{pz}");
                }
            }
        }
    }

    /// top_below finds the ground under uniform air chunks, stops at an
    /// unloaded chunk, and respects the world height.
    #[test]
    fn top_below_skips_air_and_respects_height() {
        let mut s = Store { height_vox: 640, ..Store::default() };
        for cy in 0..20 {
            s.chunks.insert((0, cy, 0), Voxels::Uniform(if cy < 2 { STONE } else { AIR }));
        }
        assert_eq!(s.top_below(3, 3, 10_000), Some((63, STONE)));
        s.set(3, 300, 3, STONE);
        assert_eq!(s.top_below(3, 3, 639), Some((300, STONE)));
        assert_eq!(s.top_below(4, 3, 639), Some((63, STONE)));
        // Above 128 m but inside a 160 m world, unloaded space is solid.
        assert!(s.solid(40, 600, 40));
        assert!(!s.solid(40, 640, 40));
        s.chunks.remove(&(0, 1, 0));
        assert_eq!(s.top_below(4, 3, 639), None);
    }
}
