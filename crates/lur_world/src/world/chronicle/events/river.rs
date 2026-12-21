use crate::world::fields::Water;
use crate::world::material::Mat;
use crate::util::FxHashMap as HashMap;
use crate::world::chronicle::geom::{each_near, nearest_along};
use crate::world::chronicle::{EventCtx, Process};
use crate::world::falls::{joins, past_lip, Fall, FALL_MIN, HOLD};
use crate::world::fields::{Fields, Pos, Wet};
use crate::world::noise::perlin2;
use glam::{Vec2, Vec3};
use serde::Deserialize;

/// A river carved along `path` to the sea: a channel whose bed falls steadily
/// toward the mouth, banks sloping back to the ground, water in the middle.
#[derive(Deserialize, Debug)]
pub struct River {
    name: String,
    path: Vec<Pos>,
    width: f32,
    depth: f32,
    /// The river bed under the water.
    bed: crate::library::MatName,
    /// Mud or sand along the waterline: the shallow edges of the bed and a
    /// ragged strip of bank above the water. Without it the bed material
    /// runs to the edge and the bank keeps its biome's ground.
    #[serde(default)]
    bank: Option<crate::library::MatName>,
    #[serde(default = "crate::defaults::meander")]
    meander: f32,
    /// The deepest the bed may be carved, metres under the sea. The bed must
    /// fall a little at every step, which across flat country (a delta) adds
    /// up to a gorge; this stops it. None: no limit. Negative holds the bed
    /// that far above the sea, also when the river settles: a river leaving
    /// over the map's edge at its neighbour's level.
    #[serde(default)]
    floor: Option<f32>,
    /// Metres over which the river grows from a trickle to its full width
    /// and depth. 0, the default, starts it full-grown, which reads as a
    /// river from nowhere unless it runs out of a lake: give one that rises
    /// at a spring 150 to 300.
    #[serde(default)]
    rise: f32,
    /// The river comes in from beyond the world: carry it back from its
    /// first point to the nearest edge, so it does not begin a few metres
    /// inside the map.
    #[serde(default)]
    from_edge: bool,
    /// Bend the path into a smooth curve through its points before anything
    /// else. A path of found points (a `drainage` river's) is otherwise a row
    /// of straight stretches with a corner at each one.
    #[serde(default)]
    curve: bool,
}

/// A carved river, kept so later events (avulsion, the final settle) know it.
#[derive(Clone)]
pub struct RiverRec {
    pub line: Vec<Vec2>,
    pub width: f32,
    pub depth: f32,
    pub bed: Mat,
    /// Waterline material, 0 for none.
    pub bank: Mat,
    pub seed: u32,
    /// Deepest bed under the sea (`River::floor`).
    pub floor: Option<f32>,
    /// Water this deep in the middle instead of `mid_depth`'s swimmable
    /// 1.4 m or more: a wide knee-deep riffle over cobbles
    /// (`Watercourse::shallow`).
    pub shallow: Option<f32>,
}

/// Every river so far, by name.
#[derive(Default)]
pub struct Rivers(pub HashMap<String, RiverRec>);

impl Process for River {
    fn apply(&self, cx: &mut EventCtx) -> Result<String, String> {
        let River { name, path, width, depth, bed, bank, meander, floor, rise, from_edge, curve, .. } = self;
        let line = cx.line(path, *curve, *meander)?;
        let bed_m = cx.mat(bed)?;
        let bank_m = bank.as_ref().map(|b| cx.mat(b)).transpose()?.unwrap_or(0);
        let line = if *from_edge { to_edge(&cx.f, &line) } else { line };
        let k = head(cx, name, &line, *width, *depth, bed_m, bank_m, *floor, *rise);
        let line = line[k..].to_vec();
        carve(cx, &line, *width, *depth, bed_m, *floor);
        let len = line.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>();
        let seed = cx.seed;
        cx.state.get::<Rivers>().0.insert(name.clone(), RiverRec { line, width: *width, depth: *depth, bed: bed_m, bank: bank_m, seed, floor: *floor, shallow: None });
        Ok(format!("{name}: {len:.0} m long, {width} m wide"))
    }
}

/// Cut a channel along a line: the bed falls steadily toward the mouth and the
/// banks slope back to the ground. This is the river as later events see it
/// (a village sits beside it, a flood breaks out of it); `settle_rivers`
/// gives it its final shape and its water after every event.
pub fn carve(cx: &mut EventCtx, line: &[Vec2], width: f32, depth: f32, bed_m: Mat, floor: Option<f32>) {
    let cause = cx.cause;
    let f = &mut cx.f;
    if line.len() < 2 {
        return;
    }
    // Bed height along the line, never rising downstream.
    let mut bed: Vec<f32> = line.iter().map(|p| f.height(p.x, p.y) - depth).collect();
    for k in 1..bed.len() {
        bed[k] = bed[k].min(bed[k - 1] - 0.015);
    }
    if let Some(fl) = floor {
        let lowest = f.sea - fl;
        for b in bed.iter_mut() {
            *b = b.max(lowest);
        }
    }
    let reach = width * 3.0;
    let n = f.n;
    let mut best = vec![(f32::MAX, 0.0f32); 0];
    best.resize(n * n, (f32::MAX, 0.0));
    let mut touched = Vec::new();
    for (k, p) in line.iter().enumerate() {
        each_near(f, *p, reach, |_f: &mut Fields, i, d, _| {
            if best[i].0 == f32::MAX {
                touched.push(i);
            }
            if d < best[i].0 {
                best[i] = (d, bed[k]);
            }
        });
    }
    let half = width * 0.5;
    // Cells the channel takes from dry land, or cuts deep into: whatever
    // stood on them is swept away (`sweep`).
    let (mut taken, mut flooded) = (Vec::new(), Vec::new());
    for i in touched {
        let (d, b) = best[i];
        let (was_open, was_h) = (f.water[i] == Water::Open, f.h[i]);
        let target = if d < half { b } else { b + (d - half) * 0.5 };
        if target < f.h[i] {
            f.h[i] = target;
            f.cause[i] = cause;
        }
        if d < half {
            f.water[i] = Water::Open;
            f.surface[i] = bed_m;
        }
        if !was_open && d < half {
            flooded.push(i);
        }
        if (!was_open && d < half) || was_h - f.h[i] > SWEEP_CUT {
            taken.push(i);
        }
    }
    sweep(cx, &taken);
    cut_streets(cx, &flooded);
}

/// How deep a channel must cut into a cell to undermine what stands on it,
/// metres.
const SWEEP_CUT: f32 = 1.0;

