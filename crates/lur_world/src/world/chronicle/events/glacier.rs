use crate::world::fields::Water;
use crate::world::chronicle::geom::{densify, each_near};
use crate::world::chronicle::{EventCtx, Process};
use crate::world::fields::{Fields, Poi, Pos};
use crate::world::noise::{perlin2, smoothstep};
use glam::Vec2;
use serde::Deserialize;

/// A living glacier: a tongue of ice lying in a valley along `path` (head
/// first), its surface at `top` (absolute m) at the head falling to
/// `top_end` at the snout. With `snout` (m) the last stretch rolls over
/// in a rounded, convex lobe down to a toe cliff `face` m high, and with
/// `lobe` (m) the margins end that much sooner than the middle, so the
/// terminus is round in plan; left at 0 the ice stops in a sheer face, as
/// first written. Only raises the
/// ground. `glaciate` and `trough` cut the valley the ice has left; this is
/// the ice still in it.
///
/// The surface is domed across the flow, thinning toward the margins, and
/// cut by crevasses (`crevasses`, 0 to 1): across the flow near the snout
/// and where the ice speeds up, splaying from the margins elsewhere. Their
/// floors take `blue`. A medial moraine (`moraine`) runs down the middle as
/// a dark stripe of rubble, and the margins carry lateral moraines of it.
///
/// Every cell of ice joins the region `region` (the event's `name`), so a
/// biome rule can give it a biome whose `rock` is glacier ice: the column
/// under the surface, the snout face and anything bored into it (a cave
/// `network` at a height inside the ice) are then ice right through.
///
/// Names `<name>_head`, `<name>_snout` (on the face, facing out of it),
/// `<name>_foot` (on the ground 25 m out from the face) and `<name>_1` ..
/// `_9` down the tongue on its surface.
#[derive(Deserialize, Debug)]
pub struct Glacier {
    name: String,
    path: Vec<Pos>,
    width: f32,
    #[serde(default)]
    width_end: Option<f32>,
    /// Absolute height of the ice surface at the head (m).
    top: f32,
    /// At the top of the snout face.
    top_end: f32,
    /// How much lower the margins are than the middle (m).
    #[serde(default = "default_dome")]
    dome: f32,
    ice: crate::library::MatName,
    #[serde(default)]
    blue: Option<crate::library::MatName>,
    #[serde(default)]
    moraine: Option<crate::library::MatName>,
    #[serde(default = "default_crevasses")]
    crevasses: f32,
    /// Length of the rounded snout (m); 0, a sheer face at the end.
    #[serde(default)]
    snout: f32,
    /// Height of the ice cliff at the toe of a rounded snout (m).
    #[serde(default)]
    face: f32,
    /// How much sooner the margins end than the middle (m).
    #[serde(default)]
    lobe: f32,
    #[serde(default = "crate::defaults::meander")]
    meander: f32,
    #[serde(default)]
    region: Option<String>,
    #[serde(default)]
    poi: Option<String>,
}

fn default_dome() -> f32 {
    8.0
}
fn default_crevasses() -> f32 {
    0.6
}

