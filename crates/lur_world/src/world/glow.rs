//! The light that glowing things throw on what is round them.
//!
//! A material's `glow` only makes the material itself bright. One that also
//! has `casts` (library/README.md) lights its surroundings after dark:
//! candles, lanterns, lit windows, glass-ear fungi. Nothing has to be hung
//! by hand: once a world is built, `lights` finds every such voxel in the
//! structures it placed and leaves one light for each cluster of them
//! (`gap` metres apart), which `Game::prepare_lamps` sends to the renderer
//! with the `lamp` events' own.
//!
//! A structure with a `beacon` (a lighthouse) gets a turning beam as well.
//!
//! Houses nobody lives in stay dark: a structure that weathers and has stood
//! empty `EMPTY_YEARS` keeps only the light of what grows there
//! (`casts.always`), and a lighthouse that long without a keeper is out.

use crate::world::material::Mat;
use super::fields::{World, WorldLamp};
use super::shape::rotate;
use crate::library::{BeaconDef, CastsDef};
use crate::util::FxHashMap;
use glam::Vec3;

/// Years empty after which nobody is left to light a building's lamps.
const EMPTY_YEARS: f32 = 30.0;
/// A light this near one the world hung by hand is left out, metres.
const BY_HAND_M: f32 = 3.0;

/// One light thrown by glowing voxels.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Glow {
    pub lamp: WorldLamp,
    /// How much a flame's light wavers, 0 to 1.
    pub flicker: f32,
    /// How wide the soft halo in the air round it is, metres across.
    pub halo: f32,
    /// Where in its wavering it is, so no two flames keep time.
    pub phase: f32,
}

impl Glow {
    /// What its strength is multiplied by at `time` seconds.
    pub fn waver(&self, time: f32) -> f32 {
        if self.flicker <= 0.0 {
            return 1.0;
        }
        let t = time + self.phase;
        let w = 0.5 * (t * 5.3).sin() + 0.3 * (t * 9.1 + 1.7).sin() + 0.2 * (t * 17.9 + 0.6).sin();
        1.0 - self.flicker * (0.5 + 0.5 * w)
    }
}

/// A lighthouse's turning lamp.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Beacon {
    pub pos: Vec3,
    pub colour: [f32; 3],
    pub def: BeaconDef,
}

impl Beacon {
    /// The way each of its beams points at `time` seconds.
    pub fn dirs(&self, time: f32) -> impl Iterator<Item = Vec3> + '_ {
        let n = self.def.beams.max(1);
        let turn = time as f64 / self.def.period_s.max(1.0) as f64;
        (0..n).map(move |k| {
            let a = ((turn.fract() + k as f64 / n as f64) * std::f64::consts::TAU) as f32;
            Vec3::new(a.cos(), -self.def.dip, a.sin()).normalize()
        })
    }
}

/// sRGB bytes as linear light.
fn linear(c: [f32; 3]) -> [f32; 3] {
    c.map(|v| {
        let c = (v / 255.0).clamp(0.0, 1.0);
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    })
}

/// Squares of `size` metres with the points in each, to ask what is near.
struct Near {
    size: f32,
    cells: FxHashMap<(i32, i32), Vec<(Mat, Vec3)>>,
}

impl Near {
    fn new(size: f32) -> Near {
        Near { size, cells: Default::default() }
    }

    fn key(&self, p: Vec3) -> (i32, i32) {
        ((p.x / self.size).floor() as i32, (p.z / self.size).floor() as i32)
    }

    fn add(&mut self, tag: Mat, p: Vec3) {
        let k = self.key(p);
        self.cells.entry(k).or_default().push((tag, p));
    }

    /// Whether a point of `tag` lies within `r` (at most `size`) of `p`.
    fn any(&self, tag: Mat, p: Vec3, r: f32) -> bool {
        let (x, z) = self.key(p);
        (-1..=1).any(|i| (-1..=1).any(|j| self.cells.get(&(x + i, z + j)).is_some_and(|c| c.iter().any(|(t, q)| *t == tag && q.distance(p) < r))))
    }
}

