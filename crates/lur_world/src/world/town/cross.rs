//! Crossings sited before the streets that use them. Only on settled water
//! (`Ground::settled`); on the old order nothing here runs.
//!
//! A crossing (`Cross`) is a straight deck square to the water's line within
//! `SQUARE_DEG`, from one bank to the other, with `APPROACH` m of dry ground
//! straight off each end that climbs no more than 1 in 8 over its first
//! `BANK_RUN` m. The main roads are found as before and each of their wet
//! stretches is moved to the best crossing within `SHIFT` m along the bank
//! (`fit_mains`), the road re-laid straight onto it. Then the town takes
//! more, `SPACING` m apart, where both ends land in the town (`more`), each
//! laid as a street from the first street off one end to the first off the
//! other (`lay`). No other street crosses water: the district layouts stop
//! at it, and no junction or street end is left within `KEEP_OFF` m of it
//! (`keep_off`).

use super::graph::{seg_foot, Graph};
use super::{Districts, Ground, ABUTMENT};
use glam::Vec2;

/// A deck is square to the water's line within this, degrees.
pub const SQUARE_DEG: f32 = 20.0;
/// How far the street runs straight on the deck's axis off each end, metres.
pub const APPROACH: f32 = 12.0;
/// Over this much of each approach the bank may rise no more than
/// `BANK_GRADE`, metres.
pub const BANK_RUN: f32 = 8.0;
pub const BANK_GRADE: f32 = 1.0 / 8.0;
/// How far along the bank a crossing may move from where a road wanted it,
/// metres.
pub const SHIFT: f32 = 20.0;
/// The widest water a town street bridges, metres.
pub const MAX_WATER: f32 = 60.0;
/// The widest water the town bridges for its own streets (not a main road),
/// metres.
const MAX_TOWN_WATER: f32 = 45.0;
/// The town's own crossings stand at least this far apart, metres.
pub const SPACING: f32 = 70.0;
/// No junction or street end this close to water, metres (the audit's
/// `crossing::JUNCTION_WET` is 1.5 m, from the cells' middles).
pub const KEEP_OFF: f32 = 2.5;
/// Land narrower than this inside water is still the water's (an island a
/// deck passes over), metres.
const DRY_RUN: f32 = 3.0;
/// How far round a deck the water's banks are read for its line, as the
/// audit reads them (`crossing::skew`), metres.
const LINE_REACH: f32 = 25.0;
/// How far a street off a crossing may run on to meet another, metres.
const REACH_ON: f32 = 40.0;

/// Whether crossings are sited for this ground: on settled water.
pub fn on(ground: &dyn Ground) -> bool {
    ground.settled()
}

/// The water a town sees, on a metre grid that matches the world's cells,
/// with each cell's distance to the nearest water.
pub struct Water {
    lo: Vec2,
    w: usize,
    h: usize,
    wet: Vec<bool>,
    dist: Vec<f32>,
    /// The ground's height in each cell.
    ht: Vec<f32>,
}

impl Water {
    /// The water between `lo` and `hi` (clamped to the world).
    pub fn new(ground: &dyn Ground, lo: Vec2, hi: Vec2) -> Water {
        let lo = lo.max(Vec2::ZERO).floor();
        let hi = hi.min(Vec2::splat(ground.size())).ceil();
        let w = ((hi.x - lo.x).max(1.0)) as usize;
        let h = ((hi.y - lo.y).max(1.0)) as usize;
        let wet: Vec<bool> = (0..w * h).map(|i| ground.wet(lo + Vec2::new((i % w) as f32 + 0.5, (i / w) as f32 + 0.5))).collect();
        let dist = super::extent::chamfer(w, h, 1.0, |i| wet[i]);
        let ht: Vec<f32> = (0..w * h).map(|i| ground.height(lo + Vec2::new((i % w) as f32 + 0.5, (i / w) as f32 + 0.5))).collect();
        Water { lo, w, h, wet, dist, ht }
    }

    fn cell(&self, p: Vec2) -> Option<usize> {
        let q = p - self.lo;
        (q.x >= 0.0 && q.y >= 0.0 && (q.x as usize) < self.w && (q.y as usize) < self.h).then(|| q.y as usize * self.w + q.x as usize)
    }

    fn wet_xz(&self, x: i64, z: i64) -> bool {
        x >= 0 && z >= 0 && (x as usize) < self.w && (z as usize) < self.h && self.wet[z as usize * self.w + x as usize]
    }

    /// Water at `p` (nothing outside the grid).
    pub fn wet(&self, p: Vec2) -> bool {
        self.cell(p).is_some_and(|i| self.wet[i])
    }

    /// Metres from `p`'s cell to the nearest water (far outside the grid).
    pub fn dist(&self, p: Vec2) -> f32 {
        self.cell(p).map_or(f32::MAX, |i| self.dist[i])
    }

    /// The ground's height at `p` (0 outside the grid).
    pub fn height(&self, p: Vec2) -> f32 {
        self.cell(p).map_or(0.0, |i| self.ht[i])
    }

    /// Whether the straight line from `a` to `b` passes over water.
    pub fn crosses(&self, a: Vec2, b: Vec2) -> bool {
        let n = (a.distance(b) / 0.5).ceil().max(1.0) as usize;
        (0..=n).any(|j| self.wet(a.lerp(b, j as f32 / n as f32)))
    }

    /// The line the water's banks run along within `r` m of `c`: the long
    /// axis of the bank cells (water beside dry ground), as the audit reads
    /// it. None where they don't run clearly one way.
    pub fn line(&self, c: Vec2, r: f32) -> Option<Vec2> {
        let (x0, z0) = ((c.x - r - self.lo.x).floor() as i64, (c.y - r - self.lo.y).floor() as i64);
        let (x1, z1) = ((c.x + r - self.lo.x).ceil() as i64, (c.y + r - self.lo.y).ceil() as i64);
        let mut bank = Vec::new();
        for z in z0..=z1 {
            for x in x0..=x1 {
                let p = self.lo + Vec2::new(x as f32 + 0.5, z as f32 + 0.5);
                if p.distance(c) <= r && self.wet_xz(x, z) && [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|(dx, dz)| !self.wet_xz(x + dx, z + dz)) {
                    bank.push(p);
                }
            }
        }
        if bank.len() < 12 {
            return None;
        }
        let m = bank.iter().copied().sum::<Vec2>() / bank.len() as f32;
        let (mut sxx, mut sxz, mut szz) = (0.0f32, 0.0f32, 0.0f32);
        for p in &bank {
            let d = *p - m;
            sxx += d.x * d.x;
            sxz += d.x * d.y;
            szz += d.y * d.y;
        }
        let (tr, det) = (sxx + szz, sxx * szz - sxz * sxz);
        let disc = (tr * tr * 0.25 - det).max(0.0).sqrt();
        let (l1, l2) = (tr * 0.5 + disc, tr * 0.5 - disc);
        if l1 < 2.5 * l2.max(1e-3) {
            return None;
        }
        Some(if sxz.abs() > 1e-6 { Vec2::new(l1 - szz, sxz).normalize_or_zero() } else if sxx >= szz { Vec2::X } else { Vec2::Y })
    }

    /// From dry `p`, the way to the nearest water: down the distance to it,
    /// read 1.5 m either side (no farther, or across a stream 3 m wide the
    /// far bank's distance would count). None in the water or far from it.
    pub fn toward(&self, p: Vec2) -> Option<Vec2> {
        let d = |q: Vec2| self.dist(q).min(1e4);
        if self.wet(p) || d(p) > 12.0 {
            return None;
        }
        let g = Vec2::new(d(p + Vec2::X * 1.5) - d(p - Vec2::X * 1.5), d(p + Vec2::Y * 1.5) - d(p - Vec2::Y * 1.5));
        let n = -g.normalize_or_zero();
        (n != Vec2::ZERO).then_some(n)
    }

    /// From `p` along `n`: how far to the water (no farther than `lead`),
    /// and how far to the dry ground past it, where `DRY_RUN` m of dry
    /// ground starts; None without both within `MAX_WATER` m.
    fn cast(&self, p: Vec2, n: Vec2, lead: f32) -> Option<(f32, f32)> {
        const S: f32 = 0.25;
        let mut s = 0.0;
        while !self.wet(p + n * s) {
            s += S;
            if s > lead {
                return None;
            }
        }
        let wa = s;
        let mut dry: Option<f32> = None;
        loop {
            s += S;
            if s - wa > MAX_WATER + DRY_RUN {
                return None;
            }
            if self.cell(p + n * s).is_none() {
                return None;
            }
            if self.wet(p + n * s) {
                dry = None;
            } else {
                let d0 = *dry.get_or_insert(s);
                if s - d0 >= DRY_RUN {
                    return Some((wa, d0));
                }
            }
        }
    }
}

/// A crossing: a straight deck from `a` to `b`, each end `ABUTMENT` m up
/// its bank, over `water` m of water.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cross {
    pub a: Vec2,
    pub b: Vec2,
    pub water: f32,
    /// The steepest the ground rises off either end over `BANK_RUN` m
    /// (`BANK_GRADE` or less is a good site; up to `STEEP_BANK` the town
    /// cuts and fills more to meet it).
    pub grade: f32,
}

