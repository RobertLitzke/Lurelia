//! What stands on a town's streets once its houses are up: lamp posts at the
//! kerb, tables outside the cafes, and the signs over the shops. The kit says
//! what each is and what the shops are called (`city::DressKit`); a kit that
//! names none leaves its streets bare.

use crate::util::FxHashMap as HashMap;
use crate::world::chronicle::geom::{in_ring, seg_dist};
use crate::world::chronicle::EventCtx;
use crate::world::city::{Building, DressKit, Style};
use crate::world::fields::Water;
use crate::world::noise::{hash32, unit};
use crate::world::places::Sign;
use crate::world::town::{rank, Plan, Style as Way};
use glam::{Vec2, Vec3};

/// How far a post or a table keeps from a wall, a tree or another post.
const CLEAR_M: f32 = 0.35;
/// No two lamps closer than this, whichever streets they stand on.
const LAMP_APART_M: f32 = 9.0;
/// How far a table may stand out into a walking lane.
const LEAN_M: f32 = 1.2;
/// The most tables one cafe puts out.
const TABLES: usize = 3;

/// Everything already standing that a post or a table must keep clear of.
struct Taken<'a> {
    plan: &'a Plan,
    walls: Vec<(Vec2, Vec2, Vec<Vec2>)>,
    round: Vec<(Vec2, f32)>,
}

impl Taken<'_> {
    /// Is a disc of `r` m at `p` clear of walls, carriageways, drives, trees
    /// and what has been put out so far, on dry and nearly level ground? In
    /// the old lanes, where everyone walks, it may stand `lean` m out into
    /// the way.
    fn free(&self, cx: &EventCtx, p: Vec2, r: f32, lean: f32) -> bool {
        let f = &cx.f;
        if p.min_element() < 4.0 || p.max_element() > f.size - 4.0 {
            return false;
        }
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for o in [Vec2::ZERO, Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            let q = p + o * r;
            let i = f.idx(q.x, q.y);
            if f.water[i] != Water::None || f.open_water(i) || f.h[i] < f.sea + 0.2 {
                return false;
            }
            let h = f.height(q.x, q.y);
            (lo, hi) = (lo.min(h), hi.max(h));
        }
        if hi - lo > 0.2 + 0.25 * r {
            return false;
        }
        let near_line = |pts: &[Vec2], m: f32| pts.windows(2).any(|w| seg_dist(w[0], w[1], p).0 < m);
        // A square is paved over the streets that cross it.
        let on_square = self.plan.plazas.iter().any(|s| s.contains(p, 0.0));
        if !on_square && self.plan.ways.iter().filter(|w| w.drawn || w.fixed).any(|w| near_line(&w.pts, w.half + r - if w.style == Way::Maze && w.rank > rank::RING && !w.fixed { lean } else { 0.0 })) {
            return false;
        }
        if self.plan.drives.iter().any(|d| seg_dist(d.0, d.1, p).0 < 1.5 + r) || self.plan.paths.iter().any(|l| near_line(l, 0.7 + r)) {
            return false;
        }
        if self.round.iter().any(|(q, s)| q.distance(p) < s + r) {
            return false;
        }
        let m = r + CLEAR_M * 0.5;
        !self.walls.iter().any(|(lo, hi, ring)| {
            p.x > lo.x - m
                && p.x < hi.x + m
                && p.y > lo.y - m
                && p.y < hi.y + m
                && (in_ring(ring, p) || (0..ring.len()).any(|i| seg_dist(ring[i], ring[(i + 1) % ring.len()], p).0 < m))
        })
    }
}

/// The compass bearing (`EventCtx::place`) whose front faces along `n`.
fn bearing(n: Vec2) -> f32 {
    n.x.atan2(-n.y).to_degrees()
}

fn roll(seed: u32, k: u32) -> f32 {
    unit(hash32(seed ^ k.wrapping_mul(0x9e37_79b9)))
}

/// Deals names from a list in a shuffled order, so a town uses every one
/// before it repeats any.
struct Names<'a> {
    list: Vec<&'a String>,
    next: usize,
}