impl Process for Glacier {
    fn apply(&self, cx: &mut EventCtx) -> Result<String, String> {
        let pts: Vec<Vec2> = cx.points(&self.path)?;
        if pts.len() < 2 {
            return Ok("skipped".into());
        }
        let line = densify(&pts, self.meander, cx.seed);
        let ice = cx.mat(&self.ice)?;
        let blue = self.blue.as_ref().map(|m| cx.mat(m)).transpose()?.unwrap_or(ice);
        let moraine = self.moraine.as_ref().map(|m| cx.mat(m)).transpose()?;
        let (seed, cause) = (cx.seed, cx.cause);
        let rid = cx.f.region_id(self.region.as_deref().unwrap_or(&self.name));
        let n = line.len();
        let mut along = vec![0.0f32; n];
        for k in 1..n {
            along[k] = along[k - 1] + line[k].distance(line[k - 1]);
        }
        let total = along[n - 1].max(1.0);
        let width_end = self.width_end.unwrap_or(self.width);
        let half_at = |t: f32| 0.5 * (self.width + (width_end - self.width) * t);
        let top_at = |t: f32| self.top + (self.top_end - self.top) * t;
        let dir = |k: usize| {
            let (a, b) = if k + 1 < n { (line[k], line[k + 1]) } else { (line[k - 1], line[k]) };
            (b - a).normalize_or_zero()
        };
        let reach = 0.5 * self.width.max(width_end) * 1.3 + 12.0;
        let f: &mut Fields = &mut cx.f;
        // Each cell's nearest point on the line, as in `trough`.
        let mut near: Vec<(f32, u32)> = vec![(f32::MAX, 0); f.n * f.n];
        let mut touched: Vec<usize> = Vec::new();
        for (k, p) in line.iter().enumerate() {
            each_near(f, *p, reach, |_f: &mut Fields, i, d, _| {
                let e = &mut near[i];
                if e.0 == f32::MAX {
                    touched.push(i);
                }
                if d < e.0 {
                    *e = (d, k as u32);
                }
            });
        }
        let (mut cells, mut face, mut cracked) = (0usize, 0usize, 0usize);
        let mut thickest = 0.0f32;
        for i in touched {
            let (_, k) = near[i];
            let k = k as usize;
            let p = f.centre(i);
            let d0 = dir(k);
            let v = p - line[k];
            let ahead = v.dot(d0);
            let side = v.perp_dot(d0);
            let s = (along[k] + if k == n - 1 || k == 0 { ahead } else { 0.0 }).clamp(-total, total + 10.0);
            let t = (s / total).clamp(0.0, 1.0);
            // Margins wander in long bays and short lobes, and the ice
            // narrows into its source at the head.
            let half = half_at(t) * (1.0 + 0.22 * perlin2(p.x * 0.008, p.y * 0.008, seed) + 0.1 * perlin2(p.x * 0.025, p.y * 0.025, seed + 9))
                + 4.0 * perlin2(p.x * 0.06, p.y * 0.06, seed + 1);
            let half = half * (0.55 + 0.45 * smoothstep(0.0, 0.25, t));
            // Behind the head the ice ends in a rounded cap, not a cut.
            let back = (-s).max(0.0);
            let q = (side * side + back * back).sqrt() / half.max(4.0);
            if q >= 1.0 {
                continue;
            }
            // The snout: the face stands where the line ends, ragged across
            // the tongue, and the ice behind it rises a little toward it
            // (seracs leaning out). Past it, nothing.
            let past = s - total + 4.0 * perlin2(side * 0.05, 1.3, seed + 2) + 2.5 * perlin2(side * 0.21, 4.1, seed + 3) + self.lobe * q * q;
            if past > 0.0 {
                continue;
            }
            let mut top = top_at(t) - self.dome * q * q;
            // Thin, rounded edges where the ice laps the valley side.
            top -= smoothstep(0.82, 1.0, q) * self.dome * 0.8;
            // The surface rolls in long waves (ogives) down the flow.
            top += 0.8 * (s * 0.09 + perlin2(p.x * 0.02, p.y * 0.02, seed + 4) * 2.0).sin();
            // The snout rolls over: convex down to the toe cliff, so it
            // reads as a tongue of ice, not a block cut off.
            let toe = self.snout > 0.0;
            if toe {
                let k = (-past / self.snout).clamp(0.0, 1.0);
                let ground = f.h[i];
                top = top.min(ground + self.face + (top - ground - self.face).max(0.0) * k.sqrt());
            }
            // With a rounded snout the margins thin to nothing too, so the
            // ice slopes down onto its moraines instead of standing in walls.
            if toe {
                let m = smoothstep(1.0, 0.72, q);
                top = f.h[i] + (top - f.h[i]).max(0.0) * m.sqrt();
            }
            if top <= f.h[i] + 0.3 {
                continue;
            }
            let ground = f.h[i];
            let mut surf = ice;
            // Crevasses: across the flow near the snout and on the steeper
            // reaches, splaying back from the margins along the rest.
            let near_snout = smoothstep(-160.0, -20.0, s - total);
            let margin = smoothstep(0.55, 0.9, q);
            let along_w = s * 0.32 + side * (0.45 * margin * side.signum()) + perlin2(p.x * 0.04, p.y * 0.04, seed + 5) * 2.5;
            let crack = smoothstep(0.9, 0.985, along_w.sin().abs());
            let strength = self.crevasses * (near_snout * 0.9 + margin * 0.7).min(1.0) * (0.6 + 0.4 * perlin2(p.x * 0.015, p.y * 0.015, seed + 6).abs() * 2.0).min(1.0);
            let mut cut = crack * strength;
            // Near the snout the ice breaks up into seracs: cracks along the
            // flow as well as across it, and the blocks between them stand
            // at their own heights.
            if toe {
                let lengthwise = smoothstep(0.88, 0.97, (side * 0.3 + perlin2(p.x * 0.03, p.y * 0.03, seed + 11) * 2.0).sin().abs());
                cut = cut.max(lengthwise * near_snout * self.crevasses);
                top += near_snout * 2.5 * perlin2(p.x * 0.17, p.y * 0.17, seed + 12);
            }
            if cut > 0.35 {
                top -= 2.0 + 4.0 * cut;
                surf = blue;
                cracked += 1;
            }
            if let Some(m) = moraine {
                // Medial moraine down the middle, lateral ones at the edges.
                let mid = (side - half * 0.12 * perlin2(s * 0.01, 2.0, seed + 7)).abs();
                if mid < 3.0 + 1.5 * perlin2(p.x * 0.1, p.y * 0.1, seed + 8) || q > 0.9 {
                    surf = m;
                    top += 0.4;
                }
            }
            thickest = thickest.max(top - ground);
            f.h[i] = top;
            f.surface[i] = surf;
            f.region[i] = rid;
            f.cause[i] = cause;
            f.water[i] = Water::None;
            // The face: a cliff the last few metres, so its columns are
            // drawn as the biome's rock (the ice) right down.
            let edge = if toe { -(2.0 + self.snout * 0.04) } else { -5.0 };
            f.cliff[i] = if past > edge { 1.0 } else { 0.0 };
            if past > edge {
                face += 1;
            }
            cells += 1;
        }
        // Names down the tongue, and the snout facing out of it.
        let at = |s: f32| {
            let k = along.iter().position(|&a| a >= s).unwrap_or(n - 1);
            (line[k], dir(k))
        };
        let (head, hd) = at(0.0);
        cx.seat(&format!("{}_head", self.name), head, Some(bearing(-hd)));
        for j in 1..=9 {
            let (p, _) = at(total * j as f32 / 10.0);
            cx.seat(&format!("{}_{j}", self.name), p, None);
        }
        let (end, ed) = (line[n - 1], dir(n - 1));
        cx.seat(&format!("{}_snout", self.name), end, Some(bearing(ed)));
        cx.seat(&format!("{}_foot", self.name), end + ed * 25.0, Some(bearing(-ed)));
        if let Some(poi) = &self.poi {
            cx.pois.push(Poi { name: poi.clone(), pos: line[n / 2], cause });
        }
        Ok(format!("glacier {total:.0} m long, {cells} m2 of ice, {cracked} m2 crevassed, face {face} m2, up to {thickest:.0} m thick"))
    }
}

/// Compass bearing (0 north, 90 east) of a direction on the map.
fn bearing(d: Vec2) -> f32 {
    crate::util::bearing(d).to_degrees().rem_euclid(360.0)
}
