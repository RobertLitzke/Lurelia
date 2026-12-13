//! The drivers' perks: each bot build that can drive a kart (the `driver`
//! list of library/bot_roles.json, avatar.rs `drivers`) brings one strength and pays for it with one weakness, so
//! the choice of driver is a choice of how to race, on top of the kart's
//! handling. Rivals have their driver's perk too, and drive to it.
//!
//! A perk is a set of shares of the usual (1 is no change), read where each
//! system already runs: the damage a hit does, mending, the ram dash, the
//! drift, the slipstream, how hard hazards knock a kart about, and how many
//! items it carries. The numbers live here rather than in the library, which
//! older builds read and would refuse a key they don't know.
//!
//! The perk goes with the driver's part, not its look: a build that replaces
//! another (the courier and the hardsuit are to be replaced) takes its perk.

use crate::vehicle::bot::Style;
use crate::vehicle::Spec;

/// Who drives: the five parts a kart driver can play.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Driver {
    /// Drifts: charges a drift boost fast and fires it hard, but is
    /// fragile.
    #[default]
    Racer,
    /// Tanks: shrugs off damage, is never spun out, and rams hard, but
    /// mends slowly.
    Armour,
    /// Juggles: carries two items, reaches further for a box, and a box
    /// taken with both slots empty fills both; but it has no ram dash at
    /// all.
    Screen,
    /// Tows: rides slipstreams from far back and slingshots out of them,
    /// but its dash is slow to come back.
    Courier,
    /// Holds steady: goo, wells, ripples, blocks and spins barely move it,
    /// and rough ground off the road slows it less; but its drift boost is
    /// slow and weak.
    Hardsuit,
}

/// What a driver changes, each a share of the usual.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Perk {
    pub driver: Driver,
    /// Hull points a hit takes off it.
    pub harm: f32,
    /// Hull it mends: the mending dash, wrenches, rails and the regen
    /// behind the leader.
    pub mend: f32,
    /// Hull its landed ram dash takes off a kart, and how hard the dash
    /// kicks (and so shoves). 0 kick: no ram dash at all.
    pub ram: f32,
    pub kick: f32,
    /// Seconds its dash (ram or mending) takes to come back.
    pub dash_cool: f32,
    /// Seconds a drift tier takes to charge, and the drift boost's kick.
    pub drift_charge: f32,
    pub drift_boost: f32,
    /// The slipstream: how far back and to the side it reaches, how soon it
    /// catches, how hard it pushes and the slingshot's length.
    pub tow_reach: f32,
    pub tow_catch: f32,
    pub tow_push: f32,
    pub sling: f32,
    /// The speed over its top a slipstream may carry it to, as a share of
    /// its top speed (the usual is `feel::DRAFT_TOP`).
    pub tow_top: f32,
    /// How hard hazards move it: speed lost to a hit, a spin or a block, a
    /// well's pull and a ripple's throw. And how long it spins: 0, never,
    /// a hit that would spin it staggers it instead (fight.rs `harmed`).
    pub knock: f32,
    pub spin: f32,
    /// The drag of ground rougher than a road: grass, sand, mud, water
    /// (`Spec::rough`).
    pub rough: f32,
    /// Items it carries at once, and how far it reaches for a pickup.
    pub slots: u32,
    pub pickup: f32,
}

impl Perk {
    /// No perk: every share 1.
    pub const PLAIN: Perk = Perk {
        driver: Driver::Racer,
        harm: 1.0,
        mend: 1.0,
        ram: 1.0,
        kick: 1.0,
        dash_cool: 1.0,
        drift_charge: 1.0,
        drift_boost: 1.0,
        tow_reach: 1.0,
        tow_catch: 1.0,
        tow_push: 1.0,
        sling: 1.0,
        tow_top: 1.06,
        knock: 1.0,
        spin: 1.0,
        rough: 1.0,
        slots: 1,
        pickup: 1.0,
    };

