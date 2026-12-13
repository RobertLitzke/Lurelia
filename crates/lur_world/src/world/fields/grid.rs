//! `Fields`, the one metre grid a world's height, rock layers, biome and water
//! are held on, with the buried layers and the distance transform it uses.

use super::*;

/// A buried band: material, depth of its top below the surface, thickness,
/// both in `LAYER_STEP`s. Only the top `BURIED_LIMIT` metres are kept: the
/// game is not about mining, so anything deeper is plain
/// rock. Packed this way a cell's layers take 9 bytes instead of 36, which on
/// a 1 km world is 27 MB less (61 MB on Redrock's 1.5 km).
#[derive(Clone, Copy, Default, Debug, serde::Serialize, serde::Deserialize)]
pub struct Layer {
    pub mat: Mat,
    depth: u8,
    thick: u8,
}

/// What runs over a cell (`Fields::water`). Kept as one byte, the codes it
/// has always had, so the build cache reads it as before.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
#[repr(u8)]
pub enum Water {
    #[default]
    None = 0,
    /// A river or lake.
    Open = 1,
    /// An old river bed (`avulsion`).
    Bed = 2,
    /// A path, road or track.
    Path = 3,
}

impl Water {
    pub fn from_code(c: u8) -> Water {
        match c {
            1 => Water::Open,
            2 => Water::Bed,
            3 => Water::Path,
            _ => Water::None,
        }
    }
}

impl serde::Serialize for Water {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_u8(*self as u8)
    }
}

impl<'de> serde::Deserialize<'de> for Water {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Water, D::Error> {
        u8::deserialize(d).map(Water::from_code)
    }
}

/// Depth below the surface past which nothing is kept or dug (metres).
pub const BURIED_LIMIT: f32 = 3.0;

const LAYER_STEP: f32 = 0.02;

impl Layer {
    /// A layer from metres, cut off at `BURIED_LIMIT`; None if nothing is left.
    pub fn new(mat: Mat, depth: f32, thick: f32) -> Option<Self> {
        let top = depth.max(0.0);
        let bottom = (depth + thick).min(BURIED_LIMIT);
        if mat == 0 || bottom <= top {
            return None;
        }
        let d = (top / LAYER_STEP).round() as u8;
        let t = ((bottom - top) / LAYER_STEP).round().max(1.0) as u8;
        Some(Self { mat, depth: d, thick: t })
    }
    pub fn depth(&self) -> f32 {
        self.depth as f32 * LAYER_STEP
    }
    pub fn thick(&self) -> f32 {
        self.thick as f32 * LAYER_STEP
    }
}

pub const MAX_LAYERS: usize = 3;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Fields {
    pub n: usize,
    pub size: f32,
    pub sea: f32,
    pub h: Vec<f32>,
    pub cliff: Vec<f32>,
    pub moist: Vec<f32>,
    /// Year of the last fire, or i32::MIN.
    pub burn_year: Vec<i32>,
    /// Strangeness, 0 to 1 (the `impact` and `bloom` events): read as the
    /// `bloom` realm's overlay when the site fields are built
    /// (`realm_map`), and directly by the biome rules and plant placement.
    pub strange: Vec<f32>,
    /// `realm` chronicle events, painted onto the site grid's realm
    /// overlays when it is built (`realm_map::RealmMap`).
    pub realm_paint: Vec<super::realm_map::Paint>,
    /// What runs over each cell: open water, an old bed, a path.
    pub water: Vec<Water>,
    /// Surface material override (0 none): crater glass, river bed, paths.
    pub surface: Vec<Mat>,
    pub layers: Vec<[Layer; MAX_LAYERS]>,
    /// Index into `regions` + 1, or 0.
    pub region: Vec<u8>,
    pub regions: Vec<String>,
    /// Event index + 1 that last changed the cell, or 0.
    pub cause: Vec<u16>,
    /// Structure footprints, so plants avoid them.
    pub occupied: Vec<bool>,
    // Derived after the chronicle runs.
    pub slope: Vec<f32>,
    pub coast_dist: Vec<f32>,
    pub river_dist: Vec<f32>,
    pub biome: Vec<u8>,
    /// River and lake water, sparse (they are a sliver of a world): cell
    /// index -> surface height and current. Set by `settle_water`; covers
    /// the water and a margin of bank, so the drawn surface meets the
    /// ground under it.
    pub inland: HashMap<u32, Wet>,
    /// Cells whose biome the chronicle chose outright (a sea stack's top
    /// carrying the spruce wood of the mainland), by library biome index.
    /// They take it if the world lists that biome, whatever its rules say.
    pub biome_pin: HashMap<u32, u8>,
    /// Waterfalls: where a river drops over a cliff (`settle_water`).
    pub falls: Vec<super::falls::Fall>,
    /// How far the rock beds under each cell have been lifted (m) by folding
    /// (event `reef`): strata are read at height minus this. Empty, all zero,
    /// until an event folds something.
    pub lift: Vec<f32>,
    /// The true surface heights of a circuit's decks, voxels, by voxel
    /// column (`circuit::lay_decks`), more than one where decks pass over
    /// each other. A deck is built of whole voxels, so a sloping one would
    /// otherwise drive as a run of 0.25 m steps; a wheel reads these where
    /// the column's top is one of them (`Store::surface_vox`).
    pub deck_tops: HashMap<(i32, i32), Vec<f32>>,
    /// The tide (world/tide.rs): which cells are open sea and how far it has
    /// fallen now. Off unless the world asks for one (`WorldDef::tide`).
    pub tide: super::tide::Tide,
    /// Surf and swell (world/surf.rs): the shore grid and the swell's waves.
    /// Empty unless the world has surf (`WorldDef::surf`).
    pub shore: super::surf::Shore,
    /// Low water (m): `sea` less the tide's range, or `sea` with no tide.
    /// Set before the rivers settle, which run their channels on down to it.
    pub low_water: f32,
    /// Set by the chronicle while a settlement event runs on water that has
    /// been settled for it: `open_water` then reads the settled water
    /// (`standing_water`) instead of the flagged channel. Never saved.
    #[serde(skip)]
    pub settled: bool,
}

