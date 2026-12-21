//! Mutators: small changes to a match, any number of them at once, laid over
//! whatever rules the game plays by (rules.rs).
//!
//! A mutator is a file in `library/mutators/` (the game layer reads them,
//! src/mutators.rs). Most of what one can change is the same keys a game
//! file sets, which the game layer lays over the map's `shooter` block
//! before the match is built; those need nothing here. What a key cannot
//! say is a hook: a small piece of Rust, named in the file with its params,
//! that the match calls at the same points it calls its rules.
//!
//! `over` wraps the game's rules in `Mutated`, which answers every hook of
//! `Rules` by asking the game first and then each mutator's hooks in turn.
//! A new hook is a type with `Hook`, and one line in `build`.

use super::hud::Seen;
use super::juggernaut;
use super::ladder;
use super::relic;
use super::round::Round;
use super::rules::Rules;
use super::Arena;
use crate::brain::Score;
use crate::combat::Hit;
use crate::models::{Instance, Model};
use crate::modes::{Actions, Mark};
use crate::player::Player;
#[cfg(test)]
use crate::world::fields::PickupDef;
use crate::world::fields::{ShooterDef, World};
use crate::world::material::Mat;
use crate::world::store::Store;
use lur_ui::hud::Hud;
use serde::de::DeserializeOwned;

/// One mutator's behaviour. Every method has a default that does nothing,
/// so a hook writes only what it changes; they are called after the game's
/// own rules, in the order the mutators were chosen.
pub trait Hook: std::any::Any + Send {
    fn as_any(&self) -> &dyn std::any::Any;
    /// The hook's name, as files name it.
    fn name(&self) -> &'static str;

    /// Change the map's guns and pads before anybody is armed from them.
    fn shape(&self, _def: &mut ShooterDef) {}
    /// Change what wins the match and how long it lasts.
    fn round(&self, _def: &ShooterDef, _r: &mut Round) {}
    /// Put down what the hook keeps on the map, and find its floor (as
    /// `Rules::place`, `unplaced` and `settle`).
    fn place(&mut self, _a: &Arena, _store: &Store, _base: f32) {}
    fn unplaced(&self) -> usize {
        0
    }
    fn settle(&mut self, _a: &Arena, _store: &Store, _base: f32) {}
    fn reset(&mut self) {}
    /// After the game has handed out its orders: the hook may hand out more.
    fn plan(&mut self, _a: &mut Arena, _player: &Player, _dt: f32) {}
    /// A factor on fighter `who`'s pace.
    fn pace(&self, _who: usize) -> f32 {
        1.0
    }
    fn judge(&self, _a: &Arena, _h: &mut Hit, _friend: bool) {}
    fn landed(&mut self, _a: &mut Arena, _h: &Hit, _friend: bool) {}
    fn killed(&mut self, _a: &mut Arena, _who: usize, _by: usize, _credited: bool) {}
    fn after_deaths(&mut self, _a: &mut Arena, _store: &Store, _player: &Player, _dt: f32) {}
    /// What each side has, where the hook decides the match.
    fn totals(&self, _a: &Arena) -> Option<[u32; 2]> {
        None
    }
    /// What one fighter has, where the hook decides the match.
    fn points(&self, _s: &Score) -> Option<u32> {
        None
    }
    fn carrier(&self, _who: usize) -> bool {
        false
    }
    fn instances(&self, _a: &Arena, _player: &Player, _alpha: f32, _shells: usize, _models: &[Model], _out: &mut Vec<(usize, Instance)>) {}
    fn overlay(&self, _a: &Arena, _player: &Player, _out: &mut lur_scene::overlay::Overlay) {}
    fn marks(&self, _a: &Arena, _player: &Player, _out: &mut Vec<Mark>) {}
    fn hud_under(&self, _v: &Seen, _hud: &mut Hud, _w: f32, _h: f32, _s: f32) {}
    fn hud_standing(&self, _v: &Seen, _hud: &mut Hud, _w: f32, _h: f32, _s: f32) {}
}

/// Every hook there is, by the name a file gives it.
pub const NAMES: [&str; 6] = [Vampire::NAME, HeadshotsOnly::NAME, OneGun::NAME, relic::NAME, juggernaut::NAME, ladder::NAME];

