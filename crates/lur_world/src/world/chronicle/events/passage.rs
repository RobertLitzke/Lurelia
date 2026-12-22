use crate::world::chronicle::geom::densify;
use crate::world::chronicle::{EventCtx, Process};
use crate::world::fields::{Poi, Pos, Tube};
use super::lava_tube::Tubes;
use glam::{Vec2, Vec3};
use serde::Deserialize;

/// A level tunnel through rock at `height` m above sea along `path`: a cave
/// passage through a tower or a ridge, open wherever the path leaves the rock.
/// `lining` names a material for the rock over its roof (a glowing ceiling);
/// `shafts` vertical chimneys up to the surface, evenly along it.
/// `height` is the centre line; the floor is flat at `height - 0.55 * radius`
/// (`gen.rs` `carve_tubes`), which is where a `place` on the floor goes.
#[derive(Deserialize, Debug)]
pub struct Passage {
    path: Vec<Pos>,
    height: f32,
    /// The centre line's height at each path point instead of `height`
    /// everywhere: a stair down to a crypt.
    #[serde(default)]
    heights: Vec<f32>,
    radius: f32,
    #[serde(default)]
    lining: Option<crate::library::MatName>,
    #[serde(default)]
    shafts: u32,
    /// Material for the rock all round the passage, floor and walls (a dark
    /// wet stone); the lining still covers the top of the roof.
    #[serde(default)]
    wall: Option<crate::library::MatName>,
    /// How much the path wanders, metres (0: straight between the points).
    #[serde(default)]
    wander: f32,
    #[serde(default)]
    poi: Option<String>,
    /// The cave kind (library/caves/): its shape, rock, formations, light
    /// and animals. Left out, the tube is carved as a plain round bore.
    #[serde(default)]
    cave: Option<String>,
}

impl Process for Passage {
    fn apply(&self, cx: &mut EventCtx) -> Result<String, String> {
        let (seed, cause) = (cx.seed, cx.cause);
        let pts: Vec<Vec2> = cx.points(&self.path)?;
        let lining = self.lining.as_ref().map(|m| cx.mat(m)).transpose()?.unwrap_or(0);
        let wall = self.wall.as_ref().map(|m| cx.mat(m)).transpose()?.unwrap_or(0);
        let cave = crate::world::cave::kind(cx, self.cave.as_deref())?;
        let lining = if lining != 0 { lining } else { crate::world::cave::lining(cx, cave) };
        let line = if self.wander > 0.0 { densify(&pts, self.wander, seed) } else { pts.clone() };
        let y = cx.f.sea + self.height;
        if !self.heights.is_empty() && self.heights.len() != pts.len() {
            cx.warnings.push(format!("passage: {} heights for {} points; using `height`", self.heights.len(), pts.len()));
        }
        let sea = cx.f.sea;
        // The height `t` of the way along the path.
        let at = |t: f32| -> f32 {
            if self.heights.len() != pts.len() {
                return y;
            }
            let mut left = t * pts.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>();
            for (w, h) in pts.windows(2).zip(self.heights.windows(2)) {
                let len = w[0].distance(w[1]);
                if left <= len {
                    return sea + h[0] + (h[1] - h[0]) * left / len.max(1e-3);
                }
                left -= len;
            }
            sea + self.heights[pts.len() - 1]
        };
        let n = line.len();
        let mut inside = 0.0;
        let mut total = 0.0;
        for w in line.windows(2) {
            let d = w[0].distance(w[1]);
            total += d;
            let steps = (d / 2.0).ceil().max(1.0) as usize;
            for s in 0..steps {
                let p = w[0].lerp(w[1], (s as f32 + 0.5) / steps as f32);
                if cx.f.height(p.x, p.y) > y + self.radius {
                    inside += d / steps as f32;
                }
            }
        }
        let mut shafts = Vec::new();
        for s in 0..self.shafts {
            let k = ((s as f32 + 1.0) / (self.shafts as f32 + 1.0) * n as f32) as usize;
            let p = line[k.min(n - 1)];
            let top = cx.f.height(p.x, p.y) + 1.0;
            let y = at(k.min(n - 1) as f32 / (n - 1).max(1) as f32);
            shafts.push(Tube { a: Vec3::new(p.x, y, p.y), b: Vec3::new(p.x, top, p.y), r: self.radius * 0.6, lining: 0, wall: 0, cave, laid: false, along: 0.0 });
        }
        // Lined only under a real roof: where the rock over the tunnel is
        // thinner than the lining, it would show on the open ground.
        let fine = densify(&line, 0.0, seed);
        let fine: Vec<Vec2> = fine
            .windows(2)
            .flat_map(|w| {
                let steps = (w[0].distance(w[1]) / 2.0).ceil().max(1.0) as usize;
                (0..steps).map(move |s| w[0].lerp(w[1], s as f32 / steps as f32))
            })
            .chain(std::iter::once(line[n - 1]))
            .collect();
        // A built kind (`bays`) keeps its size and its square end, and counts
        // its bays from where the passage begins.
        let laid = crate::world::cave::built(cx, cave);
        let mut along = 0.0;
        let mut segs = Vec::new();
        let whole: f32 = fine.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>().max(1e-3);
        for w in fine.windows(2) {
            let (ya, yb) = (at(along / whole), at((along + w[0].distance(w[1])) / whole));
            let y = ya.max(yb);
            // Rock over it and to both sides, or one wall of the tunnel is open.
            let d = (w[1] - w[0]).normalize_or_zero();
            let side = Vec2::new(-d.y, d.x) * (self.radius + 2.0);
            let mid = (w[0] + w[1]) * 0.5;
            let roof = [w[0], w[1], mid, mid + side, mid - side].iter().map(|p| cx.f.height(p.x, p.y)).fold(f32::MAX, f32::min);
            let lined = if roof > y + self.radius * 1.2 + 2.5 { lining } else { 0 };
            segs.push(Tube { a: Vec3::new(w[0].x, ya, w[0].y), b: Vec3::new(w[1].x, yb, w[1].y), r: self.radius, lining: lined, wall, cave, laid, along });
            along += w[0].distance(w[1]);
        }
        if laid {
            let tall = cx.state.get::<crate::world::cave::Caves>().0[cave as usize - 1].shape.tall;
            crate::world::cave::clear_openings(cx, &segs, tall);
        }
        let tubes = &mut cx.state.get::<Tubes>().0;
        tubes.extend(segs);
        tubes.extend(shafts);
        if let Some(name) = &self.poi {
            cx.pois.push(Poi { name: name.clone(), pos: line[n / 2], cause });
        }
        Ok(format!("passage {total:.0} m long at {:.0} m above sea, {inside:.0} m of it in rock, {} shafts", self.height, self.shafts))
    }
}
