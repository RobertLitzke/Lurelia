//! What makes a kart race feel like one, items or none: the
//! slipstream behind another kart, the rocket start, and the countdown
//! lights on the gantry.

use super::arms::ItemRules;
use super::fight::kart;
use super::{Phase, Race, Wheel};
use crate::juice::{RaceMoment as Moment, Start};
use crate::vehicle::Vehicle;
use glam::{Quat, Vec2, Vec3};

/// The slipstream: within `ItemRules::draft_back` metres behind another
/// kart and this close to its line...
const DRAFT_SIDE: f32 = 2.0;
/// ...for this long, a kart may run this share over its top speed, pushed
/// toward it this hard (m/s²), in full up to `draft_full` behind and less
/// further back. Behind a kart that is itself in a slipstream or riding a
/// rail (a chain) it reaches `chain_side` either side and pushes harder, so
/// a pack in line pulls together; pulled out of one, the push lingers for
/// `sling_s` (the slingshot), so a kart can finish its pass rather than
/// stall alongside.
const DRAFT_AFTER: f32 = 1.0;
// The speed a slipstream carries a kart to, over its top: `Perk::tow_top`,
// 1.06 for most drivers.
const DRAFT_PUSH: f32 = 3.0;

/// The slipstream's air ribbons (`Race::draw_draft`): where each runs across
/// the zone (a share of its half-width) and how high, metres; from how far
/// behind the kart ahead they start, the length of each straight piece,
/// how far they wave, how wide they are (metres), their colour (linear) and
/// how strong they are uncharged and fully charged.
const RIBBONS: [(f32, f32); 4] = [(-0.75, 0.35), (-0.3, 0.75), (0.3, 0.75), (0.75, 0.35)];
const RIBBON_FROM: f32 = 1.6;
const RIBBON_SEG: f32 = 1.0;
const RIBBON_WAVE: f32 = 0.2;
const RIBBON_GUST: f32 = 0.7;
const RIBBON_W: f32 = 0.09;
const RIBBON_INK: [f32; 3] = [0.55, 0.82, 1.0];
const RIBBON_ALPHA: (f32, f32) = (0.15, 0.55);

/// The share of the slipstream's push `gap` metres behind a kart: 1 up to
/// `draft_full`, easing smoothly to `draft_edge` at `draft_back`, both
/// stretched by `reach` (`Perk::tow_reach`).
fn draft_share(r: &ItemRules, gap: f32, reach: f32) -> f32 {
    let (full, back) = (r.draft_full * reach, r.draft_back * reach);
    let t = ((gap - full) / (back - full).max(0.1)).clamp(0.0, 1.0);
    1.0 - (1.0 - r.draft_edge) * t * t * (3.0 - 2.0 * t)
}

/// The rocket start: the throttle held from when "1" shows gives this much
/// at GO, m/s; held from before "2" the engine bogs for this long.
pub(super) const ROCKET_KICK: f32 = 4.0;
pub(super) const BOG_SECS: f32 = 0.5;

impl Race {
    /// Who is in whose slipstream this step, and the push it gives: in full
    /// close behind, less further back, more down a chain of karts in line,
    /// and a slingshot for a moment after pulling out.
    pub(super) fn slipstream(&mut self, w: &mut [Wheel], dt: f32) {
        let n = self.karts();
        self.draft.resize(n, 0.0);
        self.sling.resize(n, (0.0, 0.0));
        self.towing.resize(n, None);
        let at = |r: &Race, k: usize| {
            let l = r.laps_of(k);
            (l.progress, l.place.map_or(0.0, |p| p.off), l.finish.is_some())
        };
        // The links of a chain, as of last step: karts in a slipstream, or
        // on a rail.
        let after = |r: &Race, k: usize| DRAFT_AFTER * r.perk(k).tow_catch;
        let links: Vec<bool> = (0..n).map(|j| self.draft[j] >= after(self, j) || self.on_rail(j)).collect();
        let r = self.arms.rules.clone();
        for k in 0..n {
            let (p, off, done) = at(self, k);
            // The driver's slipstream (`Perk`): how far it reaches, how soon
            // it catches, and how hard and how long it pushes.
            let perk = self.perk(k);
            let (reach, catch, sling_s) = (perk.tow_reach, after(self, k), r.sling_s * perk.sling);
            // The nearest kart it is in the slipstream of, and the share of
            // the push that gives.
            let tow = (0..n)
                .filter(|&j| j != k && !done)
                .filter_map(|j| {
                    let (q, o, _) = at(self, j);
                    let side = if links[j] { r.chain_side } else { DRAFT_SIDE } * reach.sqrt();
                    ((1.5..r.draft_back * reach).contains(&(q - p)) && (o - off).abs() < side).then_some((q - p, links[j], j))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0));
            self.towing[k] = tow.map(|t| t.2);
            let tow = tow.map(|(gap, chain, _)| draft_share(&r, gap, reach) * if chain { r.chain_push } else { 1.0 });
            let was = self.draft[k];
            self.draft[k] = if tow.is_some() { was + dt } else { 0.0 };
            let push = match tow {
                Some(share) if self.draft[k] >= catch => {
                    self.sling[k] = (0.0, share);
                    share
                }
                Some(_) => {
                    self.sling[k].0 = 0.0;
                    0.0
                }
                None => {
                    // Just pulled out of a slipstream it had ridden: the slingshot.
                    if was >= catch {
                        self.sling[k].0 = sling_s;
                        if let Some(p) = self.pilots.get_mut(k).filter(|_| sling_s > 0.0 && !done) {
                            p.moments.push(Moment::Slingshot);
                        }
                    }
                    let (left, share) = self.sling[k];
                    self.sling[k].0 = (left - dt).max(0.0);
                    if sling_s > 0.0 { share * left / sling_s } else { 0.0 }
                }
            };
            if push <= 0.0 {
                continue;
            }
            if let (Some(p), true) = (self.pilots.get_mut(k), tow.is_some() && was < catch) {
                p.moments.push(Moment::Slipstream);
            }
            if let Some(car) = kart(&mut self.bots, w, k) {
                let top = car.spec.top_speed * perk.tow_top;
                let fwd = car.forward();
                let flat = Vec3::new(fwd.x, 0.0, fwd.z).normalize_or_zero();
                if car.grounded > 0 && car.b.vel.dot(flat) < top && car.b.vel.dot(flat) > car.spec.top_speed * 0.7 {
                    car.b.vel += flat * DRAFT_PUSH * perk.tow_push * push * dt;
                    if let Some(t) = self.tally.get_mut(k).filter(|_| tow.is_some()) {
                        t.draft_s += dt;
                    }
                }
            }
        }
    }

