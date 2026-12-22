use crate::util::FxHashMap as HashMap;
use crate::world::chronicle::{EventCtx, Process};
use crate::world::dwelling;
use crate::world::city::{self, town_default, BuildingDef, CityFile, DeckDef, StreetDef};
use crate::world::fields::{Fields, Poi, Pos};
use crate::world::noise::hash32;
use crate::world::route;
use crate::world::town::{self, rank, Edge, Kind, Roof, Style};
use glam::Vec2;
use serde::Deserialize;

/// A town or city grown from its inputs (`world/town/`): the roads in from
/// the country, a core and the districts round it each in a style, plots on
/// every frontage, and fields round the outside. Buildings are drawn from
/// their footprints by the city code, the way an imported city is.
#[derive(Deserialize, Debug)]
pub struct Town {
    name: String,
    at: Pos,
    radius: f32,
    /// The core inside the ring road: maze, radial, grid, village.
    #[serde(default = "d_core")]
    core: Style,
    /// Fraction of the radius the core takes; 0 for no ring.
    #[serde(default = "d_core_frac")]
    core_frac: f32,
    /// One style per sector between main roads, cycled.
    #[serde(default)]
    districts: Vec<Style>,
    /// Where roads come in from the country.
    #[serde(default)]
    gates: Vec<Pos>,
    /// A wall round the core.
    #[serde(default)]
    wall: bool,
    /// How far the fields reach past the edge, metres.
    #[serde(default)]
    fields: f32,
    #[serde(default = "d_field_size")]
    field_size: f32,
    /// Corner buildings fill their corner whatever its shape (true), or
    /// are cut back to rectangles (false).
    #[serde(default = "crate::defaults::yes")]
    irregular: bool,
    /// How hard the town is drawn to nearby water (0 not at all, 1 usual).
    #[serde(default = "crate::defaults::one")]
    waterfront: f32,
    /// How far it strings out along the roads in (0 not at all, 1 usual).
    #[serde(default = "crate::defaults::one")]
    ribbon: f32,
    /// Metres between houses in the closed blocks, and at least this
    /// between library houses; 1.6 for a town under 170 m radius when left
    /// out, else terraced wall to wall.
    #[serde(default)]
    gaps: Option<f32>,
    /// Plots thin out toward the edge, except along the roads in.
    #[serde(default = "crate::defaults::yes")]
    gradient: bool,
    /// An outline the town stays inside: the ground an older settlement
    /// held, when a town replaces it.
    #[serde(default)]
    bounds: Vec<Pos>,
    /// Fixed high streets the town is built along (a race road through
    /// it): plots front onto them, nothing is built inside their `width`,
    /// and the town's streets branch off them. The town doesn't pave them.
    #[serde(default)]
    streets: Vec<FixedStreet>,
    /// An outline the fields fill, instead of `fields` m all round.
    #[serde(default)]
    farmland: Vec<Pos>,
    /// Jetties off the quays; false where the world has wharves of its own.
    #[serde(default = "crate::defaults::yes")]
    jetties: bool,
    /// A market square at the centre.
    #[serde(default = "crate::defaults::yes")]
    market: bool,
    /// More squares, at the busiest junctions of the dense districts.
    #[serde(default)]
    squares: u32,
    /// Churches: the first on the market, the rest on the other squares.
    /// One when left out.
    #[serde(default)]
    churches: Option<u32>,
    /// Parks: none under 180 m radius, one to 280 m, two beyond, when left
    /// out.
    #[serde(default)]
    parks: Option<u32>,
    /// Back lanes and passages through the blocks.
    #[serde(default = "crate::defaults::yes")]
    alleys: bool,
    /// Fences between back yards and behind gardens.
    #[serde(default = "crate::defaults::yes")]
    yards: bool,
    /// Library structures to stand on the market, a square, the edge, the
    /// waterfront or anywhere: `{"structure": "market_cross", "near": "market"}`.
    #[serde(default)]
    landmarks: Vec<LandmarkDef>,
    /// Library structures for the detached houses, instead of footprint
    /// houses: a world's own cottages. They turn only by quarter turns, so
    /// they stand where a street runs near north-south or east-west, and
    /// footprint houses take the rest.
    #[serde(default)]
    houses: Vec<String>,
    /// Up to this many more of `houses` on the ground the street plots
    /// leave free (back plots, corners), each facing its nearest street
    /// and reached by a footpath; for a small top where few streets run
    /// square to the compass.
    #[serde(default)]
    infill: u32,
    /// A footpath 1.4 m wide (the kit's `path` street, else its `lane`)
    /// from every library structure's door to the streets, routed round
    /// the buildings and joining the paths already there.
    #[serde(default)]
    paths: bool,
    /// The market is a village green: left as grass on the lie of the
    /// land, the lanes running on across it, not a levelled, paved square.
    #[serde(default)]
    green: bool,
    /// A town on stilts over shallow water: the route kit every street is
    /// laid with instead (a boardwalk, `bayou_walk`). Water up to
    /// `stilt_depth` m deep counts as ground for streets and plots, deeper
    /// channels stay open and the walks span them; nothing is graded or
    /// paved, and only library structures (`houses`, `landmarks`) are
    /// built, each joined to its walk by a short gangway.
    #[serde(default)]
    walkways: Option<String>,
    #[serde(default = "d_stilt_depth")]
    stilt_depth: f32,
    /// Footprint houses on the plots a library house can't take (false:
    /// those plots stay empty, and the town is all library structures,
    /// which an `abandon` event can age).
    #[serde(default = "crate::defaults::yes")]
    footprints: bool,
    /// Region names for the field parcels, picked in turn (for biomes).
    #[serde(default)]
    crops: Vec<String>,
    /// The chance a field has a shed or shack in its corner, as on a
    /// `fields` event.
    #[serde(default)]
    shacks: super::fields::Shacks,
    /// The city kit (`library/cities/`) whose `town` section says what the
    /// town is made of.
    kit: String,
    /// Wall and roof materials by district style, over the kit's.
    #[serde(default, deserialize_with = "crate::library::record_mats")]
    walls: HashMap<String, Vec<String>>,
    #[serde(default, deserialize_with = "crate::library::record_mats")]
    roofs: HashMap<String, Vec<String>>,
    /// The region painted over the town (for its biome).
    #[serde(default)]
    region: Option<String>,
    #[serde(default)]
    seed: u32,
    /// Structures the town is known for, each in a square of its own (plan 2).
    #[serde(default)]
    known_for: Vec<String>,
    /// Which generator: 1 the older one, 2 the present one (docs/TOWNS.md). `VG_TOWN_PLAN` overrides it for every town.
    #[serde(default = "d_plan")]
    plan: u8,
}

fn d_plan() -> u8 {
    1
}

/// One of a town's fixed `streets`: a line and its whole width, metres.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
struct FixedStreet {
    line: Vec<Pos>,
    width: f32,
}

fn d_core() -> Style {
    Style::Maze
}
fn d_core_frac() -> f32 {
    0.35
}
#[derive(Deserialize, Debug)]
struct LandmarkDef {
    structure: String,
    #[serde(default = "anywhere")]
    near: town::Near,
    /// A name for the map and the compass.
    #[serde(default)]
    poi: Option<String>,
}

fn anywhere() -> town::Near {
    town::Near::Anywhere
}

fn d_stilt_depth() -> f32 {
    2.0
}
fn d_field_size() -> f32 {
    70.0
}

fn key(s: Style) -> &'static str {
    match s {
        Style::Grid => "grid",
        Style::Radial => "radial",
        Style::Maze => "maze",
        Style::Suburb => "suburb",
        Style::Village => "village",
        Style::Ribbon => "ribbon",
    }
}

/// The ground under a plan, read from the fields. For a town on stilts
/// (the second field: how deep it may stand), shallow water is ground at
/// the water's level.
pub(super) struct FieldGround<'a>(pub &'a Fields, pub Option<f32>);

/// Whether cell `i` is water or within 0.3 m of the sea's level.
fn wet_cell(f: &Fields, i: usize) -> bool {
    f.open_water(i) || f.h[i] < f.sea + 0.3
}

impl town::Ground for FieldGround<'_> {
    fn height(&self, p: Vec2) -> f32 {
        let h = self.0.height(p.x, p.y);
        if self.1.is_some() {
            h.max(self.0.sea)
        } else {
            h
        }
    }
    fn wet(&self, p: Vec2) -> bool {
        if p.x < 0.0 || p.y < 0.0 || p.x >= self.0.size || p.y >= self.0.size {
            return true;
        }
        let i = self.0.idx(p.x, p.y);
        match self.1 {
            Some(depth) => self.0.open_water(i) && self.0.sea - self.0.h[i] > depth,
            None => wet_cell(self.0, i),
        }
    }
    fn size(&self) -> f32 {
        self.0.size
    }
    fn taken(&self, p: Vec2) -> bool {
        p.x >= 0.0 && p.y >= 0.0 && p.x < self.0.size && p.y < self.0.size && self.0.occupied[self.0.idx(p.x, p.y)]
    }
    fn near_wet(&self, p: Vec2) -> bool {
        // On settled water plots keep PLOT_MARGIN off it; a town on stilts
        // builds over it, and unsettled water keeps the old test.
        if !self.0.settled || self.1.is_some() {
            return self.wet(p);
        }
        self.wet(p) || (0..8).any(|k| self.wet(p + Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4) * PLOT_MARGIN))
    }
    fn settled(&self) -> bool {
        self.0.settled && self.1.is_none()
    }
    fn inland(&self, p: Vec2) -> bool {
        if p.x < 0.0 || p.y < 0.0 || p.x >= self.0.size || p.y >= self.0.size {
            return false;
        }
        let i = self.0.idx(p.x, p.y);
        self.0.h[i] >= self.0.sea && self.0.standing_water(i).is_some()
    }
}

/// How far plots keep off settled water, metres.
const PLOT_MARGIN: f32 = 1.5;

/// What a town (or `fields`, which takes the same kit) falls back on: the
/// defaults of its kit's town roles (`events::Defaults`).
pub fn defaults_used(e: &serde_json::Value, lib: &crate::library::Library) -> Vec<&'static str> {
    e.get("kit").and_then(|k| k.as_str()).and_then(|k| lib.city_kit(k)).map(|k| k.town.defaults_used()).unwrap_or_default()
}

