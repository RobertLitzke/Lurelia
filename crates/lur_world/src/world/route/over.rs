//! Where a graded road leaves the land: water it is carried over from bank
//! to bank (`KitDef::over_water`), and hillsides it is held down to.

use crate::world::chronicle::geom::{smoothed_ground, GAP};
use crate::world::fields::Fields;
use crate::world::noise::smoothstep;
use glam::Vec2;

/// A graded line ready to lay: points at most a metre apart, the surface
/// height at each, and which are on a deck from one bank to the other.
pub struct Graded {
    pub line: Vec<Vec2>,
    pub base: Vec<f32>,
    pub deck: Vec<bool>,
}

/// How a kit bridges water: metres of air under the deck, the deck's own
/// thickness, the deepest water it fords instead, and the longest deck.
pub struct Over {
    pub clear: f32,
    pub slab: f32,
    pub ford: f32,
    pub max_span: f32,
    /// Circles (middle, radius) where another bridge stands already.
    pub keep: Vec<(Vec2, f32)>,
}

/// Dry ground shorter than this between two reaches of water is crossed by
/// one deck, metres.
const ISLET: f32 = 16.0;
/// How far back from the water a deck's end may be moved along the line to
/// make the deck shorter or straighter, metres.
const BANK_REACH: usize = 14;
/// The most the lower bank is built up to its bridge, metres, but where the
/// water needs more.
const BANK_FILL: f32 = 2.5;
/// The approach runs straight on from the deck for this long, metres.
const LEAD: usize = 8;
/// ...and bends to it over this many metres before that.
const BEND: usize = 18;
/// The approach climbs to the deck over this many metres.
const EASE: f32 = 24.0;

/// Points at most a metre apart along the line.
fn fine(line: &[Vec2]) -> Vec<Vec2> {
    let mut out = vec![line[0]];
    for w in line.windows(2) {
        let n = (w[0].distance(w[1]) / 0.99).ceil().max(1.0) as usize;
        out.extend((1..=n).map(|j| w[0].lerp(w[1], j as f32 / n as f32)));
    }
    out
}

/// The grade of a line on the land: smoothed over `smooth` m, held down to
/// the hill where that would fly it off one (`hug`), and with `over`
/// carried level from bank to bank over any water it crosses.
pub fn graded(f: &Fields, line: &[Vec2], smooth: f32, over: Option<Over>, half: f32) -> Graded {
    let plain = |line: Vec<Vec2>| {
        let mut base = smoothed_ground(f, &line, smooth, false);
        hug(f, &line, &mut base);
        base
    };
    let Some(over) = over else {
        let line = line.to_vec();
        let base = plain(line.clone());
        let deck = vec![false; line.len()];
        return Graded { line, base, deck };
    };
    let (line, decks) = bank_to_bank(f, &fine(line), half, &over);
    let mut base = plain(line.clone());
    let mut deck = vec![false; line.len()];
    let mut along = vec![0.0f32; line.len()];
    for k in 1..line.len() {
        along[k] = along[k - 1] + line[k - 1].distance(line[k]);
    }
    let mut held = Vec::new();
    for &(a, b) in &decks {
        let level = line[a..=b].iter().filter_map(|p| f.standing_water(f.idx(p.x, p.y))).fold(f32::MIN, f32::max);
        let banks = [a, b].map(|k| f.height(line[k].x, line[k].y));
        // Level with the higher bank, but no more over the lower one than
        // is banked up to it.
        let seat = banks[0].max(banks[1]).min(banks[0].min(banks[1]) + BANK_FILL);
        held.push((a, b, seat.max(level + over.clear + over.slab)));
    }
    for &(a, b, y) in &held {
        for k in 0..line.len() {
            let off = (along[a] - along[k]).max(along[k] - along[b]).max(0.0);
            if off < EASE {
                base[k] = y + (base[k] - y) * smoothstep(0.0, EASE, off);
            }
        }
    }
    // A low bank: the approach is an embankment, not more deck.
    for (k, p) in line.iter().enumerate() {
        let near = held.iter().any(|&(a, b, _)| (along[a] - along[k]).max(along[k] - along[b]) < EASE);
        if near && !super::wet(f, f.idx(p.x, p.y)) {
            base[k] = base[k].min(f.height(p.x, p.y) + GAP - 0.01);
        }
    }
    // Decks last, so one bridge's approach never bends the next one's deck.
    for &(a, b, y) in &held {
        base[a..=b].fill(y);
        deck[a..=b].fill(true);
    }
    Graded { line, base, deck }
}

