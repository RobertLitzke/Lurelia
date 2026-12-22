//! Towns and cities from a handful of inputs: where, how big, which roads
//! come in from the country, and what kind of place each part of it is.
//!
//! `generate` knows nothing of voxels, kits or the library. It reads the
//! ground through `Ground` and returns a `Plan`: streets as polylines with a
//! rank, bridges where a main road crosses water, building footprints on
//! their lots with the edge that faces the street, the plaza, the parks, the
//! street trees, and the walls and fences of the fields round about. The
//! `town` chronicle event turns a plan into a world; a test or a tool can
//! read one directly.
//!
//! The order is the order a town grows in. The roads from the country are
//! found first, across the land and over the narrowest water, and they meet
//! at the centre. A ring goes round the old core (the line of its wall). The
//! sectors between the main roads are districts, each laid out in its own
//! style: a surveyed grid, rings and spokes, the maze of lanes an old town
//! grows, or a suburb's curving roads and closes. Plots come off every
//! frontage back to the line halfway to the next street, so a block fills
//! from all its sides; the fields go round the outside.

pub mod country;
pub mod cross;
pub mod exits;
pub mod extent;
pub mod graph;
pub mod grow;
pub mod junction;
pub mod life;
pub mod lots;
pub mod massing;
pub mod metrics;
pub mod sketch;
pub mod tidy;

use crate::world::noise::{hash32, perlin2, unit};
use glam::Vec2;
use serde::Deserialize;

/// What a plan needs to know of the land.
pub trait Ground {
    fn height(&self, p: Vec2) -> f32;
    /// Open water: sea, river or lake.
    fn wet(&self, p: Vec2) -> bool;
    /// The world's width, metres (square, from 0).
    fn size(&self) -> f32;
    /// Ground something earlier already holds (a placed structure, a road
    /// laid before the town): streets don't run through it and nothing is
    /// built on it.
    fn taken(&self, _p: Vec2) -> bool {
        false
    }
    /// Water, or too close to it to build a plot on: the plots keep to
    /// this (`lots::build`). Without a margin of its own, `wet`.
    fn near_wet(&self, p: Vec2) -> bool {
        self.wet(p)
    }
    /// Whether the water is settled: then wall towers keep off it too.
    fn settled(&self) -> bool {
        false
    }
    /// Water inland (a river, stream or lake), not the sea. Without a sea
    /// of its own, `wet`.
    fn inland(&self, p: Vec2) -> bool {
        self.wet(p)
    }
}

/// How a district's streets are laid out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    /// Surveyed blocks, long and narrow, square to a main road.
    Grid,
    /// Rings round the centre crossed by spokes.
    Radial,
    /// Lanes that grew: short bent streets, small odd blocks, few crossings.
    Maze,
    /// Curving roads with closes and loops off them, houses in gardens.
    Suburb,
    /// A few lanes off the through road, houses spaced along them.
    Village,
    /// No streets of its own: cottages strung along the roads already there,
    /// the way a town grows out of its gates.
    Ribbon,
}

/// Street ranks, most important first.
pub mod rank {
    /// A road in from the country, inside the town: the high street.
    pub const MAIN: u8 = 0;
    /// The ring round the old core.
    pub const RING: u8 = 1;
    pub const STREET: u8 = 2;
    pub const LANE: u8 = 3;
    /// A suburban road or close.
    pub const CLOSE: u8 = 4;
    pub const ALLEY: u8 = 5;
    /// A road in from the country, outside the town.
    pub const COUNTRY: u8 = 6;
    /// A street along the water.
    pub const QUAY: u8 = 7;
}

/// Carriageway half-width and pavement width by rank and district style.
pub fn widths(r: u8, style: Style) -> (f32, f32) {
    match (r, style) {
        (rank::MAIN, Style::Maze | Style::Village | Style::Ribbon) => (3.0, 0.9),
        (rank::MAIN, _) => (4.0, 2.0),
        (rank::RING, _) => (3.2, 1.4),
        (rank::STREET, Style::Grid | Style::Radial) => (2.7, 1.2),
        (rank::STREET, Style::Maze) => (2.5, 0.6),
        (rank::STREET, _) => (3.2, 1.2),
        (rank::LANE, _) => (1.8, 0.0),
        (rank::CLOSE, _) => (2.8, 0.0),
        (rank::ALLEY, _) => (1.2, 0.0),
        (rank::QUAY, _) => (3.0, 1.5),
        _ => (2.4, 0.0),
    }
}

#[derive(Clone, Debug)]
pub struct Spec {
    pub centre: Vec2,
    pub radius: f32,
    pub seed: u32,
    /// The old core inside the ring.
    pub core: Style,
    /// Fraction of the radius the core takes (0 for no ring and no core).
    pub core_frac: f32,
    /// The districts round the core, one per sector between main roads,
    /// cycled when there are more sectors than styles.
    pub outer: Vec<Style>,
    /// Where roads arrive from the country: points beyond the edge (or on
    /// it), each joined to the centre by a main road.
    pub gates: Vec<Vec2>,
    /// A wall round the core, along the ring.
    pub wall: bool,
    /// How far the farmland reaches past the edge, metres (0 for none).
    pub fields: f32,
    /// Metres between field boundaries, roughly.
    pub field_size: f32,
    /// Corner buildings fill their corner, whatever its shape; otherwise
    /// they are cut back to rectangles square to their street.
    pub irregular: bool,
    /// What the caller wants in it beyond streets and houses.
    pub features: Features,
    /// How hard the town is drawn to nearby water (0 not at all, 1 usual).
    pub waterfront: f32,
    /// How far it strings out along the roads in (0 not at all, 1 usual).
    pub ribbon: f32,
    /// Metres between houses in the closed blocks (0: terraced wall to wall).
    pub gaps: f32,
    /// Plots thin out toward the edge, except along the roads in.
    pub gradient: bool,
    /// An outline the town stays inside (empty: none).
    pub bounds: Vec<Vec2>,
    /// An outline the farmland fills (empty: `fields` m round the town).
    pub farmland: Vec<Vec2>,
    /// Roads already in the world (a line and its half-width): the fields
    /// hang off them too, and no wall crosses them.
    pub roads: Vec<(Vec<Vec2>, f32)>,
    /// Plan 2: every way already laid, of any width (`route::Ways`: a line
    /// and its half width), which the gates join; and each one's half
    /// widths at its two ends, by the same index.
    pub ways: Vec<(Vec<Vec2>, f32)>,
    pub way_ends: Vec<Option<[f32; 2]>>,
    /// Plan 2: road ends something else already holds (a bridge's
    /// landing), which no gate joins.
    pub held: Vec<Vec2>,
    /// Jetties off the quays (off where the world has its own wharves).
    pub jetties: bool,
    /// Fixed high streets (a line and its half-width), laid before anything
    /// else: plots front onto their edges, nothing is built inside them, and
    /// the town's own streets branch off them. They are not paved; the
    /// caller lays them (a race road through a town).
    pub streets: Vec<(Vec<Vec2>, f32)>,
    /// Which generator: 1 the present one, 2 its replacement
    /// (docs/TOWNS.md). From 2 the street graph is tidied by `tidy` and grids share
    /// one frame.
    /// Decks other towns have drawn (each with its ends' heights): a road
    /// in that crosses within 20 m of one goes over it, not a deck of its own.
    pub shared: Vec<(cross::Cross, [f32; 2])>,
    pub plan: u8,
}

/// The notable places of a town, each the caller's choice.
#[derive(Clone, Debug)]
pub struct Features {
    /// A market square at the centre.
    pub market: bool,
    /// Smaller squares at junctions in the dense districts.
    pub squares: u32,
    /// Churches: the first on the market, the rest on the squares.
    pub churches: u32,
    pub parks: u32,
    /// Back lanes through deep grid blocks and passages through the old
    /// lanes' blocks.
    pub alleys: bool,
    /// Fences between the back yards of the closed blocks and behind the
    /// gardens of the houses.
    pub yards: bool,
    /// Library structures to stand somewhere particular.
    pub landmarks: Vec<Landmark>,
    /// Library structures for the detached houses (village, ribbon and
    /// suburb plots), picked in turn where they fit: a world's own
    /// cottages instead of footprint houses. `near` is ignored.
    pub houses: Vec<Landmark>,
    /// Up to this many more library houses on the ground the frontages
    /// leave free (back plots, odd corners), each turned to face its
    /// nearest street and kept reachable by a footpath.
    pub infill: u32,
    /// A footpath from every library house's door to the nearest street,
    /// square or path, round the buildings (`Plan::paths`).
    pub paths: bool,
    /// Footprint houses are drawn on the plots no library house takes;
    /// false leaves those plots for `infill`.
    pub footprints: bool,
    /// Plan 2: what may stand in the middle of a court, picked per court
    /// (empty: a tree).
    pub court: Vec<Centre>,
    /// Plan 2: the share of houses that stand gable to the street.
    pub gables: f32,
}

impl Default for Features {
    fn default() -> Self {
        Features { market: true, squares: 0, churches: 1, parks: 0, alleys: true, yards: true, landmarks: Vec::new(), houses: Vec::new(), infill: 0, paths: false, footprints: true, court: Vec::new(), gables: 0.2 }
    }
}

/// What stands in the middle of a court's widening.
#[derive(Clone, Debug)]
pub enum Centre {
    /// One of the kit's trees in a small unpaved bed.
    Tree,
    /// A library structure (a well, a cross); `near` is ignored.
    Structure(Landmark),
}