/// Placed structures a river took away: a channel carved after them (an
/// `avulsion` through a town built on the old course) ran where they stood.
/// Indices into `EventCtx::placed`, taken out after the last event
/// (`remove_swept`), so the events between keep their indices.
#[derive(Default)]
pub struct Swept(pub Vec<usize>);
impl crate::world::chronicle::EventState for Swept {}

/// Mark every structure standing on `cells` as swept away: one levelled on
/// the ground. Things seated on water or a bank (`base`: piers, bridges,
/// wrecks) were built for it, and boulders and logs (not levelled) lie in a
/// river as well as beside it.
fn sweep(cx: &mut EventCtx, cells: &[usize]) {
    if cells.is_empty() || cx.placed.is_empty() {
        return;
    }
    let set: std::collections::HashSet<usize> = cells.iter().copied().collect();
    const V: f32 = crate::world::gen::VOXEL;
    let mut hit = Vec::new();
    for (k, p) in cx.placed.iter().enumerate() {
        let Some(d) = cx.lib.structures.get(p.def) else { continue };
        if d.base.is_some() || !d.level {
            continue;
        }
        let (x0, z0, x1, z1) = p.footprint(&cx.shapes);
        let (lo, hi) = (Vec2::new(x0 as f32, z0 as f32) * V, Vec2::new(x1 as f32, z1 as f32) * V);
        let mut on = false;
        let mut z = lo.y.floor();
        'cells: while z < hi.y {
            let mut x = lo.x.floor();
            while x < hi.x {
                let q = Vec2::new(x + 0.5, z + 0.5);
                if q.x >= 0.0 && q.y >= 0.0 && q.x < cx.f.size && q.y < cx.f.size && set.contains(&cx.f.idx(q.x, q.y)) {
                    on = true;
                    break 'cells;
                }
                x += 1.0;
            }
            z += 1.0;
        }
        if on {
            hit.push(k);
        }
    }
    let swept = &mut cx.state.get::<Swept>().0;
    for k in hit {
        if !swept.contains(&k) {
            swept.push(k);
        }
    }
}

/// Cut the town streets a channel now runs across: each street segment is
/// split where its carriageway is over the new water (`cells`), the pieces
/// left on either bank ending square, and a junction pad in the water goes.
/// The towns' records (crossing.rs) are cut the same way, so the water audit
/// measures the streets that are left. A street laid over the water on
/// purpose is a deck, which is not a street and is left alone.
fn cut_streets(cx: &mut EventCtx, cells: &[usize]) {
    if cells.is_empty() {
        return;
    }
    let set: std::collections::HashSet<usize> = cells.iter().copied().collect();
    let f = &cx.f;
    let wet = |p: Vec2| p.x >= 0.0 && p.y >= 0.0 && p.x < f.size && p.y < f.size && set.contains(&f.idx(p.x, p.y));
    // Whether a street `half` wide is over the water at `p`, heading `dir`.
    let over = |p: Vec2, dir: Vec2, half: f32| {
        let side = Vec2::new(-dir.y, dir.x);
        wet(p) || wet(p + side * half) || wet(p - side * half)
    };
    // The dry runs of a..b as fractions along it, each at least a metre long.
    let runs = |a: Vec2, b: Vec2, half: f32| -> Option<Vec<(f32, f32)>> {
        let len = a.distance(b);
        let dir = (b - a).normalize_or_zero();
        let steps = (len / 0.5).ceil().max(1.0) as usize;
        let dry: Vec<bool> = (0..=steps).map(|k| !over(a.lerp(b, k as f32 / steps as f32), dir, half)).collect();
        if dry.iter().all(|&d| d) {
            return None;
        }
        let mut out = Vec::new();
        let mut from: Option<usize> = None;
        for (k, &d) in dry.iter().enumerate() {
            match (d, from) {
                (true, None) => from = Some(k),
                (false, Some(s)) => {
                    out.push((s as f32 / steps as f32, (k - 1) as f32 / steps as f32));
                    from = None;
                }
                _ => {}
            }
        }
        if let Some(s) = from {
            out.push((s as f32 / steps as f32, 1.0));
        }
        out.retain(|(t0, t1)| (t1 - t0) * len >= 1.0);
        Some(out)
    };
    let mut cut = 0;
    let city = cx.state.get::<crate::world::city::City>();
    let mut streets = Vec::with_capacity(city.streets.len());
    for s in city.streets.drain(..) {
        let Some(pieces) = runs(s.a, s.b, s.half.max(s.half_b)) else {
            streets.push(s);
            continue;
        };
        cut += 1;
        for (t0, t1) in pieces {
            let (h0, h1) = (s.half + (s.half_b - s.half) * t0, s.half + (s.half_b - s.half) * t1);
            let (w0, w1) = (s.walk + (s.walk_b - s.walk) * t0, s.walk + (s.walk_b - s.walk) * t1);
            streets.push(crate::world::city::Street {
                a: s.a.lerp(s.b, t0),
                b: s.a.lerp(s.b, t1),
                half: h0,
                half_b: h1,
                walk: w0,
                walk_b: w1,
                square_a: if t0 > 0.0 { true } else { s.square_a },
                square_b: if t1 < 1.0 { true } else { s.square_b },
                strip: s.strip,
                mat: s.mat,
            });
        }
    }
    city.streets = streets;
    city.pads.retain(|p| !wet(p.at));
    if cut > 0 {
        city.index();
    }
    for t in &mut cx.state.get::<crate::world::crossing::Crossings>().towns {
        let mut streets = Vec::new();
        let mut ranks = Vec::new();
        for (k, (pts, half)) in t.streets.drain(..).enumerate() {
            let rank = t.ranks.get(k).copied().unwrap_or(0);
            let mut piece: Vec<Vec2> = Vec::new();
            let mut flush = |piece: &mut Vec<Vec2>| {
                if piece.len() >= 2 {
                    streets.push((std::mem::take(piece), half));
                    ranks.push(rank);
                }
                piece.clear();
            };
            for w in pts.windows(2) {
                match runs(w[0], w[1], half) {
                    None => {
                        if piece.is_empty() {
                            piece.push(w[0]);
                        }
                        piece.push(w[1]);
                    }
                    Some(rs) => {
                        for (t0, t1) in rs {
                            if t0 > 0.0 {
                                flush(&mut piece);
                            }
                            if piece.is_empty() {
                                piece.push(w[0].lerp(w[1], t0));
                            }
                            piece.push(w[0].lerp(w[1], t1));
                        }
                        if !piece.is_empty() && piece.last().is_some_and(|p| p.distance(w[1]) > 0.01) {
                            flush(&mut piece);
                        }
                    }
                }
            }
            flush(&mut piece);
        }
        t.streets = streets;
        t.ranks = ranks;
    }
}