impl Cross {
    /// The deck's axis, from `a` to `b`.
    pub fn axis(&self) -> Vec2 {
        (self.b - self.a).normalize_or_zero()
    }

    pub fn mid(&self) -> Vec2 {
        (self.a + self.b) * 0.5
    }

    /// The street over it: `run` m straight off `a`, the deck, and `run` m
    /// straight off `b`.
    pub fn line(&self, run: f32) -> [Vec2; 4] {
        let u = self.axis();
        [self.a - u * run, self.a, self.b, self.b + u * run]
    }

    /// The same crossing taken from `b` to `a`.
    pub fn flip(&self) -> Cross {
        Cross { a: self.b, b: self.a, ..*self }
    }
}

/// The steepest bank a crossing is sited on when no gentler one is near,
/// rising this much a metre over `BANK_RUN` m.
pub const STEEP_BANK: f32 = 1.0 / 5.0;

/// A crossing off the bank at `p` (dry, beside water), square to the
/// water's line, if one can stand there: the water no wider than
/// `MAX_WATER`, each approach dry and straight, and the banks no steeper
/// than `STEEP_BANK` where the deck lands.
pub fn from_bank(water: &Water, ground: &dyn Ground, p: Vec2) -> Option<Cross> {
    // Toward the water first: down the slope of the distance to it. The
    // banks' long axis is no use here, since within a few tens of metres of
    // a river as wide as itself both banks make a blob, not a line.
    let n0 = water.toward(p)?;
    let (wa, wb) = water.cast(p, n0, 3.0)?;
    let mut n = n0;
    let mut c = p + n * (wa + wb) * 0.5;
    // Square to the line read round the deck's middle, as the audit reads
    // it; where that can't be told, square to both banks (the near bank's
    // normal and the far one's, averaged).
    if let Some(al) = water.line(c, (wb - wa) * 0.5 + ABUTMENT + LINE_REACH) {
        let m = Vec2::new(-al.y, al.x);
        n = if m.dot(n) >= 0.0 { m } else { -m };
    } else if let Some(nf) = water.toward(p + n * (wb + 0.5)) {
        let m = (n - nf).normalize_or_zero();
        if m != Vec2::ZERO {
            n = m;
        }
    }
    if !water.wet(c) {
        // An island in the middle: start again from the near edge.
        c = p + n * (wa + 0.5);
        if !water.wet(c) {
            return None;
        }
    }
    let (_, back) = water.cast(c, -n, 0.0)?;
    let (_, fwd) = water.cast(c, n, 0.0)?;
    let near = c - n * back;
    let far = c + n * fwd;
    let width = back + fwd;
    if width > MAX_WATER {
        return None;
    }
    let mut cr = Cross { a: near - n * ABUTMENT, b: far + n * ABUTMENT, water: width, grade: 0.0 };
    if skew(water, &cr).is_some_and(|d| d > SQUARE_DEG) {
        return None;
    }
    // A river cut below its plain has a steep bank: the deck reaches on
    // over it to where the ground off its end is gentle.
    let u = cr.axis();
    let (sa, ga) = seat(ground, cr.a, -u);
    let (sb, gb) = seat(ground, cr.b, u);
    cr.a -= u * sa;
    cr.b += u * sb;
    cr.grade = ga.max(gb);
    (approaches_dry(water, &cr) && cr.grade <= STEEP_BANK + 1e-3).then_some(cr)
}

/// How far off square to the water's line the crossing is, degrees (None
/// where the line can't be told).
pub fn skew(water: &Water, cr: &Cross) -> Option<f32> {
    let al = water.line(cr.mid(), cr.a.distance(cr.b) * 0.5 + LINE_REACH)?;
    Some(cr.axis().dot(al).abs().clamp(0.0, 1.0).asin().to_degrees())
}

/// Each end has `APPROACH` m of dry ground straight off it, with no water
/// close beside it past the first few metres.
fn approaches_dry(water: &Water, cr: &Cross) -> bool {
    let u = cr.axis();
    let side = Vec2::new(-u.y, u.x);
    for (e, o) in [(cr.a, -u), (cr.b, u)] {
        let mut s = 0.0;
        while s <= APPROACH {
            let q = e + o * s;
            if water.cell(q).is_none() || water.wet(q) {
                return false;
            }
            if s >= 4.0 && (water.wet(q + side * 3.0) || water.wet(q - side * 3.0)) {
                return false;
            }
            s += 1.0;
        }
    }
    true
}

/// The steepest the ground climbs off a crossing's end `e` (the street
/// running on along `o`), as a rise a metre: over its first `BANK_RUN` m
/// and over the whole approach.
fn end_grade(ground: &dyn Ground, e: Vec2, o: Vec2) -> f32 {
    let h0 = ground.height(e);
    let rise = |d: f32| (ground.height(e + o * d) - h0).abs() / d;
    rise(BANK_RUN).max(rise(APPROACH))
}

/// How far past the bank (at most `BANK_REACH` m) a deck's end `e` moves
/// along `o` to sit on gentle ground: the first place the street off it
/// climbs no more than `BANK_GRADE`, else the gentlest. And that grade.
fn seat(ground: &dyn Ground, e: Vec2, o: Vec2) -> (f32, f32) {
    let mut best = (0.0, end_grade(ground, e, o));
    let mut s = 0.0;
    while best.1 > BANK_GRADE + 1e-3 && s < BANK_REACH {
        s += 0.5;
        let g = end_grade(ground, e + o * s, o);
        if g < best.1 - 0.01 {
            best = (s, g);
        }
    }
    best
}

/// The farthest a deck reaches on past the water's edge and `ABUTMENT` to
/// sit on gentle ground, metres each end: the side of a gully 10 m deep at
/// 1 in 2 (Lynford's south gate road, 705,1005 in townlab).
pub const BANK_REACH: f32 = 24.0;

/// Every crossing that can stand between `lo` and `hi`, one off each bank
/// cell (every other one missed a bank that runs on the diagonal).
pub fn candidates(water: &Water, ground: &dyn Ground, lo: Vec2, hi: Vec2, keep: &dyn Fn(Vec2) -> bool) -> Vec<Cross> {
    let (x0, z0) = (((lo.x - water.lo.x).max(1.0)) as i64, ((lo.y - water.lo.y).max(1.0)) as i64);
    let (x1, z1) = (((hi.x - water.lo.x) as i64).min(water.w as i64 - 2), ((hi.y - water.lo.y) as i64).min(water.h as i64 - 2));
    let mut out = Vec::new();
    let mut z = z0;
    while z <= z1 {
        let mut x = x0;
        while x <= x1 {
            if !water.wet_xz(x, z) && [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|(dx, dz)| water.wet_xz(x + dx, z + dz)) {
                let p = water.lo + Vec2::new(x as f32 + 0.5, z as f32 + 0.5);
                if let Some(c) = keep(p).then(|| from_bank(water, ground, p)).flatten() {
                    out.push(c);
                }
            }
            x += 1;
        }
        z += 1;
    }
    out
}

/// What a bank steeper than `BANK_GRADE` costs a site in the choosing, as
/// metres of distance: a gentle site 20 m off beats a steep one at hand.
fn steepness(c: &Cross) -> f32 {
    (c.grade - BANK_GRADE).max(0.0) * 400.0
}

/// The length of a polyline.
fn length(pts: &[Vec2]) -> f32 {
    pts.windows(2).map(|w| w[0].distance(w[1])).sum()
}

/// Is the crossing `c` of a line (stations along it) one of `sited`? Its
/// water lies on the deck's line, between its ends.
fn is_sited(line: &[Vec2], c: &super::Crossing, sited: &[Cross]) -> bool {
    // Both edges of the water and its middle on the deck: a road that runs
    // down the river and passes over a deck's middle is not on it.
    let ps = [c.wa, (c.wa + c.wb) * 0.5, c.wb].map(|s| super::lots::point_at(line, s).0);
    sited.iter().any(|s| ps.iter().all(|&p| seg_foot(s.a, s.b, p).0 < 1.5))
}

