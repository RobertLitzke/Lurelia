//! A rival's mind: how it drives on top of the style fitted to its kart, and
//! how it uses what it carries. Every kart in a race has one (the player's
//! too, when a bot drives it in a headless run). The game's rivals all use
//! `Brain::default()`; `Brain::original()` is the plain brain the tournament
//! (`tools/kart_brains/`) bred the default from, kept to race against.
//!
//! A brain is data, so variants can be raced against each other without a
//! build: `KART_BRAINS=file.json` gives each kart its brain by name (see
//! `Lineup`).

use serde::Deserialize;

/// The default brain's `Brain::chase`: a leader this many seconds clear.
pub const CHASE_S: f32 = 3.0;

/// How a kart's driver and trigger finger behave.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Brain {
    // Driving: shares of the style fitted to the kart (`Style::for_kart`).
    /// Sideways grip trusted in a bend.
    pub corner: f32,
    /// Braking trusted.
    pub brake: f32,
    /// Look-ahead seconds.
    pub look: f32,
    /// How far ahead a kart in its lane makes it move over, and how far to
    /// the side it passes.
    pub pass_look: f32,
    pub pass_side: f32,
    /// Over to a boost pad coming up when nobody is to be passed.
    pub pads: bool,
    /// With nothing carried, over to the item boxes coming up (within this
    /// many metres; 0 never).
    pub boxes: f32,
    /// Drift through bends at least this tight (1/m; 0 never), letting go
    /// for the boost as the bend opens.
    pub drift: f32,
    /// `drift` is for the plain kart; each kart drifts the bends as tight
    /// for it (`Style::drift_fit`): the heavy kart more of them, the quick
    /// kart fewer.
    pub drift_fit: bool,
    /// Tuck in behind a kart close ahead on a straight to ride its
    /// slipstream, rather than pull out to pass at once.
    pub draft: bool,
    /// How far ahead a kart may be for it to tuck in behind, metres
    /// (`Style::tow`).
    pub tow: f32,
    /// How much of the racing line it drives, 0 the centreline and 1 all
    /// of it (`Track::with_line`).
    pub line: f32,
    /// Pass a kart braking into a bend on the inside of it
    /// (`Style::outbrake`).
    pub outbrake: bool,

    // Items.
    /// The gun and rocket fired back at a kart close behind, and a disc
    /// thrown back at one, when there is nobody to shoot ahead.
    pub rear_fire: bool,
    /// Goo and blocks thrown ahead onto the line of a kart close in front,
    /// when nobody is close behind.
    pub throw_ahead: bool,
    /// How far ahead the gun is fired at a kart in line, metres, and the
    /// cone it must be in, degrees.
    pub gun_range: f32,
    pub gun_cone: f32,
    /// The rocket's lock: cone, degrees, and range, metres.
    pub rocket_cone: f32,
    pub rocket_range: f32,
    /// Seconds a shield is held before it goes up anyway.
    pub shield_hold: f32,
    /// The shield put up at once when a kart close behind carries a weapon
    /// it could fire forward.
    pub shield_react: bool,
    /// Overdrive kept for a straight, as the boost is.
    pub over_straight: bool,
    /// With a rocket locked on it, the shield or overdrive used at once
    /// (both turn the hit), or a block dropped behind into its path. A kart
    /// can't steer out of a rocket's way: it turns faster than a kart can
    /// move aside.
    pub rocket_dodge: bool,
    /// Seconds an item is carried before it is used anyway, whoever is
    /// near (0 never): a rocket fired up the road, goo or a block dropped,
    /// so a pickup is not carried over the line unused.
    pub use_by: f32,
    /// Seconds the leader must be ahead of this kart before it gives up
    /// fighting the karts round it to chase (0 never). Chasing, it fires and
    /// throws only forward, drops goo, blocks and wells only with nobody
    /// close behind, rams nobody sideways, and looks further ahead for a
    /// slipstream and a kart to pass (`Driver::chase`). Without it the pack
    /// spends the race shooting each other while the leader drives clean
    /// road and gets away.
    pub chase: f32,
    /// A share on its kart's top speed, power and drive force, on top of
    /// its tier's: how the difficulties differ beyond driving and items,
    /// since trusting more grip than the kart has only runs it wide.
    pub pace: f32,
    /// The ram dash, used when it carries nothing: how many times the
    /// dash's own recharge it waits between dashes, whether it dashes out
    /// of a locked rocket's way, whether it lunges forward for speed on a
    /// straight with nobody near, and how near the road's edge, metres, a
    /// kart must be for it to ram it that way (0: any kart alongside).
    /// In the rounds of 2026-12-07 (notes/done/KART_TUNING.md) a lunge
    /// gained about 12 m and won a third of a place a race, a dodge cost
    /// 16 to 26 m (the rocket hits anyway), and which karts it rammed (any,
    /// or within 4 or 7 m of the edge) made no difference beyond noise.
    pub dash_rest: f32,
    pub dash_dodge: bool,
    pub dash_lunge: bool,
    pub dash_edge: f32,
}

