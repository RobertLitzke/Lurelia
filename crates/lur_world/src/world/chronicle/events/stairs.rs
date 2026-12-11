use crate::world::chronicle::{EventCtx, Process};
use crate::world::fields::{Poi, Pos};
use crate::world::route::{self, cost};
use serde::Deserialize;

/// A flight of stairs from one place to another: up a hillside, a cliff, a
/// tower's flank. The line climbs as straight as it can and switches back
/// where the ground is steeper than `grade`; each switchback's corner is a
/// level landing. On gentle ground the treads sit on the land; on steep
/// ground, along or across the line, they are cut into it, and never fly
/// (`route::stair_profile`). The kit must have `steps`, its riser height.
#[derive(Deserialize, Debug)]
pub struct Stairs {
    from: Pos,
    to: Pos,
    #[serde(default = "default_kit")]
    kit: String,
    #[serde(default)]
    terms: route::Terms,
    #[serde(default)]
    poi: Option<String>,
}

fn default_kit() -> String {
    "stone_steps".into()
}

/// The grade a stair takes before it switches back, unless `terms` says.
const GRADE: f32 = 0.9;

impl Process for Stairs {
    fn apply(&self, cx: &mut EventCtx) -> String {
        let (a, b) = (cx.pos(&self.from), cx.pos(&self.to));
        let Some(k) = route::kit_index(cx, &self.kit) else {
            return format!("skipped: unknown kit {}", self.kit);
        };
        let kit = cx.state.get::<route::ribbon::Ribbons>().kits[k].clone();
        if kit.ground != route::kit::Ground::Grade || kit.steps <= 0.0 {
            cx.warnings.push(format!("stairs: kit {} is not a graded kit with steps", self.kit));
            return format!("skipped: {} has no steps", self.kit);
        }
        let mut wish = self.terms.clone();
        wish.grade = Some(wish.grade.unwrap_or(GRADE));
        let terms = wish.over(&kit);
        let grid = cost::Grid::new(&cx.f, terms.step);
        let Some(line) = route::find_line(&grid, a, b, &terms) else {
            cx.warnings.push(format!("stairs {}: no way from {:.0},{:.0} to {:.0},{:.0}", self.kit, a.x, a.y, b.x, b.y));
            return "skipped: no way through".into();
        };
        let laid = route::lay(cx, &line, k, 0.0);
        if let Some(name) = &self.poi {
            cx.pois.push(Poi {
                name: name.clone(),
                pos: line[line.len() / 2],
                cause: cx.cause,
            });
        }
        let rise = {
            let (h0, h1) = (cx.f.height(a.x, a.y), cx.f.height(b.x, b.y));
            (h1 - h0).abs()
        };
        format!("{} {:.0} m long, climbing {:.0} m over {:.0} m of country", self.kit, laid.length, rise, a.distance(b))
    }
}