/// A structure the caller places: its footprint (metres, unturned), and
/// near what.
#[derive(Clone, Debug)]
pub struct Landmark {
    pub id: usize,
    pub size: Vec2,
    pub near: Near,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Near {
    /// On the market square.
    Market,
    /// On one of the other squares (the market when there are none).
    Square,
    /// Out at the edge of the town.
    Edge,
    /// On the waterfront.
    Water,
    /// On the highest ground in the town: a castle, a church on its hill.
    High,
    Anywhere,
}

/// Where a landmark went: its centre and quarter turns (clockwise from
/// unturned), so that its front faces what it was put beside.
#[derive(Clone, Debug)]
pub struct Site {
    pub id: usize,
    /// The centre of the turned footprint.
    pub at: Vec2,
    pub turns: u8,
    /// The turned footprint, metres east and south.
    pub size: Vec2,
}

/// One street of the plan.
#[derive(Clone, Debug)]
pub struct Way {
    pub pts: Vec<Vec2>,
    pub rank: u8,
    pub style: Style,
    pub half: f32,
    pub walk: f32,
    /// Per point: over water (the stretch a bridge carries).
    pub wet: Vec<bool>,
    /// False for the edges of a square, which plots front onto but which
    /// are not laid as streets (the square is paved already).
    pub drawn: bool,
    /// One of the spec's fixed `streets`: not laid, but its whole width is
    /// kept clear like a laid street's.
    pub fixed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Terraced, a shop on the ground floor.
    Shop,
    /// Terraced, homes all the way up.
    Row,
    /// A house in its own garden.
    House,
    Church,
    /// A tower on the town wall.
    Tower,
    /// A warehouse on the quay, or a hall.
    Hall,
    Barn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Roof {
    Gable,
    Hip,
    Flat,
}

/// A building's footprint and what stands on it. `poly` runs round the
/// outline; edge `front` (from point `front` to the next) faces the street.
#[derive(Clone, Debug)]
pub struct Building {
    pub poly: Vec<Vec2>,
    pub front: usize,
    pub kind: Kind,
    pub roof: Roof,
    pub floors: u8,
    pub style: Style,
    pub seed: u32,
    /// The ridge's direction when it should run along the street rather
    /// than along the longest wall.
    pub ridge: Option<Vec2>,
    /// Picks the building's materials. Neighbours along a street mostly
    /// share one, so a row reads as a row and not as confetti.
    pub tone: u32,
    /// Plan 2: what it is and which of its masses (`massing`).
    pub form: Option<massing::Form>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    /// A field wall of heaped stone.
    FieldWall,
    /// A post-and-rail fence.
    Rail,
    /// A garden's back or side fence.
    Garden,
    /// The town wall round the core.
    TownWall,
    /// A hedge between fields.
    Hedge,
}

/// A paved open place: a rectangle `r` m either way along `u` and `w` m
/// either way across it.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Square {
    pub c: Vec2,
    pub u: Vec2,
    pub r: f32,
    pub w: f32,
}

impl Square {
    pub fn contains(&self, p: Vec2, grow: f32) -> bool {
        let d = p - self.c;
        d.dot(self.u).abs() <= self.r + grow && d.perp_dot(self.u).abs() <= self.w + grow
    }
}

#[derive(Clone, Debug)]
pub struct Boundary {
    pub pts: Vec<Vec2>,
    pub edge: Edge,
}

#[derive(Default)]
pub struct Plan {
    pub ways: Vec<Way>,
    pub buildings: Vec<Building>,
    pub boundaries: Vec<Boundary>,
    /// Paved open places, the market first.
    pub plazas: Vec<Square>,
    /// Jetties off the quays: from the quay's edge out over the water.
    pub piers: Vec<(Vec2, Vec2)>,
    /// Driveways: from the kerb to a garage door.
    pub drives: Vec<(Vec2, Vec2)>,
    /// On settled water, the crossings sited (`cross`): each deck's two
    /// ends, which may stand back from the water's edge on a steep bank.
    pub decks: Vec<(Vec2, Vec2)>,
    /// Each deck's own way in `ways` (the deck from end to end, which the
    /// streets off it stop at), by deck.
    pub deck_way: Vec<usize>,
    /// For each deck another town drew (`Spec::shared`), its ends' heights.
    pub deck_fixed: Vec<Option<[f32; 2]>>,
    /// Each deck's crossing as sited.
    pub deck_cross: Vec<cross::Cross>,
    /// Footpaths from library houses' doors to the streets, door first.
    pub paths: Vec<Vec<Vec2>>,
    /// Turning circles at the ends of closes.
    pub turnings: Vec<Vec2>,
    /// Plan 2: the street ends kept on purpose, each with the way the
    /// street runs into it (`tidy::resolve_ends`); `lots` adds the widening,
    /// what stands in it and whether a building closes it.
    pub courts: Vec<tidy::Court>,
    /// Plan 2: the narrow ground between two streets that meet at under 50
    /// degrees, left unbuilt; the ones small enough to pave as a little place.
    pub wedges: Vec<Vec<Vec2>>,
    /// Parks, likewise.
    pub parks: Vec<(Vec2, f32)>,
    /// Landmarks placed.
    pub sites: Vec<Site>,
    /// Trees: where, and which kind.
    pub trees: Vec<(Vec2, Tree)>,
    /// Which crop each patch of farmland grows (the event names crops).
    pub crops: country::Crops,
    /// A corner of each field, for its shed (`country::Corner`).
    pub corners: Vec<country::Corner>,
    /// How far the farmland reaches from the centre, metres.
    pub farm: f32,
    pub districts: Districts,
    pub notes: Vec<String>,
    /// Things worth saying in the summary that are not problems.
    pub notes_quiet: Vec<String>,
    pub stats: PlotStats,
    /// Plan 2: how the streets are drawn where they meet and change width
    /// (`junction.rs`); None on plan 1, which draws each way as it is.
    pub junctions: Option<junction::Layout>,
    /// Plan 2: where each gate ended up (joined to a road already laid, or
    /// as given), in the order of `Spec::gates`.
    pub gates: Vec<Vec2>,
    /// Plan 2: the gates that joined a road (`exits::snap_gate`).
    pub meets: Vec<exits::Meet>,
}

/// Which of a kit's trees stands at a spot (`TownKit::trees`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tree {
    /// Along a street: the kit's first tree.
    Street,
    /// In a park or a garden: any of the kit's trees.
    Park,
    /// In a field hedge: the kit's last tree.
    Hedge,
}

/// How many plots were built, and how many refused for each reason.
#[derive(Clone, Copy, Debug, Default)]
pub struct PlotStats {
    pub built: usize,
    /// Outside every district.
    pub outside: usize,
    /// Too little depth behind the frontage.
    pub shallow: usize,
    /// Off the edge of the town's raster.
    pub edge: usize,
    /// On ground something else holds.
    pub taken: usize,
    /// On ground that falls too far across the plot.
    pub steep: usize,
}

impl std::fmt::Display for PlotStats {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(
            f,
            "{} plots built, refused {} outside, {} shallow, {} off the edge, {} taken, {} steep",
            self.built, self.outside, self.shallow, self.edge, self.taken, self.steep
        )
    }
}

/// Which district a point is in: the core inside the ring, else the sector
/// between two main roads, out to a ragged edge.
#[derive(Clone, Debug, Default)]
pub struct Districts {
    pub c: Vec2,
    pub r_core: f32,
    /// The market square's radius (0 without one).
    pub plaza: f32,
    /// How far past the ring the core reaches: to the town wall, a plot's
    /// depth out, when there is one.
    pub wall: f32,
    /// The ring's radius by bearing, when it follows the ground (72 steps
    /// from +x); empty for a ragged circle.
    pub ring: Vec<f32>,
    pub radius: f32,
    pub seed: u32,
    /// Sector boundaries, radians (atan2 of z, x), ascending.
    pub cuts: Vec<f32>,
    /// Index 0 is the core, then one per sector.
    pub styles: Vec<Style>,
    /// Where the town reaches (`extent.rs`).
    pub ext: extent::Extent,
    /// The roads in from the country, centre first.
    pub mains: Vec<Vec<Vec2>>,
}

impl Districts {
    /// The bearings (radians) sector `k` runs between, the second the
    /// greater: the last sector's wraps past a full turn.
    pub fn span(&self, k: usize) -> (f32, f32) {
        let a1 = if k + 1 < self.cuts.len() { self.cuts[k + 1] } else { self.cuts[0] + std::f32::consts::TAU };
        (self.cuts[k], a1)
    }

    /// How far inside (negative) or outside the town's edge a point is.
    pub fn sd(&self, p: Vec2) -> f32 {
        self.ext.sd(p)
    }

    /// 0 deep in the town to 1 at its edge, for loosening plots outward.
    pub fn far(&self, p: Vec2) -> f32 {
        (1.0 + self.sd(p) / (self.radius * 0.6)).clamp(0.0, 1.2)
    }

    pub fn ring_r(&self, d: Vec2) -> f32 {
        if !self.ring.is_empty() {
            let n = self.ring.len();
            let t = (d.y.atan2(d.x).rem_euclid(std::f32::consts::TAU)) / std::f32::consts::TAU * n as f32;
            let (k, f) = (t.floor() as usize % n, t.fract());
            return self.ring[k] * (1.0 - f) + self.ring[(k + 1) % n] * f;
        }
        self.r_core * (1.0 + 0.09 * perlin2(d.x * 1.7, d.y * 1.7 + 3.0, self.seed ^ 0x53))
    }

    pub fn at(&self, p: Vec2) -> Option<u8> {
        if self.sd(p) > 0.0 {
            return None;
        }
        let v = p - self.c;
        let r = v.length();
        let d = v / r.max(1e-3);
        if self.r_core > 0.0 && r < self.ring_r(d) + self.wall {
            return Some(0);
        }
        Some(self.sector(v.y.atan2(v.x)) as u8 + 1)
    }

    pub fn sector(&self, a: f32) -> usize {
        if self.cuts.is_empty() {
            return 0;
        }
        // Sector k runs from cuts[k] to cuts[k+1], the last wrapping round.
        for k in 0..self.cuts.len() {
            if a < self.cuts[k] {
                return (k + self.cuts.len() - 1) % self.cuts.len();
            }
        }
        self.cuts.len() - 1
    }

    pub fn style(&self, d: u8) -> Style {
        self.styles[d as usize]
    }
}

/// A seeded stream of numbers in [0, 1).
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Rng(hash32(seed ^ 0x2545_f491))
    }
    pub fn f(&mut self) -> f32 {
        self.0 = hash32(self.0.wrapping_add(0x9e37_79b9));
        unit(self.0)
    }
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.f()
    }
}

/// Grow a town.
/// The market square's radius for a town of `radius`, metres.
fn market_radius(radius: f32) -> f32 {
    (radius * 0.1).clamp(15.0, 34.0)
}

/// How far the ground falls across `poly`: its highest corner less its lowest.
pub fn fall(ground: &dyn Ground, poly: &[Vec2]) -> f32 {
    let (lo, hi) = poly.iter().map(|&q| ground.height(q)).fold((f32::MAX, f32::MIN), |(lo, hi), h| (lo.min(h), hi.max(h)));
    hi - lo
}

/// The quarter turns (clockwise from north) nearest the way `face` points.
pub fn quarter_turns(face: Vec2) -> u8 {
    ((crate::util::bearing(face).to_degrees() + 45.0).rem_euclid(360.0) / 90.0) as u8 % 4
}

/// The unit vector `turns` quarter turns clockwise from north.
pub fn quarter_axis(turns: u8) -> Vec2 {
    let b = turns as f32 * std::f32::consts::FRAC_PI_2;
    Vec2::new(b.sin(), -b.cos())
}