/// The hook `name` with its `params` from the mutator's file.
pub fn build(name: &str, params: &serde_json::Value) -> Result<Box<dyn Hook>, String> {
    Ok(match name {
        Vampire::NAME => Box::new(params_of::<Vampire>(name, params)?),
        HeadshotsOnly::NAME => Box::new(params_of::<HeadshotsOnly>(name, params)?),
        OneGun::NAME => Box::new(params_of::<OneGun>(name, params)?),
        relic::NAME => Box::new(relic::Relic::new(params_of::<relic::Params>(name, params)?)),
        juggernaut::NAME => Box::new(juggernaut::Juggernaut::new(params_of::<juggernaut::Params>(name, params)?)),
        ladder::NAME => Box::new(ladder::Ladder::new(params_of::<ladder::Params>(name, params)?)),
        _ => return Err(format!("no mutator hook called {name} (one of {})", NAMES.join(", "))),
    })
}

/// A hook's params: its own fields, each with a default, so `{}` or no
/// params at all is the hook as shipped.
fn params_of<T: DeserializeOwned + Default>(name: &str, v: &serde_json::Value) -> Result<T, String> {
    if v.is_null() {
        return Ok(T::default());
    }
    serde_json::from_value(v.clone()).map_err(|e| format!("mutator hook {name}: {e}"))
}

/// The game's rules with the match's mutators laid over them; the rules as
/// they are when there are none, or none with a hook.
pub fn over(game: Box<dyn Rules>, def: &ShooterDef) -> Box<dyn Rules> {
    let mut hooks = Vec::new();
    for m in &def.mutators {
        for (name, params) in &m.hooks {
            match build(name, params) {
                Ok(h) => hooks.push(h),
                Err(e) => eprintln!("mutator {}: {e}", m.name),
            }
        }
    }
    let titles: Vec<&str> = def.mutators.iter().map(|m| m.title.as_str()).collect();
    if hooks.is_empty() && titles.is_empty() {
        return game;
    }
    Box::new(Mutated {
        game,
        hooks,
        titles: titles.join(", ").to_uppercase(),
    })
}

/// A game's rules and the mutators' hooks, answering as one.
pub struct Mutated {
    game: Box<dyn Rules>,
    hooks: Vec<Box<dyn Hook>>,
    /// The mutators by title, for the final board's heading.
    titles: String,
}

