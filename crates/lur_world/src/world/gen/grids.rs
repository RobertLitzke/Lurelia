//! Whole-world grids the renderer and the map read: height, shore, lushness,
//! water and mist, and the river buffers.

use super::*;

impl Generator {
    pub fn height_grid(&self, n: usize) -> Vec<f32> {
        let cell = self.spec.size_m / n as f32;
        let mut out = vec![0.0f32; n * n];
        let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
        let rows_per = n.div_ceil(threads);
        std::thread::scope(|s| {
            for (ti, chunk) in out.chunks_mut(rows_per * n).enumerate() {
                s.spawn(move || {
                    for (i, h) in chunk.iter_mut().enumerate() {
                        let row = ti * rows_per + i / n;
                        let col = i % n;
                        *h = self.height((col as f32 + 0.5) * cell, (row as f32 + 0.5) * cell);
                    }
                });
            }
        });
        // Under a tower the ground is what it stands on, not its top: the
        // water beside it is as deep as the sea round it.
        for (w, at) in self.worlds() {
            for t in &w.towers {
                let (tx, tz) = (t.x0 as f32 + at.x, t.z0 as f32 + at.y);
                let (x0, z0) = ((tx / cell).max(0.0) as usize, (tz / cell).max(0.0) as usize);
                let (x1, z1) = ((((tx + t.w as f32) / cell) as usize + 1).min(n), (((tz + t.w as f32) / cell) as usize + 1).min(n));
                for row in z0..z1 {
                    for col in x0.min(n)..x1 {
                        if let Some(u) = t.under_at((col as f32 + 0.5) * cell - at.x, (row as f32 + 0.5) * cell - at.y) {
                            let h = &mut out[row * n + col];
                            *h = h.min(u);
                        }
                    }
                }
            }
        }
        out
    }

    /// `surf::shore_texels` over the whole map, `m` texels a side: each
    /// texel from the tile under it, nothing off the tiles. Each tile's own
    /// texels are as big as the map's.
    pub fn shore_grid(&self, m: usize) -> Vec<[f32; 3]> {
        let tiles = self.worlds();
        let cell = self.spec.size_m / m as f32;
        let sides: Vec<usize> = tiles.iter().map(|(w, _)| ((w.f.size / cell).round() as usize).max(1)).collect();
        let texels: Vec<Vec<[f32; 3]>> = tiles.iter().zip(&sides).map(|((w, _), &mt)| super::surf::shore_texels(&w.f, mt)).collect();
        (0..m * m)
            .map(|i| {
                let (px, pz) = (((i % m) as f32 + 0.5) * cell, ((i / m) as f32 + 0.5) * cell);
                let Some((w, at)) = self.world_at(px, pz) else { return [0.0; 3] };
                let k = tiles.iter().position(|(t, _)| std::sync::Arc::ptr_eq(t, w)).unwrap_or(0);
                let mt = sides[k];
                let t = |v: f32| (((v / w.f.size) * mt as f32) as usize).min(mt - 1);
                texels[k].get(t(pz - at.y) * mt + t(px - at.x)).copied().unwrap_or([0.0; 3])
            })
            .collect()
    }

    /// The renderer's river buffers (`rivers::buffers`) for every tile, each
    /// moved to its corner.
    pub fn river_buffers(&self) -> (Vec<crate::world::drawn::RiverQuad>, Vec<crate::world::drawn::RiverQuad>, Vec<crate::world::drawn::Spray>) {
        let mut out = (Vec::new(), Vec::new(), Vec::new());
        for (w, at) in self.worlds() {
            let (cells, sheets, spots) = super::rivers::buffers_at(&w.f, at, out.2.len());
            out.0.extend(cells);
            out.1.extend(sheets);
            out.2.extend(spots);
        }
        out
    }

