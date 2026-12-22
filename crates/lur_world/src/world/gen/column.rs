//! Column generation: the surface sample at a point, the cached column heights,
//! and `gen_column_with`, which fills a column's chunks with voxels.

use super::*;

#[derive(Clone, Copy, Debug, Default)]
pub struct Column {
    /// Surface height, metres.
    pub h: f32,
    /// 0..1, how much this place is a cliff (terraces, rock, overhangs).
    pub cliff: f32,
    pub moist: f32,
}

/// Nanoseconds spent in each generator stage, summed over all threads:
/// column samples, tree lookup, voxel fill, tree drawing. For `--profile-gen`.
pub static GEN_NANOS: [std::sync::atomic::AtomicU64; 5] = [
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
];

fn add_nanos(stage: usize, since: std::time::Instant) {
    GEN_NANOS[stage].fetch_add(since.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
}

/// Buffers a worker thread reuses from job to job, so generation allocates almost
/// nothing. Large allocations on many threads at once contend for the process
/// heap, and the main thread then stalls behind them.
pub struct GenScratch {
    cols: Vec<Column>,
    info: Vec<ColInfo>,
    padded: Box<[Mat; PAD3]>,
}

impl Default for GenScratch {
    fn default() -> Self {
        Self {
            cols: Vec::new(),
            info: Vec::new(),
            padded: vec![AIR; PAD3].into_boxed_slice().try_into().unwrap(),
        }
    }
}

#[cfg(test)]
pub struct ColumnGen {
    /// Padded voxel arrays for every chunk that has any surface, by chunk y.
    pub chunks: Vec<(i32, Box<[Mat; PAD3]>)>,
    /// Chunks below this y are solid all the way through (no faces).
    pub solid_below: i32,
    /// Number of chunks in the column.
    pub count: i32,
}

/// Slots in the per-thread column-height cache (a power of two). 8192
/// columns is about a 180 m square of ground, which covers the player and
/// everything moving near them.
const GROUND_SLOTS: usize = 8192;

struct GroundCache {
    /// Which generator's heights these are (see `Generator::ground_epoch`).
    epoch: u64,
    keys: Vec<(i32, i32)>,
    vals: Vec<f32>,
}

impl GroundCache {
    fn clear(&mut self, epoch: u64) {
        self.epoch = epoch;
        self.keys.clear();
        self.keys.resize(GROUND_SLOTS, (i32::MIN, i32::MIN));
        self.vals.clear();
        self.vals.resize(GROUND_SLOTS, 0.0);
    }
}

thread_local! {
    static GROUND_CACHE: std::cell::RefCell<GroundCache> = std::cell::RefCell::new(GroundCache {
        epoch: 0,
        keys: Vec::new(),
        vals: Vec::new(),
    });
}

/// Hands out an epoch to each generator made, so a cache filled for one world
/// is thrown away rather than answering for the next.
pub(super) fn next_ground_epoch() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

impl Generator {
    /// Surface description at (x, z) metres.
    pub fn column(&self, x: f32, z: f32) -> Column {
        if !self.tiles.is_empty() {
            return match self.tile_m(x, z) {
                Some(t) => t.gen.column(x - t.at.x, z - t.at.y),
                // Off every tile: the sea floor, as deep as a new world starts.
                None => Column { h: self.spec.sea_level_m - 12.0, cliff: 0.0, moist: 0.5 },
            };
        }
        if let Some(w) = &self.world {
            let f = &w.f;
            // No ripple on a city's streets and lots, or on a race track's
            // road and kerbs (a kart meets a step over 0.1 m as a kerb).
            let city = if w.city.is_empty() { 0.0 } else { f.occupied_share(x, z) };
            let track = if w.circuits.is_empty() { 0.0 } else { f.path_share(x, z) };
            let ripple = 1.0 - city.max(track);
            let h = f.height(x, z) + fbm2(x * 0.11, z * 0.11, 2, self.seeds[S_DETAIL]) * 0.12 * ripple;
            return Column {
                h,
                cliff: f.sample(&f.cliff, x, z),
                moist: f.sample(&f.moist, x, z),
            };
        }
        let s = &self.spec;
        let sd = &self.seeds;
        let w = s.size_m;
        let half = w * 0.5;

        // Coastline: an off-centre island, squashed so the sea is nearer on the east.
        let dx = (x - s.island_centre[0] * w) / half;
        let dz = (z - s.island_centre[1] * w) / half;
        let dxs = if dx > 0.0 { dx * s.east_squash } else { dx * 1.08 };
        let warp = fbm2(x * 0.0045, z * 0.0045, 4, sd[S_COAST]) * 0.30 + fbm2(x * 0.02, z * 0.02, 2, sd[S_COAST] + 1) * 0.04;
        let r = (dxs * dxs + dz * dz).sqrt() + warp;
        let soft = smoothstep(0.96, 0.6, r);
        let sea_cliff = smoothstep(0.1, 0.4, fbm2(x * 0.006 + 40.0, z * 0.006, 3, sd[S_SEACLIFF])) * s.cliff_amount.min(1.0);
        let sharp = smoothstep(0.84, 0.81, r);
        let land = soft + (sharp - soft).max(0.0) * sea_cliff;

        // Hills and ridges, domain-warped so they meander.
        let wx = x + 55.0 * fbm2(x * 0.003, z * 0.003, 3, sd[S_WARP]);
        let wz = z + 55.0 * fbm2(x * 0.003 + 100.0, z * 0.003, 3, sd[S_WARP] + 1);
        let hills = (fbm2(wx * 0.0055, wz * 0.0055, 5, sd[S_HILL]) * 0.5 + 0.5).clamp(0.0, 1.0).powf(1.4);
        let ridge_mask = smoothstep(0.38, 0.66, fbm2(x * 0.0035 + 11.0, z * 0.0035 - 7.0, 3, sd[S_RMASK]) * 0.5 + 0.5);
        let ridge = ridged2(wx * 0.008, wz * 0.008, 4, sd[S_RIDGE]);
        let detail = fbm2(x * 0.05, z * 0.05, 3, sd[S_DETAIL]) * 0.7;
        let inland = smoothstep(0.95, 0.42, r);
        let lift = (0.18 + 0.82 * inland) + (1.0 - (0.18 + 0.82 * inland)) * sea_cliff * 0.85;
        let mut land_h = 1.4 + (hills * s.hill_height_m + ridge * ridge_mask * s.ridge_height_m) * lift + detail;

        // Terraced cliffs: flatten into steps with steep risers.
        let cliff = smoothstep(0.44, 0.6, fbm2(x * 0.004 - 50.0, z * 0.004 + 20.0, 3, sd[S_CLIFF]) * 0.5 + 0.5) * s.cliff_amount;
        if cliff > 0.0 && s.terrace_step_m > 0.0 {
            let t = land_h / s.terrace_step_m;
            let f = t - t.floor();
            let terr = (t.floor() + smoothstep(0.68, 0.92, f)) * s.terrace_step_m;
            land_h += (terr - land_h) * cliff;
        }

        let h = s.sea_level_m - 10.0 + land * (10.0 + land_h);
        let moist = fbm2(x * 0.004 + 300.0, z * 0.004, 3, sd[S_MOIST]) * 0.5 + 0.5;
        Column {
            h,
            cliff: cliff.max(sea_cliff * sharp),
            moist,
        }
    }

    pub fn height(&self, x: f32, z: f32) -> f32 {
        self.column(x, z).h
    }

    fn strata(&self, y: f32, off: f32) -> Mat {
        let band = ((y + off) / 1.1).floor() as i32;
        let r = unit(hash2(band, 17, self.seeds[S_STRATA]));
        if r < 0.55 {
            STONE
        } else if r < 0.8 {
            STONE_DARK
        } else {
            STONE_LIGHT
        }
    }

    // ---- trees -----------------------------------------------------------

    /// One column's height in voxels, through the cache: a column is a noise
    /// evaluation, and the drawn ground's lift (physics::drawn_ground_lift)
    /// asks for up to sixteen of them per body per step, almost all of them
    /// the same ones as the step before. Walking bodies hit about nine in
    /// ten of these.
    fn column_h(&self, x: i32, z: i32) -> f32 {
        GROUND_CACHE.with(|c| {
            let mut c = c.borrow_mut();
            if c.epoch != self.ground_epoch {
                c.clear(self.ground_epoch);
            }
            // Direct-mapped: one slot per column, the loser evicted. Two
            // columns a body straddles never collide, since the hash mixes
            // both axes.
            let h = (x as u32).wrapping_mul(0x8da6_b343) ^ (z as u32).wrapping_mul(0xd816_3841);
            let i = (h >> 13) as usize & (GROUND_SLOTS - 1);
            if c.keys[i] == (x, z) {
                return c.vals[i];
            }
            let v = self.column((x as f32 + 0.5) * VOXEL, (z as f32 + 0.5) * VOXEL).h;
            c.keys[i] = (x, z);
            c.vals[i] = v;
            v
        })
    }

    /// Generated ground height of the full-detail voxel column (x, z), in
    /// voxels: the coarse samples every second voxel and the interpolation
    /// between them exactly as `gen_column_with` makes them at lod 0.
    /// The lowest voxel row at this column that may be dug out, as a voxel
    /// height. Below the generated ground the world keeps no detail (see
    /// `fields::Layer`), so a hole into it is a hole out of the world, and
    /// nothing more than `BURIED_LIMIT` under the surface may go.
    ///
    /// A structure sunk into the ground is the exception, and an important
    /// one: the whole of an imported arena stands thirty metres below the
    /// plain it was dropped into, so the plain's rule would refuse every
    /// voxel of it. Those voxels were placed rather than generated, and the
    /// placement knows exactly how far down it goes, so inside a structure's
    /// own footprint the floor is the bottom of the structure.
    pub fn dig_floor_vox(&self, x: i32, z: i32) -> f32 {
        if !self.tiles.is_empty() {
            return match self.tile_vox(x, z) {
                Some(t) => t.gen.dig_floor_vox(x - t.vox[0], z - t.vox[1]),
                None => self.ground_vox(x, z),
            };
        }
        let mut floor = self.ground_vox(x, z) - super::fields::BURIED_LIMIT * VPM;
        let Some(w) = &self.world else { return floor };
        let (mx, mz) = (x as f32 / VPM, z as f32 / VPM);
        for k in w.placed_near(mx, mz, mx, mz) {
            let p = &w.placed[k as usize];
            let (x0, z0, x1, z1) = p.footprint(&w.shapes);
            if x >= x0 && x < x1 && z >= z0 && z < z1 {
                floor = floor.min((p.origin[1] - w.lib.structures[p.def].foundation) as f32);
            }
        }
        floor
    }

    /// The water surface over (x, z) in metres: a river's or a lake's where
    /// there is one, else the sea. What a floating sprite lies on, and the
    /// same rule `physics::water_over` gives a body.
    pub fn water_m(&self, x: f32, z: f32) -> f32 {
        if !self.tiles.is_empty() {
            return match self.tile_m(x, z) {
                Some(t) => t.gen.water_m(x - t.at.x, z - t.at.y),
                None => self.spec.sea_level_m,
            };
        }
        let sea = self.spec.sea_level_m;
        match self.world.as_ref().and_then(|w| w.f.wet(x, z)) {
            Some(wet) if wet.level > sea => wet.level,
            _ => sea,
        }
    }

    /// The true height, voxels, of the circuit deck over voxel column
    /// (x, z) nearest `s`, if one is within half a voxel or so of it
    /// (`Fields::deck_tops`).
    pub fn deck_vox(&self, x: i32, z: i32, s: f32) -> Option<f32> {
        if !self.tiles.is_empty() {
            let t = self.tile_vox(x, z)?;
            return t.gen.deck_vox(x - t.vox[0], z - t.vox[1], s);
        }
        let tops = self.world.as_ref()?.f.deck_tops.get(&(x, z))?;
        tops.iter().copied().filter(|h| (s - h).abs() <= 0.55).min_by(|a, b| (s - a).abs().total_cmp(&(s - b).abs()))
    }

    pub fn ground_vox(&self, x: i32, z: i32) -> f32 {
        if !self.tiles.is_empty() {
            return match self.tile_vox(x, z) {
                Some(t) => t.gen.ground_vox(x - t.vox[0], z - t.vox[1]),
                None => (self.spec.sea_level_m - 12.0) * VPM,
            };
        }
        let s = |x: i32, z: i32| self.column_h(x, z);
        let h = match (x & 1 == 0, z & 1 == 0) {
            (true, true) => s(x, z),
            (false, true) => 0.5 * (s(x - 1, z) + s(x + 1, z)),
            (true, false) => 0.5 * (s(x, z - 1) + s(x, z + 1)),
            (false, false) => 0.25 * (s(x - 1, z - 1) + s(x + 1, z - 1) + s(x - 1, z + 1) + s(x + 1, z + 1)),
        };
        h * VPM
    }

    /// Generate every chunk of a column that has any surface. Chunks above the
    /// returned set are air; chunks below `solid_below` are solid with no faces.
    #[cfg(test)]
    pub fn gen_column(&self, key: ColKey, edits: Option<&EditMap>) -> ColumnGen {
        let mut scratch = GenScratch::default();
        let mut chunks = Vec::new();
        let (solid_below, count) = self.gen_column_with(key, edits, &mut scratch, |cy, v, _| chunks.push((cy, Box::new(*v))));
        ColumnGen { chunks, solid_below, count }
    }

    /// Like `gen_column`, but hands each chunk's padded voxels to `emit` from a
    /// reused buffer. Returns (solid_below, chunk count).
    pub fn gen_column_with(&self, key: ColKey, edits: Option<&EditMap>, scratch: &mut GenScratch, emit: impl FnMut(i32, &[Mat; PAD3], &[f32])) -> (i32, i32) {
        self.gen_column_only(key, None, edits, scratch, emit)
    }

    /// `gen_column_with` for chunk `cy` alone: the column is sampled as a
    /// whole, but only that chunk's voxels are filled in and handed to
    /// `emit`. For a remesh that needs one chunk's border (stream.rs).
    pub fn gen_chunk_with(&self, key: ColKey, cy: i32, edits: Option<&EditMap>, scratch: &mut GenScratch, emit: impl FnMut(i32, &[Mat; PAD3], &[f32])) -> (i32, i32) {
        self.gen_column_only(key, Some(cy), edits, scratch, emit)
    }

    fn gen_column_only(&self, key: ColKey, only: Option<i32>, edits: Option<&EditMap>, scratch: &mut GenScratch, mut emit: impl FnMut(i32, &[Mat; PAD3], &[f32])) -> (i32, i32) {
        if !self.tiles.is_empty() {
            let count = ((self.height_vox + (CHUNK << key.lod) - 1) / (CHUNK << key.lod)).max(1);
            let Some((t, local)) = self.tile_key(key) else {
                // Off every tile: an empty column, all air.
                return (0, count);
            };
            // Edits are kept by atlas chunk; the tile reads them in its own.
            let (dx, dz) = (t.vox[0] / CHUNK, t.vox[1] / CHUNK);
            let shifted: Option<EditMap> = edits.map(|e| e.iter().map(|(&(x, y, z), v)| ((x - dx, y, z - dz), v.clone())).collect());
            return t.gen.gen_column_only(local, only, shifted.as_ref(), scratch, emit);
        }
        let GenScratch { cols, info, padded } = scratch;
        let step = 1i32 << key.lod;
        let vsize = VOXEL * step as f32;
        let x0 = key.x * CHUNK * step;
        let z0 = key.z * CHUNK * step;
        let count = ((self.height_vox + CHUNK * step - 1) / (CHUNK * step)).max(1);

        let t_cols = std::time::Instant::now();
        // Column samples on a 36x36 grid (padded grid plus one ring for slopes).
        const G: usize = PAD + 2;
        cols.clear();
        cols.resize(G * G, Column::default());
        // Grid index q holds the column at voxel offset q - M - 1 from the chunk.
        let sx = |q: i32, o: i32| ((o + (q - M as i32 - 1) * step) as f32 + step as f32 * 0.5) * VOXEL;
        if step == 1 {
            // Terrain features are metres across, so at full detail sample every
            // second voxel and interpolate. The coarse grid sits on even voxel
            // offsets, so neighbouring chunks agree along their shared padding.
            // Coarse sample c sits at grid index 2c - PAR, an even voxel offset.
            const PAR: usize = (M + 1) % 2;
            const H: usize = G / 2 + 2;
            let mut coarse = [Column::default(); H * H];
            for cz in 0..H {
                for cx in 0..H {
                    coarse[cz * H + cx] = self.column(sx((cx * 2) as i32 - PAR as i32, x0), sx((cz * 2) as i32 - PAR as i32, z0));
                }
            }
            let lerp = |a: Column, b: Column, t: f32| Column {
                h: a.h + (b.h - a.h) * t,
                cliff: a.cliff + (b.cliff - a.cliff) * t,
                moist: a.moist + (b.moist - a.moist) * t,
            };
            for qz in 0..G {
                let (cz, tz) = ((qz + PAR) / 2, ((qz + PAR) % 2) as f32 * 0.5);
                for qx in 0..G {
                    let (cx, tx) = ((qx + PAR) / 2, ((qx + PAR) % 2) as f32 * 0.5);
                    let at = |x: usize, z: usize| coarse[z.min(H - 1) * H + x.min(H - 1)];
                    let a = lerp(at(cx, cz), at(cx + 1, cz), tx);
                    let b = lerp(at(cx, cz + 1), at(cx + 1, cz + 1), tx);
                    cols[qz * G + qx] = lerp(a, b, tz);
                }
            }
        } else {
            for qz in 0..G {
                for qx in 0..G {
                    cols[qz * G + qx] = self.column(sx(qx as i32, x0), sx(qz as i32, z0));
                }
            }
        }
        let sd = &self.seeds;
        // Snow lying on the ground because of the season rather than the
        // height (world/season.rs): a covering lies in patches on anything
        // that is not steep, and a deep fall lies on everything short of a
        // rock face. The permanent snow line is left as it is and the rules
        // below it decide the rest, so beaches stay sand and cliffs stay rock.
        let lying = self.turn().snow;
        info.clear();
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        // Volumetric towers whose bounds reach this chunk's columns.
        let towers: Vec<&super::fields::Tower> = {
            let (ax0, az0) = ((x0 - M as i32 * step) as f32 * VOXEL - 1.0, (z0 - M as i32 * step) as f32 * VOXEL - 1.0);
            let (ax1, az1) = ((x0 + (CHUNK + M as i32) * step) as f32 * VOXEL + 1.0, (z0 + (CHUNK + M as i32) * step) as f32 * VOXEL + 1.0);
            self.world
                .as_ref()
                .map(|w| {
                    w.towers
                        .iter()
                        .filter(|t| (t.x0 as f32) <= ax1 && ((t.x0 + t.w) as f32) >= ax0 && (t.z0 as f32) <= az1 && ((t.z0 + t.w) as f32) >= az0)
                        .collect()
                })
                .unwrap_or_default()
        };
        // Each tower's moss share where it stands (world/moss.rs): its own
        // `moss_share` scaled by how much moss the place grows.
        let tower_moss: Vec<f32> = match &self.world {
            Some(w) => towers.iter().map(|t| if t.moss != 0 { t.moss_share * crate::world::moss::scale(crate::world::moss::amount(w, t.c.x, t.c.y)) } else { 0.0 }).collect(),
            None => Vec::new(),
        };
        let moss_of = |t: &super::fields::Tower| towers.iter().position(|x| std::ptr::eq(*x, t)).map_or(t.moss_share, |i| tower_moss[i]);
        for pz in 0..PAD {
            for px in 0..PAD {
                let c = cols[(pz + 1) * G + px + 1];
                let gx = (cols[(pz + 1) * G + px + 2].h - cols[(pz + 1) * G + px].h) / (2.0 * vsize);
                let gz = (cols[(pz + 2) * G + px + 1].h - cols[pz * G + px + 1].h) / (2.0 * vsize);
                let slope = (gx * gx + gz * gz).sqrt();
                let amp = c.cliff * 1.8 * smoothstep(0.6, 1.5, slope);
                let (xm, zm) = (sx(px as i32 + 1, x0), sx(pz as i32 + 1, z0));
                let mut tower = 0u8;
                let mut under = f32::NAN;
                for t in &towers {
                    if xm >= t.x0 as f32 && xm < (t.x0 + t.w) as f32 && zm >= t.z0 as f32 && zm < (t.z0 + t.w) as f32 {
                        tower = tower.max(1);
                        if let Some(u) = t.under_at(xm, zm) {
                            tower = 2;
                            under = if under.is_nan() { u } else { under.min(u) };
                        }
                    }
                }
                // Near a tower the smoothed height ramps between its top and
                // the ground beside it: take the cell's own height instead.
                let (c, amp) = match (tower, self.world.as_ref()) {
                    (1.., Some(w)) => {
                        let ch = w.f.h[w.f.idx(xm, zm)];
                        if tower == 2 || (c.h - ch).abs() > 0.75 {
                            (Column { h: ch, ..c }, 0.0)
                        } else {
                            (c, amp)
                        }
                    }
                    _ => (c, amp),
                };
                lo = lo.min(c.h - amp);
                if tower == 2 {
                    lo = lo.min(under - 1.0);
                }
                if tower > 0 {
                    lo = lo.min(towers.iter().map(|t| t.base).fold(f32::MAX, f32::min));
                }
                hi = hi.max(c.h + amp);
                info.push(ColInfo {
                    cell: self.world.as_ref().map_or(0, |w| w.f.idx(xm, zm) as u32),
                    fringe: self.world.as_ref().map_or(0, |w| fringe_cell(w, xm, zm, sd[S_BEACH])),
                    h: c.h,
                    amp,
                    slope,
                    cliff: c.cliff,
                    beach: 0.9 + 0.6 * perlin2(xm * 0.08, zm * 0.08, sd[S_BEACH]),
                    strata_off: 1.4 * perlin2(xm * 0.03, zm * 0.03, sd[S_STRATA]),
                    swell: if self.world.as_ref().is_some_and(|w| w.def.strata_swell > 0.0) {
                        fbm2(xm * 0.005, zm * 0.005, 2, sd[S_STRATA] + 11) * 1.4 + perlin2(xm * 0.02, zm * 0.02, sd[S_STRATA] + 12) * 0.35
                    } else {
                        0.0
                    },
                    dirt: 1.0 + 0.5 * perlin2(xm * 0.11, zm * 0.11, sd[S_BEACH] + 3),
                    snow: self.spec.snow_line_m + 3.0 * perlin2(xm * 0.05, zm * 0.05, sd[S_BEACH] + 4),
                    lying: match self.lying_snow(lying, xm, zm) {
                        0 => false,
                        // A covering lies in patches on anything that is not
                        // steep; a deep fall lies on everything short of a
                        // rock face.
                        1 => slope < 0.75 && perlin2(xm * 0.07, zm * 0.07, sd[S_BEACH] + 9) > -0.12,
                        _ => slope < 1.3,
                    },
                    street: self.world.as_ref().map_or(0, |w| w.city.street_at(xm, zm)),
                    laid: self.world.as_ref().map_or(0, |w| laid_surface(&w.f, xm, zm)),
                    tower,
                    under,
                    cap: match self.world.as_ref() {
                        Some(w) if tower == 2 && !w.f.inland.is_empty() && w.f.inland.contains_key(&(w.f.idx(xm, zm) as u32)) => c.h,
                        _ => f32::INFINITY,
                    },
                    bank: 0.0,
                    bank_level: 0.0,
                    bank_foot: (0, 0.0),
                });
                if !self.banks.is_empty() && tower == 0 {
                    let last = info.last_mut().unwrap();
                    if let Some(&(d, level)) = self.banks.get(&last.cell) {
                        // Up to a few metres from the water every column,
                        // thinning out by the reach along a ragged line,
                        // and only on a bank a few metres high: a gorge's
                        // walls keep their rock.
                        let near = 1.0 - smoothstep(BANK_REACH * 0.5, BANK_REACH, d);
                        let low = 1.0 - smoothstep(BANK_TOP * 0.7, BANK_TOP, c.h - level);
                        let edge = 0.1 + 0.85 * (perlin2(xm * 0.13, zm * 0.13, sd[S_STRATA] + 33) * 0.5 + 0.5);
                        last.bank = if near * low > edge { self.bank_turf } else { 0.0 };
                        last.bank_level = level;
                        last.bank_foot = self.bank_foot;
                    }
                }
            }
        }

        let pad_x0 = (x0 - M as i32 * step) as f32 * VOXEL;
        let pad_z0 = (z0 - M as i32 * step) as f32 * VOXEL;
        let pad_x1 = (x0 + (CHUNK + M as i32) * step) as f32 * VOXEL;
        let pad_z1 = (z0 + (CHUNK + M as i32) * step) as f32 * VOXEL;
        add_nanos(0, t_cols);
        let t_trees = std::time::Instant::now();
        let trees = self.trees_near_lod(pad_x0, pad_z0, pad_x1, pad_z1, key.lod);
        add_nanos(1, t_trees);
        for t in &trees {
            hi = hi.max(t.pos.y + t.top);
        }
        // Tunnels, structures, a city, ribbons and bones near the column
        // (layers.rs), and the heights its chunks must span to hold them.
        let area = super::layers::Area { x0: pad_x0, z0: pad_z0, x1: pad_x1, z1: pad_z1 };
        let layered: Vec<(&dyn super::layers::ColumnLayer, Vec<u32>)> = match &self.world {
            Some(w) => super::layers::LAYERS
                .iter()
                .map(|l| (*l, l.near(w, area)))
                .filter(|(_, items)| !items.is_empty())
                .inspect(|(l, items)| l.widen(w, items, &mut lo, &mut hi))
                .collect(),
            None => Vec::new(),
        };

        // Chunks holding an edit, or next to one (their padding reads it), are
        // built even where the column would otherwise skip them as all rock or
        // all air; otherwise a deep tunnel or a block placed above the terrain
        // is lost whenever the column is generated again.
        let mut edited = Vec::new();
        if let (0, Some(edits)) = (key.lod, edits) {
            for (&(ex, ey, ez), list) in edits.iter() {
                if (ex - key.x).abs() <= 1 && (ez - key.z).abs() <= 1 && !list.is_empty() {
                    for cy in ey - 1..=ey + 1 {
                        if (0..count).contains(&cy) {
                            if edited.len() <= cy as usize {
                                edited.resize(cy as usize + 1, false);
                            }
                            edited[cy as usize] = true;
                        }
                    }
                }
            }
        }
        let is_edited = |cy: i32| edited.get(cy as usize).copied().unwrap_or(false);

        let sea = self.spec.sea_level_m;
        let mut solid_below = 0;
        for cy in 0..count {
            let bottom_c = ((cy * CHUNK - MY as i32) * step) as f32 * VOXEL + vsize * 0.5;
            let top_c = ((cy * CHUNK + PADY as i32 - 1 - MY as i32) * step) as f32 * VOXEL + vsize * 0.5;
            if top_c < lo - 0.01 {
                solid_below = cy + 1;
                if !is_edited(cy) {
                    continue;
                }
            }
            if bottom_c > hi + 0.01 {
                if cy as usize >= edited.len() {
                    break;
                }
                if !is_edited(cy) {
                    continue;
                }
            }
            if only.is_some_and(|o| o != cy) {
                continue;
            }
            let t_fill = std::time::Instant::now();
            let v: &mut [Mat; PAD3] = padded;
            v.fill(AIR);
            let mut any_solid = false;
            for pz in 0..PAD {
                let zm = sx(pz as i32 + 1, z0);
                for px in 0..PAD {
                    let xm = sx(px as i32 + 1, x0);
                    let c = &info[pz * PAD + px];
                    for py in 0..PADY {
                        let ym = ((cy * CHUNK + py as i32 - MY as i32) * step) as f32 * VOXEL + vsize * 0.5;
                        let depth = c.h - ym;
                        // The tower p is inside and how far, once a voxel:
                        // the test reads the outline (an atan2), and a
                        // tower's rock is a good share of a karst world.
                        let tower_at = || towers.iter().find_map(|t| t.margin(Vec3::new(xm, ym, zm)).map(|g| (*t, g)));
                        let ground = if c.tower == 2 {
                            ym < c.under
                        } else if depth > c.amp + 0.01 {
                            true
                        } else if depth < -c.amp - 0.01 {
                            false
                        } else {
                            depth + c.amp * perlin3(xm * 0.11, ym * 0.3, zm * 0.11, sd[S_CARVE]) > 0.0
                        };
                        let mut hit = None;
                        let probe = !ground && (c.tower == 1 || (c.tower == 2 && ym < c.cap));
                        if probe {
                            hit = tower_at();
                        }
                        let solid = ground || hit.is_some();
                        if !solid {
                            continue;
                        }
                        any_solid = true;
                        // A tower is rock all over except the top metre of its crown.
                        // A tower is rock except for the turf on its crown: a
                        // couple of metres of soil, and over the shoulders of
                        // a dome or a knob, not only the flat part. Rain
                        // leaves karst tops green, and a bare white cap reads
                        // as a quarry.
                        let rocky = c.slope > 1.35 || (c.cliff > 0.35 && c.slope > 0.8) || depth < -0.01 || (c.tower == 2 && (depth > 2.0 || c.h < sea + 6.0 || c.slope > 1.2));
                        if let Some(w) = &self.world {
                            let mut m = bank_material(w, c, Vec3::new(xm, ym, zm), depth, vsize, sd[S_STRATA]).unwrap_or_else(|| field_material(w, c, ym, depth, vsize, rocky, sd[S_STRATA]));
                            // A tower's own rock and mantle.
                            if c.tower > 0 {
                                let p = Vec3::new(xm, ym, zm);
                                if let Some((t, margin)) = if probe { hit } else { tower_at() } {
                                    if t.rock != 0 && rocky {
                                        m = t.rock;
                                    }
                                    if rocky && margin < 0.8 && (t.moss != 0 || t.soil != 0) {
                                        // Open above: the top of a ledge or bulge.
                                        let up = !t.inside(p + Vec3::Y * 0.5) && !t.inside(p + Vec3::Y * 1.0);
                                        let ss = sd[S_STRATA];
                                        if up && t.soil != 0 {
                                            // Anything with the sky over it
                                            // grows moss far more often than
                                            // it stays bare soil.
                                            m = if t.moss != 0 && perlin3(xm * 0.5, ym * 0.5, zm * 0.5, ss + 9) > -0.4 { t.moss } else { t.soil };
                                        } else if t.moss != 0 {
                                            // Streaks: long up and down, narrow across, and
                                            // more of them just below an overhang, on the
                                            // shady side and toward the foot (world/moss.rs).
                                            let under = t.inside(p + Vec3::Y * 2.5) && !t.inside(p + glam::Vec3::new(0.0, 2.5, 0.0) + (p - Vec3::new(t.c.x, p.y, t.c.y)).normalize_or_zero() * 0.6);
                                            let n = (perlin3(xm * 0.08, ym * 0.05, zm * 0.08, ss + 18) * 0.55 + perlin3(xm * 0.5, ym * 0.09, zm * 0.5, ss + 8) * 0.45) * 0.5 + 0.5;
                                            let spot = crate::world::moss::Spot {
                                                open: Vec2::new(xm - t.c.x, zm - t.c.y),
                                                under,
                                                low: 1.0 - (ym - t.base) / (t.top - t.base).max(1.0),
                                            };
                                            if crate::world::moss::takes(n, moss_of(t), crate::world::moss::lean(w, spot)) {
                                                m = t.moss;
                                            }
                                        }
                                    }
                                    // The tide band, its top edge ragged.
                                    if t.tide != 0 && rocky && margin < 0.8 && ym < t.tide_top + perlin3(xm * 0.2, ym * 0.1, zm * 0.2, sd[S_STRATA] + 27) * 0.7 {
                                        m = t.tide;
                                    }
                                    // Irregular cover: broad drifts broken up by a finer,
                                    // up-and-down noise, so it hangs in ragged sheets.
                                    if t.mantle != 0 && margin < 0.8 {
                                        let cover = perlin3(xm * 0.06, ym * 0.04, zm * 0.06, sd[S_STRATA] + 7) * 0.65 + perlin3(xm * 0.3, ym * 0.11, zm * 0.3, sd[S_STRATA] + 17) * 0.35;
                                        if cover * 0.5 + 0.5 < t.mantle_share {
                                            m = t.mantle;
                                        }
                                    }
                                }
                            }
                            v[pidx(px, py, pz)] = m;
                            continue;
                        }
                        let m = if rocky {
                            self.strata(ym, c.strata_off)
                        } else if c.h < sea + c.beach {
                            if depth > 2.5 {
                                self.strata(ym, c.strata_off)
                            } else if c.h < sea - 4.0 && c.strata_off > 0.3 {
                                GRAVEL
                            } else {
                                SAND
                            }
                        } else if depth < vsize + 0.01 {
                            if c.h > c.snow || c.lying {
                                SNOW
                            } else if c.slope > 1.1 {
                                DIRT
                            } else {
                                GRASS
                            }
                        } else if depth < c.dirt {
                            DIRT
                        } else {
                            self.strata(ym, c.strata_off)
                        };
                        v[pidx(px, py, pz)] = m;
                    }
                }
            }

            if !towers.is_empty() {
                add_nanos(4, t_fill);
            }
            add_nanos(2, t_fill);
            let t_draw = std::time::Instant::now();
            if let Some(w) = &self.world {
                let y0m = ((cy * CHUNK - MY as i32) * step) as f32 * VOXEL;
                let mut chunk = super::layers::Chunk { v, o: Vec3::new(pad_x0, y0m, pad_z0), vsize, info, sea, carve_seed: sd[S_CARVE] };
                for (l, items) in &layered {
                    if l.draw(w, items, &mut chunk) {
                        any_solid = true;
                    }
                }
            }
            // The EDIT page's studio floor, over everything the world put
            // here and under the plant it is showing.
            // Full detail only: a coarse chunk samples the grid at half a metre or
            // worse, which comes out as pale patches with no lines in it.
            if let Some(f) = (step == 1).then(|| *self.studio_floor.read().unwrap()).flatten() {
                let fy0 = ((cy * CHUNK - MY as i32) * step) as f32 * VOXEL;
                for pz in 0..PAD {
                    for px in 0..PAD {
                        let xm = pad_x0 + (px as f32 + 0.5) * vsize;
                        let zm = pad_z0 + (pz as f32 + 0.5) * vsize;
                        // Round the platform the hill is cut back at one in
                        // one, so on a slope its uphill edge is a bank rather
                        // than a wall of cut ground standing over the floor.
                        let out = f.outside(xm, zm);
                        if out > STUDIO_BANK_M {
                            continue;
                        }
                        if out > 0.0 {
                            for py in 0..PADY {
                                let ym = fy0 + (py as f32 + 0.5) * vsize;
                                if ym > f.top_m + out {
                                    v[pidx(px, py, pz)] = AIR;
                                }
                            }
                            continue;
                        }
                        for py in 0..PADY {
                            let ym = fy0 + (py as f32 + 0.5) * vsize;
                            // Everything over the floor is cleared: clearing
                            // only five metres of it left the hill hanging
                            // over the uphill end of the platform on a slope.
                            if ym <= f.top_m - vsize {
                                continue;
                            }
                            let m = if ym > f.top_m {
                                // The block of material the page is showing
                                // stands in the cleared air above the floor.
                                if f.in_block(xm, zm) && ym <= f.top_m + f.block_h {
                                    f.block
                                } else {
                                    AIR
                                }
                            } else {
                                f.mat(xm, zm)
                            };
                            if m != AIR {
                                any_solid = true;
                            }
                            v[pidx(px, py, pz)] = m;
                        }
                    }
                }
            }
            // Trees, written only into air.
            let y0m = ((cy * CHUNK - MY as i32) * step) as f32 * VOXEL;
            let y1m = ((cy * CHUNK + CHUNK + MY as i32) * step) as f32 * VOXEL;
            let origin = Vec3::new(pad_x0, y0m, pad_z0);
            for t in &trees {
                if t.pos.x + t.radius < pad_x0 || t.pos.x - t.radius > pad_x1 || t.pos.z + t.radius < pad_z0 || t.pos.z - t.radius > pad_z1 || t.pos.y + t.top < y0m || t.pos.y - 0.8 > y1m {
                    continue;
                }
                let mut press = Press {
                    v,
                    o: origin,
                    vsize,
                    leaf_seed: self.seeds[S_LEAF],
                };
                if t.press(&mut press) {
                    any_solid = true;
                }
            }
            for (l, items) in &layered {
                l.after_trees(items, v);
            }
            add_nanos(3, t_draw);
            if key.lod == 0 {
                if let Some(edits) = edits {
                    if apply_edits(v, key.x, cy, key.z, edits) {
                        any_solid = true;
                    }
                }
            }
            if any_solid {
                // Each padded column's true ground height in this chunk's voxels.
                let y0m = ((cy * CHUNK - MY as i32) * step) as f32 * VOXEL;
                let mut colh = [0f32; PAD * PAD];
                for (h, c) in colh.iter_mut().zip(info.iter()) {
                    *h = (c.h - y0m) / vsize;
                }
                emit(cy, v, &colh);
            }
        }
        (solid_below, count)
    }

    /// Heights on a regular grid covering the world, metres; used by the water shader
    /// and for picking a spawn point.
    /// The ground at (x, z), under any tower standing there (its foot, not its top).
    pub fn ground_under(&self, x: f32, z: f32) -> f32 {
        if !self.tiles.is_empty() {
            return match self.tile_m(x, z) {
                Some(t) => t.gen.ground_under(x - t.at.x, z - t.at.y),
                None => self.height(x, z),
            };
        }
        let h = self.height(x, z);
        self.world.as_ref().map_or(h, |w| w.towers.iter().filter_map(|t| t.under_at(x, z)).fold(h, f32::min))
    }
}

/// Biome edges feather, unless VOXEL_FRINGE=0 (for before-and-after shots).
fn fringe_on() -> bool {
    !lur_base::knob::VOXEL_FRINGE.off()
}

/// The field cell whose biome colours the top of the column at (x, z): the
/// column's own cell well inside a biome, a neighbour a few metres off near
/// an edge. Two scales of noise push the lookup about, so a boundary between
/// strongly different ground breaks into interlocking patches a metre or two
/// across rather than one clean line. Grass and flowers grow from the surface
/// material, so they fringe along with it. Deep inside a biome every sample
/// lands on the same biome and nothing changes.
///
/// How far the lookup reaches is the biome's own `fringe`, so two shades of
/// grass can blend while a shore or a lava field keeps its edge: a biome with
/// `fringe` 0 neither spills nor is spilled into.
fn fringe_cell(w: &super::fields::World, x: f32, z: f32, seed: u32) -> u32 {
    let f = &w.f;
    let i = f.idx(x, z);
    if !fringe_on() {
        return i as u32;
    }
    let reach = w.biome_mats.get(f.biome[i] as usize).map_or(0.0, |b| b.fringe);
    if reach <= 0.0 {
        return i as u32;
    }
    // Two scales of smooth noise make the line ragged in clumps; a per-cell
    // draw on top of them speckles the cells within about half the reach of
    // it, so the two grounds interleave in a band instead of meeting along a
    // single (if wandering) line.
    let off = |s: u32| perlin2(x * 0.11, z * 0.11, s) * 0.6 + perlin2(x * 0.47, z * 0.47, s ^ 0x5bd1) * 0.4;
    let h = hash2((x / super::fields::CELL) as i32, (z / super::fields::CELL) as i32, seed + 9);
    let (a, r) = (unit(h) * std::f32::consts::TAU, unit(hash32(h)).sqrt() * reach * 0.55);
    let j = f.idx(x + off(seed + 7) * reach + a.cos() * r, z + off(seed + 8) * reach + a.sin() * r);
    // Never reach across the shore or a river bank, and never into a biome
    // that keeps a hard edge.
    let hard = w.biome_mats.get(f.biome[j] as usize).is_none_or(|b| b.fringe <= 0.0);
    if !hard && (f.h[j] < f.sea) == (f.h[i] < f.sea) && f.water[j] == f.water[i] {
        j as u32
    } else {
        i as u32
    }
}

/// The surface laid on the column at (x, z), metres: its field cell's
/// `surface`, or 0 for the biome's own ground. Surfaces are laid cell by
/// cell, a metre at a time, which where a road runs at an angle to the grid
/// is a staircase. Along the edge of a laid surface each column instead takes
/// the level across the edge (`mesh::crisp_order`: road 0, kerb 1, verge 2,
/// the biome's ground counting as a surface of its own) averaged over the
/// cells within two metres, nearer ones counting for more, and cuts it at 0.5
/// and 1.5: the edges come out straight to the quarter metre and a kerb keeps
/// its width at any angle. A line one cell wide of an outer surface
/// (`mesh::crisp_thin`) keeps its cell.
fn laid_surface(f: &super::fields::Fields, x: f32, z: f32) -> Mat {
    // The biome's ground, in the order: no library material has this id.
    const GROUND: Mat = Mat::MAX;
    let n = f.n as i32;
    let (cx, cz) = ((x / super::fields::CELL) as i32, (z / super::fields::CELL) as i32);
    let at = |dx: i32, dz: i32| -> Mat {
        let (a, b) = (cx + dx, cz + dz);
        if a < 0 || b < 0 || a >= n || b >= n {
            GROUND
        } else {
            match f.surface[(b * n + a) as usize] {
                0 => GROUND,
                s => s,
            }
        }
    };
    let own = |m: Mat| if m == GROUND { 0 } else { m };
    let m = at(0, 0);
    if !(-1..=1).any(|dz| (-1..=1).any(|dx| at(dx, dz) != m)) {
        return own(m);
    }
    let mut g = [0 as Mat; 25];
    for dz in -2..=2 {
        for dx in -2..=2 {
            g[((dz + 2) * 5 + dx + 2) as usize] = at(dx, dz);
        }
    }
    let Some((lo, mid, hi)) = crate::mesh::crisp_order(&g, m) else {
        return own(m);
    };
    if mid != m && crate::mesh::crisp_thin(&g, m) {
        return own(m);
    }
    let level = |c: Mat| -> Option<f32> {
        if c == lo {
            Some(0.0)
        } else if c == hi {
            Some(2.0)
        } else if c == mid && mid != 0 {
            Some(1.0)
        } else {
            None
        }
    };
    // The point in cells from this cell's centre; each cell within two of it
    // counts by a tent either way.
    let (px, pz) = (x / super::fields::CELL - 0.5 - cx as f32, z / super::fields::CELL - 0.5 - cz as f32);
    let (mut sw, mut sl) = (0.0, 0.0);
    for dz in -2..=2i32 {
        let wz = (2.0 - (dz as f32 - pz).abs()).max(0.0);
        for dx in -2..=2i32 {
            let wx = (2.0 - (dx as f32 - px).abs()).max(0.0);
            if let Some(l) = level(g[((dz + 2) * 5 + dx + 2) as usize]) {
                sw += wx * wz;
                sl += wx * wz * l;
            }
        }
    }
    if sw <= 0.0 {
        return own(m);
    }
    let l = sl / sw;
    own(if mid == 0 {
        if l < 1.0 {
            lo
        } else {
            hi
        }
    } else if l < 0.5 {
        lo
    } else if l < 1.5 {
        mid
    } else {
        hi
    })
}

/// How far (m) from river or lake water a bank is turfed (`bank_map`).
const BANK_REACH: f32 = 22.0;
/// How high (m) above the water a turfed bank reaches before the ground
/// keeps its own rock.
const BANK_TOP: f32 = 10.0;

/// How high (m) above the water the loose stone at a bank's foot reaches
/// (`BankDress::foot`).
const FOOT_TOP: f32 = 1.6;

/// The cells within `BANK_REACH` of river or lake water, for a world that
/// turfs its banks (`WorldDef::bank_turf`): each one's distance to the
/// nearest water's edge and that water's level. Empty for every other
/// world. Run once when the generator takes the world; returns the amount
/// of turf too, which `LUR_BANK_TURF` overrides.
pub(crate) fn bank_map(w: &super::fields::World) -> (f32, HashMap<u32, (f32, f32)>) {
    let f = &w.f;
    let turf = lur_base::knob::LUR_BANK_TURF.parse().unwrap_or(w.def.bank_turf).clamp(0.0, 1.0);
    let mut out: HashMap<u32, (f32, f32)> = HashMap::default();
    if turf <= 0.0 || f.inland.is_empty() {
        return (turf, out);
    }
    let n = f.n as i32;
    let r = BANK_REACH.ceil() as i32;
    let wet = |x: i32, z: i32| x < 0 || z < 0 || x >= n || z >= n || f.inland.contains_key(&((z * n + x) as u32));
    for (&k, water) in &f.inland {
        // Sea-level patches under a waterfall's splash are not a bank.
        if water.level <= f.sea + 0.02 {
            continue;
        }
        let (x, z) = ((k as i32) % n, (k as i32) / n);
        // Only the water's edge stamps its surroundings.
        if wet(x + 1, z) && wet(x - 1, z) && wet(x, z + 1) && wet(x, z - 1) {
            continue;
        }
        for dz in -r..=r {
            for dx in -r..=r {
                let (a, b) = (x + dx, z + dz);
                let d = ((dx * dx + dz * dz) as f32).sqrt() * super::fields::CELL;
                if a < 0 || b < 0 || a >= n || b >= n || d > BANK_REACH {
                    continue;
                }
                let e = out.entry((b * n + a) as u32).or_insert((f32::MAX, water.level));
                if d < e.0 {
                    *e = (d, water.level);
                }
            }
        }
    }
    (turf, out)
}

/// A voxel of a turfed bank (`ColInfo::bank`), or None to leave it to the
/// usual rules: below the water, deep in the bank, or under a street or a
/// laid surface. The face of the cut takes the biome's ground in patches,
/// earth between them and under the turf, so the steps read as a grassed
/// slope and slumped earth rather than bands of rock.
fn bank_material(w: &super::fields::World, c: &ColInfo, p: Vec3, depth: f32, vsize: f32, seed: u32) -> Option<Mat> {
    if c.bank <= 0.0 || p.y < c.bank_level - 0.3 {
        return None;
    }
    let top = depth < vsize + 0.01;
    // The top of gentle ground, a street, a laid surface or lying snow keeps
    // the usual rules; only a steep top (bare earth or rock otherwise) is
    // turfed, as the lip of the bank.
    if top && (c.street != 0 || c.laid != 0 || c.lying || c.slope <= 1.1) {
        return None;
    }
    // Loose stone at the foot, in broken heaps that thin out upward.
    let (foot, share) = c.bank_foot;
    if foot != 0 && depth < 0.8 && c.street == 0 && c.laid == 0 {
        let up = (p.y - c.bank_level) / FOOT_TOP;
        let n = (perlin3(p.x * 0.16, 0.0, p.z * 0.16, seed + 34) * 0.7 + perlin3(p.x * 0.8, p.y * 0.8, p.z * 0.8, seed + 35) * 0.3) * 0.5 + 0.5;
        if up < 1.0 && n < share * (1.1 - up.max(0.0)) {
            return Some(foot);
        }
    }
    let bm = w.biome_mats[w.f.biome[c.fringe as usize] as usize];
    let earth = bm.subsurface;
    let turf = 1.2;
    if depth >= turf + 2.0 {
        return None;
    }
    if depth >= turf || c.laid != 0 {
        return Some(earth);
    }
    // Patchy: a slow drift broken by a finer one, so bare earth shows in
    // scars where `bank_turf` is under 1.
    let n = (perlin3(p.x * 0.09, p.y * 0.12, p.z * 0.09, seed + 31) * 0.6 + perlin3(p.x * 0.45, p.y * 0.3, p.z * 0.45, seed + 32) * 0.4) * 0.5 + 0.5;
    Some(if n < c.bank * 1.05 { w.realm_ground(c.cell as usize, bm.surface) } else { earth })
}

/// The voxel material at depth `depth` below the surface of a field column.
fn field_material(w: &super::fields::World, c: &ColInfo, ym: f32, depth: f32, vsize: f32, rocky: bool, seed: u32) -> Mat {
    let f = &w.f;
    let i = c.cell as usize;
    let bm = w.biome_mats[f.biome[i] as usize];
    let rock = || {
        if bm.rock != 0 {
            bm.rock
        } else {
            w.rock_near(i % f.n, i / f.n, ym, f.lift_at(i), c.strata_off, c.swell, seed)
        }
    };
    if rocky {
        return rock();
    }
    if depth < vsize + 0.01 {
        // The top voxel takes its biome from the fringed cell, so biome edges
        // interlock instead of drawing a line.
        let bm = w.biome_mats[f.biome[c.fringe as usize] as usize];
        return if c.street != 0 {
            c.street
        } else if c.laid != 0 {
            c.laid
        } else if c.lying && c.h > f.sea + 0.5 {
            // Snow lying this season, on whatever this biome's ground is
            // (world/season.rs). Not on a street or a laid floor, which are
            // swept, and not on a lake bed.
            crate::world::material::SNOW
        } else if c.slope > 1.1 {
            bm.subsurface
        } else {
            w.realm_ground(c.cell as usize, bm.surface)
        };
    }
    for l in f.layers.get(i).into_iter().flatten() {
        if l.mat != 0 && depth >= l.depth() && depth < l.depth() + l.thick() {
            return l.mat;
        }
    }
    if depth < c.dirt {
        bm.subsurface
    } else {
        rock()
    }
}

/// Hollow tunnels out of a padded chunk: round in section with a rough wall and a
/// flat floor a little below the centre, so they can be walked.
pub(super) fn carve_tubes(tubes: &[super::fields::Tube], v: &mut [Mat; PAD3], o: Vec3, vsize: f32, seed: u32) {
    for t in tubes {
        let r = t.r * 1.2;
        let lo = t.a.min(t.b) - Vec3::splat(r);
        let hi = t.a.max(t.b) + Vec3::splat(r);
        let idx = |m: f32, o: f32| ((m - o) / vsize).floor() as i32;
        let (x0, x1) = (idx(lo.x, o.x).max(0), idx(hi.x, o.x).min(PAD as i32 - 1));
        let (y0, y1) = (idx(lo.y, o.y).max(0), idx(hi.y, o.y).min(PADY as i32 - 1));
        let (z0, z1) = (idx(lo.z, o.z).max(0), idx(hi.z, o.z).min(PAD as i32 - 1));
        if x0 > x1 || y0 > y1 || z0 > z1 {
            continue;
        }
        let ab = t.b - t.a;
        for py in y0..=y1 {
            for pz in z0..=z1 {
                for px in x0..=x1 {
                    let p = o + (Vec3::new(px as f32, py as f32, pz as f32) + 0.5) * vsize;
                    let (c, _) = crate::util::seg_near3(t.a, t.b, p);
                    // The noise only moves the wall by up to 18%: skip it outside that.
                    let d2 = (p - c).length_squared();
                    if d2 >= r * r {
                        continue;
                    }
                    let wall = t.r * (1.0 + 0.18 * perlin3(p.x * 0.35, p.y * 0.35, p.z * 0.35, seed));
                    // Vertical segments (skylights) have no floor.
                    let floor_ok = ab.y.abs() > ab.x.abs() + ab.z.abs() || p.y > c.y - t.r * 0.55;
                    if (p - c).length_squared() < wall * wall && floor_ok {
                        v[pidx(px as usize, py as usize, pz as usize)] = AIR;
                    }
                }
            }
        }
    }
    // Linings: the rock left in a shell over the roof of a lined tunnel
    // takes the lining (glowing ceilings). After all carving, so a lining
    // never fills another tunnel.
    for t in tubes.iter().filter(|t| t.lining != 0 || t.wall != 0) {
        let r = t.r * 1.2 + 0.75;
        let lo = t.a.min(t.b) - Vec3::splat(r);
        let hi = t.a.max(t.b) + Vec3::splat(r);
        let idx = |m: f32, o: f32| ((m - o) / vsize).floor() as i32;
        let (x0, x1) = (idx(lo.x, o.x).max(0), idx(hi.x, o.x).min(PAD as i32 - 1));
        let (y0, y1) = (idx(lo.y, o.y).max(0), idx(hi.y, o.y).min(PADY as i32 - 1));
        let (z0, z1) = (idx(lo.z, o.z).max(0), idx(hi.z, o.z).min(PAD as i32 - 1));
        if x0 > x1 || y0 > y1 || z0 > z1 {
            continue;
        }
        for py in y0..=y1 {
            for pz in z0..=z1 {
                for px in x0..=x1 {
                    let i = pidx(px as usize, py as usize, pz as usize);
                    if v[i] == AIR {
                        continue;
                    }
                    let p = o + (Vec3::new(px as f32, py as f32, pz as f32) + 0.5) * vsize;
                    let (c, _) = crate::util::seg_near3(t.a, t.b, p);
                    if (p - c).length_squared() >= r * r {
                        continue;
                    }
                    // The top of the roof takes the lining, the rest of the
                    // shell (sides and floor) the wall.
                    // With a wall the lining grows in patches (glow-worm
                    // colonies), not over the whole roof.
                    let patch = t.wall == 0 || perlin3(p.x * 0.22, p.y * 0.22, p.z * 0.22, 9101) > 0.05;
                    if t.lining != 0 && p.y >= c.y + t.r * 0.45 && patch {
                        v[i] = t.lining;
                    } else if t.wall != 0 {
                        v[i] = t.wall;
                    } else if t.lining != 0 && p.y >= c.y + t.r * 0.1 {
                        v[i] = t.lining;
                    }
                }
            }
        }
    }
}

/// Write edits from this chunk and its 26 neighbours into a padded array.
/// Returns true if any edit made a voxel solid.
pub fn apply_edits(v: &mut [Mat; PAD3], cx: i32, cy: i32, cz: i32, edits: &EditMap) -> bool {
    let mut any = false;
    for dy in -1..=1 {
        for dz in -1..=1 {
            for dx in -1..=1 {
                let Some(list) = edits.get(&(cx + dx, cy + dy, cz + dz)) else {
                    continue;
                };
                for (&i, &m) in list {
                    let i = i as i32;
                    let (lx, lz, ly) = (i % 32, (i / 32) % 32, i / 1024);
                    let px = lx + dx * 32 + M as i32;
                    let py = ly + dy * 32 + MY as i32;
                    let pz = lz + dz * 32 + M as i32;
                    if (0..PAD as i32).contains(&px) && (0..PADY as i32).contains(&py) && (0..PAD as i32).contains(&pz) {
                        v[pidx(px as usize, py as usize, pz as usize)] = m;
                        any |= m != AIR;
                    }
                }
            }
        }
    }
    any
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An edit deep under the ground or high above it sits in a chunk the
    /// column would otherwise skip as all rock or all air; it must still be
    /// built, or the edit is lost each time the column is generated.
    #[test]
    fn edits_survive_in_skipped_chunks() {
        let g = Generator::new(WorldSpec::default());
        let (spawn, _) = g.spawn_point();
        let key = ColKey {
            lod: 0,
            x: (spawn.x * VPM) as i32 >> 5,
            z: (spawn.z * VPM) as i32 >> 5,
        };
        let plain = g.gen_column(key, None);
        assert!(plain.solid_below > 0, "spawn column should have solid chunks below its surface");
        let top_cy = plain.count - 1;
        assert!(plain.chunks.iter().all(|c| c.0 != 0 && c.0 != top_cy), "test needs skipped chunks at the bottom and top");
        // A dug voxel in the bottom chunk and a placed one in the top chunk.
        let mut edits = EditMap::default();
        edits.entry((key.x, 0, key.z)).or_default().insert((5 * 1024 + 5 * 32 + 5) as u16, AIR);
        edits.entry((key.x, top_cy, key.z)).or_default().insert((20 * 1024 + 5 * 32 + 5) as u16, STONE);
        let col = g.gen_column(key, Some(&edits));
        let at = |cy: i32, y: usize| col.chunks.iter().find(|c| c.0 == cy).map(|c| c.1[pidx(5 + M, y + MY, 5 + M)]);
        assert_eq!(at(0, 5), Some(AIR), "the dug voxel deep underground");
        assert_eq!(at(top_cy, 20), Some(STONE), "the placed voxel high above the terrain");
        assert_eq!(col.solid_below, plain.solid_below);
    }

    #[test]
    fn world_has_sea_land_and_hills() {
        let g = Generator::new(WorldSpec::default());
        let hs = g.height_grid(128);
        let sea = g.spec.sea_level_m;
        let below = hs.iter().filter(|&&h| h < sea).count() as f32 / hs.len() as f32;
        let max = hs.iter().cloned().fold(f32::MIN, f32::max);
        assert!(below > 0.2 && below < 0.75, "sea fraction {below}");
        assert!(max > sea + 25.0, "highest point {max}");
    }

    #[test]
    fn lod_columns_are_consistent() {
        let g = Generator::new(WorldSpec::default());
        let (p, _) = g.spawn_point();
        let key = ColKey {
            lod: 0,
            x: (p.x * VPM) as i32 / 32,
            z: (p.z * VPM) as i32 / 32,
        };
        let cg = g.gen_column(key, None);
        assert!(!cg.chunks.is_empty());
        assert!(cg.solid_below > 0);
        assert_eq!(cg.count, 16);
    }
}

#[cfg(test)]
mod ground_cache_tests {
    use super::*;

    /// The column-height cache must answer exactly what a fresh evaluation
    /// would, for any column: the slot is a hash of both axes, so a wrong
    /// mix would hand one column another's ground and bodies would stand in
    /// the air a few metres away.
    #[test]
    fn cached_column_heights_match_the_real_ones() {
        let gen = Generator::new(crate::world::spec::WorldSpec::default());
        // Enough columns to evict each slot many times over, and in an order
        // that revisits them.
        for pass in 0..3 {
            for k in 0..40_000i32 {
                let (x, z) = ((k * 37) % 5_000 - 2_500, (k * 101) % 5_000 - 2_500);
                let want = gen.column((x as f32 + 0.5) * VOXEL, (z as f32 + 0.5) * VOXEL).h;
                let got = gen.column_h(x, z);
                assert_eq!(got.to_bits(), want.to_bits(), "pass {pass} at {x},{z}");
            }
        }
    }

    /// A second world's cache does not answer for the first: each generator
    /// gets its own epoch.
    #[test]
    fn another_world_does_not_inherit_the_cache() {
        let a = Generator::new(crate::world::spec::WorldSpec { seed: 1, ..Default::default() });
        let b = Generator::new(crate::world::spec::WorldSpec { seed: 2, ..Default::default() });
        let mut differ = 0;
        for k in 0..200i32 {
            let (x, z) = (k * 13, k * 7);
            let ha = a.column_h(x, z);
            let hb = b.column_h(x, z);
            assert_eq!(hb.to_bits(), b.column((x as f32 + 0.5) * VOXEL, (z as f32 + 0.5) * VOXEL).h.to_bits());
            assert_eq!(a.column_h(x, z).to_bits(), ha.to_bits());
            differ += (ha != hb) as u32;
        }
        // Half of them are flat sea in both worlds; what matters is that the
        // heights that do differ are each world's own.
        assert!(differ > 50, "two seeds should mostly differ, {differ} of 200 did");
    }
}
