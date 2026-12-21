//! The markers for karts behind: an arrow along the bottom of the race view
//! for each kart within `RANGE_M` behind the player, in its colour, across
//! the row where it is across the road, bigger and brighter as it closes,
//! and doubled and pulsing when it is about to pass.
//!
//! "Behind" is along the road: the gap is the difference in progress round
//! the course (metres, laps included), so a kart a lap down that is
//! physically ahead is a lap's length behind and gets no marker, and one a
//! lap up that is physically behind is ahead. The kart must also be no more
//! than `AHEAD_M` in front of the player's nose in the world, which keeps a
//! kart on another arm of a hairpin off the row.

use super::arms::Pose;
use super::Race;
use glam::Vec3;
use lur_ui::hud::Hud;

/// How far back along the road a kart gets a marker, metres.
pub const RANGE_M: f32 = 50.0;
/// Metres across the road from the player's line that put a marker at the
/// row's end.
pub const ACROSS_M: f32 = 8.0;
/// How far ahead of the player's nose, metres, a kart behind on the road
/// may be in the world and still be shown: a kart alongside is about to
/// pass.
pub const AHEAD_M: f32 = 1.5;
/// A kart nearer than this, metres, is about to pass.
pub const PASS_M: f32 = 5.0;
/// A kart closing faster than this, m/s, that would reach the player within
/// `PASS_S` seconds is about to pass.
pub const CLOSING_FAST: f32 = 4.0;
pub const PASS_S: f32 = 1.5;
/// An arrow's height at the edge of the range and alongside, in HUD scale
/// units, and its brightness at the edge (full alongside).
pub const SIZE_FAR: f32 = 5.0;
pub const SIZE_NEAR: f32 = 13.0;
pub const ALPHA_FAR: f32 = 0.35;
/// How fast an arrow about to pass pulses, a second.
pub const PULSE_HZ: f32 = 4.0;
/// The row: its foot above the bottom edge, and the room left clear of the
/// item panel (bottom left) and the minimap (bottom right), in HUD scale
/// units.
pub const ROW_FOOT: f32 = 3.0;
pub const CLEAR_LEFT: f32 = 150.0;
pub const CLEAR_RIGHT: f32 = 12.0;

/// A kart as the markers see it.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    pub k: usize,
    pub pose: Pose,
    /// Progress round the course, metres, laps included.
    pub progress: f32,
    /// Still racing: not out, not wrecked and waiting, not home, not carried
    /// round out of sight.
    pub racing: bool,
}

/// One marker: which kart, where across the row (-1 left to 1 right as the
/// player sees it), how near (0 at `RANGE_M`, 1 alongside), and whether it
/// is about to pass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marker {
    pub k: usize,
    pub x: f32,
    pub near: f32,
    pub passing: bool,
}

/// The markers for `me` among `all`, the farthest first so the nearest is
/// drawn over them. `mirror` flips the row as the screen is flipped.
pub fn markers(me: &Seen, all: &[Seen], mirror: bool) -> Vec<Marker> {
    let fwd = Vec3::new(me.pose.fwd.x, 0.0, me.pose.fwd.z).normalize_or(Vec3::NEG_Z);
    // Body X is right with forward -Z: forward cross up.
    let right = fwd.cross(Vec3::Y);
    let mut out: Vec<(f32, Marker)> = all
        .iter()
        .filter(|o| o.k != me.k && o.racing)
        .filter_map(|o| {
            let gap = me.progress - o.progress;
            if !(0.0..=RANGE_M).contains(&gap) {
                return None;
            }
            let rel = o.pose.pos - me.pose.pos;
            if rel.dot(fwd) > AHEAD_M {
                return None;
            }
            let across = (rel.dot(right) / ACROSS_M).clamp(-1.0, 1.0);
            let closing = (o.pose.vel - me.pose.vel).dot(fwd);
            let passing = gap < PASS_M || (closing > CLOSING_FAST && gap / closing < PASS_S);
            let m = Marker { k: o.k, x: if mirror { -across } else { across }, near: 1.0 - gap / RANGE_M, passing };
            Some((gap, m))
        })
        .collect();
    out.sort_by(|a, b| b.0.total_cmp(&a.0));
    out.into_iter().map(|(_, m)| m).collect()
}

/// An arrow pointing up, `tall` high with its foot centred on (x, foot),
/// in rows of rects.
fn arrow(hud: &mut Hud, x: f32, foot: f32, tall: f32, ink: [f32; 4]) {
    let rows = tall.round().max(3.0) as u32;
    let step = tall / rows as f32;
    for i in 0..rows {
        let half = tall * 0.6 * (i as f32 + 1.0) / rows as f32;
        let y = foot - tall + i as f32 * step;
        hud.rect((x - half).floor(), y.floor(), (half * 2.0).ceil(), step.ceil(), ink);
    }
}

impl Race {
    /// The karts as the markers see them.
    fn seen(&self) -> Vec<Seen> {
        (0..self.karts().min(self.arms.poses.len()))
            .map(|k| {
                let l = self.laps_of(k);
                let wrecked = self.harm.get(k).is_some_and(|h| h.wreck > 0.0);
                Seen {
                    k,
                    pose: self.arms.poses[k],
                    progress: l.progress,
                    racing: self.arms.poses[k].on && !self.is_gone(k) && !wrecked && l.finish.is_none() && l.ghost <= 0.0,
                }
            })
            .collect()
    }