    /// Air ribbons off the kart person `h` is in the slipstream of, laid
    /// over the zone that tows (as wide and as long as `slipstream` reads
    /// it, following the road), fainter toward its end and stronger as the
    /// slipstream charges. None while out of every slipstream.
    pub(super) fn draw_draft(&self, h: usize, out: &mut lur_scene::overlay::Overlay) {
        if !matches!(self.phase, Phase::Racing) || self.pilots.get(h).is_none_or(|p| p.laps.finish.is_some()) {
            return;
        }
        let Some(Some(j)) = self.towing.get(h).copied() else { return };
        let Some(pose) = self.arms.poses.get(j).filter(|p| p.on) else { return };
        let Some(pl) = self.laps_of(j).place else { return };
        let r = &self.arms.rules;
        let reach = self.perk(h).tow_reach;
        let len = r.draft_back * reach;
        let chain = self.draft.get(j).is_some_and(|&d| d >= DRAFT_AFTER * self.perk(j).tow_catch) || self.on_rail(j);
        let side = if chain { r.chain_side } else { DRAFT_SIDE } * reach.sqrt();
        let charge = self.draft_charge(h);
        let alpha = RIBBON_ALPHA.0 + (RIBBON_ALPHA.1 - RIBBON_ALPHA.0) * charge;
        let y0 = self.track.height_at(pl.s).unwrap_or(pose.pos.y);
        let segs = ((len - RIBBON_FROM) / RIBBON_SEG).ceil().max(1.0) as usize;
        for (i, &(lane, up)) in RIBBONS.iter().enumerate() {
            let mut prev: Option<Vec3> = None;
            for n in 0..=segs {
                let d = (RIBBON_FROM + n as f32 * RIBBON_SEG).min(len);
                let s = pl.s - d;
                let (p, dir) = self.track.at(s);
                let right = Vec2::new(-dir.y, dir.x);
                // A wave running back down each ribbon, as air shed off a kart.
                let wave = RIBBON_WAVE * (d * 0.45 - self.clock * 9.0 + i as f32 * 1.7).sin();
                let q = p + right * (pl.off + lane * side + wave);
                let y = pose.pos.y + self.track.height_at(s).map_or(0.0, |g| g - y0) + up + 0.5 * wave;
                let at = Vec3::new(q.x, y, q.y);
                if let Some(a) = prev {
                    // Fading toward the zone's end, and broken into gusts
                    // streaming back off the kart.
                    let fade = (1.0 - d / len).max(0.0).sqrt();
                    let gust = 0.5 + 0.5 * (d * RIBBON_GUST - self.clock * 16.0 + i as f32 * 2.1).sin();
                    let a_now = alpha * fade * gust * gust;
                    if a_now > 0.01 {
                        out.line(a, at, RIBBON_W * (0.6 + 0.4 * charge), [RIBBON_INK[0], RIBBON_INK[1], RIBBON_INK[2], a_now]);
                    }
                }
                prev = Some(at);
            }
        }
    }

    /// How far person `h`'s slipstream has charged, 0 to 1.
    pub(super) fn draft_charge(&self, h: usize) -> f32 {
        self.draft.get(h).map_or(0.0, |&d| (d / (DRAFT_AFTER * self.perk(h).tow_catch)).min(1.0))
    }

    /// Whether person `h` is in a slipstream now, for their HUD.
    pub(super) fn drafting(&self, h: usize) -> bool {
        self.draft.get(h).is_some_and(|&d| d >= DRAFT_AFTER * self.perk(h).tow_catch)
    }
}