    pub fn of(driver: Driver) -> Perk {
        let p = Perk { driver, ..Perk::PLAIN };
        match driver {
            Driver::Racer => Perk { drift_charge: 0.65, drift_boost: 1.4, harm: 1.4, ..p },
            Driver::Armour => Perk { harm: 0.6, spin: 0.0, ram: 2.0, kick: 1.35, mend: 0.5, ..p },
            Driver::Screen => Perk { slots: 2, pickup: 1.8, ram: 0.0, kick: 0.0, ..p },
            Driver::Courier => Perk { tow_reach: 1.8, tow_catch: 0.4, tow_push: 1.8, sling: 2.5, tow_top: 1.11, dash_cool: 2.2, ..p },
            Driver::Hardsuit => Perk { knock: 0.25, spin: 0.5, rough: 0.4, drift_charge: 1.3, drift_boost: 0.85, ..p },
        }
    }

    /// The perk of the bot build called `build` (library/creatures); a
    /// build with no part of its own (`Driver::of_build`) drives as the
    /// racer.
    pub fn of_build(build: &str) -> Perk {
        Perk::of(Driver::of_build(build).unwrap_or_default())
    }

    /// Whether it has a ram dash at all.
    pub fn rams(&self) -> bool {
        self.kick > 0.0
    }

    /// A rival's driving `style` bent to its perk: the racer drifts more of
    /// the bends and the hardsuit fewer, by how much quicker or slower its
    /// drift charges, and the courier sits in every slipstream it can,
    /// from as far back as it reaches.
    pub fn style(&self, style: Style) -> Style {
        // Fewer for a slow drift, but not none: a hardsuit that never
        // drifted came last in every round.
        let fit = self.drift_charge.powf(if self.drift_charge < 1.0 { 1.5 } else { 0.5 });
        let drift = if style.drift > 0.0 { style.drift * fit } else { 0.0 };
        let (draft, tow) = if self.tow_reach > 1.0 { (true, style.tow.max(8.0) * self.tow_reach) } else { (style.draft, style.tow) };
        Style { drift, draft, tow, ..style }
    }

    /// `spec` with this driver's drift.
    pub fn fit(&self, mut spec: Spec) -> Spec {
        spec.drift_charge *= self.drift_charge;
        spec.drift_boost *= self.drift_boost;
        spec.rough = self.rough;
        spec
    }
}

impl Default for Perk {
    fn default() -> Perk {
        Perk::PLAIN
    }
}

impl Driver {
    /// The part the bot build called `build` plays, where it has one of its
    /// own. This is the one row a new build with the `driver` role
    /// (library/bot_roles.json) adds in Rust; without it the build is None
    /// here and drives as the racer.
    pub fn of_build(build: &str) -> Option<Driver> {
        Some(match build {
            "bot_racer" => Driver::Racer,
            "bot_armour" => Driver::Armour,
            "bot_screen" => Driver::Screen,
            "bot_courier" => Driver::Courier,
            "bot_hardsuit" => Driver::Hardsuit,
            _ => return None,
        })
    }

    /// The name the tallies and logs give it.
    pub fn name(self) -> &'static str {
        match self {
            Driver::Racer => "racer",
            Driver::Armour => "armour",
            Driver::Screen => "screen",
            Driver::Courier => "courier",
            Driver::Hardsuit => "hardsuit",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every driver has a strength and a weakness: some share better than
    /// the plain kart's and some worse.
    #[test]
    fn every_driver_gives_and_takes() {
        for d in [Driver::Racer, Driver::Armour, Driver::Screen, Driver::Courier, Driver::Hardsuit] {
            let p = Perk::of(d);
            assert_ne!(p, Perk { driver: d, ..Perk::PLAIN }, "{d:?} changes nothing");
            assert_eq!(Perk::of_build(&format!("bot_{}", d.name())).driver, d);
        }
        assert!(!Perk::of(Driver::Screen).rams());
        assert!(Perk::of(Driver::Armour).rams());
    }

    /// Which of the library's drivers (library/bot_roles.json) have no perk
    /// of their own and so drive as the racer: none today. A build added to
    /// the drivers without a row in `Driver::of_build` belongs in this list,
    /// so that sharing the racer's perk is a choice and not an oversight.
    #[test]
    fn the_drivers_with_no_perk_of_their_own() {
        let drivers = crate::brain::avatar::drivers();
        assert!(!drivers.is_empty(), "the library lists no drivers");
        let none: Vec<&str> = drivers.iter().map(|(b, _)| *b).filter(|b| Driver::of_build(b).is_none()).collect();
        assert_eq!(none, Vec::<&str>::new());
        // And one with none does drive as the racer.
        assert_eq!(Perk::of_build("bot_not_made_yet"), Perk::of(Driver::Racer));
    }
}