/// Water at least this deep over its cell's ground counts as standing
/// water (`Fields::standing_water`), metres.
pub const WET_DEPTH: f32 = 0.1;

/// River water over one cell.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Wet {
    /// Water surface, metres.
    pub level: f32,
    /// Current, metres a second, in x and z.
    pub flow: [f32; 2],
    /// How far the tide may draw this water down, metres: 0 for a lake, a
    /// river that ends in one, and a river above a waterfall; for a river
    /// running to the sea, its depth less a hand, so it never runs dry
    /// (`Tide::river_fall`).
    pub ebb: f32,
}

impl Fields {
    /// How far the beds under cell `i` were lifted (0 where nothing folded).
    pub fn lift_at(&self, i: usize) -> f32 {
        self.lift.get(i).copied().unwrap_or(0.0)
    }

    /// The lift field, allocated on first use.
    pub fn lift_mut(&mut self) -> &mut Vec<f32> {
        if self.lift.is_empty() {
            self.lift = vec![0.0; self.n * self.n];
        }
        &mut self.lift
    }

    /// Bytes held by the per-cell arrays (not the region names).
    pub fn bytes(&self) -> usize {
        let f = |n: usize, b: usize| n * b;
        f(
            self.h.len() + self.cliff.len() + self.moist.len() + self.strange.len() + self.slope.len() + self.coast_dist.len() + self.river_dist.len(),
            4,
        ) + f(self.burn_year.len(), 4)
            + f(self.water.len() + self.surface.len() + self.region.len() + self.occupied.len() + self.biome.len(), 1)
            + f(self.cause.len(), 2)
            + f(self.layers.len(), std::mem::size_of::<[Layer; MAX_LAYERS]>())
    }

    /// Free the fields only the build reads (burn year, region, cause, slope,
    /// strangeness): over half a gigabyte on a 6.4 km world. The game calls
    /// this; the map and gazetteer tools keep them.
    pub fn drop_build_only(&mut self) {
        self.burn_year = Vec::new();
        self.region = Vec::new();
        self.cause = Vec::new();
        self.slope = Vec::new();
        self.strange = Vec::new();
    }

    pub fn new(size: f32, sea: f32) -> Self {
        let n = (size / CELL).round() as usize;
        let nn = n * n;
        Self {
            n,
            size,
            sea,
            h: vec![sea - 12.0; nn],
            cliff: vec![0.0; nn],
            moist: vec![0.5; nn],
            burn_year: vec![i32::MIN; nn],
            strange: vec![0.0; nn],
            realm_paint: Vec::new(),
            water: vec![Water::None; nn],
            surface: vec![0; nn],
            // Allocated on the first buried layer: cities never lay any, and at
            // 36 bytes a cell it is half the fields of a large world.
            layers: Vec::new(),
            region: vec![0; nn],
            regions: Vec::new(),
            cause: vec![0; nn],
            occupied: vec![false; nn],
            slope: vec![0.0; nn],
            coast_dist: vec![0.0; nn],
            river_dist: vec![1e9; nn],
            biome: vec![0; nn],
            inland: HashMap::default(),
            biome_pin: HashMap::default(),
            falls: Vec::new(),
            lift: Vec::new(),
            deck_tops: HashMap::default(),
            tide: Default::default(),
            shore: Default::default(),
            low_water: sea,
            settled: false,
        }
    }

