use crate::world::chronicle::geom::{grade_strip, smoothed_ground, spline, Strip};
use crate::world::chronicle::{EventCtx, Process};
use crate::world::fields::{Poi, Pos};
use glam::Vec2;
use serde::Deserialize;

/// A graded road along a smooth curve through `path`: the ground under it
/// is cut and filled to an even grade (heights averaged over `smooth` m),
/// with `shoulder` material at the edges and the cut feathered back.
#[derive(Deserialize, Debug)]
pub struct Road {
    path: Vec<Pos>,
    width: f32,
    mat: crate::library::MatName,
    #[serde(default)]
    shoulder: Option<crate::library::MatName>,
    #[serde(default = "default_smooth")]
    smooth: f32,
    /// Stretches held flat at one height, for a bridge deck the road must
    /// meet at both ends: give the bridge's `place` the same `height`.
    #[serde(default)]
    level: Vec<crate::world::route::Level>,
}

fn default_smooth() -> f32 {
    80.0
}

impl Process for Road {
    fn apply(&self, cx: &mut EventCtx) -> Result<String, String> {
        let Road { path, width, mat, shoulder, smooth, level } = self;
        let cause = cx.cause;
        let pts: Vec<Vec2> = cx.points(&path)?;
        let line = spline(&pts, false, 1.0);
        let m = cx.mat(mat)?;
        let sh = shoulder.as_ref().map(|x| cx.mat(x)).transpose()?.unwrap_or(m);
        if level.iter().any(|l| l.open) {
            cx.warnings.push("road: `open` in `level` does nothing on a road, only on a ribbon".into());
        }
        let mut base = smoothed_ground(&cx.f, &line, *smooth, false);
        crate::world::route::hold_level(cx, &line, &mut base, level)?;
        let off = vec![0.0; line.len()];
        let spans = grade_strip(cx, &line, &base, &off, &[], &Strip { width: *width, mat: m, shoulder: sh, margin: 6.0, steps: 0.0, fray: 0.0 });
        cx.state.get::<crate::world::route::Ways>().push(crate::world::route::Way::new(line.clone(), width * 0.5));
        for (a, b, y) in &spans {
            cx.pois.push(Poi { name: format!("road gap to bridge, deck {y:.1} m"), pos: (*a + *b) * 0.5, cause });
        }
        Ok(format!("road {} m, {width} m wide, {} gaps left for bridges", line.len(), spans.len()))
    }
}
