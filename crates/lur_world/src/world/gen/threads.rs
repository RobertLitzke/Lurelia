//! Thin things drawn as threads rather than voxels: twigs, structure details
//! and rails.

use super::*;

impl Generator {
    /// The threads (mesh/lean.rs) of chunk `cy` of column `key`: each leaning
    /// limb of `trees` (from `tube_trees`) that passes near it, in the padded
    /// chunk's voxel coordinates. The hull is the radius stamp.rs draws a
    /// tube limb to, so the thread covers exactly the voxels of its stem.
    pub fn threads(trees: &[Tree], key: ColKey, cy: i32) -> Vec<crate::mesh::Thread> {
        let step = 1i32 << key.lod;
        let vsize = VOXEL * step as f32;
        let base = Vec3::new((key.x * CHUNK - M as i32) as f32, (cy * CHUNK - MY as i32) as f32, (key.z * CHUNK - M as i32) as f32);
        let to = |p: Vec3| p / vsize - base;
        let (lo, hi) = (Vec3::splat(-1.0), Vec3::new(PAD as f32 + 1.0, PADY as f32 + 1.0, PAD as f32 + 1.0));
        // Past the first two levels a twig shorter than a voxel is one or
        // two voxels of stem: a tube through them adds nothing to see, and
        // a coarse chunk holds tens of thousands of them (a million quads).
        let short = |pa: Vec3, pb: Vec3| key.lod >= 2 && pa.distance_squared(pb) < 1.0;
        let mut out = Vec::new();
        for t in trees {
            // Stalks drawn as `Rib` shapes in a tube material (a palm's
            // frond stalks) are threads of that material too.
            for b in &t.blobs {
                let Some(span) = b.stalk() else { continue };
                let (pa, pb) = (to(b.c), to(b.c + span));
                let hull = b.r.max(0.62 * vsize) / vsize;
                let d = (pb - pa).normalize_or_zero();
                if short(pa, pb) || pa.max(pb).cmplt(lo - hull).any() || pa.min(pb).cmpgt(hi + hull).any() || d.abs().max_element() > 0.995 {
                    continue;
                }
                out.push(crate::mesh::Thread {
                    a: pa,
                    b: pb,
                    r: b.r / vsize,
                    hull,
                    mat: b.mat,
                    lone: false,
                    owned: false,
                });
            }
            if t.branches.is_empty() {
                continue;
            }
            // A tube-barked plant's limbs are all threads, of any tube
            // material; another plant's sticks (limbs under `sticks`) are
            // threads of its bark, which its trunk is made of too (`lone`).
            let tube = matlib::tubes(t.bark);
            // A deciduous tree in leaf hides its twigs: their thin line of
            // voxels stays, but the tubes wait for the leaves to fall.
            let hidden = !tube && !t.tube_limbs && t.autumn != AIR && t.leaf != AIR;
            for &(a, b, r) in &t.branches {
                if !tube && (hidden || r >= t.sticks) {
                    continue;
                }
                let (pa, pb) = (to(a), to(b));
                let hull = r.max(0.62 * vsize) / vsize;
                let rv = r / vsize;
                if rv > crate::mesh::THREAD_MAX_R || short(pa, pb) || pa.max(pb).cmplt(lo - hull).any() || pa.min(pb).cmpgt(hi + hull).any() {
                    continue;
                }
                // Straight up or along an axis: the voxel faces' own bevel
                // already draws it round.
                let d = (pb - pa).normalize_or_zero();
                if d.abs().max_element() > 0.995 {
                    continue;
                }
                out.push(crate::mesh::Thread {
                    a: pa,
                    b: pb,
                    r: rv,
                    hull,
                    mat: if tube { 0 } else { t.bark },
                    lone: !tube,
                    owned: false,
                });
            }
        }
        out
    }

