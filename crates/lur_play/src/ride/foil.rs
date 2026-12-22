//! The hydrofoil: a board on a mast with a wing under the water, swapped for
//! the kayak while you sit in it (X, and X again to swap back). It leaves
//! and is left as the kayak is (kayak.rs).
//!
//! Slow, the board wallows on the water. From about 20 km/h the wing lifts it
//! clear, the drag falls away and it runs on at twice the kayak's pace,
//! banking into its turns. It follows the swell as long as the water falls
//! away no faster than the board can drop; off the back of a steep wave, or
//! with Space, the wing comes out of the water and it flies until it lands.
//! Running down the face of a wave pushes it. In water too shallow for the
//! mast the wing folds up and it stays down on the board.

use super::kayak::{bed, BOW, DRAFT, STERN};
use super::*;

/// Eye over the board, standing on it.
const FOIL_EYE: f32 = 1.6;
/// How far the wing hangs under the board, and how high the board rides over
/// the water at speed, metres.
const MAST: f32 = 1.05;
const RIDE: f32 = 0.7;
/// The speeds the wing begins to lift and carries the whole board at, m/s.
const LIFT: (f32, f32) = (4.5, 7.5);
/// Push, m/s², fading to nothing at these speeds with W and with Shift. The
/// water's drag settles it at about 15 m/s (53 km/h) and 18 m/s (64 km/h).
const PUSH: f32 = 4.5;
const TOP: (f32, f32) = (20.0, 28.0);
const G: f32 = 9.8;
/// How fast Space sends it up, m/s.
const HOP: f32 = 5.0;

/// What the board is doing, beyond what every ride keeps.
#[derive(Clone, Copy, Debug)]
pub struct Foil {
    /// The board's height and how fast it is rising.
    pub y: f32,
    pub v: f32,
    /// The water under it last step.
    level: f32,
    /// Seconds the wing has been out of the water.
    pub air: f32,
}

impl Ride {
    /// X in the kayak: the foil board instead, or the kayak again.
    pub(super) fn swap_foil(&mut self, p: &Player) {
        self.note = Some(match self.foil.take() {
            Some(_) => "KAYAK   W PADDLE  SHIFT SPRINT  S BACK  A D TURN  X FOIL  K GET OUT".into(),
            None => {
                self.foil = Some(Foil { y: p.pos.y, v: 0.0, level: p.pos.y, air: 0.0 });
                self.aground = false;
                self.stroke = 0.0;
                "FOIL   W GO  SHIFT FASTER  A D TURN  SPACE HOP ONCE IT IS UP  S SLOW  X KAYAK  K GET OUT".into()
            }
        });
    }

    /// Whether the board is up on its wing.
    pub fn foiling(&self) -> bool {
        self.mode == Mode::Kayak && self.foil.is_some_and(|f| f.y - f.level > 0.25)
    }