impl<'a> Names<'a> {
    fn new(list: &'a [String], seed: u32) -> Self {
        let mut order: Vec<(u32, &String)> = list.iter().enumerate().map(|(i, s)| (hash32(seed ^ (i as u32 + 1).wrapping_mul(0x85eb_ca6b)), s)).collect();
        order.sort_by_key(|o| o.0);
        Names { list: order.into_iter().map(|o| o.1).collect(), next: 0 }
    }
    fn deal(&mut self) -> Option<Vec<String>> {
        let s = self.list.get(self.next % self.list.len().max(1))?;
        self.next += 1;
        Some(s.split('|').map(|l| l.trim().to_string()).collect())
    }
}

/// Dress the streets of a laid `plan` whose footprint buildings came out as
/// `built`. `lamps` is false for a town on stilts, whose streets are decks.
/// Returns the structures placed, for the town's list, and a line for the
/// summary.
pub fn dress(cx: &mut EventCtx, town: &str, plan: &Plan, built: &[Building], kit: &DressKit, known_for: &[String], on_ground: bool, seed: u32) -> (Vec<usize>, String) {
    let lib = cx.lib;
    let mut taken = Taken { plan, walls: Vec::new(), round: Vec::new() };
    for b in built {
        taken.walls.push((b.lo, b.hi, b.rings[0].clone()));
    }
    for s in &plan.sites {
        let h = s.size * 0.5;
        taken.walls.push((s.at - h, s.at + h, vec![s.at - h, Vec2::new(s.at.x + h.x, s.at.y - h.y), s.at + h, Vec2::new(s.at.x - h.x, s.at.y + h.y)]));
    }
    taken.round.extend(plan.trees.iter().map(|t| (t.0, 0.6)));
    // Nobody blocks a door: a step out from each, and as wide.
    for b in built {
        let (at, n) = front(b, b.door_t);
        taken.round.push((at + n * 0.6, 0.7));
    }
    // What the world placed itself, and what stood here before.
    for p in &cx.placed {
        let (x0, z0, x1, z1) = p.footprint(&cx.shapes);
        let (a, b) = (Vec2::new(x0 as f32, z0 as f32) * 0.25, Vec2::new(x1 as f32, z1 as f32) * 0.25);
        let c = (a + b) * 0.5;
        if plan.ways.iter().any(|w| w.pts.iter().any(|q| q.distance(c) < 60.0)) {
            taken.walls.push((a, b, vec![a, Vec2::new(b.x, a.y), b, Vec2::new(a.x, b.y)]));
        }
    }
    let mut out = Vec::new();
    let mut style = |name: &Option<String>| {
        let n = name.as_ref()?;
        let s = lib.sign_style(n);
        if s.is_none() {
            cx.warnings.push(format!("town {town}: unknown sign style {n}"));
        }
        s
    };
    let (fascia, hanging, board) = (style(&kit.fascia), style(&kit.hanging), style(&kit.board));
    let mut shops = Names::new(&kit.shop_names, seed ^ 0x51);
    let mut cafes = Names::new(&kit.cafe_names, seed ^ 0x52);

    // Tables first: they need the most room.
    let mut tables = 0;
    let sets: Vec<(usize, f32)> = kit
        .cafes
        .iter()
        .filter_map(|n| {
            let d = lib.structure(n);
            if d.is_none() {
                cx.warnings.push(format!("town {town}: unknown structure {n}"));
            }
            // The disc a set needs: its longer side, whichever way it turns.
            d.map(|d| (d, lib.structures[d].size[0].max(lib.structures[d].size[2]) as f32 * 0.125))
        })
        .collect();
    let mut put = |cx: &mut EventCtx, taken: &mut Taken, out: &mut Vec<usize>, set: (usize, f32), p: Vec2, face: Vec2, h: u32| -> bool {
        if !taken.free(cx, p, set.1, LEAN_M) {
            return false;
        }
        let mut slots: HashMap<String, String> = Default::default();
        if !kit.cafe_cloth.is_empty() {
            slots.insert("cloth".into(), kit.cafe_cloth[h as usize % kit.cafe_cloth.len()].clone());
        }
        let Some(i) = cx.place(set.0, p, bearing(face), &slots, 0.0, h) else { return false };
        out.push(i);
        taken.round.push((p, set.1 + 0.2));
        tables += 1;
        true
    };
    let on_square = |p: Vec2| plan.plazas.iter().any(|s| s.contains(p, 6.0));
    let mut n_cafes = 0;
    let mut n_signs = 0;
    for (k, b) in built.iter().enumerate().filter(|(_, b)| b.style == Style::Shop && !b.afloat) {
        let h = hash32(b.seed ^ 0xcafe);
        let len = edge_len(b);
        let (mid, n) = front(b, len * 0.5);
        let mut cafe = false;
        if on_ground && !sets.is_empty() && roll(h, 1) < if on_square(mid) { 0.7 } else { 0.35 } {
            // The first set that fits at all is the one the cafe has.
            for j in 0..sets.len() {
                let set = sets[(h as usize + j) % sets.len()];
                let step = set.1 * 2.0 + 0.4;
                let mut n_here = 0;
                let count = ((len + 0.6) / step).floor().max(1.0) as usize;
                for i in 0..count {
                    if n_here == TABLES {
                        break;
                    }
                    let t = len * 0.5 + (i as f32 - (count - 1) as f32 * 0.5) * step;
                    let p = front(b, t).0 + n * (set.1 + CLEAR_M);
                    n_here += put(cx, &mut taken, &mut out, set, p, n, h) as usize;
                }
                if n_here > 0 {
                    cafe = true;
                    break;
                }
            }
        }
        n_cafes += cafe as usize;
        // The name along the band over the shopfront, or on a board hung
        // out over the pavement; a wide shop has both.
        let Some(text) = (if cafe { cafes.deal() } else { shops.deal() }) else { continue };
        let long = len >= fascia.map_or(f32::MAX, |s| lib.signs[s].board[0] + 0.6);
        let lone = roll(h, 2);
        if let Some(si) = fascia.filter(|_| long && lone < 0.75) {
            let sd = &lib.signs[si];
            let at = mid + n * (sd.offset_m + sd.thickness * 0.5);
            cx.signs.push(Sign { at: Vec3::new(at.x, b.base + sd.centre_m, at.y), bearing: bearing(n), style: si, text: text.clone(), arm: 0.0 });
            n_signs += 1;
        }
        if let Some(si) = hanging.filter(|_| !long || !(0.35..0.75).contains(&lone)) {
            let sd = &lib.signs[si];
            let out_m = sd.offset_m + sd.board[0] * 0.5;
            let end = if k % 2 == 0 { 0.45 } else { len - 0.45 };
            let at = front(b, end.clamp(0.0, len)).0 + n * out_m;
            // The board stands edge-on to the wall, so its front looks along
            // the street and the wall is off its right-hand end.
            let along = Vec2::new(-n.y, n.x);
            cx.signs.push(Sign { at: Vec3::new(at.x, b.base + sd.centre_m, at.y), bearing: bearing(along), style: si, text, arm: out_m });
            n_signs += 1;
        }
    }
    // A square with no cafe on it (a town of library houses has no shopfronts
    // to put one at) has tables round its edge, with a board to say whose.
    let served: Vec<bool> = plan.plazas.iter().map(|sq| out.iter().any(|&i| sq.contains(cafe_at(cx, i), 0.0))).collect();
    if on_ground && !sets.is_empty() {
        for (k, sq) in plan.plazas.iter().enumerate() {
            if served[k] {
                continue;
            }
            let h = hash32(seed ^ 0x7ab1e ^ k as u32);
            let v = Vec2::new(-sq.u.y, sq.u.x);
            for c in 0..if sq.r.min(sq.w) > 9.0 { 2u32 } else { 1 } {
                let set = sets[(h as usize + c as usize) % sets.len()];
                let step = set.1 * 2.0 + 0.5;
                // Round the square's edge from a side of its own.
                let ring: Vec<(Vec2, Vec2)> = (0..4u32)
                    .flat_map(|s| {
                        let s = (s + h + c * 2) % 4;
                        let (a, along, r, w) = if s % 2 == 0 { (sq.u, v, sq.r, sq.w) } else { (v, sq.u, sq.w, sq.r) };
                        let a = if s < 2 { a } else { -a };
                        let m = ((w - set.1) / step).floor().max(0.0) as i32;
                        (-m..=m).map(move |i| (a * (r - set.1 - 0.6) + along * (i as f32 * step), a))
                    })
                    .collect();
                let mut last: Option<(Vec2, Vec2)> = None;
                let mut n_here = 0;
                for (o, a) in ring {
                    if n_here == TABLES {
                        break;
                    }
                    let p = sq.c + o;
                    // The tables of one cafe stand together.
                    if last.is_some_and(|(q, _)| q.distance(p) > step * 2.5) {
                        continue;
                    }
                    if put(cx, &mut taken, &mut out, set, p, -a, hash32(h ^ c)) {
                        n_here += 1;
                        last = Some((p, a));
                    }
                }
                let (Some((p, a)), Some(si)) = (last, board) else { continue };
                n_cafes += 1;
                let Some(text) = cafes.deal() else { continue };
                let side = Vec2::new(-a.y, a.x);
                let spots = [1.0f32, -1.0].map(|s| p + side * s * (set.1 + 0.7) - a * 0.3);
                if let Some(q) = spots.into_iter().find(|&q| taken.free(cx, q, 0.35, 0.0)) {
                    let sd = &lib.signs[si];
                    cx.signs.push(Sign { at: Vec3::new(q.x, cx.f.height(q.x, q.y) + sd.centre_m, q.y), bearing: bearing(-a), style: si, text, arm: 0.0 });
                    taken.round.push((q, 0.4));
                    n_signs += 1;
                }
            }
        }
    }

    // Plan 2 towns only: the kits are shared with race worlds on plan 1.
    let wants_props = on_ground && plan.junctions.is_some();
    if !wants_props && !known_for.is_empty() {
        cx.warnings.push(format!("town {town}: `known_for` needs plan 2 and no walkways"));
    }
    let props = if wants_props { put_props(cx, town, plan, built, kit, known_for, &mut taken, &mut out, seed) } else { String::new() };

    // Lamp posts: by turns on either kerb, and at the corners of a square.
    let mut lamps: Vec<Vec2> = Vec::new();
    if let (true, Some(name)) = (on_ground, &kit.lamp) {
        match lib.structure(name) {
            None => cx.warnings.push(format!("town {town}: unknown structure {name}")),
            Some(d) => {
                // Those the world stood by hand count.
                for p in cx.placed.iter().filter(|p| p.def == d) {
                    let (x0, z0, x1, z1) = p.footprint(&cx.shapes);
                    lamps.push(Vec2::new((x0 + x1) as f32, (z0 + z1) as f32) * 0.125);
                }
                let mut spots: Vec<Vec2> = Vec::new();
                // A square's corner where a street comes in is no place for
                // a post: it stands near a wall.
                let by_wall = |p: Vec2| taken.walls.iter().any(|(_, _, r)| (0..r.len()).any(|i| seg_dist(r[i], r[(i + 1) % r.len()], p).0 < 4.5));
                for sq in &plan.plazas {
                    let v = Vec2::new(-sq.u.y, sq.u.x);
                    for (a, b) in [(1.0f32, 1.0f32), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
                        let p = sq.c + sq.u * a * (sq.r - 1.2) + v * b * (sq.w - 1.2);
                        if by_wall(p) {
                            spots.push(p);
                        }
                    }
                }
                for w in plan.ways.iter().filter(|w| (w.drawn || w.fixed) && w.pts.len() >= 2 && w.rank != rank::COUNTRY) {
                    let gap = kit.lamp_gap.max(LAMP_APART_M) * if matches!(w.rank, rank::LANE | rank::ALLEY) { 1.5 } else { 1.0 };
                    // On the pavement, or just off a lane that has none.
                    let off = w.half + if w.walk >= 0.8 { 0.45 } else { 0.7 };
                    let len: f32 = w.pts.windows(2).map(|s| s[0].distance(s[1])).sum();
                    // Midway between the street trees, which stand every 15 m
                    // from 4 m on.
                    let mut s = 11.5f32.min(len * 0.5);
                    let mut side = 1.0;
                    while s < len - 2.0 {
                        // A little either way, then across the street.
                        let try_at = [(s, side), (s + 2.0, side), (s - 2.0, side), (s, -side), (s + 2.0, -side)];
                        let hit = try_at.iter().filter_map(|&(s, side)| {
                            let (p, t) = along(&w.pts, s)?;
                            Some(p + Vec2::new(-t.y, t.x) * side * off)
                        });
                        if let Some(p) = hit.into_iter().find(|&p| lamps.iter().chain(&spots).all(|q| q.distance(p) >= LAMP_APART_M) && !plan.plazas.iter().any(|s| s.contains(p, 0.5)) && taken.free(cx, p, 0.3, 0.0)) {
                            spots.push(p);
                        }
                        side = -side;
                        s += gap;
                    }
                }
                let before = lamps.len();
                for (k, p) in spots.into_iter().enumerate() {
                    if lamps.iter().any(|q| q.distance(p) < LAMP_APART_M) || !taken.free(cx, p, 0.3, 0.0) {
                        continue;
                    }
                    if let Some(i) = cx.place(d, p, 0.0, &Default::default(), 0.0, hash32(seed ^ (0x1a00 + k as u32))) {
                        out.push(i);
                        lamps.push(p);
                    }
                }
                lamps.drain(..before);
            }
        }
    }
    let boxes = built.iter().filter(|b| b.flowers.is_some()).count();
    (out, format!("; {} lamp posts, {n_cafes} cafes with {tables} tables, {n_signs} signs, {boxes} houses with window boxes{props}", lamps.len()))
}