/// The line with each stretch over water made one straight deck between two
/// dry banks, its approaches bent to meet it square; and where the decks are.
fn bank_to_bank(f: &Fields, line: &[Vec2], half: f32, over: &Over) -> (Vec<Vec2>, Vec<(usize, usize)>) {
    let n = line.len();
    let wet_at = |p: Vec2| super::wet(f, f.idx(p.x, p.y));
    let wet: Vec<bool> = (0..n)
        .map(|k| {
            let d = (line[(k + 1).min(n - 1)] - line[k.saturating_sub(1)]).normalize_or_zero();
            let side = Vec2::new(-d.y, d.x) * half;
            [Vec2::ZERO, side, -side].iter().any(|&o| wet_at(line[k] + o))
        })
        .collect();
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for k in (0..n).filter(|&k| wet[k]) {
        match runs.last_mut() {
            Some(r) if (k - r.1) as f32 <= ISLET => r.1 = k,
            _ => runs.push((k, k)),
        }
    }
    let mut out: Vec<Vec2> = Vec::new();
    let mut decks = Vec::new();
    // Points before this are already in `out`.
    let mut from = 0usize;
    for (r, &(i0, i1)) in runs.iter().enumerate() {
        let deep = line[i0..=i1].iter().map(|p| f.idx(p.x, p.y)).filter_map(|i| f.standing_water(i).map(|l| l - f.h[i])).fold(0.0, f32::max);
        if deep <= over.ford {
            continue;
        }
        // A line that starts or ends in the water (a landing) is left alone.
        let limit = runs.get(r + 1).map_or(n - 1, |next| (i1 + next.0) / 2);
        if i0 < from + 2 || i1 + 2 > limit {
            continue;
        }
        if over.keep.iter().any(|&(at, r)| at.distance(line[(i0 + i1) / 2]) < r) || skirts(f, line[i0 - 1], line[i1 + 1]) {
            continue;
        }
        let heading = |k: usize| (line[(k + 4).min(n - 1)] - line[k.saturating_sub(4)]).normalize_or_zero();
        let mut best: Option<(f32, usize, usize)> = None;
        for a in (from + 1).max(i0.saturating_sub(BANK_REACH))..i0 {
            for b in i1 + 1..=(i1 + BANK_REACH).min(limit) {
                let v = line[b] - line[a];
                let len = v.length();
                if wet[a] || wet[b] || len < 1.0 || len > over.max_span {
                    continue;
                }
                let d = v / len;
                let turn = |k: usize| d.dot(heading(k)).clamp(-1.0, 1.0).acos().to_degrees();
                let level = f.height(line[a].x, line[a].y) - f.height(line[b].x, line[b].y);
                let score = len + 0.25 * (turn(a) + turn(b)) + 1.5 * level.abs();
                if best.is_none_or(|s| score < s.0) {
                    best = Some((score, a, b));
                }
            }
        }
        let Some((_, a, b)) = best else { continue };
        let (ta, tb) = (line[a], line[b]);
        let d = (tb - ta).normalize_or_zero();
        // In: along the line to `BEND` m short, then a curve into the lead.
        let start = a.saturating_sub(BEND + LEAD).max(from);
        out.extend_from_slice(&line[from..start]);
        out.extend(approach(line[start], heading(start), ta, d, &wet_at));
        let first = out.len();
        out.push(ta);
        let steps = (ta.distance(tb) / 0.99).ceil().max(1.0) as usize;
        out.extend((1..=steps).map(|j| ta.lerp(tb, j as f32 / steps as f32)));
        decks.push((first, out.len() - 1));
        // Out: the same, run backwards.
        let end = (b + BEND + LEAD).min(limit);
        let mut away = approach(line[end], -heading(end), tb, -d, &wet_at);
        away.reverse();
        out.extend(away);
        from = end + 1;
    }
    out.extend_from_slice(&line[from.min(n)..]);
    (out, decks)
}

