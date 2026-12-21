use crate::world::chronicle::{EventCtx, Process};
use crate::world::fields::{Poi, Pos};
use crate::world::route::{self, cost};
use crate::world::town::exits::{self, Exit, Exits};
use glam::Vec2;
use serde::Deserialize;

/// A line that finds its own way from one place to another: the search pays
/// for climbing, for open water and for ground another event has taken, so
/// the road takes the pass and the footpath takes the dry side. The kit says
/// what gets built along it, and what to span a gap with.
#[derive(Deserialize, Debug)]
pub struct Route {
    from: Pos,
    to: Pos,
    kit: String,
    #[serde(default)]
    terms: route::Terms,
    #[serde(default = "default_smooth")]
    smooth: f32,
    #[serde(default)]
    poi: Option<String>,
}

fn default_smooth() -> f32 {
    60.0
}

impl Process for Route {
    fn apply(&self, cx: &mut EventCtx) -> Result<String, String> {
        let (a, b) = (cx.pos(&self.from)?, cx.pos(&self.to)?);
        let Some(k) = route::kit_index(cx, &self.kit) else {
            return Ok(format!("skipped: unknown kit {}", self.kit));
        };
        let kit = cx.state.get::<route::ribbon::Ribbons>().kits[k].clone();
        let terms = self.terms.over(&kit);
        // An end inside a plan 2 town starts from the town's exit nearest
        // the other end, leaving along the street's line.
        let (a, b) = onto_roads_in(cx, a, b);
        let (exits, starts) = exit_ends(cx, a, b, &format!("route {}", self.kit));
        // An end at an exit with the other end just off it: the town's road
        // already reaches it, and a route of a few metres would turn back
        // on itself.
        let far = |e: usize| exits[1 - e].as_ref().map_or(if e == 0 { b } else { a }, |x| x.at);
        if let Some(x) = (0..2).find_map(|e| exits[e].as_ref().filter(|x| x.at.distance(far(e)) < REACHED)) {
            return Ok(format!("{}: not laid, the town's road out at {:.0},{:.0} already reaches it", self.kit, x.at.x, x.at.y));
        }
        let (a, b) = (exits[0].as_ref().map_or(a, |e| e.at + e.out * route::JOIN_LEAD), exits[1].as_ref().map_or(b, |e| e.at + e.out * route::JOIN_LEAD));
        let grid = cost::Grid::new(&cx.f, terms.step);
        let Some(line) = route::find_line(&grid, a, b, &terms) else {
            cx.warnings.push(format!("route {}: no way from {:.0},{:.0} to {:.0},{:.0}", self.kit, a.x, a.y, b.x, b.y));
            return Ok("skipped: no way through".into());
        };
        let line = led_from_exits(cx, line, &exits, kit.half, &format!("route {}", self.kit));
        let laid = if starts == [None, None] { route::lay(cx, &line, k, self.smooth) } else { route::lay_from_exits(cx, &line, k, self.smooth, starts) };
        if let Some(name) = &self.poi {
            cx.pois.push(Poi {
                name: name.clone(),
                pos: line[line.len() / 2],
                cause: cx.cause,
            });
        }
        Ok(format!(
            "{} {:.0} m found across {:.0} m of country{}{}",
            self.kit,
            laid.length,
            a.distance(b),
            if laid.spans.is_empty() {
                String::new()
            } else {
                format!(
                    ", spanning {} gaps at {}",
                    laid.spans.len(),
                    laid.spans.iter().map(|(a, b, y)| format!("{:.0},{:.0} ({:.0} m long, deck {y:.0} m)", (a.x + b.x) * 0.5, (a.y + b.y) * 0.5, a.distance(*b))).collect::<Vec<_>>().join("; ")
                )
            },
            if laid.piers == 0 { String::new() } else { format!(" on {} piers", laid.piers) },
        ))
    }
}

/// A route whose other end is this near the exit it starts from is not laid,
/// metres.
const REACHED: f32 = 2.5 * route::JOIN_LEAD;

/// `a` and `b`, each moved onto a plan 2 town's road in where it lies
/// behind one of the town's exits (`town::exits::Exits::onto_road_in`).
pub(super) fn onto_roads_in(cx: &mut EventCtx, a: Vec2, b: Vec2) -> (Vec2, Vec2) {
    let all = cx.state.get::<Exits>();
    (all.onto_road_in(a, b).unwrap_or(a), all.onto_road_in(b, a).unwrap_or(b))
}

