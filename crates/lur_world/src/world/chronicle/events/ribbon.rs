use crate::world::chronicle::geom::{densify, spline};
use crate::world::chronicle::{EventCtx, Process};
use crate::world::fields::{Poi, Pos};
use crate::world::route;
use glam::Vec2;
use serde::Deserialize;

/// One line through the world built to a kit: a fence along a field edge, a
/// guard rail, a boardwalk over a marsh, a skywalk between two towers. The
/// kit (`library/kits/`) decides everything about the cross-section; this
/// event only says where the line goes.
#[derive(Deserialize, Debug)]
pub struct Ribbon {
    #[serde(default)]
    path: Vec<Pos>,
    /// In place of `path`: a line beside the race track
    /// (`race_track::AlongRun`).
    #[serde(default)]
    along: Option<crate::world::chronicle::race_track::AlongRun>,
    kit: String,
    /// Join the last point back to the first (a yard, a pasture, a ring road).
    #[serde(default)]
    closed: bool,
    /// Round the corners through a curve instead of turning sharply.
    #[serde(default = "crate::defaults::yes")]
    curve: bool,
    /// How far the line wanders off the points, metres (a sheep track).
    #[serde(default)]
    meander: f32,
    /// Metres of ground the grade is averaged over; a lane follows the land
    /// more closely than a highway does.
    #[serde(default = "default_smooth")]
    smooth: f32,
    /// Hold the line at this height above sea level instead of letting it
    /// follow the land: a bored passage, a walkway strung between towers.
    #[serde(default)]
    height: Option<f32>,
    /// With a `height`: the path runs from inside one cliff or rock tower to
    /// inside another, and the line is trimmed to the open run between them,
    /// each end this many metres into the rock behind its face.
    #[serde(default)]
    to_rock: Option<f32>,
    /// A deck kit laid as a bridge (`route::lay_bridge`): level, seated on
    /// its two banks unless `height` says where, with a landing graded and
    /// walled at each end and the nearest road carried on to it.
    #[serde(default)]
    bridge: bool,
    /// For a graded kit: stretches held at a height while the rest follows
    /// the land (`route::Level`).
    #[serde(default)]
    level: Vec<route::Level>,
    #[serde(default)]
    poi: Option<String>,
}

fn default_smooth() -> f32 {
    40.0
}

impl Process for Ribbon {
    fn apply(&self, cx: &mut EventCtx) -> Result<String, String> {
        let pts: Vec<Vec2> = match &self.along {
            Some(a) => crate::world::chronicle::race_track::along_run(cx, a),
            None => cx.points(&self.path)?,
        };
        if pts.len() < 2 {
            return Ok("skipped: a ribbon needs two points".into());
        }
        let Some(k) = route::kit_index(cx, &self.kit) else {
            return Ok(format!("skipped: unknown kit {}", self.kit));
        };
        let mut line = if self.curve { spline(&pts, self.closed, 1.0) } else { pts.clone() };
        if self.closed && !self.curve {
            line.push(pts[0]);
        }
        if self.meander > 0.0 {
            line = densify(&line, self.meander, cx.seed);
        }
        if self.bridge {
            let (laid, y) = route::lay_bridge(cx, &line, k, self.height.map(|h| cx.f.sea + h), self.to_rock);
            if let Some(name) = &self.poi {
                cx.pois.push(Poi { name: name.clone(), pos: (line[0] + line[line.len() - 1]) * 0.5, cause: cx.cause });
            }
            return Ok(format!("{} bridge {:.0} m, deck {:.1} m over the sea, {} piers", self.kit, laid.length, y - cx.f.sea, laid.piers));
        }
        if let (Some(bear), Some(h)) = (self.to_rock, self.height) {
            let y = cx.f.sea + h;
            match route::between_rock(cx, &line, y, bear) {
                Some(l) => line = l,
                None => cx.warnings.push(format!("ribbon {} at {:.0},{:.0}: no gap between rock at {h} m", self.kit, line[0].x, line[0].y)),
            }
        }
        let laid = if self.level.is_empty() { route::lay_at(cx, &line, k, self.smooth, self.height) } else { route::lay_level(cx, &line, k, self.smooth, &self.level)? };
        if let Some(name) = &self.poi {
            cx.pois.push(Poi {
                name: name.clone(),
                pos: line[line.len() / 2],
                cause: cx.cause,
            });
        }
        Ok(format!(
            "{} {:.0} m in {} segments{}{}",
            self.kit,
            laid.length,
            laid.segs,
            if laid.spans.is_empty() { String::new() } else { format!(", {} spans", laid.spans.len()) },
            if laid.piers == 0 { String::new() } else { format!(", {} piers", laid.piers) },
        ))
    }
}
