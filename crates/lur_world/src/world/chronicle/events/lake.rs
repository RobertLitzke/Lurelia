use crate::world::fields::Water;
use crate::world::material::Mat;
use crate::util::FxHashMap as HashMap;
use crate::world::chronicle::geom::each_near;
use crate::world::chronicle::{EventCtx, Process};
use crate::world::fields::{Fields, Pos, Wet};
use crate::world::noise::perlin2;
use glam::Vec2;
use serde::Deserialize;

/// A lake: a basin dug at `at`, about `radius` m across its water, filled to
/// a hand below the lowest ground round its shore. Still water: the same
/// surface, banks and swimming as a river, with no current. A river whose
/// path ends in it runs into it at its level.
#[derive(Deserialize, Debug)]
pub struct Lake {
    name: String,
    at: Pos,
    radius: f32,
    /// Water depth in the middle, metres.
    depth: f32,
    /// The lake bed under the water.
    bed: crate::library::MatName,
    /// Mud or sand along the waterline: the shallow edge of the bed and a
    /// ragged strip of shore. Without it the bed runs to the edge.
    #[serde(default)]
    bank: Option<crate::library::MatName>,
    /// How far the shore wanders in and out, as a share of the radius
    /// (0 a circle; default 0.3, coves and points).
    #[serde(default = "default_ragged")]
    ragged: f32,
    /// Stretch: the lake is this many times longer than wide, along
    /// `bearing` (compass degrees). Default 1, round.
    #[serde(default = "crate::defaults::one")]
    stretch: f32,
    #[serde(default)]
    bearing: f32,
    /// Leave the ground round the shore as it is, instead of grading it
    /// back to a gentle bank: a plunge pool under a cliff, a tarn in a
    /// rock bowl.
    #[serde(default)]
    steep: bool,
    /// Leave ground that later events raise above the water inside the
    /// lake standing when the lake takes its final shape: an island, a
    /// causeway. Without it the bowl is dug again over everything.
    #[serde(default)]
    keep_islands: bool,
    /// How steeply the bank rises at the waterline (0.1 is 1 in 10). It
    /// steepens further out, to meet a hillside without a cliff, and the
    /// bed shelves gently too. Without it the bank is a plain 0.4 slope
    /// and the bed drops off faster.
    #[serde(default)]
    bank_slope: Option<f32>,
}

fn default_ragged() -> f32 {
    0.3
}

#[derive(Clone)]
pub struct LakeRec {
    pub centre: Vec2,
    pub radius: f32,
    pub depth: f32,
    pub bed: Mat,
    pub bank: Mat,
    pub ragged: f32,
    pub stretch: f32,
    /// Unit vector of the long axis (x, z).
    pub axis: Vec2,
    pub seed: u32,
    pub steep: bool,
    pub keep_islands: bool,
    pub bank_slope: Option<f32>,
    /// The level found when the basin was dug (none until then); a lake
    /// that keeps its islands holds it, since what later events raised
    /// round its shore must not lower the water under them.
    pub level: Option<f32>,
}

/// Every lake so far, by name.
#[derive(Default)]
pub struct Lakes(pub HashMap<String, LakeRec>);

impl Process for Lake {
    fn apply(&self, cx: &mut EventCtx) -> Result<String, String> {
        let centre = cx.pos(&self.at)?;
        let bed = cx.mat(&self.bed)?;
        let bank = self.bank.as_ref().map(|b| cx.mat(b)).transpose()?.unwrap_or(0);
        let b = self.bearing.to_radians();
        let rec = LakeRec {
            centre,
            radius: self.radius.max(3.0),
            depth: self.depth.max(0.5),
            bed,
            bank,
            ragged: self.ragged.clamp(0.0, 0.8),
            stretch: self.stretch.max(1.0),
            // Compass bearing: 0 north (-z), 90 east (+x).
            axis: Vec2::new(b.sin(), -b.cos()),
            seed: cx.seed,
            steep: self.steep,
            keep_islands: self.keep_islands,
            bank_slope: self.bank_slope.map(|s| s.clamp(0.02, 1.0)),
            level: None,
        };
        // Dug now, so later events (a village on its shore, a river into it)
        // see the basin; shaped again, with its water, after every event.
        let mut none = HashMap::default();
        let level = shape(&mut cx.f, &rec, &mut none, false, None);
        cx.state.get::<Lakes>().0.insert(self.name.clone(), LakeRec { level: Some(level), ..rec });
        Ok(format!("{}: {:.0} m across, water at {:.1} m", self.name, self.radius * 2.0, level))
    }
}

