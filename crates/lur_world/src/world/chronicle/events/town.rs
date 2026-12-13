use crate::util::FxHashMap as HashMap;
use crate::world::chronicle::{EventCtx, Process};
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
    /// Which generator: 1 the present one, 2 the towns plan's (which does
    /// nothing yet). `VG_TOWN_PLAN` overrides it for every town.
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
        };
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
            jetties: self.jetties,
            streets: self.streets.iter().map(|s| Ok((cx.points(&s.line)?, s.width * 0.5))).collect::<Result<_, String>>()?,
            plan: plan_no,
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
        // land each side eased down to meet it.
        let cut_walls = match &laid.junctions {
            Some(lay) => grade_held(&mut cx.f, laid, lay, cause),
            None => {
                for way in laid.ways.iter().filter(|w| w.drawn) {
                    grade(&mut cx.f, way, cause);
                }
                Vec::new()
            }
        };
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
        for (k, b) in plan.buildings.iter().enumerate().filter(|_| footprints) {
            let h = b.seed;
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
            let wall = if matches!(b.kind, Kind::Church | Kind::Tower) { tk.church.clone().unwrap_or_else(|| pick(walls, hash32(h ^ 1))) } else { pick(walls, hash32(h ^ 1)) };
            let roof_mat = if b.roof == Roof::Flat { tk.flat_roof.clone().unwrap_or_else(|| pick(roofs, hash32(b.tone ^ 2))) } else { pick(roofs, hash32(b.tone ^ 2)) };
            cf.buildings.push(BuildingDef {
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
            });
        }
        let mut bridges = 0;
        // What is laid of each way: on plan 1 the way as it is; on plan 2
        // its pieces (`town::junction`), cut back at junctions, tapered,
        // and broken where the surface changes.
        let mut lines: Vec<Laid> = Vec::new();
        for (wi, way) in laid.ways.iter().enumerate().filter(|(_, w)| w.drawn) {
            match &laid.junctions {
                Some(lay) => {
                    for pc in lay.pieces(wi, way) {
                        lines.push(Laid { mat: street_mat(tk, &laid.ways[pc.surface]), widths: Some(pc.widths), pts: pc.pts, wet: pc.wet, cut: pc.cut, half: way.half, walk: way.walk });
                    }
                }
                None => lines.push(Laid { pts: way.pts.clone(), wet: way.wet.clone(), widths: None, mat: street_mat(tk, way), cut: [false; 2], half: way.half, walk: way.walk }),
            }
        }
        // Each bridge waits until every line is seen, so half a bridge can
        // meet the deck of the street it joins mid river.
        let mut jobs: Vec<Span> = Vec::new();
        for way in &lines {
            // A point at each end of every crossing, on the bank past the
            // water's edge, and the points between flagged wet.
            let (way, crossings) = at_banks(way, &cx.f);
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
                        let e = edge_point(paved, a, p);
                        run.push([e.x, e.y]);
                        runw.push(way.width(k));
                    }
                    if run.len() >= 2 {
                        let s = street(&mut run, &mut runw, [(from0 && way.cut[0]) || after_deck, false]);
                        cf.streets.push(s);
                    }
                    run.clear();
                    runw.clear();
                    from0 = false;
                    after_deck = false;
                    continue;
                }
                if way.wet[k] {
                    if wet_run.is_empty() && k > 0 {
                        wet_run.push(way.pts[k - 1]);
                    }
                    wet_run.push(p);
                    if run.len() >= 2 {
                        let s = street(&mut run, &mut runw, [(from0 && way.cut[0]) || after_deck, true]);
                        cf.streets.push(s);
                    }
                    run.clear();
                    runw.clear();
                    from0 = false;
                    after_deck = false;
                } else {
                    if !wet_run.is_empty() {
                        if let Some((cr, room)) = crossings.next() {
                            jobs.push(Span { line: way.pts.clone(), cr, room, half: way.width(k).half, walk: way.width(k).walk, mat: mat.clone() });
                        }
                        wet_run.clear();
                        after_deck = true;
                    }
                    if run.is_empty() && k > 0 && paved.iter().any(|sq| sq.contains(way.pts[k - 1], -1.0)) {
                        let e = edge_point(paved, p, way.pts[k - 1]);
                        run.push([e.x, e.y]);
                        runw.push(way.width(k));
                    }
                    run.push([p.x, p.y]);
                    runw.push(way.width(k));
                }
            }
            if run.len() >= 2 {
                let s = street(&mut run, &mut runw, [(from0 && way.cut[0]) || after_deck, way.cut[1]]);
                cf.streets.push(s);
            }
            // A street that ends out on the water (it met another there, mid
            // river) still carries its half of the bridge.
            if wet_run.len() >= 2 {
                if let Some((cr, room)) = crossings.next() {
                    jobs.push(Span { line: way.pts.clone(), cr, room, half: way.width(n - 1).half, walk: way.width(n - 1).walk, mat: mat.clone() });
                }
            }
        }
        // Whole bridges first, then the halves, which meet them.
        jobs.sort_by_key(|j| j.cr.open.iter().any(|&o| o));
        for job in &jobs {
            let (d0, p0) = (cf.decks.len(), cf.piers.len());
            bridge(&mut cf, &cx.f, job);
            crate::world::crossing::town_decks(cx, &self.name, &cf.decks[d0..], &cf.piers[p0..], &job.line);
            bridges += 1;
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
        let (built, msg) = city::build(&mut cx.f, &cf, kit, cause, seed, |name| {
            lib.material(name).unwrap_or_else(|| {
                missing.insert(name.to_string());
                crate::world::material::STONE
            })
        });
        for m in missing {
            cx.warnings.push(format!("town {}: unknown material {m}", self.name));
        }
        cx.state.get::<city::City>().absorb(built);
        let footprints: Vec<Vec<Vec2>> = cf.buildings.iter().map(|b| b.poly.iter().map(|p| Vec2::new(p[0], p[1])).collect()).collect();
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
        // laid later.
        for w in plan.ways.iter().filter(|w| w.rank == rank::COUNTRY) {
            cx.state.get::<route::RoadLines>().0.push((w.pts.clone(), w.half));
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
/// crosses the square's edge, carried a metre on in.
fn edge_point(sqs: &[town::Square], out: Vec2, inn: Vec2) -> Vec2 {
    let (mut a, mut b) = (0.0f32, 1.0f32);
    for _ in 0..20 {
        let m = (a + b) * 0.5;
        if sqs.iter().any(|sq| sq.contains(out.lerp(inn, m), 0.0)) {
            b = m;
        } else {
            a = m;
        }
    }
    let e = out.lerp(inn, b);
    e + (inn - out).normalize_or_zero() * 1.0
}

/// Smooth the ground along a street and ease the land each side to it.
fn grade(f: &mut Fields, way: &town::Way, cause: u16) {
    let n = way.pts.len();
    if n < 2 {
        return;
    }
    let raw: Vec<f32> = way.pts.iter().map(|p| f.height(p.x, p.y)).collect();
    // A moving average over about 20 m.
    let mut prof = raw.clone();
    for k in 0..n {
        let (mut s, mut w) = (0.0, 0.0);
        let mut acc = 0.0;
        let mut j = k;
        while j > 0 && acc < 10.0 {
            acc += way.pts[j].distance(way.pts[j - 1]);
            j -= 1;
        }
        let from = j;
        acc = 0.0;
        j = k;
        while j + 1 < n && acc < 10.0 {
            acc += way.pts[j].distance(way.pts[j + 1]);
            j += 1;
        }
        for (q, &h) in raw.iter().enumerate().take(j + 1).skip(from) {
            if !way.wet[q] {
                s += h;
                w += 1.0;
            }
        }
        if w > 0.0 {
            prof[k] = s / w;
        }
    }
    let core = way.half + way.walk + 0.5;
    let feather = 4.0;
    for (k, s) in way.pts.windows(2).enumerate() {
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
fn grade_held(f: &mut Fields, plan: &town::Plan, lay: &town::junction::Layout, cause: u16) -> Vec<CutWall> {
    let profs = town::junction::graded(plan, lay, &|p| f.height(p.x, p.y));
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
fn at_banks(way: &Laid, f: &Fields) -> (Laid, Vec<(town::Crossing, [f32; 2])>) {
    let wet = |p: Vec2| p.x < 0.0 || p.y < 0.0 || p.x >= f.size || p.y >= f.size || wet_cell(f, f.idx(p.x, p.y));
    let crs = town::crossings(&way.pts, &way.wet, way.half, &wet);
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
fn bridge(cf: &mut CityFile, f: &Fields, job: &Span) {
    let Span { line, cr, room, half, walk, mat } = job;
    let len: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
    let at = |s: f32| town::lots::point_at(line, s.clamp(0.0, len)).0;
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
    let fill = ss.windows(2).map(|w| !wet(at((w[0] + w[1]) * 0.5))).collect();
    let width = if culvert { (half + walk) * 2.0 } else { half * 2.0 + 1.0 };
    cf.decks.push(DeckDef { pts, width, bridge: true, ends: [!cr.open[0], !cr.open[1]], fill, top: Some(mat.clone()), culvert });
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