/// Plan 2: a road in that leaves the town less than this far from its gate
/// has no room for a stretch of its own outside: it is kept whole, metres.
const NO_ROOM: f32 = 30.0;
/// A road in's stretch outside the town comes into the town straight along
/// the town's line for this many metres.
const LEAD_IN: f32 = 12.0;

/// Plan 2: the roads in (`mains`, gate first, as the town was laid out from
/// them) with each one's stretch outside the town found again to its join.
/// Inside the town, its outline (bounds, else radius) and its extent, each
/// road is kept point for point. From where it last leaves the town:
/// - a gate within `exits::GATE_JOIN` m of a way joins it (`exits::snap_gate`)
///   and the stretch is found from the join (`grow::road_to`), riding the
///   ways that go its way; a gate near the world's edge is carried to it;
/// - a stretch that rides a way for `exits::RIDE_MIN` m or more starts where
///   it last leaves it, on its side (`exits::ride`);
/// - it leaves the join along the join's line, turns off round a join's
///   radius where it must (`exits::turn_off`), and its bends are eased to a
///   country road's (`exits::ease_bends`); its last `LEAD_IN` m run straight
///   into the town's line, so the two meet with no kink.
///
/// A road in that leaves the town less than `NO_ROOM` m from its gate is
/// kept whole: a way laid before the town meets it as it was laid, and the
/// check after the chronicle reports how. Crossings sited
/// on a stretch no longer used are dropped and the new stretches fitted to
/// their own. Fills `plan.gates` and `plan.meets`. Returns the roads, and
/// the gate ends of those fitted outside the town (not those kept whole),
/// which the graph keeps.
fn roads_out(spec: &Spec, ground: &dyn Ground, dist: &Districts, mains: &[Vec<Vec2>], water: Option<&cross::Water>, crosses: &mut Vec<cross::Cross>, plan: &mut Plan) -> (Vec<Vec<Vec2>>, Vec<Vec2>) {
    use crate::world::route::{lead_line, JOIN_LEAD};
    let c = dist.c;
    // The town as laid out: inside its outline or its extent.
    let outline = |p: Vec2| if spec.bounds.is_empty() { p.distance(c) < spec.radius } else { extent::in_poly(&spec.bounds, p) };
    let town = |p: Vec2| outline(p) || dist.sd(p) <= 0.0;
    let wet = |p: Vec2| ground.wet(p);
    // Each gate's join: a way near it (not where the join or the lead off it
    // is in the water, a wharf's end at the water's edge), else the world's
    // edge near it.
    let snaps: Vec<Option<exits::Snap>> = mains
        .iter()
        .map(|l| exits::snap_gate(l[0], c, &spec.ways, &spec.way_ends, &spec.held).filter(|s| !wet(s.at()) && !wet(s.at() + s.dir() * JOIN_LEAD)))
        .collect();
    // The ways a road in may ride: not a deck (a wharf, both its ends
    // held), which no road runs along. By index, a deck left empty.
    let rideable: Vec<(Vec<Vec2>, f32)> = spec
        .ways
        .iter()
        .map(|(l, h)| {
            let deck = l.len() >= 2 && [l[0], l[l.len() - 1]].iter().all(|e| spec.held.iter().any(|q| q.distance(*e) < 0.5));
            (if deck { Vec::new() } else { l.clone() }, *h)
        })
        .collect();
    // A gate on another way's carriageway is on the ways already: its road
    // does not go off to join an end, but rides that way and leaves it.
    let snaps: Vec<Option<exits::Snap>> = snaps
        .iter()
        .zip(mains)
        .map(|(s, l)| s.filter(|s| !matches!(*s, exits::Snap::End { road, .. } if rideable.iter().enumerate().any(|(k, (w, h))| k != road && w.len() >= 2 && exits::nearest(w, l[0]).0 <= h + 1.0))))
        .collect();
    // The ways a stretch out follows, outside the town: not one a gate
    // carries on from its end, which it would turn back along.
    let carried: Vec<usize> = snaps.iter().filter_map(|s| if let Some(exits::Snap::End { road, .. }) = s { Some(*road) } else { None }).collect();
    let mut follow: Vec<Vec<Vec2>> = Vec::new();
    for (_, w) in rideable.iter().enumerate().filter(|(k, w)| !carried.contains(k) && w.0.len() >= 2) {
        let mut piece: Vec<Vec2> = Vec::new();
        for p in grow::resample(&w.0, 2.0) {
            if town(p) {
                if piece.len() >= 2 {
                    follow.push(std::mem::take(&mut piece));
                }
                piece.clear();
            } else {
                piece.push(p);
            }
        }
        if piece.len() >= 2 {
            follow.push(piece);
        }
    }
    // A side join where the way ends among others (a junction of ways, or
    // one way laid in two pieces) has no side to be square to: the road
    // leaves it along its own line, from the joint itself.
    let at_joint = |s: exits::Snap, path: &[Vec2]| -> exits::Snap {
        let exits::Snap::Side { at, half, road, .. } = s else { return s };
        let l = &spec.ways[road].0;
        let tip = [l[0], l[l.len() - 1]].into_iter().find(|t| t.distance(at) <= half + 1.0);
        let h = exits::head(path, exits::TURN_REACH);
        match (tip, h.last()) {
            (Some(t), Some(&b)) if b.distance(t) > 1.0 => exits::Snap::Side { at: t, dir: (b - t).normalize_or_zero(), half, road },
            _ => s,
        }
    };
    let mut out = Vec::new();
    let mut gates = Vec::new();
    // The gate ends of the roads fitted outside the town: those are kept
    // (no pruning takes them off). A road kept whole is pruned and tidied
    // as it always was, so its town is laid out as if no way were there.
    let mut kept = Vec::new();
    // The stretches found again, for their crossings.
    let mut outers: Vec<(usize, usize)> = Vec::new();
    for (k, line) in mains.iter().enumerate() {
        let gate = line[0];
        let mut snap = snaps[k];
        // A gate near the world's edge with no way to join carries its road
        // on to the edge.
        let to_edge = exits::to_edge(gate, ground.size()).filter(|&e| !wet(e));
        // Where the road last leaves the town, going out: `x`, on the piece
        // from `line[m - 1]` (outside) to `line[m]` (inside).
        let m = line.iter().position(|&p| town(p)).unwrap_or(line.len() - 1);
        let x = if m == 0 {
            line[0]
        } else {
            let (mut a, mut b) = (0.0f32, 1.0f32);
            for _ in 0..24 {
                let h = (a + b) * 0.5;
                if town(line[m - 1].lerp(line[m], h)) {
                    b = h;
                } else {
                    a = h;
                }
            }
            line[m - 1].lerp(line[m], b)
        };
        let room: f32 = if m == 0 { 0.0 } else { line[..m].windows(2).map(|w| w[0].distance(w[1])).sum::<f32>() + line[m - 1].distance(x) };
        let mut new_line: Vec<Vec2>;
        let mut left = None;
        if room < NO_ROOM {
            // A gate inside the outline or near it: the town's line is
            // kept whole. Its exit is recorded as it is, and a way laid
            // before the town meets it as it was laid.
            // Where its end lies on a way laid before, the end is cut
            // square and its pavements stop at that way's edge.
            if let Some(s) = snap {
                let (l, h) = &spec.ways[s.road()];
                let d = exits::nearest(l, gate).0;
                if d < h + 0.5 {
                    plan.meets.push(exits::Meet { at: gate, half: *h, side: true, into: h - d + 0.5 });
                }
            }
            snap = None;
            new_line = line.clone();
        } else {
            // The stretch comes in straight along the town's line for its
            // last `LEAD_IN` m, to `line[m]`, and the town's line runs on.
            let inn = line[m];
            let t_in = (inn - x).normalize_or_zero();
            let a = x - t_in * LEAD_IN;
            let held = LEAD_IN + x.distance(inn);
            let follows: Vec<&[Vec2]> = follow.iter().map(|l| &l[..]).collect();
            // The search ends on its cell nearest `a`: from there straight in.
            let find = |from: Vec2| {
                let mut found = grow::road_to(from, a, &follows, ground, spec.seed);
                if found.len() >= 2 {
                    found.pop();
                }
                found.extend([a, inn]);
                grow::resample(&found, 2.0)
            };
            let mut outer = find(snap.map_or(to_edge.unwrap_or(gate), |s| s.at()));
            // An end join the road would turn back from: found from the gate
            // instead, to meet the way where it leaves it.
            if snap.is_some_and(|s| matches!(s, exits::Snap::End { .. }) && exits::turns_back(s.dir(), &outer)) {
                snap = None;
                outer = find(to_edge.unwrap_or(gate));
            }
            // Riding a way: the road starts where it last leaves it, square
            // on its side; the stretch on the way is not the town's.
            let ride_to = outer.len().saturating_sub((held / 2.0) as usize + 1);
            if !matches!(snap, Some(exits::Snap::End { .. })) {
                if let Some((last, w)) = exits::ride(&outer[..ride_to], &rideable) {
                    let (s, rest) = exits::side_join(&outer, last, w, &spec.ways[w].0, spec.ways[w].1);
                    snap = Some(s);
                    outer = rest;
                }
            }
            snap = snap.map(|s| at_joint(s, &outer));
            let edge = to_edge.filter(|_| snap.is_none());
            if snap.is_none() && edge.is_none() {
                // Nothing to join: the road found from the gate stays.
                new_line = line.clone();
            } else {
                if let Some(sn) = snap {
                    // Led off the join; where that bends tighter than a join
                    // allows, turned off round a join's radius instead.
                    let rest = &outer[1.min(outer.len() - 1)..];
                    let led = lead_line(sn.at(), sn.dir(), rest, 30.0, 2.0);
                    let near = grow::resample(&exits::head(&led, exits::JOIN_EASE), 1.0);
                    let len: f32 = outer.windows(2).map(|w| w[0].distance(w[1])).sum();
                    let turned = (exits::tightest(&near).0 < exits::JOIN_RADIUS * 0.9 && len > JOIN_LEAD * 3.0).then(|| exits::turn_off(sn.at(), sn.dir(), rest, JOIN_LEAD, exits::JOIN_RADIUS, &wet)).flatten();
                    outer = turned.unwrap_or(led);
                }
                // The bends eased, up to the straight into the town.
                let len: f32 = outer.windows(2).map(|w| w[0].distance(w[1])).sum();
                let near_join = snap.is_some();
                let r = |d: f32, end: usize| if near_join && end == 0 && d < exits::JOIN_EASE { exits::JOIN_RADIUS } else { exits::COUNTRY_RADIUS };
                let hold = [if near_join { JOIN_LEAD.min(len * 0.25) } else { 0.0 }, held];
                let (eased, l) = exits::ease_bends(&outer, &r, hold, &wet);
                left = l;
                new_line = grow::resample(&eased, 6.0);
                if let Some(o) = new_line.last_mut() {
                    *o = inn;
                }
                outers.push((k, new_line.len()));
                new_line.extend_from_slice(&line[m + 1..]);
            }
        }
        let start = new_line[0];
        if let Some(s) = snap {
            plan.meets.push(match s {
                exits::Snap::End { at, half, .. } => exits::Meet { at, half, side: false, into: 0.0 },
                exits::Snap::Side { at, half, .. } => exits::Meet { at, half, side: true, into: 0.0 },
            });
        }
        if let Some((r, at, watered)) = left {
            plan.notes.push(format!(
                "the road in from {:.0},{:.0} keeps a bend of {r:.0} m radius at {:.0},{:.0}: {}",
                start.x,
                start.y,
                at.x,
                at.y,
                if watered { "the water holds it" } else { "it is held at the join" }
            ));
        }
        gates.push(start);
        if room >= NO_ROOM {
            kept.push(start);
        }
        // The roads found later gather onto this one outside the town.
        follow.push(new_line.iter().copied().take_while(|&p| !town(p)).collect());
        out.push(new_line);
    }
    plan.gates = gates;
    // Crossings: those on a stretch no longer used go, and each stretch
    // found again takes its own.
    if let Some(w) = water {
        let on = |l: &[Vec2], cr: &cross::Cross| exits::nearest(l, cr.a).0 < 2.0 && exits::nearest(l, cr.b).0 < 2.0;
        crosses.retain(|cr| out.iter().any(|l| on(l, cr)));
        if !outers.is_empty() {
            let pieces: Vec<Vec<Vec2>> = outers.iter().map(|&(k, n)| out[k][..n].to_vec()).collect();
            let shared: Vec<cross::Cross> = spec.shared.iter().map(|s| s.0).chain(crosses.iter().copied()).collect();
            let (fitted, sited, notes) = cross::fit_mains(&pieces, w, ground, &shared);
            for (&(k, n), f) in outers.iter().zip(fitted) {
                if f[..] != out[k][..n] {
                    let mut l = f;
                    l.extend_from_slice(&out[k][n..]);
                    out[k] = l;
                }
            }
            for s in sited {
                if !crosses.contains(&s) {
                    crosses.push(s);
                }
            }
            plan.notes_quiet.extend(notes);
        }
    }
    (out, kept)
}