impl Rules for Mutated {
    /// The game's own rules: `Shooter::ctf` and the zombie round ask for
    /// those by type, and must find them through the mutators.
    fn as_any(&self) -> &dyn std::any::Any {
        self.game.as_any()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self.game.as_any_mut()
    }
    fn shape(&self, def: &mut ShooterDef) {
        self.game.shape(def);
        self.hooks.iter().for_each(|h| h.shape(def));
    }
    fn round(&self, def: &ShooterDef) -> Round {
        let mut r = self.game.round(def);
        self.hooks.iter().for_each(|h| h.round(def, &mut r));
        r.mutators = self.titles.clone();
        r
    }
    fn sides(&self, def: &ShooterDef) -> Option<(u8, Vec<u8>)> {
        self.game.sides(def)
    }
    fn opens_with_shot(&self) -> bool {
        self.game.opens_with_shot()
    }
    fn fields_bots(&self) -> bool {
        self.game.fields_bots()
    }
    fn place(&mut self, a: &Arena, store: &Store, base: f32) {
        self.game.place(a, store, base);
        self.hooks.iter_mut().for_each(|h| h.place(a, store, base));
    }
    fn unplaced(&self) -> usize {
        self.game.unplaced() + self.hooks.iter().map(|h| h.unplaced()).sum::<usize>()
    }
    fn settle(&mut self, a: &Arena, store: &Store, base: f32) {
        self.game.settle(a, store, base);
        self.hooks.iter_mut().for_each(|h| h.settle(a, store, base));
    }
    fn reset(&mut self) {
        self.game.reset();
        self.hooks.iter_mut().for_each(|h| h.reset());
    }
    fn keys(&mut self, a: &mut Arena, player: &Player, actions: &mut Actions) {
        self.game.keys(a, player, actions);
    }
    fn bindings(&self) -> Vec<crate::modes::Binding> {
        self.game.bindings()
    }
    fn party(&self) -> Option<usize> {
        self.game.party()
    }
    fn plan(&mut self, a: &mut Arena, player: &mut Player, store: &Store, land: Option<&World>, dt: f32) {
        self.game.plan(a, player, store, land, dt);
        self.hooks.iter_mut().for_each(|h| h.plan(a, player, dt));
    }
    fn pace(&self, def: &ShooterDef, who: usize) -> f32 {
        self.hooks.iter().fold(self.game.pace(def, who), |p, h| p * h.pace(who))
    }
    fn after_bodies(&mut self, a: &mut Arena, player: &mut Player, store: &Store, dt: f32) {
        self.game.after_bodies(a, player, store, dt);
    }
    fn keep(&self, cut: &mut Vec<([i32; 3], Mat)>) {
        self.game.keep(cut);
    }
    fn judge(&self, a: &Arena, h: &mut Hit, friend: bool) {
        self.game.judge(a, h, friend);
        self.hooks.iter().for_each(|k| k.judge(a, h, friend));
    }
    fn landed(&mut self, a: &mut Arena, h: &Hit, friend: bool) {
        self.game.landed(a, h, friend);
        self.hooks.iter_mut().for_each(|k| k.landed(a, h, friend));
    }
    fn after_hits(&self, a: &mut Arena) {
        self.game.after_hits(a);
    }
    fn corpse_s(&self, def: &ShooterDef) -> f32 {
        self.game.corpse_s(def)
    }
    fn killed_by_me(&self, a: &mut Arena, who: usize) {
        self.game.killed_by_me(a, who);
    }
    fn fell(&mut self, a: &Arena, who: usize) {
        self.game.fell(a, who);
    }
    fn killed(&mut self, a: &mut Arena, who: usize, by: usize, credited: bool) {
        self.game.killed(a, who, by, credited);
        self.hooks.iter_mut().for_each(|h| h.killed(a, who, by, credited));
    }
    fn contender(&self, who: usize) -> bool {
        self.game.contender(who)
    }
    fn after_deaths(&mut self, a: &mut Arena, store: &Store, player: &Player, dt: f32) {
        self.game.after_deaths(a, store, player, dt);
        self.hooks.iter_mut().for_each(|h| h.after_deaths(a, store, player, dt));
    }
    fn totals(&self, a: &Arena) -> [u32; 2] {
        self.hooks.iter().find_map(|h| h.totals(a)).unwrap_or_else(|| self.game.totals(a))
    }
    fn points(&self, s: &Score) -> Option<u32> {
        self.hooks.iter().find_map(|h| h.points(s)).or_else(|| self.game.points(s))
    }
    fn hook(&self, name: &str) -> Option<&dyn Hook> {
        self.hooks.iter().find(|h| h.name() == name).map(|h| &**h)
    }
    fn commentary(&self) -> bool {
        self.game.commentary()
    }
    fn records(&self) -> bool {
        self.game.records()
    }
    fn kill_camera(&self) -> bool {
        self.game.kill_camera()
    }
    fn carrier(&self, who: usize) -> bool {
        self.game.carrier(who) || self.hooks.iter().any(|h| h.carrier(who))
    }
    fn feel(&self, a: &Arena, feel: &mut crate::juice::Feel) {
        self.game.feel(a, feel);
    }
    fn juice_context(&self) -> crate::juice::Context {
        self.game.juice_context()
    }
    fn bleeds(&self, who: usize) -> bool {
        self.game.bleeds(who)
    }
    fn embodied(&self, i: usize, alive: bool) -> bool {
        self.game.embodied(i, alive)
    }
    fn row(&self, a: &Arena, i: usize) -> Option<String> {
        self.game.row(a, i)
    }
    fn instances(&self, a: &Arena, player: &Player, alpha: f32, shells: usize, models: &[Model], out: &mut Vec<(usize, Instance)>) {
        self.game.instances(a, player, alpha, shells, models, out);
        self.hooks.iter().for_each(|h| h.instances(a, player, alpha, shells, models, out));
    }
    fn overlay(&self, a: &Arena, player: &Player, out: &mut lur_scene::overlay::Overlay) {
        self.game.overlay(a, player, out);
        self.hooks.iter().for_each(|h| h.overlay(a, player, out));
    }
    fn marks(&self, a: &Arena, player: &Player) -> Vec<Mark> {
        let mut out = self.game.marks(a, player);
        self.hooks.iter().for_each(|h| h.marks(a, player, &mut out));
        out
    }
    fn hud_under(&self, v: &Seen, hud: &mut Hud, w: f32, h: f32, s: f32) {
        self.game.hud_under(v, hud, w, h, s);
        self.hooks.iter().for_each(|k| k.hud_under(v, hud, w, h, s));
    }
    fn hud_standing(&self, v: &Seen, hud: &mut Hud, w: f32, h: f32, s: f32) {
        self.game.hud_standing(v, hud, w, h, s);
        self.hooks.iter().for_each(|k| k.hud_standing(v, hud, w, h, s));
    }
    fn hud_round(&self, v: &Seen, hud: &mut Hud, pops: &crate::juice::Pops, w: f32, h: f32, s: f32) -> bool {
        self.game.hud_round(v, hud, pops, w, h, s)
    }
}

