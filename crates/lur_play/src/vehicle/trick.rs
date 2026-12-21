//! Air tricks: a press of the trick key in the air turns the car one whole
//! turn, a front flip, a backflip (S held) or a barrel roll (A or D held),
//! and holding the key chains the next. A trick counts when its turn is
//! finished and the car comes down clean on it, and a clean landing pays
//! more for each (`Vehicle::after`). One left half done lands the car on its
//! nose, side or roof. Bots never press the key.

use super::body::Body;
use super::Controls;
use glam::Vec3;
use std::f32::consts::TAU;

/// Turning speed through the middle of a trick, rad/s: a whole turn takes
/// about 0.6 s, so an ordinary kart jump (about a second) has room for one
/// pressed early.
pub const SPIN_RATE: f32 = 12.5;
/// How fast it slows over the last of the turn (rad/s for each radian left),
/// and the slowest it goes before it is done, so it comes to rest square.
const SPIN_EASE: f32 = 8.0;
const SPIN_SLOW: f32 = 0.6;
/// Radians short of a whole turn that count as done: the turn ends here, and
/// a car that touches down this close still has its trick.
pub const SPIN_DONE: f32 = 0.03;
pub const SPIN_SLACK: f32 = 0.5;
/// How hard the body is held to the trick's turning, 1/s.
pub const SPIN_PULL: f32 = 20.0;
/// What each trick landed adds to a clean landing's kick, as a share of it,
/// and to a kart's boosted seconds; and the most tricks that pay.
pub const TRICK_KICK: f32 = 0.5;
pub const TRICK_SECS: f32 = 0.5;
pub const TRICK_MOST: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TrickKind {
    Flip,
    Backflip,
    /// 1 to the right, -1 to the left.
    Roll(f32),
}

impl TrickKind {
    /// What the keys ask for: A or D a roll that way, else S a backflip,
    /// else (W or nothing, since a kart's W is its throttle) a front flip.
    pub fn from_keys(c: &Controls) -> TrickKind {
        if c.roll.abs() > 0.3 {
            TrickKind::Roll(c.roll.signum())
        } else if c.pitch < -0.3 {
            TrickKind::Backflip
        } else {
            TrickKind::Flip
        }
    }
}

/// A trick under way: its kind and the radians of its turn still to go.
#[derive(Clone, Copy, Debug)]
pub struct Spin {
    pub kind: TrickKind,
    pub left: f32,
}

impl Spin {
    pub fn new(kind: TrickKind) -> Spin {
        Spin { kind, left: TAU }
    }

    /// The axis it turns about, in the world, signed so that turning the
    /// trick's way is positive. W noses down, a negative turn about the right
    /// axis, and D rolls right, a negative turn about the backward axis (as
    /// in `assist::air`).
    pub fn axis(&self, b: &Body) -> Vec3 {
        match self.kind {
            TrickKind::Flip => -(b.rot * Vec3::X),
            TrickKind::Backflip => b.rot * Vec3::X,
            TrickKind::Roll(d) => -(b.rot * Vec3::Z) * d,
        }
    }

    /// The turning speed wanted now, slowing into the end of the turn.
    pub fn rate(&self) -> f32 {
        (self.left * SPIN_EASE).clamp(SPIN_SLOW, SPIN_RATE)
    }
}

/// The tricks finished in one flight: whole turns of each kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tricks {
    pub flips: u8,
    pub backflips: u8,
    pub rolls: u8,
}

impl Tricks {
    pub fn add(&mut self, k: TrickKind) {
        let n = match k {
            TrickKind::Flip => &mut self.flips,
            TrickKind::Backflip => &mut self.backflips,
            TrickKind::Roll(_) => &mut self.rolls,
        };
        *n = n.saturating_add(1);
    }

    pub fn count(&self) -> u32 {
        self.flips as u32 + self.backflips as u32 + self.rolls as u32
    }

    /// The kick a clean landing is multiplied by for these.
    pub fn kick(&self) -> f32 {
        1.0 + TRICK_KICK * self.count().min(TRICK_MOST) as f32
    }

    /// What they are called: FLIP, DOUBLE BACKFLIP, FLIP + BARREL ROLL.
    pub fn name(&self) -> Option<String> {
        let say = |n: u8, what: &str| match n {
            0 => None,
            1 => Some(what.to_string()),
            2 => Some(format!("DOUBLE {what}")),
            3 => Some(format!("TRIPLE {what}")),
            n => Some(format!("{n}X {what}")),
        };
        let parts: Vec<String> = [say(self.flips, "FLIP"), say(self.backflips, "BACKFLIP"), say(self.rolls, "BARREL ROLL")].into_iter().flatten().collect();
        (!parts.is_empty()).then(|| parts.join(" + "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tricks_are_named_by_kind_and_count() {
        let mut t = Tricks::default();
        assert_eq!(t.name(), None);
        assert_eq!(t.kick(), 1.0);
        t.add(TrickKind::Roll(1.0));
        assert_eq!(t.name().as_deref(), Some("BARREL ROLL"));
        t.add(TrickKind::Roll(-1.0));
        assert_eq!(t.name().as_deref(), Some("DOUBLE BARREL ROLL"));
        t.add(TrickKind::Flip);
        assert_eq!(t.name().as_deref(), Some("FLIP + DOUBLE BARREL ROLL"));
        t.add(TrickKind::Backflip);
        assert_eq!(t.count(), 4);
        assert_eq!(t.kick(), 1.0 + TRICK_KICK * TRICK_MOST as f32, "pays for three at most");
    }

    #[test]
    fn the_keys_pick_the_trick() {
        let k = |pitch: f32, roll: f32| TrickKind::from_keys(&Controls { pitch, roll, ..Default::default() });
        assert_eq!(k(0.0, 0.0), TrickKind::Flip);
        assert_eq!(k(1.0, 0.0), TrickKind::Flip);
        assert_eq!(k(-1.0, 0.0), TrickKind::Backflip);
        assert_eq!(k(1.0, -1.0), TrickKind::Roll(-1.0));
    }
}