    /// All the threads of chunk `cy` of column `key`: thin plant stems (from
    /// `tube_trees`), thin route rails and structures' segments. With them,
    /// one flag per padded voxel for the voxels the segments drew
    /// (`Shape::thread_vox`), the only ones an `owned` thread may hide; empty
    /// when no structure segment reaches the chunk.
    pub fn chunk_threads(&self, trees: &[Tree], key: ColKey, cy: i32) -> (Vec<crate::mesh::Thread>, Vec<bool>) {
        let mut out = Self::threads(trees, key, cy);
        let mut own = Vec::new();
        // Threads are in the chunk's own voxels, so a tile's need no shifting.
        let (g, key) = match self.tile_key(key) {
            Some((t, k)) => (&t.gen, k),
            None if !self.tiles.is_empty() => return (out, own),
            None => (self, key),
        };
        g.rail_threads(key, cy, &mut out);
        g.structure_threads(key, cy, &mut out, &mut own);
        (out, own)
    }

    /// The `segment` pieces of the structures placed near chunk `cy` of
    /// column `key` (rigging, spokes, braces), turned and moved as the
    /// structure is (`draw_structures`), as threads.
    fn structure_threads(&self, key: ColKey, cy: i32, out: &mut Vec<crate::mesh::Thread>, own: &mut Vec<bool>) {
        let Some(w) = &self.world else { return };
        let step = 1i32 << key.lod;
        let vsize = VOXEL * step as f32;
        let base = Vec3::new((key.x * CHUNK - M as i32) as f32, (cy * CHUNK - MY as i32) as f32, (key.z * CHUNK - M as i32) as f32);
        let (x0, z0) = ((base.x - 1.0) * vsize, (base.z - 1.0) * vsize);
        let (x1, z1) = ((base.x + PAD as f32 + 1.0) * vsize, (base.z + PAD as f32 + 1.0) * vsize);
        for k in w.placed_near(x0, z0, x1, z1) {
            if w.shown.get(k as usize).is_some_and(|s| !s.load(std::sync::atomic::Ordering::Relaxed)) {
                continue;
            }
            let p = &w.placed[k as usize];
            let s = &w.shapes[p.shape];
            if s.threads.is_empty() {
                continue;
            }
            let (sx, sz) = (s.size[0] as f32, s.size[2] as f32);
            // Local voxel units to the chunk's padded voxels: the quarter
            // turn of `shape::rotate`, taken on continuous coordinates.
            let to = |q: [f32; 3]| {
                let (rx, rz) = match p.rot & 3 {
                    0 => (q[0], q[2]),
                    1 => (sz - q[2], q[0]),
                    2 => (sx - q[0], sz - q[2]),
                    _ => (q[2], sx - q[0]),
                };
                let world = Vec3::new(p.origin[0] as f32 + rx, p.origin[1] as f32 + q[1], p.origin[2] as f32 + rz) / VPM;
                world / vsize - base
            };
            let scale = 1.0 / step as f32;
            let mut marked = false;
            for t in &s.threads {
                let (a, b) = (to(t.a), to(t.b));
                let hull = t.hull * scale + if step > 1 { 0.5 } else { 0.0 };
                let lo = a.min(b) - Vec3::splat(hull);
                let hi = a.max(b) + Vec3::splat(hull);
                if hi.x < 0.0 || hi.y < 0.0 || hi.z < 0.0 || lo.x > PAD as f32 || lo.y > PADY as f32 || lo.z > PAD as f32 {
                    continue;
                }
                let r = t.r * scale;
                let d = (b - a).normalize_or_zero();
                if r > crate::mesh::THREAD_MAX_R || d.abs().max_element() > 0.9999 {
                    continue;
                }
                out.push(crate::mesh::Thread {
                    a,
                    b,
                    r,
                    hull,
                    mat: t.mat,
                    lone: false,
                    owned: true,
                });
                if !marked {
                    marked = true;
                    if own.is_empty() {
                        *own = vec![false; PAD3];
                    }
                    let (w, d) = (s.size[0] as u32, s.size[2] as u32);
                    for &i in &s.thread_vox {
                        let (x, z, y) = (i % w, (i / w) % d, i / (w * d));
                        let c = to([x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5]).floor();
                        if c.x >= 0.0 && c.y >= 0.0 && c.z >= 0.0 && (c.x as usize) < PAD && (c.y as usize) < PADY && (c.z as usize) < PAD {
                            own[c.x as usize + c.y as usize * PAD * PAD + c.z as usize * PAD] = true;
                        }
                    }
                }
            }
        }
    }