/// Distance from the lake's middle to `p` in units of its shore distance
/// that way (below 1 is water), and metres out past the shore.
fn reach(rec: &LakeRec, p: Vec2) -> (f32, f32) {
    let d = p - rec.centre;
    let along = d.dot(rec.axis);
    let across = d.perp_dot(rec.axis);
    // Distance in the unstretched circle.
    let q = Vec2::new(along / rec.stretch, across);
    let r = q.length();
    let a = q.y.atan2(q.x);
    // The shore wanders in coves and points, smoothly round the lake.
    let wobble = perlin2(a.cos() * 1.3 + 7.1, a.sin() * 1.3, rec.seed) * 0.8 + perlin2(a.cos() * 3.1, a.sin() * 3.1 + 2.3, rec.seed ^ 0x9e) * 0.35;
    let shore = rec.radius * (1.0 + rec.ragged * wobble).max(0.3);
    // Metres past the shore, measured in the stretched (real) space roughly.
    let scale = if r > 1e-3 { d.length() / r } else { 1.0 };
    (r / shore, (r - shore) * scale)
}

/// How much the rise of a `bank_slope` bank steepens, per metre out squared,
/// and how much further out than a plain bank it is graded, metres: far
/// enough that it has climbed past any hillside (about 20 m up over
/// `BANK_MORE`) before the grading stops.
const BANK_CURVE: f32 = 0.012;
const BANK_MORE: f32 = 40.0;

/// Ground this far under a dug lake's bed is a drop beside it, not its
/// shore, metres (`shape`). Hemlow's moss pools stand 5 m under where they
/// were dug and keep their level; Jadewater's tower pool has an 11 m drop
/// beside it.
const CLIFF: f32 = 8.0;

/// Height of the graded bank over the waterline, `out` metres past it.
fn bank_rise(slope: Option<f32>, out: f32) -> f32 {
    match slope {
        Some(s) => s * out + BANK_CURVE * out.max(0.0).powi(2),
        None => out * 0.4,
    }
}