/// After the last event: take out the structures a river swept away
/// (`Swept`), renumbering what stands only some of the time. Returns a line
/// for the build log, or none.
pub fn remove_swept(cx: &mut EventCtx) -> Option<String> {
    let swept = cx.state.take::<Swept>().0;
    if swept.is_empty() {
        return None;
    }
    const V: f32 = crate::world::gen::VOXEL;
    let mut gone = vec![false; cx.placed.len()];
    let mut names = Vec::new();
    let mut boxes = Vec::new();
    for &k in &swept {
        let Some(p) = cx.placed.get(k) else { continue };
        gone[k] = true;
        let (x0, z0, x1, z1) = p.footprint(&cx.shapes);
        boxes.push((Vec2::new(x0 as f32, z0 as f32) * V, Vec2::new(x1 as f32, z1 as f32) * V));
        let name = cx.lib.structures.get(p.def).map_or("a structure", |d| d.name.as_str());
        names.push(format!("{name} at {:.0},{:.0}", p.origin[0] as f32 * V, p.origin[2] as f32 * V));
    }
    let mut new_index = vec![usize::MAX; gone.len()];
    let mut next = 0;
    for (k, g) in gone.iter().enumerate() {
        if !g {
            new_index[k] = next;
            next += 1;
        }
    }
    let mut k = 0;
    cx.placed.retain(|_| {
        let keep = !gone[k];
        k += 1;
        keep
    });
    cx.when.retain_mut(|(i, _)| {
        let to = new_index[*i as usize];
        *i = to as u32;
        to != usize::MAX
    });
    // The towns' records lose the houses too, so the water audit
    // (crossing.rs) measures what still stands.
    for t in &mut cx.state.get::<crate::world::crossing::Crossings>().towns {
        t.buildings.retain(|poly| {
            let c = poly.iter().copied().sum::<Vec2>() / poly.len().max(1) as f32;
            !boxes.iter().any(|(lo, hi)| c.cmpge(*lo).all() && c.cmple(*hi).all())
        });
    }
    Some(format!("  river swept away {} structures: {}", names.len(), names.join(", ")))
}

/// A line carried back from its first point to the nearest edge of the world
/// and a little past it.
pub fn to_edge(f: &Fields, line: &[Vec2]) -> Vec<Vec2> {
    let Some(&p) = line.first() else {
        return line.to_vec();
    };
    let out = [Vec2::new(-6.0, p.y), Vec2::new(f.size + 6.0, p.y), Vec2::new(p.x, -6.0), Vec2::new(p.x, f.size + 6.0)];
    let far = out.into_iter().min_by(|a, b| a.distance(p).partial_cmp(&b.distance(p)).unwrap()).unwrap();
    let steps = (far.distance(p) / 3.0).ceil().max(1.0) as usize;
    let mut v: Vec<Vec2> = (0..steps).map(|s| far.lerp(p, s as f32 / steps as f32)).collect();
    v.extend_from_slice(line);
    v
}

/// The head of a river that rises on the map: its first `rise` metres cut in
/// three stretches, each wider and deeper than the last, so it starts as a
/// trickle and is a river by the end of them. Returns where along `line` the
/// full-grown river takes over (0 with no `rise`).
#[allow(clippy::too_many_arguments)]
pub fn head(cx: &mut EventCtx, name: &str, line: &[Vec2], width: f32, depth: f32, bed: Mat, bank: Mat, floor: Option<f32>, rise: f32) -> usize {
    if rise <= 0.0 || line.len() < 12 {
        return 0;
    }
    let total: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
    let rise = rise.min(total * 0.45);
    let at = |metres: f32| -> usize {
        let mut left = metres;
        for (k, w) in line.windows(2).enumerate() {
            left -= w[0].distance(w[1]);
            if left <= 0.0 {
                return k + 1;
            }
        }
        line.len() - 1
    };
    let cuts = [0, at(rise / 3.0), at(rise * 2.0 / 3.0), at(rise)];
    let seed = cx.seed;
    for (k, (share_w, share_d)) in [(0.3f32, 0.45f32), (0.55, 0.65), (0.8, 0.85)].into_iter().enumerate() {
        let piece = &line[cuts[k]..=cuts[k + 1]];
        if piece.len() < 2 {
            continue;
        }
        let (w, d) = ((width * share_w).max(1.6), depth * share_d);
        carve(cx, piece, w, d, bed, floor);
        cx.state.get::<Rivers>().0.insert(format!("{name}~{k}"), RiverRec { line: piece.to_vec(), width: w, depth: d, bed, bank, seed: seed.wrapping_add(k as u32 + 1), floor, shallow: None });
    }
    cuts[3]
}

/// Points along `line` about a metre apart.
fn resample(line: &[Vec2]) -> Vec<Vec2> {
    let mut out = vec![line[0]];
    for w in line.windows(2) {
        let len = w[0].distance(w[1]);
        let steps = len.ceil().max(1.0) as i32;
        for s in 1..=steps {
            out.push(w[0].lerp(w[1], s as f32 / steps as f32));
        }
    }
    out
}

/// Water depth in the middle of a river of carved depth `depth`: deep enough
/// to swim in, never a gorge full of water.
pub fn mid_depth(depth: f32) -> f32 {
    (depth * 0.8).clamp(1.4, 2.4)
}

/// After every event: later deposits and building pads can lift a river bed,
/// leaving pools and dry steps. Give each river its final course: a water
/// level that only ever falls toward the sea, a rounded bed under it, banks
/// that rise gently out of the water with a ragged waterline, and the water
/// itself (level and current) in `f.river`.
///
/// Lakes are settled first (`settle_water`): a river that reaches one ends
/// there, at the lake's level.
fn settle_rivers(f: &mut Fields, rivers: &Rivers, owner: &mut HashMap<u32, f32>, keep: Option<&Keep>) {
    // Where two rivers' margins meet, the nearer line owns the cell.
    let mut names: Vec<&String> = rivers.0.keys().collect();
    names.sort();
    for name in names {
        settle_one(f, &rivers.0[name], owner, keep);
    }
}

/// After every event: give lakes, then rivers, their final shape and their
/// water (`f.inland`).
pub fn settle_water(f: &mut Fields, lakes: &super::lake::Lakes, rivers: &Rivers) {
    settle_water_kept(f, lakes, rivers, None);
}

/// A cell as it was before a settlement event changed it, for the settles
/// after it to read (`Keep`).
#[derive(Clone, Copy, Debug)]
pub struct Before {
    pub h: f32,
    pub water: Water,
    pub occupied: bool,
}