impl Process for Town {
    fn apply(&self, cx: &mut EventCtx) -> Result<String, String> {
        let (seed, cause) = (cx.seed ^ self.seed, cx.cause);
        // The ways this town lays (its roads out, its boardwalks) are its own.
        let ways_from = cx.state.get::<route::Ways>().0.len();
        let lib = cx.lib;
        let Some(kit) = lib.city_kit(&self.kit) else {
            cx.warnings.push(format!("town {}: no city kit called {}", self.name, self.kit));
            return Ok("skipped".into());
        };
        let tk = &kit.town;
        let c = cx.pos(&self.at)?;
        let gates: Vec<Vec2> = cx.points(&self.gates)?;
        let bounds: Vec<Vec2> = cx.points(&self.bounds)?;
        let farmland: Vec<Vec2> = cx.points(&self.farmland)?;
        // Each library structure's size in voxels, compiled once.
        let mut sizes: HashMap<usize, [i32; 3]> = HashMap::default();
        let mut size_of = |def: usize| *sizes.entry(def).or_insert_with(|| crate::world::chronicle::compile_structure(lib, def, &[]).size);
        let mut footprint = |def: usize| {
            let size = size_of(def);
            Vec2::new(size[0] as f32, size[2] as f32) * crate::world::gen::VOXEL
        };
        let mut landmarks = Vec::new();
        for l in &self.landmarks {
            let Some(def) = lib.structure(&l.structure) else {
                cx.warnings.push(format!("town {}: unknown structure {}", self.name, l.structure));
                continue;
            };
            landmarks.push(town::Landmark { id: def, size: footprint(def), near: l.near });
        }
        let mut houses = Vec::new();
        for name in &self.houses {
            let Some(def) = lib.structure(name) else {
                cx.warnings.push(format!("town {}: unknown structure {}", self.name, name));
                continue;
            };
            houses.push(town::Landmark { id: def, size: footprint(def), near: town::Near::Anywhere });
        }
        // What stands in a court, for plan 2: the kit's `court` list, else
        // a tree, or a well where the kit has no trees of its own.
        let plan_no: u8 = lur_base::knob::VG_TOWN_PLAN.parse().unwrap_or(self.plan);
        let mut court = Vec::new();
        if plan_no >= 2 {
            let names = if !tk.court.is_empty() {
                tk.court.clone()
            } else if tk.trees.is_empty() {
                vec!["well".to_string()]
            } else {
                vec!["tree".to_string()]
            };
            for name in &names {
                if name == "tree" {
                    court.push(town::Centre::Tree);
                    continue;
                }
                match lib.structure(name) {
                    Some(def) => court.push(town::Centre::Structure(town::Landmark { id: def, size: footprint(def), near: town::Near::Anywhere })),
                    None => cx.warnings.push(format!("town {}: unknown court structure {}", self.name, name)),
                }
            }
        }
        let features = town::Features {
            market: self.market,
            squares: self.squares,
            churches: self.churches.unwrap_or(1),
            parks: self.parks.unwrap_or(if self.radius > 280.0 {
                2
            } else if self.radius > 180.0 {
                1
            } else {
                0
            }),
            alleys: self.alleys,
            yards: self.yards,
            landmarks,
            houses,
            infill: self.infill,
            paths: self.paths,
            footprints: self.footprints && self.walkways.is_none(),
            court,
            gables: kit.look.gables,
        };
        // Plan 2: every way laid so far.
        let world_ways = if plan_no >= 2 { cx.state.get::<route::Ways>().0.clone() } else { Vec::new() };
        let spec = town::Spec {
            centre: c,
            radius: self.radius,
            seed,
            core: self.core,
            core_frac: self.core_frac,
            outer: self.districts.clone(),
            gates,
            wall: self.wall,
            fields: self.fields,
            field_size: self.field_size,
            irregular: self.irregular,
            features,
            waterfront: self.waterfront,
            ribbon: self.ribbon,
            gaps: self.gaps.unwrap_or(if self.radius < 170.0 { 1.6 } else { 0.0 }),
            gradient: self.gradient,
            bounds,
            farmland,
            roads: cx.state.get::<route::RoadLines>().0.clone(),
            ways: if plan_no >= 2 { world_ways.iter().map(|w| (w.pts.clone(), w.half)).collect() } else { Vec::new() },
            way_ends: if plan_no >= 2 { world_ways.iter().map(|w| Some(w.ends)).collect() } else { Vec::new() },
            // The ends bridges land on, and the ends of decks (a wharf).
            held: if plan_no >= 2 {
                let mut held: Vec<Vec2> = cx.state.get::<route::BridgeHeads>().0.iter().map(|h| h.tip).collect();
                held.extend(world_ways.iter().filter(|w| w.deck && w.pts.len() >= 2).flat_map(|w| [w.pts[0], w.pts[w.pts.len() - 1]]));
                held
            } else {
                Vec::new()
            },
            jetties: self.jetties,
            streets: self.streets.iter().map(|s| Ok((cx.points(&s.line)?, s.width * 0.5))).collect::<Result<_, String>>()?,
            plan: plan_no,
            shared: cx.state.get::<TownDecks>().0.clone(),
        };
        let stilts = self.walkways.as_ref().map(|_| self.stilt_depth);
        let plan = town::generate(&spec, &FieldGround(&cx.f, stilts));
        let measured = town::metrics::metrics(&plan, &FieldGround(&cx.f, stilts));
        if let Some(dir) = lur_base::knob::VG_TOWN_SKETCH.get() {
            let (dir, name) = (std::path::Path::new(&dir), self.name.to_lowercase());
            let dots = town::sketch::metric_dots(&measured);
            if let Err(e) = town::sketch::write(&plan, &FieldGround(&cx.f, stilts), plan.farm.max(plan.districts.ext.reach + 40.0), &dir.join(format!("{name}_plan.png")), &dots)
                .and_then(|_| std::fs::write(dir.join(format!("{name}_metrics.txt")), measured.report(spec.plan)))
            {
                cx.warnings.push(format!("town {}: sketch: {e}", self.name));
            }
        }
        let c = plan.districts.c;
        for n in &plan.notes {
            cx.warnings.push(format!("town {}: {n}", self.name));
        }
        let mut water_note = String::new();
        // On settled water: street ends within 6 m of inland water that are
        // not a quay's end (each a street left stopping at a bank).
        if town::cross::on(&FieldGround(&cx.f, stilts)) {
            let f = &cx.f;
            let inland = |p: Vec2| -> bool {
                let r = 6.0f32;
                let (lo, hi) = ((p - Vec2::splat(r)).max(Vec2::ZERO), (p + Vec2::splat(r)).min(Vec2::splat(f.size - 1.0)));
                (lo.y as usize..=hi.y as usize).any(|z| {
                    (lo.x as usize..=hi.x as usize).any(|x| {
                        let i = z * f.n + x;
                        f.centre(i).distance(p) <= r && f.h[i] >= f.sea && f.standing_water(i).is_some()
                    })
                })
            };
            let quay_end = |p: Vec2| plan.ways.iter().any(|w| w.rank == town::rank::QUAY && w.pts.len() >= 2 && (w.pts[0].distance(p) < 0.5 || w.pts[w.pts.len() - 1].distance(p) < 0.5));
            let at: Vec<String> = measured.ends_at.iter().filter(|(p, _)| inland(*p) && !quay_end(*p)).map(|(p, _)| format!("{:.0},{:.0}", p.x, p.y)).collect();
            water_note = format!("; {} street ends at inland water{}{}", at.len(), if at.is_empty() { "" } else { " (" }, if at.is_empty() { String::new() } else { at.join(" ") + ")" });
        }

        // Regions first, so the fields and the town take their biomes.
        let town_region = cx.f.region_id(self.region.as_deref().unwrap_or("town"));
        let crop_ids: Vec<u8> = self.crops.iter().map(|n| cx.f.region_id(n)).collect();
        let park_id = cx.f.region_id(town_default::PARK_REGION);
        let dist = &plan.districts;
        let reach = plan.farm.max(self.radius * 1.3);
        let f = &mut cx.f;
        let (lo, hi) = ((c - Vec2::splat(reach)).max(Vec2::ZERO), (c + Vec2::splat(reach)).min(Vec2::splat(f.size - 1.0)));
        for z in lo.y as usize..hi.y as usize {
            for x in lo.x as usize..hi.x as usize {
                let i = z * f.n + x;
                let p = f.centre(i);
                if dist.at(p).is_some() {
                    f.region[i] = town_region;
                } else if !crop_ids.is_empty() {
                    let k = plan.crops.at(p);
                    if k != 255 {
                        f.region[i] = crop_ids[k as usize % crop_ids.len()];
                    }
                }
            }
        }
        for &(p, r) in &plan.parks {
            crate::world::chronicle::geom::each_near(&mut cx.f, p, r, |f: &mut Fields, i, _, _| f.region[i] = park_id);
        }

        // What is laid on the ground: all of the plan, or for a town on
        // stilts none of it (its streets are boardwalks, further down).
        let nothing = town::Plan::default();
        let laid = if stilts.is_none() { &plan } else { &nothing };

        // Grade the streets: each one's ground smoothed along it, and the
        // land each side eased down to meet it. On settled water each deck's
        // ends are fixed points of its street's grade, kept in `deck_ends`
        // for the decks.
        let pinned = town::cross::on(&FieldGround(&cx.f, stilts));
        let mut pins = Pins { deck: vec![[None; 2]; laid.decks.len()], ..Default::default() };
        let cut_walls = match &laid.junctions {
            Some(lay) => grade_held(&mut cx.f, laid, lay, cause, pinned.then_some(&mut pins)),
            None => {
                for (wi, way) in laid.ways.iter().enumerate().filter(|(_, w)| w.drawn) {
                    if laid.deck_way.contains(&wi) {
                        continue;
                    }
                    if pinned {
                        grade_pinned(&mut cx.f, laid, way, cause, &mut pins);
                    } else {
                        grade(&mut cx.f, way, cause);
                    }
                }
                Vec::new()
            }
        };
        // Each sited deck's ends, in pairs: as its streets were held to
        // them, or (with no street there) its bank's height.
        for (i, &(a, b)) in laid.decks.iter().enumerate() {
            let (need, _) = deck_need(&cx.f, a, b);
            for (e, p) in [(0, a), (1, b)] {
                let h = pins.deck[i][e].unwrap_or_else(|| cx.f.height(p.x, p.y).max(need));
                pins.ends.push((p, h));
            }
        }
        // A court's widening is level with its lane's end, so the paving
        // carries on without a step, and the ground round it eases down to
        // it (but no street or square already laid moves).
        for ct in laid.courts.iter().filter(|c| c.r > 0.0) {
            let level = cx.f.height(ct.at.x, ct.at.y);
            let (core, feather) = (ct.r + 0.5, 3.5);
            crate::world::chronicle::geom::each_near(&mut cx.f, ct.c, core + feather, |f: &mut Fields, i, d, _| {
                if f.open_water(i) || f.h[i] < f.sea {
                    return;
                }
                if d <= core {
                    f.h[i] = level.max(f.bank_floor(i));
                    f.occupied[i] = true;
                    f.cliff[i] = 0.0;
                    f.cause[i] = cause;
                } else if !f.occupied[i] {
                    let w = 1.0 - (d - core) / feather;
                    f.h[i] = (f.h[i] + (level - f.h[i]) * w * 0.8).max(f.bank_floor(i));
                }
            });
        }
        // The small wedges between streets that meet sharply are paved as
        // little places where the kit has a paving for squares.
        if tk.plaza.is_some() && !laid.wedges.is_empty() {
            let plaza_mat = cx.mat_code(tk.plaza_mat())?;
            for poly in &laid.wedges {
                let c = poly.iter().copied().sum::<Vec2>() / poly.len().max(1) as f32;
                let reach = poly.iter().map(|p| p.distance(c)).fold(0.0, f32::max) + 1.0;
                crate::world::chronicle::geom::each_near(&mut cx.f, c, reach, |f: &mut Fields, i, _, p| {
                    if !f.open_water(i) && town::extent::in_poly(poly, p) {
                        f.surface[i] = plaza_mat;
                        f.occupied[i] = true;
                    }
                });
            }
        }
        // Streets stop at the edge of a paved square; a green they cross.
        let paved: &[town::Square] = if self.green { &[] } else { &plan.plazas };
        // The plaza, paved and level.
        let plaza_mat = cx.mat_code(tk.plaza_mat())?;
        for sq in laid.plazas.iter().filter(|_| !self.green) {
            let base = cx.f.height(sq.c.x, sq.c.y);
            let reach = sq.r.max(sq.w) + 6.0;
            crate::world::chronicle::geom::each_near(&mut cx.f, sq.c, reach * 1.5, |f: &mut Fields, i, _, p| {
                if f.open_water(i) {
                    return;
                }
                if sq.contains(p, 0.0) {
                    f.h[i] = base.max(f.bank_floor(i));
                    f.surface[i] = plaza_mat;
                    f.occupied[i] = true;
                } else {
                    for k in 1..=4 {
                        if sq.contains(p, k as f32) {
                            let t = 1.0 - k as f32 / 5.0;
                            f.h[i] = (f.h[i] + (base - f.h[i]) * t).max(f.bank_floor(i));
                            break;
                        }
                    }
                }
            });
        }

        // The decks' approaches last, after the courts and squares, so
        // they meet the decks' ends.
        pin_others(&mut cx.f, &laid.ways, &laid.deck_way, &pins, cause);
        for (pts, prof, core) in &pins.held {
            lay_nearest(&mut cx.f, pts, prof, *core, cause);
        }
        let deck_ends = pins.ends;
        // The city file the footprint code reads.
        let mut cf = CityFile::default();
        let pick = |list: &[String], h: u32| -> String { list[(h as usize) % list.len()].clone() };
        // Wall and roof materials by district style, in `STYLE_KEYS` order:
        // the event's own list for a style, else the kit's.
        let walls: Vec<Vec<String>> = city::STYLE_KEYS.iter().map(|k| city::TownKit::walls_for(&[&self.walls, &tk.walls], k)).collect();
        let roofs: Vec<Vec<String>> = city::STYLE_KEYS.iter().map(|k| city::TownKit::roofs_for(&[&self.roofs, &tk.roofs], k)).collect();
        let style_at = |s: Style| city::STYLE_KEYS.iter().position(|k| *k == key(s)).unwrap_or(0);
        let trims = tk.trim_list();
        let trees = tk.tree_list();
        let footprints = stilts.is_none() && self.footprints;
        let footprints_on = footprints;
        let (mut wet_plots, mut deck_plots) = (0usize, 0usize);
        for (k, b) in plan.buildings.iter().enumerate().filter(|_| footprints) {
            // On settled water a house whose footprint is wet is not built;
            // one beside the water has its floor seated at least 0.3 m over
            // the water standing within 3 m of it, never cut below it.
            if pinned && !seat_plot(&mut cx.f, &b.poly) {
                wet_plots += 1;
                continue;
            }
            // Nor on the ground held level with a deck's last metres.
            if pinned && by_deck_end(laid, &b.poly) {
                deck_plots += 1;
                continue;
            }
            // The masses of one house share its materials.
            let h = b.form.map_or(b.seed, |f| hash32(seed ^ f.house.wrapping_mul(0x9e37_79b9)));
            let (walls, roofs) = (&walls[style_at(b.style)], &roofs[style_at(b.style)]);
            let floor = match b.kind {
                Kind::Church => 4.0,
                Kind::Shop => 3.2,
                _ => 3.0,
            };
            let style = match b.kind {
                Kind::Shop => "shop",
                Kind::Tower => "block",
                Kind::Row => "block",
                Kind::Hall => "industrial",
                Kind::House => "house",
                Kind::Church => "church",
                Kind::Barn => "industrial",
            };
            // Plan 2: storeys, windows and roof by the building's type.
            let drawn = b.form.map(|form| {
                let w = b.poly[b.front].distance(b.poly[(b.front + 1) % b.poly.len()]);
                dwelling::make(form, &kit.look, b.floors, w, b.roof, b.seed, h)
            });
            let wall = if matches!(b.kind, Kind::Church | Kind::Tower) { tk.church.clone().unwrap_or_else(|| pick(walls, hash32(h ^ 1))) } else { pick(walls, hash32(h ^ 1)) };
            let roof_mat = if b.roof == Roof::Flat { tk.flat_roof.clone().unwrap_or_else(|| pick(roofs, hash32(b.tone ^ 2))) } else { pick(roofs, hash32(b.tone ^ 2)) };
            let mut bd = BuildingDef {
                id: ((seed as u64) << 32) | k as u64,
                style: style.into(),
                poly: b.poly.iter().map(|p| [p.x, p.y]).collect(),
                holes: Vec::new(),
                height: b.floors as f32 * floor + if b.kind == Kind::Church { 2.0 } else { 0.0 },
                // A terrace's roofs are pitched low, across the plot's depth:
                // steep little roofs at every angle read as stripes from above.
                roof_rise: match (b.kind, b.ridge) {
                    (Kind::Row | Kind::Shop, Some(u)) => {
                        let v = Vec2::new(-u.y, u.x);
                        let (lo, hi) = b.poly.iter().fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.dot(v)), h.max(p.dot(v))));
                        ((hi - lo) * 0.5 * 0.45).clamp(1.2, 3.4)
                    }
                    _ => 0.0,
                },
                floor,
                roof: match b.roof {
                    Roof::Gable => "gable",
                    Roof::Hip => "hip",
                    Roof::Flat => "flat",
                }
                .into(),
                wall,
                roof_mat,
                trim: pick(&trims, hash32(h ^ 3)),
                door: b.front,
                ridge: b.ridge.map(|v| [v.x, v.y]),
                // Terraced roofs barely overhang, or each eave laps its
                // neighbour's roof.
                eave: matches!(b.kind, Kind::Row | Kind::Shop).then_some(0.15),
                make: None,
                shutters: None,
            };
            if let Some(d) = drawn {
                // Half the depth its roof spans, across the ridge.
                let ridge = b.ridge.unwrap_or_else(|| {
                    let n = b.poly.len();
                    let e = (0..n).max_by(|&i, &j| b.poly[i].distance(b.poly[(i + 1) % n]).total_cmp(&b.poly[j].distance(b.poly[(j + 1) % n]))).unwrap_or(0);
                    (b.poly[(e + 1) % n] - b.poly[e]).normalize_or_zero()
                });
                let v = Vec2::new(-ridge.y, ridge.x);
                let (lo, hi) = b.poly.iter().fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.dot(v)), h.max(p.dot(v))));
                let half = (hi - lo) * 0.5;
                bd.style = d.style.into();
                bd.floor = d.floor;
                bd.height = d.height;
                bd.roof_rise = if d.make.lean { half * 2.0 * d.pitch } else { half * d.pitch }.clamp(0.5, if d.pitch > 1.5 { 9.0 } else { 6.5 });
                bd.eave = Some(0.4);
                bd.shutters = d.shutters;
                bd.make = Some(d.make);
            }
            cf.buildings.push(bd);
        }
        let mut bridges = 0;
        // What is laid of each way: on plan 1 the way as it is; on plan 2
        // its pieces (`town::junction`), cut back at junctions, tapered,
        // and broken where the surface changes.
        let mut lines: Vec<Laid> = Vec::new();
        // A street stops square at a sited deck's end; the deck is drawn
        // whole from end to end, after the streets.
        let at_deck = |p: Vec2| laid.decks.iter().any(|&(a, b)| a.distance(p) < DECK_END || b.distance(p) < DECK_END);
        for (wi, way) in laid.ways.iter().enumerate().filter(|(_, w)| w.drawn) {
            if laid.deck_way.contains(&wi) {
                continue;
            }
            match &laid.junctions {
                Some(lay) => {
                    for pc in lay.pieces(wi, way) {
                        let cut = [pc.cut[0] || at_deck(pc.pts[0]), pc.cut[1] || at_deck(pc.pts[pc.pts.len() - 1])];
                        lines.push(Laid { mat: street_mat(tk, &laid.ways[pc.surface]), widths: Some(pc.widths), pts: pc.pts, wet: pc.wet, cut, half: way.half, walk: way.walk });
                    }
                }
                None => {
                    let cut = [at_deck(way.pts[0]), at_deck(way.pts[way.pts.len() - 1])];
                    lines.push(Laid { pts: way.pts.clone(), wet: way.wet.clone(), widths: None, mat: street_mat(tk, way), cut, half: way.half, walk: way.walk });
                }
            }
        }
        // Each bridge waits until every line is seen, so half a bridge can
        // meet the deck of the street it joins mid river.
        let mut jobs: Vec<Span> = Vec::new();
        for way in &lines {
            // A point at each end of every crossing, on the bank past the
            // water's edge, and the points between flagged wet.
            let (way, crossings) = at_banks(way, &cx.f, &laid.decks);
            let way = &way;
            let mut crossings = crossings.into_iter();
            let mat = &way.mat;
            // Dry runs are streets; wet runs become a deck on piers. `runw`
            // is the width at each point of `run` (plan 2), `from0` whether
            // the run starts at the line's first point. A street stops square
            // where a deck starts.
            let mut run: Vec<[f32; 2]> = Vec::new();
            let mut runw: Vec<town::junction::Width> = Vec::new();
            let mut from0 = true;
            let mut after_deck = false;
            // Whether the run starts inside a square, which draws over it.
            let mut from_square = false;
            let mut wet_run: Vec<Vec2> = Vec::new();
            let n = way.pts.len();
            let street = |run: &mut Vec<[f32; 2]>, runw: &mut Vec<town::junction::Width>, cut: [bool; 2]| {
                let ws = std::mem::take(runw);
                let (halves, walks) = if way.widths.is_some() { (ws.iter().map(|w| w.half).collect(), ws.iter().map(|w| w.walk).collect()) } else { (Vec::new(), Vec::new()) };
                StreetDef { pts: std::mem::take(run), width: way.half * 2.0, mat: mat.clone(), walk: way.walk, strip: 0.0, halves, walks, cut }
            };
            for k in 0..n {
                let p = way.pts[k];
                // A square is paved all over: the street runs to its edge
                // and a metre in, and starts again where it leaves.
                if paved.iter().any(|sq| sq.contains(p, -1.0)) {
                    if let Some(&[x, z]) = run.last() {
                        let a = Vec2::new(x, z);
                        let e = edge_point(paved, a, p, way.width(k));
                        run.push([e.x, e.y]);
                        runw.push(way.width(k));
                    }
                    if run.len() >= 2 {
                        let s = street(&mut run, &mut runw, [(from0 && way.cut[0]) || after_deck || from_square, true]);
                        cf.streets.push(s);
                    }
                    run.clear();
                    runw.clear();
                    from0 = false;
                    after_deck = false;
                    from_square = false;
                    continue;
                }
                if way.wet[k] {
                    if wet_run.is_empty() && k > 0 {
                        wet_run.push(way.pts[k - 1]);
                    }
                    wet_run.push(p);
                    if run.len() >= 2 {
                        let s = street(&mut run, &mut runw, [(from0 && way.cut[0]) || after_deck || from_square, true]);
                        cf.streets.push(s);
                    }
                    run.clear();
                    runw.clear();
                    from0 = false;
                    after_deck = false;
                    from_square = false;
                } else {
                    if !wet_run.is_empty() {
                        // On settled water only the sited decks are drawn.
                        if let Some((cr, room)) = crossings.next().filter(|_| !pinned) {
                            jobs.push(Span { line: way.pts.clone(), cr, room, half: way.width(k).half, walk: way.width(k).walk, mat: mat.clone() });
                        }
                        wet_run.clear();
                        after_deck = true;
                    }
                    if run.is_empty() && k > 0 && paved.iter().any(|sq| sq.contains(way.pts[k - 1], -1.0)) {
                        let e = edge_point(paved, p, way.pts[k - 1], way.width(k));
                        from_square = true;
                        run.push([e.x, e.y]);
                        runw.push(way.width(k));
                    }
                    run.push([p.x, p.y]);
                    runw.push(way.width(k));
                }
            }
            if run.len() >= 2 {
                let s = street(&mut run, &mut runw, [(from0 && way.cut[0]) || after_deck || from_square, way.cut[1]]);
                cf.streets.push(s);
            }
            // A street that ends out on the water (it met another there, mid
            // river) still carries its half of the bridge.
            if wet_run.len() >= 2 {
                if let Some((cr, room)) = crossings.next().filter(|_| !pinned) {
                    jobs.push(Span { line: way.pts.clone(), cr, room, half: way.width(n - 1).half, walk: way.width(n - 1).walk, mat: mat.clone() });
                }
            }
        }
        // Whole bridges first, then the halves, which meet them.
        jobs.sort_by_key(|j| j.cr.open.iter().any(|&o| o));
        for job in &jobs {
            let (d0, p0) = (cf.decks.len(), cf.piers.len());
            bridge(&mut cf, &cx.f, job, &deck_ends);
            crate::world::crossing::town_decks(cx, &self.name, &cf.decks[d0..], &cf.piers[p0..], &job.line);
            bridges += 1;
        }
        // The ground beside each deck's last metres, which streets graded
        // beside it may have raised, is held to 0.4 m over the deck's top
        // there, so no bank stands over the deck's end.
        for (i, &(a, b)) in laid.decks.iter().enumerate() {
            if laid.deck_fixed.get(i).is_some_and(|f| f.is_some()) {
                continue;
            }
            let Some(way) = laid.deck_way.get(i).and_then(|&wi| laid.ways.get(wi)) else { continue };
            let h = |p: Vec2| deck_ends.iter().find(|e| e.0.distance(p) < DECK_END).map(|e| e.1);
            let (Some(ha), Some(hb)) = (h(a), h(b)) else { continue };
            let len = a.distance(b).max(0.1);
            let u = (b - a) / len;
            let side = Vec2::new(-u.y, u.x);
            let r = way.half + way.walk + 2.5;
            // The deck's half width as drawn (`city::Deck::plain`), and how
            // far off its ends the ground is brought up to it.
            let deck_half = way.half + way.walk + 0.6;
            const OFF_END: f32 = 2.0;
            let f = &mut cx.f;
            let (lo, hi) = (a.min(b) - Vec2::splat(r + 4.0), a.max(b) + Vec2::splat(r + 4.0));
            for z in (lo.y.max(0.0) as usize)..=(hi.y.min(f.size - 1.0) as usize) {
                for x in (lo.x.max(0.0) as usize)..=(hi.x.min(f.size - 1.0) as usize) {
                    let i = z * f.n + x;
                    let d = f.centre(i) - a;
                    let t = d.dot(u);
                    if d.dot(side).abs() > r || t < -OFF_END || t > len + OFF_END || (t > 3.5 && t < len - 3.5) || f.open_water(i) {
                        continue;
                    }
                    let top = ha + (hb - ha) * (t / len).clamp(0.0, 1.0);
                    // Just off each end, as wide as the deck, the ground
                    // comes up to the deck's top, so the end's face doesn't
                    // show where the bank falls away to one side.
                    if (t < 0.0 || t > len) && d.dot(side).abs() <= deck_half + 0.5 {
                        f.h[i] = f.h[i].max(top);
                    }
                    if t < -0.5 || t > len + 0.5 {
                        continue;
                    }
                    if f.h[i] > top + 0.4 {
                        f.h[i] = top + 0.4;
                    }
                }
            }
        }
        // On settled water each sited deck, whole, from end to end, at the
        // heights its streets were held to there.
        for (i, &(a, b)) in laid.decks.iter().enumerate() {
            // Another town drew this one.
            if laid.deck_fixed.get(i).is_some_and(|f| f.is_some()) {
                continue;
            }
            let Some(way) = laid.deck_way.get(i).and_then(|&wi| laid.ways.get(wi)) else { continue };
            let len = a.distance(b);
            let (_, span) = deck_need(&cx.f, a, b);
            let (wa, wb) = span.map_or((len * 0.5, len * 0.5), |(x, y)| (x, y + 0.25));
            let job = Span {
                line: vec![a, b],
                cr: town::Crossing { a: 0.0, b: len, wa, wb, open: [false; 2] },
                room: [0.0; 2],
                half: way.half,
                walk: way.walk,
                mat: street_mat(tk, way),
            };
            let (d0, p0) = (cf.decks.len(), cf.piers.len());
            bridge(&mut cf, &cx.f, &job, &deck_ends);
            // The audit reads each approach along the street off its end.
            let off = |p: Vec2| -> Vec<Vec2> {
                laid.ways
                    .iter()
                    .enumerate()
                    .filter(|(wi, w)| w.drawn && w.pts.len() >= 2 && !laid.deck_way.contains(wi))
                    .find_map(|(_, w)| {
                        let n = w.pts.len();
                        if w.pts[0].distance(p) < DECK_END {
                            Some(w.pts.clone())
                        } else if w.pts[n - 1].distance(p) < DECK_END {
                            Some(w.pts.iter().rev().copied().collect())
                        } else {
                            None
                        }
                    })
                    .unwrap_or_else(|| vec![p])
            };
            let mut street: Vec<Vec2> = off(a).into_iter().rev().collect();
            street.extend(off(b));
            crate::world::crossing::town_decks(cx, &self.name, &cf.decks[d0..], &cf.piers[p0..], &street);
            bridges += 1;
            // For a later town whose road comes over it.
            if let Some(c) = laid.deck_cross.get(i) {
                let h = |p: Vec2| deck_ends.iter().find(|e| e.0.distance(p) < DECK_END).map_or(cx.f.height(p.x, p.y), |e| e.1);
                cx.state.get::<TownDecks>().0.push((*c, [h(a), h(b)]));
            }
        }
        // Plan 2: the junction pads, each surface its way's; none on a
        // paved square, which is paved all over already.
        if let Some(lay) = &laid.junctions {
            for pad in lay.pads.iter().filter(|p| !paved.iter().any(|sq| sq.contains(p.at, 1.0))) {
                cf.pads.push(pad.map(|&k| street_mat(tk, &laid.ways[k])));
            }
        }
        // Turning circles: a disc of the close's surface.
        let close = tk.streets.get("close").cloned().unwrap_or_else(|| town_default::STREET.to_string());
        for &p in &laid.turnings {
            cf.streets.push(StreetDef { pts: vec![[p.x - 0.1, p.y], [p.x + 0.1, p.y]], width: 14.0, mat: close.clone(), walk: 0.0, strip: 0.0, ..Default::default() });
        }
        // Plan 2 courts: the widening paved with its lane's surface, as a
        // ring round the bed where a tree stands (a closed line has no ends
        // to square off), else as a disc.
        for ct in laid.courts.iter().filter(|c| c.r > 0.0) {
            let lane = laid.ways.iter().find(|w| w.drawn && w.pts.len() >= 2 && (w.pts[0].distance(ct.at) < 0.5 || w.pts[w.pts.len() - 1].distance(ct.at) < 0.5));
            let mat = lane.map_or_else(|| close.clone(), |w| street_mat(tk, w));
            let c = ct.c;
            if ct.bed > 0.0 {
                let mid = (ct.r + ct.bed) * 0.5;
                let pts = (0..=32)
                    .map(|j| {
                        let a = j as f32 / 32.0 * std::f32::consts::TAU;
                        [c.x + a.cos() * mid, c.y + a.sin() * mid]
                    })
                    .collect();
                cf.streets.push(StreetDef { pts, width: ct.r - ct.bed, mat, walk: 0.0, strip: 0.0, ..Default::default() });
            } else {
                cf.streets.push(StreetDef { pts: vec![[c.x - 0.1, c.y], [c.x + 0.1, c.y]], width: ct.r * 2.0, mat, walk: 0.0, strip: 0.0, ..Default::default() });
            }
        }
        // Driveways.
        let drive = tk.streets.get("drive").cloned().unwrap_or_else(|| town_default::DRIVE.to_string());
        for &(a, b) in &laid.drives {
            cf.streets.push(StreetDef { pts: vec![[a.x, a.y], [b.x, b.y]], width: 3.0, mat: drive.clone(), walk: 0.0, strip: 0.0, ..Default::default() });
        }
        // Footpaths to the doors of the library houses.
        let path_mat = tk.streets.get("path").or_else(|| tk.streets.get("lane")).cloned().unwrap_or_else(|| town_default::STREET.to_string());
        for pts in &laid.paths {
            cf.streets.push(StreetDef { pts: pts.iter().map(|p| [p.x, p.y]).collect(), width: 1.4, mat: path_mat.clone(), walk: 0.0, strip: 0.0, ..Default::default() });
        }
        for (p, kind) in &laid.trees {
            let k = hash32((p.x as u32).wrapping_mul(73) ^ (p.y as u32).wrapping_mul(9301) ^ seed);
            let name = match kind {
                town::Tree::Park => pick(&trees, k),
                town::Tree::Hedge => trees.last().cloned().unwrap_or_default(),
                town::Tree::Street => trees[0].clone(),
            };
            cf.trees.push((p.x, p.y, name));
        }
        let mut missing = std::collections::BTreeSet::new();
        let (mut built, msg) = city::build(&mut cx.f, &cf, kit, cause, seed, |name| {
            lib.material(name).unwrap_or_else(|| {
                missing.insert(name.to_string());
                crate::world::material::STONE
            })
        });
        for m in missing {
            cx.warnings.push(format!("town {}: unknown material {m}", self.name));
        }
        built.squares = paved.iter().map(|sq| (*sq, plaza_mat)).collect();
        let first_built = {
            let c = cx.state.get::<city::City>();
            let n = c.buildings.len();
            c.absorb(built);
            n
        };
        if pinned && footprints_on {
            water_note += &format!("; {} of {} houses built ({wet_plots} plots wet, {deck_plots} beside a deck's end)", plan.buildings.len() - wet_plots - deck_plots, plan.buildings.len());
        }
        let mut footprints: Vec<Vec<Vec2>> = cf.buildings.iter().map(|b| b.poly.iter().map(|p| Vec2::new(p[0], p[1])).collect()).collect();
        // And the library houses and landmarks standing on the ground (not
        // seated on water or a bank), by their turned boxes, so the water
        // audit sees a town built of the world's own houses too.
        for s in plan.sites.iter().filter(|s| lib.structures.get(s.id).is_some_and(|d| d.base.is_none())) {
            let h = s.size * 0.5;
            footprints.push(vec![s.at - h, Vec2::new(s.at.x + h.x, s.at.y - h.y), s.at + h, Vec2::new(s.at.x - h.x, s.at.y + h.y)]);
        }
        crate::world::crossing::town_plan(cx, &self.name, &laid.ways, &footprints);

        // Plan 2: a cut into a slope is walled in the kit's town or field
        // wall's stone (else the street's own surface), solid from the
        // street up to the ground as it was.
        if CUT_WALLS_ON && !cut_walls.is_empty() {
            let kit_stone = [&tk.town_wall, &tk.field_wall].into_iter().flatten().find_map(|k| {
                let def = &lib.kits[lib.kit(k)?];
                def.rails.first().map(|r| r.mat.clone()).or_else(|| def.mat.clone())
            });
            for wall in &cut_walls {
                let stone = kit_stone.clone().unwrap_or_else(|| street_mat(tk, &laid.ways[wall.way]));
                let m = cx.mat_code(&stone)?;
                // No higher than the ground just behind it now, which plots
                // and other streets may have levelled since it was planned.
                let top: Vec<glam::Vec3> = wall
                    .top
                    .iter()
                    .zip(&wall.out)
                    .map(|(t, o)| {
                        let b = Vec2::new(t.x, t.z) + *o * CUT_WALL_THICK;
                        glam::Vec3::new(t.x, t.y.min(cx.f.height(b.x, b.y)), t.z)
                    })
                    .collect();
                let n = top.len();
                let decks: Vec<city::Deck> = top
                    .windows(2)
                    .enumerate()
                    .map(|(k, w)| city::Deck { square: [k == 0, k + 2 == n], fill: true, rail: false, top: m, body: m, ..city::Deck::plain(w[0], w[1], CUT_WALL_THICK * 0.5) })
                    .collect();
                cx.state.get::<city::City>().decks.extend(decks);
            }
        }
        // Plan 2: stepped lanes, their treads drawn as a stair kit's are, in
        // the kit's `steps` stone or the lane's own surface.
        if let Some(lay) = &laid.junctions {
            for st in &lay.steps {
                let surface = street_mat(tk, &laid.ways[st.way]);
                let tread = tk.steps.clone().unwrap_or_else(|| surface.clone());
                if let Some(k) = route::steps_kit(cx, st.half * 2.0, &surface, &tread, town::junction::LANE_RISER) {
                    let kit = cx.state.get::<route::ribbon::Ribbons>().kits[k].clone();
                    route::emit_pieces(cx, &st.pieces, k, &kit, false);
                }
            }
        }
        let (mut cf_decks, mut cf_piers): (Vec<DeckDef>, Vec<[f32; 4]>) = (Vec::new(), Vec::new());

        // Jetties: decks on piles out over the water.
        for &(a, b) in &plan.piers {
            let top = cx.f.sea + 1.3;
            cf_decks.push(DeckDef { pts: vec![[a.x, top, a.y], [b.x, top, b.y]], width: 5.0, ..Default::default() });
            let n = (a.distance(b) / 6.0) as usize;
            for k in 1..=n {
                let p = a.lerp(b, k as f32 / n as f32);
                for side in [-1.4f32, 1.4] {
                    let q = p + (b - a).perp().normalize_or_zero() * side;
                    cf_piers.push([q.x, q.y, 0.35, top - 0.4]);
                }
            }
        }
        if !cf_decks.is_empty() {
            let jetties = CityFile { decks: cf_decks, piers: cf_piers, ..Default::default() };
            let (built, _) = city::build(&mut cx.f, &jetties, kit, cause, seed ^ 0x7e77, |name| lib.material(name).unwrap_or(crate::world::material::STONE));
            cx.state.get::<city::City>().absorb(built);
        }

        // The town's roads out join the world's road list, for any fields
        // laid later, and the list of ways.
        for (wi, w) in plan.ways.iter().enumerate().filter(|(_, w)| w.rank == rank::COUNTRY) {
            cx.state.get::<route::RoadLines>().0.push((w.pts.clone(), w.half));
            // Its half width at each end, as tapered where it met a road.
            let ends = plan.junctions.as_ref().and_then(|l| l.ways.get(wi)).filter(|d| !d.prof.is_empty()).map_or([w.half + w.walk; 2], |d| {
                let (a, b) = (d.end_width(0), d.end_width(1));
                [a.half + a.walk, b.half + b.walk]
            });
            let town = (plan_no >= 2).then(|| self.name.clone());
            cx.state.get::<route::Ways>().push(route::Way { ends, town, ..route::Way::new(w.pts.clone(), w.half + w.walk) });
        }

        // Landmarks and library houses. A site is the centre of the turned
        // footprint; `place` wants the structure's anchor.
        let mut members = Vec::new();
        for (k, s) in plan.sites.iter().enumerate() {
            let none = HashMap::default();
            let sd = &lib.structures[s.id];
            let size = *sizes.entry(s.id).or_insert_with(|| crate::world::chronicle::compile_structure(lib, s.id, &[]).size);
            let (w, d) = crate::world::shape::rotated_size(size, s.turns);
            let (ax, az) = crate::world::shape::rotate(sd.anchor[0], sd.anchor[2], size, s.turns);
            let at = s.at + Vec2::new(ax as f32 - w as f32 * 0.5, az as f32 - d as f32 * 0.5) * crate::world::gen::VOXEL;
            match cx.place(s.id, at, s.turns as f32 * 90.0, &none, 0.0, hash32(seed ^ (900 + k as u32))) {
                Some(i) => members.push(i),
                None => cx.warnings.push(format!("town {}: a landmark would not stand at {:.0},{:.0}", self.name, s.at.x, s.at.y)),
            }
        }
        // The streets' own things, once every wall they keep off is up.
        let dressed = {
            let all = std::mem::take(&mut cx.state.get::<city::City>().buildings);
            let (list, note) = super::town_dress::dress(cx, &self.name, laid, &all[first_built..], &kit.dress, &self.known_for, self.walkways.is_none(), hash32(seed ^ 0xd7e5));
            cx.state.get::<city::City>().buildings = all;
            members.extend(list);
            note
        };
        town::life::record(cx, &self.name, c, self.radius, laid, first_built, &members, &kit.folk);
        // Its structures, by the town's name, for an `abandon` event.
        cx.state.get::<super::settlement::Settlements>().0.entry(self.name.clone()).or_default().extend(members);
        // Named landmarks: the first site of each structure, in the order
        // they were asked for.
        let mut named = std::collections::HashSet::new();
        for l in &self.landmarks {
            let (Some(poi), Some(def)) = (&l.poi, lib.structure(&l.structure)) else { continue };
            if let Some(s) = plan.sites.iter().enumerate().find(|(k, s)| s.id == def && !named.contains(k)) {
                named.insert(s.0);
                cx.pois.push(Poi { name: poi.clone(), pos: s.1.at, cause });
            }
        }

        // A town on stilts: every street a boardwalk, and a gangway from
        // each building's front to the nearest walk.
        let mut walked = 0.0;
        if let Some(name) = &self.walkways {
            match route::kit_index(cx, name) {
                None => cx.warnings.push(format!("town {}: unknown kit {name}", self.name)),
                Some(k) => {
                    for way in plan.ways.iter().filter(|w| w.drawn) {
                        let pts = town::grow::resample(&way.pts, 2.0);
                        if pts.len() >= 2 {
                            walked += route::lay(cx, &pts, k, 2.0).length;
                        }
                    }
                    for s in &plan.sites {
                        let face = town::quarter_axis(s.turns);
                        let reach = (s.size.x * face.x).abs() * 0.5 + (s.size.y * face.y).abs() * 0.5;
                        let door = s.at + face * reach;
                        let mut best = (f32::MAX, door);
                        for w in plan.ways.iter().filter(|w| w.drawn) {
                            for seg in w.pts.windows(2) {
                                let (d, q, _) = town::graph::seg_foot(seg[0], seg[1], door);
                                if d < best.0 {
                                    best = (d, q);
                                }
                            }
                        }
                        if best.0 > 0.8 && best.0 < 14.0 {
                            let pts = town::grow::resample(&[door, best.1], 0.75);
                            if pts.len() >= 3 {
                                walked += route::lay(cx, &pts, k, 0.0).length;
                            }
                        }
                    }
                }
            }
        }

        // Plan 2: where each road in ends, for the roads laid later and the
        // check after the chronicle (`town::exits`).
        if plan_no >= 2 {
            record_exits(cx, &self.name, &plan, tk, ways_from, self.walkways.is_some())?;
        }

        // Walls and fences.
        let mut fences = 0.0;
        for b in &laid.boundaries {
            let kit = match b.edge {
                Edge::FieldWall => tk.field_wall_kit(),
                Edge::Rail => tk.rail_kit(),
                Edge::Garden => tk.garden_kit(),
                Edge::TownWall => tk.town_wall_kit(),
                Edge::Hedge => tk.hedge_kit(),
            };
            let Some(k) = route::kit_index(cx, kit) else {
                cx.warnings.push(format!("town {}: unknown kit {kit}", self.name));
                continue;
            };
            // Every line at the spacing the field walls use: a ribbon laid
            // from two or three far-apart points comes out empty.
            let pts = town::grow::resample(&b.pts, 2.0);
            if pts.len() < 3 {
                continue;
            }
            let l = route::lay(cx, &pts, k, 4.0);
            fences += l.length;
        }
        // Sheds in the corners of the fields, once their walls stand.
        let (sheds, why) = super::fields::place_shacks(cx, &plan.corners, &self.crops, &self.shacks, &tk.shack_list(), seed);

        let mut extra = if self.walkways.is_some() { format!("; {walked:.0} m of boardwalk") } else { String::new() };
        if sheds > 0 {
            extra += &format!("; {sheds} field sheds ({why})");
        }
        extra += &water_note;
        extra += &dressed;
        let by_rank = |r: u8| plan.ways.iter().filter(|w| w.rank == r).map(|w| w.pts.windows(2).map(|s| s[0].distance(s[1])).sum::<f32>()).sum::<f32>();
        cx.pois.push(Poi { name: self.name.clone(), pos: c, cause });
        Ok(format!(
            "{}: {:.0} m main road, {:.0} m streets, {:.0} m lanes and closes, {} bridges; {} buildings; {:.0} m of field walls and fences; {} districts {:?}; {}; {}; {msg}{extra}; {}",
            self.name,
            by_rank(rank::MAIN) + by_rank(rank::COUNTRY),
            by_rank(rank::STREET) + by_rank(rank::RING),
            by_rank(rank::LANE) + by_rank(rank::CLOSE),
            bridges,
            plan.buildings.len(),
            fences,
            dist.styles.len(),
            dist.styles,
            plan.notes_quiet.join(", "),
            plan.stats,
            measured.summary(spec.plan),
        ))
    }
}

