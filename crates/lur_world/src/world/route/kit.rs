//! Route kits: a cross-section and what repeats along it.
//!
//! One kit file says how wide a line's surface is and what it is made of,
//! what rails run along it, what posts repeat, whether it rides on a deck and
//! what holds that deck up. A fence, a lane, a highway with steel guards, a
//! boardwalk and a rope span are all kits; nothing in the engine knows which
//! is which. `library/kits/*.json` holds them, loaded like every other kind.

use crate::world::material::Mat;
use crate::library::Library;
use crate::world::gen::VOXEL;
use serde::Deserialize;

/// Which side of the line a member sits on.
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Side {
    Left,
    Right,
    Both,
    Centre,
}

impl Side {
    fn read(s: &str) -> Side {
        match s {
            "left" => Side::Left,
            "right" => Side::Right,
            "centre" | "center" | "middle" => Side::Centre,
            _ => Side::Both,
        }
    }
    /// Does a signed offset across the line (positive to the left) count?
    #[inline]
    pub fn has(self, across: f32) -> bool {
        match self {
            Side::Both | Side::Centre => true,
            Side::Left => across >= 0.0,
            Side::Right => across <= 0.0,
        }
    }
}

/// What the line does to the land under it.
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Ground {
    /// Cut and fill the land to an even grade (roads, lanes).
    Grade,
    /// A free-standing deck `lift` m over whatever is below (boardwalks,
    /// skywalks); the land is left alone.
    Deck,
    /// Leave the land alone and sit the members on it (fences, kerb lines).
    Follow,
    /// Leave the land alone and draw nothing on it (a bare routed line).
    None,
    /// Hollow a passage out of the rock at the line's own height, with a
    /// floor of the surface material: a cave network, an adit, an underpass.
    Bore,
}

// ---- the file --------------------------------------------------------------