    /// The thin rails of the routes passing chunk `cy` of column `key` (wire
    /// fences, rope handlines, guard rails: rails no thicker than THIN_RAIL
    /// either way), as threads along their centrelines. A rail that follows
    /// the ground is sampled every half metre.
    fn rail_threads(&self, key: ColKey, cy: i32, out: &mut Vec<crate::mesh::Thread>) {
        use super::route::kit::{Ground, Side};
        const THIN_RAIL: f32 = 0.4;
        let Some(w) = &self.world else { return };
        if w.ribbons.is_empty() {
            return;
        }
        let step = 1i32 << key.lod;
        let vsize = VOXEL * step as f32;
        let base = Vec3::new((key.x * CHUNK - M as i32) as f32, (cy * CHUNK - MY as i32) as f32, (key.z * CHUNK - M as i32) as f32);
        let to = |p: Vec3| p / vsize - base;
        let (x0, z0) = ((base.x - 1.0) * vsize, (base.z - 1.0) * vsize);
        let (x1, z1) = ((base.x + PAD as f32 + 1.0) * vsize, (base.z + PAD as f32 + 1.0) * vsize);
        let (y0, y1) = ((base.y - 1.0) * vsize, (base.y + PADY as f32 + 1.0) * vsize);
        for id in w.ribbons.near(x0, z0, x1, z1) {
            let Some(s) = w.ribbons.segs.get(id as usize) else { continue };
            let kit = &w.ribbons.kits[s.kit as usize];
            let follow = kit.ground == Ground::Follow;
            if !follow && (s.a.y.min(s.b.y) + kit.rise + 1.0 < y0 || s.a.y.max(s.b.y) - kit.drop - 1.0 > y1) {
                continue;
            }
            let (a2, b2) = (glam::Vec2::new(s.a.x, s.a.z), glam::Vec2::new(s.b.x, s.b.z));
            let len = a2.distance(b2);
            if len < 1e-3 {
                continue;
            }
            let dir = (b2 - a2) / len;
            let left = glam::Vec2::new(dir.y, -dir.x);
            for r in &kit.rails {
                let tall = r.to - r.from;
                if r.mat == 0 || r.thick > THIN_RAIL || tall > THIN_RAIL {
                    continue;
                }
                // Where the rail sits across the line (kit.rs `band`).
                let mid = (kit.half + r.out).max(0.0) + r.thick * 0.5;
                let sides: &[f32] = match r.side {
                    Side::Centre => &[0.0],
                    Side::Left => &[1.0],
                    Side::Right => &[-1.0],
                    Side::Both => &[1.0, -1.0],
                };
                let up = (r.from + r.to) * 0.5;
                let rv = (r.thick.min(tall) * 0.5) / vsize;
                let hull = (r.thick.hypot(tall) * 0.5) / vsize + 0.75;
                for &sg in sides {
                    let off = left * sg * mid;
                    let n = if follow { (len / 0.5).ceil().max(1.0) as usize } else { 1 };
                    let at = |k: usize| {
                        let t = k as f32 / n as f32;
                        let p = a2 + (b2 - a2) * t + off;
                        let y = if follow { self.column(p.x, p.y).h } else { s.a.y + (s.b.y - s.a.y) * t };
                        Vec3::new(p.x, y + up, p.y)
                    };
                    let mut prev = to(at(0));
                    for k in 1..=n {
                        let next = to(at(k));
                        let lo = prev.min(next) - Vec3::splat(hull);
                        let hi = prev.max(next) + Vec3::splat(hull);
                        let d = (next - prev).normalize_or_zero();
                        let inside = hi.x >= 0.0 && hi.y >= 0.0 && hi.z >= 0.0 && lo.x <= PAD as f32 && lo.y <= PADY as f32 && lo.z <= PAD as f32;
                        // Dead straight along an axis: its voxels are already a
                        // clean bar. Anything off it, however slightly, steps.
                        if inside && d.abs().max_element() <= 0.9999 {
                            out.push(crate::mesh::Thread {
                                a: prev,
                                b: next,
                                r: rv,
                                hull,
                                mat: r.mat,
                                lone: false,
                                owned: false,
                            });
                        }
                        prev = next;
                    }
                }
            }
        }
    }
}