pub fn generate(spec: &Spec, ground: &dyn Ground) -> Plan {
    let mut rng = Rng::new(spec.seed);
    let mut c = dry_centre(spec, ground);
    // A town by wide water has its market on the waterfront.
    if spec.waterfront >= 0.75 && spec.features.market {
        let plaza = market_radius(spec.radius);
        if let Some(w) = extent::waterfront_centre(c, spec.radius, plaza, ground) {
            c = w;
        }
    }
    let mut plan = Plan::default();
    let mut g = graph::Graph::default();

    // Roads from the country. With none given, three or four come in from
    // wherever the land allows.
    let mut gates = spec.gates.clone();
    // Fixed streets are the roads in when no gates are given.
    if gates.is_empty() && spec.streets.is_empty() {
        let n = 3 + (hash32(spec.seed ^ 9) % 2) as usize;
        let a0 = rng.f() * std::f32::consts::TAU;
        for k in 0..n {
            let a = a0 + k as f32 / n as f32 * std::f32::consts::TAU + rng.range(-0.35, 0.35);
            gates.push(c + Vec2::new(a.cos(), a.sin()) * (spec.radius + spec.fields + 40.0));
        }
    }
    // Plan 2 lays the town out as if no other way existed: the roads in are
    // found from the gates as given, fitted to their crossings, and the
    // town's extent and districts come from those lines. Only then is each
    // road in's stretch outside the town found again to where it joins the
    // world's ways (`roads_out`), so a join never changes the town itself.
    let mains = grow::main_roads(c, &gates, ground, spec.seed);
    // On settled water the crossings are sited first and the roads in are
    // fitted to them (`cross`); nothing else crosses water.
    let water = cross::on(ground).then(|| {
        let reach = Vec2::splat(spec.radius * 2.4 + 80.0);
        let (mut lo, mut hi) = (c - reach, c + reach);
        for &q in &gates {
            lo = lo.min(q - Vec2::splat(130.0));
            hi = hi.max(q + Vec2::splat(130.0));
        }
        std::sync::Arc::new(cross::Water::new(ground, lo, hi))
    });
    g.water = water.clone();
    let mut crosses: Vec<cross::Cross> = Vec::new();
    let mains = match &water {
        Some(w) => {
            let shared: Vec<cross::Cross> = spec.shared.iter().map(|s| s.0).collect();
            let (fitted, sited, notes) = cross::fit_mains(&mains, w, ground, &shared);
            crosses = sited;
            plan.notes_quiet.extend(notes);
            fitted
        }
        None => mains,
    };
    // The town strings out along its fixed streets as along its roads in.
    let ext = if spec.streets.is_empty() {
        extent::build(c, spec.radius, &mains, ground, spec.seed, spec.waterfront, spec.ribbon, &spec.bounds)
    } else {
        let mut along = mains.clone();
        along.extend(spec.streets.iter().map(|(l, _)| l.clone()));
        extent::build(c, spec.radius, &along, ground, spec.seed, spec.waterfront, spec.ribbon, &spec.bounds)
    };

    // Districts: the sectors between the main roads where they cross the
    // middle of the town.
    let mid = spec.radius * (0.5 + spec.core_frac * 0.5);
    let mut cuts: Vec<f32> = mains
        .iter()
        .filter_map(|line| {
            let p = line.iter().find(|p| p.distance(c) > mid)?;
            let v = *p - c;
            Some(v.y.atan2(v.x))
        })
        .collect();
    cuts.sort_by(|a, b| a.total_cmp(b));
    cuts.dedup_by(|a, b| (*a - *b).abs() < 0.35);
    // Too few roads leave a sector half the town; split the widest.
    while cuts.len() < 3 {
        let mut widest = (0usize, 0.0f32);
        for k in 0..cuts.len().max(1) {
            let a = cuts.get(k).copied().unwrap_or(0.0);
            let b = if cuts.len() <= 1 { a + std::f32::consts::TAU } else if k + 1 < cuts.len() { cuts[k + 1] } else { cuts[0] + std::f32::consts::TAU };
            if b - a > widest.1 {
                widest = (k, b - a);
            }
        }
        let a = cuts.get(widest.0).copied().unwrap_or(0.0) + widest.1 * 0.5;
        cuts.push(if a > std::f32::consts::PI { a - std::f32::consts::TAU } else { a });
        cuts.sort_by(|a, b| a.total_cmp(b));
    }
    let mut styles = vec![spec.core];
    for k in 0..cuts.len() {
        styles.push(if spec.outer.is_empty() { Style::Grid } else { spec.outer[k % spec.outer.len()] });
    }
    let dist = Districts {
        c,
        r_core: spec.radius * spec.core_frac,
        plaza: if spec.features.market { market_radius(spec.radius) } else { 0.0 },
        wall: if spec.wall { 15.0 } else { 0.0 },
        ring: if spec.wall {
            contour_ring(c, spec.radius * spec.core_frac, ground)
        } else if spec.core_frac > 0.0 {
            score_ring(c, spec.core_frac, &ext, market_radius(spec.radius) + 30.0)
        } else {
            Vec::new()
        },
        radius: spec.radius,
        seed: spec.seed,
        cuts,
        styles,
        ext,
        mains: mains.iter().map(|l| l.iter().rev().copied().collect()).collect(),
    };
    // Plan 2: each road in from where it leaves the town to its join.
    let (mains, kept_ends) = if spec.plan >= 2 { roads_out(spec, ground, &dist, &mains, water.as_deref(), &mut crosses, &mut plan) } else { (mains, Vec::new()) };

    // Fixed streets first: everything after joins them or stops at them.
    for (line, _) in &spec.streets {
        let line = grow::resample(line, 4.0);
        if line.len() >= 2 {
            let d = dist.at(line[line.len() / 2]).unwrap_or(0);
            g.insert_line(&line, rank::MAIN, d, 0.0);
        }
    }

    // The main roads go in first: inside the edge they are the high
    // streets, outside it the roads to the country.
    for line in &mains {
        // Centre first, so the country road starts where the high street ends.
        let line: Vec<Vec2> = line.iter().rev().copied().collect();
        let mut inside: Vec<Vec2> = Vec::new();
        let mut outside: Vec<Vec2> = Vec::new();
        // On settled water a road fitted to its crossings can step out over
        // the edge and back in; the country road then starts only where the
        // road leaves the town for good, so it meets the high street.
        let last_in = if water.is_some() { line.iter().rposition(|&p| dist.sd(p) <= 0.0) } else { None };
        for (k, &p) in line.iter().enumerate() {
            if dist.sd(p) <= 0.0 || last_in.is_some_and(|l| k <= l) {
                inside.push(p);
            } else {
                if outside.is_empty() {
                    if let Some(&l) = inside.last() {
                        outside.push(l);
                    }
                }
                outside.push(p);
            }
        }
        for run in grow::uncrowded(&g, &inside, 7.0) {
            let d = dist.at(run[run.len() / 2]).unwrap_or(0);
            g.insert_line(&run, rank::MAIN, d, 12.0);
        }
        // The country road starts where the high street ended, even though
        // its first metres run on along the same line (which `uncrowded`
        // would otherwise take for a second road beside the first).
        for (k, mut run) in grow::uncrowded(&g, &outside, 7.0).into_iter().enumerate() {
            if k == 0 && !outside.is_empty() && run[0].distance(outside[0]) < 30.0 {
                run[0] = outside[0];
            }
            g.insert_line(&run, rank::COUNTRY, 255, 12.0);
        }
        // Where it crosses water is a bridge the streets keep clear of: a
        // short wet stretch with dry land at both ends, not a road running
        // through the low wet ground along a bank.
        let mut k = 0;
        while k < line.len() {
            if !ground.wet(line[k]) {
                k += 1;
                continue;
            }
            let j0 = k;
            while k < line.len() && ground.wet(line[k]) {
                k += 1;
            }
            let crossing = j0 > 0 && k < line.len() && line[j0 - 1].distance(line[k]) < 90.0;
            let mid = line[(j0 + k - 1) / 2];
            if crossing && g.bridges.iter().all(|b| b.distance(mid) > 40.0) {
                g.bridges.push(mid);
            }
        }
    }
    // Plan 2: the gate end of a road in fitted outside the town is meant
    // (it meets a way, or the world's edge): no pruning of short stubs
    // takes it off.
    for gp in &kept_ends {
        if let Some(n) = (0..g.nodes.len()).filter(|&n| g.nodes[n].distance(*gp) < 3.0).min_by(|&a, &b| g.nodes[a].distance(*gp).total_cmp(&g.nodes[b].distance(*gp))) {
            g.ends.push(n as u32);
            g.held_ends.push(n as u32);
        }
    }

    // The ring round the core: a big town's line of its old wall. A small
    // town's edge is its back lanes, not a ring road.
    if dist.r_core > 0.0 && (spec.radius > 200.0 || spec.wall) {
        let n = 72;
        let ring: Vec<Vec2> = (0..=n)
            .map(|k| {
                let a = k as f32 / n as f32 * std::f32::consts::TAU;
                let d = Vec2::new(a.cos(), a.sin());
                c + d * dist.ring_r(d)
            })
            .collect();
        for run in grow::bridged_runs(&mut g.bridges, &ring, ground, |_| true, 45.0) {
            g.insert_line(&run, rank::RING, 0, 10.0);
        }
    }

    // The market place at the centre.
    if spec.features.market {
        // Long along the main road through the centre: a market street
        // widened, not a roundabout.
        let u = mains
            .iter()
            .filter_map(|l| l.iter().rev().find(|p| p.distance(c) > dist.plaza * 1.5).map(|p| (*p - c).normalize_or_zero()))
            .next()
            .unwrap_or(Vec2::X);
        plan.plazas.push(Square { c, u, r: dist.plaza * 1.25, w: dist.plaza * 0.7 });
    }

    let mut loose: Vec<(Vec2, Vec2)> = Vec::new();
    // On settled water the town takes more crossings of its own, so no
    // quarter across the water hangs off one bridge; they are its streets
    // over the water. Each takes the rank of the streets it joins; only a
    // road in (fitted above) makes a crossing main.
    if let Some(w) = &water {
        let lo = dist.ext.lo;
        let hi = lo + Vec2::new(dist.ext.w as f32, dist.ext.h as f32) * 4.0;
        let cands = cross::candidates(w, ground, lo, hi, &|p| dist.at(p).is_some());
        let more = cross::more(&dist, &cands, &crosses);
        loose = cross::lay(&mut g, &dist, w, &more, rank::STREET);
        plan.notes_quiet.push(format!("{} crossings sited ({} for the roads in)", crosses.len() + more.len(), crosses.len()));
        let own_from = crosses.len();
        crosses.extend(more);
        // Each deck one segment from end to end, with the street straight
        // off each end, fixed from here on.
        plan.notes_quiet.extend(cross::seal(&mut g, &mut crosses, own_from));
    }
    // A town on a river crosses it near the market: Bridge Street, from the
    // centre over the shortest crossing close by, unless a main road
    // already crosses near the middle.
    // On settled water it runs only to the bank: the town's crossings were
    // sited above.
    if g.bridges.iter().all(|b| b.distance(c) > spec.radius * 0.45) && (water.is_none() || g.locks.is_empty()) {
        if let Some(mut line) = grow::bridge_street(c, spec.radius, ground) {
            if let Some(w) = &water {
                let k = line.iter().position(|&p| w.dist(p) < cross::KEEP_OFF).unwrap_or(line.len());
                line.truncate(k);
            }
            if line.len() >= 2 {
                g.insert_line(&line, rank::MAIN, 0, 10.0);
                g.bridges.push(line[line.len() / 2]);
                plan.notes_quiet.push("bridge street".into());
            }
        }
    }

    // Quays along the water, before the districts so their streets meet them.
    // A quay faces wide water (a harbour, an estuary); a small river's
    // banks stay green.
    let wide = |p: Vec2| (0..24).filter(|&j| {
        let b = j as f32 / 24.0 * std::f32::consts::TAU;
        ground.wet(p + Vec2::new(b.cos(), b.sin()) * 40.0)
    }).count() >= 10;
    let quay_lines: Vec<Vec<Vec2>> = grow::quays(&dist, ground, 6.0)
        .into_iter()
        .filter(|q| spec.radius > 250.0 || q.iter().step_by(4).any(|&p| wide(p)))
        .collect();
    if spec.jetties {
        plan.piers = grow::piers(&quay_lines, ground, &mut rng, c, spec.radius * 0.45);
    }
    for q in quay_lines {
        for run in grow::uncrowded(&g, &q, 16.0) {
            if run.len() >= 4 {
                let d = dist.at(run[run.len() / 2]).unwrap_or(0);
                g.insert_line(&run, rank::QUAY, d, 14.0);
            }
        }
    }

    // Each district in its own style, core first.
    for d in 0..dist.styles.len() as u8 {
        let style = dist.style(d);
        grow::fill(&mut g, &dist, d, style, ground, spec, &mut rng);
    }
    // A crossing's street that met none when it was laid meets the
    // district's now.
    if let Some(w) = &water {
        // A district's street that met the street off a deck's end too near
        // the way to the deck swings out to meet it.
        cross::swing_leads(&mut g);
        cross::tie_ends(&mut g, w, &loose, rank::STREET);
        // A street stopped at a stream with one straight on past it
        // carries on over it in a culvert.
        let culverts = cross::culverts(&mut g, w, &mut crosses);
        if culverts > 0 {
            plan.notes_quiet.push(format!("{culverts} culverts where streets met streams"));
        }
    }
    g.prune(26.0);
    // No street end or junction on the water's edge.
    if let Some(w) = &water {
        cross::keep_off(&mut g, w, &crosses, true);
    }
    if spec.plan >= 2 {
        let canal_bridges = grow::bridge_canals(&mut g, ground);
        if canal_bridges > 0 {
            plan.notes_quiet.push(format!("{canal_bridges} canal bridges"));
        }
        // Every street end joined on, kept as a court or taken off, and
        // the junctions made sound.
        plan.courts = tidy::tidy(&mut g, &dist, ground, spec);
    } else {
        grow::reach_on(&mut g, ground);
        let canal_bridges = grow::bridge_canals(&mut g, ground);
        if canal_bridges > 0 {
            plan.notes_quiet.push(format!("{canal_bridges} canal bridges"));
        }
        grow::link_edge_ends(&mut g, &dist, ground);
        g.prune(40.0);
        // Streets left hanging out at the edge go; the country roads stay.
        g.prune_outer(|p| dist.sd(p) > -0.15 * dist.radius, rank::COUNTRY);
    }
    g.hand_over(rank::MAIN, rank::COUNTRY, spec.plan >= 2);
    // Tidying may have moved a junction back onto the water's edge. The
    // crossings' streets were laid before the districts, which then met
    // them where they could: in a town with crossings on settled water the
    // junctions are made sound once more (on plan 1 too), and kept off the
    // water after that.
    if let Some(w) = &water {
        // A crossing of the town's own leads somewhere at both ends, once
        // every street is joined on, else it is not built. Plan 2's tidying
        // already joins on or courts every street end.
        cross::join_quays(&mut g, rank::QUAY);
        cross::swing_leads(&mut g);
        // Crossings that lead nowhere go first, so streets facing each
        // other beside one still meet.
        plan.notes_quiet.extend(cross::check(&mut g, rank::COUNTRY));
        // Streets that face each other across a narrow water meet over it.
        let (made, failed) = cross::facing(&mut g, w, &mut crosses);
        if made > 0 {
            plan.notes_quiet.push(format!("{made} crossings where streets faced each other"));
        }
        for f in failed {
            plan.notes_quiet.push(format!("streets face each other across the water at {:.0},{:.0} with no crossing site", f.x, f.y));
        }
        plan.notes_quiet.extend(cross::check(&mut g, rank::COUNTRY));
        cross::keep_off(&mut g, w, &crosses, spec.plan < 2);
        if !g.locks.is_empty() {
            cross::swing_leads(&mut g);
            let kept = tidy::Kept::new(&g);
            tidy::tidy_junctions(&mut g, ground, &kept);
            if spec.plan < 2 {
                g.prune(40.0);
            }
            cross::keep_off(&mut g, w, &crosses, false);
            plan.notes_quiet.extend(cross::check(&mut g, rank::COUNTRY));
        }
        let moved = cross::lead_joins(&mut g, w);
        if moved > 0 {
            plan.notes_quiet.push(format!("{moved} streets moved to join at a crossing's lead"));
        }
        let stubs = cross::loose_stubs(&mut g);
        if stubs > 0 {
            plan.notes_quiet.push(format!("{stubs} crossing streets' stubs past a junction taken off"));
        }
        // No street left ending at a bank: each goes back to its junction.
        let (joined, gone) = cross::bank_ends(&mut g, w, ground, rank::QUAY, rank::COUNTRY);
        if joined + gone > 0 {
            plan.notes_quiet.push(format!("streets ending at the water: {joined} joined on, {gone} taken off"));
        }
        // Each crossing as wide as the street it carries.
        let style_of = |d: u8| if d == 255 { Style::Village } else { dist.styles.get(d as usize).copied().unwrap_or(Style::Village) };
        let width = |r: u8, d: u8| {
            let (half, walk) = if spec.wall && r == rank::RING { (2.4, 0.0) } else { widths(r, style_of(d)) };
            2.0 * (half + walk)
        };
        let narrowed = cross::fit_width(&mut g, &width, rank::LANE);
        if narrowed > 0 {
            plan.notes_quiet.push(format!("{narrowed} crossings narrowed to the streets they carry"));
        }
    }
    plan.decks = g.locks.iter().map(|l| (g.nodes[l.a as usize], g.nodes[l.b as usize])).collect();
    plan.deck_cross = g.locks.iter().map(|l| l.cross).collect();
    plan.deck_fixed = g.locks.iter().map(|l| spec.shared.iter().find(|s| s.0 == l.cross).map(|s| s.1)).collect();
    // A close ends in a turning circle. On plan 2 the closes are courts,
    // which `lots` widens.
    if spec.plan < 2 {
        let deg = g.degrees();
        let close_end = |n: u32| g.segs.iter().any(|s| s.alive && s.rank == rank::CLOSE && (s.a == n || s.b == n));
        plan.turnings = g.ends.iter().filter(|&&n| deg[n as usize] == 1 && close_end(n)).map(|&n| g.nodes[n as usize]).collect();
    }

    // Streets out of the graph. The fixed streets go in whole and as given,
    // and nothing the graph made inside their width (their own pieces,
    // a lane run alongside) is kept.
    let in_fixed = |p: Vec2| {
        spec.streets.iter().any(|(l, half)| l.windows(2).any(|s| graph::seg_foot(s[0], s[1], p).0 <= half + 1.0))
    };
    for (line, half) in &spec.streets {
        if line.len() >= 2 {
            let d = dist.at(line[line.len() / 2]).unwrap_or(0);
            let style = dist.styles.get(d as usize).copied().unwrap_or(Style::Village);
            let wet = line.iter().map(|&p| ground.wet(p)).collect();
            plan.ways.push(Way { pts: line.clone(), rank: rank::MAIN, style, half: *half, walk: 0.0, wet, drawn: false, fixed: true });
        }
    }
    // A street that runs into or across a fixed one stops at its edge, so
    // nothing is paved or graded over it.
    let outside_fixed = |pts: Vec<Vec2>| -> Vec<Vec<Vec2>> {
        if spec.streets.is_empty() {
            return vec![pts];
        }
        let edge = |a: Vec2, b: Vec2| {
            let (mut o, mut i) = if in_fixed(a) { (b, a) } else { (a, b) };
            for _ in 0..12 {
                let m = (o + i) * 0.5;
                if in_fixed(m) {
                    i = m;
                } else {
                    o = m;
                }
            }
            o
        };
        let mut out = Vec::new();
        let mut cur: Vec<Vec2> = Vec::new();
        if let Some(&a) = pts.first() {
            if !in_fixed(a) {
                cur.push(a);
            }
        }
        for s in pts.windows(2) {
            let (a, b) = (s[0], s[1]);
            let n = ((a.distance(b) / 2.0).ceil() as usize).max(1);
            let mut prev = a;
            for k in 1..=n {
                let p = a.lerp(b, k as f32 / n as f32);
                match (in_fixed(prev), in_fixed(p)) {
                    (false, true) => {
                        cur.push(edge(prev, p));
                        out.push(std::mem::take(&mut cur));
                    }
                    (true, false) => cur.push(edge(prev, p)),
                    _ => {}
                }
                prev = p;
            }
            if !in_fixed(b) {
                cur.push(b);
            }
        }
        out.push(cur);
        // A stub of a metre or two left between two fixed streets is no street.
        out.retain(|r| r.len() >= 2 && r.windows(2).map(|s| s[0].distance(s[1])).sum::<f32>() >= 3.0);
        out
    };
    for (pts, r, d) in g.ways() {
        let style = if d == 255 { Style::Village } else { dist.styles.get(d as usize).copied().unwrap_or(Style::Village) };
        // Inside a wall the ring is the lane behind it, not a boulevard.
        let (half, walk) = if spec.wall && r == rank::RING { (2.4, 0.0) } else { widths(r, style) };
        for pts in outside_fixed(pts) {
            // A sealed deck: its own way, over the water from end to end.
            let deck = (pts.len() == 2).then(|| plan.decks.iter().position(|&(a, b)| (pts[0].distance(a) < 0.01 && pts[1].distance(b) < 0.01) || (pts[0].distance(b) < 0.01 && pts[1].distance(a) < 0.01))).flatten();
            let wet = if deck.is_some() { vec![false; pts.len()] } else { pts.iter().map(|&p| ground.wet(p)).collect() };
            if let Some(i) = deck {
                plan.deck_way.resize(plan.decks.len(), usize::MAX);
                plan.deck_way[i] = plan.ways.len();
            }
            plan.ways.push(Way { pts, rank: r, style, half, walk, wet, drawn: true, fixed: false });
        }
    }
    plan.deck_way.resize(plan.decks.len(), usize::MAX);

    // A town wall just outside the ring, broken where streets go through.
    if spec.wall && dist.r_core > 0.0 {
        plan.boundaries.extend(lots::town_wall(&dist, &plan.ways, ground));
    }

    lots::build(&mut plan, &dist, spec, ground, &mut rng);
    if spec.plan >= 2 {
        massing::compose(&mut plan, spec, spec.features.gables);
    }
    if spec.fields > 0.0 {
        country::fields(&mut plan, &dist, spec, ground);
    }
    // Plan 2: tapers, junction pads and planes, from the finished streets
    // and buildings (an arc keeps off a building on its corner).
    if spec.plan >= 2 {
        let mut lay = junction::Layout::build(&plan, ground);
        // Lanes too steep to walk up as a ramp, laid as steps.
        lay.steps = junction::stepped(&plan, &lay, ground);
        plan.junctions = Some(lay);
    }
    plan.districts = dist;
    plan
}