#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
pub struct KitDef {
    pub name: String,
    #[serde(default = "crate::defaults::one_u")]
    #[allow(dead_code)] // read by tools/libfmt.py
    pub version: u32,
    #[serde(default)]
    #[allow(dead_code)] // read by tools/libfmt.py
    pub introduced_by: String,
    #[serde(default)]
    #[allow(dead_code)] // read by tools/libfmt.py and people
    pub notes: String,
    #[serde(default)]
    #[allow(dead_code)] // read by tools/libfmt.py
    pub tags: Vec<String>,
    /// grade, deck, follow or none.
    #[serde(default = "grade")]
    pub ground: String,
    /// Width of the surface, metres. 0 for a bare line (a fence).
    #[serde(default)]
    pub width: f32,
    /// Surface material; none leaves the land's own.
    #[serde(default)]
    pub mat: Option<String>,
    /// Material for the last metre each side of the surface.
    #[serde(default)]
    pub shoulder: Option<String>,
    /// How far the surface's edge wanders in and out, metres: 0 a ruled
    /// edge; 0.5 to 1 a trodden path or an old bank whose verge the grass
    /// has taken back in places. The surface narrows and widens along the
    /// line by this much each side, the two sides independently.
    #[serde(default)]
    pub fray: f32,
    /// How far beside the surface a graded cut is feathered back, metres.
    #[serde(default = "crate::defaults::four")]
    pub margin: f32,
    /// Riser height, metres: a graded kit with steps is a stair. Its line
    /// hugs the ground, is cut into it rather than flying, and where it
    /// rises at least 0.3 m a metre it is laid out in straight flights of 6
    /// to 14 risers with level landings between (route::stair). 0, the
    /// default, a smooth grade that spans gaps.
    #[serde(default)]
    pub steps: f32,
    /// A stair's going (tread depth), metres. 0, the default: 0.5 m on a
    /// riser up to 0.3 m, and 0.5 to 0.75 m on a taller one, as the ground
    /// allows.
    #[serde(default)]
    pub going: f32,
    #[serde(default)]
    pub walk: Option<WalkDef>,
    /// The slab where the line flies; on a stair (`steps`), the treads. A
    /// stair's surface is often ground the mesher smooths (path dirt), which
    /// would round its risers off: give it a deck of a stone that is not.
    #[serde(default)]
    pub deck: Option<DeckDef>,
    #[serde(default)]
    pub rails: Vec<RailDef>,
    #[serde(default)]
    pub posts: Vec<PostDef>,
    #[serde(default)]
    pub piers: Option<PierDef>,
    /// A graded road's rails and posts stand only where the land beside it
    /// falls this far below the road within 8 m of its edge, metres: a
    /// guard rail along a drop, and an open verge on the flat. Left out,
    /// they run the whole way.
    #[serde(default)]
    pub guard_drop: Option<f32>,
    #[serde(default)]
    pub braces: Vec<BraceDef>,
    /// How far the deck sags at mid-span, metres (rope bridges).
    #[serde(default)]
    pub sag: f32,
    /// The sag as a share of the span, when that is more than `sag`: a long
    /// rope bridge hangs deeper than a short one.
    #[serde(default)]
    pub sag_rate: f32,
    /// Cut the line's two ends square across it. Left out, each end is
    /// rounded off, reaching up to the kit's own reach past its last point.
    #[serde(default)]
    pub square: bool,
    /// The stone a bridge of this kit has under and beside its ends, where
    /// a bank is built up to meet it; the world's own stone if left out.
    #[serde(default)]
    pub abutment: Option<String>,
    /// A piece of another kit stood across the line at each end: a rope
    /// bridge's gate, a causeway's pair of pylons.
    #[serde(default)]
    pub ends: Option<EndDef>,
    /// The kit for stretches that leave the ground; none keeps this one.
    #[serde(default)]
    pub span: Option<String>,
    /// A graded road's bridges over water: where the line crosses a river or
    /// a lake of any depth it is carried straight from bank to bank on the
    /// `span` kit, the deck no lower than the banks and its underside at
    /// least this far over the water, metres. Left out, the road stops at
    /// one bank and goes on at the other: a ford.
    #[serde(default)]
    pub over_water: Option<f32>,
    /// With `over_water`: water no deeper than this is still a ford, metres.
    #[serde(default)]
    pub ford: f32,
    /// A trail that goes down into water and comes out on the far side:
    /// nothing is graded, filled or decked in between.
    #[serde(default)]
    pub wades: bool,
    /// A stone bridge's arches and piers under the deck.
    #[serde(default)]
    pub arches: Option<ArchDef>,
    /// Structures stood along the line (statues over a bridge's piers).
    #[serde(default)]
    pub stands: Vec<StandDef>,
    /// Air carved above the surface, metres: a tunnel's headroom.
    #[serde(default)]
    pub clear: f32,
    /// How high a `deck` line rides over the ground under it, metres.
    #[serde(default = "crate::defaults::two")]
    pub lift: f32,
    /// How far a span may reach between supports before the router gives up
    /// and looks for another way round, metres.
    #[serde(default = "eighty")]
    pub max_span: f32,
}

/// A pavement each side, past a planting gap.
#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
pub struct WalkDef {
    pub width: f32,
    #[serde(default)]
    pub gap: f32,
    pub mat: String,
    /// A raised lip between the surface and the gap.
    #[serde(default)]
    pub kerb: Option<String>,
    #[serde(default = "both")]
    pub side: String,
}

/// The slab a line rides on where it leaves the ground.
#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
pub struct DeckDef {
    /// How thick the slab is under the walking surface, metres.
    #[serde(default = "quarter")]
    pub thick: f32,
    /// The top voxel of the deck (what you walk on).
    pub mat: String,
    /// The rest of the slab; the top material when left out.
    #[serde(default)]
    pub under: Option<String>,
    /// [board, gap] in metres: the top row laid as separate boards across
    /// the line with the `under` showing between them. Give the deck a
    /// `thick` of at least 0.5, so there is an under to show.
    #[serde(default)]
    pub boards: Option<[f32; 2]>,
}