/// The main roads with each crossing of water moved to a sited crossing:
/// one already sited for another road within `SPACING` m, else the best
/// within `SHIFT` m along the bank (then within three times that). The
/// road is re-laid straight onto the deck for `APPROACH` m each side.
/// Returns the roads, the crossings sited, and notes for wet stretches no
/// crossing could be found for (those stay as the road found them).
pub fn fit_mains(lines: &[Vec<Vec2>], water: &Water, ground: &dyn Ground, shared: &[Cross]) -> (Vec<Vec<Vec2>>, Vec<Cross>, Vec<String>) {
    // Another town's decks come first: a road crossing within 20 m of one
    // takes it (`Spec::shared`); those no road takes are left out.
    const SHARE: f32 = 20.0;
    let mut sited: Vec<Cross> = shared.to_vec();
    let mut used = vec![false; shared.len()];
    let mut notes = Vec::new();
    let mut out = Vec::new();
    for line in lines {
        let mut line = line.clone();
        let mut skip: Vec<Vec2> = Vec::new();
        for _ in 0..16 {
            let wet: Vec<bool> = line.iter().map(|&p| water.wet(p)).collect();
            let crs = super::crossings(&line, &wet, 3.0, &|p| water.wet(p));
            let Some(cr) = crs.iter().find(|c| {
                let m = super::lots::point_at(&line, (c.wa + c.wb) * 0.5).0;
                !c.open[0] && !c.open[1] && !is_sited(&line, c, &sited) && skip.iter().all(|q| q.distance(m) > 1.0)
            }) else {
                break;
            };
            let m = super::lots::point_at(&line, (cr.wa + cr.wb) * 0.5).0;
            let d = (super::lots::point_at(&line, cr.b).0 - super::lots::point_at(&line, cr.a).0).normalize_or_zero();
            let score = |s: &Cross| s.mid().distance(m) + s.water * 0.5 + s.axis().dot(d).abs().clamp(0.0, 1.0).acos().to_degrees().min(90.0) * 0.1 + steepness(s);
            let pick = sited
                .iter()
                .filter(|s| s.mid().distance(m) < if shared.contains(s) { SHARE } else { SPACING })
                .min_by(|x, y| x.mid().distance(m).total_cmp(&y.mid().distance(m)))
                .copied()
                .or_else(|| {
                    let reach = SHIFT * 3.0 + MAX_WATER * 0.5 + ABUTMENT;
                    let cands = candidates(water, ground, m - Vec2::splat(reach), m + Vec2::splat(reach), &|_| true);
                    [SHIFT, SHIFT * 3.0].into_iter().find_map(|r| cands.iter().filter(|s| s.mid().distance(m) <= r + s.water * 0.5).min_by(|x, y| score(x).total_cmp(&score(y))).copied())
                });
            let Some(site) = pick else {
                notes.push(format!("a road crosses water at {:.0},{:.0} where no crossing can stand", m.x, m.y));
                skip.push(m);
                continue;
            };
            match splice(&line, cr, &site, water) {
                Some(l) => {
                    line = l;
                    if let Some(k) = shared.iter().position(|s| *s == site) {
                        used[k] = true;
                    }
                    if !sited.contains(&site) {
                        sited.push(site);
                    }
                }
                None => skip.push(m),
            }
        }
        out.push(line);
    }
    let mut k = 0;
    sited.retain(|_| {
        k += 1;
        k > used.len() || used[k - 1]
    });
    (out, sited, notes)
}

/// `line` (points about 6 m apart) with its crossing `cr` replaced by the
/// sited crossing `site`: the road runs to the near approach's end, straight
/// over the deck, and from the far approach's end back to where it went.
pub fn splice(line: &[Vec2], cr: &super::Crossing, site: &Cross, water: &Water) -> Option<Vec<Vec2>> {
    let n = line.len();
    let mut cum = vec![0.0f32; n];
    for k in 1..n {
        cum[k] = cum[k - 1] + line[k - 1].distance(line[k]);
    }
    let before = super::lots::point_at(line, cr.a).0;
    let s = if before.distance(site.a) <= before.distance(site.b) { *site } else { site.flip() };
    let [an, _, _, af] = s.line(APPROACH);
    let u = s.axis();
    // The last point before the water that comes toward the approach's
    // end, and the first after it that leads away from the far one.
    let j0 = (0..n).filter(|&k| cum[k] < cr.a - 0.5 && (an - line[k]).dot(u) >= 2.0).min_by(|&x, &y| line[x].distance(an).total_cmp(&line[y].distance(an)));
    let j1 = (0..n).filter(|&k| cum[k] > cr.b + 0.5 && (line[k] - af).dot(u) >= 2.0).min_by(|&x, &y| line[x].distance(af).total_cmp(&line[y].distance(af)));
    let (j0, j1) = (j0.unwrap_or(0), j1.unwrap_or(n - 1));
    if j0 >= j1 {
        return None;
    }
    let mut head: Vec<Vec2> = line[..=j0].to_vec();
    if head.last().is_some_and(|p| p.distance(an) < 3.0) && head.len() > 1 {
        head.pop();
    }
    head.push(an);
    let mut tail: Vec<Vec2> = vec![af];
    let rest = if line[j1].distance(af) < 3.0 && j1 + 1 < n { &line[j1 + 1..] } else { &line[j1..] };
    tail.extend_from_slice(rest);
    // A link that runs over water is no good: the road keeps its own way.
    if water.crosses(head[head.len().saturating_sub(2)], an) || water.crosses(af, tail[1.min(tail.len() - 1)]) {
        return None;
    }
    let mut out = super::grow::resample(&head, 6.0);
    let deck = super::grow::resample(&s.line(APPROACH), 6.0);
    out.extend_from_slice(&deck[1..]);
    let tail = super::grow::resample(&tail, 6.0);
    out.extend_from_slice(&tail[1..]);
    (length(&out) > 1.0).then_some(out)
}

/// More crossings for the town's own streets, so a quarter across the
/// water has more than one way over: the best of `cands` (narrowest, then
/// nearest the centre) with both approaches well inside the town, no water
/// wider than `MAX_TOWN_WATER`, and `SPACING` m from every crossing already
/// sited.
pub fn more(dist: &Districts, cands: &[Cross], sited: &[Cross]) -> Vec<Cross> {
    // A culvert's stream is crossed wherever a street meets it, out to
    // the town's edge; a bridge's approaches land well inside.
    let inside = |p: Vec2, edge: f32| dist.at(p).is_some() && dist.sd(p) < edge;
    let mut ok: Vec<&Cross> = cands
        .iter()
        .filter(|c| c.water <= MAX_TOWN_WATER && {
            let [an, _, _, af] = c.line(APPROACH);
            let edge = if c.water < super::CULVERT { 0.0 } else { -8.0 };
            inside(an, edge) && inside(af, edge)
        })
        .collect();
    let score = |c: &Cross| c.water + c.mid().distance(dist.c) * 0.05 + steepness(c);
    ok.sort_by(|x, y| score(x).total_cmp(&score(y)));
    let mut out: Vec<Cross> = Vec::new();
    for c in ok {
        if sited.iter().chain(&out).all(|s| s.mid().distance(c.mid()) >= SPACING) {
            out.push(*c);
        }
    }
    out
}

/// Lay each crossing as a street: from the first street straight off one
/// end (within `REACH_ON` m past the approach, over no water) to the first
/// off the other, or the approach and 8 m more where there is none (the
/// lanes laid after meet it).
/// Returns each end that met no street, with the way out from the deck,
/// for `tie_ends` once the districts are laid.
pub fn lay(g: &mut Graph, dist: &Districts, water: &Water, crosses: &[Cross], rank: u8) -> Vec<(Vec2, Vec2)> {
    let mut loose = Vec::new();
    for c in crosses {
        let u = c.axis();
        let off = |e: Vec2, o: Vec2| -> (Vec2, bool) {
            let from = e + o * APPROACH;
            match g.hits(from, from + o * REACH_ON, None).first() {
                // Half a metre past the street, so the line is sure to meet it.
                Some(&(_, _, x)) if !water.crosses(from, x) => (x + o * 0.5, true),
                _ => (from + o * 8.0, false),
            }
        };
        let ((s, ms), (t, mt)) = (off(c.a, -u), off(c.b, u));
        let pts = super::grow::resample(&[s, c.a - u * APPROACH, c.a, c.b, c.b + u * APPROACH, t], 4.0);
        let d = dist.at(c.a - u * APPROACH).unwrap_or(0);
        g.insert_line(&pts, rank, d, 1.0);
        g.bridges.push(c.mid());
        if !ms {
            loose.push((s, -u));
        }
        if !mt {
            loose.push((t, u));
        }
    }
    loose
}

/// A quay left as two ends either side of a deck (crowded off where a road
/// runs beside it there) is one again: the two ends, within 45 m of each
/// other with a deck or the street off its end between them and no water,
/// are joined as `Graph::insert_line` lays any line past a deck. Returns
/// how many.
pub fn join_quays(g: &mut Graph, quay: u8) -> usize {
    let mut made = 0;
    loop {
        let deg = g.degrees();
        let ends: Vec<u32> = (0..g.nodes.len() as u32)
            .filter(|&n| deg[n as usize] == 1 && g.segs_at(n).first().is_some_and(|&k| g.segs[k].rank == quay))
            .collect();
        let mut pair = None;
        'find: for (i, &m) in ends.iter().enumerate() {
            for &n in &ends[i + 1..] {
                let (p, q) = (g.nodes[m as usize], g.nodes[n as usize]);
                if p.distance(q) > 45.0 || g.water.as_ref().is_some_and(|w| w.crosses(p, q)) {
                    continue;
                }
                if g.hits(p, q, Some(m)).iter().any(|h| g.locked(h.1)) {
                    pair = Some((p, q, g.segs_at(m)[0]));
                    break 'find;
                }
            }
        }
        let Some((p, q, k)) = pair else { break };
        let district = g.segs[k].district;
        g.insert_line(&[p, q], quay, district, 0.0);
        made += 1;
        if made > 32 {
            break;
        }
    }
    made
}