/// The voxels `at` gathered into clusters no more than `gap` voxels from
/// their first: the middle of each.
fn clusters(at: &[Vec3], gap: f32) -> Vec<Vec3> {
    let mut out: Vec<(Vec3, Vec3, f32)> = Vec::new();
    for &p in at {
        match out.iter_mut().find(|c| c.0.distance(p) < gap) {
            Some(c) => {
                c.1 += p;
                c.2 += 1.0;
            }
            None => out.push((p, p, 1.0)),
        }
    }
    out.into_iter().map(|(_, sum, n)| sum / n).collect()
}

/// Every light the world's structures throw, and its beacons.
pub fn lights(w: &World) -> (Vec<Glow>, Vec<Beacon>) {
    let mut casts: Vec<Option<(CastsDef, [f32; 3])>> = vec![None; crate::world::material::IDS];
    for m in &w.lib.materials {
        if let (Some(c), Some(id)) = (&m.casts, w.lib.material(&m.name)) {
            casts[id as usize] = Some((c.clone(), linear(c.colour.unwrap_or(m.texture.base))));
        }
    }
    let (mut glows, mut beacons) = (Vec::new(), Vec::new());
    let widest = casts.iter().flatten().map(|c| c.0.gap).fold(BY_HAND_M, f32::max);
    let mut by_hand = Near::new(BY_HAND_M);
    for l in &w.lamps {
        by_hand.add(0, l.pos);
    }
    let mut lit = Near::new(widest);
    // Each shape's lights, in its own voxels, found once.
    let mut shapes: FxHashMap<usize, Vec<(Mat, Vec3)>> = Default::default();
    for (k, p) in w.placed.iter().enumerate() {
        // What comes and goes by the hour would leave its light behind.
        if w.when.iter().any(|(i, _)| *i as usize == k) {
            continue;
        }
        let def = &w.lib.structures[p.def];
        let sh = &w.shapes[p.shape];
        let empty = def.decays && p.age >= EMPTY_YEARS;
        let to_world = |v: Vec3| {
            // Voxel centres turn about the footprint as voxels do.
            let (x, z) = (v.x.floor(), v.z.floor());
            let (rx, rz) = rotate(x as i32, z as i32, sh.size, p.rot);
            Vec3::new(p.origin[0] as f32 + rx as f32 + 0.5, p.origin[1] as f32 + v.y, p.origin[2] as f32 + rz as f32 + 0.5) * 0.25
        };
        // A tower built to stand for ever can still have lost its keeper.
        if let (Some(b), true) = (&def.beacon, p.age < EMPTY_YEARS) {
            beacons.push(Beacon {
                pos: to_world(Vec3::from(b.at)),
                colour: linear(b.colour),
                def: b.clone(),
            });
        }
        let found = shapes.entry(p.shape).or_insert_with(|| {
            let mut by: std::collections::BTreeMap<Mat, Vec<Vec3>> = Default::default();
            let [sx, _, sz] = sh.size;
            for (i, &m) in sh.mat.iter().enumerate() {
                if casts[m as usize].is_some() {
                    let i = i as i32;
                    by.entry(m).or_default().push(Vec3::new((i % sx) as f32, (i / (sx * sz)) as f32, (i / sx % sz) as f32) + 0.5);
                }
            }
            by.into_iter()
                .flat_map(|(m, at)| {
                    let gap = casts[m as usize].as_ref().map_or(1.0, |c| c.0.gap) * 4.0;
                    clusters(&at, gap).into_iter().map(move |c| (m, c))
                })
                .collect()
        });
        for &(m, at) in found.iter() {
            let Some((c, colour)) = &casts[m as usize] else { continue };
            let pos = to_world(at);
            if empty && !c.always || by_hand.any(0, pos, BY_HAND_M) || lit.any(m, pos, c.gap) {
                continue;
            }
            lit.add(m, pos);
            let phase = crate::world::noise::unit(crate::world::noise::hash2((pos.x * 4.0) as i32, (pos.z * 4.0) as i32, pos.y as u32)) * 60.0;
            glows.push(Glow {
                lamp: WorldLamp {
                    pos,
                    reach: c.reach,
                    colour: *colour,
                    strength: c.strength,
                    after_dark: true,
                },
                flicker: c.flicker.clamp(0.0, 1.0),
                halo: c.halo,
                phase,
            });
        }
    }
    (glows, beacons)
}