    /// The level of the water standing over cell `i`, if any: an `inland`
    /// level `WET_DEPTH` or more over its ground, or ground under the sea.
    /// Only means something once the water has settled; before that
    /// `inland` is empty and only the sea counts.
    pub fn standing_water(&self, i: usize) -> Option<f32> {
        let h = self.h[i];
        if let Some(w) = self.inland.get(&(i as u32)) {
            if w.level - h >= WET_DEPTH {
                return Some(w.level);
            }
        }
        (h < self.sea).then_some(self.sea)
    }

    /// The lowest settlement may grade cell `i` to: on settled water
    /// (`settled`), the level of the water whose bank it is (`inland`), or
    /// its own ground if that is lower, so grading never sinks a bank under
    /// the water beside it; else no limit.
    pub fn bank_floor(&self, i: usize) -> f32 {
        if !self.settled {
            return f32::MIN;
        }
        self.inland.get(&(i as u32)).map_or(f32::MIN, |w| w.level.min(self.h[i]))
    }

    /// Whether settlement code takes cell `i` as river or lake: while a
    /// settlement event runs on settled water (`settled`), an `inland` level
    /// `WET_DEPTH` or more over its ground; else the flagged channel as the
    /// events before it carved it (`Water::Open`). The sea is not in it,
    /// as it is not in the flag: callers test for it as they did.
    pub fn open_water(&self, i: usize) -> bool {
        if self.settled {
            self.inland.get(&(i as u32)).is_some_and(|w| w.level - self.h[i] >= WET_DEPTH)
        } else {
            self.water[i] == Water::Open
        }
    }

    /// Cell index of a world point, clamped to the grid.
    #[inline]
    pub fn idx(&self, x: f32, z: f32) -> usize {
        let cx = ((x / CELL) as i32).clamp(0, self.n as i32 - 1) as usize;
        let cz = ((z / CELL) as i32).clamp(0, self.n as i32 - 1) as usize;
        cz * self.n + cx
    }

    #[inline]
    pub fn centre(&self, i: usize) -> Vec2 {
        Vec2::new(((i % self.n) as f32 + 0.5) * CELL, ((i / self.n) as f32 + 0.5) * CELL)
    }

    /// Bilinear sample of a per-cell field.
    pub fn sample(&self, f: &[f32], x: f32, z: f32) -> f32 {
        crate::util::bilinear(f, self.n, x / CELL - 0.5, z / CELL - 0.5)
    }

    pub fn height(&self, x: f32, z: f32) -> f32 {
        self.sample(&self.h, x, z)
    }

    /// River water over the cell at (x, z), if any. The entry may sit below
    /// the ground on the bank margin: ask `river_depth` for whether it is wet.
    pub fn wet(&self, x: f32, z: f32) -> Option<Wet> {
        if x < 0.0 || z < 0.0 || x >= self.size || z >= self.size || self.inland.is_empty() {
            return None;
        }
        self.inland.get(&(self.idx(x, z) as u32)).copied()
    }

    /// River water over the cell at (x, z) as it stands now, the tide drawn
    /// out of it near the sea (`wet` is the water at high tide, which is what
    /// the generator builds against).
    pub fn wet_now(&self, x: f32, z: f32) -> Option<Wet> {
        let mut w = self.wet(x, z)?;
        w.level -= self.tide.river_fall(w.level, self.sea, w.ebb);
        Some(w)
    }

    /// The sea's surface now: high water less what the tide has drawn out.
    pub fn sea_now(&self) -> f32 {
        self.sea - self.tide.drop()
    }

    /// The sea's surface at (x, z) at low water: where a swimmer can stay
    /// whatever the tide does. High water over a hollow the open sea cannot
    /// reach, which never drains.
    pub fn sea_low(&self, x: f32, z: f32) -> f32 {
        if !self.tide.on() || self.basin(x, z) {
            return self.sea;
        }
        self.sea - self.tide.range
    }

    /// The sea's surface at (x, z) now: `sea_now` with the swell on it, or
    /// high water over a hollow the open sea cannot reach.
    pub fn sea_at(&self, x: f32, z: f32) -> f32 {
        if self.basin(x, z) {
            return self.sea;
        }
        let level = self.sea_now();
        level + self.shore.swell_at(x, z, level - self.height(x, z), self.size)
    }

