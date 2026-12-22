use super::lava_tube::Tubes;
use crate::world::cave_plan::{plan, Ask, Room, Way};
use crate::world::chronicle::{EventCtx, Process};
use crate::world::fields::{Poi, Pos};
use glam::Vec2;
use serde::Deserialize;

/// A whole cave laid from the seed (world/cave_plan.rs, docs/CAVES.md): halls
/// joined into loops by passages that pinch before each one, rooms at the
/// ends worth the walk, more than one way in, one of them coming out on a
/// balcony high in a hall's wall, and with more `levels` a shaft and a ramp
/// from each to the next. The report lists every room and its floor, for the
/// `place`, `lamp` and `find` that go in it.
#[derive(Deserialize, Debug)]
pub struct CaveSystem {
    /// Where the first hall lies.
    at: Pos,
    /// The cave kind (library/caves/).
    cave: String,
    /// How far from `at` the halls may lie, metres.
    #[serde(default = "d_reach")]
    reach: f32,
    /// The upper level's floor, metres above the sea; without it, `depth`
    /// under the land at `at`.
    #[serde(default)]
    height: Option<f32>,
    #[serde(default = "d_depth")]
    depth: f32,
    #[serde(default = "one")]
    levels: u32,
    /// From one level's floor to the next, metres; more where the halls are
    /// taller than that.
    #[serde(default = "d_drop")]
    drop: f32,
    /// Halls on the upper level; each lower one has one fewer, two at least.
    #[serde(default = "d_halls")]
    halls: u32,
    /// Rooms at the ends of ways.
    #[serde(default = "two")]
    ends: u32,
    /// Ways in from the day.
    #[serde(default = "two")]
    entrances: u32,
    /// Whether one of them comes out high in a hall's wall.
    #[serde(default = "yes")]
    balcony: bool,
    /// A passage's radius, metres.
    #[serde(default = "d_radius")]
    radius: f32,
    /// A hall's radius, metres: three times a passage's without it.
    #[serde(default)]
    hall: Option<f32>,
    /// A material over the roofs of the end rooms (a glow-worm sky). A kind
    /// with a `lining` of its own has it over every hall and end room.
    #[serde(default)]
    lining: Option<crate::library::MatName>,
    #[serde(default)]
    poi: Option<String>,
}

fn d_reach() -> f32 {
    80.0
}
fn d_depth() -> f32 {
    26.0
}
fn d_drop() -> f32 {
    12.0
}
fn d_halls() -> u32 {
    4
}
fn d_radius() -> f32 {
    2.2
}
fn one() -> u32 {
    1
}
fn two() -> u32 {
    2
}
fn yes() -> bool {
    true
}

impl Process for CaveSystem {
    fn apply(&self, cx: &mut EventCtx) -> Result<String, String> {
        let cause = cx.cause;
        let cave = crate::world::cave::kind(cx, Some(&self.cave))?;
        if crate::world::cave::built(cx, cave) {
            cx.warnings.push(format!("cave_system: {} is built in bays, which only `passage` and `lava_tube` lay out", self.cave));
        }
        let lining = self.lining.as_ref().map(|m| cx.mat(m)).transpose()?.unwrap_or(0);
        let own = crate::world::cave::lining(cx, cave);
        let s = cx.state.get::<crate::world::cave::Caves>().0[cave as usize - 1].shape;
        let at = cx.pos(&self.at)?;
        let radius = self.radius.max(1.5);
        let most = 1.0 + s.rough * 1.1;
        let ask = Ask {
            at,
            reach: self.reach.clamp(20.0, 400.0),
            floor: self.height.map_or_else(|| cx.f.height(at.x, at.y) - self.depth, |h| h + cx.f.sea),
            levels: self.levels.clamp(1, 5),
            drop: self.drop.max(6.0),
            halls: self.halls.clamp(1, 16),
            ends: self.ends.min(8),
            entrances: self.entrances.min(6),
            balcony: self.balcony,
            radius,
            hall: self.hall.unwrap_or(radius * 3.0).max(radius * 1.5),
            wide: s.wide * most + s.tilt.abs() * 0.5,
            tall: s.tall * most + s.floor,
        };
        let f = &cx.f;
        let ground = |p: Vec2| f.height(p.x, p.y);
        let wet = |p: Vec2| f.height(p.x, p.y) < f.sea + 0.5 || f.inland.contains_key(&(f.idx(p.x, p.y) as u32));
        let plan = plan(&ask, cx.seed, &ground, &wet).map_err(|e| format!("cave_system at {:.0},{:.0}: {e}", at.x, at.y))?;

        let tubes = plan.tubes(s.floor, cave, [own, if lining != 0 { lining } else { own }], cx.seed);
        let length: f32 = plan.links.iter().filter(|l| l.way != Way::Shaft).flat_map(|l| l.line.windows(2)).map(|w| w[0].distance(w[1])).sum();
        crate::world::cave::clear_openings(cx, &tubes, s.tall);
        cx.state.get::<Tubes>().0.extend(tubes);

        let name = self.poi.as_deref();
        let mut rooms = Vec::new();
        let mut ends = 0;
        for n in &plan.nodes {
            let p = Vec2::new(n.at.x, n.at.z);
            let what = match n.room {
                Room::Hall => "hall",
                Room::End => "end room",
                Room::Mouth => "mouth",
                Room::Ledge => "balcony",
                Room::Brink => "shaft",
                Room::Fork => continue,
            };
            rooms.push(format!("{what} {:.0},{:.0} floor {:.1}", p.x, p.y, n.at.y - cx.f.sea));
            match (n.room, name) {
                (Room::Mouth, name) => cx.pois.push(Poi { name: name.map_or("a cave mouth".into(), |n| format!("a way into {n}")), pos: p, cause }),
                // The first end room is the one the name is for.
                (Room::End, Some(name)) => {
                    if ends == 0 {
                        cx.pois.push(Poi { name: name.to_string(), pos: p, cause });
                    }
                    ends += 1;
                }
                _ => {}
            }
        }
        Ok(format!("{} rooms and {length:.0} m of ways; metres above the sea: {}", rooms.len(), rooms.join("; ")))
    }
}