/// Any street that leaves a deck's street-end node (`Lock::oa`,
/// `Lock::ob`) less than 60 degrees off the way to the deck runs beside the
/// deck's own street and meets it in a sliver: it swings out instead, to a
/// node 8 m square off that node on its own side, and meets it from there.
/// Returns how many.
pub fn swing_leads(g: &mut Graph) -> usize {
    let mut moved = 0;
    for i in 0..g.locks.len() {
        let l = g.locks[i];
        for (o, e) in [(l.oa, l.a), (l.ob, l.b)] {
            let po = g.nodes[o as usize];
            let tow = (g.nodes[e as usize] - po).normalize_or_zero();
            let side = Vec2::new(-tow.y, tow.x);
            for k in g.segs_at(o) {
                if g.locked(k) {
                    continue;
                }
                let x = if g.segs[k].a == o { g.segs[k].b } else { g.segs[k].a };
                let px = g.nodes[x as usize];
                if (px - po).normalize_or_zero().dot(tow) <= 0.5 || g.nodes[x as usize].distance(po) < 0.1 {
                    continue;
                }
                let (rank, district) = (g.segs[k].rank, g.segs[k].district);
                let s = if (px - po).dot(side) < 0.0 { -side } else { side };
                let pw = po + s * 8.0;
                if g.water.as_ref().is_some_and(|wt| wt.crosses(px, pw) || wt.crosses(pw, po)) {
                    continue;
                }
                g.segs[k].alive = false;
                let w = g.add_node(pw);
                g.add_seg(x, w, rank, district);
                g.add_seg(w, o, rank, district);
                moved += 1;
            }
        }
    }
    moved
}

/// Where a street the districts laid stops at a stream narrower than
/// `CULVERT` m with a street straight on past it within `CULVERT_REACH` m,
/// it carries on over the stream in a culvert, sealed as the sited
/// crossings are (`seal`), as streets crossed streams before the water
/// settled first. Not within 25 m of another crossing. Returns how many.
pub fn culverts(g: &mut Graph, water: &Water, crosses: &mut Vec<Cross>) -> usize {
    const CULVERT_REACH: f32 = 16.0;
    let mut made = 0;
    for n in 0..g.nodes.len() as u32 {
        let ks = g.segs_at(n);
        if ks.len() != 1 || g.pinned(n) || g.locked(ks[0]) {
            continue;
        }
        let k = ks[0];
        let p = g.nodes[n as usize];
        let q = g.nodes[if g.segs[k].a == n { g.segs[k].b } else { g.segs[k].a } as usize];
        let o = (p - q).normalize_or_zero();
        if o == Vec2::ZERO || water.dist(p) > 8.0 {
            continue;
        }
        let Some((wa, wb)) = water.cast(p, o, 8.0) else { continue };
        if wb - wa >= super::CULVERT {
            continue;
        }
        let (a, b) = (p + o * (wa - ABUTMENT).max(0.5), p + o * (wb + ABUTMENT));
        let Some(&(_, _, x)) = g.hits(b, b + o * CULVERT_REACH, None).first() else { continue };
        if water.crosses(b, x) || crosses.iter().any(|c| c.mid().distance((a + b) * 0.5) < 25.0) {
            continue;
        }
        let c = Cross { a, b, water: wb - wa, grade: 0.0 };
        let (rank, district) = (g.segs[k].rank, g.segs[k].district);
        if lay_one(g, water, c, &[p, x + o * 0.5], rank, district) {
            crosses.push(c);
            made += 1;
        }
    }
    made
}

/// Lay a street along `pts` over crossing `c` and seal it (`seal`). If it
/// can't be sealed, the street's pieces that cross water go again.
fn lay_one(g: &mut Graph, water: &Water, c: Cross, pts: &[Vec2], rank: u8, district: u8) -> bool {
    let before = g.segs.len();
    g.insert_line(&super::grow::resample(pts, 2.0), rank, district, 0.0);
    let mut one = vec![c];
    seal(g, &mut one, 0);
    if one.is_empty() {
        for k in before..g.segs.len() {
            let (p, q) = g.ends_of(k);
            if g.segs[k].alive && !g.locked(k) && water.crosses(p, q) {
                g.segs[k].alive = false;
            }
        }
        return false;
    }
    true
}

/// Once the streets are laid: wherever a street ends at a bank with another
/// street within `FACE` m of it across water narrower than `NARROW` m, a
/// crossing is sited between them, sealed like the others: square to the
/// water (within 30 degrees), straight on to the street it finds, or to a
/// street end over there. Not within 25 m of another crossing. Returns how
/// many, and where streets face each other with no site that passes.
pub fn facing(g: &mut Graph, water: &Water, crosses: &mut Vec<Cross>) -> (usize, Vec<Vec2>) {
    const NARROW: f32 = 12.0;
    const FACE: f32 = 40.0;
    let mut made = 0;
    let mut failed: Vec<Vec2> = Vec::new();
    for n in 0..g.nodes.len() as u32 {
        let ks = g.segs_at(n);
        if ks.len() != 1 || g.pinned(n) || g.locked(ks[0]) {
            continue;
        }
        let p = g.nodes[n as usize];
        // Another crossing still standing (not one `check` took off).
        if water.dist(p) > 6.0 || g.locks.iter().any(|l| l.cross.mid().distance(p) < 25.0) {
            continue;
        }
        let (rank, district) = (g.segs[ks[0]].rank, g.segs[ks[0]].district);
        let q0 = g.nodes[if g.segs[ks[0]].a == n { g.segs[ks[0]].b } else { g.segs[ks[0]].a } as usize];
        let along = (p - q0).normalize_or_zero();
        // What stands over the water: the street straight on, street ends,
        // then the nearest point of each street, nearest first.
        let mut cands: Vec<Vec2> = Vec::new();
        if let Some(&(_, _, x)) = g.hits(p, p + along * FACE, Some(n)).iter().find(|h| !g.locked(h.1) && water.crosses(p, h.2)) {
            cands.push(x);
        }
        let deg = g.degrees();
        let mut more: Vec<Vec2> = (0..g.nodes.len())
            .filter(|&m| m != n as usize && deg[m] == 1 && !g.pinned(m as u32))
            .map(|m| g.nodes[m])
            .collect();
        for k in g.near(p - Vec2::splat(FACE), p + Vec2::splat(FACE)) {
            if !g.locked(k) && g.segs[k].a != n && g.segs[k].b != n {
                let (sa, sb) = g.ends_of(k);
                more.push(seg_foot(sa, sb, p).1);
            }
        }
        let mut more: Vec<Vec2> = more.into_iter().filter(|&q| q.distance(p) < FACE && !water.wet(q) && water.crosses(p, q)).collect();
        more.sort_by(|x, y| x.distance(p).total_cmp(&y.distance(p)));
        cands.extend(more);
        if cands.is_empty() {
            continue;
        }
        let mut done = false;
        for x in cands {
            let o = (x - p).normalize_or_zero();
            let cast = water.cast(p, o, 8.0);
            // Square to the water's line where it has one (within 30 degrees).
            let square = cast.is_some_and(|(wa, wb)| water.line(p + o * (wa + wb) * 0.5, 8.0).is_none_or(|ax| ax.dot(o).abs() <= 0.5));
            let Some((wa, wb)) = cast else { continue };
            if !square || wb - wa >= NARROW || p.distance(x) < wb + 0.5 {
                continue;
            }
            let (a, b) = (p + o * (wa - ABUTMENT).max(0.5), p + o * (wb + ABUTMENT).min(p.distance(x) - 0.5));
            let c = Cross { a, b, water: wb - wa, grade: 0.0 };
            if lay_one(g, water, c, &[p, x + o * 0.5], rank, district) {
                crosses.push(c);
                made += 1;
                done = true;
                break;
            }
        }
        if !done && !failed.iter().any(|f| f.distance(p) < 25.0) {
            failed.push(p);
        }
    }
    (made, failed)
}

/// Join each crossing's street end that met no street when it was laid
/// (`lay`) to the streets the districts laid since: straight on along the
/// deck's axis to the first within `REACH_ON` m, else to the nearest
/// junction or street end within 30 m; with no water between either way.
/// An end still loose is kept as an end, so pruning doesn't take the
/// approach back to the bank.
pub fn tie_ends(g: &mut Graph, water: &Water, loose: &[(Vec2, Vec2)], rank: u8) {
    for &(p, o) in loose {
        let deg = g.degrees();
        let Some(n) = (0..g.nodes.len()).filter(|&n| deg[n] == 1 && g.nodes[n].distance(p) < 1.5).min_by(|&x, &y| g.nodes[x].distance(p).total_cmp(&g.nodes[y].distance(p))) else {
            continue;
        };
        let e = g.nodes[n];
        let d = g.segs_at(n as u32).first().map_or(0, |&k| g.segs[k].district);
        let ahead = g.hits(e + o * 0.5, e + o * REACH_ON, None).first().map(|h| h.2).filter(|&x| !water.crosses(e, x));
        let target = ahead.map(|x| x + o * 0.5).or_else(|| {
            (0..g.nodes.len())
                .filter(|&m| m != n && deg[m] != 2 && deg[m] > 0 && g.nodes[m].distance(e) < 30.0 && (g.nodes[m] - e).dot(o) > 0.0 && !water.crosses(e, g.nodes[m]))
                .min_by(|&x, &y| g.nodes[x].distance(e).total_cmp(&g.nodes[y].distance(e)))
                .map(|m| g.nodes[m])
        });
        match target {
            Some(x) => {
                let pts = super::grow::resample(&[e, x], 4.0);
                g.insert_line(&pts, rank, d, 1.0);
            }
            None => {
                g.ends.push(n as u32);
                g.loose.push(n as u32);
            }
        }
    }
}