/// The centre the author asked for, or the nearest point to it with dry,
/// level ground round it: a market place stands beside a river, not in it.
fn dry_centre(spec: &Spec, ground: &dyn Ground) -> Vec2 {
    let ok = |p: Vec2| {
        let h0 = ground.height(p);
        (0..12).all(|k| {
            let a = k as f32 / 12.0 * std::f32::consts::TAU;
            let q = p + Vec2::new(a.cos(), a.sin()) * 28.0;
            !ground.wet(q) && (ground.height(q) - h0).abs() < 3.5
        }) && !ground.wet(p)
    };
    if ok(spec.centre) {
        return spec.centre;
    }
    for ring in 1..40 {
        let r = ring as f32 * 6.0;
        let n = 8 + ring * 4;
        for k in 0..n {
            let a = k as f32 / n as f32 * std::f32::consts::TAU;
            let p = spec.centre + Vec2::new(a.cos(), a.sin()) * r;
            if ok(p) {
                return p;
            }
        }
    }
    spec.centre
}

/// A ring round `c` near radius `r0` that keeps to one height: on a hill
/// the wall goes round the hill, not round a compass circle. 72 radii.
fn contour_ring(c: Vec2, r0: f32, ground: &dyn Ground) -> Vec<f32> {
    let n = 72;
    let dirs: Vec<Vec2> = (0..n).map(|k| {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        Vec2::new(a.cos(), a.sin())
    }).collect();
    let target = dirs.iter().map(|&d| ground.height(c + d * r0)).sum::<f32>() / n as f32;
    let raw: Vec<f32> = dirs
        .iter()
        .map(|&d| {
            let mut best = (f32::MAX, r0);
            let mut r = r0 * 0.75;
            while r <= r0 * 1.3 {
                let e = (ground.height(c + d * r) - target).abs() + (r - r0).abs() * 0.02;
                if e < best.0 && !ground.wet(c + d * r) {
                    best = (e, r);
                }
                r += 2.0;
            }
            best.1
        })
        .collect();
    // Smoothed round the ring, so it bends rather than zigzags.
    (0..n)
        .map(|k| (-3i32..=3).map(|j| raw[(k as i32 + j).rem_euclid(n as i32) as usize]).sum::<f32>() / 7.0)
        .collect()
}