    /// Person `seat`'s markers now: none but while racing, and none while
    /// they are out, home, on the intro or on the results.
    pub(super) fn behind(&self, seat: usize) -> Vec<Marker> {
        let racing = matches!(self.phase, super::Phase::Racing) && self.walk.is_none() && self.podium.is_none();
        let Some(p) = self.pilots.get(seat) else { return Vec::new() };
        if !racing || p.watching || p.laps.finish.is_some() || self.is_gone(seat) {
            return Vec::new();
        }
        let all = self.seen();
        let Some(me) = all.get(seat) else { return Vec::new() };
        markers(me, &all, self.mirror)
    }

    /// The markers along the bottom of person `seat`'s view, `w` by `h`.
    pub(super) fn draw_behind(&self, seat: usize, hud: &mut Hud, w: f32, h: f32, s: f32) {
        let marks = self.behind(seat);
        if marks.is_empty() {
            return;
        }
        let m = (96.0 * s).min(h * 0.3).floor();
        let (lo, hi) = (24.0 + CLEAR_LEFT * s, w - m - 24.0 - CLEAR_RIGHT * s);
        let cx = w * 0.5;
        let half = (cx - lo).min(hi - cx).max(0.0);
        let foot = h - ROW_FOOT * s;
        let pulse = 0.5 + 0.5 * (self.clock * PULSE_HZ * std::f32::consts::TAU).sin();
        for mk in marks {
            let [r, g, b, _] = crate::vehicle::draw::kart_colour(mk.k);
            let x = cx + mk.x * half;
            let mut tall = (SIZE_FAR + (SIZE_NEAR - SIZE_FAR) * mk.near) * s;
            let mut a = ALPHA_FAR + (1.0 - ALPHA_FAR) * mk.near;
            if mk.passing {
                tall *= 1.0 + 0.15 * pulse;
                a = a.max(0.8 + 0.2 * pulse);
            }
            // A dark edge so a pale kart's arrow reads over a bright road.
            arrow(hud, x, foot + 1.5 * s, tall + 3.0 * s, [0.0, 0.0, 0.0, 0.45 * a]);
            arrow(hud, x, foot, tall, [r, g, b, a]);
            if mk.passing {
                // A second chevron over the first.
                let up = foot - tall * 0.75;
                arrow(hud, x, up + 1.5 * s, tall * 0.8 + 3.0 * s, [0.0, 0.0, 0.0, 0.45 * a]);
                arrow(hud, x, up, tall * 0.8, [1.0, 1.0, 1.0, 0.6 + 0.4 * pulse]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A kart going down -Z, as a kart faces with no yaw.
    fn kart(k: usize, x: f32, z: f32, progress: f32, speed: f32) -> Seen {
        Seen {
            k,
            pose: Pose { pos: Vec3::new(x, 0.0, z), fwd: Vec3::NEG_Z, on: true, vel: Vec3::NEG_Z * speed, ..Default::default() },
            progress,
            racing: true,
        }
    }

    #[test]
    fn only_karts_behind_in_range_and_racing_get_one() {
        let me = kart(0, 0.0, 0.0, 500.0, 20.0);
        let all = [
            me,
            // 20 m behind, a little right: shown.
            kart(1, 2.0, 20.0, 480.0, 20.0),
            // 60 m behind: past the range.
            kart(2, 0.0, 60.0, 440.0, 20.0),
            // Ahead.
            kart(3, 0.0, -10.0, 510.0, 20.0),
            // A lap down but in the world 10 m ahead: no marker.
            kart(4, 0.0, -10.0, 500.0 - 300.0 + 10.0, 20.0),
            // 10 m behind but out of the race.
            Seen { racing: false, ..kart(5, 0.0, 10.0, 490.0, 20.0) },
            // Behind on the road but in front in the world (a hairpin).
            kart(6, 0.0, -15.0, 470.0, 20.0),
        ];
        let got = markers(&me, &all, false);
        assert_eq!(got.iter().map(|m| m.k).collect::<Vec<_>>(), vec![1]);
        let m = got[0];
        assert!((m.x - 0.25).abs() < 1e-4, "2 m right of 8 m is a quarter of the way: {}", m.x);
        assert!((m.near - 0.6).abs() < 1e-4, "20 m of 50: {}", m.near);
        assert!(!m.passing);
    }

    #[test]
    fn the_nearest_is_drawn_last_and_a_closing_kart_is_passing() {
        let me = kart(0, 0.0, 0.0, 500.0, 20.0);
        let all = [
            me,
            // 4 m behind: about to pass on nearness alone.
            kart(1, -3.0, 4.0, 496.0, 20.0),
            // 12 m back closing at 10 m/s: there in 1.2 s.
            kart(2, 20.0, 12.0, 488.0, 30.0),
            // 30 m back at the same speed.
            kart(3, 0.0, 30.0, 470.0, 20.0),
        ];
        let got = markers(&me, &all, false);
        assert_eq!(got.iter().map(|m| m.k).collect::<Vec<_>>(), vec![3, 2, 1]);
        assert_eq!(got.iter().map(|m| m.passing).collect::<Vec<_>>(), vec![false, true, true]);
        // Far off to the right: held at the row's end.
        assert_eq!(got[1].x, 1.0);
        assert!(got[2].x < 0.0);
    }

    #[test]
    fn mirror_flips_the_row() {
        let me = kart(0, 0.0, 0.0, 500.0, 20.0);
        let all = [me, kart(1, 4.0, 10.0, 490.0, 20.0)];
        let plain = markers(&me, &all, false)[0];
        let flipped = markers(&me, &all, true)[0];
        assert!(plain.x > 0.0);
        assert_eq!(flipped.x, -plain.x);
        assert_eq!(flipped.near, plain.near);
    }
}