/// A road in's free end within 1.5 times this of its gate is the exit, else
/// any end of it this near, metres; else a free end as far as `EXIT_REACH`
/// out the gate's way from the centre.
const AT_GATE: f32 = 20.0;
const EXIT_REACH: f32 = 150.0;

/// Plan 2: register the town's exits (`town::exits::Exits`): for each gate,
/// the free end of a road in nearest it, the heading out there, the width
/// and surface there and the height it was graded to; with the town's
/// outline and its own ways in `route::Ways` (from `own_from` on).
fn record_exits(cx: &mut EventCtx, name: &str, plan: &town::Plan, tk: &city::TownKit, own_from: usize, stilts: bool) -> Result<(), String> {
    let ways: Vec<(usize, &town::Way)> = plan.ways.iter().enumerate().filter(|(_, w)| w.drawn && !w.fixed && w.pts.len() >= 2).collect();
    let tips: Vec<Vec2> = ways.iter().flat_map(|(_, w)| [w.pts[0], w.pts[w.pts.len() - 1]]).collect();
    let free = |p: Vec2| tips.iter().filter(|q| q.distance(p) < 0.5).count() == 1;
    let lay = plan.junctions.as_ref();
    let mut exits = Vec::new();
    let c = plan.districts.c;
    // Ends of the roads in (main roads and country roads).
    let ends: Vec<(usize, usize, Vec2)> = ways
        .iter()
        .filter(|(_, w)| w.rank == rank::COUNTRY || w.rank == rank::MAIN)
        .flat_map(|&(wi, w)| [(wi, 0, w.pts[0]), (wi, 1, w.pts[w.pts.len() - 1])])
        .collect();
    for &g in &plan.gates {
        // The end at the gate; else the free end nearest it out the gate's
        // way from the centre (a road in stopped at a bank short of a gate
        // out in the water); else any end that way, nearest.
        let toward = |p: Vec2| (p - c).normalize_or_zero().dot((g - c).normalize_or_zero()) >= std::f32::consts::FRAC_1_SQRT_2;
        let nearest = |ok: &dyn Fn(Vec2) -> bool, reach: f32| ends.iter().filter(|e| ok(e.2) && e.2.distance(g) <= reach).min_by(|a, b| a.2.distance(g).total_cmp(&b.2.distance(g))).copied();
        let best = nearest(&|p| free(p), AT_GATE * 1.5)
            .or_else(|| nearest(&|_| true, AT_GATE))
            .or_else(|| nearest(&|p| free(p) && toward(p), EXIT_REACH))
            .or_else(|| nearest(&|p| toward(p), AT_GATE * 3.0));
        let Some((wi, e, _)) = best else { continue };
        let w = &plan.ways[wi];
        let at = if e == 0 { w.pts[0] } else { w.pts[w.pts.len() - 1] };
        if exits.iter().any(|x: &town::exits::Exit| x.at.distance(at) < 0.5) {
            continue;
        }
        let width = lay.and_then(|l| l.ways.get(wi)).filter(|d| !d.prof.is_empty()).map_or(town::junction::Width { half: w.half, walk: w.walk }, |d| d.end_width(e));
        let mat = cx.mat_code(&street_mat(tk, w))?;
        exits.push(town::exits::Exit { at, out: town::exits::end_dir(&w.pts, e == 1), half: width.half + width.walk, mat, top: cx.f.height(at.x, at.y) });
    }
    let dist = &plan.districts;
    let outline = town::exits::outline(dist.c, dist.ext.reach + 8.0, 4.0, 72, &|p| dist.at(p).is_some());
    let own_to = cx.state.get::<route::Ways>().0.len();
    let roads = ways.iter().filter(|(_, w)| w.rank == rank::COUNTRY || w.rank == rank::MAIN).map(|(_, w)| (w.pts.clone(), w.half + w.walk)).collect();
    cx.state.get::<town::exits::Exits>().0.push(town::exits::TownExits { name: name.to_string(), centre: dist.c, outline, exits, own: (own_from..own_to).collect(), roads, stilts });
    Ok(())
}

