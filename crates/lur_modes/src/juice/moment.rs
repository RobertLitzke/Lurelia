//! What the games report to the juice layer. A moment is a fact, with
//! nothing in it about how it is shown: the directors decide that.

pub use crate::feel::Feel;
use glam::Vec3;

/// A rival a moment is about: its name and its colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rival {
    pub name: &'static str,
    pub ink: [f32; 3],
}

/// How the player got away from a race's grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    Clean,
    Rocket,
    Bogged,
}

/// Something that happened once. Each kind of game has its own list, so its
/// director must say what to do with every one of them.
#[derive(Clone, Debug, PartialEq)]
pub enum Moment {
    /// The game started over: every effect of the last go is dropped.
    Reset,
    Race(RaceMoment),
    /// What any game with guns in it has: hits, kills, hurts and blasts.
    Fight(FightMoment),
    Arena(ArenaMoment),
    Zombie(ZombieMoment),
}

impl From<RaceMoment> for Moment {
    fn from(m: RaceMoment) -> Moment {
        Moment::Race(m)
    }
}

impl From<FightMoment> for Moment {
    fn from(m: FightMoment) -> Moment {
        Moment::Fight(m)
    }
}

impl From<ArenaMoment> for Moment {
    fn from(m: ArenaMoment) -> Moment {
        Moment::Arena(m)
    }
}

impl From<ZombieMoment> for Moment {
    fn from(m: ZombieMoment) -> Moment {
        Moment::Zombie(m)
    }
}

/// A kill of the player's, and what was notable about it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kill {
    pub name: String,
    pub head: bool,
    /// Kills close together, this one included, and kills since the player
    /// last died.
    pub streak: u32,
    pub run: u32,
    /// A blast caught them well off the ground.
    pub midair: bool,
    /// They were the last to kill the player.
    pub revenge: bool,
    /// They and the player were first and second on the board.
    pub rival: bool,
    /// They had a long run going.
    pub ended_run: bool,
    /// The player was nearly dead.
    pub close_call: bool,
    /// The first kill of the match, by anybody.
    pub first_blood: bool,
    /// How many the same blast has killed this step, this one included: 2
    /// or more is several with one round.
    pub at_once: u32,
    /// The floor finished them (slag, the void) after the player's blow.
    pub pushed: bool,
    /// From this far away, metres.
    pub range: f32,
    /// The player had been off the ground a while.
    pub aloft: bool,
    /// They were carrying a flag.
    pub carrier: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum FightMoment {
    /// The player hurt fighter `who` at `at`. `armour`: some of it was worn.
    Hit { who: usize, at: Vec3, damage: f32, head: bool, armour: bool },
    Kill(Kill),
    /// The player was hurt by this share of their health, by something at
    /// `from` where it has a place (the ground and their own blast have none).
    Hurt { share: f32, from: Option<Vec3> },
    Died,
    /// A burst near the player: where, and how near, 0 to 1.
    Blast { at: Vec3, near: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Won,
    Lost,
    Draw,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ArenaMoment {
    /// The player, or their side, took the lead (true) or lost it.
    Lead(bool),
    /// One more wins it, for this name.
    MatchPoint(String),
    MinuteLeft,
    /// News of a flag, in its side's colour, and whether it was a capture.
    Flag { text: String, ink: [f32; 3], captured: bool },
    /// The match is over, and whether a kill or a capture ended it rather
    /// than the clock.
    Over { how: Outcome, struck: bool },
    /// The opening shot began: the map's name, and what the match is.
    Intro { title: String, rules: String },
    /// The opening shot is over and the match is on.
    Fight,
    /// A bot has killed this many without dying.
    Run { name: String, run: u32 },
}

#[derive(Clone, Debug, PartialEq)]
pub enum ZombieMoment {
    /// A horde set off from `from`: one the party's noise brought
    /// (`heard`), or one that was coming anyway.
    Horde { from: Vec3, heard: bool },
    HordeBeaten,
    /// This many down to one of the player's blasts.
    AtOnce(u32),
    /// The player killed the only zombie holding this party member.
    Saved(String),
    PartyDown { name: String, at: Vec3 },
    Leg { leg: usize, of: usize, to: String, condition: &'static str },
    Refuge,
    /// The holdout began, or has this many seconds left.
    Finale(u32),
    HoldOut(u32),
    WayOut,
    /// The round is over: whether the player made it.
    Over(bool),
}

#[derive(Clone, Debug, PartialEq)]
pub enum RaceMoment {
    /// The race's countdown reached this number.
    Count(u32),
    Started(Start),
    /// The player's drift charged up to this tier, and one of this tier was
    /// let go for its boost.
    DriftTier(u32),
    DriftBoost(u32),
    /// The slipstream began to pull.
    Slipstream,
    /// The player's place changed and stayed changed. `rival` is who they
    /// passed, or who passed them.
    Place { from: usize, to: usize, rival: Rival },
    /// The player spun a rival out at `at`, or was spun out by one there.
    Hit { rival: Rival, at: Vec3 },
    HitBy { rival: Rival, at: Vec3 },
    /// The player and a rival met hard at `at`, `power` 0 to 1; `mine` if
    /// the player ran into them and not the other way about.
    Slam { rival: Rival, at: Vec3, power: f32, mine: bool },
    /// The player sent an animal flying from `at`.
    Bowled { at: Vec3 },
    RocketLock(Rival),
    ShieldUp,
    /// The player's shield, at `at`, turned a hit.
    ShieldTurned { at: Vec3 },
    Repaired,
    /// The player patched their kart up with the mending dash.
    Mended,
    /// The player's hit took `points` of hull off kart `who` (a rival), at
    /// `at` while it was going `vel`: its number rides along with it.
    Damaged { who: usize, rival: Rival, at: Vec3, vel: Vec3, points: f32 },
    /// The player's hit took a rival into the last quarter of its hull.
    Crippled { rival: Rival, at: Vec3 },
    /// The player's own hull fell into its last quarter.
    HullLow,
    /// The player wrecked a rival, and was wrecked, by a rival or by none
    /// (a block of their own, say).
    Wrecked { rival: Rival, at: Vec3 },
    WreckedBy { rival: Option<Rival>, at: Vec3 },
    /// The player ran into a block.
    Block,
    /// A sector quicker than the player's best.
    BestSector,
    /// A lap done in `time`, with lap `next` of `of` begun.
    Lap { next: u32, of: u32, time: String, best: bool },
    Finish { place: usize, ordinal: String, time: String },
    /// The player crossed the line `margin` seconds from `rival`, ahead of
    /// them or behind, and finished `ordinal`.
    PhotoFinish { ordinal: String, rival: Rival, margin: f32, ahead: bool },
    /// The finish beat a record: which.
    Record(&'static str),
    BackOnTrack,
}

/// Moments kept waiting. A game nobody draws (a bench, a tournament) never
/// has its list taken, and keeps only the latest.
const KEPT: usize = 64;

/// The moments an activity has waiting for `Activity::moments`.
#[derive(Default)]
pub struct Moments(Vec<Moment>);

impl Moments {
    /// A new game's: the first thing in it says so.
    pub fn fresh() -> Moments {
        Moments(vec![Moment::Reset])
    }

    pub fn push(&mut self, m: impl Into<Moment>) {
        let m = m.into();
        if self.0.len() >= KEPT {
            // A reset is never the one dropped: without it the last go's
            // effects would stay up over the new one.
            let i = usize::from(self.0[0] == Moment::Reset);
            self.0.remove(i);
        }
        self.0.push(m);
    }

    pub fn take(&mut self) -> Vec<Moment> {
        std::mem::take(&mut self.0)
    }
}

