//! The named switches on how a bot plays: one list for the parts of its
//! movement the tournament turns off one at a time (`tools/tourney.rs`) and
//! for changes under test on the benches (docs/BOTS.md). Code asks
//! `style.on(Switch::Dodge)`, so a misspelt switch does not compile; names
//! are read only at the edges (a world's `without` and `with`, `CTF_AB`),
//! and an unknown one is reported there.
//!
//! A new experiment is one row here with `false`, read where it acts, and
//! played with it against without it (`CTF_AB=name`, a tournament entry).
//! Once it has a verdict, delete the row and either keep the code it
//! guarded or delete that too.

macro_rules! switches {
    ($($(#[$doc:meta])* $v:ident = $name:literal, $on:literal;)*) => {
        /// One part of how a bot plays that can be switched.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Switch {
            $($(#[$doc])* $v,)*
        }

        impl Switch {
            pub const ALL: &'static [Switch] = &[$(Switch::$v),*];

            pub fn name(self) -> &'static str {
                match self {
                    $(Switch::$v => $name,)*
                }
            }

            /// Whether it is on in the shipping bot.
            pub fn shipped(self) -> bool {
                match self {
                    $(Switch::$v => $on,)*
                }
            }
        }
    };
}

switches! {
    /// Slide along a wall rather than press into it (`steer::around`).
    WallSlide = "wall_slide", true;
    /// Shove out of whatever it is wedged in (`Duel::unjam`).
    Unjam = "unjam", true;
    /// Circle a foe rather than only closing and backing off.
    Circle = "circle", true;
    /// Cross the map for what is lying on the floor.
    Fetch = "fetch", true;
    /// Walk toward a gun it heard (`Duel::toward_noise`).
    Hearing = "hearing", true;
    /// Break the circle with a dodge while fighting (`Duel::may_dodge`).
    Dodge = "dodge", true;
    /// Step off the line of a shell it can see coming (`Duel::incoming`).
    Evade = "evade", true;
}

impl Switch {
    pub fn parse(name: &str) -> Option<Switch> {
        Switch::ALL.iter().copied().find(|s| s.name() == name)
    }

    fn bit(self) -> u32 {
        1 << self as u32
    }

    fn names() -> Vec<&'static str> {
        Switch::ALL.iter().map(|s| s.name()).collect()
    }
}

/// Which switches are on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Switches(u32);

impl Default for Switches {
    /// The shipping bot.
    fn default() -> Self {
        Switches(Switch::ALL.iter().filter(|s| s.shipped()).fold(0, |m, s| m | s.bit()))
    }
}

impl Switches {
    pub fn on(self, s: Switch) -> bool {
        self.0 & s.bit() != 0
    }

    pub fn set(&mut self, s: Switch, on: bool) {
        if on {
            self.0 |= s.bit();
        } else {
            self.0 &= !s.bit();
        }
    }

    /// Set each named switch to `on`. A name nobody knows is reported rather
    /// than ignored: a misspelt switch in a bench entry would silently
    /// measure the same bot twice.
    pub fn set_named<S: AsRef<str>>(&mut self, names: &[S], on: bool, mut warn: impl FnMut(String)) {
        for n in names {
            match Switch::parse(n.as_ref()) {
                Some(s) => self.set(s, on),
                None => warn(format!("no switch called {} (one of {:?})", n.as_ref(), Switch::names())),
            }
        }
    }

    /// The switches that differ from the shipping bot, each as `name` when
    /// turned on and `-name` when turned off.
    pub fn changes(self) -> Vec<String> {
        let ship = Switches::default();
        Switch::ALL
            .iter()
            .filter(|&&s| self.on(s) != ship.on(s))
            .map(|&s| if self.on(s) { s.name().to_string() } else { format!("-{}", s.name()) })
            .collect()
    }
}

/// A comma-separated list of switch names, each turned the other way from
/// how it ships: what one side of an A/B bench row plays with. `none` and
/// an empty list are the shipping bot. Unknown names are returned.
pub fn flipped(list: &str) -> (Switches, Vec<String>) {
    let mut s = Switches::default();
    let mut bad = Vec::new();
    for n in list.split(',').map(str::trim).filter(|n| !n.is_empty() && *n != "none") {
        match Switch::parse(n) {
            Some(w) => s.set(w, !w.shipped()),
            None => bad.push(n.to_string()),
        }
    }
    (s, bad)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_unique_and_fit_the_set() {
        assert!(Switch::ALL.len() <= 32);
        for (i, a) in Switch::ALL.iter().enumerate() {
            assert_eq!(Switch::parse(a.name()), Some(*a));
            assert!(Switch::ALL[i + 1..].iter().all(|b| b.name() != a.name()), "{} twice", a.name());
        }
    }

    #[test]
    fn a_flipped_list_turns_each_named_switch_against_how_it_ships() {
        let (s, bad) = flipped("dodge, nonsense,none");
        assert_eq!(bad, vec!["nonsense".to_string()]);
        assert!(!s.on(Switch::Dodge) && s.on(Switch::Circle));
        assert_eq!(s.changes(), vec!["-dodge".to_string()]);
        assert_eq!(flipped("none").0, Switches::default());
    }

    #[test]
    fn an_unknown_name_is_reported() {
        let mut said = Vec::new();
        let mut s = Switches::default();
        s.set_named(&["wall_slide", "wallslide"], false, |w| said.push(w));
        assert!(!s.on(Switch::WallSlide));
        assert_eq!(said.len(), 1, "{said:?}");
    }
}