/// Masonry arches under a deck: a pier every bay, down to the ground, a
/// half-ellipse between each two, and the wall over it up to the deck. The
/// bays are stretched or closed up so a whole number fits the line, and
/// posts and stands with the same `every` go with them.
#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
pub struct ArchDef {
    /// Pier to pier, middle to middle, metres. A line starts and ends in
    /// the middle of a pier.
    pub every: f32,
    /// A pier's thickness along the line, metres.
    pub pier: f32,
    /// From where the arch springs up to its top, metres.
    pub rise: f32,
    /// From the top of the arch up to the deck's surface, metres.
    pub crown: f32,
    /// How far a pier's rounded cutwater stands out past the deck's edge.
    #[serde(default)]
    pub nose: f32,
    pub mat: String,
    /// The ring of stones round each arch, standing out of the wall by a
    /// voxel or two.
    pub ring: String,
}

/// A structure stood on or beside the line, over and over.
#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
pub struct StandDef {
    pub structure: String,
    /// left or right.
    #[serde(default = "left")]
    pub side: String,
    /// Metres outward from the surface edge to its anchor.
    #[serde(default)]
    pub out: f32,
    pub every: f32,
    /// Height of its anchor over the surface, metres.
    #[serde(default)]
    pub up: f32,
}

/// What stands at each end of a line.
#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
pub struct EndDef {
    /// The kit it is drawn with; its rails are what stand across the line.
    pub kit: String,
    /// How much of the line it takes up, metres.
    #[serde(default = "half_m")]
    pub long: f32,
    /// How far in from the line's end it starts, metres. A line trimmed to a
    /// rock face (`to_rock`) counts this from the face.
    #[serde(default)]
    pub inset: f32,
}

/// A member running the whole length: a guard rail, a kerb, a rope.
#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
pub struct RailDef {
    #[serde(default = "both")]
    pub side: String,
    /// Metres outward from the surface edge; negative pulls it in.
    #[serde(default)]
    pub out: f32,
    /// Height above the surface, metres.
    pub from: f32,
    pub to: f32,
    #[serde(default = "quarter")]
    pub thick: f32,
    pub mat: String,
    /// 0 for a smooth bar. Above 0 the rail is a heap of stones: laid in
    /// courses of separate stones, narrowing upward, its top ragged by up to
    /// this fraction of its height; a field wall rather than a kerb.
    #[serde(default)]
    pub rubble: f32,
    /// A second stone, every other one or so, for a rubble rail.
    #[serde(default)]
    pub mat2: Option<String>,
}

/// A member repeated along the line: a fence post, a lamp, a pier cap.
#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
pub struct PostDef {
    #[serde(default = "both")]
    pub side: String,
    #[serde(default)]
    pub out: f32,
    /// Metres between them, measured along the whole route.
    pub every: f32,
    /// Along, up, across: metres.
    pub size: [f32; 3],
    /// Metres along the route before the first one.
    #[serde(default)]
    pub phase: f32,
    /// Height above the surface the post starts at.
    #[serde(default)]
    pub base: f32,
    pub mat: String,
}

/// A strut repeated along the line, running across it on a slant: a knee
/// brace under a platform from the deck's edge in to the trunk. Its ends are
/// [across, up] in metres, across measured left of the line as for a rail
/// (`side: "right"` and `"both"` mirror it), up from the deck surface.
#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
pub struct BraceDef {
    #[serde(default = "both")]
    pub side: String,
    pub every: f32,
    #[serde(default)]
    pub phase: f32,
    pub from: [f32; 2],
    pub to: [f32; 2],
    #[serde(default = "quarter")]
    pub thick: f32,
    pub mat: String,
}