/// After the chronicle: what each plan 2 town's exits lead to
/// (`town::exits::Outcome`), and at each the measures a player would see:
/// how far the road turns within 25 m past the join and its tightest
/// radius near it, the step in whole width and in height at the join, the
/// longest run beside another way without being on it, and the longest
/// stretch of the town's road lying on another way's carriageway. One line
/// per town and one per fault, for the build log; an exit at nothing is a
/// warning too.
/// A deck this near an exit is on its road in, metres.
const DECK_REACH: f32 = 30.0;

pub fn check_exits(cx: &mut EventCtx) -> Vec<String> {
    use town::exits::{self as ex, Outcome};
    let towns = cx.state.get::<ex::Exits>().0.clone();
    if towns.is_empty() {
        return Vec::new();
    }
    let ways = cx.state.get::<route::Ways>().0.clone();
    let lines: Vec<(Vec<Vec2>, f32)> = ways.iter().map(|w| (w.pts.clone(), w.half)).collect();
    // Places: points of interest, placed structures' middles, seats.
    let mut places: Vec<Vec2> = cx.pois.iter().map(|p| p.pos).collect();
    // And each placed structure's footprint, its corners.
    let mut footprints: Vec<(Vec2, Vec2)> = Vec::new();
    for p in &cx.placed {
        let size = cx.shapes.get(p.shape).map_or([0; 3], |s| s.size);
        let (w, d) = crate::world::shape::rotated_size(size, p.rot);
        let lo = Vec2::new(p.origin[0] as f32, p.origin[2] as f32) * crate::world::gen::VOXEL;
        let hi = lo + Vec2::new(w as f32, d as f32) * crate::world::gen::VOXEL;
        places.push((lo + hi) * 0.5);
        footprints.push((lo, hi));
    }
    places.extend(cx.seats.values().map(|s| s.0));
    let size = cx.f.size;
    // The streets as drawn, indexed for `street_at` (indexed again when the
    // world is built).
    cx.state.get::<city::City>().index();
    let mut out = Vec::new();
    for t in &towns {
        let (mut joined, mut edge, mut short, mut place, mut nothing) = (0, 0, 0, 0, 0);
        let (mut worst_turn, mut worst_radius, mut worst_width, mut worst_height, mut worst_beside, mut worst_on) = (0.0f32, f32::MAX, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
        let mut faults = Vec::new();
        for e in &t.exits {
            let at = format!("{:.0},{:.0}", e.at.x, e.at.y);
            // The town's own road out to this exit, from the exit in.
            let own: Vec<Vec2> = t
                .own
                .iter()
                .filter_map(|&k| ways.get(k))
                .filter(|w| w.pts.len() >= 2)
                .find_map(|w| {
                    if w.pts[0].distance(e.at) < 0.5 {
                        Some(w.pts.clone())
                    } else if w.pts[w.pts.len() - 1].distance(e.at) < 0.5 {
                        Some(w.pts.iter().rev().copied().collect())
                    } else {
                        None
                    }
                })
                .unwrap_or_else(|| vec![e.at, e.at - e.out * ex::BACK]);
            let footpath = |half: f32| half.min(e.half) < 1.0;
            // The ways that are not the town's own, each at its nearest.
            let near: Vec<(f32, usize, usize, Vec2)> = lines
                .iter()
                .enumerate()
                .filter(|(k, (l, _))| !t.own.contains(k) && l.len() >= 2)
                .map(|(k, (l, _))| {
                    let (d, j, q) = ex::nearest(l, e.at);
                    (d, k, j, q)
                })
                .collect();
            let road = near.iter().map(|n| n.0).fold(f32::MAX, f32::min);
            let to_edge = e.at.x.min(e.at.y).min(size - e.at.x).min(size - e.at.y);
            let to_place = places.iter().filter(|p| p.distance(t.centre) > 1.0).map(|p| p.distance(e.at)).fold(f32::MAX, f32::min);
            // Beside another way, and on its carriageway, along the road out.
            for &(d, k, _, _) in &near {
                if d > ex::BESIDE + 60.0 {
                    continue;
                }
                let (l, half) = (&lines[k].0, lines[k].1);
                let (beside, b_at) = ex::alongside(&own, l, half);
                let (on, o_at) = ex::overlay(&own, e.half, &ex::off_mouth(l, &own, half, e.half), half);
                worst_beside = worst_beside.max(beside);
                worst_on = worst_on.max(on);
                if beside > ex::BESIDE_FAULT {
                    faults.push(format!("  exit {} at {at}: runs {beside:.0} m beside another way, about {:.0},{:.0}", t.name, b_at.x, b_at.y));
                }
                if on > 2.0 * e.half {
                    faults.push(format!("  exit {} at {at}: lies {on:.0} m on another way's carriageway, about {:.0},{:.0}", t.name, o_at.x, o_at.y));
                }
            }
            let to_footprint = footprints.iter().map(|&(lo, hi)| (e.at - e.at.clamp(lo, hi)).length()).fold(f32::MAX, f32::min);
            match ex::outcome(road, to_edge, to_place, to_footprint) {
                Outcome::Joined => {
                    joined += 1;
                    // Of the ways there, the one the town's road carries on
                    // into best: at its free end, or on its side.
                    let mut best: Option<(f32, f32, f32, f32)> = None;
                    for &(_, k, j, q) in near.iter().filter(|n| n.0 <= ex::JOINED) {
                        let (line, half) = (&lines[k].0, lines[k].1);
                        let n = line.len();
                        let tip = [line[0], line[n - 1]].iter().position(|p| p.distance(q) < ex::JOINED);
                        let tip = tip.filter(|&te| !ex::met(&lines, k, line[if te == 0 { 0 } else { n - 1 }], &t.own));
                        let (turn, radius, width) = match tip {
                            Some(te) => {
                                let beyond: Vec<Vec2> = if te == 0 { line.clone() } else { line.iter().rev().copied().collect() };
                                let mut through: Vec<Vec2> = ex::head(&own, ex::RADIUS_REACH).into_iter().rev().collect();
                                through.extend(ex::head(&beyond, ex::RADIUS_REACH));
                                let other = ways[k].ends[te];
                                (ex::turning(&own, &beyond), ex::tightest(&through).0, (2.0 * (e.half - other)).abs())
                            }
                            None => {
                                let along = line[j + 1] - line[j];
                                (ex::bend(e.out, along, true), ex::tightest(&ex::head(&own, ex::RADIUS_REACH)).0, 0.0)
                            }
                        };
                        if best.is_none_or(|b| turn < b.0) {
                            best = Some((turn, radius, width, half));
                        }
                    }
                    let (turn, radius, width, half) = best.unwrap_or((0.0, f32::MAX, 0.0, e.half));
                    let h = |s: f32| {
                        let p = e.at + e.out * s;
                        cx.f.height(p.x.clamp(0.0, size - 1.0), p.y.clamp(0.0, size - 1.0))
                    };
                    let height = ((h(1.0) - h(-1.0)) - (h(-1.0) - h(-3.0))).abs();
                    worst_turn = worst_turn.max(turn);
                    worst_radius = worst_radius.min(radius);
                    worst_width = worst_width.max(width);
                    worst_height = worst_height.max(height);
                    if turn > ex::TURN_FAULT {
                        faults.push(format!("  exit {} at {at}: turns {turn:.0} deg within 25 m of the join", t.name));
                    }
                    let limit = if footpath(half) { ex::RADIUS_FAULT_PATH } else { ex::RADIUS_FAULT };
                    if radius < limit {
                        faults.push(format!("  exit {} at {at}: bends at {radius:.0} m radius near the join", t.name));
                    }
                    if width > ex::WIDTH_FAULT {
                        faults.push(format!("  exit {} at {at}: steps {width:.1} m in width at the join", t.name));
                    }
                    if height > ex::HEIGHT_FAULT {
                        faults.push(format!("  exit {} at {at}: steps {height:.2} m in height at the join", t.name));
                    }
                    // The mouth: no pavement or kerb across the carriageway
                    // from just inside the join to a pavement's width past
                    // it, and no street surface running on past the end
                    // where no way is (a round end).
                    let city = cx.state.get::<city::City>();
                    let off_ways = |p: Vec2| lines.iter().enumerate().all(|(k, (w, h))| t.own.contains(&k) || w.len() < 2 || ex::nearest(w, p).0 > h + 0.5);
                    let (kerb, round) = ex::mouth(e, city.pavement, &|p: Vec2| city.street_at(p.x, p.y), &off_ways);
                    if kerb {
                        faults.push(format!("  exit {} at {at}: a pavement crosses the join's mouth", t.name));
                    }
                    if round {
                        faults.push(format!("  exit {} at {at}: the street's end runs round past the join", t.name));
                    }
                }
                Outcome::Edge => edge += 1,
                Outcome::Short => {
                    short += 1;
                    faults.push(format!("  exit {} at {at}: ends {road:.0} m short of a way", t.name));
                }
                Outcome::Place => place += 1,
                // A stilt town's boardwalk ends at a landing over the water.
                Outcome::Nothing if t.stilts => place += 1,
                Outcome::Nothing => {
                    nothing += 1;
                    faults.push(format!("  exit {} at {at}: ends at nothing", t.name));
                    // A bridge on the road in, out to an exit that leads
                    // nowhere.
                    let deck = cx.state.get::<city::City>().decks.iter().any(|d| [d.a, d.b].iter().any(|q| Vec2::new(q.x, q.z).distance(e.at) < DECK_REACH));
                    if deck {
                        faults.push(format!("  exit {} at {at}: a deck on the road in leads to nothing", t.name));
                    }
                    cx.warnings.push(format!("town {}: the road out at {at} ends at nothing", t.name));
                }
            }
        }
        // Ways laid near the town that end beside its road in: within 40 m
        // of an exit, or 25 m of a road in outside the town, touching no
        // way and no place.
        for (k, (l, _)) in lines.iter().enumerate().filter(|(k, (l, _))| !t.own.contains(k) && l.len() >= 2) {
            for p in [l[0], l[l.len() - 1]] {
                let Some((d, _, h)) = t.road_in_near(p) else { continue };
                let near = t.exits.iter().any(|e| e.at.distance(p) < ex::GATE_JOIN) || (d < ex::SHORT_OF_ROAD && !t.inside(p));
                let touches = d <= h + 1.0 || lines.iter().enumerate().any(|(j, (w, wh))| j != k && w.len() >= 2 && ex::nearest(w, p).0 <= wh + 1.0);
                let at_place = footprints.iter().any(|&(lo, hi)| (p - p.clamp(lo, hi)).length() <= ex::AT_PLACE) || places.iter().any(|q| q.distance(p) <= ex::AT_PLACE);
                if near && !touches && !at_place {
                    faults.push(format!("  exit {}: a way ends {:.0} m short of the road in at {:.0},{:.0}", t.name, d - h, p.x, p.y));
                }
            }
        }
        let radius = if worst_radius == f32::MAX { "-".to_string() } else { format!("{worst_radius:.0}") };
        out.push(format!(
            "  exits {}: {} exits, {joined} joined, {edge} at the edge, {short} short of a way, {place} at a place, {nothing} at nothing; worst turn {worst_turn:.0} deg, tightest radius {radius} m, width step {worst_width:.1} m, height step {worst_height:.2} m, beside {worst_beside:.0} m, on another way {worst_on:.0} m",
            t.name,
            t.exits.len()
        ));
        out.extend(faults);
    }
    out
}

/// A line of street to lay: a way, or on plan 2 a piece of one.
struct Laid {
    pts: Vec<Vec2>,
    wet: Vec<bool>,
    /// The width at each point (plan 2); None: `half` and `walk` all along.
    widths: Option<Vec<town::junction::Width>>,
    mat: String,
    /// The first (last) point stops square at a junction's pad.
    cut: [bool; 2],
    half: f32,
    walk: f32,
}

impl Laid {
    fn width(&self, k: usize) -> town::junction::Width {
        match &self.widths {
            Some(w) => w[k.min(w.len() - 1)],
            None => town::junction::Width { half: self.half, walk: self.walk },
        }
    }
}

fn street_mat(tk: &city::TownKit, way: &town::Way) -> String {
    let r = match way.rank {
        rank::MAIN => "main",
        rank::RING => "ring",
        rank::STREET => "street",
        rank::LANE => "lane",
        rank::CLOSE => "close",
        rank::ALLEY => "alley",
        rank::QUAY => "quay",
        _ => "country",
    };
    tk.streets
        .get(&format!("{}_{r}", key(way.style)))
        .or_else(|| tk.streets.get(r))
        .cloned()
        .unwrap_or_else(|| town_default::STREET.to_string())
}

/// Where the line from `out` (outside every square) to `inn` (inside one)
/// crosses the square's edge, carried a metre on in, and further where the
/// street comes in at a slant, until its whole square end is inside.
fn edge_point(sqs: &[town::Square], out: Vec2, inn: Vec2, width: town::junction::Width) -> Vec2 {
    let (mut a, mut b) = (0.0f32, 1.0f32);
    for _ in 0..20 {
        let m = (a + b) * 0.5;
        if sqs.iter().any(|sq| sq.contains(out.lerp(inn, m), 0.0)) {
            b = m;
        } else {
            a = m;
        }
    }
    let u = (inn - out).normalize_or_zero();
    let e = out.lerp(inn, b) + u;
    let r = width.half + width.walk;
    let side = Vec2::new(-u.y, u.x) * r;
    let held = |q: Vec2| [q - side, q + side].iter().filter(|&&c| sqs.iter().any(|sq| sq.contains(c, 0.0))).count();
    // The first place as much of the end is inside as ever is: where a
    // street comes in by a corner one side never is.
    let mut best = (held(e), e);
    for k in 1..=(r * 2.0) as i32 {
        let q = e + u * (k as f32 * 0.5);
        if held(q) > best.0 && sqs.iter().any(|sq| sq.contains(q, 0.0)) {
            best = (held(q), q);
        }
    }
    best.1
}

/// Smooth the ground along a street and ease the land each side to it.
fn grade(f: &mut Fields, way: &town::Way, cause: u16) {
    if way.pts.len() < 2 {
        return;
    }
    let prof = avg_profile(f, &way.pts, &way.wet);
    lay_profile(f, &way.pts, &prof, way.half + way.walk + 0.5, cause);
}

/// The ground along a line averaged over about 20 m, leaving out the
/// points over water.
fn avg_profile(f: &Fields, pts: &[Vec2], wet: &[bool]) -> Vec<f32> {
    let n = pts.len();
    let raw: Vec<f32> = pts.iter().map(|p| f.height(p.x, p.y)).collect();
    // A moving average over about 20 m.
    let mut prof = raw.clone();
    for k in 0..n {
        let (mut s, mut w) = (0.0, 0.0);
        let mut acc = 0.0;
        let mut j = k;
        while j > 0 && acc < 10.0 {
            acc += pts[j].distance(pts[j - 1]);
            j -= 1;
        }
        let from = j;
        acc = 0.0;
        j = k;
        while j + 1 < n && acc < 10.0 {
            acc += pts[j].distance(pts[j + 1]);
            j += 1;
        }
        for (q, &h) in raw.iter().enumerate().take(j + 1).skip(from) {
            if !wet[q] {
                s += h;
                w += 1.0;
            }
        }
        if w > 0.0 {
            prof[k] = s / w;
        }
    }
    prof
}

/// On settled water, plan 1's grading with each crossing's deck ends held
/// as fixed points of the street's grade (`deck_pins`): the line taken at
/// stations no more than 2 m apart and at each deck's ends, so the street
/// meets the deck's end at its height. The ends' heights go to `ends`.

fn grade_pinned(f: &mut Fields, plan: &town::Plan, way: &town::Way, cause: u16, ends: &mut Pins) {
    if way.pts.len() < 2 {
        return;
    }
    let crs = way_crossings(f, &way.pts, &way.wet, way.half, &plan.decks);
    let at_deck = |p: Vec2| plan.decks.iter().any(|&(a, b)| a.distance(p) < DECK_END || b.distance(p) < DECK_END);
    if crs.is_empty() && !at_deck(way.pts[0]) && !at_deck(way.pts[way.pts.len() - 1]) {
        grade(f, way, cause);
        return;
    }
    let n = way.pts.len();
    let mut cum = vec![0.0f32; n];
    for k in 1..n {
        cum[k] = cum[k - 1] + way.pts[k - 1].distance(way.pts[k]);
    }
    let len = cum[n - 1];
    let mut st: Vec<f32> = cum.clone();
    let mut s = 2.0;
    while s < len {
        st.push(s);
        s += 2.0;
    }
    for c in &crs {
        st.extend([c.a, c.b]);
    }
    st.sort_by(|x, y| x.total_cmp(y));
    st.dedup_by(|x, y| (*x - *y).abs() <= 0.05);
    let pts: Vec<Vec2> = st.iter().map(|&s| town::lots::point_at(&way.pts, s).0).collect();
    let wet: Vec<bool> = st.iter().map(|&s| crs.iter().any(|c| (s > c.a + 0.05 && s < c.b - 0.05) || (c.open[0] && s <= c.wb) || (c.open[1] && s >= c.wa))).collect();
    let mut prof = avg_profile(f, &pts, &wet);
    deck_pins(f, &pts, &st, &mut prof, &crs, ends, way.half + way.walk + 0.5);
    pin_deck_ends(f, plan, &pts, &st, &mut prof, ends, way.half + way.walk + 0.5);
    lay_profile(f, &pts, &prof, way.half + way.walk + 0.5, cause);
}

/// How near a street's end must be to a sited deck's end to be the
/// street off it, metres (they are the same node of the street graph).
const DECK_END: f32 = 0.3;

/// On settled water, the height a sited deck's ends must stand at for its
/// underside to clear the water under it (a culvert's top, for water under
/// `town::CULVERT` m), and the water's stretch along it (from, to, metres
/// from `a`; none where it is dry).
fn deck_need(f: &Fields, a: Vec2, b: Vec2) -> (f32, Option<(f32, f32)>) {
    let len = a.distance(b);
    let n = (len / 0.25).ceil().max(1.0) as usize;
    let mut level = f.sea;
    let mut span: Option<(f32, f32)> = None;
    for j in 0..=n {
        let s = len * j as f32 / n as f32;
        let p = a.lerp(b, j as f32 / n as f32);
        if p.x < 0.0 || p.y < 0.0 || p.x >= f.size || p.y >= f.size {
            continue;
        }
        let i = f.idx(p.x, p.y);
        if !wet_cell(f, i) {
            continue;
        }
        span = Some(span.map_or((s, s), |(x, _)| (x, s)));
        if let Some(l) = f.standing_water(i) {
            level = level.max(l);
        }
    }
    let culvert = span.is_none_or(|(x, y)| y - x < town::CULVERT);
    (if culvert { level + CULVERT_TOP } else { level + END_CLEAR + city::BRIDGE_SLAB }, span)
}

/// A street that ends at a sited deck's end (`Plan::decks`) is held to
/// that end's height: its own grade there, or higher where the deck must
/// stand higher to clear the water (`deck_need`). It is cut and filled to
/// it (`town::cross::pin_profile`), the height goes to `pins.deck`, and its
/// approach is kept to be laid again last (`Pins::held`).
/// The decks drawn by towns so far, each with its ends' heights: a later
/// town's road over the same water goes over one of these
/// (`town::Spec::shared`).
#[derive(Default)]
pub struct TownDecks(pub Vec<(town::cross::Cross, [f32; 2])>);

impl crate::world::chronicle::EventState for TownDecks {}

fn pin_deck_ends(f: &Fields, plan: &town::Plan, pts: &[Vec2], st: &[f32], prof: &mut [f32], pins: &mut Pins, core: f32) {
    let n = pts.len();
    if n < 2 {
        return;
    }
    let mut held: Vec<(f32, f32, i8)> = Vec::new();
    for (i, &(a, b)) in plan.decks.iter().enumerate() {
        for (e, p) in [(0, a), (1, b)] {
            for (k, side) in [(0usize, 1i8), (n - 1, -1)] {
                if pts[k].distance(p) >= DECK_END {
                    continue;
                }
                let (need, _) = deck_need(f, a, b);
                // Grading never sinks a bank cell under the water beside it
                // (`Fields::bank_floor`): an end set lower would be raised
                // there and stand proud of the deck.
                let mut floor = f32::MIN;
                let r = core + 1.0;
                for z in ((p.y - r).floor().max(0.0) as usize)..=((p.y + r).ceil().min(f.size - 1.0) as usize) {
                    for x in ((p.x - r).floor().max(0.0) as usize)..=((p.x + r).ceil().min(f.size - 1.0) as usize) {
                        let i = z * f.n + x;
                        if f.centre(i).distance(p) <= r && !f.open_water(i) {
                            floor = floor.max(f.bank_floor(i));
                        }
                    }
                }
                // Nor is the deck's top left more than 0.4 m under the bank
                // beside its last 3 m, where a street off to the side may
                // stand higher than its own.
                let other = if e == 0 { b } else { a };
                let u = (other - p).normalize_or_zero();
                let side_n = Vec2::new(-u.y, u.x);
                let mut bank = f32::MIN;
                let r = core + 2.0;
                for z in ((p.y - r - 3.0).floor().max(0.0) as usize)..=((p.y + r + 3.0).ceil().min(f.size - 1.0) as usize) {
                    for x in ((p.x - r - 3.0).floor().max(0.0) as usize)..=((p.x + r + 3.0).ceil().min(f.size - 1.0) as usize) {
                        let i = z * f.n + x;
                        let d = f.centre(i) - p;
                        let t = d.dot(u);
                        if (0.0..=3.0).contains(&t) && d.dot(side_n).abs() <= r && !f.open_water(i) {
                            let c = f.centre(i);
                            bank = bank.max(f.height(c.x, c.y) - 0.4);
                        }
                    }
                }
                // Nor under the bank beside the other end's last 3 m, where
                // the deck slopes down from that end to this one: this end
                // stands high enough that the slope keeps the top within
                // 0.4 m of that ground (the other end taken at its ground or
                // the height the water needs, the higher).
                let len = a.distance(b).max(0.1);
                // The other end as pinned already, else about where its
                // street will hold it: the ground there or up to 4 m on off
                // it, or the height the water needs, the highest.
                let ho = pins.deck[i][1 - e].unwrap_or_else(|| (0..=4).map(|k| { let q = other + u * k as f32; f.height(q.x, q.y) }).fold(need, f32::max));
                let mut pair = f32::MIN;
                for z in ((other.y - r - 3.0).floor().max(0.0) as usize)..=((other.y + r + 3.0).ceil().min(f.size - 1.0) as usize) {
                    for x in ((other.x - r - 3.0).floor().max(0.0) as usize)..=((other.x + r + 3.0).ceil().min(f.size - 1.0) as usize) {
                        let i = z * f.n + x;
                        let d = f.centre(i) - other;
                        let t = -d.dot(u);
                        if (0.25..=3.5).contains(&t) && t < len && d.dot(side_n).abs() <= r && !f.open_water(i) {
                            let c = f.centre(i);
                            let g = f.height(c.x, c.y);
                            if g - 0.3 <= ho {
                                pair = pair.max(ho - (ho - g + 0.3) * len / t);
                            }
                        }
                    }
                }
                let h = match plan.deck_fixed.get(i).copied().flatten() {
                    Some(hs) => hs[e],
                    None => prof[k].max(need).max(floor).max(bank).max(pair),
                };
                pins.deck[i][e] = Some(h);
                held.push((st[k], h, side));
            }
        }
    }
    if held.is_empty() {
        return;
    }
    town::cross::pin_profile(st, prof, &held);
    for &(s0, _, side) in &held {
        let ks: Vec<usize> = (0..n).filter(|&k| (st[k] - s0) * side as f32 >= -0.05 && (st[k] - s0).abs() <= town::cross::APPROACH + 0.05).collect();
        if ks.len() >= 2 {
            let mut ks = ks;
            if side < 0 {
                ks.reverse();
            }
            pins.held.push((ks.iter().map(|&k| pts[k]).collect(), ks.iter().map(|&k| prof[k]).collect(), core));
        }
    }
}

/// The crossings of a street's line against the water as the town sees it.
/// Each is stretched to the ends of the sited deck it lies on (`decks`).
fn way_crossings(f: &Fields, pts: &[Vec2], wet_pts: &[bool], half: f32, decks: &[(Vec2, Vec2)]) -> Vec<town::Crossing> {
    let wet = |p: Vec2| p.x < 0.0 || p.y < 0.0 || p.x >= f.size || p.y >= f.size || wet_cell(f, f.idx(p.x, p.y));
    let mut crs = town::crossings(pts, wet_pts, half, &wet);
    town::cross::widen(pts, &mut crs, decks);
    crs
}

/// The highest settled water along a crossing's wet stretch of `pts`, or
/// the sea's level where none stands.
fn water_level(f: &Fields, pts: &[Vec2], c: &town::Crossing) -> f32 {
    let w = (c.wb - c.wa).max(0.0);
    let k = (w / 0.5).ceil().max(1.0) as usize;
    (0..=k)
        .map(|j| town::lots::point_at(pts, c.wa + w * j as f32 / k as f32).0)
        .filter_map(|p| f.standing_water(f.idx(p.x, p.y)))
        .fold(f.sea, f32::max)
}

/// Hold a profile (`prof` at stations `st` along `pts`) to the ends of its
/// crossings `crs` (whole ones: half bridges are met mid river as before).
/// Each end stands at the street's own grade there or, where that is too
/// low, high enough for the deck's underside to clear the water by
/// `END_CLEAR` (a culvert's top by `CULVERT_TOP`); the street is then cut
/// and filled to it (`town::cross::pin_profile`), and under the deck the
/// ground is kept below its underside. Each end and its height go to `ends`
/// for `bridge`.
fn deck_pins(f: &Fields, pts: &[Vec2], st: &[f32], prof: &mut [f32], crs: &[town::Crossing], pins_out: &mut Pins, core: f32) {
    let ends = &mut pins_out.ends;
    let at = |prof: &[f32], s: f32| -> f32 {
        let k = st.partition_point(|&v| v < s);
        if k == 0 {
            return prof[0];
        }
        if k >= st.len() {
            return prof[st.len() - 1];
        }
        let t = (s - st[k - 1]) / (st[k] - st[k - 1]).max(1e-6);
        prof[k - 1] + (prof[k] - prof[k - 1]) * t
    };
    let line: Vec<Vec2> = pts.to_vec();
    let mut pins = Vec::new();
    let mut decks = Vec::new();
    for c in crs.iter().filter(|c| !c.open[0] && !c.open[1]) {
        let level = water_level(f, &line, c);
        let culvert = c.wb - c.wa < town::CULVERT;
        let need = if culvert { level + CULVERT_TOP } else { level + END_CLEAR + city::BRIDGE_SLAB };
        let ea = at(prof, c.a).max(need);
        let eb = at(prof, c.b).max(need);
        pins.push((c.a, ea, -1i8));
        pins.push((c.b, eb, 1i8));
        decks.push((c.a, c.b, ea, eb, culvert));
        ends.push((town::lots::point_at(&line, c.a).0, ea));
        ends.push((town::lots::point_at(&line, c.b).0, eb));
    }
    town::cross::pin_profile(st, prof, &pins);
    for &(a, b, ea, eb, culvert) in &decks {
        let under = if culvert { 0.0 } else { city::BRIDGE_SLAB };
        for k in 0..st.len() {
            if st[k] > a + 0.05 && st[k] < b - 0.05 {
                let t = (st[k] - a) / (b - a).max(1e-3);
                prof[k] = prof[k].min(ea + (eb - ea) * t - under);
            }
        }
        // Each approach, to be laid again once every street is graded.
        for (lo, hi, s, e, out) in [(a - town::cross::APPROACH, a, a, ea, -1.0f32), (b, b + town::cross::APPROACH, b, eb, 1.0)] {
            let ks: Vec<usize> = (0..st.len()).filter(|&k| st[k] >= lo - 0.05 && st[k] <= hi + 0.05).collect();
            let run = ks.first().zip(ks.last()).map_or(0.0, |(&k0, &k1)| st[k1] - st[k0]);
            if run >= town::cross::APPROACH - 1.0 {
                pins_out.held.push((ks.iter().map(|&k| pts[k]).collect(), ks.iter().map(|&k| prof[k]).collect(), core));
            } else {
                // The street stops at a junction just off the deck (plan 2
                // cuts its ways there): the approach is laid straight on
                // along the deck's line, level for `PIN_FLAT`-ish and then
                // toward the ground no steeper than 1 in 8.
                let p = town::lots::point_at(&line, s).0;
                let dir = (town::lots::point_at(&line, s + out * 0.5).0 - town::lots::point_at(&line, s - out * 0.5).0).normalize_or_zero();
                if dir == Vec2::ZERO {
                    continue;
                }
                let lim = (town::cross::APPROACH - 1.5) / 8.0;
                let q = p + dir * town::cross::APPROACH;
                let hq = e + (f.height(q.x, q.y) - e).clamp(-lim, lim);
                pins_out.held.push((vec![p, p + dir * 1.5, q], vec![e, e, hq], core));
            }
        }
    }
}

/// Every other street that meets a deck's end within `cross::APPROACH` m
/// of it (one that goes on from a junction just off the deck, or a quay it
/// lands on) is held to that end's height the same way, from the point on
/// it nearest the end: a street graded on its own would meet the deck with
/// a step.
fn pin_others(f: &mut Fields, ways: &[town::Way], decks: &[usize], pins: &Pins, cause: u16) {
    for (_, way) in ways.iter().enumerate().filter(|(wi, w)| w.drawn && w.pts.len() >= 2 && !decks.contains(wi)) {
        let n = way.pts.len();
        let mut cum = vec![0.0f32; n];
        for k in 1..n {
            cum[k] = cum[k - 1] + way.pts[k - 1].distance(way.pts[k]);
        }
        let len = cum[n - 1];
        let mut st: Vec<f32> = cum.clone();
        let mut s = 1.0;
        while s < len {
            st.push(s);
            s += 1.0;
        }
        st.sort_by(|x, y| x.total_cmp(y));
        st.dedup_by(|x, y| (*x - *y).abs() <= 0.05);
        let pts: Vec<Vec2> = st.iter().map(|&s| town::lots::point_at(&way.pts, s).0).collect();
        let mut held = Vec::new();
        for pair in pins.ends.chunks(2) {
            let [(pa, ea), (pb, eb)] = pair else { continue };
            // The street that carries this deck is pinned already.
            let near = |q: Vec2| pts.iter().any(|p| p.distance(q) < 1.0);
            if near(*pa) && near(*pb) {
                continue;
            }
            for &(p, e) in [(*pa, *ea), (*pb, *eb)].iter() {
                let Some(k) = (0..pts.len()).filter(|&k| pts[k].distance(p) < way.half + way.walk + 1.5).min_by(|&x, &y| pts[x].distance(p).total_cmp(&pts[y].distance(p))) else { continue };
                held.push((st[k], e, 0i8));
            }
        }
        if held.is_empty() {
            continue;
        }
        let mut prof: Vec<f32> = pts.iter().map(|p| f.height(p.x, p.y)).collect();
        town::cross::pin_profile(&st, &mut prof, &held);
        // Only the stretch the pins reach is laid again.
        let reach = |s: f32| held.iter().any(|h| (s - h.0).abs() <= town::cross::APPROACH + 4.0);
        let ks: Vec<usize> = (0..st.len()).filter(|&k| reach(st[k])).collect();
        for run in ks.chunk_by(|a, b| *b == *a + 1) {
            if run.len() >= 2 {
                let rp: Vec<Vec2> = run.iter().map(|&k| pts[k]).collect();
                let rh: Vec<f32> = run.iter().map(|&k| prof[k]).collect();
                lay_nearest(f, &rp, &rh, way.half + way.walk + 0.5, cause);
            }
        }
    }
}

/// On settled water, each deck's ends and their heights (`deck_pins`), for
/// `bridge`; and each deck's approaches with their profiles, laid again
/// after every street is graded so a street graded later (one that meets
/// the approach, or runs beside it) doesn't leave a step at the deck's end.
#[derive(Default)]
struct Pins {
    ends: Vec<(Vec2, f32)>,
    held: Vec<(Vec<Vec2>, Vec<f32>, f32)>,
    /// Each sited deck's end heights, as the streets off them were held.
    deck: Vec<[Option<f32>; 2]>,
}

/// Lay a profile: the ground under the street (within `core` of its line)
/// to it, and the land each side eased toward it.
fn lay_profile(f: &mut Fields, pts: &[Vec2], prof: &[f32], core: f32, cause: u16) {
    let feather = 4.0;
    for (k, s) in pts.windows(2).enumerate() {
        let (a, b) = (s[0], s[1]);
        let lo = a.min(b) - Vec2::splat(core + feather);
        let hi = a.max(b) + Vec2::splat(core + feather);
        for z in (lo.y.max(0.0) as usize)..(hi.y.min(f.size - 1.0) as usize) {
            for x in (lo.x.max(0.0) as usize)..(hi.x.min(f.size - 1.0) as usize) {
                let i = z * f.n + x;
                if f.open_water(i) || f.h[i] < f.sea {
                    continue;
                }
                let p = f.centre(i);
                let (d, _, t) = town::graph::seg_foot(a, b, p);
                let y = prof[k] + (prof[k + 1] - prof[k]) * t;
                if d <= core {
                    f.h[i] = y.max(f.bank_floor(i));
                    f.occupied[i] = true;
                    f.cliff[i] = 0.0;
                    f.cause[i] = cause;
                } else if d <= core + feather {
                    let w = 1.0 - (d - core) / feather;
                    f.h[i] = (f.h[i] + (y - f.h[i]) * w * 0.8).max(f.bank_floor(i));
                }
            }
        }
    }
}

/// `lay_profile`, each cell taking its height from the nearest point of the
/// line rather than the last segment that reaches it: a deck's approach,
/// laid at stations a metre or two apart, would otherwise take the height
/// several metres out at the deck's end.
fn lay_nearest(f: &mut Fields, pts: &[Vec2], prof: &[f32], core: f32, cause: u16) {
    let feather = 4.0;
    let mut best: std::collections::BTreeMap<usize, (f32, f32)> = std::collections::BTreeMap::new();
    for (k, s) in pts.windows(2).enumerate() {
        let (a, b) = (s[0], s[1]);
        let lo = a.min(b) - Vec2::splat(core + feather);
        let hi = a.max(b) + Vec2::splat(core + feather);
        for z in (lo.y.max(0.0) as usize)..(hi.y.min(f.size - 1.0) as usize) {
            for x in (lo.x.max(0.0) as usize)..(hi.x.min(f.size - 1.0) as usize) {
                let i = z * f.n + x;
                let (d, _, t) = town::graph::seg_foot(a, b, f.centre(i));
                if d <= core + feather && best.get(&i).is_none_or(|e| d < e.0) {
                    best.insert(i, (d, prof[k] + (prof[k + 1] - prof[k]) * t));
                }
            }
        }
    }
    for (i, (d, y)) in best {
        if f.open_water(i) || f.h[i] < f.sea {
            continue;
        }
        if d <= core {
            f.h[i] = y.max(f.bank_floor(i));
            f.occupied[i] = true;
            f.cliff[i] = 0.0;
            f.cause[i] = cause;
        } else {
            let w = 1.0 - (d - core) / feather;
            f.h[i] = (f.h[i] + (y - f.h[i]) * w * 0.8).max(f.bank_floor(i));
        }
    }
}

/// A street graded more than this far under the ground at its edge is cut
/// into the slope, and the cut is walled, metres.
const CUT_WALL: f32 = 1.0;
/// How thick a cut's wall is, standing just outside the street's edge.
const CUT_WALL_THICK: f32 = 1.0;
/// Cut walls are planned but not drawn: in Vila Azul (plan 2, the stepped
/// lane near 170,1205) the wall stood a metre clear of the grass behind it,
/// because the ground there is eased down after the wall's top is taken.
/// Turn this on again once the top is read from the finished ground.
const CUT_WALLS_ON: bool = false;

/// A wall along a cut: the way it faces, and its top along it (x, the
/// ground's height before the cut, z), a point to each station.
struct CutWall {
    way: usize,
    top: Vec<glam::Vec3>,
    /// The way out from the street at each point.
    out: Vec<Vec2>,
}

/// Plan 2's grading. Each junction's height is set first, as a plane
/// (`junction::Layout`); then each way's ground is smoothed along it with
/// its ends held to the junctions it meets, so the last way graded doesn't
/// overwrite a junction, and a stepped lane held to its steps; and last
/// each junction is laid on its plane. Where a way is cut more than
/// `CUT_WALL` into the ground at its edge, the ground just outside its edge
/// comes down to the street for a wall's footing and the ground behind is
/// left as it was: the walls are returned for the town to build.
fn grade_held(f: &mut Fields, plan: &town::Plan, lay: &town::junction::Layout, cause: u16, ends: Option<&mut Pins>) -> Vec<CutWall> {
    let mut profs = town::junction::graded(plan, lay, &|p| f.height(p.x, p.y));
    // A road in that joined a road already laid ends at that road's height
    // and grade, easing to its own over the next 20 m.
    // (Not a gate kept on a way: its street keeps the town's grade.)
    for m in plan.meets.iter().filter(|m| m.into == 0.0) {
        for pr in profs.iter_mut().flatten() {
            let n = pr.pts.len();
            if n < 2 {
                continue;
            }
            for last in [false, true] {
                let e = if last { n - 1 } else { 0 };
                if pr.pts[e].distance(m.at) > 0.5 {
                    continue;
                }
                let len = pr.s[n - 1];
                let s: Vec<f32> = (0..n).map(|k| if last { len - pr.s[k] } else { pr.s[k] }).collect();
                let next = (0..n).filter(|&k| s[k] >= 2.0).min_by(|&a, &b| s[a].total_cmp(&s[b])).unwrap_or(if last { 0 } else { n - 1 });
                let dir = (pr.pts[next] - pr.pts[e]).normalize_or_zero();
                route::hold_to_join(&mut pr.h, &s, m.at, dir, &|p| f.height(p.x, p.y), 20.0);
            }
        }
    }
    // On settled water each deck's ends are fixed points of its street's
    // grade (`deck_pins`), with a station at each.
    if let Some(ends) = ends {
        for (wi, pr) in profs.iter_mut().enumerate() {
            let Some(pr) = pr else { continue };
            let way = &plan.ways[wi];
            let crs = way_crossings(f, &way.pts, &way.wet, way.half, &plan.decks);
            let whole: Vec<&town::Crossing> = crs.iter().filter(|c| !c.open[0] && !c.open[1]).collect();
            pin_deck_ends(f, plan, &pr.pts, &pr.s, &mut pr.h, ends, way.half + way.walk + 0.5);
            if whole.is_empty() {
                continue;
            }
            for c in &whole {
                for s in [c.a, c.b] {
                    let k = pr.s.partition_point(|&v| v < s);
                    if k == 0 || k >= pr.s.len() || (pr.s[k] - s).abs() <= 0.05 || (s - pr.s[k - 1]).abs() <= 0.05 {
                        continue;
                    }
                    let t = (s - pr.s[k - 1]) / (pr.s[k] - pr.s[k - 1]);
                    let (p, h) = (pr.pts[k - 1].lerp(pr.pts[k], t), pr.h[k - 1] + (pr.h[k] - pr.h[k - 1]) * t);
                    pr.pts.insert(k, p);
                    pr.s.insert(k, s);
                    pr.h.insert(k, h);
                    pr.wet.insert(k, false);
                }
            }
            for k in 0..pr.s.len() {
                if whole.iter().any(|c| pr.s[k] > c.a + 0.05 && pr.s[k] < c.b - 0.05) {
                    pr.wet[k] = true;
                }
            }
            deck_pins(f, &pr.pts, &pr.s, &mut pr.h, &crs, ends, way.half + way.walk + 0.5);
        }
    }
    let orig = f.h.clone();
    let cell = |f: &Fields, p: Vec2| (p.x >= 0.0 && p.y >= 0.0 && p.x < f.size - 1.0 && p.y < f.size - 1.0).then(|| f.idx(p.x, p.y));
    // Every laid way's line and how far its pavement reaches, to keep a
    // wall off the streets it meets.
    let mut lines: Vec<(Vec2, Vec2, f32, usize)> = Vec::new();
    for (wi, pr) in profs.iter().enumerate() {
        let Some(pr) = pr else { continue };
        let d = &lay.ways[wi];
        for k in 1..pr.pts.len() {
            let w = d.width(pr.s[k]);
            lines.push((pr.pts[k - 1], pr.pts[k], w.half + w.walk + 0.5, wi));
        }
    }
    // Which stations of each way are walled on each side (left, right).
    let mut walled: Vec<Option<[Vec<bool>; 2]>> = Vec::with_capacity(profs.len());
    for (wi, pr) in profs.iter().enumerate() {
        let Some(pr) = pr else {
            walled.push(None);
            continue;
        };
        let d = &lay.ways[wi];
        let n = pr.pts.len();
        let mut w = [vec![false; n], vec![false; n]];
        for k in 0..n {
            if pr.wet[k] {
                continue;
            }
            let dir = (pr.pts[(k + 1).min(n - 1)] - pr.pts[k.saturating_sub(1)]).normalize_or_zero();
            let left = Vec2::new(-dir.y, dir.x);
            let wd = d.width(pr.s[k]);
            let core = wd.half + wd.walk + 0.5;
            for (side, sign) in [(0usize, 1.0f32), (1, -1.0)] {
                let e = pr.pts[k] + left * sign * (core + CUT_WALL_THICK * 0.5);
                let Some(i) = cell(f, e) else { continue };
                if f.open_water(i) || orig[i] < f.sea || f.occupied[i] || orig[i] - pr.h[k] <= CUT_WALL {
                    continue;
                }
                // Not on a junction's pad, across another street, or
                // against a building, whose own wall faces the cut.
                if lay.nodes.iter().any(|nd| nd.reach > 0.0 && nd.at.distance(e) < nd.reach + 2.0) {
                    continue;
                }
                if lines.iter().any(|&(a, b, c, o)| o != wi && town::graph::seg_foot(a, b, e).0 < c + CUT_WALL_THICK) {
                    continue;
                }
                if plan.buildings.iter().any(|b| b.poly.iter().any(|q| q.distance(e) < 40.0) && {
                    let (lo, hi) = b.poly.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(l, h), &q| (l.min(q), h.max(q)));
                    e.x > lo.x - 1.0 && e.y > lo.y - 1.0 && e.x < hi.x + 1.0 && e.y < hi.y + 1.0
                }) {
                    continue;
                }
                w[side][k] = true;
            }
        }
        // A wall shorter than three stations is a stub: none.
        for side in &mut w {
            let mut k = 0;
            while k < n {
                if !side[k] {
                    k += 1;
                    continue;
                }
                let a = k;
                while k < n && side[k] {
                    k += 1;
                }
                if k - a < 3 {
                    side[a..k].iter_mut().for_each(|v| *v = false);
                }
            }
        }
        walled.push(Some(w));
    }
    // The ground under each way and its pavements, and the land each side
    // eased down to it.
    for (wi, pr) in profs.iter().enumerate() {
        let Some(pr) = pr else { continue };
        let d = &lay.ways[wi];
        let wall = walled[wi].as_ref();
        let feather = 4.0;
        for k in 0..pr.pts.len().saturating_sub(1) {
            let (a, b) = (pr.pts[k], pr.pts[k + 1]);
            let (wa, wb) = (d.width(pr.s[k]), d.width(pr.s[k + 1]));
            let core = (wa.half + wa.walk).max(wb.half + wb.walk) + 0.5;
            let lo = a.min(b) - Vec2::splat(core + feather);
            let hi = a.max(b) + Vec2::splat(core + feather);
            for z in (lo.y.max(0.0) as usize)..(hi.y.min(f.size - 1.0) as usize) {
                for x in (lo.x.max(0.0) as usize)..(hi.x.min(f.size - 1.0) as usize) {
                    let i = z * f.n + x;
                    if f.open_water(i) || f.h[i] < f.sea {
                        continue;
                    }
                    let p = f.centre(i);
                    let (dist, _, t) = town::graph::seg_foot(a, b, p);
                    let y = pr.h[k] + (pr.h[k + 1] - pr.h[k]) * t;
                    if dist <= core {
                        f.h[i] = y.max(f.bank_floor(i));
                        f.occupied[i] = true;
                        f.cliff[i] = 0.0;
                        f.cause[i] = cause;
                    } else if dist <= core + feather && !f.occupied[i] {
                        let side = if (b - a).perp_dot(p - a) >= 0.0 { 0 } else { 1 };
                        let near = if t < 0.5 { k } else { k + 1 };
                        if wall.is_some_and(|w| w[side][near]) {
                            // The wall's footing at the street's level;
                            // behind it the ground as it was.
                            if dist <= core + CUT_WALL_THICK {
                                f.h[i] = y.max(f.bank_floor(i));
                                f.occupied[i] = true;
                                f.cliff[i] = 0.0;
                                f.cause[i] = cause;
                            }
                            continue;
                        }
                        let w = 1.0 - (dist - core) / feather;
                        f.h[i] = (f.h[i] + (y - f.h[i]) * w * 0.8).max(f.bank_floor(i));
                    }
                }
            }
        }
    }
    // Each junction flat on its plane out to its reach.
    for node in &lay.nodes {
        let Some(_) = node.plane else { continue };
        let (core, feather) = (node.reach, 3.0);
        crate::world::chronicle::geom::each_near(f, node.at, core + feather, |f: &mut Fields, i, d, p| {
            if f.open_water(i) || f.h[i] < f.sea {
                return;
            }
            let y = node.height(p).unwrap_or(f.h[i]);
            if d <= core {
                f.h[i] = y.max(f.bank_floor(i));
                f.occupied[i] = true;
                f.cliff[i] = 0.0;
                f.cause[i] = cause;
            } else if !f.occupied[i] {
                let w = 1.0 - (d - core) / feather;
                f.h[i] = (f.h[i] + (y - f.h[i]) * w * 0.8).max(f.bank_floor(i));
            }
        });
    }
    // The walls, a run of stations at a time, each standing up to the
    // ground as it was at its line.
    let mut out = Vec::new();
    for (wi, pr) in profs.iter().enumerate() {
        let (Some(pr), Some(w)) = (pr, &walled[wi]) else { continue };
        let d = &lay.ways[wi];
        let n = pr.pts.len();
        for (side, sign) in [(0usize, 1.0f32), (1, -1.0)] {
            let (mut run, mut outs): (Vec<glam::Vec3>, Vec<Vec2>) = (Vec::new(), Vec::new());
            for k in 0..=n {
                if k < n && w[side][k] {
                    let dir = (pr.pts[(k + 1).min(n - 1)] - pr.pts[k.saturating_sub(1)]).normalize_or_zero();
                    let wd = d.width(pr.s[k]);
                    let e = pr.pts[k] + Vec2::new(-dir.y, dir.x) * sign * (wd.half + wd.walk + 0.5 + CUT_WALL_THICK * 0.5);
                    let top = cell(f, e).map_or(pr.h[k], |i| orig[i]);
                    run.push(glam::Vec3::new(e.x, top, e.y));
                    outs.push(Vec2::new(-dir.y, dir.x) * sign);
                } else if !run.is_empty() {
                    out.push(CutWall { way: wi, top: std::mem::take(&mut run), out: std::mem::take(&mut outs) });
                }
            }
        }
    }
    out
}