/// Move every junction (and with `ends`, every street end) that stands
/// within `KEEP_OFF` m of water off it: an end back along its street, a
/// junction up the slope of the distance to water, by at most 5 m. Nodes on
/// a crossing's line are left: the crossing was sited for them.
pub fn keep_off(g: &mut Graph, water: &Water, crosses: &[Cross], ends: bool) {
    let on_cross = |p: Vec2| crosses.iter().any(|c| {
        let [an, _, _, af] = c.line(APPROACH);
        seg_foot(an, af, p).0 < 1.0
    });
    // A junction on a deck's span, short of its ends (a deck can reach on
    // over a steep bank), goes 2 m past the deck's nearer end: the deck's
    // end is fixed in its street's grade, and a junction's own grade would
    // put a step in it. One at an end, where a quay meets it, stays.
    let deg = g.degrees();
    for n in 0..g.nodes.len() as u32 {
        if deg[n as usize] < 3 {
            continue;
        }
        let p = g.nodes[n as usize];
        for c in crosses {
            let (u, len) = (c.axis(), c.a.distance(c.b));
            let t = (p - c.a).dot(u);
            if (p - c.a).perp_dot(u).abs() > 3.0 || t < 1.0 || t > len - 1.0 {
                continue;
            }
            let to = if t < len * 0.5 { c.a - u * 2.0 } else { c.b + u * 2.0 };
            if water.dist(to) >= KEEP_OFF {
                g.move_node(n, to + (p - c.a - u * t));
            }
            break;
        }
    }
    for _ in 0..3 {
        let deg = g.degrees();
        let mut moved = false;
        for n in 0..g.nodes.len() as u32 {
            let k = deg[n as usize];
            if k == 0 || k == 2 || (k == 1 && (!ends || g.held_ends.contains(&n))) {
                continue;
            }
            let p = g.nodes[n as usize];
            if water.dist(p) >= KEEP_OFF || on_cross(p) {
                continue;
            }
            if k == 1 {
                let Some(&s) = g.segs_at(n).first() else { continue };
                let seg = g.segs[s];
                let q = g.nodes[if seg.a == n { seg.b } else { seg.a } as usize];
                let len = p.distance(q);
                let mut t = 0.0;
                while t < len && water.dist(p.lerp(q, t / len.max(1e-3))) < KEEP_OFF {
                    t += 0.5;
                }
                if g.locked(s) {
                    continue;
                }
                if len - t < 2.0 {
                    g.segs[s].alive = false;
                } else {
                    g.move_node(n, p.lerp(q, t / len));
                }
                moved = true;
                continue;
            }
            let grad = Vec2::new(water.dist(p + Vec2::X) - water.dist(p - Vec2::X), water.dist(p + Vec2::Y) - water.dist(p - Vec2::Y));
            let dir = grad.normalize_or_zero();
            if dir == Vec2::ZERO {
                continue;
            }
            let mut s = 0.5;
            while s <= 5.0 {
                let q = p + dir * s;
                if water.dist(q) >= KEEP_OFF {
                    g.move_node(n, q);
                    moved = true;
                    break;
                }
                s += 0.5;
            }
        }
        if !moved {
            break;
        }
    }
}

/// How far the street runs on along a deck's line off each end before it
/// may turn or branch, metres: a junction or a bend any closer puts a step
/// or a wedge of paving at the deck's end.
pub const LEAD: f32 = 8.0;

/// A sited crossing fixed in the street graph (`seal`): the street from
/// `oa` straight to the deck's end `a`, the deck from `a` to `b`, and the
/// street from `b` straight to `ob`. Nothing moves these four nodes, splits
/// or takes off the three segments, or joins another street at `a` or `b`
/// (`Graph::locks`).
#[derive(Clone, Copy, Debug)]
pub struct Lock {
    pub cross: Cross,
    pub oa: u32,
    pub a: u32,
    pub b: u32,
    pub ob: u32,
    /// The street off `a`, the deck, the street off `b`.
    pub segs: [usize; 3],
    /// One of the town's own crossings, not a road in's.
    pub own: bool,
    /// The ground's height at `a` and `b` when sealed: about where the
    /// deck's ends will stand.
    pub top: [f32; 2],
}

impl Lock {
    /// About how far the deck stands over the ground at `x`, a point under
    /// its line: its ends' heights between them less the ground there.
    pub fn headroom(&self, water: &Water, x: Vec2) -> f32 {
        let (u, len) = (self.cross.axis(), self.cross.a.distance(self.cross.b).max(0.1));
        let t = ((x - self.cross.a).dot(u) / len).clamp(0.0, 1.0);
        self.top[0] + (self.top[1] - self.top[0]) * t - water.height(x)
    }
}

/// Fix each crossing (the first `own` are the roads in's) in the street
/// graph once the streets over them are laid: whatever was laid along the
/// deck and `LEAD` m off each end goes, and in its place the deck is one
/// segment from end to end with a straight segment of street off each end;
/// whatever met the street there meets it `LEAD` m out. A crossing whose
/// deck no street was laid over is left out. Returns a note for each.
pub fn seal(g: &mut Graph, crosses: &mut Vec<Cross>, own: usize) -> Vec<String> {
    let mut notes = Vec::new();
    let mut keep = vec![false; crosses.len()];
    for (ci, c) in crosses.iter().enumerate() {
        let (u, len) = (c.axis(), c.a.distance(c.b));
        let t = |p: Vec2| (p - c.a).dot(u);
        let inz = |p: Vec2| (p - c.a).perp_dot(u).abs() <= 2.0 && t(p) >= -LEAD - 1.0 && t(p) <= len + LEAD + 1.0;
        let (e0, e1) = (c.a - u * (LEAD + 1.0), c.b + u * (LEAD + 1.0));
        let near = g.near(e0.min(e1) - Vec2::splat(3.0), e0.max(e1) + Vec2::splat(3.0));
        let along: Vec<usize> = near.iter().copied().filter(|&k| {
            let (p, q) = g.ends_of(k);
            inz(p) && inz(q)
        }).collect();
        // The deck must be laid over from end to end.
        let mut iv: Vec<(f32, f32)> = along.iter().map(|&k| {
            let (p, q) = g.ends_of(k);
            (t(p).min(t(q)), t(p).max(t(q)))
        }).collect();
        iv.sort_by(|x, y| x.0.total_cmp(&y.0));
        let mut reach: Option<(f32, f32)> = None;
        for (lo, hi) in iv {
            reach = match reach {
                Some((a0, a1)) if lo <= a1 + 1.0 => Some((a0, a1.max(hi))),
                Some(r) if r.0 <= 0.5 && r.1 >= len - 0.5 => Some(r),
                _ => Some((lo, hi)),
            };
        }
        let covered = reach.is_some_and(|(a0, a1)| a0 <= 0.5 && a1 >= len - 0.5);
        if !covered || along.iter().any(|&k| g.locked(k)) {
            notes.push(format!("a crossing at {:.0},{:.0} not built: no street was laid over it", c.mid().x, c.mid().y));
            continue;
        }
        // The deck's street: the one laid over its middle.
        let mid = along
            .iter()
            .copied()
            .min_by(|&x, &y| {
                let d = |k: usize| {
                    let (p, q) = g.ends_of(k);
                    seg_foot(p, q, c.mid()).0
                };
                d(x).total_cmp(&d(y))
            })
            .unwrap();
        let (rank, district) = (g.segs[mid].rank, g.segs[mid].district);
        for &k in &along {
            g.segs[k].alive = false;
        }
        let ns = [c.a - u * LEAD, c.a, c.b, c.b + u * LEAD].map(|p| g.add_node(p));
        let (Some(s0), Some(s1), Some(s2)) = (g.add_seg(ns[0], ns[1], rank, district), g.add_seg(ns[1], ns[2], rank, district), g.add_seg(ns[2], ns[3], rank, district)) else {
            continue;
        };
        // Whatever met the street there meets it where it may branch.
        let mut touch: Vec<(usize, bool)> = Vec::new();
        for k in g.near(e0.min(e1) - Vec2::splat(3.0), e0.max(e1) + Vec2::splat(3.0)) {
            if [s0, s1, s2].contains(&k) {
                continue;
            }
            let s = g.segs[k];
            for (end, n) in [(true, s.a), (false, s.b)] {
                if !ns.contains(&n) && inz(g.nodes[n as usize]) {
                    touch.push((k, end));
                }
            }
        }
        // Each arm is taken back from the deck's street along itself to
        // the first node it can leave `oa` (or `ob`) from at 60 degrees or
        // more off the way to the deck, so no street doubles back at the
        // end of the street off a deck or runs beside it to the bank; an
        // arm that finds none within `REJOIN` m stops where it got to.
        const REJOIN: f32 = 40.0;
        for (k, end) in touch {
            if !g.segs[k].alive {
                continue;
            }
            let s = g.segs[k];
            let n0 = if end { s.a } else { s.b };
            let (to, back) = if t(g.nodes[n0 as usize]) < len * 0.5 { (ns[0], u) } else { (ns[3], -u) };
            let pt = g.nodes[to as usize];
            let (rank, district) = (s.rank, s.district);
            let (mut at, mut via, mut walked) = (n0, k, 0.0f32);
            let mut chain: Vec<usize> = Vec::new();
            loop {
                chain.push(via);
                let next = if g.segs[via].a == at { g.segs[via].b } else { g.segs[via].a };
                walked += g.nodes[at as usize].distance(g.nodes[next as usize]);
                let q = g.nodes[next as usize];
                let d = (q - pt).normalize_or_zero();
                let clear = || g.hits(pt, q, Some(to)).into_iter().all(|(tt, h, _)| tt >= 0.999 || g.segs[h].a == next || g.segs[h].b == next || chain.contains(&h));
                let dry = g.water.as_ref().is_none_or(|w| !w.crosses(pt, q));
                let open = next != to && !ns.contains(&next) && !inz(q) && d.dot(back) <= 0.5 && q.distance(pt) > 1.0 && dry;
                if open && clear() {
                    for &j in &chain {
                        g.segs[j].alive = false;
                    }
                    if !g.segs_at(to).into_iter().any(|j| g.segs[j].a == next || g.segs[j].b == next) {
                        g.add_seg(to, next, rank, district);
                    }
                    break;
                }
                let on: Vec<usize> = g.segs_at(next).into_iter().filter(|&j| j != via && !chain.contains(&j)).collect();
                if on.len() != 1 || walked > REJOIN || ns.contains(&next) {
                    for &j in &chain {
                        g.segs[j].alive = false;
                    }
                    break;
                }
                at = next;
                via = on[0];
            }
        }
        let top = g.water.as_ref().map_or([0.0; 2], |w| [w.height(c.a), w.height(c.b)]);
        g.locks.push(Lock { cross: *c, oa: ns[0], a: ns[1], b: ns[2], ob: ns[3], segs: [s0, s1, s2], own: ci >= own, top });
        keep[ci] = true;
    }
    let mut k = 0;
    crosses.retain(|_| {
        k += 1;
        keep[k - 1]
    });
    notes
}

