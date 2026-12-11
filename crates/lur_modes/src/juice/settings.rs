//! What the player has turned on: juice as a whole for each way of playing,
//! and how much of each kind of effect, wherever it is played.

use serde::{Deserialize, Serialize};

/// A way of playing, as far as juice goes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Context {
    Arena,
    Race,
    Zombies,
    #[default]
    Explore,
}

impl Context {
    pub const ALL: [Context; 4] = [Context::Arena, Context::Race, Context::Zombies, Context::Explore];

    pub fn title(self) -> &'static str {
        match self {
            Context::Arena => "ARENA",
            Context::Race => "RACING",
            Context::Zombies => "ZOMBIES",
            Context::Explore => "EXPLORING",
        }
    }
}

/// A kind of effect.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Channel {
    /// Words on the screen, and the HUD's own parts moving.
    Announce,
    /// Marks on what was hit.
    Hits,
    /// Blur, streaks, edge colour, confetti.
    Screen,
    /// The field of view, the roll and the shake.
    Motion,
    Sound,
    Rumble,
}

impl Channel {
    pub const ALL: [Channel; 6] = [Channel::Announce, Channel::Hits, Channel::Screen, Channel::Motion, Channel::Sound, Channel::Rumble];

    pub fn title(self) -> &'static str {
        match self {
            Channel::Announce => "ANNOUNCEMENTS",
            Channel::Hits => "HIT FEEDBACK",
            Channel::Screen => "SCREEN EFFECTS",
            Channel::Motion => "CAMERA MOTION",
            Channel::Sound => "JUICE SOUNDS",
            Channel::Rumble => "RUMBLE",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Off,
    Low,
    #[default]
    Full,
}

impl Level {
    pub fn gain(self) -> f32 {
        match self {
            Level::Off => 0.0,
            Level::Low => 0.5,
            Level::Full => 1.0,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Level::Off => "Off",
            Level::Low => "Low",
            Level::Full => "Full",
        }
    }

    /// The level `dir` steps on, round from one end to the other.
    fn step(self, dir: i32) -> Level {
        const ALL: [Level; 3] = [Level::Off, Level::Low, Level::Full];
        ALL[(self as i32 + dir).rem_euclid(3) as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    arena: bool,
    race: bool,
    zombies: bool,
    explore: bool,
    announcements: Level,
    hits: Level,
    screen: Level,
    motion: Level,
    sounds: Level,
    rumble: Level,
    /// Off until asked for: numbers where rounds land, and the world slowed
    /// for a moment once a match is decided.
    pub damage_numbers: bool,
    pub slow_motion: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            arena: true,
            race: true,
            zombies: true,
            explore: true,
            announcements: Level::Full,
            hits: Level::Full,
            screen: Level::Full,
            motion: Level::Full,
            sounds: Level::Full,
            rumble: Level::Full,
            damage_numbers: false,
            slow_motion: false,
        }
    }
}

impl Settings {
    /// Off for every way of playing.
    pub fn off() -> Settings {
        Settings { arena: false, race: false, zombies: false, explore: false, ..Settings::default() }
    }

    /// With the two effects that are off until asked for.
    pub fn with_extras(self) -> Settings {
        Settings { damage_numbers: true, slow_motion: true, ..self }
    }

    pub fn on(&self, c: Context) -> bool {
        match c {
            Context::Arena => self.arena,
            Context::Race => self.race,
            Context::Zombies => self.zombies,
            Context::Explore => self.explore,
        }
    }

    pub fn toggle(&mut self, c: Context) {
        let s = match c {
            Context::Arena => &mut self.arena,
            Context::Race => &mut self.race,
            Context::Zombies => &mut self.zombies,
            Context::Explore => &mut self.explore,
        };
        *s = !*s;
    }

    pub fn level(&self, c: Channel) -> Level {
        match c {
            Channel::Announce => self.announcements,
            Channel::Hits => self.hits,
            Channel::Screen => self.screen,
            Channel::Motion => self.motion,
            Channel::Sound => self.sounds,
            Channel::Rumble => self.rumble,
        }
    }

    pub fn step(&mut self, c: Channel, dir: i32) {
        let s = match c {
            Channel::Announce => &mut self.announcements,
            Channel::Hits => &mut self.hits,
            Channel::Screen => &mut self.screen,
            Channel::Motion => &mut self.motion,
            Channel::Sound => &mut self.sounds,
            Channel::Rumble => &mut self.rumble,
        };
        *s = s.step(dir);
    }

    /// How much of each kind of effect is let through in `c`.
    pub fn mix(&self, c: Context) -> Mix {
        let g = |ch| if self.on(c) { self.level(ch).gain() } else { 0.0 };
        Mix {
            announce: g(Channel::Announce),
            hits: g(Channel::Hits),
            screen: g(Channel::Screen),
            motion: g(Channel::Motion),
            sound: g(Channel::Sound),
            rumble: g(Channel::Rumble),
            // A race's hull points always show: they are how a race says
            // what a hit did.
            numbers: self.on(c) && (self.damage_numbers || c == Context::Race),
            slow: self.on(c) && self.slow_motion,
        }
    }
}

/// Each kind of effect's share, 0 to 1. All 0 is juice off.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mix {
    pub announce: f32,
    pub hits: f32,
    pub screen: f32,
    pub motion: f32,
    pub sound: f32,
    pub rumble: f32,
    pub numbers: bool,
    pub slow: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_switch_per_game_and_levels_go_round() {
        let mut s = Settings::default();
        s.toggle(Context::Race);
        assert_eq!(s.mix(Context::Race), Mix::default());
        assert_eq!(s.mix(Context::Explore).motion, 1.0, "another game's switch was touched");
        s.step(Channel::Motion, -1);
        assert_eq!(s.mix(Context::Explore).motion, 0.5);
        s.step(Channel::Motion, -1);
        s.step(Channel::Motion, -1);
        assert_eq!(s.level(Channel::Motion), Level::Full);
        for c in Context::ALL {
            assert_eq!(Settings::off().mix(c), Mix::default());
        }
    }
}
