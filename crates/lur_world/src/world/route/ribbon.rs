//! Ribbons: a 3D polyline plus a kit, drawn per voxel column.
//!
//! Nothing is compiled to a voxel array, so a kilometre of fence costs only
//! its segments. Because each column asks the kit what belongs at its own
//! offset across the line, a ribbon runs at any angle and any height — the
//! quarter-turn limit on placed structures does not apply. This is the same
//! bargain `world/city.rs` makes for streets and bridge decks.

use crate::world::material::Mat;
use super::kit::{Ground, Kit};
use crate::util::FxHashMap as HashMap;
use crate::world::chronicle::geom::seg_dist;
use crate::world::fields::BUCKET;
use crate::world::material::{AIR, KEEP_AIR};
use glam::{Vec2, Vec3};

/// One straight piece of a route. `s0` is how far along the whole route its
/// start lies, so posts keep their spacing across a corner.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Seg {
    pub a: Vec3,
    pub b: Vec3,
    pub kit: u16,
    pub s0: f32,
    /// The surface is a deck in the air, not graded land.
    pub decked: bool,
    /// A flight or a landing of a stair laid out by `route::stair`: level
    /// treads drawn as voxels, solid down to the ground and cleared above.
    /// A level segment is a landing; a sloping one is a flight of as many
    /// risers as its rise holds, each going an even share of its length.
    pub stair: bool,
    /// Cut off along a line across its start and its end, instead of rounded
    /// off by the kit's reach: the way the cut faces, along the line (zero:
    /// not cut). At a joint both pieces share one cut, half way round the
    /// bend, so neither draws its posts on into the other.
    pub cut: [Vec2; 2],
}

/// A support under a deck.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Pier {
    pub at: Vec2,
    pub r: f32,
    pub top: f32,
    pub mat: Mat,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Ribbons {
    pub kits: Vec<Kit>,
    pub segs: Vec<Seg>,
    pub piers: Vec<Pier>,
    grid: HashMap<(i32, i32), Vec<u32>>,
}

const PIER_BIT: u32 = 1 << 31;
const ID_MASK: u32 = PIER_BIT - 1;

fn bucket(v: f32) -> i32 {
    (v / BUCKET).floor() as i32
}

impl Ribbons {
    pub fn is_empty(&self) -> bool {
        self.segs.is_empty() && self.piers.is_empty()
    }

    /// Build the bucket grid. Called once the chronicle has run.
    pub fn index(&mut self) {
        let mut grid: HashMap<(i32, i32), Vec<u32>> = HashMap::default();
        let mut add = |lo: Vec2, hi: Vec2, id: u32| {
            for bz in bucket(lo.y)..=bucket(hi.y) {
                for bx in bucket(lo.x)..=bucket(hi.x) {
                    grid.entry((bx, bz)).or_default().push(id);
                }
            }
        };
        for (k, s) in self.segs.iter().enumerate() {
            let r = Vec2::splat(self.kits[s.kit as usize].reach);
            let (a, b) = (Vec2::new(s.a.x, s.a.z), Vec2::new(s.b.x, s.b.z));
            add(a.min(b) - r, a.max(b) + r, k as u32);
        }
        for (k, p) in self.piers.iter().enumerate() {
            add(p.at - Vec2::splat(p.r), p.at + Vec2::splat(p.r), PIER_BIT | k as u32);
        }
        self.grid = grid;
    }