    /// The land's shade (site.rs `SiteChan::Shade`) over the whole world,
    /// `n` square, 1 (full sun) to 255 (none); 0 where no tile has site
    /// fields. Lingering snow reads it (scene.wgsl `snow_cover`).
    pub fn shade_grid(&self, n: usize) -> Option<Vec<u8>> {
        let tiles = self.worlds();
        if !tiles.iter().any(|(w, _)| w.site.is_some()) {
            return None;
        }
        let cell = self.spec.size_m / n as f32;
        Some(
            (0..n * n)
                .map(|k| {
                    let (px, pz) = (((k % n) as f32 + 0.5) * cell, ((k / n) as f32 + 0.5) * cell);
                    let Some((w, at)) = self.world_at(px, pz) else { return 0 };
                    w.site.as_ref().map_or(0, |s| (s.value(crate::world::site::SiteChan::Shade, px - at.x, pz - at.y) * 254.0).round() as u8 + 1)
                })
                .collect(),
        )
    }

    /// `site::lush_grid` over the whole map: None when no tile has a site.
    /// A tile without one is 128, which leans the grass neither way.
    pub fn lush_grid(&self, n: usize) -> Option<Vec<u8>> {
        let tiles = self.worlds();
        if !tiles.iter().any(|(w, _)| w.site.is_some()) {
            return None;
        }
        let cell = self.spec.size_m / n as f32;
        Some(
            (0..n * n)
                .map(|k| {
                    let (px, pz) = (((k % n) as f32 + 0.5) * cell, ((k / n) as f32 + 0.5) * cell);
                    let Some((w, at)) = self.world_at(px, pz) else { return 128 };
                    w.site.as_ref().map_or(128, |s| (s.lush(px - at.x, pz - at.y) * 255.0).round() as u8)
                })
                .collect(),
        )
    }