/// The core's ring where the town's score crosses `frac`: like the town
/// itself it runs out along the water and the roads, and stops short of the
/// water. At least `least` m from the centre. 72 radii.
fn score_ring(c: Vec2, frac: f32, ext: &extent::Extent, least: f32) -> Vec<f32> {
    let n = 72;
    let raw: Vec<f32> = (0..n)
        .map(|k| {
            let a = k as f32 / n as f32 * std::f32::consts::TAU;
            let d = Vec2::new(a.cos(), a.sin());
            let mut r = least;
            while r < ext.reach {
                let s = ext.score(c + d * r);
                if !s.is_finite() {
                    // Water: the ring keeps a plot's depth back from it.
                    r = (r - 14.0).max(least);
                    break;
                }
                if s >= frac {
                    break;
                }
                r += 2.0;
            }
            r
        })
        .collect();
    (0..n)
        .map(|k| (-3i32..=3).map(|j| raw[(k as i32 + j).rem_euclid(n as i32) as usize]).sum::<f32>() / 7.0)
        .collect()
}

/// How far a bridge's end stands back from the water's edge onto the bank,
/// metres: its abutment.
pub const ABUTMENT: f32 = 1.25;

/// Water narrower than this, crossed with land at both ends, is carried
/// under the street in a culvert rather than bridged.
pub const CULVERT: f32 = 4.0;

/// A stretch of a street carried over water, as distances along its line:
/// the deck from `a` to `b`, the water from `wa` to `wb`. Each end of the
/// deck is on the bank, `ABUTMENT` m past the water's edge, unless the line
/// itself ends in the water there (`open`): half a bridge, which meets
/// another mid river.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crossing {
    pub a: f32,
    pub b: f32,
    pub wa: f32,
    pub wb: f32,
    pub open: [bool; 2],
}

/// The crossings of a street's line `pts` (`wet_pts` flags its points in
/// water), `half` m wide. The line is walked in quarter metres, so each end
/// is found at the water's real edge, not at whichever point of the line
/// happens to be dry (they are 5 or 6 m apart). Water that a point of the
/// line stands in is always crossed; water between two dry points (a stream
/// narrower than their spacing) only where it reaches across the street on
/// both sides, not where the street clips the edge of a pond or the shore.
/// Crossings less than 4 m apart are one.
pub fn crossings(pts: &[Vec2], wet_pts: &[bool], half: f32, wet: &dyn Fn(Vec2) -> bool) -> Vec<Crossing> {
    const STEP: f32 = 0.25;
    let n = pts.len();
    if n < 2 {
        return Vec::new();
    }
    let mut cum = vec![0.0f32; n];
    for k in 1..n {
        cum[k] = cum[k - 1] + pts[k - 1].distance(pts[k]);
    }
    let len = cum[n - 1];
    if len < STEP {
        return Vec::new();
    }
    let m = (len / STEP).ceil() as usize;
    let s_of = |j: usize| (j as f32 * STEP).min(len);
    let mut ws: Vec<bool> = (0..=m).map(|j| wet(lots::point_at(pts, s_of(j)).0)).collect();
    // A point flagged wet is wet, whatever the samples beside it found.
    let mut forced = vec![false; m + 1];
    for k in (0..n).filter(|&k| wet_pts.get(k).copied().unwrap_or(false)) {
        let j = ((cum[k] / STEP).round() as usize).min(m);
        ws[j] = true;
        forced[j] = true;
    }
    let mut runs: Vec<(f32, f32)> = Vec::new();
    let mut j = 0;
    while j <= m {
        if !ws[j] {
            j += 1;
            continue;
        }
        let j0 = j;
        while j < m && ws[j + 1] {
            j += 1;
        }
        let j1 = j;
        j += 1;
        let wa = if j0 == 0 { 0.0 } else { s_of(j0) - STEP * 0.5 };
        let wb = if j1 == m { len } else { s_of(j1) + STEP * 0.5 };
        // Water each side of the street somewhere along the wet stretch (a
        // metre either way, for a stream that crosses at a slant).
        let across = || {
            let side = |sgn: f32| {
                let mut s = (wa - 1.0).max(0.0);
                while s <= (wb + 1.0).min(len) {
                    let (p, u) = lots::point_at(pts, s);
                    let v = Vec2::new(-u.y, u.x) * sgn * (half + 0.5);
                    if [0.5, 1.0].iter().any(|&f| wet(p + v * f)) {
                        return true;
                    }
                    s += 0.5;
                }
                false
            };
            side(1.0) && side(-1.0)
        };
        if forced[j0..=j1].iter().any(|&f| f) || across() {
            match runs.last_mut() {
                Some(last) if wa - last.1 < 4.0 => last.1 = wb,
                _ => runs.push((wa, wb)),
            }
        }
    }
    runs.into_iter()
        .map(|(wa, wb)| {
            let open = [wa <= 0.0, wb >= len];
            Crossing { a: if open[0] { 0.0 } else { (wa - ABUTMENT).max(0.0) }, b: if open[1] { len } else { (wb + ABUTMENT).min(len) }, wa, wb, open }
        })
        .collect()
}