/// One bridge to lay: its street's line (with the points `at_banks` put at
/// the crossing's ends), the crossing along it, how far a ramp may run back
/// along the street off each end, and the street's half width and surface.
struct Span {
    line: Vec<Vec2>,
    cr: town::Crossing,
    room: [f32; 2],
    half: f32,
    /// Its pavement each side, which a culvert carries too.
    walk: f32,
    mat: String,
}

/// `way` with a point at each end of every crossing (`town::crossings`),
/// and one in the water where none of its points is, the points inside a
/// crossing flagged wet and the rest dry; and the crossings, each with the
/// room for a ramp off each end.
fn at_banks(way: &Laid, f: &Fields, decks: &[(Vec2, Vec2)]) -> (Laid, Vec<(town::Crossing, [f32; 2])>) {
    let crs = way_crossings(f, &way.pts, &way.wet, way.half, decks);
    let n = way.pts.len();
    let mut cum = vec![0.0f32; n];
    for k in 1..n {
        cum[k] = cum[k - 1] + way.pts[k - 1].distance(way.pts[k]);
    }
    let len = cum[n.saturating_sub(1)];
    let nearest = |s: f32| (0..n).min_by(|&i, &j| (cum[i] - s).abs().total_cmp(&(cum[j] - s).abs())).unwrap_or(0);
    // Stations: distance along, and the point whose width it takes.
    let mut st: Vec<(f32, usize)> = (0..n).map(|k| (cum[k], k)).collect();
    for c in &crs {
        for s in [c.a, c.b] {
            if !st.iter().any(|x| (x.0 - s).abs() <= 0.05) {
                st.push((s, nearest(s)));
            }
        }
        if !st.iter().any(|x| x.0 > c.a + 0.05 && x.0 < c.b - 0.05) {
            let s = (c.wa + c.wb) * 0.5;
            st.push((s, nearest(s)));
        }
    }
    st.sort_by(|x, y| x.0.total_cmp(&y.0));
    let in_water = |s: f32| crs.iter().any(|c| (s > c.a + 0.05 && s < c.b - 0.05) || (c.open[0] && s <= 0.05) || (c.open[1] && s >= len - 0.05));
    let out = Laid {
        pts: st.iter().map(|&(s, k)| if (s - cum[k]).abs() <= 0.05 { way.pts[k] } else { town::lots::point_at(&way.pts, s).0 }).collect(),
        wet: st.iter().map(|&(s, _)| in_water(s)).collect(),
        widths: way.widths.as_ref().map(|_| st.iter().map(|&(_, k)| way.width(k)).collect()),
        mat: way.mat.clone(),
        cut: way.cut,
        half: way.half,
        walk: way.walk,
    };
    // A ramp stays 4 m short of the line's ends (a junction) and a metre
    // short of the next crossing's deck.
    let rooms = (0..crs.len())
        .map(|i| {
            let before = if i == 0 { crs[i].a - 4.0 } else { crs[i].a - crs[i - 1].b - 1.0 };
            let after = if i + 1 == crs.len() { len - 4.0 - crs[i].b } else { crs[i + 1].a - crs[i].b - 1.0 };
            [before.max(0.0), after.max(0.0)]
        })
        .collect::<Vec<_>>();
    (out, crs.into_iter().zip(rooms).collect())
}