impl Default for Brain {
    /// What six rounds of three brains bred from the original:
    /// it fires back and throws ahead, shields against an
    /// armed kart behind, drifts the bends as tight for its kart as 1/62 m
    /// is for the plain kart, rides slipstreams, and trusts 12% more grip
    /// and 6% more braking than the style fitted to its kart. Then a round
    /// on 2026-12-02 put it on the racing line and had it pass a kart
    /// braking into a bend on the inside: that beat the same brain on the
    /// centreline by 152 points to 87 (Peregrine and Ribstrand, about six
    /// seconds a three-lap race). A round of item use after it found
    /// nothing better: with `rocket_dodge` alone, or with it and `boxes` 40,
    /// `over_straight` and `shield_hold` 2, the brain scored as this one
    /// did (Peregrine 119 and 82 to its 107 over eleven races, Ribstrand
    /// 82 and 84 to its 86 over nine), so its items are as they were.
    /// In the tuning rounds of 2026-12-06 (notes/done/KART_TUNING.md),
    /// keeping overdrive for a straight beat it by half a place a race on
    /// six courses, so it does that now, and it uses anything it has carried
    /// for 20 s (10 s threw items away and lost places).
    fn default() -> Brain {
        Brain {
            corner: 1.12,
            brake: 1.06,
            drift: 0.016,
            drift_fit: true,
            draft: true,
            line: 1.0,
            outbrake: true,
            rear_fire: true,
            throw_ahead: true,
            shield_react: true,
            over_straight: true,
            use_by: 20.0,
            chase: CHASE_S,
            dash_dodge: false,
            dash_lunge: true,
            ..Brain::original()
        }
    }
}

impl Brain {
    /// The plain brain: the driver as `Style::for_kart` fits it, the weapons
    /// always fired forward and dropped behind.
    pub const fn original() -> Brain {
        Brain {
            corner: 1.0,
            brake: 1.0,
            look: 1.0,
            pass_look: 1.0,
            pass_side: 1.0,
            pads: true,
            boxes: 0.0,
            drift: 0.0,
            drift_fit: false,
            draft: false,
            tow: crate::vehicle::bot::TOW_BACK,
            line: 0.0,
            outbrake: false,
            rear_fire: false,
            throw_ahead: false,
            gun_range: 70.0,
            gun_cone: 6.0,
            rocket_cone: 25.0,
            rocket_range: 80.0,
            shield_hold: 4.0,
            shield_react: false,
            over_straight: false,
            rocket_dodge: false,
            use_by: 0.0,
            chase: 0.0,
            pace: 1.0,
            dash_rest: 1.0,
            dash_dodge: true,
            dash_lunge: false,
            dash_edge: 0.0,
        }
    }

    /// The rivals at each of the launch screen's difficulties
    /// (`launch::RACE_LEVELS`), by name: "easy", "medium" or "hard". Medium
    /// is the default brain; None for a name that is none of them.
    pub fn level(name: &str) -> Option<Brain> {
        match name.to_ascii_lowercase().as_str() {
            "easy" => Some(Brain::easy()),
            "medium" | "default" => Some(Brain::default()),
            "hard" => Some(Brain::hard()),
            "original" => Some(Brain::original()),
            _ => None,
        }
    }

    /// Easy: the default brain trusting 10% less grip and braking, in a
    /// kart a little slower, which fires its items forward and drops them
    /// behind and no more, and ram dashes into a kart alongside now and
    /// then.
    pub fn easy() -> Brain {
        let d = Brain::default();
        Brain {
            corner: d.corner * 0.9,
            brake: d.brake * 0.9,
            pace: 0.985,
            rear_fire: false,
            throw_ahead: false,
            shield_react: false,
            dash_rest: 20.0,
            dash_lunge: false,
            ..d
        }
    }