/// Take off each sealed crossing (`seal`) that is no longer whole (its deck
/// or the street off an end gone), and each of the town's own that doesn't
/// lead somewhere: from either end less than `LEAD_RUN` m of street can be
/// reached without going back over the deck, and no road out. The deck and
/// the street off its ends go, and with them the little the dead side
/// reached and the street that only ran to it from the other side. Returns
/// a note for each.
pub fn check(g: &mut Graph, country: u8) -> Vec<String> {
    const LEAD_RUN: f32 = 60.0;
    // Street enough for two houses' fronts: a village's lane.
    const HOUSES_RUN: f32 = 24.0;
    let mut notes = Vec::new();
    let mut li = 0;
    while li < g.locks.len() {
        let l = g.locks[li];
        let whole = l.segs.iter().all(|&k| g.segs[k].alive);
        // From each end's `oa`/`ob`: the street it reaches (to `LEAD_RUN`
        // m), and whether that leads somewhere.
        let reach = |g: &Graph, from: u32| -> (bool, Vec<usize>, f32) {
            let mut seen: Vec<usize> = Vec::new();
            let mut stack = vec![from];
            let mut visited = vec![from];
            let mut run = 0.0f32;
            while let Some(n) = stack.pop() {
                for k in g.segs_at(n) {
                    if l.segs.contains(&k) || seen.contains(&k) {
                        continue;
                    }
                    seen.push(k);
                    if g.segs[k].rank == country {
                        return (true, seen, run);
                    }
                    let (p, q) = g.ends_of(k);
                    run += p.distance(q);
                    if run >= LEAD_RUN {
                        return (true, seen, run);
                    }
                    let o = if g.segs[k].a == n { g.segs[k].b } else { g.segs[k].a };
                    if !visited.contains(&o) {
                        visited.push(o);
                        stack.push(o);
                    }
                }
            }
            (run >= HOUSES_RUN, seen, run)
        };
        let sides = [reach(g, l.oa), reach(g, l.ob)];
        let dead = l.own && sides.iter().any(|s| !s.0);
        if whole && !dead {
            li += 1;
            continue;
        }
        let m = l.cross.mid();
        let short = sides.iter().map(|s| s.2).fold(f32::MAX, f32::min);
        notes.push(if whole {
            format!("a crossing at {:.0},{:.0} not built: it leads nowhere ({short:.0} m of street off one end)", m.x, m.y)
        } else {
            format!("a crossing at {:.0},{:.0} not built: its street was taken off", m.x, m.y)
        });
        g.locks.remove(li);
        for k in l.segs {
            g.segs[k].alive = false;
        }
        for (side, (leads, segs, _)) in sides.into_iter().enumerate() {
            if !leads {
                for k in segs {
                    if !g.locked(k) {
                        g.segs[k].alive = false;
                    }
                }
                continue;
            }
            // The street that only ran to the crossing, back to its last
            // junction.
            let mut at = if side == 0 { l.oa } else { l.ob };
            let mut chain = Vec::new();
            let mut run = 0.0;
            loop {
                let ks = g.segs_at(at);
                if ks.len() != 1 || g.locked(ks[0]) || g.segs[ks[0]].rank == country || chain.contains(&ks[0]) {
                    break;
                }
                let k = ks[0];
                let (p, q) = g.ends_of(k);
                run += p.distance(q);
                chain.push(k);
                g.segs[k].alive = false;
                at = if g.segs[k].a == at { g.segs[k].b } else { g.segs[k].a };
                if run > 40.0 {
                    break;
                }
            }
            if run > 40.0 {
                for k in chain {
                    g.segs[k].alive = true;
                    g.index(k);
                }
            }
        }
    }
    notes
}

/// Take off each crossing street's loose end (`Graph::loose`) that is
/// still an end and sticks out under `STUB` m past its last junction: the
/// crossing's line run on past the street it met. Returns how many.
pub fn loose_stubs(g: &mut Graph) -> usize {
    const STUB: f32 = 15.0;
    let mut gone = 0;
    for n in g.loose.clone() {
        let ks = g.segs_at(n);
        if ks.len() != 1 || g.pinned(n) {
            continue;
        }
        let (mut at, mut k) = (n, ks[0]);
        let mut chain = Vec::new();
        let mut len = 0.0;
        let mut junction = false;
        loop {
            if g.locked(k) {
                break;
            }
            chain.push(k);
            let (p, q) = g.ends_of(k);
            len += p.distance(q);
            at = if g.segs[k].a == at { g.segs[k].b } else { g.segs[k].a };
            let next: Vec<usize> = g.segs_at(at).into_iter().filter(|j| !chain.contains(j)).collect();
            if next.len() != 1 || g.pinned(at) || len >= STUB {
                junction = next.len() >= 2;
                break;
            }
            k = next[0];
        }
        if junction && len < STUB {
            for k in chain {
                g.segs[k].alive = false;
            }
            g.ends.retain(|&e| e != n);
            gone += 1;
        }
    }
    g.loose.clear();
    gone
}