/// Lights in a cave lining are at least this far apart along the tube,
/// metres, whatever the material's `gap`: a lining runs for hundreds of
/// metres and a light every two would fill the cave's share of lamps.
const LINING_GAP_M: f32 = 6.0;
/// What a lining's light is multiplied by. A lining's `casts` is set for one
/// of its voxels in a building (a lantern film on a wall); along a cave the
/// lights overlap and a whole roof glows, so each is fainter.
const LINING_STRENGTH: f32 = 0.4;
/// How far under the roof they hang, as a share of the tube's radius above
/// its centre line.
const LINING_UP: f32 = 0.45;

/// The light a cave's glowing lining throws on the rock round it (a
/// glow-worm roof's faint blue-green fill): lights spaced along every lined
/// tube whose lining `casts`, lit at every hour, since a cave has no day.
/// The game sends them from the cave share of the lamps
/// (`lur_scene::lamps::CAVE_MAX`).
pub fn lining_lights(w: &World) -> Vec<Glow> {
    let mut casts: FxHashMap<Mat, (CastsDef, [f32; 3])> = Default::default();
    for m in &w.lib.materials {
        if let (Some(c), Some(id)) = (&m.casts, w.lib.material(&m.name)) {
            casts.insert(id, (c.clone(), linear(c.colour.unwrap_or(m.texture.base))));
        }
    }
    let mut out = Vec::new();
    for t in w.tubes.iter().filter(|t| t.lining != 0) {
        let Some((c, colour)) = casts.get(&t.lining) else { continue };
        let gap = c.gap.max(LINING_GAP_M);
        let len = t.a.distance(t.b);
        let n = (len / gap).round().max(1.0) as usize;
        for i in 0..n {
            let at = t.a.lerp(t.b, (i as f32 + 0.5) / n as f32) + Vec3::Y * t.r * LINING_UP;
            let phase = crate::world::noise::unit(crate::world::noise::hash2((at.x * 4.0) as i32, (at.z * 4.0) as i32, at.y as u32)) * 60.0;
            out.push(Glow {
                lamp: WorldLamp { pos: at, reach: c.reach.max(t.r * 2.5), colour: *colour, strength: c.strength * LINING_STRENGTH, after_dark: false },
                flicker: c.flicker.clamp(0.0, 1.0),
                halo: 0.0,
                phase,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_is_one_light_and_two_windows_are_two() {
        let pane = |x: f32| (0..16).map(move |i| Vec3::new(x + (i % 4) as f32, (i / 4) as f32, 0.0));
        let at: Vec<Vec3> = pane(0.0).chain(pane(20.0)).collect();
        let c = clusters(&at, 10.0);
        assert_eq!(c.len(), 2);
        assert!((c[0] - Vec3::new(1.5, 1.5, 0.0)).length() < 1e-3, "in the middle of the pane: {}", c[0]);
    }

    #[test]
    fn a_flame_wavers_and_never_goes_out() {
        let mut g = Glow {
            lamp: WorldLamp { pos: Vec3::ZERO, reach: 5.0, colour: [1.0; 3], strength: 1.0, after_dark: true },
            flicker: 0.4,
            halo: 0.0,
            phase: 3.0,
        };
        let w: Vec<f32> = (0..200).map(|i| g.waver(i as f32 * 0.05)).collect();
        let (lo, hi) = w.iter().fold((2.0f32, 0.0f32), |(a, b), &v| (a.min(v), b.max(v)));
        assert!(lo >= 0.6 - 1e-4 && hi <= 1.0 + 1e-4 && hi - lo > 0.2, "{lo} to {hi}");
        g.flicker = 0.0;
        assert_eq!(g.waver(1.0), 1.0);
    }
}