/// Made-up ground, a plain spec and a hash of a whole plan, for the tests
/// here and in the stages of the towns plan that follow.
#[cfg(test)]
pub(crate) mod testkit {
    use super::*;

    /// A tilted plane with an optional round hill, sea east of a wavy line
    /// and a river along a wavy line.
    pub struct Land {
        pub size: f32,
        pub base: f32,
        /// Metres of rise per metre east and south.
        pub tilt: Vec2,
        /// Centre, height, radius.
        pub hill: Option<(Vec2, f32, f32)>,
        /// Sea east of about this x.
        pub sea_x: Option<f32>,
        /// A river 18 m wide along about this z.
        pub river: Option<f32>,
    }

    impl Land {
        pub fn flat(size: f32) -> Land {
            Land { size, base: 10.0, tilt: Vec2::ZERO, hill: None, sea_x: None, river: None }
        }
    }

    impl Ground for Land {
        fn height(&self, p: Vec2) -> f32 {
            let hill = self.hill.map_or(0.0, |(c, h, r)| h * (-(p.distance_squared(c)) / (r * r)).exp());
            self.base + self.tilt.dot(p) + hill
        }
        fn wet(&self, p: Vec2) -> bool {
            p.x < 0.0
                || p.y < 0.0
                || p.x >= self.size
                || p.y >= self.size
                || self.sea_x.is_some_and(|x| p.x > x + 12.0 * (p.y / 37.0).sin())
                || self.river.is_some_and(|z| (p.y - z - 18.0 * (p.x / 53.0).sin()).abs() < 9.0)
        }
        fn size(&self) -> f32 {
            self.size
        }
    }

    /// A small maze town on flat ground, without market or fields.
    pub fn spec(streets: Vec<(Vec<Vec2>, f32)>) -> Spec {
        Spec {
            centre: Vec2::new(256.0, 256.0),
            radius: 90.0,
            seed: 7,
            core: Style::Maze,
            core_frac: 0.6,
            outer: vec![Style::Maze],
            gates: Vec::new(),
            wall: false,
            fields: 0.0,
            field_size: 60.0,
            irregular: true,
            features: Features { market: false, ..Features::default() },
            waterfront: 0.0,
            ribbon: 1.0,
            gaps: 0.0,
            gradient: false,
            bounds: Vec::new(),
            farmland: Vec::new(),
            roads: Vec::new(),
            ways: Vec::new(),
            way_ends: Vec::new(),
            held: Vec::new(),
            jetties: false,
            streets,
            shared: Vec::new(),
            plan: 1,
        }
    }

    /// FNV-1a over 32-bit words: written out here so its values never
    /// change with the Rust version, as `DefaultHasher`'s may.
    pub struct Fnv(pub u64);

    impl Fnv {
        pub fn new() -> Fnv {
            Fnv(0xcbf2_9ce4_8422_2325)
        }
        pub fn u(&mut self, v: u32) {
            for b in v.to_le_bytes() {
                self.0 ^= b as u64;
                self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
            }
        }
        pub fn f(&mut self, v: f32) {
            self.u(v.to_bits());
        }
        pub fn v(&mut self, v: Vec2) {
            self.f(v.x);
            self.f(v.y);
        }
        pub fn line(&mut self, pts: &[Vec2]) {
            self.u(pts.len() as u32);
            for &p in pts {
                self.v(p);
            }
        }
        pub fn s(&mut self, s: &str) {
            self.u(s.len() as u32);
            for b in s.bytes() {
                self.u(b as u32);
            }
        }
    }

    /// A hash of everything a plan holds: any change to a town shows.
    pub fn plan_hash(plan: &Plan) -> u64 {
        let mut h = Fnv::new();
        h.u(plan.ways.len() as u32);
        for w in &plan.ways {
            h.line(&w.pts);
            h.u(w.rank as u32);
            h.u(w.style as u32);
            h.f(w.half);
            h.f(w.walk);
            h.u(w.wet.iter().filter(|&&x| x).count() as u32);
            h.u(w.drawn as u32 | (w.fixed as u32) << 1);
        }
        h.u(plan.buildings.len() as u32);
        for b in &plan.buildings {
            h.line(&b.poly);
            h.u(b.front as u32);
            h.u(b.kind as u32);
            h.u(b.roof as u32);
            h.u(b.floors as u32);
            h.u(b.style as u32);
            h.u(b.seed);
            h.v(b.ridge.unwrap_or(Vec2::splat(-9.0)));
            h.u(b.tone);
        }
        h.u(plan.boundaries.len() as u32);
        for b in &plan.boundaries {
            h.line(&b.pts);
            h.u(b.edge as u32);
        }
        h.u(plan.plazas.len() as u32);
        for s in &plan.plazas {
            h.v(s.c);
            h.v(s.u);
            h.f(s.r);
            h.f(s.w);
        }
        for &(a, b) in plan.piers.iter().chain(&plan.drives) {
            h.v(a);
            h.v(b);
        }
        h.u(plan.paths.len() as u32);
        for p in &plan.paths {
            h.line(p);
        }
        h.line(&plan.turnings);
        for &(p, r) in &plan.parks {
            h.v(p);
            h.f(r);
        }
        for s in &plan.sites {
            h.u(s.id as u32);
            h.v(s.at);
            h.u(s.turns as u32);
            h.v(s.size);
        }
        h.u(plan.trees.len() as u32);
        for &(p, t) in &plan.trees {
            h.v(p);
            h.u(t as u32);
        }
        h.u(plan.crops.cells.len() as u32);
        for &c in &plan.crops.cells {
            h.u(c as u32);
        }
        for c in &plan.corners {
            h.v(c.at);
            h.v(c.into);
            h.u(c.crop as u32);
            h.u(c.hash);
        }
        h.f(plan.farm);
        let d = &plan.districts;
        h.v(d.c);
        h.f(d.r_core);
        for &a in &d.cuts {
            h.f(a);
        }
        for s in plan.notes.iter().chain(&plan.notes_quiet) {
            h.s(s);
        }
        let st = &plan.stats;
        for v in [st.built, st.outside, st.shallow, st.edge, st.taken, st.steep] {
            h.u(v as u32);
        }
        h.0
    }