/// Fighter `who`, for a hook that changes one.
pub(super) fn fighter_mut(a: &mut Arena, who: usize) -> Option<&mut crate::brain::Fighter> {
    if who == 0 {
        Some(&mut a.me)
    } else {
        a.bots.get_mut(who - 1).map(|b| &mut b.fighter)
    }
}

/// VAMPIRE: what you deal to somebody else comes back to you as health, a
/// `share` of it, up to the most health a fighter can have.
#[derive(serde::Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct Vampire {
    pub share: f32,
}

impl Default for Vampire {
    fn default() -> Vampire {
        Vampire { share: 0.3 }
    }
}

impl Vampire {
    pub const NAME: &'static str = "vampire";
}

impl Hook for Vampire {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn name(&self) -> &'static str {
        Self::NAME
    }
    fn landed(&mut self, a: &mut Arena, h: &Hit, friend: bool) {
        if friend || h.by == h.who || h.damage <= 0.0 || (a.bench && (h.by == 0 || h.who == 0)) {
            return;
        }
        // No more than the victim had to give.
        let had = if h.who == 0 { Some(&a.me) } else { a.bots.get(h.who - 1).map(|b| &b.fighter) };
        let Some(had) = had.filter(|f| f.alive()).map(|f| f.health + f.armour) else { return };
        let gain = h.damage.min(had) * self.share.max(0.0);
        if let Some(f) = fighter_mut(a, h.by).filter(|f| f.alive()) {
            f.health = (f.health + gain).min(f.max_health.max(f.health));
        }
    }
}

/// HEADSHOTS ONLY: a blow that is not to the head lands at `body` of its
/// damage (none at 0). A fighter's own blast still hurts them in full, so a
/// rocket jump costs what it always did.
#[derive(serde::Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct HeadshotsOnly {
    pub body: f32,
}

impl Default for HeadshotsOnly {
    fn default() -> HeadshotsOnly {
        HeadshotsOnly { body: 0.25 }
    }
}

impl HeadshotsOnly {
    pub const NAME: &'static str = "headshots_only";
}

impl Hook for HeadshotsOnly {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn name(&self) -> &'static str {
        Self::NAME
    }
    fn judge(&self, _a: &Arena, h: &mut Hit, _friend: bool) {
        if !h.head && h.by != h.who {
            h.damage *= self.body.clamp(0.0, 1.0);
        }
    }
}

/// ONE GUN: everybody carries `gun` and nothing else. Every weapon and ammo
/// pad on the map hands out rounds for it instead, standing on the colour
/// of the gun the map put there.
#[derive(serde::Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct OneGun {
    pub gun: String,
}

impl Default for OneGun {
    fn default() -> OneGun {
        OneGun { gun: "rocket_launcher".into() }
    }
}

impl OneGun {
    pub const NAME: &'static str = "one_gun";
}

impl Hook for OneGun {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn name(&self) -> &'static str {
        Self::NAME
    }
    fn shape(&self, def: &mut ShooterDef) {
        def.weapons = vec![self.gun.clone()];
        def.give_all = true;
        for p in &mut def.pickups {
            let Some(w) = p.weapon.clone() else { continue };
            if !matches!(p.kind.as_str(), "weapon" | "ammo") {
                continue;
            }
            if p.kind == "weapon" {
                // A gun pad was worth a full gun: as rounds it is the kind's
                // own amount, and comes back as ammunition does.
                p.amount = None;
                p.respawn_s = None;
            }
            p.kind = "ammo".into();
            p.pad_of.get_or_insert(w);
            p.weapon = Some(self.gun.clone());
        }
    }
}