/// How long a ramp is for each metre it climbs: 1 in 10 on average, so its
/// steepest (it eases in) is 1 in 8.
const RAMP: f32 = 10.0;

/// How far a culvert's top stands over the settled water under it, metres.
const CULVERT_TOP: f32 = 0.25;

/// How far a deck's underside stands over the settled water at its ends,
/// metres: a little over the audit's least (`crossing::CLEARANCE`).
const END_CLEAR: f32 = crate::world::crossing::CLEARANCE + 0.05;

/// The bridge deck already laid nearest `p` within its half width and 1.6
/// m, if any: how far, and its top there.
fn met_at(cf: &CityFile, p: Vec2) -> Option<(f32, f32)> {
    cf.decks
        .iter()
        .filter(|d| d.bridge)
        .flat_map(|d| d.pts.windows(2).map(move |w| (w[0], w[1], d.width * 0.5 + 1.6)))
        .filter_map(|(a, b, r)| {
            let (dist, _, t) = town::graph::seg_foot(Vec2::new(a[0], a[2]), Vec2::new(b[0], b[2]), p);
            (dist <= r).then(|| (dist, a[1] + (b[1] - a[1]) * t))
        })
        .min_by(|x, y| x.0.total_cmp(&y.0))
}

/// A deck across the water from bank to bank, on piers in the water. It
/// rises over the span by a twentieth of it (0.4 to 1.5 m) from each bank,
/// and clears the water by 1.5 m at mid-span (less over a stream a few
/// metres wide); where the banks are too low for that, an end is raised on
/// a filled ramp back along the street, no steeper than 1 in 8. Half a
/// bridge that ends mid river meets the deck it joins at that deck's
/// height, or else is the first half and sets it.
fn bridge(cf: &mut CityFile, f: &Fields, job: &Span, ends: &[(Vec2, f32)]) {
    let Span { line, cr, room, half, walk, mat } = job;
    let len: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
    let at = |s: f32| town::lots::point_at(line, s.clamp(0.0, len)).0;
    // On settled water each whole deck ends where its street's grade was
    // pinned (`deck_pins`). The sited deck can reach on over a steep bank
    // past where this line leaves the water, and plan 2's pieces find their
    // ends a little off, so each end goes to the nearest pin on the line
    // from 3 m on the water side to `BANK_REACH` + 4 m out.
    let mut cr = *cr;
    if !cr.open[0] && !cr.open[1] {
        let reach = town::cross::BANK_REACH + 4.0;
        let snap = |s: f32, out: f32| -> f32 {
            let mut best: Option<(f32, f32)> = None;
            for j in 0..=((reach + 3.0) / 0.25) as i32 {
                let t = s - out * 3.0 + out * j as f32 * 0.25;
                // Never further from the water than a sited deck reaches.
                if t < 0.0 || t > len || t < cr.wa - reach || t > cr.wb + reach {
                    continue;
                }
                let p = at(t);
                // Only this deck's own pins: on the line of its water
                // stretch, not another deck's met along a quay.
                let (wa, wb) = (at(cr.wa), at(cr.wb));
                let axis = (wb - wa).normalize_or_zero();
                let on_axis = |q: Vec2| (q - wa).perp_dot(axis).abs() < 2.0;
                if !on_axis(p) {
                    continue;
                }
                if let Some(d) = ends.iter().filter(|e| on_axis(e.0)).map(|e| e.0.distance(p)).filter(|&d| d < 1.5).min_by(|x, y| x.total_cmp(y)) {
                    let key = (t - s).abs() + d;
                    if best.is_none_or(|b| key < b.1) {
                        best = Some((t, key));
                    }
                }
            }
            best.map_or(s, |b| b.0)
        };
        let (a, b) = (snap(cr.a, -1.0), snap(cr.b, 1.0));
        if a < cr.wa && b > cr.wb {
            cr.a = a;
            cr.b = b;
        }
    }
    let cr = &cr;
    let wet = |p: Vec2| p.x < 0.0 || p.y < 0.0 || p.x >= f.size || p.y >= f.size || wet_cell(f, f.idx(p.x, p.y));
    let ground = |s: f32| {
        let p = at(s);
        f.height(p.x, p.y)
    };
    let span = (cr.b - cr.a).max(0.5);
    let water_len = cr.wb - cr.wa;
    // The water's level: rivers settle at most 2.4 m over their bed and
    // 0.35 m under the lower bank, and never below the sea.
    let k = (water_len / 0.5).ceil().max(1.0) as usize;
    let bed = (0..=k).map(|j| at(cr.wa + water_len * j as f32 / k as f32)).filter(|&p| wet(p)).map(|p| f.height(p.x, p.y)).fold(f32::MAX, f32::min);
    let banks: Vec<f32> = [(cr.open[0], cr.a), (cr.open[1], cr.b)].iter().filter(|(o, _)| !o).map(|&(_, s)| ground(s)).collect();
    let low_bank = banks.iter().copied().fold(f32::MAX, f32::min);
    let guess = if bed == f32::MAX { f.sea } else { (bed + 2.4).min(low_bank - 0.35).max(f.sea) };
    // On settled water (`Fields::settled`) its level is known: the highest
    // standing under the deck.
    let settled = f
        .settled
        .then(|| (0..=k).map(|j| at(cr.wa + water_len * j as f32 / k as f32)).filter_map(|p| f.standing_water(f.idx(p.x, p.y))).fold(f32::MIN, f32::max))
        .filter(|&l| l > f32::MIN);
    let water = settled.map_or(guess, |l| l.max(f.sea));
    let clear = if water_len >= 6.0 { 1.5 } else { 0.5 + water_len / 6.0 };
    // The deck's top at mid-span, over its slab.
    let need = water + clear + city::BRIDGE_SLAB;
    // Over a stream under 4 m wide the street runs on over a culvert,
    // flush with the banks and with no rail; a short deck barely rises.
    let culvert = water_len < town::CULVERT && !cr.open[0] && !cr.open[1];
    let rise = if culvert { 0.0 } else { rise_for(span) };
    let mut e = [ground(cr.a), ground(cr.b)];
    let mut raise = [0.0f32; 2];
    match (cr.open[0], cr.open[1]) {
        _ if culvert => {
            // On settled water a culvert's top stands over the water: an end
            // whose bank is lower is raised on a ramp.
            if settled.is_some() {
                for i in 0..2 {
                    raise[i] = (water + CULVERT_TOP - e[i]).max(0.0);
                }
            }
        }
        (false, false) => {
            // Too low for its clearance: the lower bank first, then both.
            let mut short = need - ((e[0] + e[1]) * 0.5 + rise);
            if short > 0.0 {
                let lo = if e[0] < e[1] { 0 } else { 1 };
                let x = (2.0 * short).min((e[0] - e[1]).abs());
                raise[lo] += x;
                short -= x * 0.5;
                if short > 0.0 {
                    raise[0] += short;
                    raise[1] += short;
                }
            }
        }
        (true, true) if settled.is_some() => {
            // On settled water, a deck with water under both ends (a street
            // out on the river between two of its junctions) stands at its
            // clearance, or meets the decks already there; not, as half a
            // bridge does, on the ground under its other end, the bed.
            for (i, s) in [(0, 0.0), (1, len)] {
                e[i] = met_at(cf, at(s)).map_or(need, |(_, y)| y);
            }
        }
        (o0, _) => {
            // Half a bridge: the open end meets the deck already there.
            let (m, bank) = if o0 { (0, 1) } else { (1, 0) };
            let met = met_at(cf, at(if o0 { 0.0 } else { len }));
            e[m] = met.map_or(need.max(e[bank] + rise), |(_, y)| y);
            // From the bank it climbs no steeper than 1 in 6.
            raise[bank] = (e[m] - e[bank] - span / 6.0).max(0.0);
        }
    }
    // On settled water each bank end, not only mid-span, stands high enough
    // for the deck's underside to clear the water at its edge: the deck
    // leaves the bank level, so a low bank would put it in the water there.
    if settled.is_some() && !culvert {
        for i in 0..2 {
            if !cr.open[i] {
                raise[i] = raise[i].max(water + END_CLEAR + city::BRIDGE_SLAB - e[i]);
            }
        }
    }
    // A ramp no longer than the street has room for, and no higher than
    // 2 m: past that the deck clears the water by less.
    let mut ramp = [0.0f32; 2];
    for i in 0..2 {
        if cr.open[i] {
            continue;
        }
        raise[i] = raise[i].min(2.0).min(room[i] / RAMP);
        if raise[i] > 0.05 {
            let foot = if i == 0 { cr.a - raise[i] * RAMP } else { cr.b + raise[i] * RAMP };
            let climb = (e[i] + raise[i] - ground(foot)).max(raise[i]);
            ramp[i] = (climb * RAMP).min(room[i]);
            e[i] += raise[i];
        }
    }
    // On settled water a whole bridge's ends were fixed in its street's
    // grade (`deck_pins`): the deck takes those heights, and the street,
    // already cut and filled to them, is its ramp.
    // Plan 2 lays a street in pieces cut back at its junctions, so an end
    // found on the piece can stand a little off the one found on the whole
    // street.
    let pinned = |s: f32| {
        let p = at(s);
        ends.iter().filter(|(q, _)| q.distance(p) < 2.5).min_by(|x, y| x.0.distance(p).total_cmp(&y.0.distance(p))).map(|e| e.1)
    };
    if !cr.open[0] && !cr.open[1] {
        if let (Some(ea), Some(eb)) = (pinned(cr.a), pinned(cr.b)) {
            e = [ea, eb];
            ramp = [0.0; 2];
        }
    }
    let (s0, s1) = (cr.a - ramp[0], cr.b + ramp[1]);
    let (f0, f1) = (ground(s0), ground(s1));
    let smooth = |u: f32| crate::world::noise::smoothstep(0.0, 1.0, u);
    let ease = |u: f32| 0.5 * u + 0.5 * smooth(u);
    let y = |s: f32| -> f32 {
        if s < cr.a && ramp[0] > 0.0 {
            return f0 + (e[0] - f0) * ease((s - s0) / ramp[0]);
        }
        if s > cr.b && ramp[1] > 0.0 {
            return f1 + (e[1] - f1) * ease((s1 - s) / ramp[1]);
        }
        let u = ((s - cr.a) / span).clamp(0.0, 1.0);
        match (cr.open[0], cr.open[1]) {
            (false, false) => span_y(u, e, rise),
            (true, _) => e[1] + (e[0] - e[1]) * (std::f32::consts::FRAC_PI_2 * (1.0 - u)).sin(),
            (false, true) => e[0] + (e[1] - e[0]) * (std::f32::consts::FRAC_PI_2 * u).sin(),
        }
    };
    let n = (s1 - s0).ceil().max(1.0) as usize;
    let ss: Vec<f32> = (0..=n).map(|j| s0 + (s1 - s0) * j as f32 / n as f32).collect();
    let pts: Vec<[f32; 3]> = ss
        .iter()
        .map(|&s| {
            let p = at(s);
            [p.x, y(s), p.y]
        })
        .collect();
    // On dry ground (the abutments and ramps) the deck stands on fill.
    let mut fill: Vec<bool> = ss.windows(2).map(|w| !wet(at((w[0] + w[1]) * 0.5))).collect();
    // On settled water a deck is as wide as its street with the pavements.
    let width = if culvert || !ends.is_empty() { (half + walk) * 2.0 } else { half * 2.0 + 1.0 };
    // On settled water a whole deck's end reaches on, level, until no water
    // lies across its full width within a metre past it (up to 2 m), so
    // water coming up beside a corner leaves no hole between the deck's end
    // and the bank: the paving is the street's, so the joint doesn't show.
    let mut pts = pts;
    if f.settled && !cr.open[0] && !cr.open[1] && line.len() == 2 {
        let hw = width * 0.5 + 0.6;
        let u = (line[1] - line[0]).normalize_or_zero();
        let side = Vec2::new(-u.y, u.x);
        let wet_past = |e: Vec2, out: Vec2| (0..=4).any(|k| (-4..=4).any(|c| wet(e + out * k as f32 * 0.25 + side * hw * c as f32 / 4.0)));
        for (end, out) in [(0usize, -u), (1, u)] {
            let e = line[end];
            let mut ext = 0.0f32;
            while ext < 2.0 && wet_past(e + out * ext, out) {
                ext += 0.25;
            }
            if ext > 0.0 {
                let q = e + out * ext;
                let y0 = if end == 0 { pts[0][1] } else { pts[pts.len() - 1][1] };
                if end == 0 {
                    pts.insert(0, [q.x, y0, q.y]);
                    fill.insert(0, true);
                } else {
                    pts.push([q.x, y0, q.y]);
                    fill.push(true);
                }
            }
        }
    }
    // On settled water the street's paving runs the whole deck, between
    // the parapets, and changes to the next street's on its square ends.
    let paved = f.settled;
    cf.decks.push(DeckDef { pts, width, bridge: true, ends: [!cr.open[0], !cr.open[1]], fill, top: Some(mat.clone()), culvert, paved });
    // Piers stand in the water at even spans of no more than 12 m; a
    // stretch of water under 8 m needs none.
    for s in pier_stations(cr.wa, cr.wb) {
        let p = at(s);
        if wet(p) {
            cf.piers.push([p.x, p.y, 1.1, y(s) - 0.5]);
        }
    }
}