/// What holds a deck up where it stands clear of the ground.
#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
pub struct PierDef {
    pub every: f32,
    pub radius: f32,
    pub mat: String,
    /// Only where the deck stands at least this far above the ground.
    #[serde(default = "crate::defaults::one")]
    pub min_drop: f32,
}

fn eighty() -> f32 {
    80.0
}
fn left() -> String {
    "left".into()
}
fn half_m() -> f32 {
    0.5
}
fn quarter() -> f32 {
    0.25
}
fn grade() -> String {
    "grade".into()
}
fn both() -> String {
    "both".into()
}

// ---- the kit as the generator uses it --------------------------------------

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Rail {
    pub side: Side,
    pub out: f32,
    pub from: f32,
    pub to: f32,
    pub thick: f32,
    pub mat: Mat,
    pub rubble: f32,
    pub mat2: Mat,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Post {
    pub side: Side,
    pub out: f32,
    pub every: f32,
    pub along: f32,
    pub up: f32,
    pub across: f32,
    pub phase: f32,
    pub base: f32,
    pub mat: Mat,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Brace {
    pub side: Side,
    pub every: f32,
    pub phase: f32,
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub thick: f32,
    pub mat: Mat,
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Piers {
    pub every: f32,
    pub radius: f32,
    pub mat: Mat,
    pub min_drop: f32,
}

/// `ArchDef`, its materials resolved.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Arches {
    pub every: f32,
    pub pier: f32,
    pub rise: f32,
    pub crown: f32,
    pub nose: f32,
    pub mat: Mat,
    pub ring: Mat,
}

/// How deep under its deck an arched bridge's piers may go, metres.
const PIER_DEEP: f32 = 30.0;

impl Arches {
    /// The stone `up` m over the surface (negative: under it), `a` m out
    /// from the middle of a deck `half` m wide each side and `s` m along.
    fn voxel(&self, half: f32, a: f32, up: f32, s: f32) -> Option<Mat> {
        if up > 0.0 {
            return None;
        }
        // From the nearest pier's middle.
        let u = s.rem_euclid(self.every);
        let u = u.min(self.every - u);
        let p = self.pier * 0.5;
        if u <= p {
            // The pier, a metre wider than the wall each side, and the
            // cutwater rounding out of it, drawn in toward its cap.
            if a <= half + 1.0 && up < -0.5 {
                return Some(self.mat);
            }
            let head = ((-self.crown - up) / self.rise).clamp(0.0, 1.0).sqrt();
            let round = (1.0 - (u / p) * (u / p)).max(0.0).sqrt();
            return (a <= half + 1.0 + (self.nose - 1.0).max(0.0) * round * head && up < -self.crown).then_some(self.mat);
        }
        let w = self.every * 0.5 - p;
        let x = self.every * 0.5 - u;
        let spring = -self.crown - self.rise;
        let top = |grow: f32| {
            let q = x / (w + grow);
            if q >= 1.0 { f32::MIN } else { spring + (self.rise + grow) * (1.0 - q * q).sqrt() }
        };
        if up < spring || up < top(0.0) {
            return None;
        }
        if up < top(0.5) {
            return (a <= half + 0.5).then_some(self.ring);
        }
        (a <= half).then_some(self.mat)
    }
}

/// `StandDef`, its structure found.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Stand {
    pub def: usize,
    pub left: bool,
    pub out: f32,
    pub every: f32,
    pub up: f32,
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Walk {
    pub width: f32,
    pub gap: f32,
    pub mat: Mat,
    pub kerb: Mat,
    pub side: Side,
}

/// A kit with every name resolved to a material id, and its bounds worked out
/// once so the chunk generator can skip a column cheaply.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Kit {
    #[allow(dead_code)] // for messages and tools
    pub name: String,
    pub ground: Ground,
    /// Half the surface width.
    pub half: f32,
    pub mat: Mat,
    pub shoulder: Mat,
    /// How far the surface's edge wanders, metres (`KitDef::fray`).
    pub fray: f32,
    /// A bored passage's lining: one voxel of this round its walls and
    /// roof (the kit's `shoulder`, when it names one), so a gallery through
    /// glacier ice is ice inside whatever the column holds; 0 for none.
    pub lining: Mat,
    pub margin: f32,
    pub steps: f32,
    /// A stair's going, metres (0: `route::stair::default_going`).
    pub going: f32,
    pub walk: Option<Walk>,
    pub deck_thick: f32,
    pub deck_mat: Mat,
    pub deck_under: Mat,
    /// The deck's boards and the gaps between them, metres (0: one slab).
    pub boards: [f32; 2],
    pub rails: Vec<Rail>,
    pub posts: Vec<Post>,
    pub braces: Vec<Brace>,
    pub piers: Option<Piers>,
    pub sag: f32,
    pub sag_rate: f32,
    /// The line's two ends are cut square across it.
    pub square: bool,
    /// What faces the banks at a bridge's ends (0: stone).
    pub abutment: Mat,
    /// What stands at each end: a kit's index, how long and how far in.
    pub ends: Option<(usize, f32, f32)>,
    /// Index into the world's kit list for airborne stretches.
    pub span: Option<usize>,
    /// Bridges over water, and the clearance under them (`KitDef::over_water`).
    pub over_water: Option<f32>,
    pub ford: f32,
    pub wades: bool,
    /// `KitDef::guard_drop`, and the kit without its rails and posts.
    pub guard: Option<(f32, usize)>,
    pub arches: Option<Arches>,
    pub stands: Vec<Stand>,
    pub clear: f32,
    pub lift: f32,
    pub max_span: f32,
    /// Widest the kit reaches either side of the line, metres.
    pub reach: f32,
    /// Highest a member stands above the surface, metres.
    pub rise: f32,
    /// How far the kit reaches below the surface, metres.
    pub drop: f32,
}

impl Kit {
    /// Resolve a kit file's names. Unknown materials are reported and skipped.
    pub fn build(def: &KitDef, lib: &Library, warn: &mut dyn FnMut(String)) -> Kit {
        let mut missing: Vec<String> = Vec::new();
        let mut missing_stands: Vec<String> = Vec::new();
        let mut mat = |n: &str| -> Mat {
            lib.material(n).unwrap_or_else(|| {
                missing.push(n.to_string());
                0
            })
        };
        let half = def.width * 0.5;
        let surface = def.mat.as_deref().map_or(0, &mut mat);
        let rails: Vec<Rail> = def
            .rails
            .iter()
            .map(|r| Rail {
                side: Side::read(&r.side),
                out: r.out,
                from: r.from,
                to: r.to,
                thick: r.thick.max(0.25),
                mat: mat(&r.mat),
                rubble: r.rubble,
                mat2: r.mat2.as_deref().map_or(0, &mut mat),
            })
            .collect();
        let posts: Vec<Post> = def
            .posts
            .iter()
            .map(|p| Post {
                side: Side::read(&p.side),
                out: p.out,
                every: p.every.max(0.5),
                along: p.size[0].max(0.25),
                up: p.size[1].max(0.25),
                across: p.size[2].max(0.25),
                phase: p.phase,
                base: p.base,
                mat: mat(&p.mat),
            })
            .collect();
        let braces: Vec<Brace> = def
            .braces
            .iter()
            .map(|b| Brace {
                side: Side::read(&b.side),
                every: b.every.max(0.5),
                phase: b.phase,
                from: b.from,
                to: b.to,
                thick: b.thick.max(0.25),
                mat: mat(&b.mat),
            })
            .collect();
        let shoulder = def.shoulder.as_deref().map_or(surface, &mut mat);
        let walk = def.walk.as_ref().map(|w| Walk {
            width: w.width,
            gap: w.gap,
            mat: mat(&w.mat),
            kerb: w.kerb.as_deref().map_or(0, &mut mat),
            side: Side::read(&w.side),
        });
        let (deck_thick, deck_mat, deck_under) = match &def.deck {
            Some(d) => {
                let top = mat(&d.mat);
                (d.thick.max(0.25), top, d.under.as_deref().map_or(top, &mut mat))
            }
            // A line with no deck of its own still needs one where it flies.
            None => (0.5, surface, surface),
        };
        let piers = def.piers.as_ref().map(|p| Piers {
            every: p.every.max(1.0),
            radius: p.radius,
            mat: mat(&p.mat),
            min_drop: p.min_drop,
        });
        let lining = if def.ground == "bore" { def.shoulder.as_deref().map_or(0, &mut mat) } else { 0 };
        let abutment = def.abutment.as_deref().map_or(0, &mut mat);
        let arches = def.arches.as_ref().map(|a| Arches {
            every: a.every.max(2.0),
            pier: a.pier.max(0.5),
            rise: a.rise.max(0.25),
            crown: a.crown.max(0.5),
            nose: a.nose,
            mat: mat(&a.mat),
            ring: mat(&a.ring),
        });
        let mut stands = Vec::new();
        for s in &def.stands {
            match lib.structures.iter().position(|d| d.name == s.structure) {
                Some(d) => stands.push(Stand { def: d, left: s.side != "right", out: s.out, every: s.every.max(1.0), up: s.up }),
                None => missing_stands.push(s.structure.clone()),
            }
        }
        drop(mat);
        for n in missing {
            warn(format!("kit {}: unknown material {n}", def.name));
        }
        for n in missing_stands {
            warn(format!("kit {}: unknown structure {n}", def.name));
        }
        let ground = match def.ground.as_str() {
            "deck" => Ground::Deck,
            "follow" => Ground::Follow,
            "none" => Ground::None,
            "bore" => Ground::Bore,
            "grade" => Ground::Grade,
            other => {
                warn(format!("kit {}: unknown ground {other}, taking grade", def.name));
                Ground::Grade
            }
        };
        // How far out and how high anything reaches.
        let mut reach: f32 = half + walk.map_or(0.0, |w| w.gap + w.width);
        let mut rise: f32 = 0.0;
        for r in &rails {
            reach = reach.max(half + r.out + r.thick);
            // A thin rail is drawn a voxel tall about its middle (`voxel`).
            rise = rise.max(r.to).max((r.from + r.to) * 0.5 + 0.125);
        }
        for p in &posts {
            reach = reach.max(half + p.out + p.across);
            rise = rise.max(p.base + p.up);
        }
        if let Some(p) = &def.piers {
            reach = reach.max(p.radius);
        }
        let mut drop = deck_thick;
        if let Some(a) = &arches {
            reach = reach.max(half + 1.0 + a.nose);
            drop = PIER_DEEP;
        }
        for b in &braces {
            reach = reach.max(b.from[0].abs().max(b.to[0].abs()) + b.thick);
            rise = rise.max(b.from[1].max(b.to[1]) + b.thick);
            drop = drop.max(-(b.from[1].min(b.to[1])) + b.thick);
        }
        Kit {
            name: def.name.clone(),
            ground,
            half,
            mat: surface,
            shoulder,
            fray: def.fray.max(0.0),
            lining,
            margin: def.margin,
            steps: def.steps,
            going: def.going,
            walk,
            deck_thick,
            deck_mat,
            deck_under,
            boards: def.deck.as_ref().and_then(|d| d.boards).map_or([0.0; 2], |b| [b[0].max(0.25), b[1].max(0.0)]),
            rails,
            posts,
            braces,
            piers,
            sag: def.sag,
            sag_rate: def.sag_rate,
            square: def.square,
            abutment,
            ends: None,
            span: None,
            over_water: def.over_water,
            ford: def.ford,
            wades: def.wades,
            guard: None,
            arches,
            stands,
            clear: def.clear,
            lift: def.lift,
            max_span: def.max_span,
            reach: reach + 0.3,
            rise,
            drop,
        }
    }

    /// This kit with its arches, and what repeats with them, closed up or
    /// stretched so a whole number of bays fits a line `length` m long.
    pub fn fitted(&self, length: f32) -> Kit {
        let mut k = self.clone();
        if let Some(a) = k.arches.as_mut() {
            let bay = a.every;
            let every = length / (length / bay).round().max(1.0);
            a.every = every;
            for e in k.posts.iter_mut().map(|p| &mut p.every).chain(k.stands.iter_mut().map(|s| &mut s.every)) {
                if (*e - bay).abs() < 0.01 {
                    *e = every;
                }
            }
        }
        k
    }

    /// A stair cut into rock (Jokulgil's carved steps) or a kit with
    /// headroom of its own (a tunnel): it may cut deeper than
    /// `stair::CUT_LIMIT`, and its headroom is cut through whatever stands
    /// over it, as a notch in a cliff.
    pub fn cuts_deep(&self) -> bool {
        self.name == "carved_steps" || self.clear > 0.0
    }

    /// The material at a point in the kit's own frame, or none for air.
    /// `across` is metres left of the line (negative to the right), `up`
    /// metres above its surface and `s` metres along the whole route.
    /// `decked` says the surface is a deck in the air rather than graded land.
    pub fn voxel(&self, across: f32, up: f32, s: f32, decked: bool) -> Option<Mat> {
        let a = across.abs();
        // A bored passage: a floor under the hollow, and with a lining one
        // voxel of it round the walls and the roof.
        if self.ground == Ground::Bore {
            if a <= self.half && up <= 0.0 && up > -self.deck_thick {
                return (self.mat != 0).then_some(self.mat);
            }
            if self.lining != 0 && up > 0.0 {
                let wall = a > self.half && a <= self.half + VOXEL && up < self.clear + VOXEL;
                let roof = a <= self.half + VOXEL && up >= self.clear && up < self.clear + VOXEL;
                if wall || roof {
                    return Some(self.lining);
                }
            }
            return None;
        }
        // The deck slab. Graded land already holds the surface, so only a
        // flying stretch fills it in.
        if decked && a <= self.half && up <= 0.0 && up > -self.deck_thick {
            let gap = self.boards[1] > 0.0 && s.rem_euclid(self.boards[0] + self.boards[1]) >= self.boards[0];
            if up > -0.25 && gap {
                return None;
            }
            return Some(if up > if gap { -0.25 } else { -0.3 } { self.deck_mat } else { self.deck_under });
        }
        if let Some(m) = self.arches.filter(|_| decked).and_then(|r| r.voxel(self.half, a, up, s)) {
            return Some(m);
        }
        // Pavements and their kerb.
        if let Some(w) = self.walk {
            if w.side.has(across) {
                if w.kerb != 0 && a >= self.half && a < self.half + w.gap.min(0.5).max(0.25) && up < 0.2 && up >= -0.25 {
                    return Some(w.kerb);
                }
                if a >= self.half + w.gap && a <= self.half + w.gap + w.width && up < 0.15 && up >= -0.25 {
                    return Some(w.mat);
                }
            }
        }
        for r in &self.rails {
            // A rail less than a voxel tall takes the one voxel row nearest
            // its middle: tested as it stands, a 0.2 m band misses every
            // voxel centre on level ground at some heights and the whole
            // rail is gone.
            let (from, to) = if r.to - r.from < VOXEL {
                let mid = (r.from + r.to) * 0.5;
                (mid - VOXEL * 0.5, mid + VOXEL * 0.5)
            } else {
                (r.from, r.to)
            };
            if !r.side.has(across) || up < from || up >= to {
                continue;
            }
            let (lo, hi) = band(self.half, r.out, r.thick, r.side);
            if r.rubble > 0.0 {
                if let Some(m) = rubble(r, a - lo, hi - lo, up, s) {
                    return Some(m);
                }
                continue;
            }
            if a >= lo && a < hi {
                return Some(r.mat);
            }
        }
        for p in &self.posts {
            if !p.side.has(across) || up < p.base || up >= p.base + p.up {
                continue;
            }
            let (lo, hi) = band(self.half, p.out, p.across, p.side);
            if a < lo || a >= hi {
                continue;
            }
            if (s - p.phase).rem_euclid(p.every) < p.along {
                return Some(p.mat);
            }
        }
        for b in &self.braces {
            if (s - b.phase).rem_euclid(b.every) >= b.thick {
                continue;
            }
            // Mirrored to the right for a right-hand or two-sided strut.
            let sides: &[f32] = match b.side {
                Side::Left | Side::Centre => &[1.0],
                Side::Right => &[-1.0],
                Side::Both => &[1.0, -1.0],
            };
            for &m in sides {
                let (ax, ay) = (b.from[0] * m, b.from[1]);
                let (bx, by) = (b.to[0] * m, b.to[1]);
                let (dx, dy) = (bx - ax, by - ay);
                let t = (((across - ax) * dx + (up - ay) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
                let (qx, qy) = (ax + dx * t - across, ay + dy * t - up);
                if qx * qx + qy * qy < b.thick * b.thick * 0.25 {
                    return Some(b.mat);
                }
            }
        }
        None
    }
}

/// A heaped stone rail at `x` m into its band (of width `w`), `up` m above
/// the ground and `s` m along: which stone is there, if any. Stones are laid
/// in courses about 0.3 m high, each 0.4 to 0.9 m long and offset from the
/// course below; each has its own width and top, and the whole narrows
/// toward the top, so it reads as a pile and not a bar.
fn rubble(r: &Rail, x: f32, w: f32, up: f32, s: f32) -> Option<Mat> {
    use crate::world::noise::{hash32, unit};
    let tall = r.to - r.from;
    let rel = ((up - r.from) / tall.max(0.1)).clamp(0.0, 1.0);
    let course = ((up - r.from) / 0.3).floor() as i32;
    let shift = unit(hash32(course as u32 ^ 0x51ab)) * 0.9;
    let len = 0.5;
    let k = ((s + shift) / len).floor() as i32;
    let h = hash32((k as u32).wrapping_mul(0x9e37_79b9) ^ (course as u32).wrapping_mul(0x85eb_ca6b));
    // The stone's top: the courses stop short in places along the wall.
    let along_top = r.to - r.rubble * tall * unit(hash32((((s + 0.3) / 1.4).floor() as i32) as u32 ^ 0x7f4a));
    if up >= along_top {
        return None;
    }
    // Battered: full width at the foot, about two thirds at the top, and
    // each stone bulging or sitting back a little.
    // A centred rail's band is half its width (the other half is the
    // mirror across the line).
    let width = if r.side == Side::Centre { w * 2.0 } else { w };
    let half = width * 0.5 * (1.0 - 0.38 * rel) * (0.82 + 0.3 * unit(h >> 3));
    let off = (unit(h >> 9) - 0.5) * 0.12 * width;
    let centre = if r.side == Side::Centre { 0.0 } else { w * 0.5 };
    if (x - centre - off).abs() > half {
        return None;
    }
    Some(if r.mat2 != 0 && unit(h >> 17) < 0.4 { r.mat2 } else { r.mat })
}

/// Where a member sits across the line: a centred one straddles it, the rest
/// stand `out` m beyond the surface edge.
fn band(half: f32, out: f32, thick: f32, side: Side) -> (f32, f32) {
    if side == Side::Centre {
        (0.0, thick * 0.5)
    } else {
        let lo = (half + out).max(0.0);
        (lo, lo + thick)
    }
}