    /// One step on the foil. `level` is the water surface at the board.
    pub(super) fn foil(&mut self, p: &mut Player, input: &MoveInput, store: &Store, level: f32, jump: bool, dt: f32) {
        let Some(mut f) = self.foil else { return };
        let rise = f.y - level;
        // The wing is in the water; the board is clear of it.
        let wet = rise < MAST;
        let up = rise > 0.15;

        // Steering: toward the view, tighter once it is up on the wing.
        let diff = wrap(p.yaw - self.heading);
        let rate = if up { 1.5 } else { 0.9 } * if wet { 1.0 } else { 0.25 };
        let want = if diff.abs() < 1.7 { (diff * 3.0).clamp(-rate, rate) } else { 0.0 };
        self.steer += (want - self.steer) * (dt * 4.0).min(1.0);
        self.heading = wrap(self.heading + self.steer * dt);
        self.turn_rate += (self.steer - self.turn_rate) * (dt * 5.0).min(1.0);
        let dir = dir_of(self.heading);

        // Along: the push, the water's drag, and the slope of the wave.
        if wet {
            let top = if self.boosting { TOP.1 } else { TOP.0 };
            let mut a = 0.0;
            if input.forward {
                a += PUSH * (1.0 - self.speed / top).max(0.0);
            }
            if input.back {
                a -= if self.speed > 0.3 { 5.0 } else { 0.0 };
            }
            a -= if up { 0.02 * self.speed + 0.004 * self.speed * self.speed.abs() } else { 0.1 * self.speed + 0.03 * self.speed * self.speed.abs() };
            a -= self.water_slope.dot(glam::Vec2::new(dir.x, dir.z)) * G * 0.6;
            a -= self.steer.abs() * self.speed * 0.06;
            self.speed = (self.speed + a * dt).max(-1.0);
        }

        // Up and down: the wing holds the board at its height over the water
        // and carries it with the swell, but nothing pulls it down faster
        // than it falls.
        let depth = bed(store, p.pos.x, p.pos.z, level).map_or(40.0, |b| level - b);
        let lift = if depth > MAST + 0.35 { smoothstep(LIFT.0, LIFT.1, self.speed) } else { 0.0 };
        let water_v = ((level - f.level) / dt).clamp(-6.0, 6.0);
        if wet && jump && rise > 0.3 {
            f.v = f.v.max(0.0) + HOP;
        }
        let acc = if wet { ((RIDE * lift - rise) * 40.0 - (f.v - water_v) * 11.0).max(-G) } else { -G };
        f.v += acc * dt;
        f.y += f.v * dt;
        if f.y < level - 0.12 {
            // The board slaps down.
            let hit = water_v - f.v;
            if hit > 3.0 {
                self.speed *= 1.0 - (hit * 0.03).min(0.3);
                self.shake += (hit * 0.012).min(0.08);
            }
            f.y = level - 0.12;
            f.v = f.v.max(water_v);
        }
        f.level = level;
        f.air = if f.y - level < MAST { 0.0 } else { f.air + dt };

        // Over the water, the current carrying it while it is in it.
        let drift = if wet { Vec3::new(self.current.x, 0.0, self.current.y) } else { Vec3::ZERO };
        let total = (dir * self.speed + drift) * dt;
        let n = (total.length() / 0.15).ceil().max(1.0) as i32;
        let sub = total / n as f32;
        let mut aground = false;
        for _ in 0..n {
            let ahead = p.pos + sub * 4.0;
            if !store.loaded((ahead.x * 4.0).floor() as i32, (level * 4.0).floor() as i32, (ahead.z * 4.0).floor() as i32) {
                break;
            }
            let mut moved = false;
            for d in [sub, Vec3::new(sub.x, 0.0, 0.0), Vec3::new(0.0, 0.0, sub.z)] {
                if d.length_squared() < 1e-10 {
                    continue;
                }
                match self.board_clear(store, p.pos + d, f.y, level) {
                    Ok(()) => {
                        p.pos += Vec3::new(d.x, 0.0, d.z);
                        moved = true;
                        if d != sub {
                            self.speed *= 0.98;
                        }
                        break;
                    }
                    Err(shallow) => aground |= shallow,
                }
            }
            if !moved {
                let hit = self.speed.abs();
                self.speed = if aground { self.speed * 0.4 } else { -self.speed * 0.2 };
                self.shake += (hit * 0.015).min(0.1);
                break;
            }
        }
        if aground && !self.aground {
            self.note = Some("AGROUND   TURN BACK TO DEEP WATER, OR K TO GET OUT".into());
        }
        self.aground = aground;

        // Down on dry land, or the river's surface ended: off it.
        if let Some(b) = bed(store, p.pos.x, p.pos.z, level).filter(|b| *b > level - 0.02 && f.y <= *b + 0.1) {
            self.mode = Mode::Foot;
            self.foil = None;
            p.pos.y = b;
            p.body.vel = Vec3::ZERO;
            self.note = Some("ON FOOT".into());
            return;
        }
        p.pos.y = f.y;
        p.body.vel = dir * self.speed + drift + Vec3::Y * f.v;
        p.body.on_ground = wet;
        p.swimming = false;

        // Spray off the mast: fx/hooks.rs throws some as each stroke ends.
        if wet && self.speed > 3.0 {
            self.paddle_t += dt * self.speed * 0.5;
        }
        self.stroke = if (self.paddle_t.floor() as i64) % 2 == 0 { -0.01 } else { 0.01 };

        // Pose: banked so the turn's push goes down through the board, the
        // nose following the way it is going.
        let bank = (self.speed * self.turn_rate / G).atan().clamp(-0.6, 0.6);
        self.lean += (bank - self.lean) * (dt * 6.0).min(1.0);
        let nose = (f.v / self.speed.max(4.0)).atan().clamp(-0.3, 0.3);
        self.body_pitch += (nose - self.body_pitch) * (dt * 6.0).min(1.0);
        // The knees take up what the board does over short waves.
        let target = f.y + FOIL_EYE;
        let (x, v) = smooth_damp((self.eye_y - target).clamp(-0.4, 0.4), self.eye_v, 0.14, dt);
        self.bob = 0.0;
        self.bob_v = 0.0;
        self.eye_y = target + x;
        self.eye_v = v;
        self.shake *= 1.0 - (dt * 6.0).min(1.0);
        self.foil = Some(f);
    }