/// A street that joins a crossing's approach within `NEAR` m of its lead
/// node (`Lock::oa`, `ob`) joins at the lead node itself instead, where
/// the move crosses no water or other street and leaves no arm at the lead
/// node within 50 degrees of another. Returns how many moved.
pub fn lead_joins(g: &mut Graph, water: &Water) -> usize {
    const NEAR: f32 = 10.0;
    let mut moved = 0;
    for li in 0..g.locks.len() {
        let l = g.locks[li];
        for (o, lead) in [(l.oa, l.segs[0]), (l.ob, l.segs[2])] {
            let po = g.nodes[o as usize];
            // Along the approach from the lead node to the first junction.
            let Some(&k0) = g.segs_at(o).iter().find(|&&k| k != lead && !g.locked(k)) else { continue };
            let (mut at, mut k) = (o, k0);
            let mut run = 0.0;
            let mut chain = vec![k];
            let j = loop {
                let (p, q) = g.ends_of(k);
                run += p.distance(q);
                at = if g.segs[k].a == at { g.segs[k].b } else { g.segs[k].a };
                if run >= NEAR || g.pinned(at) {
                    break None;
                }
                let next: Vec<usize> = g.segs_at(at).into_iter().filter(|x| !chain.contains(x)).collect();
                match next.len() {
                    0 => break None,
                    1 => {
                        k = next[0];
                        chain.push(k);
                    }
                    _ => break Some((at, next)),
                }
            };
            let Some((j, arms)) = j else { continue };
            // The approach carries on through the junction along the arm
            // most nearly straight on; the others move.
            let pj = g.nodes[j as usize];
            let back = (g.nodes[if g.segs[k].a == j { g.segs[k].b } else { g.segs[k].a } as usize] - pj).normalize_or_zero();
            let far = |g: &Graph, x: usize| if g.segs[x].a == j { g.segs[x].b } else { g.segs[x].a };
            let Some(&on) = arms.iter().min_by(|&&x, &&y| {
                let dx = (g.nodes[far(g, x) as usize] - pj).normalize_or_zero().dot(back);
                let dy = (g.nodes[far(g, y) as usize] - pj).normalize_or_zero().dot(back);
                dx.total_cmp(&dy)
            }) else { continue };
            for &x in arms.iter().filter(|&&x| x != on) {
                if g.locked(x) {
                    continue;
                }
                // The side street out through its bends to 6 m or more
                // from the lead node.
                let (mut at, mut y) = (j, x);
                let mut side = Vec::new();
                let n = loop {
                    side.push(y);
                    at = if g.segs[y].a == at { g.segs[y].b } else { g.segs[y].a };
                    if g.nodes[at as usize].distance(po) >= 6.0 || g.pinned(at) {
                        break Some(at);
                    }
                    let next: Vec<usize> = g.segs_at(at).into_iter().filter(|z| !side.contains(z)).collect();
                    if next.len() != 1 || g.locked(next[0]) {
                        break None;
                    }
                    y = next[0];
                };
                let Some(n) = n else { continue };
                let pn = g.nodes[n as usize];
                if pn.distance(po) < 6.0 || g.pinned(n) || water.crosses(po, pn) {
                    continue;
                }
                // Clear of every other street but those it leaves.
                if g.hits(po, pn, Some(o)).iter().any(|h| !side.contains(&h.1) && h.2.distance(pn) > 1.0) {
                    continue;
                }
                let dir = (pn - po).normalize_or_zero();
                let sharp = g.segs_at(o).iter().any(|&z| {
                    let m = if g.segs[z].a == o { g.segs[z].b } else { g.segs[z].a };
                    (g.nodes[m as usize] - po).normalize_or_zero().dot(dir) > 50f32.to_radians().cos()
                });
                if sharp {
                    continue;
                }
                let (rank, district) = (g.segs[x].rank, g.segs[x].district);
                if g.add_seg(o, n, rank, district).is_some() {
                    for z in side {
                        g.segs[z].alive = false;
                    }
                    moved += 1;
                }
            }
        }
    }
    moved
}

/// Each of the town's own crossings takes the width of the street it
/// carries: at each end, the widest street leaving it beyond the lead (a
/// line of the crossing's own rank that reaches a junction within `LEAD_ON`
/// m of the deck's end is part of the lead, and the streets off that
/// junction are measured instead); the narrower end decides. The deck and
/// its leads take that street's rank (a lane at the least, about a
/// footbridge's width), never a wider one. A road in's crossing keeps the
/// road's width. Returns how many crossings were narrowed.
pub fn fit_width(g: &mut Graph, width: &dyn Fn(u8, u8) -> f32, lane: u8) -> usize {
    const LEAD_ON: f32 = 15.0;
    let mut narrowed = 0;
    for li in 0..g.locks.len() {
        let l = g.locks[li];
        if !l.own {
            continue;
        }
        let deck = g.segs[l.segs[1]];
        let own_w = width(deck.rank, deck.district);
        let mut ends: Vec<(f32, u8)> = Vec::new();
        let mut leads: Vec<usize> = Vec::new();
        for (o, lead) in [(l.oa, l.segs[0]), (l.ob, l.segs[2])] {
            let (p, q) = g.ends_of(lead);
            let mut best: Option<(f32, u8)> = None;
            for k0 in g.segs_at(o).into_iter().filter(|&k| k != lead && !g.locked(k)) {
                // Along this arm while it is the crossing's own line.
                let (mut at, mut k) = (o, k0);
                let mut run = p.distance(q);
                let mut chain = Vec::new();
                let mut handed: Option<u32> = None;
                while g.segs[k].rank == deck.rank && !g.locked(k) {
                    let (a, b) = g.ends_of(k);
                    run += a.distance(b);
                    if run >= LEAD_ON {
                        break;
                    }
                    chain.push(k);
                    at = if g.segs[k].a == at { g.segs[k].b } else { g.segs[k].a };
                    let next: Vec<usize> = g.segs_at(at).into_iter().filter(|x| !chain.contains(x)).collect();
                    if next.len() == 1 {
                        k = next[0];
                        continue;
                    }
                    if next.len() >= 2 {
                        handed = Some(at);
                    }
                    break;
                }
                let arms: Vec<usize> = match handed {
                    Some(j) => {
                        leads.extend(chain.iter().copied());
                        g.segs_at(j).into_iter().filter(|x| !chain.contains(x)).collect()
                    }
                    None => vec![k0],
                };
                for x in arms {
                    let s = g.segs[x];
                    let w = width(s.rank, s.district);
                    if best.is_none_or(|b| w > b.0) {
                        best = Some((w, s.rank));
                    }
                }
            }
            if let Some(b) = best {
                ends.push(b);
            }
        }
        if ends.len() < 2 {
            continue;
        }
        let (w, r) = ends.iter().copied().min_by(|x, y| x.0.total_cmp(&y.0)).unwrap();
        // A lane at the least: about a footbridge's width.
        let r = if w < width(lane, deck.district) { lane } else { r };
        if width(r, deck.district) >= own_w - 0.05 {
            continue;
        }
        for k in l.segs.into_iter().chain(leads) {
            g.segs[k].rank = r;
        }
        narrowed += 1;
    }
    narrowed
}

/// How near inland water a street may end, metres.
pub const BANK_END: f32 = 6.0;

/// Each street that ends within `BANK_END` of inland water (a street
/// stopped at a bank with no crossing, or left by one that was not built)
/// is joined on to the nearest street on its own bank within `JOIN_ON` m,
/// with no water between, else taken off back to its last junction. A
/// quay's end, a country road and the streets of a sealed crossing stay.
/// Returns how many ends were joined on and how many taken off.
pub fn bank_ends(g: &mut Graph, water: &Water, ground: &dyn Ground, quay: u8, country: u8) -> (usize, usize) {
    const JOIN_ON: f32 = 25.0;
    let near = |p: Vec2| -> bool {
        let r = BANK_END.ceil() as i32;
        (-r..=r).any(|dz| (-r..=r).any(|dx| {
            let o = Vec2::new(dx as f32, dz as f32);
            o.length() <= BANK_END && ground.inland(p + o)
        }))
    };
    let (mut joined, mut gone) = (0, 0);
    let mut tried: Vec<u32> = Vec::new();
    loop {
        let deg = g.degrees();
        let mut changed = false;
        for n in 0..g.nodes.len() as u32 {
            if deg[n as usize] != 1 || g.pinned(n) {
                continue;
            }
            let ks = g.segs_at(n);
            let Some(&k0) = ks.first() else { continue };
            if ks.len() != 1 || g.locked(k0) || g.segs[k0].rank == quay || g.segs[k0].rank == country || !near(g.nodes[n as usize]) {
                continue;
            }
            // Its street back through bends to the first junction (or the
            // piece's other end).
            let (mut at, mut k) = (n, k0);
            let mut chain = Vec::new();
            loop {
                chain.push(k);
                at = if g.segs[k].a == at { g.segs[k].b } else { g.segs[k].a };
                if g.pinned(at) {
                    break;
                }
                let next: Vec<usize> = g.segs_at(at).into_iter().filter(|j| !chain.contains(j)).collect();
                if next.len() != 1 || g.locked(next[0]) {
                    break;
                }
                k = next[0];
            }
            let p = g.nodes[n as usize];
            if !tried.contains(&n) {
                tried.push(n);
                let (rank, district) = (g.segs[k0].rank, g.segs[k0].district);
                let mut best: Option<(f32, Vec2)> = None;
                for j in g.near(p - Vec2::splat(JOIN_ON), p + Vec2::splat(JOIN_ON)) {
                    if chain.contains(&j) || g.locked(j) || !g.segs[j].alive {
                        continue;
                    }
                    let (sa, sb) = g.ends_of(j);
                    let x = seg_foot(sa, sb, p).1;
                    let d = x.distance(p);
                    if d < 1.0 || d > JOIN_ON || water.wet(x) || water.crosses(p, x) || best.is_some_and(|b| b.0 <= d) {
                        continue;
                    }
                    best = Some((d, x));
                }
                if let Some((_, x)) = best {
                    g.insert_line(&super::grow::resample(&[p, x], 2.0), rank, district, 1.0);
                    if g.segs_at(n).len() > 1 {
                        joined += 1;
                        changed = true;
                        continue;
                    }
                }
            }
            for k in chain {
                g.segs[k].alive = false;
            }
            gone += 1;
            changed = true;
        }
        if !changed {
            return (joined, gone);
        }
    }
}