/// What settlement built after the water was first settled. A settle reads
/// these cells as they were before (`before`), so the water keeps the level
/// the settlement was built to, and does not grade or surface them outside
/// the water's own channel and bed (`keep`).
pub struct Keep<'a> {
    pub keep: &'a [bool],
    pub before: &'a HashMap<u32, Before>,
}

/// Whether a settle leaves cell `i`'s bank alone (`Keep`).
fn kept(keep: Option<&Keep>, i: usize) -> bool {
    keep.is_some_and(|k| k.keep.get(i).copied().unwrap_or(false))
}

/// Cell `i` as a settle reads it to find a level: its height, whether it
/// is taken and what runs over it (`Keep::before`).
pub(super) fn read(f: &Fields, keep: Option<&Keep>, i: usize) -> (f32, bool, Water) {
    match keep.and_then(|k| k.before.get(&(i as u32))) {
        Some(b) => (b.h, b.occupied, b.water),
        None => (f.h[i], f.occupied[i], f.water[i]),
    }
}

/// `settle_water`, leaving alone what settlement built since the last settle
/// (`Keep`; None for the one settle after every event).
pub fn settle_water_kept(f: &mut Fields, lakes: &super::lake::Lakes, rivers: &Rivers, keep: Option<&Keep>) {
    f.inland.clear();
    f.falls.clear();
    let mut owner: HashMap<u32, f32> = HashMap::default();
    let mut names: Vec<&String> = lakes.0.keys().collect();
    names.sort();
    for name in names {
        super::lake::shape(f, &lakes.0[name], &mut owner, true, keep);
    }
    settle_rivers(f, rivers, &mut owner, keep);
    // Where each fall lands, now the ground has its last shape, and the
    // water there pushed outward from it.
    for k in 0..f.falls.len() {
        let splash = crate::world::falls::sheet(f, &f.falls[k]).splash;
        f.falls[k].splash = splash;
        let fall = f.falls[k].clone();
        let r = fall.width * 0.8 + 4.0;
        let at = Vec2::new(splash.x, splash.z);
        if fall.foot <= f.sea + 0.02 {
            // Landing in the sea (or a pool at sea level, which the sea's own
            // surface draws): a patch of entries at sea level, drawn as foam
            // only, for the churn and the push away from the fall.
            each_near(f, at, r, |f: &mut Fields, i, _, _| {
                if f.h[i] < fall.foot {
                    f.inland.entry(i as u32).or_insert(Wet { level: fall.foot, flow: [0.0, 0.0], ebb: 1.0e4 });
                }
            });
        }
        each_near(f, at, r, |f: &mut Fields, i, d, c| {
            if let Some(w) = f.inland.get_mut(&(i as u32)) {
                if (w.level - fall.foot).abs() < 0.3 {
                    let out = (c - at).normalize_or(fall.dir) * 1.2 * (1.0 - d / r);
                    w.flow = [w.flow[0] + out.x, w.flow[1] + out.y];
                }
            }
        });
    }
    hold_water(f, keep);
}

/// The water settled more than once while the chronicle runs (chronicle/mod.rs):
/// before each settlement event that has other events since the last settle
/// before it, and after the last event. Each settle first undoes the last
/// one wherever nothing has touched the ground since, so it starts from the
/// same ground and comes out the same; ground other events changed since is
/// taken as they left it, and ground settlement changed is kept (`Keep`).
#[derive(Default)]
pub struct Settled {
    /// How many times the water has been settled.
    pub count: u32,
    /// Each cell a settle changed and nothing has changed since: its height,
    /// water and surface before that settle.
    pre: HashMap<u32, (f32, Water, Mat)>,
    /// The ground at the last settle, or after the settlement events that
    /// followed it.
    snap_h: Vec<f32>,
    snap_water: Vec<Water>,
    snap_surface: Vec<Mat>,
    snap_occupied: Vec<bool>,
    /// Cells settlement has changed (`Keep::keep`), and how each was before
    /// (`Keep::before`) unless a later event other than settlement changed it.
    keep: Vec<bool>,
    before: HashMap<u32, Before>,
}

impl Settled {
    fn differs(&self, f: &Fields, i: usize) -> bool {
        f.h[i].to_bits() != self.snap_h[i].to_bits() || f.water[i] != self.snap_water[i] || f.surface[i] != self.snap_surface[i] || f.occupied[i] != self.snap_occupied[i]
    }

    fn snapshot(&mut self, f: &Fields) {
        self.snap_h.clone_from(&f.h);
        self.snap_water.clone_from(&f.water);
        self.snap_surface.clone_from(&f.surface);
        self.snap_occupied.clone_from(&f.occupied);
    }

    /// After settlement events: every cell changed since the last settle
    /// is settlement's from now on.
    pub fn mark_settlement(&mut self, f: &Fields) {
        if self.count == 0 {
            return;
        }
        let n = f.h.len();
        if self.keep.len() != n {
            self.keep = vec![false; n];
        }
        for i in 0..n {
            if !self.differs(f, i) {
                continue;
            }
            let pre = self.pre.remove(&(i as u32));
            if !self.keep[i] {
                self.keep[i] = true;
                let (h, water) = pre.map_or((self.snap_h[i], self.snap_water[i]), |p| (p.0, p.1));
                self.before.insert(i as u32, Before { h, water, occupied: self.snap_occupied[i] });
            }
        }
        self.snapshot(f);
    }

    /// Settle the lakes, rivers and cenotes (`settle_water_kept`, then
    /// `cenote::settle`).
    pub fn settle(&mut self, f: &mut Fields, lakes: &super::lake::Lakes, rivers: &Rivers, cenotes: &super::cenote::Cenotes) {
        let n = f.h.len();
        if self.count > 0 {
            // Ground other events changed since: theirs, read as it is now.
            for i in 0..n {
                if self.differs(f, i) {
                    self.pre.remove(&(i as u32));
                    self.before.remove(&(i as u32));
                }
            }
            // The rest back to how it was before the last settle.
            for (&i, &(h, water, surface)) in &self.pre {
                let i = i as usize;
                f.h[i] = h;
                f.water[i] = water;
                f.surface[i] = surface;
            }
        }
        let (h0, water0, surface0) = (f.h.clone(), f.water.clone(), f.surface.clone());
        settle_water_kept(f, lakes, rivers, Some(&Keep { keep: &self.keep, before: &self.before }));
        super::cenote::settle(f, cenotes);
        for i in 0..n {
            if (f.h[i].to_bits() != h0[i].to_bits() || f.water[i] != water0[i] || f.surface[i] != surface0[i]) && !self.pre.contains_key(&(i as u32)) {
                self.pre.insert(i as u32, (h0[i], water0[i], surface0[i]));
            }
        }
        self.snapshot(f);
        self.count += 1;
    }
}