    /// Water colours: the palette (world shallow/deep, then two alternates
    /// from biomes; w = 0 where unset) and, per cell of an n x n grid, how far
    /// toward each alternate the water there leans.
    pub fn water_grid(&self, n: usize) -> ([[f32; 4]; 6], Vec<[f32; 2]>) {
        let mut pal = [[0.0f32; 4]; 6];
        let mut share = vec![[0.0f32; 2]; n * n];
        let Some(w) = &self.world else {
            return (pal, share);
        };
        if let Some(c) = &w.def.water {
            let (s, d) = c.linear();
            pal[0] = s;
            pal[1] = d;
        }
        // In an atlas a tile whose water differs from the start tile's takes
        // an alternate of its own (tiles with the same colour share one),
        // leaning in over `SEAM_BAND` either side of its edge.
        let own = |tw: &super::fields::World| {
            tw.def.water.as_ref().map(|c| c.linear()).unwrap_or_else(|| {
                let f = |c: [f32; 3]| [c[0], c[1], c[2], 1.0];
                (f(super::drawn::WATER_SHALLOW), f(super::drawn::WATER_DEEP))
            })
        };
        let mut tile_alts: Vec<(([f32; 4], [f32; 4]), Vec<usize>)> = Vec::new();
        for (k, t) in self.tiles.iter().enumerate() {
            let Some(tw) = t.gen.world.as_deref() else { continue };
            let c = own(tw);
            if c == own(w) {
                continue;
            }
            if let Some((_, ks)) = tile_alts.iter_mut().find(|(o, _)| *o == c) {
                ks.push(k);
            } else if tile_alts.len() < 2 {
                tile_alts.push((c, vec![k]));
            }
        }
        for (i, ((s, d), _)) in tile_alts.iter().enumerate() {
            pal[2 + i * 2] = *s;
            pal[3 + i * 2] = *d;
        }
        // The first biomes the world uses that colour their water, in the
        // alternates the tiles left.
        let mut alts: Vec<u8> = Vec::new();
        let mut used = vec![false; w.lib.biomes.len()];
        let worlds: Vec<&super::fields::World> = if self.tiles.is_empty() { vec![w] } else { self.tiles.iter().filter_map(|t| t.gen.world.as_deref()).collect() };
        for tw in &worlds {
            for &b in &tw.f.biome {
                used[b as usize] = true;
            }
        }
        for (i, b) in w.lib.biomes.iter().enumerate() {
            if let (true, Some(c)) = (used[i], b.water) {
                let slot = tile_alts.len() + alts.len();
                if slot < 2 {
                    let (s, d) = c.linear();
                    pal[2 + slot * 2] = s;
                    pal[3 + slot * 2] = d;
                    alts.push(i as u8);
                }
            }
        }
        if alts.is_empty() && tile_alts.is_empty() {
            return (pal, share);
        }
        let cell = self.spec.size_m / n as f32;
        // Each tile alternate's share: 1 over its tiles, blurred across the
        // seams.
        let mut tile_share: Vec<Vec<f32>> = tile_alts
            .iter()
            .map(|(_, ks)| {
                (0..n * n)
                    .map(|i| {
                        let (px, pz) = ((i % n) as f32 * cell + cell * 0.5, (i / n) as f32 * cell + cell * 0.5);
                        let k = self.tiles.iter().position(|t| px >= t.at.x && pz >= t.at.y && px < t.at.x + t.size_vox as f32 * VOXEL && pz < t.at.y + t.size_vox as f32 * VOXEL);
                        if k.is_some_and(|k| ks.contains(&k)) { 1.0 } else { 0.0 }
                    })
                    .collect()
            })
            .collect();
        for s in tile_share.iter_mut() {
            crate::util::blur(s, n, ((super::drawn::SEAM_BAND / cell) as i32).max(1));
        }
        let sea = self.spec.sea_level_m;
        let mut biome: Vec<u8> = (0..n * n).map(|i| self.biome_at((i % n) as f32 * cell + cell * 0.5, (i / n) as f32 * cell + cell * 0.5)).collect();
        // Inland water (a cenote, a lake: below sea level but not joined to
        // the open sea) takes the colour of the biome round its shore; the
        // cells under it are all seabed.
        let wet: Vec<bool> = (0..n * n)
            .map(|i| self.ground_under((i % n) as f32 * cell + cell * 0.5, (i / n) as f32 * cell + cell * 0.5) < sea)
            .collect();
        let mut comp = vec![u32::MAX; n * n];
        let mut next = 0u32;
        let nb = |i: usize| -> Vec<usize> {
            let (x, z) = ((i % n) as i32, (i / n) as i32);
            [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)]
                .iter()
                .filter_map(|(dx, dz)| {
                    let (nx, nz) = (x + dx, z + dz);
                    (nx >= 0 && nz >= 0 && (nx as usize) < n && (nz as usize) < n).then(|| nz as usize * n + nx as usize)
                })
                .collect()
        };
        for start in 0..n * n {
            if !wet[start] || comp[start] != u32::MAX {
                continue;
            }
            let mut cells = Vec::new();
            let mut stack = vec![start];
            comp[start] = next;
            let mut open = false;
            let mut shore: std::collections::HashMap<u8, u32> = std::collections::HashMap::new();
            while let Some(i) = stack.pop() {
                cells.push(i);
                let (x, z) = (i % n, i / n);
                open |= x == 0 || z == 0 || x == n - 1 || z == n - 1;
                for j in nb(i) {
                    if wet[j] {
                        if comp[j] == u32::MAX {
                            comp[j] = next;
                            stack.push(j);
                        }
                    } else {
                        *shore.entry(biome[j]).or_default() += 1;
                    }
                }
            }
            next += 1;
            if !open {
                // Ties go to the lower biome index: a HashMap's order differs per
                // process, and the `--map` check needs the same world every run.
                if let Some((&bi, _)) = shore.iter().max_by_key(|&(&b, &c)| (c, std::cmp::Reverse(b))) {
                    for i in cells {
                        biome[i] = bi;
                    }
                }
            }
        }
        // The biome alternates' shares, in the slots after the tiles'.
        let mut slots: Vec<Vec<f32>> = tile_share;
        for bi in &alts {
            let mut a: Vec<f32> = biome.iter().map(|b| if b == bi { 1.0 } else { 0.0 }).collect();
            crate::util::blur(&mut a, n, ((6.0 / cell) as i32).max(1));
            slots.push(a);
        }
        for i in 0..n * n {
            share[i] = [slots.first().map_or(0.0, |s| s[i]), slots.get(1).map_or(0.0, |s| s[i])];
        }
        (pal, share)
    }

    /// How misty each of `n` x `n` cells over the world is (0..1), from its
    /// biome, blurred over about 40 m so banks thin out at their edges and
    /// spill a little past the shore. The noise island has no biomes: all 0.
    pub fn mist_grid(&self, n: usize) -> Vec<f32> {
        let mut out = vec![0.0f32; n * n];
        let Some(w) = &self.world else { return out };
        let cell = self.spec.size_m / n as f32;
        for z in 0..n {
            for x in 0..n {
                let (px, pz) = ((x as f32 + 0.5) * cell, (z as f32 + 0.5) * cell);
                let Some((tw, at)) = self.world_at(px, pz) else { continue };
                let biome = w.lib.biomes.get(self.biome_at(px, pz) as usize).map_or(0.0, |b| b.mist.clamp(0.0, 1.0));
                out[z * n + x] = biome.max(tw.realm_mist_at(px - at.x, pz - at.y));
            }
        }
        // Two tiles' biomes need not agree on mist: near a seam it eases
        // into a blur as wide as the seam band, so a bank thins across the
        // seam instead of stopping on its line.
        if self.tiles.len() > 1 {
            let mut soft = out.clone();
            crate::util::blur(&mut soft, n, ((super::drawn::SEAM_BAND / cell) as i32).max(1));
            for z in 0..n {
                for x in 0..n {
                    let d = self.seam_dist((x as f32 + 0.5) * cell, (z as f32 + 0.5) * cell);
                    let k = 1.0 - smoothstep(0.0, super::drawn::SEAM_BAND, d);
                    let i = z * n + x;
                    out[i] += (soft[i] - out[i]) * k;
                }
            }
        }
        // Sea fog: over open water a misty coast's mist drifts out for a
        // hundred metres or so, so sea stacks stand in it rather than beside it.
        let mut wide = out.clone();
        crate::util::blur(&mut wide, n, ((80.0 / cell) as i32).max(1));
        let sea = self.spec.sea_level_m;
        // Only the open sea: water joined to the edge of the map. A flooded
        // sinkhole inland is below sea level too, and would fill with fog.
        let mut open = vec![false; n * n];
        let wet: Vec<bool> = (0..n * n)
            .map(|i| self.ground_under((i % n) as f32 * cell + cell * 0.5, (i / n) as f32 * cell + cell * 0.5) < sea)
            .collect();
        let mut stack: Vec<usize> = (0..n * n).filter(|&i| wet[i] && (i % n == 0 || i % n == n - 1 || i / n == 0 || i / n == n - 1)).collect();
        while let Some(i) = stack.pop() {
            if open[i] {
                continue;
            }
            open[i] = true;
            let (x, z) = (i % n, i / n);
            for (dx, dz) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
                let (nx, nz) = (x as i32 + dx, z as i32 + dz);
                if nx >= 0 && nz >= 0 && (nx as usize) < n && (nz as usize) < n {
                    let j = nz as usize * n + nx as usize;
                    if wet[j] && !open[j] {
                        stack.push(j);
                    }
                }
            }
        }
        for i in 0..n * n {
            if open[i] {
                out[i] = out[i].max((wide[i] * 4.0).min(0.8));
            }
        }
        let r = ((20.0 / cell) as i32).max(1);
        crate::util::blur(&mut out, n, r);
        // Spray hangs round the foot of a waterfall, more for a bigger drop.
        let falls: Vec<(super::falls::Fall, Vec2)> = if self.tiles.is_empty() {
            w.f.falls.iter().map(|f| (f.clone(), Vec2::ZERO)).collect()
        } else {
            self.tiles.iter().filter_map(|t| t.gen.world.as_ref().map(|tw| (tw, t.at))).flat_map(|(tw, at)| tw.f.falls.iter().map(move |f| (f.clone(), at))).collect()
        };
        for (fall, at) in &falls {
            let drop = fall.lip.y - fall.foot;
            let k = (drop / 25.0).clamp(0.25, 1.0);
            let reach = 8.0 + fall.width + drop * 0.3;
            for z in 0..n {
                for x in 0..n {
                    let p = glam::Vec2::new((x as f32 + 0.5) * cell, (z as f32 + 0.5) * cell);
                    let d = p.distance(glam::Vec2::new(fall.splash.x + at.x, fall.splash.z + at.y)) / reach;
                    if d < 2.0 {
                        out[z * n + x] = out[z * n + x].max(k * (-d * d * 2.0).exp());
                    }
                }
            }
        }
        out
    }
}
