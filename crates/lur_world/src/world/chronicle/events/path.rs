use crate::world::chronicle::geom::{densify, stamp_path};
use crate::world::chronicle::{EventCtx, Process};
use crate::world::fields::Pos;
use serde::Deserialize;

/// A footpath: surface material on a gently wandering line, no plants.
#[derive(Deserialize, Debug)]
pub struct Path {
    from: Pos,
    to: Pos,
    width: f32,
    mat: crate::library::MatName,
}

impl Process for Path {
    fn apply(&self, cx: &mut EventCtx) -> Result<String, String> {
        let Path { from, to, width, mat } = self;
        let (a, b) = (cx.pos(from)?, cx.pos(to)?);
        let (a, b) = super::route::onto_roads_in(cx, a, b);
        let m = cx.mat(mat)?;
        // An end at or near a plan 2 town's exit starts from the exit: the
        // line wanders from the lead point off it, and is carried back to
        // the exit along its heading as a route's is.
        let (exits, starts) = super::route::exit_ends(cx, a, b, "path");
        let lead = |e: usize, p| exits[e].as_ref().map_or(p, |x| x.at + x.out * crate::world::route::JOIN_LEAD);
        let mut line = densify(&[lead(0, a), lead(1, b)], 4.0, cx.seed);
        if starts != [None, None] {
            line = super::route::led_from_exits(cx, line, &exits, width * 0.5, "path");
        }
        stamp_path(&mut cx.f, &line, *width, m);
        // Where the street at an exit is wider, an apron of the path's own
        // surface tapers from the street's width to the path's.
        let mut ends = [width * 0.5; 2];
        if starts != [None, None] {
            let pts = crate::world::town::grow::resample(&line, 1.0);
            let hs: Vec<f32> = pts.iter().map(|p| cx.f.height(p.x, p.y)).collect();
            for (e, half) in starts.iter().enumerate() {
                let Some(h) = *half else { continue };
                if h > width * 0.5 + 0.05 {
                    crate::world::route::taper_apron(cx, &pts, &hs, e == 1, h, width * 0.5, m);
                }
                ends[e] = h;
            }
        }
        cx.state.get::<crate::world::route::Ways>().push(crate::world::route::Way { ends, ..crate::world::route::Way::new(line, width * 0.5) });
        Ok(format!("path {:.0} m", a.distance(b)))
    }
}
