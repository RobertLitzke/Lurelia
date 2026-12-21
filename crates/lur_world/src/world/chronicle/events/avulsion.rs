use crate::world::fields::Water;
use super::river::{carve, RiverRec, Rivers};
use crate::world::chronicle::geom::{densify, each_near};
use crate::world::chronicle::{EventCtx, Process};
use crate::world::fields::{Fields, Poi, Pos};
use glam::Vec2;
use serde::Deserialize;

/// The river breaks out at `breach` and runs a new course; the old bed below
/// the breach dries and half fills.
#[derive(Deserialize, Debug)]
pub struct Avulsion {
    river: String,
    breach: Pos,
    path: Vec<Pos>,
    old_bed: crate::library::MatName,
    #[serde(default)]
    silt: Option<crate::library::MatName>,
    #[serde(default)]
    silt_thick: f32,
}

impl Process for Avulsion {
    fn apply(&self, cx: &mut EventCtx) -> Result<String, String> {
        let Avulsion { river, breach, path, old_bed, silt, silt_thick } = self;
        let (seed, cause) = (cx.seed, cx.cause);
        let Some(rec) = cx.state.get::<Rivers>().0.get(river).cloned() else {
            cx.warnings.push(format!("avulsion: unknown river {river}"));
            return Ok("skipped".into());
        };
        let line = rec.line.clone();
        let b = cx.pos(breach)?;
        let k = (0..line.len()).min_by(|&a, &c| line[a].distance(b).partial_cmp(&line[c].distance(b)).unwrap()).unwrap_or(0);
        let old_m = cx.mat(old_bed)?;
        // The old course below the breach dries and half fills.
        let old: Vec<Vec2> = line[k..].to_vec();
        for p in &old {
            each_near(&mut cx.f, *p, 6.0, |f: &mut Fields, i, d, _| {
                if f.water[i] == Water::Open {
                    f.water[i] = Water::Bed;
                    f.surface[i] = old_m;
                    f.h[i] += 0.9 * (1.0 - d / 6.0);
                    f.cause[i] = cause;
                }
            });
        }
        let mut pts = vec![line[k]];
        pts.extend(cx.points(path)?);
        let new_line = densify(&pts, 5.0, seed);
        carve(cx, &new_line, rec.width, rec.depth, rec.bed, rec.floor);
        if let (Some(s), true) = (silt, *silt_thick > 0.0) {
            let m = cx.mat(s)?;
            each_near(&mut cx.f, b, 90.0, |f: &mut Fields, i, d, _| {
                let t = silt_thick * (1.0 - d / 90.0);
                if f.h[i] > f.sea && t > 0.1 {
                    f.add_layer(i, m, 0.0, t, true);
                }
            });
        }
        let mut full = line[..=k].to_vec();
        full.extend(new_line.iter().skip(1));
        cx.state.get::<Rivers>().0.insert(river.clone(), RiverRec { line: full, ..rec });
        cx.pois.push(Poi { name: format!("{river} breach"), pos: b, cause });
        Ok(format!("{river} breaks out at {:.0},{:.0}; {} m of old bed dries", b.x, b.y, old.len() * 2))
    }
}

#[cfg(test)]
mod tests {
    use crate::fixture;

    /// A river that breaks out through a structure built on its way sweeps
    /// it away, and leaves one off its new course standing.
    #[test]
    fn a_new_course_sweeps_away_what_stood_on_it() {
        let dir = std::env::temp_dir().join(format!("lur_avulsion_sweep_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::copy(fixture::world_dir().join("world.json"), dir.join("world.json")).unwrap();
        let chronicle = r#"{
          "places": {"in_way": [150.0, 150.0], "aside": [200.0, 60.0]},
          "events": [
            {"year": -1000, "event": "terrain", "cause": "a level lawn with the sea to the south", "base": 16, "hills": 2, "ridges": 0, "rough": 0, "vary": 0, "warp": 1, "shelf": 3,
             "sea": [{"edge": "south", "reach": 60, "bays": 0, "skerries": 0}]},
            {"year": -500, "event": "river", "cause": "a stream to the sea", "name": "r", "path": [[60, 10], [60, 120], [60, 250]], "width": 6, "depth": 1.5, "bed": "fix_sand", "bank": "fix_soil", "meander": 0},
            {"year": -100, "event": "place", "cause": "built where the river will go", "structure": "fix_cairn", "at": "in_way", "bearing": 0},
            {"year": -100, "event": "place", "cause": "built well off it", "structure": "fix_cairn", "at": "aside", "bearing": 0},
            {"year": -50, "event": "avulsion", "cause": "a flood", "river": "r", "breach": [60, 80], "path": [[110, 120], [150, 150], [170, 250]], "old_bed": "fix_soil"}
          ]
        }"#;
        std::fs::write(dir.join("chronicle.json"), chronicle).unwrap();
        // The cairn is a pile of rock, which lies in a river as well as
        // beside it: both stand. Levelled, it is a building, and goes.
        let build = |level: bool| {
            let mut lib = fixture::world_library();
            let k = lib.structure("fix_cairn").unwrap();
            lib.structures[k].level = level;
            crate::world::chronicle::build_world(&dir, lib)
        };
        let (rock, built) = (build(false), build(true));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(rock.unwrap().placed.len(), 2, "a pile of rock is not swept away");
        let world = built.unwrap();
        let at: Vec<(i32, i32)> = world.placed.iter().map(|p| ((p.origin[0] as f32 * crate::world::gen::VOXEL) as i32, (p.origin[2] as f32 * crate::world::gen::VOXEL) as i32)).collect();
        assert_eq!(at.len(), 1, "one cairn left standing: {at:?}");
        assert!((at[0].0 - 200).abs() < 5 && (at[0].1 - 60).abs() < 5, "the one off the new course stands: {at:?}");
    }
}
