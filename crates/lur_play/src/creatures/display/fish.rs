//! `fish`: a bear wades out into a shallow riffle, stands facing upstream
//! with its head low over the water, and every few seconds lunges and pins
//! with its fore paws. Where the water in reach is too deep to wade (a cut
//! channel, a tidal run at high water) it fishes from the edge instead. Now and then one comes up with a fish -- its entry's
//! `food` (a salmon) -- and carries it to the nearest dry bank to eat it.
//!
//! Params: `time` (seconds it watches the water at most), `reach` (metres it
//! looks for shallow water), `catch` (the chance a lunge brings up a fish),
//! `deep` (the deepest water it wades into, metres), `local` (1: only near a
//! biome that lists its `food`; display/mod.rs checks it).

use super::{face, Cast, Ctx, Drive, Kind, Member, Out, Overlay, Params, Run, Step};
use crate::anim::life::Act;
use crate::world::noise::Rng;
use glam::Vec3;

pub const KIND: Kind = Kind {
    name: "fish",
    rate: 8.0,
    holds: 0.5,
    cast: Cast::solo,
    params: &["time", "reach", "catch", "deep", "local"],
    words: &[],
    approach: false,
    roles: &[],
    ready,
    start,
};

fn ready(m: &Member) -> bool {
    m.walker_free()
}

#[derive(PartialEq)]
enum Phase {
    Wading,
    Watching,
    Lunging,
    Carrying,
    Eating,
}

struct Fish {
    spot: Vec3,
    bank: Vec3,
    yaw: f32,
    time: f32,
    catch: f32,
    phase: Phase,
    /// Seconds into the current phase, and into the watching altogether.
    t: f32,
    watched: f32,
    /// Seconds to the next lunge.
    next: f32,
}

fn start(cast: &[Member], p: &Params, rng: &mut Rng, ctx: &Ctx) -> Option<Box<dyn Run>> {
    let m = &cast[0];
    let reach = p.num("reach", 30.0, rng);
    let deep = p.num("deep", 0.8, rng);
    let (spot, bank, edge) = find_water(m.pos, m.half_w, reach, deep, |x, z| water_depth(ctx, x, z))?;
    // Wading: face upstream, into the current, where the fish come from, or
    // across the water if there is none to speak of. From the edge of water
    // too deep to wade: out over it.
    let c = ctx.terrain.current(spot.x, spot.z);
    let yaw = match edge {
        Some(out) => face(spot, out),
        None if c.length() > 0.05 => face(spot, spot - Vec3::new(c.x, 0.0, c.y)),
        None => face(bank, spot),
    };
    let time = p.num("time", 25.0 + rng.unit() * 35.0, rng);
    let catch = p.num("catch", 0.3, rng);
    Some(Box::new(Fish { spot, bank, yaw, time, catch, phase: Phase::Wading, t: 0.0, watched: 0.0, next: 2.0 + rng.unit() * 4.0 }))
}

/// Water over the ground at (x, z), metres: a river's, or the sea's where
/// the ground is under it now (a tidal channel, an estuary's shallows).
/// None on dry ground.
fn water_depth(ctx: &Ctx, x: f32, z: f32) -> Option<f32> {
    if let Some((_, d)) = ctx.terrain.inland_water(x, z) {
        return Some(d);
    }
    let d = ctx.terrain.sea_at(x, z) - ctx.terrain.height(x, z)?;
    (d > 0.0).then_some(d)
}

/// Where a bear at `from` fishes, looking out `reach` metres in a ring:
/// the stand, the last dry ground behind it (the bank) and, when it fishes
/// from the edge, a point out over the water to face. The nearest water
/// between 0.15 m and `deep` to wade into comes first, a couple of metres
/// in from where it starts; the thin film at a gentle edge is walked
/// through. Where every channel in reach drops past `deep` at once (a cut
/// channel, a tidal run at high water), it stands at the edge and fishes
/// from there, as bears do from a lip.
fn find_water(from: Vec3, half_w: f32, reach: f32, deep: f32, depth: impl Fn(f32, f32) -> Option<f32>) -> Option<(Vec3, Vec3, Option<Vec3>)> {
    let mut wade: Option<(f32, Vec3, Vec3)> = None;
    let mut edge: Option<(f32, Vec3, Vec3, Vec3)> = None;
    for k in 0..32 {
        let a = k as f32 / 32.0 * std::f32::consts::TAU;
        let dir = Vec3::new(a.sin(), 0.0, a.cos());
        let mut r = 0.0;
        let mut dry = from;
        let mut footing = from;
        while r < reach {
            let q = from + dir * r;
            match depth(q.x, q.z) {
                None => {
                    dry = q;
                    footing = q;
                }
                Some(d) if d <= 0.15 => footing = q,
                Some(d) if d < deep => {
                    // A couple of metres in from the edge, where the fish run.
                    let inn = from + dir * (r + 1.5 + half_w);
                    let ok = depth(inn.x, inn.z).is_some_and(|d| d < deep);
                    let spot = if ok { inn } else { q };
                    if wade.is_none_or(|b| r < b.0) {
                        wade = Some((r, spot, dry));
                    }
                    break;
                }
                Some(_) => {
                    if edge.is_none_or(|b| r < b.0) {
                        edge = Some((r, footing, dry, from + dir * (r + 3.0)));
                    }
                    break;
                }
            }
            r += 0.8;
        }
    }
    match (wade, edge) {
        (Some((_, spot, bank)), _) => Some((spot, bank, None)),
        (None, Some((_, spot, bank, out))) => Some((spot, bank, Some(out))),
        _ => None,
    }
}