impl Race {
    /// At GO: a kick for each person who held the throttle from "1", a
    /// bogged engine for one who held it from before "2", and a rocket start
    /// for about half the rivals.
    pub(super) fn rocket_start(&mut self, w: &mut [Wheel]) {
        for (p, wh) in self.pilots.iter_mut().zip(w.iter_mut()) {
            let mut start = Start::Clean;
            if let Some(from) = p.gas_from.take() {
                if from > 2.0 {
                    p.bog = BOG_SECS;
                    wh.ride.hold = true;
                    start = Start::Bogged;
                } else if from <= 1.0 {
                    if let Some(car) = wh.ride.car_mut() {
                        rocket_kick(car);
                    }
                    start = Start::Rocket;
                }
            }
            p.moments.push(Moment::Started(start));
        }
        let n = self.bots.len();
        for i in 0..n {
            if (i + self.laps as usize) % 2 == 0 {
                rocket_kick(&mut self.bots[i].car);
            }
        }
    }
}

/// The rocket start's kick, and half a second at the boosted top speed.
fn rocket_kick(car: &mut Vehicle) {
    let fwd = car.forward();
    car.b.vel += fwd * ROCKET_KICK;
    car.kick_t = 0.5;
}

/// The countdown lights: this many lamps across the middle of the gantry's
/// beam, on its face toward the grid, this far apart. Each is a square of
/// the shooter's lamp bars (`avatar::LAMP_M`, 0.22 m long), `LAMP_BARS` of
/// them stacked at `LAMP_SCALE` times their size: 0.9 m across.
const LAMPS: usize = 4;
const LAMP_GAP: f32 = 1.2;
const LAMP_BARS: usize = 4;
const LAMP_SCALE: f32 = 4.0;
/// Seconds the lamps stay green after GO.
const GREEN_FOR: f32 = 3.0;
const RED: [f32; 3] = [0.9, 0.0, 0.0];
const GREEN: [f32; 3] = [0.15, 1.0, 0.2];
const UNLIT: [f32; 3] = [0.05, 0.05, 0.06];

impl Race {
    /// Each countdown lamp: its middle, the way across the road, and its
    /// colour if lit. The first three go red at 3, 2 and 1, and at GO all
    /// four go green for a few seconds. None on a course without a gantry.
    fn gantry_lamps(&self) -> Vec<(Vec3, Vec2, Option<[f32; 3]>)> {
        let Some(clear) = self.gate else { return Vec::new() };
        let (reds, green) = match self.phase {
            // `left` is the number the HUD shows: 3, 2, 1.
            Phase::Grid(t) => (4usize.saturating_sub(t.max(0.0).ceil() as usize).min(3), false),
            Phase::Racing | Phase::Done(_) => (0, self.clock < GREEN_FOR),
        };
        let (p, d) = self.track.at(0.0);
        let road = self.track.height_at(0.0).unwrap_or(0.0);
        let side = Vec2::new(-d.y, d.x);
        // The middle of the beam's metre of depth, just off its face toward
        // the grid (the beam is half a metre thick on the line).
        let y = road + clear + 0.5;
        (0..LAMPS)
            .map(|i| {
                let q = p + side * ((i as f32 - (LAMPS - 1) as f32 * 0.5) * LAMP_GAP) - d * 0.37;
                let lit = if green {
                    Some(GREEN)
                } else if i < reds {
                    Some(RED)
                } else {
                    None
                };
                (Vec3::new(q.x, y, q.y), side, lit)
            })
            .collect()
    }

    /// The lamps drawn: lit ones glowing, the rest dark.
    pub(super) fn gantry_instances(&self, weapons: usize, models: &[crate::models::Model], out: &mut Vec<(usize, crate::models::Instance)>) {
        use crate::brain::avatar::{LAMP_M, LAMP_VOX};
        let lamp = weapons + crate::combat::viewmodel::COUNT + LAMP_M;
        let bar = LAMP_VOX * LAMP_SCALE;
        for (at, side, lit) in self.gantry_lamps() {
            // The bar's length (model x) across the road.
            let yaw = (-side.y).atan2(side.x);
            for j in 0..LAMP_BARS {
                let y = (j as f32 - (LAMP_BARS - 1) as f32 * 0.5) * bar;
                let tint = lit.unwrap_or(UNLIT);
                if let Some(inst) = crate::shooter::hold::sized(lamp, models, at + Vec3::Y * y, yaw, Quat::IDENTITY, tint, LAMP_SCALE) {
                    out.push(inst);
                }
            }
        }
    }

    /// The lit lamps' light on the grid and the line, for `Game`'s lamps.
    pub(super) fn gantry_glow(&self) -> impl Iterator<Item = (Vec3, f32, [f32; 3], f32)> {
        let (_, d) = self.track.at(0.0);
        let back = Vec3::new(-d.x, -0.6, -d.y);
        self.gantry_lamps().into_iter().filter_map(move |(at, _, lit)| lit.map(|c| (at + back, 9.0, c, 1.2)))
    }
}