    /// Hard: the default brain in a kart a little quicker, which turns a
    /// rocket locked on it and rams only a kart near the road's edge. Trusting more grip, looking further, drifting
    /// more bends and going for the boxes all raced no better than the
    /// default in the tuning rounds; the kart's pace did.
    pub fn hard() -> Brain {
        Brain {
            rocket_dodge: true,
            pace: 1.02,
            dash_edge: 7.0,
            ..Brain::default()
        }
    }

    /// The driving style for a kart: `base` with this brain's shares.
    pub fn style(&self, base: crate::vehicle::bot::Style) -> crate::vehicle::bot::Style {
        crate::vehicle::bot::Style {
            corner_g: base.corner_g * self.corner,
            brake_g: base.brake_g * self.brake,
            look_secs: base.look_secs * self.look,
            pass_look: base.pass_look * self.pass_look,
            pass_side: base.pass_side * self.pass_side,
            pads: self.pads,
            drift: self.drift,
            draft: self.draft,
            tow: self.tow,
            line: self.line,
            outbrake: self.outbrake,
            ..base
        }
    }
}

/// How fast a kart is against the field (1/3 of the rivals each way): a
/// share on its top speed, power and drive force.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    Good,
    Normal,
    Bad,
}

impl Tier {
    pub fn share(self) -> f32 {
        match self {
            Tier::Good => 1.02,
            Tier::Normal => 1.0,
            Tier::Bad => 0.97,
        }
    }

    pub fn letter(self) -> char {
        match self {
            Tier::Good => 'G',
            Tier::Normal => 'N',
            Tier::Bad => 'B',
        }
    }

    fn from_letter(c: char) -> Option<Tier> {
        match c.to_ascii_uppercase() {
            'G' => Some(Tier::Good),
            'N' => Some(Tier::Normal),
            'B' => Some(Tier::Bad),
            _ => None,
        }
    }

    /// `n` rivals' tiers: a third good, a third bad, the rest normal, in an
    /// order shuffled by `seed`.
    pub fn deal(n: usize, seed: u64) -> Vec<Tier> {
        let third = (n as f32 / 3.0).round() as usize;
        let mut out: Vec<Tier> = (0..n)
            .map(|i| {
                if i < third {
                    Tier::Good
                } else if i < 2 * third {
                    Tier::Bad
                } else {
                    Tier::Normal
                }
            })
            .collect();
        let mut s = seed | 1;
        for i in (1..n).rev() {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            out.swap(i, (s % (i as u64 + 1)) as usize);
        }
        out
    }
}

/// A headless run's field, from `KART_BRAINS` (a JSON file): the brains by
/// name, which one each kart (0 the player's, driven by a bot) gets, and
/// optionally each kart's tier (`"GGNNBB"`).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LineupFile {
    brains: std::collections::BTreeMap<String, Brain>,
    karts: Vec<String>,
    #[serde(default)]
    tiers: Option<String>,
}

#[derive(Clone)]
pub struct Lineup {
    pub names: Vec<String>,
    pub brains: Vec<Brain>,
    pub tiers: Option<Vec<Tier>>,
}

impl Lineup {
    /// The field `KART_BRAINS` names, if it does. A brain called `original`,
    /// `default`, `easy`, `medium` or `hard` that the file doesn't define is
    /// the built-in one (`Brain::level`).
    pub fn from_env() -> Option<Lineup> {
        let path = std::env::var("KART_BRAINS").ok()?;
        let text = std::fs::read_to_string(&path).map_err(|e| eprintln!("KART_BRAINS {path}: {e}")).ok()?;
        let f: LineupFile = serde_json::from_str(&text).map_err(|e| eprintln!("KART_BRAINS {path}: {e}")).ok()?;
        let brains = f
            .karts
            .iter()
            .map(|n| match f.brains.get(n).copied().or_else(|| Brain::level(n)) {
                Some(b) => b,
                None => {
                    eprintln!("KART_BRAINS: no brain called {n}; it drives as the default");
                    Brain::default()
                }
            })
            .collect();
        let tiers = f.tiers.map(|t| t.chars().filter_map(Tier::from_letter).collect());
        Some(Lineup { names: f.karts, brains, tiers })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_third_each_way() {
        for seed in 0..20 {
            let t = Tier::deal(6, seed);
            assert_eq!(t.iter().filter(|t| **t == Tier::Good).count(), 2);
            assert_eq!(t.iter().filter(|t| **t == Tier::Bad).count(), 2);
        }
        let t = Tier::deal(3, 7);
        assert_eq!(t.iter().filter(|t| **t == Tier::Normal).count(), 1);
    }
}