/// For a road from `a` to `b`, each end that lies inside a plan 2 town
/// (`town::exits::Exits::exit_for`): the exit it starts from instead, and
/// the street's half width there. Warns where the exit's heading is more
/// than 100 degrees off the bearing to the other end.
pub(super) fn exit_ends(cx: &mut EventCtx, a: Vec2, b: Vec2, what: &str) -> ([Option<Exit>; 2], [Option<f32>; 2]) {
    let all = cx.state.get::<Exits>().clone();
    if all.0.is_empty() {
        return ([None, None], [None, None]);
    }
    let ways: Vec<(Vec<Vec2>, f32)> = cx.state.get::<route::Ways>().0.iter().map(|w| (w.pts.clone(), w.half)).collect();
    let mut out: [Option<Exit>; 2] = [None, None];
    let mut names = [String::new(), String::new()];
    for (e, (p, other)) in [(a, b), (b, a)].into_iter().enumerate() {
        if let Some((t, k)) = all.exit_for(p, other, &ways) {
            out[e] = Some(all.0[t].exits[k].clone());
            names[e] = all.0[t].name.clone();
        }
    }
    for e in 0..2 {
        let Some(x) = &out[e] else { continue };
        // Bearing to the other end, from its exit if it has one.
        let to = out[1 - e].as_ref().map_or(if e == 0 { b } else { a }, |o| o.at);
        if exits::off_bearing(x, to) > 100.0 {
            cx.warnings.push(format!(
                "{what}: town {} has no road out toward {:.0},{:.0}; it leaves by the exit at {:.0},{:.0}",
                names[e], to.x, to.y, x.at.x, x.at.y
            ));
        }
    }
    let starts = [out[0].as_ref().map(|x| x.half), out[1].as_ref().map(|x| x.half)];
    (out, starts)
}

/// A found line (from the lead point off each exit end) carried back to the
/// exit itself: straight along its heading, then round a join's radius
/// toward the line (`town::exits::turn_off`; where that runs into water,
/// curving in by `route::lead_line`), its other bends eased to a country
/// road's radius (a footpath's, for a kit `half` under a metre,
/// `town::exits::ease_bends`). A line with no exit end is as found.
pub(super) fn led_from_exits(cx: &mut EventCtx, mut line: Vec<Vec2>, exits: &[Option<Exit>; 2], half: f32, what: &str) -> Vec<Vec2> {
    if exits[0].is_none() && exits[1].is_none() {
        return line;
    }
    let f = &cx.f;
    let wet = |p: Vec2| p.x < 0.0 || p.y < 0.0 || p.x >= f.size || p.y >= f.size || route::wet(f, f.idx(p.x, p.y));
    // Off each exit round a join's radius (`town::exits::turn_off`), else
    // straight and curving in (`route::lead_line`).
    let mut hold = [0.0f32; 2];
    for e in 0..2 {
        let Some(x) = &exits[e] else { continue };
        if e == 1 {
            line.reverse();
        }
        let turned = exits::turn_off(x.at, x.out, &line, route::JOIN_LEAD, exits::JOIN_RADIUS, &wet);
        hold[e] = if turned.is_some() { exits::JOIN_EASE } else { route::JOIN_LEAD };
        line = turned.unwrap_or_else(|| route::lead_line(x.at, x.out, &line, 24.0, 1.0));
        if e == 1 {
            line.reverse();
        }
    }
    let base = if half < 1.0 { exits::PATH_RADIUS } else { exits::COUNTRY_RADIUS };
    let at_exit = [exits[0].is_some(), exits[1].is_some()];
    let r = |d: f32, end: usize| if at_exit[end] && d < exits::JOIN_EASE { exits::JOIN_RADIUS } else { base };
    let (eased, left) = exits::ease_bends(&line, &r, hold, &wet);
    if let Some((r, at, watered)) = left {
        cx.warnings.push(format!("{what}: keeps a bend of {r:.0} m radius at {:.0},{:.0}: {}", at.x, at.y, if watered { "the water holds it" } else { "it is held at the exit" }));
    }
    // A point a metre, as the line was found.
    crate::world::town::grow::resample(&eased, 1.0)
}