impl crate::world::chronicle::EventState for Settled {}

#[cfg(test)]
mod settle_tests {
    use super::*;
    use super::super::cenote::Cenotes;
    use super::super::lake::{LakeRec, Lakes};

    /// 256 m of land falling gently east, with a 9 m cliff across it at
    /// x = 140; a river runs east over the cliff and a lake lies north of it.
    fn land() -> (Fields, Lakes, Rivers) {
        let mut f = Fields::new(256.0, 0.0);
        for i in 0..f.h.len() {
            let p = f.centre(i);
            f.h[i] = 30.0 - p.x * 0.02 - if p.x > 140.0 { 9.0 } else { 0.0 } + perlin2(p.x * 0.05, p.y * 0.05, 7) * 0.6;
        }
        let rec = LakeRec {
            centre: Vec2::new(80.0, 60.0),
            radius: 18.0,
            depth: 3.0,
            bed: 1,
            bank: 2,
            ragged: 0.3,
            stretch: 1.0,
            axis: Vec2::X,
            seed: 11,
            steep: false,
            keep_islands: false,
            bank_slope: None,
            level: None,
        };
        let level = super::super::lake::shape(&mut f, &rec, &mut HashMap::default(), false, None);
        let mut lakes = Lakes::default();
        lakes.0.insert("tarn".into(), LakeRec { level: Some(level), ..rec });
        let mut rivers = Rivers::default();
        let line: Vec<Vec2> = (0..=23).map(|k| Vec2::new(10.0 + k as f32 * 10.0, 150.0 + (k as f32 * 0.7).sin() * 6.0)).collect();
        rivers.0.insert("beck".into(), RiverRec { line, width: 6.0, depth: 2.0, bed: 1, bank: 2, seed: 5, floor: None, shallow: None });
        (f, lakes, rivers)
    }

    fn same(a: &Fields, b: &Fields) {
        let worst = a.h.iter().zip(&b.h).map(|(x, y)| (x - y).abs()).fold(0.0f32, f32::max);
        assert!(worst <= 1e-3, "heights moved by {worst} m");
        assert_eq!(a.inland.len(), b.inland.len(), "water cells");
        for (i, w) in &a.inland {
            let o = b.inland.get(i).expect("the same water cells");
            assert!((w.level - o.level).abs() <= 1e-3, "level at {i}: {} then {}", w.level, o.level);
        }
        assert_eq!(a.falls.len(), b.falls.len());
        for (x, y) in a.falls.iter().zip(&b.falls) {
            assert!(x.lip.distance(y.lip) <= 1e-3 && (x.foot - y.foot).abs() <= 1e-3);
        }
    }

    /// Settling again with nothing changed since changes nothing, where
    /// `settle_water` on its own lowers the levels each time it is called.
    #[test]
    fn settling_twice_is_settling_once() {
        let (mut f, lakes, rivers) = land();
        let mut st = Settled::default();
        st.settle(&mut f, &lakes, &rivers, &Cenotes::default());
        assert!(!f.falls.is_empty(), "the river falls over the cliff");
        assert!(f.inland.values().any(|w| w.flow == [0.0, 0.0] && w.level > 20.0), "the lake has water");
        let once = Fields { h: f.h.clone(), inland: f.inland.clone(), falls: f.falls.clone(), ..Fields::new(256.0, 0.0) };
        st.settle(&mut f, &lakes, &rivers, &Cenotes::default());
        same(&once, &f);
        st.settle(&mut f, &lakes, &rivers, &Cenotes::default());
        same(&once, &f);
        // The old settle is not repeatable: that is what Settled is for.
        settle_water(&mut f, &lakes, &rivers);
        let worst = once.h.iter().zip(&f.h).map(|(x, y)| (x - y).abs()).fold(0.0f32, f32::max);
        assert!(worst > 0.05, "settle_water alone changed nothing ({worst} m)");
    }

    /// A street graded along the bank after the water settled is left as
    /// it was by the next settle, and the water keeps its level.
    #[test]
    fn a_settle_keeps_what_settlement_built() {
        let (mut f, lakes, rivers) = land();
        let mut st = Settled::default();
        st.settle(&mut f, &lakes, &rivers, &Cenotes::default());
        let levels = f.inland.clone();
        // A street 2 m wide along the north bank, 6 to 8 m off the line,
        // cut 0.3 m below the ground and taken.
        let mut street = Vec::new();
        for i in 0..f.h.len() {
            let p = f.centre(i);
            if (30.0..120.0).contains(&p.x) && f.inland.get(&(i as u32)).is_none() {
                let d = (p.y - (150.0 + (((p.x - 10.0) / 10.0) * 0.7).sin() * 6.0)).abs();
                if (6.0..8.0).contains(&d) {
                    f.h[i] -= 0.3;
                    f.occupied[i] = true;
                    street.push((i, f.h[i]));
                }
            }
        }
        assert!(!street.is_empty());
        st.mark_settlement(&f);
        st.settle(&mut f, &lakes, &rivers, &Cenotes::default());
        for &(i, h) in &street {
            assert_eq!(f.h[i], h, "the street at {i} was graded again");
        }
        for (i, w) in &levels {
            if let Some(o) = f.inland.get(i) {
                assert!((w.level - o.level).abs() <= 1e-3, "level at {i}: {} then {}", w.level, o.level);
            }
        }
    }
}

/// Water must stand in something. Where a cell's water shows above its own
/// ground and the cell beside it is neither water of the same surface nor
/// ground standing up to it (the bank beside a pool on a cascade falls away
/// to the pool below, a margin reaches out past a cliff's edge), the water
/// would hang in the air with its side open. Raise that neighbour into a rim
/// of ground just over the water, so each pool on a cascade sits in a rock
/// basin with a lip. A building's ground and the band a fall's sheet goes
/// over are left alone; water past a lip beside that band has its own
/// ground raised, as the ledge either side of the fall.
fn hold_water(f: &mut Fields, keep: Option<&Keep>) {
    let n = f.n as i32;
    let mut rims: Vec<(usize, f32)> = Vec::new();
    for (&i, w) in &f.inland {
        let i = i as usize;
        let p = f.centre(i);
        if w.level <= f.sea + 0.02 || f.h[i] >= w.level - 0.05 {
            continue;
        }
        match past_lip(&f.falls, p, w.level) {
            Some(true) => continue,
            Some(false) => {
                // Beside the sheet, past the lip: ground, the lip's ledge.
                if !kept(keep, i) {
                    rims.push((i, w.level + 0.15));
                }
                continue;
            }
            None => {}
        }
        let (x, z) = (i as i32 % n, i as i32 / n);
        for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let (jx, jz) = (x + dx, z + dz);
            if jx < 0 || jz < 0 || jx >= n || jz >= n {
                continue;
            }
            let j = (jz * n + jx) as usize;
            let chute = f.water[i] == Water::Open && f.water[j] == Water::Open;
            if f.inland.get(&(j as u32)).is_some_and(|o| joins(o.level, w.level, chute)) || f.h[j] >= w.level - HOLD {
                continue;
            }
            if f.occupied[j] || kept(keep, j) || past_lip(&f.falls, f.centre(j), w.level) == Some(true) {
                continue;
            }
            rims.push((j, w.level + 0.15));
        }
    }
    for (j, h) in rims {
        f.h[j] = f.h[j].max(h);
    }
}