    /// Segments and piers whose bounds may touch the box, metres.
    pub fn near(&self, x0: f32, z0: f32, x1: f32, z1: f32) -> Vec<u32> {
        let mut out = Vec::new();
        if self.grid.is_empty() {
            return out;
        }
        for bz in bucket(z0)..=bucket(z1) {
            for bx in bucket(x0)..=bucket(x1) {
                if let Some(list) = self.grid.get(&(bx, bz)) {
                    out.extend(list);
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// How far the listed items reach: the lowest and highest in metres, and
    /// how far a `follow` kit stands above whatever ground is under it (that
    /// height is not known here, so the caller adds it to the land's own top).
    pub fn y_range(&self, items: &[u32]) -> (f32, f32, f32) {
        let (mut lo, mut hi, mut follow) = (f32::MAX, f32::MIN, 0.0f32);
        for &id in items {
            let k = (id & ID_MASK) as usize;
            if id & PIER_BIT != 0 {
                let p = &self.piers[k];
                lo = lo.min(p.top - 40.0);
                hi = hi.max(p.top + 0.5);
                continue;
            }
            let s = &self.segs[k];
            let kit = &self.kits[s.kit as usize];
            if kit.ground == Ground::Follow {
                follow = follow.max(kit.rise + 1.0);
                continue;
            }
            lo = lo.min(s.a.y.min(s.b.y) - kit.drop - 1.0);
            hi = hi.max(s.a.y.max(s.b.y) + kit.rise + kit.clear + 1.0);
        }
        (lo, hi, follow)
    }

    /// Do two segments belong to one line, laid end to end?
    fn one_line(&self, a: u32, b: u32) -> bool {
        let (lo, hi) = (a.min(b) as usize, a.max(b) as usize);
        self.segs[lo..=hi].windows(2).all(|w| w[0].kit == w[1].kit && w[1].s0 > w[0].s0 && w[0].b.distance_squared(w[1].a) < 1e-4)
    }

    /// Is the point on or beside a ribbon? Plants and features keep clear.
    pub fn covers(&self, p: Vec2, margin: f32) -> bool {
        let Some(list) = self.grid.get(&(bucket(p.x), bucket(p.y))) else {
            return false;
        };
        list.iter().filter(|&&id| id & PIER_BIT == 0).any(|&id| {
            let s = &self.segs[(id & ID_MASK) as usize];
            let kit = &self.kits[s.kit as usize];
            seg_dist(Vec2::new(s.a.x, s.a.z), Vec2::new(s.b.x, s.b.z), p).0 <= kit.reach + margin
        })
    }

    /// The lowest deck surface over the point, metres, among the decks within
    /// `margin` of it: how much room a plant growing there has.
    pub fn deck_over(&self, p: Vec2, margin: f32) -> Option<f32> {
        let list = self.grid.get(&(bucket(p.x), bucket(p.y)))?;
        let mut low: Option<f32> = None;
        for &id in list.iter().filter(|&&id| id & PIER_BIT == 0) {
            let s = &self.segs[(id & ID_MASK) as usize];
            if !s.decked {
                continue;
            }
            let kit = &self.kits[s.kit as usize];
            let (d, t) = seg_dist(Vec2::new(s.a.x, s.a.z), Vec2::new(s.b.x, s.b.z), p);
            if d > kit.half + margin {
                continue;
            }
            let y = s.a.y + (s.b.y - s.a.y) * t - kit.drop;
            low = Some(low.map_or(y, |l: f32| l.min(y)));
        }
        low
    }

    /// Does any deck within `margin` of the point (looking as far as
    /// `margin` reaches, not only the point's own bucket) stand at least
    /// `above` metres up and reach, from under its slab to the top of its
    /// headroom, into the band `lo`..`hi`? Whether a tree's crown standing
    /// there would swallow a deck.
    pub fn deck_in(&self, p: Vec2, margin: f32, above: f32, lo: f32, hi: f32) -> bool {
        if self.grid.is_empty() {
            return false;
        }
        for bz in bucket(p.y - margin)..=bucket(p.y + margin) {
            for bx in bucket(p.x - margin)..=bucket(p.x + margin) {
                let Some(list) = self.grid.get(&(bx, bz)) else { continue };
                for &id in list.iter().filter(|&&id| id & PIER_BIT == 0) {
                    let s = &self.segs[(id & ID_MASK) as usize];
                    if !s.decked {
                        continue;
                    }
                    let kit = &self.kits[s.kit as usize];
                    let (d, t) = seg_dist(Vec2::new(s.a.x, s.a.z), Vec2::new(s.b.x, s.b.z), p);
                    if d > kit.half + margin {
                        continue;
                    }
                    let y = s.a.y + (s.b.y - s.a.y) * t;
                    if y >= above && y + kit.clear > lo && y - kit.drop < hi {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Is the point under a deck that stands clear of the ground? Nothing
    /// grows there: a crown would come up through the planks.
    #[allow(dead_code)] // kept beside `deck_over` for callers with no plant height
    pub fn under_deck(&self, p: Vec2, margin: f32) -> bool {
        let Some(list) = self.grid.get(&(bucket(p.x), bucket(p.y))) else {
            return false;
        };
        list.iter().filter(|&&id| id & PIER_BIT == 0).any(|&id| {
            let s = &self.segs[(id & ID_MASK) as usize];
            s.decked && seg_dist(Vec2::new(s.a.x, s.a.z), Vec2::new(s.b.x, s.b.z), p).0 <= self.kits[s.kit as usize].half + margin
        })
    }
}

/// Deepest a stair's treads are built up under them, metres: the most a
/// stair may stand over the ground it was laid on (`stair::FILL_LIMIT`),
/// and a metre more for the ground graded under it.
const STAIR_FILL: f32 = super::stair::FILL_LIMIT + 1.0;
/// Headroom a stair clears above each tread, metres.
const STAIR_CLEAR: f32 = 2.5;

/// One column of a stair: the tread level at its step (`stair::tread_height`,
/// `along` m from the segment's start along it), solid down into the ground
/// under it and clear above it; past the tread's edge only the kit's own
/// members (rails, posts). Treads are the kit's `deck` material (its surface
/// if it has none) over a fill of the deck's body: a graded stair never
/// flies, and a surface the mesher smooths (path dirt) would round its
/// risers back into a ramp. The headroom is cut out of the ground and kept
/// clear of trees, but what stands over the stair (a building, a deck, a
/// placed structure) is left, unless the kit cuts deep (`Kit::cuts_deep`):
/// a stair carved into rock is a notch in it.
#[allow(clippy::too_many_arguments)]
fn stair_column(kit: &Kit, s: &Seg, along: f32, across: f32, s_m: f32, g: f32, v: &mut [Mat], o: Vec3, vsize: f32, pady: usize, idx: impl Fn(usize) -> usize) -> bool {
    let len = Vec2::new(s.a.x, s.a.z).distance(Vec2::new(s.b.x, s.b.z));
    let tread = super::stair::tread_height(s.a.y, s.b.y, len, kit.steps, along);
    let inside = across.abs() <= kit.half;
    let clear = STAIR_CLEAR.max(kit.clear);
    let deep = kit.cuts_deep();
    // The tread is solid at least down to the land's height under it; below
    // that, on down through air to whatever is solid (rock a cliff's
    // shaping cut back under the height field), so it never hangs.
    let firm = g.min(tread) - 0.5;
    let lo = if inside { tread - STAIR_FILL } else { tread - kit.drop };
    let hi = tread + kit.rise.max(if inside { clear } else { 0.0 });
    let py0 = ((lo - o.y) / vsize).floor().max(0.0) as usize;
    let py1 = ((hi - o.y) / vsize).ceil().clamp(0.0, pady as f32) as usize;
    let mut any = false;
    // Top down, so the fill below the firm height stops at the first solid.
    let mut open = true;
    for py in (py0..py1).rev() {
        let ym = o.y + (py as f32 + 0.5) * vsize;
        let up = ym - tread;
        let i = idx(py);
        if inside && up <= 0.0 {
            if kit.deck_mat == AIR {
                continue;
            }
            let m = if up > -0.3 { kit.deck_mat } else { kit.deck_under };
            if ym >= firm {
                v[i] = m;
                any = true;
            } else if open && (v[i] == AIR || v[i] == KEEP_AIR) {
                v[i] = m;
                any = true;
            } else {
                open = false;
            }
        } else if let Some(m) = kit.voxel(across, up, s_m, false) {
            v[i] = m;
            any = true;
        } else if inside && up < clear && (deep || v[i] == AIR || ym <= g + 0.25) {
            v[i] = KEEP_AIR;
        }
    }
    any
}

/// Is `p` on the deck of another line of segment `me`'s kit, at its level?
/// Where walks join, the rail along one leaves a way through onto the other.
/// Only abreast of the other line, not past its end, so a rail on the far
/// side of a junction stands.
fn on_joining_deck(r: &Ribbons, near: &[(u32, &Seg)], me: usize, p: Vec2, y: f32) -> bool {
    let (id, s) = near[me];
    near.iter().any(|&(other, q)| {
        if other == id || q.kit != s.kit || !q.decked || r.one_line(id, other) {
            return false;
        }
        let (a, b) = (Vec2::new(q.a.x, q.a.z), Vec2::new(q.b.x, q.b.z));
        let along = b - a;
        let t = (p - a).dot(along) / along.length_squared().max(1e-6);
        (0.0..=1.0).contains(&t) && p.distance(a + along * t) < r.kits[q.kit as usize].half && (q.a.y + (q.b.y - q.a.y) * t - y).abs() < JOIN_STEP
    })
}

/// How far apart in height two walks may be and still join, metres.
const JOIN_STEP: f32 = 1.0;

/// Draw the listed ribbons into a padded chunk. `ground` gives the generated
/// land height of a padded column, for the kits that follow it.
#[allow(clippy::too_many_arguments)]
pub fn draw(r: &Ribbons, list: &[u32], v: &mut [Mat], o: Vec3, vsize: f32, pad: usize, pady: usize, idx: impl Fn(usize, usize, usize) -> usize, ground: impl Fn(usize, usize) -> f32) -> bool {
    let mut any = false;
    let (y0, y1) = (o.y, o.y + pady as f32 * vsize);
    // Only the items whose height range meets this chunk.
    let segs: Vec<&Seg> = list
        .iter()
        .filter(|&&id| id & PIER_BIT == 0)
        .map(|&id| &r.segs[(id & ID_MASK) as usize])
        .filter(|s| {
            let kit = &r.kits[s.kit as usize];
            let (below, above) = if s.stair { (STAIR_FILL + 1.0, STAIR_CLEAR.max(kit.clear)) } else { (kit.drop, kit.clear) };
            kit.ground == Ground::Follow || (s.a.y.min(s.b.y) - below - 1.0 < y1 && s.a.y.max(s.b.y) + kit.rise + above + 1.0 > y0)
        })
        .collect();
    // The walks with rails, for the ways through where they join.
    let railed: Vec<(u32, &Seg)> = list
        .iter()
        .filter(|&&id| id & PIER_BIT == 0)
        .map(|&id| (id, &r.segs[(id & ID_MASK) as usize]))
        .filter(|(_, s)| s.decked && !s.stair && r.kits[s.kit as usize].half > 0.0 && (!r.kits[s.kit as usize].rails.is_empty() || !r.kits[s.kit as usize].posts.is_empty()))
        .collect();
    let piers: Vec<&Pier> = list
        .iter()
        .filter(|&&id| id & PIER_BIT != 0)
        .map(|&id| &r.piers[(id & ID_MASK) as usize])
        .filter(|p| p.top + 0.5 > y0)
        .collect();
    if segs.is_empty() && piers.is_empty() {
        return false;
    }
    for pz in 0..pad {
        let zm = o.z + (pz as f32 + 0.5) * vsize;
        for px in 0..pad {
            let xm = o.x + (px as f32 + 0.5) * vsize;
            let p = Vec2::new(xm, zm);
            let g = ground(px, pz);
            // Where flights meet (a turn, a landing) each column belongs to
            // the nearest one only: two would cut each other's treads.
            let mut nearest: Option<(usize, f32)> = None;
            for (j, s) in segs.iter().enumerate() {
                if s.stair {
                    let d = seg_dist(Vec2::new(s.a.x, s.a.z), Vec2::new(s.b.x, s.b.z), p).0;
                    if d <= r.kits[s.kit as usize].reach && nearest.is_none_or(|(_, e)| d < e) {
                        nearest = Some((j, d));
                    }
                }
            }
            for (j, s) in segs.iter().enumerate() {
                let kit = &r.kits[s.kit as usize];
                let (a, b) = (Vec2::new(s.a.x, s.a.z), Vec2::new(s.b.x, s.b.z));
                let (d, t) = seg_dist(a, b, p);
                if d > kit.reach {
                    continue;
                }
                if s.stair {
                    if nearest.is_some_and(|(n, _)| n == j) {
                        let dir = (b - a).normalize_or_zero();
                        let across = (p - (a + (b - a) * t)).dot(Vec2::new(dir.y, -dir.x));
                        let s_m = s.s0 + t * a.distance(b);
                        any |= stair_column(kit, s, (p - a).dot(dir), across, s_m, g, v, o, vsize, pady, |py| idx(px, py, pz));
                    }
                    continue;
                }
                // Signed offset across the line, positive to its left.
                let dir = (b - a).normalize_or_zero();
                if (p - a).dot(s.cut[0]) < 0.0 || (p - b).dot(s.cut[1]) > 0.0 {
                    continue;
                }
                let across = (p - (a + (b - a) * t)).dot(Vec2::new(dir.y, -dir.x));
                let s_m = s.s0 + t * a.distance(b);
                let base = if kit.ground == Ground::Follow { g } else { s.a.y + (s.b.y - s.a.y) * t };
                // The land a road was graded into is gone (a flood cut it
                // back): its rails and posts went with it.
                if kit.ground == Ground::Grade && !s.decked && g < base - crate::world::chronicle::geom::GAP {
                    continue;
                }
                let (mut lo, hi) = (base - kit.drop - vsize, base + kit.rise + kit.clear + vsize);
                if kit.arches.is_some() {
                    // Piers stand a little into the ground and no deeper.
                    lo = lo.max(g - 1.5);
                }
                let py0 = (((lo - o.y) / vsize).floor().max(0.0)) as usize;
                let py1 = (((hi - o.y) / vsize).ceil().clamp(0.0, pady as f32)) as usize;
                // A bored passage only exists inside rock: outside it, where
                // the line leaves the hill, it writes nothing at all.
                let bore = kit.ground == Ground::Bore;
                let joins = across.abs() >= kit.half && railed.iter().position(|(_, q)| std::ptr::eq(*q, *s)).is_some_and(|me| on_joining_deck(r, &railed, me, p, base));
                for py in py0..py1 {
                    let up = o.y + (py as f32 + 0.5) * vsize - base;
                    match kit.voxel(across, up, s_m, s.decked) {
                        Some(_) if joins && up > 0.0 => {}
                        Some(m) => {
                            let i = idx(px, py, pz);
                            if bore && v[i] == AIR {
                                continue;
                            }
                            v[i] = m;
                            any = true;
                        }
                        // Headroom: a tunnel or an underpass keeps its air.
                        None if kit.clear > 0.0 && across.abs() <= kit.half && up > 0.0 && up < kit.clear => {
                            v[idx(px, py, pz)] = KEEP_AIR;
                        }
                        None => {}
                    }
                }
            }
            for pr in &piers {
                if p.distance(pr.at) > pr.r {
                    continue;
                }
                for py in 0..pady {
                    let ym = o.y + (py as f32 + 0.5) * vsize;
                    if ym < pr.top && ym > g - 1.5 {
                        v[idx(px, py, pz)] = pr.mat;
                        any = true;
                    }
                }
            }
        }
    }
    any
}

impl crate::world::chronicle::EventState for Ribbons {
    fn finish(self, w: &mut crate::world::fields::World) {
        let mut r = self;
        r.index();
        w.ribbons = r;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A walk 20 m long with a rail each side, and a second one that joins
    /// it from the left at its middle.
    fn walks() -> Ribbons {
        let lib = crate::fixture::library();
        let rail = |side: &str| serde_json::json!({"side": side, "out": 0.0, "from": 0.75, "to": 1.0, "thick": 0.25, "mat": "fix_bark"});
        let def = serde_json::from_value(serde_json::json!({
            "name": "fix_walk", "ground": "deck", "width": 1.5, "mat": "fix_rock", "lift": 1.75,
            "deck": {"thick": 0.25, "mat": "fix_rock"}, "rails": [rail("left"), rail("right")]
        }))
        .unwrap();
        let kit = Kit::build(&def, lib, &mut |w| panic!("{w}"));
        let seg = |a: Vec3, b: Vec3, s0: f32| Seg { a, b, kit: 0, s0, decked: true, stair: false, cut: [Vec2::ZERO; 2] };
        let v = |x: f32, z: f32| Vec3::new(x, 4.0, z);
        let mut r = Ribbons { kits: vec![kit], segs: vec![seg(v(2.0, 8.0), v(7.0, 8.0), 0.0), seg(v(7.0, 8.0), v(14.0, 8.0), 5.0), seg(v(8.0, 14.0), v(8.0, 8.0), 0.0)], ..Ribbons::default() };
        r.index();
        r
    }

    /// The rail is open where the other walk joins, whole on the far side
    /// and away from the join, and the joining walk's own rails stop there.
    #[test]
    fn rails_open_where_walks_join() {
        let r = walks();
        let (pad, vs) = (64usize, 0.25f32);
        let idx = |x: usize, y: usize, z: usize| x + pad * (z + pad * y);
        let mut v = vec![AIR; pad * pad * pad];
        let list = r.near(0.0, 0.0, 16.0, 16.0);
        draw(&r, &list, &mut v, Vec3::ZERO, vs, pad, pad, idx, |_, _| 0.0);
        let half = r.kits[0].half;
        let rail = |x: f32, z: f32| v[idx((x / vs) as usize, ((4.0 + 0.875) / vs) as usize, (z / vs) as usize)] != AIR;
        let edge = half + 0.1;
        assert!(!rail(8.0, 8.0 + edge), "a rail runs across the join");
        assert!(rail(8.0, 8.0 - edge), "the far side has lost its rail");
        assert!(rail(4.0, 8.0 + edge) && rail(4.0, 8.0 - edge), "the rail away from the join is gone");
        assert!(rail(8.0 + edge, 12.0) && rail(8.0 - edge, 12.0), "the joining walk has lost its rails");
        assert!(!rail(8.0 + edge, 8.0) && !rail(8.0 - edge, 8.0), "the joining walk's rails run on over the other");
        // A bend in one line takes nothing off its own rails.
        assert!(rail(7.0, 8.0 - edge) && rail(6.5, 8.0 + edge));
    }
}