/// Stretch each whole crossing of a street's line `pts` to the ends of the
/// sited deck (`Plan::decks`) it lies on, where a deck stands back from the
/// water on a steep bank; crossings that come to overlap are one.
pub fn widen(pts: &[Vec2], crs: &mut Vec<super::Crossing>, decks: &[(Vec2, Vec2)]) {
    if decks.is_empty() || pts.len() < 2 {
        return;
    }
    let len = length(pts);
    let at = |s: f32| super::lots::point_at(pts, s).0;
    // The station nearest `e` within 2 m of it, searched from `from` toward `to`.
    let station = |e: Vec2, from: f32, to: f32| -> Option<f32> {
        let n = ((to - from).abs() / 0.25).ceil() as usize;
        (0..=n).map(|j| from + (to - from) * j as f32 / n.max(1) as f32).map(|s| (s, at(s).distance(e))).filter(|x| x.1 < 2.0).min_by(|x, y| x.1.total_cmp(&y.1)).map(|x| x.0)
    };
    for c in crs.iter_mut().filter(|c| !c.open[0] && !c.open[1]) {
        let m = at((c.wa + c.wb) * 0.5);
        let Some(&(da, db)) = decks.iter().find(|(a, b)| seg_foot(*a, *b, m).0 < 2.0) else { continue };
        let (na, nb) = if at(c.a).distance(da) <= at(c.a).distance(db) { (da, db) } else { (db, da) };
        if let Some(s) = station(na, c.a, (c.a - BANK_REACH - 4.0).max(0.0)) {
            c.a = c.a.min(s);
        }
        if let Some(s) = station(nb, c.b, (c.b + BANK_REACH + 4.0).min(len)) {
            c.b = c.b.max(s);
        }
    }
    let mut out: Vec<super::Crossing> = Vec::new();
    for c in crs.drain(..) {
        match out.last_mut() {
            Some(l) if c.a <= l.b => {
                l.b = l.b.max(c.b);
                l.wb = l.wb.max(c.wb);
                l.open[1] = c.open[1];
            }
            _ => out.push(c),
        }
    }
    *crs = out;
}

/// Hold a street's profile (`h` at stations `s` along it) to fixed heights
/// at `pins` (a station and a height: a deck's end): level with the pin for
/// `PIN_FLAT` m, then straight to where the street's own grade meets a fall
/// of 1 in 8 from it by `APPROACH` m, and past that no farther from the pin
/// than 1 in 8 allows, so the town cuts and fills to the deck, not the deck
/// to the town. `side` says which way from each pin the street runs off the
/// deck (-1 toward smaller stations, 1 toward larger, 0 both).
pub fn pin_profile(s: &[f32], h: &mut [f32], pins: &[(f32, f32, i8)]) {
    if s.is_empty() || pins.is_empty() {
        return;
    }
    let raw = h.to_vec();
    let at = |x: f32| -> f32 {
        let k = s.partition_point(|&v| v < x);
        if k == 0 {
            return raw[0];
        }
        if k >= s.len() {
            return raw[s.len() - 1];
        }
        let t = (x - s[k - 1]) / (s[k] - s[k - 1]).max(1e-6);
        raw[k - 1] + (raw[k] - raw[k - 1]) * t
    };
    for &(sp, hp, side) in pins {
        let lim = |d: f32| (d - PIN_FLAT).max(0.0) * PIN_GRADE;
        for dir in [-1.0f32, 1.0] {
            if side != 0 && (side as f32) != dir {
                continue;
            }
            let end = sp + dir * APPROACH;
            let h_end = hp + (at(end) - hp).clamp(-lim(APPROACH), lim(APPROACH));
            for k in 0..s.len() {
                let d = (s[k] - sp) * dir;
                if d < 0.0 {
                    continue;
                }
                h[k] = if d <= PIN_FLAT {
                    hp
                } else if d <= APPROACH {
                    hp + (h_end - hp) * (d - PIN_FLAT) / (APPROACH - PIN_FLAT)
                } else {
                    hp + (h[k] - hp).clamp(-lim(d), lim(d))
                };
            }
        }
    }
}

/// How far off a deck's end the street stays level with it, metres.
const PIN_FLAT: f32 = 1.5;
/// The steepest the street runs off a deck's end: 1 in 8.
const PIN_GRADE: f32 = 1.0 / 8.0;

#[cfg(test)]
mod tests {
    use super::*;

    /// Flat ground at 10 m with a straight river `width` m wide whose line
    /// runs along `dir` through `c`, settled.
    struct River {
        c: Vec2,
        dir: Vec2,
        width: f32,
    }

    impl Ground for River {
        fn height(&self, _p: Vec2) -> f32 {
            10.0
        }
        fn wet(&self, p: Vec2) -> bool {
            let n = Vec2::new(-self.dir.y, self.dir.x);
            (p - self.c).dot(n).abs() < self.width * 0.5
        }
        fn size(&self) -> f32 {
            512.0
        }
        fn settled(&self) -> bool {
            true
        }
    }

    fn river(width: f32) -> (River, Water) {
        let r = River { c: Vec2::new(256.0, 256.0), dir: Vec2::new(1.0, 1.0).normalize(), width };
        let w = Water::new(&r, Vec2::splat(100.0), Vec2::splat(412.0));
        (r, w)
    }

    /// A road meeting a straight river at 45 degrees gets a deck square to
    /// the water, its ends on the banks, and runs straight on the deck's
    /// axis for `APPROACH` m off each end.
    #[test]
    fn crossing_square_and_approach_straight() {
        let (r, water) = river(20.0);
        let cands = candidates(&water, &r, Vec2::splat(180.0), Vec2::splat(332.0), &|_| true);
        assert!(!cands.is_empty());
        for c in &cands {
            let off = c.axis().dot(r.dir).abs().asin().to_degrees();
            assert!(off < 3.0, "deck {off:.1} degrees off square");
            assert!((c.water - 20.0).abs() < 1.5, "water {:.1}", c.water);
        }
        // A road due south across the river (45 degrees to it).
        let line: Vec<Vec2> = (0..60).map(|k| Vec2::new(256.0, 80.0 + k as f32 * 6.0)).collect();
        let (out, sited, notes) = fit_mains(&[line], &water, &r, &[]);
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(sited.len(), 1);
        let site = sited[0];
        assert!(site.mid().distance(Vec2::new(256.0, 256.0)) <= SHIFT + 12.0);
        let road = &out[0];
        // Over water only on the deck.
        let wet: Vec<bool> = road.iter().map(|&p| water.wet(p)).collect();
        let crs = crate::world::town::crossings(road, &wet, 3.0, &|p| water.wet(p));
        assert_eq!(crs.len(), 1);
        // Straight on the axis from the far approach end to the near one.
        let [an, _, _, af] = site.line(APPROACH);
        let mut s = 0.0;
        let len = length(road);
        while s <= len {
            let p = crate::world::town::lots::point_at(road, s).0;
            let along = (p - an).dot(site.axis());
            let span = af.distance(an);
            if along > 0.5 && along < span - 0.5 {
                assert!(seg_foot(an, af, p).0 < 0.05, "road off the deck's axis at {p:?}");
            }
            s += 0.5;
        }
    }

    /// A stream under `CULVERT` m wide is sited too, and the street's
    /// profile pinned to a culvert's top over the water stays level with it
    /// at the ends and climbs to it no steeper than 1 in 8.
    #[test]
    fn culvert_pinned_over_the_level() {
        let (r, water) = river(2.5);
        let cands = candidates(&water, &r, Vec2::splat(200.0), Vec2::splat(312.0), &|_| true);
        assert!(cands.iter().all(|c| c.water < crate::world::town::CULVERT));
        assert!(!cands.is_empty());
        // Banks at 10 m, water at 10.2 m: the culvert's top at 10.45 m.
        let s: Vec<f32> = (0..=40).map(|k| k as f32).collect();
        let mut h = vec![10.0; s.len()];
        let top = 10.2 + 0.25;
        pin_profile(&s, &mut h, &[(15.0, top, -1), (19.0, top, 1)]);
        assert!((h[15] - top).abs() < 1e-5 && (h[19] - top).abs() < 1e-5);
        assert!(h[15] > 10.2 && h[19] > 10.2, "the street stands over the water's level");
        // Off the deck (15 to 19 m) no step steeper than 1 in 8.
        for k in (1..s.len()).filter(|&k| k <= 15 || k > 19) {
            assert!((h[k] - h[k - 1]).abs() <= PIN_GRADE + 1e-4, "{k}: {} -> {}", h[k - 1], h[k]);
        }
        assert!((h[0] - 10.0).abs() < 1e-5 && (h[40] - 10.0).abs() < 1e-5, "back on the ground's grade further off");
    }

    /// A junction or a street end left on the water's edge is moved off it.
    #[test]
    fn junction_kept_off_water() {
        let (_, water) = river(20.0);
        let mut g = Graph::default();
        // Three streets meeting a metre from the bank.
        let bank = Vec2::new(256.0, 256.0) + Vec2::new(1.0, -1.0).normalize() * 11.0;
        let j = g.add_node(bank);
        for d in [Vec2::new(1.0, -1.0), Vec2::new(-1.0, -1.0), Vec2::new(1.0, 1.0)] {
            let q = g.add_node(bank + d.normalize() * 20.0);
            g.add_seg(j, q, crate::world::town::rank::LANE, 0);
        }
        assert!(water.dist(bank) < KEEP_OFF);
        keep_off(&mut g, &water, &[], true);
        let p = g.nodes[j as usize];
        assert!(water.dist(p) >= KEEP_OFF, "junction still {:.1} m off water", water.dist(p));
        assert!(!water.wet(p));
        for n in 0..g.nodes.len() {
            if g.degrees()[n] > 0 {
                assert!(water.dist(g.nodes[n]) >= KEEP_OFF || g.degrees()[n] == 2);
            }
        }
    }
}