/// Carry a river's line on past its end, a metre at a time, down to low water
/// (`low`): straight on at first, leaning downhill as the flats fall. Only a
/// river that ends at the sea: one ending in a lake, or still up on the land,
/// is left alone.
fn extend_to_low(f: &Fields, line: &mut Vec<Vec2>, low: f32, owner: &HashMap<u32, f32>) {
    let m = line.len();
    if m < 2 {
        return;
    }
    let end = line[m - 1];
    let in_lake = owner.get(&(f.idx(end.x, end.y) as u32)).is_some_and(|o| *o == f32::NEG_INFINITY);
    if in_lake || f.height(end.x, end.y) > f.sea + 1.0 {
        return;
    }
    let mut dir = (end - line[m - 2]).normalize_or(Vec2::X);
    let mut p = end;
    for _ in 0..800 {
        if f.height(p.x, p.y) < low - 0.3 {
            break;
        }
        let e = 2.0;
        let g = Vec2::new(f.height(p.x + e, p.y) - f.height(p.x - e, p.y), f.height(p.x, p.y + e) - f.height(p.x, p.y - e));
        dir = (dir * 0.85 - g.normalize_or_zero() * 0.15).normalize_or(dir);
        p += dir;
        if p.x < 1.0 || p.y < 1.0 || p.x > f.size - 1.0 || p.y > f.size - 1.0 {
            break;
        }
        line.push(p);
    }
}

/// How far past the water's edge the river's water entries reach, metres:
/// the drawn surface runs this far under the bank so the shore is wherever
/// the ground rises through it.
pub const MARGIN: f32 = 2.5;

/// The longest stretch between two falls, in metre stations, that is one
/// level pool (`settle_one`).
const POOL_RUN: usize = 30;