/// Is there a dry way round from `a` to `b` close by? Then the line only
/// runs through the edge of the water, and needs no bridge there.
fn skirts(f: &Fields, a: Vec2, b: Vec2) -> bool {
    let mid = (a + b) * 0.5;
    let r = (a.distance(b) * 0.5 + 12.0).ceil() as i32;
    let w = (2 * r + 1) as usize;
    let at = |p: Vec2| ((p.x - mid.x).round() as i32, (p.y - mid.y).round() as i32);
    let dry = |(x, z): (i32, i32)| !super::wet(f, f.idx(mid.x + x as f32, mid.y + z as f32));
    let id = |(x, z): (i32, i32)| (z + r) as usize * w + (x + r) as usize;
    let mut seen = vec![false; w * w];
    let mut next = vec![at(a)];
    seen[id(at(a))] = true;
    let goal = at(b);
    while let Some((x, z)) = next.pop() {
        if (x - goal.0).abs() <= 1 && (z - goal.1).abs() <= 1 {
            return true;
        }
        for q in [(x + 1, z), (x - 1, z), (x, z + 1), (x, z - 1)] {
            if q.0.abs() <= r && q.1.abs() <= r && !seen[id(q)] && dry(q) {
                seen[id(q)] = true;
                next.push(q);
            }
        }
    }
    false
}

/// From `p`, heading along `t`, round to `tip` and into it along `d`, its
/// last `LEAD` m straight: points about a metre apart, the tip left off.
/// Straight there where the curve would run into the water.
fn approach(p: Vec2, t: Vec2, tip: Vec2, d: Vec2, wet: &dyn Fn(Vec2) -> bool) -> Vec<Vec2> {
    let lead = tip - d * LEAD as f32;
    let straight = |a: Vec2, b: Vec2| {
        let n = (a.distance(b) / 0.99).ceil().max(1.0) as usize;
        (0..n).map(move |j| a.lerp(b, j as f32 / n as f32))
    };
    if p.distance(tip) > LEAD as f32 + 2.0 {
        let k = p.distance(lead) * 0.4;
        let (c1, c2) = (p + t * k, lead - d * k);
        let n = (p.distance(lead) * 1.2).ceil().max(2.0) as usize;
        let mut out: Vec<Vec2> = (0..n)
            .map(|j| {
                let u = j as f32 / n as f32;
                let v = 1.0 - u;
                p * (v * v * v) + c1 * (3.0 * v * v * u) + c2 * (3.0 * v * u * u) + lead * (u * u * u)
            })
            .collect();
        out.extend(straight(lead, tip));
        if !out.iter().any(|&q| wet(q)) {
            return out;
        }
    }
    straight(p, tip).collect()
}

/// Bring a grade back down to the land where flying it would be no bridge:
/// at a switchback, where the smoothing averages the two legs, and down a
/// face with nothing on the far side to land on. A flying stretch is kept
/// when it is fairly straight and its two ends are near one height, or when
/// there is water under it.
fn hug(f: &Fields, line: &[Vec2], base: &mut [f32]) {
    let n = line.len();
    if n < 3 {
        return;
    }
    let raw: Vec<f32> = line.iter().map(|p| f.height(p.x, p.y)).collect();
    // The ground over 4 m each way, and never more than 2 m over it.
    let low: Vec<f32> = (0..n)
        .map(|k| {
            let (mut sum, mut cnt) = (0.0, 0.0);
            for j in k.saturating_sub(4)..=(k + 4).min(n - 1) {
                let w = 5.0 - (j as f32 - k as f32).abs();
                sum += raw[j] * w;
                cnt += w;
            }
            (sum / cnt).min(raw[k] + 2.0).max(f.sea + 0.6)
        })
        .collect();
    for _ in 0..3 {
        let mut bad = Vec::new();
        let mut k = 0;
        while k < n {
            if raw[k] >= base[k] - GAP {
                k += 1;
                continue;
            }
            let a = k;
            while k < n && raw[k] < base[k] - GAP {
                k += 1;
            }
            let (i, j) = (a.saturating_sub(1), k.min(n - 1));
            if (a..k).any(|m| super::wet(f, f.idx(line[m].x, line[m].y))) {
                continue;
            }
            let run: f32 = line[i..=j].windows(2).map(|w| w[0].distance(w[1])).sum();
            // A dip hardly deeper than what is filled anyway, and short:
            // lowered just enough to be filled.
            if run < 6.0 && (a..k).all(|m| base[m] - raw[m] < GAP + 1.5) {
                for m in a..k {
                    base[m] = raw[m] + GAP - 0.01;
                }
                continue;
            }
            let bent = run > line[i].distance(line[j]) * 1.15;
            let steep = (base[j] - base[i]).abs() > run * 0.3;
            if bent || steep {
                bad.push((a, k));
            }
        }
        if bad.is_empty() {
            return;
        }
        for (a, b) in bad {
            for m in a.saturating_sub(12)..(b + 12).min(n) {
                let off = a.saturating_sub(m).max((m + 1).saturating_sub(b)) as f32;
                base[m] += (low[m] - base[m]) * smoothstep(13.0, 0.0, off);
            }
        }
    }
}