    /// True for ground below the sea's level that the open sea cannot reach
    /// (a hollow, a sunken pan): the water there stays at high water whatever
    /// the tide does. Always false without a tide.
    pub fn basin(&self, x: f32, z: f32) -> bool {
        if !self.tide.on() || x < 0.0 || z < 0.0 || x >= self.size || z >= self.size {
            return false;
        }
        let i = self.idx(x, z);
        self.h[i] < self.sea && !self.tide.ocean(i)
    }

    /// Mark the open sea and start the tide (`WorldDef::tide`), after the
    /// chronicle has given the land its last shape.
    pub fn start_tide(&mut self, range: f32) {
        let ocean = super::tide::ocean_cells(self.n, &self.h, self.sea);
        self.tide = super::tide::Tide::new(range, &ocean);
    }

    /// Per texel of an `m` x `m` grid over the world, 1 where any cell under
    /// it is a `basin`, for the renderer's sea (heightmap g): the open sea is
    /// drawn at the tide's level, a basin at high water.
    pub fn basin_grid(&self, m: usize) -> Vec<f32> {
        let mut out = vec![0.0f32; m * m];
        if !self.tide.on() {
            return out;
        }
        let n = self.n;
        for i in 0..n * n {
            if self.h[i] < self.sea && !self.tide.ocean(i) {
                let (x, z) = (i % n, i / n);
                out[(z * m / n).min(m - 1) * m + (x * m / n).min(m - 1)] = 1.0;
            }
        }
        out
    }

    /// Depth of river water at (x, z) over the bare ground, metres (0 where dry).
    pub fn river_depth(&self, x: f32, z: f32) -> f32 {
        self.wet(x, z).map_or(0.0, |w| (w.level - self.height(x, z)).max(0.0))
    }

    /// The river's current at (x, z), metres a second (zero off rivers).
    pub fn current(&self, x: f32, z: f32) -> Vec2 {
        self.wet(x, z).map_or(Vec2::ZERO, |w| Vec2::from(w.flow))
    }

    /// How much of (x, z) is path (`water` 3), read between the cells.
    pub fn path_share(&self, x: f32, z: f32) -> f32 {
        self.share(x, z, |i| self.water[i] == Water::Path)
    }

    /// Bilinear share (0..1) of occupied cells around a point.
    pub fn occupied_share(&self, x: f32, z: f32) -> f32 {
        self.share(x, z, |i| self.occupied[i])
    }

    /// Bilinear share (0..1) of the cells around a point that pass `is`.
    fn share(&self, x: f32, z: f32, is: impl Fn(usize) -> bool) -> f32 {
        let n = self.n;
        let fx = (x / CELL - 0.5).clamp(0.0, (n - 1) as f32);
        let fz = (z / CELL - 0.5).clamp(0.0, (n - 1) as f32);
        let (x0, z0) = (fx as usize, fz as usize);
        let (x1, z1) = ((x0 + 1).min(n - 1), (z0 + 1).min(n - 1));
        let (tx, tz) = (fx - x0 as f32, fz - z0 as f32);
        let o = |x: usize, z: usize| if is(z * n + x) { 1.0 } else { 0.0 };
        let a = o(x0, z0) * (1.0 - tx) + o(x1, z0) * tx;
        let b = o(x0, z1) * (1.0 - tx) + o(x1, z1) * tx;
        a * (1.0 - tz) + b * tz
    }

    pub fn region_id(&mut self, name: &str) -> u8 {
        if let Some(i) = self.regions.iter().position(|r| r == name) {
            return i as u8 + 1;
        }
        self.regions.push(name.to_string());
        self.regions.len() as u8
    }

    /// Push every buried layer down and add a new one on top (a deposit of
    /// `thick` metres that raises the ground), or a band `depth` below the surface.
    pub fn add_layer(&mut self, i: usize, mat: Mat, depth: f32, thick: f32, raise: bool) {
        if thick <= 0.0 {
            return;
        }
        if self.layers.is_empty() {
            self.layers = vec![[Layer::default(); MAX_LAYERS]; self.n * self.n];
        }
        let ls = &mut self.layers[i];
        if raise {
            for l in ls.iter_mut() {
                if l.mat != 0 {
                    *l = Layer::new(l.mat, l.depth() + thick, l.thick()).unwrap_or_default();
                }
            }
            self.h[i] += thick;
        }
        let Some(new) = Layer::new(mat, depth, thick) else {
            return;
        };
        // Replace the empty or the deepest slot.
        let slot = ls.iter().position(|l| l.mat == 0).unwrap_or_else(|| {
            let mut d = 0;
            for k in 1..MAX_LAYERS {
                if ls[k].depth > ls[d].depth {
                    d = k;
                }
            }
            d
        });
        ls[slot] = new;
    }