/// The structure a town's notices are pinned to.
const BOARD: &str = "notice_board";

/// The squares' centrepieces and stalls, what stands by the doors, and the
/// yards behind the houses.
#[allow(clippy::too_many_arguments)]
fn put_props(cx: &mut EventCtx, town: &str, plan: &Plan, built: &[Building], kit: &DressKit, known_for: &[String], taken: &mut Taken, out: &mut Vec<usize>, seed: u32) -> String {
    let lib = cx.lib;
    // A structure and half its width and depth, metres.
    let find = |cx: &mut EventCtx, names: &[String]| -> Vec<(usize, Vec2)> {
        names
            .iter()
            .filter_map(|n| {
                let d = lib.structure(n);
                if d.is_none() {
                    cx.warnings.push(format!("town {town}: unknown structure {n}"));
                }
                d.map(|d| (d, Vec2::new(lib.structures[d].size[0] as f32, lib.structures[d].size[2] as f32) * 0.125))
            })
            .collect()
    };
    let mut put = |cx: &mut EventCtx, taken: &mut Taken, d: (usize, Vec2), p: Vec2, face: Vec2, r: f32, h: u32| -> bool {
        if !taken.free(cx, p, r, LEAN_M * 0.5) {
            return false;
        }
        let Some(i) = cx.place(d.0, p, bearing(face), &Default::default(), 0.0, h) else { return false };
        out.push(i);
        taken.round.push((p, r + 0.2));
        true
    };
    let before = cx.placed.len();
    let (mut centres, mut stalls, mut things, mut yards) = (0, 0, 0, 0);
    let middle = find(cx, &kit.centre);
    let booths = find(cx, &kit.stalls);
    // What the town is known for takes the smallest square it fits, or the
    // next one up.
    for (k, d) in find(cx, known_for).into_iter().enumerate() {
        let r = d.1.length();
        let mut fits: Vec<_> = plan.plazas.iter().filter(|sq| sq.r.min(sq.w) > r).collect();
        fits.sort_by(|a, b| a.r.min(a.w).total_cmp(&b.r.min(b.w)));
        let stood = fits.into_iter().any(|sq| put(cx, taken, d, sq.c, -sq.u, r, hash32(seed ^ 0x4e0a ^ k as u32)));
        if stood {
            centres += 1;
        } else {
            cx.warnings.push(format!("town {town}: no square has room for its {}", lib.structures[d.0].name));
        }
    }
    for (k, sq) in plan.plazas.iter().enumerate() {
        let room = sq.r.min(sq.w);
        // A court's own centrepiece, or the world's, is there already.
        if !middle.is_empty() {
            for j in 0..middle.len() {
                let d = middle[(k + j) % middle.len()];
                let r = d.1.max_element();
                if room > r + 3.0 && put(cx, taken, d, sq.c, -sq.u, r, hash32(seed ^ 0xce17 ^ k as u32)) {
                    centres += 1;
                    break;
                }
            }
        }
        if k > 0 || booths.is_empty() || room < 7.0 {
            continue;
        }
        // The market: stalls in a ring that looks in on the middle, with
        // gaps to walk through.
        let ring = (room - 2.6).min(9.5);
        let n = ((ring * std::f32::consts::TAU) / 6.0).floor().clamp(3.0, 5.0) as u32;
        for i in 0..n {
            let a = (i as f32 + 0.5) / n as f32 * std::f32::consts::TAU;
            let o = sq.u * a.cos() + Vec2::new(-sq.u.y, sq.u.x) * a.sin();
            let d = booths[i as usize % booths.len()];
            // Never across a front door, or close enough to be in its way.
            let at = sq.c + o * ring;
            if built.iter().any(|b| crate::world::city::door_at(b).distance(at) < 4.0) {
                continue;
            }
            stalls += put(cx, taken, d, sq.c + o * ring, -o, d.1.max_element() * 0.9, hash32(seed ^ 0x57a1 ^ i)) as usize;
        }
    }
    // Every town has a notice board (game/town.rs): on the first square's
    // edge, or by the first door with room beside it.
    let has = cx.placed[before..].iter().any(|p| lib.structures[p.def].name == BOARD);
    if let (false, Some(&d)) = (has, find(cx, &[BOARD.to_string()]).first()) {
        let mut at: Vec<(Vec2, Vec2)> = Vec::new();
        if let Some(sq) = plan.plazas.first() {
            let room = sq.r.min(sq.w);
            for k in 0..16 {
                let a = (k as f32 + 0.25) * std::f32::consts::TAU / 16.0;
                let o = sq.u * a.cos() + Vec2::new(-sq.u.y, sq.u.x) * a.sin();
                at.push((sq.c + o * (room - 1.6).max(1.5), -o));
            }
        }
        for b in built.iter().filter(|b| !b.afloat) {
            let (p, n) = front(b, 1.6);
            at.push((p + n * 0.6, n));
        }
        things += at.into_iter().any(|(p, face)| put(cx, taken, d, p, face, 1.3, hash32(seed ^ 0xb0a2))) as usize;
    }
    // Every front: its middle, the way out, its length, how deep the
    // building behind it is, what it is and a number of its own.
    let mut fronts: Vec<(Vec2, Vec2, f32, f32, &'static str, u32, f32)> = Vec::new();
    for b in built.iter().filter(|b| !b.afloat) {
        let Some(ty) = b.make.as_ref().and_then(|m| m.ty) else { continue };
        let len = edge_len(b);
        let (mid, n) = front(b, len * 0.5);
        let deep = b.rings[0].iter().map(|q| (mid - *q).dot(n)).fold(0.0, f32::max);
        fronts.push((mid, n, len, deep, ty.key(), b.seed, b.door_t));
    }
    for s in &plan.sites {
        let n = crate::world::town::quarter_axis(s.turns);
        let (len, deep) = if n.x.abs() > 0.5 { (s.size.y, s.size.x) } else { (s.size.x, s.size.y) };
        // Only the houses: a landmark keeps its own ground clear.
        if len < 16.0 && deep < 16.0 {
            let h = hash32(seed ^ (s.at.x * 31.0 + s.at.y * 7.0) as i32 as u32);
            fronts.push((s.at + n * deep * 0.5, n, len, deep, "house", h, len * 0.5));
        }
    }
    let mut kinds: HashMap<&'static str, Vec<(usize, Vec2)>> = Default::default();
    let yard = find(cx, &kit.yard);
    for (mid, n, len, deep, key, h, door) in fronts {
        let along = Vec2::new(-n.y, n.x);
        if !kinds.contains_key(key) {
            let list = kit.clutter.get(key).cloned().unwrap_or_default();
            let l = find(cx, &list);
            kinds.insert(key, l);
        }
        let list = &kinds[key];
        // Always something by an inn, a smithy and a warehouse.
        let share = if matches!(key, "inn" | "smithy" | "warehouse") { 1.0 } else { kit.cluttered };
        if !list.is_empty() && roll(h, 71) < share {
            let want = if share == 1.0 { 3 } else { 1 + (roll(h, 72) < 0.3) as usize };
            let mut got = 0;
            for j in 0..list.len() {
                if got == want {
                    break;
                }
                let d = list[(roll(h, 73) * list.len() as f32) as usize % list.len()..].iter().chain(list).nth(j).copied().unwrap();
                // Against the wall, wherever along it there is room, clear
                // of the door.
                for t in [0.12f32, 0.88, 0.3, 0.7, 0.5] {
                    if (t * len - door).abs() < d.1.x + 0.9 && (t * len - (len - door)).abs() < d.1.x + 0.9 {
                        continue;
                    }
                    let r = d.1.max_element();
                    let at = mid + along * (t - 0.5) * len + n * (d.1.y + 0.45);
                    // Checked by its depth off the wall and its length along.
                    if (-1i32..=1).all(|s| taken.free(cx, at + along * (s as f32) * (r - d.1.y).max(0.0), d.1.y, LEAN_M * 0.5)) && put(cx, taken, d, at, n, d.1.y, hash32(h ^ j as u32)) {
                        taken.round.push((at, r));
                        got += 1;
                        break;
                    }
                }
            }
            things += got;
        }
        if !yard.is_empty() && matches!(key, "cottage" | "row_house" | "house" | "inn") && roll(h, 74) < kit.yards {
            let first = (roll(h, 75) * yard.len() as f32) as usize;
            for j in 0..yard.len() {
                let d = yard[(first + j) % yard.len()];
                let r = d.1.max_element();
                if [1.2f32, 3.5].iter().any(|&o| put(cx, taken, d, mid - n * (deep + o + r), -n, r, hash32(h ^ 0x9a4d))) {
                    yards += 1;
                    break;
                }
            }
        }
    }
    if centres + stalls + things + yards == 0 {
        return String::new();
    }
    format!(", {centres} squares with something in the middle, {stalls} stalls, {things} things by doors, {yards} yards in use")
}

/// The middle of placed structure `i`.
fn cafe_at(cx: &EventCtx, i: usize) -> Vec2 {
    let (x0, z0, x1, z1) = cx.placed[i].footprint(&cx.shapes);
    Vec2::new((x0 + x1) as f32, (z0 + z1) as f32) * 0.125
}

/// The point `s` m along `pts` and the way it runs there.
fn along(pts: &[Vec2], mut s: f32) -> Option<(Vec2, Vec2)> {
    for w in pts.windows(2) {
        let l = w[0].distance(w[1]);
        if s <= l && l > 1e-3 {
            let t = (w[1] - w[0]) / l;
            return (s >= 0.0).then_some((w[0] + t * s, t));
        }
        s -= l;
    }
    None
}

fn edge_len(b: &Building) -> f32 {
    let r = &b.rings[0];
    r[b.door_edge].distance(r[(b.door_edge + 1) % r.len()])
}

/// A point `t` m along a building's front, and the way out from it.
fn front(b: &Building, t: f32) -> (Vec2, Vec2) {
    let r = &b.rings[0];
    let (p, q) = (r[b.door_edge], r[(b.door_edge + 1) % r.len()]);
    let u = (q - p).normalize_or_zero();
    let n = Vec2::new(-u.y, u.x);
    let mid = (p + q) * 0.5;
    let n = if in_ring(r, mid + n * 0.2) { -n } else { n };
    (p + u * t, n)
}