fn settle_one(f: &mut Fields, rec: &RiverRec, owner: &mut HashMap<u32, f32>, keep: Option<&Keep>) {
    if rec.line.len() < 2 {
        return;
    }
    let mut line = resample(&rec.line);
    let sea = f.sea;
    let low = f.low_water;
    // With a tide, a river that reaches the sea runs on down to low water.
    if low < sea - 0.01 {
        extend_to_low(f, &mut line, low, owner);
    }
    let line = line;
    let m = line.len();
    let half = rec.width * 0.5;
    let deep = rec.shallow.map_or_else(|| mid_depth(rec.depth), |d| d.clamp(0.2, 2.4));
    let dirs: Vec<Vec2> = (0..m).map(|k| (line[(k + 1).min(m - 1)] - line[k.saturating_sub(1)]).normalize_or_zero()).collect();

    // Lowest ground in the channel and on the banks just outside it, in a
    // band straight across the river at each station (a circle would reach
    // over a cliff edge ahead and drop the water before the lip).
    let mut bed = Vec::with_capacity(m);
    let mut rim = Vec::with_capacity(m);
    for (k, p) in line.iter().enumerate() {
        let (mut lo, mut r) = (f32::MAX, f32::MAX);
        let dir = dirs[k];
        each_near(f, *p, half + 3.5, |f: &mut Fields, i, d, c| {
            let along = (c - *p).dot(dir).abs();
            let (h, occupied, _) = read(f, keep, i);
            if d < half && along < 0.8 {
                lo = lo.min(h);
            } else if d >= half + 1.5 && along < 1.5 && !occupied {
                r = r.min(h);
            }
        });
        let lo = if lo == f32::MAX { f.height(p.x, p.y) - rec.depth } else { lo };
        // A negative `floor` holds the bed above the sea (a river that must
        // leave over the map's edge at its neighbour's level), however low
        // an earlier event cut the ground it runs in.
        let lo = match rec.floor {
            Some(fl) if fl < 0.0 => lo.max(sea - fl),
            _ => lo,
        };
        bed.push(lo);
        rim.push(if r == f32::MAX { lo + deep + 0.4 } else { r });
    }
    // The water stands `deep` over the bed, a hand below the lower bank, and
    // never rises downstream.
    let mut level: Vec<f32> = (0..m).map(|k| (bed[k] + deep).min(rim[k] - 0.35)).collect();
    for k in 1..m {
        level[k] = level[k].min(level[k - 1] - 0.004);
    }
    // A river may run out of a lake (its source), and ends where it reaches
    // a lake or where its banks drop to the sea: below that it is a channel
    // in the lake or sea floor, under their own surface. It never runs
    // higher than its source or lower than where it ends.
    let lake_at = |k: usize| -> Option<f32> {
        let i = f.idx(line[k].x, line[k].y) as u32;
        owner.get(&i).filter(|o| **o == f32::NEG_INFINITY).and_then(|_| f.inland.get(&i)).map(|w| w.level)
    };
    let source = lake_at(0);
    let start = if source.is_some() { (0..m).find(|&k| lake_at(k).is_none()).unwrap_or(m) } else { 0 };
    let ((mouth, floor), to_sea) = match (start..m).find_map(|k| lake_at(k).map(|l| (k, l))) {
        Some((k, l)) => ((k, l), false),
        None => (((start..m).find(|&k| rim[k] < sea + 0.3).unwrap_or(m), sea), true),
    };
    for (k, l) in level.iter_mut().enumerate() {
        if let Some(src) = source {
            *l = if k < start { src } else { l.min(src) };
        }
        *l = if k >= mouth { floor } else { l.max(floor) };
    }
    // Waterfalls: a drop of FALL_MIN or more over a short, steep run. The
    // water above stands level to the lip and the water below starts fresh
    // at the foot; between them it is in the air (drawn as a sheet).
    // Steep runs a few metres apart are one fall (no ledge pool between).
    let steep = |a: usize, e: usize| level[a] - level[e] >= 0.6 * (e - a) as f32;
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut k = start.saturating_sub(1);
    while k + 1 < m {
        if level[k] - level[k + 1] > 0.5 {
            let mut e = k + 1;
            while e + 1 < m && level[e] - level[e + 1] > 0.25 {
                e += 1;
            }
            match runs.last_mut() {
                Some(last) if k <= last.1 + 4 && steep(last.0, e) => last.1 = e,
                _ => runs.push((k, e)),
            }
            k = e;
        } else {
            k += 1;
        }
    }
    // A fall drops FALL_MIN or more and is steep (a long steep run is rapids).
    let falls: Vec<(usize, usize)> = runs.into_iter().filter(|&(a, e)| level[a] - level[e] >= FALL_MIN && steep(a, e)).collect();
    // Stretches between falls, and the stations in the air (NONE).
    const NONE: usize = usize::MAX;
    let mut seg = vec![0usize; m];
    let (mut sid, mut fi) = (0, 0);
    for (k, s) in seg.iter_mut().enumerate() {
        if fi < falls.len() && k > falls[fi].0 {
            if k < falls[fi].1 {
                *s = NONE;
                continue;
            }
            sid += 1;
            fi += 1;
        }
        *s = sid;
    }
    let mut span = vec![(usize::MAX, 0usize); sid + 1];
    for (k, &s) in seg.iter().enumerate() {
        if s != NONE {
            span[s].0 = span[s].0.min(k);
            span[s].1 = span[s].1.max(k);
        }
    }
    // Smoothed within each stretch, so a bump in the bank is not a step.
    let w = 8usize;
    let raw = level.clone();
    for k in 0..m {
        let s = seg[k];
        if s == NONE {
            continue;
        }
        let (a, b) = (k.saturating_sub(w).max(span[s].0), (k + w).min(span[s].1));
        let smooth = raw[a..=b].iter().sum::<f32>() / (b - a + 1) as f32;
        level[k] = if k >= mouth { floor } else { smooth.min(raw[k]).max(floor) };
        if k > span[s].0 {
            level[k] = level[k].min(level[k - 1]);
        }
    }
    // Pools and rapids: the water stands level in pools and drops a
    // hand's breadth or so at a time over a short run of rapids, rather
    // than sloping evenly like a ramp. Each stretch steps down to its own
    // end (a lip, a lake, the sea).
    let step = 0.3;
    let pooled: Vec<f32> = (0..m)
        .map(|k| {
            let l = level[k];
            if seg[k] == NONE {
                return l;
            }
            let end = level[span[seg[k]].1];
            if l <= end + 0.01 { l } else { (end + ((l - end) / step).ceil() * step).min(l + step) }
        })
        .collect();
    for k in 0..m {
        let s = seg[k];
        if s == NONE {
            continue;
        }
        let (a, b) = (k.saturating_sub(2).max(span[s].0), (k + 2).min(span[s].1));
        level[k] = pooled[a..=b].iter().sum::<f32>() / (b - a + 1) as f32;
        if k > span[s].0 {
            level[k] = level[k].min(level[k - 1]);
        }
    }
    // A short stretch between two falls is one pool, level to the next lip:
    // down a cascade each pool lies flat in its basin rather than stepping
    // down a metre partway across it (the plunge pool at one level, the
    // ledge before the next lip at another).
    for (s, &(lo, hi)) in span.iter().enumerate() {
        if s > 0 && s < falls.len() && hi < mouth && hi - lo <= POOL_RUN {
            let l = level[hi];
            for k in lo..=hi {
                level[k] = l;
            }
        }
    }
    // In the air the level runs straight from lip to foot (for the current).
    for &(a, b) in &falls {
        for k in a + 1..b {
            level[k] = level[a] + (level[b] - level[a]) * (k - a) as f32 / (b - a) as f32;
        }
    }
    // The bed shallows toward a lip: the water runs out over a ledge.
    let mut deep_at = vec![deep; m];
    for &(a, _) in &falls {
        for j in 0..5usize.min(a + 1) {
            deep_at[a - j] = deep_at[a - j].min(deep * (0.25 + 0.75 * j as f32 / 5.0));
        }
    }
    // With a tide, the channel past the mouth runs on across the flats it
    // uncovers, cut a little into them and falling with them, down to low
    // water: at high water the sea covers it, and as the tide goes out the
    // river follows it down instead of stopping at the old mouth. Without a
    // tide nothing past the mouth changes.
    let tidal = to_sea && low < sea - 0.01;
    if tidal {
        for k in mouth..m {
            level[k] = floor.min(rim[k] - 0.3 + deep_at[k]);
            if k > mouth {
                level[k] = level[k].min(level[k - 1]);
            }
        }
    }
    // Current along the line: faster where the water falls faster.
    let flow: Vec<Vec2> = (0..m)
        .map(|k| {
            let (a, b) = (k.saturating_sub(2), (k + 2).min(m - 1));
            let dir = (line[b] - line[a]).normalize_or_zero();
            let fall = (level[a] - level[b]) / (b - a).max(1) as f32;
            dir * (0.3 + fall * 12.0).clamp(0.3, 1.6)
        })
        .collect();
    for &(a, b) in &falls {
        // Aimed from the lip at the foot, not along the channel at the lip:
        // where the drop runs down a bend the sheet would otherwise fly
        // straight into the far wall and vanish halfway down.
        let dir = (line[b] - line[a]).normalize_or((line[(a + 2).min(m - 1)] - line[a]).normalize_or(dirs[a]));
        f.falls.push(Fall {
            lip: Vec3::new(line[a].x, level[a], line[a].y),
            dir,
            width: rec.width * 0.85,
            foot: level[b],
            speed: flow[a].length().max(0.8),
            splash: Vec3::new(line[b].x, level[b], line[b].y),
        });
    }

    // How far the tide may draw the water down at each station
    // (`Wet::ebb`): a river that runs to the sea, below its last waterfall,
    // down to a hand over its bed. A river ending in a lake, and the water
    // above a fall, keep their level.
    // Past the mouth the water stands at the sea's level and drains to a hand
    // over the channel's bed (`level` there is the bed plus `deep_at`).
    let tidal_from = falls.iter().filter(|f| f.1 <= mouth).map(|f| f.1).max().unwrap_or(0);
    let ebb = |k: usize| {
        if tidal && k >= mouth {
            (floor - level[k] + deep_at[k] - 0.1).max(0.0)
        } else if to_sea && k >= tidal_from {
            (deep_at[k] - 0.1).max(0.0)
        } else {
            0.0
        }
    };

    // Nearest station of every cell within reach.
    let reach = half + 6.0;
    let best = nearest_along(f, &line, reach);
    let seed = rec.seed;
    let station: HashMap<usize, usize> = best.iter().map(|(&i, &(_, k))| (i, k)).collect();
    let mut cells: Vec<(usize, (f32, usize))> = best.into_iter().collect();
    cells.sort_unstable_by_key(|c| c.0);
    for (i, (d, k)) in cells {
        // A lake's own cells are the lake's.
        if owner.get(&(i as u32)).is_some_and(|o| *o == f32::NEG_INFINITY) {
            continue;
        }
        if k >= mouth && floor > sea {
            // Past the mouth, in the lake: leave its bed alone.
            continue;
        }
        if seg[k] == NONE {
            // Under a waterfall: the rock face stays as it is.
            continue;
        }
        let p = f.centre(i);
        // A ragged edge: the river is a little wider or narrower from metre to metre.
        let d = d + perlin2(p.x * 0.11, p.y * 0.11, seed) * 0.9 + perlin2(p.x * 0.4, p.y * 0.4, seed ^ 0x51) * 0.25;
        let l = level[k];
        let s = d / half;
        // Settlement's ground is left as it is outside the channel.
        let occupied = f.occupied[i] || kept(keep, i);
        if s < 1.0 {
            // A rounded bed, shallowing to a few centimetres at the edge.
            let t = l - 0.06 - (deep_at[k] - 0.06) * (1.0 - s * s).max(0.0).powf(0.7);
            // Past the edge of a lip the bed is never built up (it would be a
            // shelf out over the drop) and the rock keeps its own colour (a
            // tower's rim overhangs the h field's edge).
            let beyond = falls.iter().any(|&(a, _)| a == k) && (p - line[k]).dot(dirs[k]) > 0.3;
            f.h[i] = if beyond { f.h[i].min(t) } else { t };
            f.water[i] = Water::Open;
            let edge = 0.72 + 0.14 * perlin2(p.x * 0.3, p.y * 0.3, seed ^ 0x77);
            if !beyond {
                f.surface[i] = if rec.bank != 0 && s > edge { rec.bank } else { rec.bed };
            }
        } else {
            let out = d - half;
            let bank = l - 0.06 + out * 0.5;
            if !occupied {
                if f.h[i] > bank {
                    f.h[i] = bank;
                } else if out < MARGIN && l > sea + 0.02 {
                    // A low lip where the land beside the river lies below its
                    // water, so the water never shows past the bank.
                    f.h[i] = f.h[i].max(bank.min(l + 0.15));
                }
            }
            if f.water[i] == Water::Open {
                f.water[i] = Water::None;
            }
            let fringe = 0.25 + 0.9 * (perlin2(p.x * 0.17, p.y * 0.17, seed ^ 0x33) * 0.5 + 0.5);
            if rec.bank != 0 && out < fringe && !occupied {
                f.surface[i] = rec.bank;
            } else if !kept(keep, i) && (f.surface[i] == rec.bed || (rec.bank != 0 && f.surface[i] == rec.bank)) {
                f.surface[i] = 0;
            }
        }
        if d < half + MARGIN && l > sea + 0.02 && k < mouth {
            let key = i as u32;
            if owner.get(&key).is_none_or(|&o| d < o) {
                owner.insert(key, d);
                let v = if s < 1.0 { flow[k] * (1.0 - 0.6 * s * s) } else { Vec2::ZERO };
                f.inland.insert(key, Wet { level: l, flow: [v.x, v.y], ebb: ebb(k) });
            }
        } else if tidal && k >= mouth && d < half + MARGIN && rim[k] > low {
            // The channel on past the mouth, down to low water. At high water
            // the sea covers it and these entries, at the sea's level, draw
            // nothing (rivers.rs marks them); as the tide goes out they drain
            // to a hand over the bed and the river runs on down them.
            let key = i as u32;
            if owner.get(&key).is_none_or(|&o| d < o) {
                owner.insert(key, d);
                f.inland.insert(key, Wet { level: floor, flow: [0.0, 0.0], ebb: ebb(k) });
            }
        }
    }
    // A plunge pool where each fall lands: the falling water has drilled a
    // round basin wider and deeper than the channel, at the foot's level.
    // Rock higher than the pool's banks (a pit's walls) stays standing, and
    // so does everything upstream of the lip and past the next fall's lip:
    // the pool must not cut away the cliff it sits under, nor spill its
    // level over the river below the next drop.
    for (n, &(a, b)) in falls.iter().enumerate() {
        let l = level[b];
        if b >= mouth || l <= sea + 0.02 {
            continue;
        }
        let at = line[b];
        let lip = line[a];
        let fdir = (line[b] - line[a]).normalize_or(dirs[a]);
        let next_lip = falls.get(n + 1).map_or(m, |x| x.0);
        // Sized by the stream, a little more for a taller drop: a small
        // stream scours a basin little wider than itself however far it
        // falls; only a big river over a tall drop drills a broad pool.
        let drop = level[a] - l;
        let r = half * (1.1 + 0.6 * (drop / 20.0).min(1.0)) + 1.0;
        let pool_deep = deep * (1.0 + 0.8 * (drop / 12.0).min(1.0));
        each_near(f, at, r + 4.0, |f: &mut Fields, i, d, p| {
            if f.occupied[i] || owner.get(&(i as u32)).is_some_and(|o| *o == f32::NEG_INFINITY) {
                return;
            }
            match station.get(&i) {
                Some(&k) if k < a || k >= next_lip => return,
                None if (p - lip).dot(fdir) < 0.5 => return,
                _ => {}
            }
            if f.inland.get(&(i as u32)).is_some_and(|w| (w.level - l).abs() > 0.3) {
                // Another stretch's water: above the lip or below the next.
                return;
            }
            let d = d + perlin2(p.x * 0.15, p.y * 0.15, seed ^ 0x2f) * 1.2;
            let s = d / r;
            if s < 1.0 {
                if f.h[i] > l + 1.5 {
                    return;
                }
                let t = l - 0.06 - (pool_deep - 0.06) * (1.0 - s * s).max(0.0).powf(0.6);
                f.h[i] = f.h[i].min(t);
                f.water[i] = Water::Open;
                f.surface[i] = if rec.bank != 0 && s > 0.8 { rec.bank } else { rec.bed };
                let key = i as u32;
                if owner.get(&key).is_none_or(|&o| o > 0.0) {
                    owner.insert(key, 0.0);
                    f.inland.insert(key, Wet { level: l, flow: [0.0, 0.0], ebb: ebb(b) });
                }
            } else {
                // A short bank up from the water; above it the ground is left.
                let bank = l - 0.06 + (d - r) * 0.5;
                if f.h[i] > bank && f.h[i] < l + 1.5 && !kept(keep, i) {
                    f.h[i] = bank;
                }
            }
        });
    }
}

impl crate::world::chronicle::EventState for Rivers {}