/// Dig the basin and, with `water`, fill it: `f.inland` gets the lake's
/// cells and a margin of shore, each claimed in `owner` (lakes win over
/// rivers). Returns the water level. Settlement's ground (`river::Keep`)
/// is read as it was before and left as it is outside the lake.
pub fn shape(f: &mut Fields, rec: &LakeRec, owner: &mut HashMap<u32, f32>, water: bool, keep: Option<&super::river::Keep>) -> f32 {
    let outer = rec.radius * rec.stretch * (1.0 + rec.ragged * 1.2) + 8.0;
    // The lowest ground just round the shore sets the water level (not a
    // river channel running in or out).
    // Once the basin is dug, ground well under the lake's own bed is not
    // its shore: the land falls away there (a pool at the edge of a tower's
    // top, with a fall over the side), and the water stands in the lip
    // `river::hold_water` raises, not down at the foot of the drop.
    let floor = rec.level.map(|l| {
        let (bed, _, _) = super::river::read(f, keep, f.idx(rec.centre.x, rec.centre.y));
        bed.min(l - rec.depth) - CLIFF
    });
    let (mut rim, mut any) = (f32::MAX, f32::MAX);
    each_near(f, rec.centre, outer, |f: &mut Fields, i, _, p| {
        let (s, _) = reach(rec, p);
        let (h, occupied, w) = super::river::read(f, keep, i);
        if (1.15..1.45).contains(&s) && !occupied && w != Water::Open {
            any = any.min(h);
            if floor.is_none_or(|fl| h >= fl) {
                rim = rim.min(h);
            }
        }
    });
    if rim == f32::MAX {
        rim = any;
    }
    if rim == f32::MAX {
        rim = f.height(rec.centre.x, rec.centre.y);
    }
    let held = rec.level.filter(|_| water && rec.keep_islands);
    let level = held.unwrap_or((rim - 0.3).max(f.sea));
    let sea = f.sea;
    let seed = rec.seed;
    let mut cells: Vec<usize> = Vec::new();
    let graded = outer + if rec.bank_slope.is_some() { BANK_MORE } else { 0.0 };
    each_near(f, rec.centre, graded, |_f: &mut Fields, i, _, _| cells.push(i));
    // A plain bowl's sides are steepest at the shore; with a `bank_slope`
    // they shelve evenly instead.
    let bowl = if rec.bank_slope.is_some() { 1.0 } else { 0.6 };
    for i in cells {
        let p = f.centre(i);
        let (s, out) = reach(rec, p);
        let occupied = f.occupied[i] || keep.is_some_and(|k| k.keep.get(i).copied().unwrap_or(false));
        if water && s < 1.0 && rec.keep_islands && f.h[i] > level + 0.3 {
            // An island or a causeway an event raised out of the dug basin
            // (only on the final pass: the first dig has to take the land).
            continue;
        }
        if s < 1.0 {
            // A bowl, shelving gently near the shore.
            f.h[i] = level - 0.05 - (rec.depth - 0.05) * (1.0 - s * s).max(0.0).powf(bowl);
            f.water[i] = Water::Open;
            let edge = 0.8 + 0.1 * perlin2(p.x * 0.3, p.y * 0.3, seed ^ 0x77);
            f.surface[i] = if rec.bank != 0 && s > edge { rec.bank } else { rec.bed };
        } else {
            let bank = level - 0.05 + bank_rise(rec.bank_slope, out);
            // A steep shore keeps its rock past the waterline. A river
            // channel through the shore is cut down with the bank round it (a
            // bed left standing over a lake that has dropped is a wall across
            // the river's mouth), but gets no lip across it.
            let channel = f.water[i] == Water::Open;
            if !occupied {
                if f.h[i] > bank && (!rec.steep || out < 1.0) {
                    f.h[i] = bank;
                } else if !channel && f.h[i] <= bank && out < super::river::MARGIN && level > sea + 0.02 {
                    // A low lip where the land falls away below the water.
                    f.h[i] = f.h[i].max(bank.min(level + 0.15));
                }
            }
            if f.water[i] == Water::Open && water {
                f.water[i] = Water::None;
            }
            let fringe = 0.3 + 1.2 * (perlin2(p.x * 0.15, p.y * 0.15, seed ^ 0x33) * 0.5 + 0.5);
            if rec.bank != 0 && out < fringe && !occupied {
                f.surface[i] = rec.bank;
            }
        }
        if water && out < super::river::MARGIN && level > sea + 0.02 {
            owner.insert(i as u32, f32::NEG_INFINITY);
            f.inland.insert(i as u32, Wet { level, flow: [0.0, 0.0], ebb: 0.0 });
        }
    }
    level
}

impl crate::world::chronicle::EventState for Lakes {}

#[cfg(test)]
mod tests {
    use super::*;

    /// A channel cut across the shore while the lake stood higher is lowered
    /// with the bank when the lake drops, so no wall is left across the
    /// river's mouth; a channel already under the bank keeps its bed.
    #[test]
    fn a_dropped_lake_cuts_its_river_mouths() {
        for (bed, wall) in [(27.0f32, true), (19.0, false)] {
            let mut f = Fields::new(128.0, 0.0);
            f.h.fill(30.0);
            // The land south of the lake lies at 20 m: the lake stands there.
            // The channel comes in from the north.
            for i in 0..f.h.len() {
                let p = f.centre(i);
                if p.y > 80.0 {
                    f.h[i] = 20.0;
                }
                if (p.x - 64.0).abs() < 3.0 && p.y < 56.0 {
                    f.h[i] = bed;
                    f.water[i] = Water::Open;
                }
            }
            let rec = LakeRec {
                centre: Vec2::new(64.0, 64.0),
                radius: 14.0,
                depth: 3.0,
                bed: 1,
                bank: 2,
                ragged: 0.0,
                stretch: 1.0,
                axis: Vec2::X,
                seed: 3,
                steep: false,
                keep_islands: false,
                bank_slope: None,
                level: None,
            };
            let level = shape(&mut f, &rec, &mut HashMap::default(), true, None);
            assert!((level - 19.7).abs() < 0.1, "water at {level}");
            for d in 1..8 {
                let i = f.idx(64.0, 64.0 - 14.0 - d as f32);
                let (_, out) = reach(&rec, f.centre(i));
                let bank = level - 0.05 + bank_rise(None, out);
                assert!(f.h[i] <= bank + 1e-3, "{d} m out the bed stands at {}, over the bank at {bank}", f.h[i]);
                assert!(wall || f.h[i] == bed, "a bed under the bank moved to {}", f.h[i]);
            }
        }
    }
}