/// What a `PickupDef` list holds of `kind`, for the tests.
#[cfg(test)]
fn kinds(p: &[PickupDef]) -> Vec<(String, Option<String>)> {
    p.iter().map(|p| (p.kind.clone(), p.weapon.clone())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::fields::MutatorOn;

    fn hit(who: usize, by: usize, damage: f32, head: bool) -> Hit {
        Hit {
            who,
            by,
            damage,
            push: glam::Vec3::ZERO,
            fling: glam::Vec3::ZERO,
            head,
            blast: false,
            risky: false,
            look: None,
        }
    }

    #[test]
    fn every_hook_builds_from_no_params_and_a_bad_name_is_refused() {
        for n in NAMES {
            let h = build(n, &serde_json::Value::Null).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(h.name(), n);
            assert!(build(n, &serde_json::json!({})).is_ok());
        }
        assert!(build("moon_boots", &serde_json::Value::Null).is_err());
        // A param a hook does not have is a mistake in the file.
        assert!(build(Vampire::NAME, &serde_json::json!({"shar": 0.5})).is_err());
    }

    #[test]
    fn headshots_only_leaves_the_head_and_your_own_blast() {
        let a = super::super::tests::arena_for_hooks();
        let k = HeadshotsOnly { body: 0.0 };
        let mut h = hit(1, 0, 40.0, false);
        k.judge(&a, &mut h, false);
        assert_eq!(h.damage, 0.0);
        let mut h = hit(1, 0, 40.0, true);
        k.judge(&a, &mut h, false);
        assert_eq!(h.damage, 40.0);
        let mut h = hit(1, 1, 40.0, false);
        k.judge(&a, &mut h, false);
        assert_eq!(h.damage, 40.0, "a fighter's own rocket still hurts");
        let mut h = hit(1, 0, 40.0, false);
        HeadshotsOnly::default().judge(&a, &mut h, false);
        assert!((h.damage - 10.0).abs() < 1e-4);
    }

    #[test]
    fn a_vampire_heals_by_a_share_of_what_landed() {
        let mut a = super::super::tests::arena_for_hooks();
        a.me.health = 50.0;
        let mut v = Vampire { share: 0.5 };
        v.landed(&mut a, &hit(1, 0, 40.0, false), false);
        assert_eq!(a.me.health, 70.0);
        // Not off a teammate, nor off yourself.
        v.landed(&mut a, &hit(1, 0, 40.0, false), true);
        v.landed(&mut a, &hit(0, 0, 40.0, false), false);
        assert_eq!(a.me.health, 70.0);
        // No more than the victim had: a bot on 10 health and no armour
        // gives up 10, half of which comes back.
        a.bots[0].fighter.health = 10.0;
        a.bots[0].fighter.armour = 0.0;
        v.landed(&mut a, &hit(1, 0, 100.0, false), false);
        assert_eq!(a.me.health, 75.0);
        // And never past the most a fighter can hold.
        a.me.health = a.me.max_health - 1.0;
        a.bots[0].fighter.health = 100.0;
        v.landed(&mut a, &hit(1, 0, 100.0, false), false);
        assert_eq!(a.me.health, a.me.max_health);
    }

    #[test]
    fn one_gun_arms_everybody_with_it_and_turns_gun_pads_to_rounds() {
        let mut def = super::super::tests::rules_with_pads();
        OneGun { gun: "rocket_launcher".into() }.shape(&mut def);
        assert_eq!(def.weapons, vec!["rocket_launcher".to_string()]);
        assert!(def.give_all);
        for (k, w) in kinds(&def.pickups) {
            if k == "ammo" {
                assert_eq!(w.as_deref(), Some("rocket_launcher"));
            }
            assert_ne!(k, "weapon", "a gun pad is left");
        }
        // Each pad keeps the colour of the gun the map put there.
        assert!(def.pickups.iter().any(|p| p.pad_of.as_deref() == Some("minigun") && p.pad_material().as_deref() == Some("weapon_pad_minigun")));
        // Health and armour pads are left alone.
        assert!(def.pickups.iter().any(|p| p.kind == "health"));
    }

    #[test]
    fn the_mutated_rules_answer_as_the_game_and_name_their_mutators() {
        let mut def = super::super::tests::rules_with_pads();
        def.target_score = 7;
        def.mutators = vec![
            MutatorOn {
                name: "vampire".into(),
                title: "Vampire".into(),
                hooks: vec![(Vampire::NAME.into(), serde_json::json!({"share": 0.2}))],
            },
            MutatorOn {
                name: "no_pickups".into(),
                title: "No pickups".into(),
                hooks: Vec::new(),
            },
        ];
        let r = super::super::rules::for_def(&def);
        // The game underneath is still the deathmatch.
        assert!(r.as_any().is::<super::super::rules::Deathmatch>());
        assert!(r.hook(Vampire::NAME).is_some());
        assert!(r.hook(HeadshotsOnly::NAME).is_none());
        let round = r.round(&def);
        assert_eq!(round.target(), Some(7));
        assert_eq!(round.mutators, "VAMPIRE, NO PICKUPS");
        // With none at all, the rules are the game's own.
        def.mutators.clear();
        let r = super::super::rules::for_def(&def);
        assert!(r.hook(Vampire::NAME).is_none());
        assert_eq!(r.round(&def).mutators, "");
    }
}