/// How far a deck of `span` m rises over the line between its ends: a
/// twentieth of the span, held to 0.4..1.5 m once the span passes 8 m.
fn rise_for(span: f32) -> f32 {
    if span < 8.0 {
        span / 20.0
    } else {
        (span / 20.0).clamp(0.4, 1.5)
    }
}

/// A bridge deck's height `u` of the way across (0..1), from end heights
/// `e`: eased from one to the other, plus `rise` at mid-span and level at
/// both ends.
fn span_y(u: f32, e: [f32; 2], rise: f32) -> f32 {
    let smooth = crate::world::noise::smoothstep(0.0, 1.0, u);
    e[0] + (e[1] - e[0]) * smooth + rise * 16.0 * u * u * (1.0 - u) * (1.0 - u)
}

/// Where piers stand along water from `wa` to `wb` m: evenly, so no span is
/// over 12 m; water under 8 m needs none.
fn pier_stations(wa: f32, wb: f32) -> Vec<f32> {
    let w = wb - wa;
    if w < 8.0 {
        return Vec::new();
    }
    let spans = (w / 12.0).ceil() as usize;
    (1..spans).map(|j| wa + w * j as f32 / spans as f32).collect()
}

#[cfg(test)]
mod bridge_tests {
    use super::*;

    /// Level at both ends, highest at mid-span by exactly the rise, and the
    /// rise is a twentieth of the span within 0.4..1.5 m.
    #[test]
    fn deck_rises_over_the_span() {
        let e = [10.0, 10.0];
        assert!((span_y(0.0, e, 1.0) - 10.0).abs() < 1e-5 && (span_y(1.0, e, 1.0) - 10.0).abs() < 1e-5);
        assert!((span_y(0.5, e, 1.0) - 11.0).abs() < 1e-5);
        let d = 1e-3;
        assert!((span_y(d, e, 1.0) - span_y(0.0, e, 1.0)).abs() / d < 0.05, "the deck leaves the bank level");
        assert!((rise_for(20.0) - 1.0).abs() < 1e-5);
        assert_eq!(rise_for(60.0), 1.5);
        assert_eq!(rise_for(9.0), 0.45);
        assert_eq!(rise_for(10.0), 0.5);
        assert!(rise_for(4.0) < 0.4);
        // Unequal banks: it climbs steadily from the lower to the higher.
        let e = [10.0, 11.0];
        assert!(span_y(0.5, e, 0.5) > 10.5 + 0.49);
        assert!(span_y(1.0, e, 0.5) == 11.0);
    }