    /// Slope, distance to the coast and to flowing water, after the chronicle.
    pub fn derive(&mut self) {
        let n = self.n;
        // Slope is per cell from the heights around it: split by rows.
        let threads = build_threads();
        let rows_per = n.div_ceil(threads).max(1);
        let mut slope = std::mem::take(&mut self.slope);
        slope.clear();
        slope.resize(n * n, 0.0);
        let h = &self.h;
        std::thread::scope(|sc| {
            for (band, out) in slope.chunks_mut(rows_per * n).enumerate() {
                sc.spawn(move || {
                    let at = |x: usize, z: usize| h[z.min(n - 1) * n + x.min(n - 1)];
                    for (k, sl) in out.iter_mut().enumerate() {
                        let (z, x) = (band * rows_per + k / n, k % n);
                        let gx = (at(x + 1, z) - at(x.saturating_sub(1), z)) / (2.0 * CELL);
                        let gz = (at(x, z + 1) - at(x, z.saturating_sub(1))) / (2.0 * CELL);
                        *sl = (gx * gx + gz * gz).sqrt();
                    }
                });
            }
        });
        self.slope = slope;
        // The three distance transforms are sweeps, which cannot be split by
        // rows, but they do not read each other: run them side by side. On a
        // 5.8 km world they are most of this stage.
        let land: Vec<bool> = self.h.iter().map(|&h| h >= self.sea).collect();
        let water = &self.water;
        let (land_ref, (to_sea, to_land, river)) = (&land, {
            let land = &land;
            std::thread::scope(|sc| {
                let a = sc.spawn(move || distance(n, |i| !land[i]));
                let b = sc.spawn(move || distance(n, |i| land[i]));
                let c = sc.spawn(move || distance(n, |i| water[i] == Water::Open));
                (a.join().expect("to_sea"), b.join().expect("to_land"), c.join().expect("river_dist"))
            })
        });
        for i in 0..n * n {
            self.coast_dist[i] = if land_ref[i] { to_sea[i] } else { -to_land[i] };
        }
        self.river_dist = river;
    }
}

/// Chamfer distance transform (metres) to the nearest cell where `seed` holds.
pub fn distance(n: usize, seed: impl Fn(usize) -> bool) -> Vec<f32> {
    let big = 1e9f32;
    let mut d: Vec<f32> = (0..n * n).map(|i| if seed(i) { 0.0 } else { big }).collect();
    let (a, b) = (CELL, CELL * std::f32::consts::SQRT_2);
    for z in 0..n {
        for x in 0..n {
            let i = z * n + x;
            let mut v = d[i];
            if x > 0 {
                v = v.min(d[i - 1] + a);
            }
            if z > 0 {
                v = v.min(d[i - n] + a);
                if x > 0 {
                    v = v.min(d[i - n - 1] + b);
                }
                if x + 1 < n {
                    v = v.min(d[i - n + 1] + b);
                }
            }
            d[i] = v;
        }
    }
    for z in (0..n).rev() {
        for x in (0..n).rev() {
            let i = z * n + x;
            let mut v = d[i];
            if x + 1 < n {
                v = v.min(d[i + 1] + a);
            }
            if z + 1 < n {
                v = v.min(d[i + n] + a);
                if x + 1 < n {
                    v = v.min(d[i + n + 1] + b);
                }
                if x > 0 {
                    v = v.min(d[i + n - 1] + b);
                }
            }
            d[i] = v;
        }
    }
    d
}

#[cfg(test)]
mod layer_tests {
    use super::*;

    #[test]
    fn buried_layers_stop_at_the_limit() {
        let mut f = Fields::new(16.0, 0.0);
        f.add_layer(0, 7, 0.5, 1.0, false);
        let l = f.layers[0][0];
        assert!((l.depth() - 0.5).abs() < 0.011 && (l.thick() - 1.0).abs() < 0.011);
        // A deposit on top pushes it down; past the limit it is cut, then gone.
        f.add_layer(0, 9, 0.0, 2.0, true);
        let old = f.layers[0].iter().find(|l| l.mat == 7).unwrap();
        assert!((old.depth() - 2.5).abs() < 0.011 && (old.depth() + old.thick() - BURIED_LIMIT).abs() < 0.011);
        f.add_layer(0, 11, 0.0, 1.0, true);
        assert!(f.layers[0].iter().all(|l| l.mat != 7));
        assert!(Layer::new(5, 3.5, 1.0).is_none());
    }
}