impl Run for Fish {
    fn step(&mut self, cast: &[Member], ctx: &Ctx, rng: &mut Rng) -> Step {
        let m = &cast[0];
        self.t += ctx.dt;
        match self.phase {
            Phase::Wading => {
                if m.at(self.spot) {
                    self.phase = Phase::Watching;
                    self.t = 0.0;
                } else if self.t > 40.0 {
                    return Step::Done;
                }
                Step::On("wading out".into(), vec![Out { drive: Drive::Go { to: self.spot, speed: m.slow }, ..Default::default() }])
            }
            Phase::Watching => {
                self.watched += ctx.dt;
                if self.watched > self.time {
                    return Step::Done;
                }
                if self.t > self.next {
                    self.phase = Phase::Lunging;
                    self.t = 0.0;
                }
                // Head low over the water, weaving a little as it follows a fish.
                let pose = Overlay { head: -0.55 + 0.08 * (self.watched * 1.3).sin(), turn: 0.25 * (self.watched * 0.7).sin(), ..Default::default() };
                Step::On("watching the water".into(), vec![Out { drive: Drive::Stay { face: Some(self.yaw) }, pose, ..Default::default() }])
            }
            Phase::Lunging => {
                let t = self.t;
                if t > 1.2 {
                    if rng.unit() < self.catch {
                        self.phase = Phase::Carrying;
                    } else {
                        self.phase = Phase::Watching;
                        self.next = 3.0 + rng.unit() * 6.0;
                    }
                    self.t = 0.0;
                }
                // Up on the hind legs, then down hard with both fore paws.
                let up = (t / 0.45).min(1.0) * (1.0 - ((t - 0.45) / 0.35).clamp(0.0, 1.0));
                let pose = Overlay { rear: 0.45 * up, plant: 1.0, raise: 0.9 * up, head: -0.2 - 0.5 * (1.0 - up), jaw: 0.3 * up, ..Default::default() };
                Step::On("lunging".into(), vec![Out { drive: Drive::Stay { face: Some(self.yaw) }, pose, ..Default::default() }])
            }
            Phase::Carrying => {
                if m.at(self.bank) {
                    self.phase = Phase::Eating;
                    self.t = 0.0;
                } else if self.t > 40.0 {
                    return Step::Done;
                }
                let pose = Overlay { head: 0.15, ..Default::default() };
                Step::On("carrying a fish".into(), vec![Out { drive: Drive::Go { to: self.bank, speed: m.slow }, pose, held: true, ..Default::default() }])
            }
            Phase::Eating => {
                if self.t > 14.0 {
                    return Step::Done;
                }
                let pose = Overlay { head: -0.6, jaw: 0.25 * (self.t * 4.0).sin().abs(), paw: 0.15 * (self.t * 2.0).sin(), ..Default::default() };
                let face = face(self.bank, self.spot) + std::f32::consts::PI;
                Step::On("eating a fish".into(), vec![Out { drive: Drive::Stay { face: Some(face) }, pose, act: Some(Act::Sit), held: true, ..Default::default() }])
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Water east of x = 10, deepening `per_m` a metre from a 0.05 m film.
    fn bank(per_m: f32) -> impl Fn(f32, f32) -> Option<f32> {
        move |x, _| (x > 10.0).then(|| 0.05 + (x - 10.0) * per_m)
    }

    #[test]
    fn wades_past_the_thin_film_at_a_gentle_edge() {
        let (spot, bank_at, edge) = find_water(Vec3::ZERO, 0.5, 30.0, 0.8, bank(0.1)).expect("shallow water in reach");
        assert!(edge.is_none(), "wades in");
        let d = bank(0.1)(spot.x, spot.z).unwrap();
        assert!(d > 0.15 && d < 0.8, "stands in wading depth, not {d}");
        assert!(bank_at.x <= 10.0, "the bank is dry ground");
    }

    #[test]
    fn fishes_from_the_edge_of_a_cut_channel() {
        // Dry to x = 10, then three metres deep at once.
        let cut = |x: f32, _z: f32| (x > 10.0).then_some(3.0);
        let (spot, _, edge) = find_water(Vec3::ZERO, 0.5, 30.0, 0.8, cut).expect("water in reach");
        let out = edge.expect("fishes from the edge");
        assert!(spot.x <= 10.0 && spot.x > 9.0, "on the lip, at {}", spot.x);
        assert!(out.x > 10.0, "facing out over the water");
    }

    #[test]
    fn no_water_in_reach_no_fishing() {
        assert!(find_water(Vec3::ZERO, 0.5, 30.0, 0.8, |_, _| None).is_none());
    }
}