    /// Piers stand only over the water, evenly, with no span over 12 m;
    /// water under 8 m has none.
    #[test]
    fn piers_spaced_evenly() {
        assert!(pier_stations(10.0, 17.5).is_empty());
        assert!(pier_stations(10.0, 21.0).is_empty());
        let p = pier_stations(10.0, 40.0);
        assert_eq!(p.len(), 2);
        let mut at = vec![10.0];
        at.extend(&p);
        at.push(40.0);
        let gaps: Vec<f32> = at.windows(2).map(|w| w[1] - w[0]).collect();
        assert!(gaps.iter().all(|&g| g <= 12.0 && (g - gaps[0]).abs() < 1e-4), "{gaps:?}");
        assert!(p.iter().all(|&s| s > 10.0 && s < 40.0));
    }
}


/// Whether footprint `poly` reaches onto the ground beside a sited deck's
/// last 3.5 m that the town holds no higher than the deck (the same box
/// as the hold before the decks are drawn).
fn by_deck_end(plan: &town::Plan, poly: &[Vec2]) -> bool {
    let n = poly.len();
    let mut pts: Vec<Vec2> = Vec::new();
    for k in 0..n {
        let (p, q) = (poly[k], poly[(k + 1) % n]);
        let m = (p.distance(q).ceil() as usize).max(1);
        pts.extend((0..m).map(|j| p.lerp(q, j as f32 / m as f32)));
    }
    plan.decks.iter().enumerate().any(|(i, &(a, b))| {
        let Some(way) = plan.deck_way.get(i).and_then(|&wi| plan.ways.get(wi)) else { return false };
        let len = a.distance(b).max(0.1);
        let u = (b - a) / len;
        let side = Vec2::new(-u.y, u.x);
        let r = way.half + way.walk + 2.5;
        let held = |p: Vec2| {
            let d = p - a;
            let t = d.dot(u);
            d.dot(side).abs() <= r && t >= -0.5 && t <= len + 0.5 && (t <= 3.5 || t >= len - 3.5)
        };
        pts.iter().any(|&p| held(p))
    })
}

/// Seat footprint `poly` beside settled water: false if water stands on
/// any of the ground under it, else the ground under it is raised to 0.3 m
/// over the highest water standing within 3 m of it, where it is lower, so
/// the floor (`city::build`) never stands at or under the water's level.
fn seat_plot(f: &mut Fields, poly: &[Vec2]) -> bool {
    let (lo, hi) = poly.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(l, h), p| (l.min(*p), h.max(*p)));
    let (lo, hi) = ((lo - Vec2::splat(3.0)).max(Vec2::ZERO), (hi + Vec2::splat(3.0)).min(Vec2::splat(f.size - 1.0)));
    let mut level = f32::MIN;
    let mut under = Vec::new();
    for z in lo.y as usize..=hi.y as usize {
        for x in lo.x as usize..=hi.x as usize {
            let i = z * f.n + x;
            let water = f.standing_water(i);
            let inside = town::extent::in_poly(poly, f.centre(i));
            if inside && water.is_some() {
                return false;
            }
            if let Some(l) = water {
                level = level.max(l);
            }
            if inside {
                under.push(i);
            }
        }
    }
    if level > f32::MIN {
        for i in under {
            f.h[i] = f.h[i].max(level + 0.3);
        }
    }
    true
}