    /// Can the board be at `q`, its deck at `y`? As `hull_clear`: Err(true)
    /// where the bed comes up under it, Err(false) where something stands in
    /// the way of it or its rider.
    fn board_clear(&self, store: &Store, q: Vec3, y: f32, level: f32) -> Result<(), bool> {
        let dir = dir_of(self.heading);
        for along in [0.0f32, BOW * 0.7, -STERN * 0.7] {
            let s = q + dir * along;
            if bed(store, s.x, s.z, level.max(y)).is_some_and(|b| b > y.min(level) - DRAFT && b > y - 0.3) {
                return Err(true);
            }
        }
        if hits_hard(store, Vec3::new(q.x, y.max(level) + 0.3, q.z), 0.3, 1.4) {
            return Err(false);
        }
        Ok(())
    }
}

/// The foil board, nose toward -Z, its deck's underside `DECK` voxels up;
/// 1/10 m voxels. With `rider`, someone standing side-on to it.
pub(super) fn foil_model(g: &mut Grid, rider: bool) {
    let deck = DECK as i32;
    for z in 5..26 {
        let t = (z as f32 + 0.5 - 15.5) / 10.5;
        let half = 3.6 * (1.0 - t.abs().powi(3)).max(0.0).sqrt();
        for x in 0..32 {
            if (x as f32 + 0.5 - 16.0).abs() <= half {
                g.fill([x, deck, z], [x + 1, deck + 1, z + 1], if (12..15).contains(&z) || (18..21).contains(&z) { TYRE } else { HULL });
            }
        }
    }
    g.rod([16.0, 1.0, 18.0], [16.0, DECK, 18.0], 0.45, METAL);
    g.rod([16.0, 1.0, 13.0], [16.0, 1.0, 22.0], 0.5, SUIT_DARK);
    g.fill([10, 1, 13], [22, 2, 15], SUIT_DARK);
    g.fill([13, 1, 21], [19, 2, 22], SUIT_DARK);
    if !rider {
        return;
    }
    let y = DECK + 1.0;
    for (z, knee) in [(13.5f32, 13.0f32), (19.5, 19.0)] {
        g.ellipsoid([15.8, y + 0.4, z], [1.2, 0.6, 0.7], BOOT);
        seg(g, [15.8, y + 0.8, z], [14.6, y + 3.6, knee], 0.7, SUIT_DARK);
        seg(g, [14.6, y + 3.6, knee], [16.6, y + 6.6, 16.4], 0.85, SUIT_DARK);
    }
    seg(g, [16.6, y + 6.8, 16.4], [16.0, y + 11.0, 15.8], 1.35, SUIT);
    g.ellipsoid([16.1, y + 9.4, 15.9], [1.7, 1.9, 1.7], JACKET);
    for (z, hand) in [(14.6f32, [15.0f32, 8.6, 10.4]), (17.2, [15.2, 8.4, 21.2])] {
        seg(g, [16.0, y + 11.0, z], [hand[0], y + hand[1], hand[2]], 0.55, SUIT);
        g.ellipsoid([hand[0], y + hand[1], hand[2]], [0.6, 0.6, 0.6], SKIN);
    }
    g.ellipsoid([15.9, y + 13.6, 15.4], [1.2, 1.4, 1.2], SKIN);
    g.ellipsoid([15.9, y + 14.4, 15.6], [1.4, 0.9, 1.4], HELMET);
}