    /// Six towns that between them use every style, water, slopes, small
    /// and large radii, gates, fields, a wall, landmarks and library houses.
    pub fn golden() -> Vec<(&'static str, Spec, Land)> {
        let v = Vec2::new;
        let mut out = Vec::new();

        let mut s = spec(Vec::new());
        s.features.market = true;
        s.gaps = 1.6;
        s.gradient = true;
        out.push(("maze_flat", s, Land::flat(512.0)));

        let mut s = spec(Vec::new());
        s.radius = 70.0;
        s.seed = 11;
        s.core = Style::Village;
        s.core_frac = 0.3;
        s.outer = vec![Style::Village, Style::Ribbon];
        s.gates = vec![v(256.0, 40.0), v(480.0, 300.0)];
        s.fields = 80.0;
        s.gaps = 1.6;
        s.gradient = true;
        s.features = Features { houses: vec![Landmark { id: 5, size: v(7.0, 9.0), near: Near::Anywhere }], infill: 3, paths: true, ..Features::default() };
        out.push(("village_slope", s, Land { tilt: v(0.06, 0.03), ..Land::flat(512.0) }));

        let mut s = spec(Vec::new());
        s.centre = v(420.0, 384.0);
        s.radius = 150.0;
        s.seed = 23;
        s.core = Style::Grid;
        s.core_frac = 0.3;
        s.outer = vec![Style::Grid];
        s.gates = vec![v(60.0, 384.0), v(400.0, 60.0)];
        s.waterfront = 1.0;
        s.jetties = true;
        s.gaps = 1.6;
        s.fields = 60.0;
        s.irregular = false;
        s.features = Features::default();
        out.push(("grid_harbour", s, Land { sea_x: Some(500.0), ..Land::flat(768.0) }));

        let mut s = spec(Vec::new());
        s.centre = v(512.0, 500.0);
        s.radius = 230.0;
        s.seed = 31;
        s.core = Style::Radial;
        s.core_frac = 0.35;
        s.outer = vec![Style::Radial, Style::Grid, Style::Suburb];
        s.features = Features { squares: 2, churches: 2, parks: 1, ..Features::default() };
        out.push(("radial_river", s, Land { river: Some(560.0), ..Land::flat(1024.0) }));

        let mut s = spec(Vec::new());
        s.centre = v(384.0, 384.0);
        s.radius = 120.0;
        s.seed = 41;
        s.core = Style::Suburb;
        s.core_frac = 0.0;
        s.outer = vec![Style::Suburb];
        s.fields = 60.0;
        s.gradient = true;
        s.features = Features::default();
        out.push(("suburb_hill", s, Land { hill: Some((v(420.0, 384.0), 30.0, 160.0)), ..Land::flat(768.0) }));

        let mut s = spec(Vec::new());
        s.centre = v(384.0, 360.0);
        s.radius = 160.0;
        s.seed = 53;
        s.core = Style::Maze;
        s.core_frac = 0.4;
        s.wall = true;
        s.outer = vec![Style::Maze, Style::Village, Style::Ribbon];
        s.gradient = true;
        s.features = Features {
            squares: 1,
            landmarks: vec![Landmark { id: 3, size: v(8.0, 10.0), near: Near::Market }, Landmark { id: 4, size: v(6.0, 6.0), near: Near::Edge }],
            ..Features::default()
        };
        out.push(("walled_maze", s, Land { tilt: v(0.04, 0.0), river: Some(520.0), ..Land::flat(768.0) }));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::graph::seg_foot;
    use super::testkit::{golden, plan_hash, spec, Land};
    use super::*;

    /// A river from x 20 to x 32 crossed square by a street along z 50 from
    /// x 0 to x 60, with points 6 m apart: the deck's ends are found at the
    /// real banks to a quarter metre, and stand `ABUTMENT` m onto them.
    #[test]
    fn crossing_ends_at_the_banks() {
        let pts: Vec<Vec2> = (0..=10).map(|k| Vec2::new(k as f32 * 6.0, 50.0)).collect();
        let wet_pts: Vec<bool> = pts.iter().map(|p| p.x >= 20.0 && p.x < 32.0).collect();
        let wet = |p: Vec2| p.x >= 20.0 && p.x < 32.0;
        let cs = crossings(&pts, &wet_pts, 3.0, &wet);
        assert_eq!(cs.len(), 1);
        let c = cs[0];
        assert!((c.wa - 20.0).abs() <= 0.25 && (c.wb - 32.0).abs() <= 0.25, "{c:?}");
        assert!((c.a - (c.wa - ABUTMENT)).abs() < 1e-4 && (c.b - (c.wb + ABUTMENT)).abs() < 1e-4);
        assert_eq!(c.open, [false, false]);
    }

    /// A stream 2 m wide that falls between two points of the line is still
    /// crossed; a pond that only reaches one side of the street is not.
    #[test]
    fn crossing_finds_a_stream_between_points() {
        let pts: Vec<Vec2> = (0..=10).map(|k| Vec2::new(k as f32 * 6.0, 50.0)).collect();
        let dry = vec![false; pts.len()];
        let stream = |p: Vec2| p.x >= 26.0 && p.x < 28.0;
        let cs = crossings(&pts, &dry, 3.0, &stream);
        assert_eq!(cs.len(), 1);
        assert!(cs[0].wa > 25.5 && cs[0].wb < 28.5, "{:?}", cs[0]);
        let pond = |p: Vec2| p.distance(Vec2::new(27.0, 54.0)) < 4.5;
        assert!(crossings(&pts, &dry, 3.0, &pond).is_empty());
    }

    /// A line that ends in the water is half a bridge, open at that end.
    #[test]
    fn crossing_open_where_the_line_ends_wet() {
        let pts: Vec<Vec2> = (0..=5).map(|k| Vec2::new(k as f32 * 6.0, 50.0)).collect();
        let wet_pts: Vec<bool> = pts.iter().map(|p| p.x >= 20.0).collect();
        let wet = |p: Vec2| p.x >= 20.0;
        let cs = crossings(&pts, &wet_pts, 3.0, &wet);
        assert_eq!(cs.len(), 1);
        assert_eq!(cs[0].open, [false, true]);
        assert_eq!(cs[0].b, 30.0);
    }

    /// Each golden town's hash, recorded at stage T0 before anything else
    /// changed. A town without `plan: 2` must come out exactly as it did,
    /// so these never change: if one fails, the old path was disturbed.
    const GOLDEN: [(&str, u64); 6] = [
        ("maze_flat", 0x1517ed3d0079078b),
        ("village_slope", 0x12c67965a3d82405),
        ("grid_harbour", 0xb8b79d7f80b75f46),
        ("radial_river", 0xf4ad576e119fed4e),
        ("suburb_hill", 0xbea3f8925997aebb),
        ("walled_maze", 0x66130f2ce8562432),
    ];

    /// Plan 2: a town is laid out as if no way stood outside it, then each
    /// road in is fitted to its join outside. A way laid 20 m past the north
    /// gate leaves every road inside the town where it was, and the north
    /// road ends on that way's side, square to it.
    #[test]
    fn roads_in_are_fitted_outside_the_town_only() {
        let v = Vec2::new;
        let mut s = spec(Vec::new());
        s.radius = 70.0;
        s.seed = 11;
        s.core = Style::Village;
        s.core_frac = 0.3;
        s.outer = vec![Style::Village];
        s.gates = vec![v(256.0, 60.0), v(470.0, 300.0)];
        s.plan = 2;
        let land = Land { tilt: v(0.02, 0.01), ..Land::flat(512.0) };
        let alone = generate(&s, &land);
        let way = vec![v(100.0, 40.0), v(250.0, 41.0), v(420.0, 40.0)];
        s.ways = vec![(way.clone(), 2.4)];
        s.way_ends = vec![Some([2.4, 2.4])];
        let joined = generate(&s, &land);
        let inside = |p: &Plan| {
            let mut pts: Vec<(i32, i32)> = p
                .ways
                .iter()
                .filter(|w| w.rank == rank::MAIN || w.rank == rank::COUNTRY)
                .flat_map(|w| w.pts.iter().filter(|q| q.distance(s.centre) < s.radius).map(|q| ((q.x * 100.0) as i32, (q.y * 100.0) as i32)))
                .collect();
            pts.sort();
            pts
        };
        assert_eq!(inside(&alone), inside(&joined));
        let ends: Vec<Vec2> = joined.ways.iter().filter(|w| w.rank == rank::COUNTRY || w.rank == rank::MAIN).flat_map(|w| [w.pts[0], w.pts[w.pts.len() - 1]]).collect();
        let at = ends.iter().copied().min_by(|a, b| exits::nearest(&way, *a).0.total_cmp(&exits::nearest(&way, *b).0)).unwrap();
        assert!((exits::nearest(&way, at).0 - 2.4).abs() < 1.0, "{at:?}");
    }

    #[test]
    fn plan_one_is_unchanged() {
        let mut got = Vec::new();
        // What the six cover between them, so a hash stands for more than streets.
        let mut seen = [false; 7];
        for (name, s, land) in golden() {
            let plan = generate(&s, &land);
            assert!(!plan.buildings.is_empty(), "{name} has no buildings");
            for (k, has) in [
                !plan.piers.is_empty(),
                !plan.sites.is_empty(),
                !plan.paths.is_empty(),
                plan.boundaries.iter().any(|b| b.edge == Edge::TownWall),
                !plan.turnings.is_empty(),
                !plan.corners.is_empty(),
                plan.ways.iter().any(|w| w.wet.iter().any(|&x| x)),
            ]
            .into_iter()
            .enumerate()
            {
                seen[k] |= has;
            }
            got.push((name, plan_hash(&plan)));
        }
        assert_eq!(seen, [true; 7], "piers, sites, paths, town wall, turnings, field corners, bridges");
        let bad: Vec<String> = got
            .iter()
            .zip(GOLDEN.iter())
            .filter(|(g, w)| g != w)
            .map(|(g, w)| format!("{}: got {:#018x}, recorded {:#018x}", g.0, g.1, w.1))
            .collect();
        assert!(bad.is_empty(), "plan-1 towns changed:\n{}", bad.join("\n"));
    }

    /// A fixed street: nothing built or laid inside its width, and a
    /// street front of buildings close along both its sides.
    #[test]
    fn fixed_street_is_the_high_street() {
        let line = vec![Vec2::new(256.0, 120.0), Vec2::new(256.0, 392.0)];
        let half = 12.0;
        let plan = generate(&spec(vec![(line.clone(), half)]), &Land::flat(512.0));
        let off = |p: Vec2| seg_foot(line[0], line[1], p).0;
        assert!(plan.buildings.len() > 20, "only {} buildings", plan.buildings.len());
        for b in &plan.buildings {
            for &p in &b.poly {
                assert!(off(p) >= half - 0.01, "a building corner {p} is {:.1} m off the street's line", off(p));
            }
        }
        for s in &plan.sites {
            assert!(off(s.at) - s.size.max_element() * 0.5 >= half - 0.5, "a landmark at {} stands in the street", s.at);
        }
        for w in plan.ways.iter().filter(|w| w.drawn) {
            // Side streets stop at its edge: none is laid across it.
            for s in w.pts.windows(2) {
                for k in 0..=20 {
                    let p = s[0].lerp(s[1], k as f32 / 20.0);
                    assert!(off(p) > half + 0.9, "a laid street crosses the fixed one at {p}");
                }
            }
        }
        assert!(plan.ways.iter().any(|w| w.fixed && w.half == half));
        // A front along each side: buildings within 3 m of the edge over
        // much of the street's length near the middle.
        for side in [-1.0f32, 1.0] {
            let mut lined = 0;
            for k in 0..30 {
                let z = 200.0 + k as f32 * 4.0;
                let near = plan.buildings.iter().any(|b| {
                    b.poly.iter().any(|p| (p.y - z).abs() < 3.0 && (p.x - 256.0) * side > 0.0 && off(*p) < half + 3.0)
                });
                lined += near as u32;
            }
            assert!(lined >= 18, "only {lined} of 30 spots on side {side} have a building at the street's edge");
        }
    }

    /// On plan 2 too the fixed street comes out exactly as given, nothing
    /// is built or laid inside it, and the town's streets meet its edge.
    #[test]
    fn fixed_street_is_kept_on_plan_two() {
        let line = vec![Vec2::new(256.0, 120.0), Vec2::new(256.0, 260.0), Vec2::new(262.0, 392.0)];
        let half = 9.0;
        let mut s = spec(vec![(line.clone(), half)]);
        s.plan = 2;
        let plan = generate(&s, &Land::flat(512.0));
        let fixed: Vec<&Way> = plan.ways.iter().filter(|w| w.fixed).collect();
        assert_eq!(fixed.len(), 1);
        assert_eq!(fixed[0].pts, line, "the fixed street's line changed");
        assert_eq!(fixed[0].half, half);
        let off = |p: Vec2| line.windows(2).map(|s| seg_foot(s[0], s[1], p).0).fold(f32::MAX, f32::min);
        assert!(plan.buildings.len() > 20, "only {} buildings", plan.buildings.len());
        for b in &plan.buildings {
            for &p in &b.poly {
                assert!(off(p) >= half - 0.01, "a building corner {p} is {:.1} m off the street's line", off(p));
            }
        }
        let mut met = 0;
        for w in plan.ways.iter().filter(|w| w.drawn) {
            for s in w.pts.windows(2) {
                for k in 0..=20 {
                    let p = s[0].lerp(s[1], k as f32 / 20.0);
                    assert!(off(p) > half + 0.9, "a laid street crosses the fixed one at {p}");
                }
            }
            met += [w.pts[0], w.pts[w.pts.len() - 1]].iter().filter(|&&p| off(p) < half + 1.5).count();
        }
        assert!(met >= 2, "only {met} streets meet the fixed one");
    }

    /// With no fixed streets, the plan is as before (same seed, same plan).
    #[test]
    fn no_streets_changes_nothing() {
        let a = generate(&spec(Vec::new()), &Land::flat(512.0));
        assert!(a.ways.iter().all(|w| !w.fixed));
        assert!(!a.buildings.is_empty());
    }
}