/// How far up its grid the board's deck is.
const DECK: f32 = 11.0;

/// The model stands on its deck, with the mast hanging under.
pub(super) fn foil_pivot(m: &mut Model) {
    m.pivot = Vec3::new(16.0, DECK, 16.0);
}

#[cfg(test)]
mod tests {
    use super::super::testutil::*;
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn on_foil(s: &Store, level: f32) -> Rider {
        let mut p = rider_at(0.0, level);
        let Rider { p: body, ride } = &mut p;
        ride.toggle_kayak(body, s, level);
        assert_eq!(ride.mode, Mode::Kayak);
        ride.toggle_bike(body);
        assert!(ride.foil.is_some());
        p
    }

    fn go(p: &mut Rider, s: &Store, input: MoveInput, secs: f32, level: impl Fn(f32, f32) -> f32, t: &mut f32, mut each: impl FnMut(&Rider, f32)) {
        for _ in 0..(secs / DT) as i32 {
            let l = level(p.pos.x, *t);
            p.update(&input, s, l, (l, glam::Vec2::ZERO), false, DT);
            *t += DT;
            each(p, level(p.pos.x, *t));
        }
    }

    fn w() -> MoveInput {
        MoveInput { forward: true, ..Default::default() }
    }

    #[test]
    fn rises_at_speed_and_settles_when_it_stops() {
        let s = land(|_| 10.0);
        let mut p = on_foil(&s, 14.0);
        let mut t = 0.0;
        go(&mut p, &s, w(), 0.5, |_, _| 14.0, &mut t, |_, _| {});
        assert!(p.pos.y < 14.1, "up before it had any speed: {}", p.pos.y);
        go(&mut p, &s, w(), 8.0, |_, _| 14.0, &mut t, |_, _| {});
        let v = p.ride.speed;
        assert!((p.pos.y - 14.0 - RIDE).abs() < 0.05 && p.ride.foiling(), "rides at {}", p.pos.y);
        assert!((11.0..17.0).contains(&v), "speed {v}");
        go(&mut p, &s, MoveInput { back: true, ..Default::default() }, 6.0, |_, _| 14.0, &mut t, |_, _| {});
        assert!((p.pos.y - 14.0).abs() < 0.05 && !p.ride.foiling(), "settled at {}", p.pos.y);
    }

    #[test]
    fn space_hops_it_and_it_comes_back_to_its_height() {
        let s = land(|_| 10.0);
        let mut p = on_foil(&s, 14.0);
        let mut t = 0.0;
        go(&mut p, &s, w(), 5.0, |_, _| 14.0, &mut t, |_, _| {});
        let mut top = 0.0f32;
        go(&mut p, &s, MoveInput { jump: true, ..w() }, 2.5, |_, _| 14.0, &mut t, |p, l| top = top.max(p.pos.y - l));
        assert!((1.5..2.6).contains(&top), "hopped to {top}");
        assert!((p.pos.y - 14.0 - RIDE).abs() < 0.1, "back at {}", p.pos.y);
    }

    #[test]
    fn follows_a_swell_and_never_goes_under_it() {
        let s = land(|_| 5.0);
        let swell = |x: f32, t: f32| 14.0 + 0.8 * ((x + 6.0 * t) * 0.16).sin();
        let mut p = on_foil(&s, swell(0.0, 0.0));
        let mut t = 0.0;
        go(&mut p, &s, w(), 9.0, swell, &mut t, |p, l| {
            let h = p.pos.y - l;
            assert!((-0.35..2.5).contains(&h), "{h} over the water at x {}", p.pos.x);
        });
        assert!(p.ride.speed > 9.0, "bogged down at {}", p.ride.speed);
    }

    #[test]
    fn stays_down_in_the_shallows_and_stops_at_a_bar() {
        let s = land(|x| if x < 40.0 { 13.0 } else { 14.5 });
        let mut p = on_foil(&s, 14.0);
        let mut t = 0.0;
        go(&mut p, &s, w(), 12.0, |_, _| 14.0, &mut t, |p, _| assert!(p.pos.y < 14.2, "up in a metre of water"));
        assert!(p.pos.x < 40.0, "ran up the beach to {}", p.pos.x);
    }
}
