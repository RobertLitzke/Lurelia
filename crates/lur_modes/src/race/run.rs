//! A race played as an event of a mission (notes/MISSIONS.md): a node of the
//! kart adventure, or a kart challenge. The app hands the race a `RunRace`
//! after starting it (`Race::set_run`), and gets a `Report` back through
//! `Activity::outcome` once Enter is pressed on the results.
//!
//! What a run changes, all through numbers the race already reads:
//!
//! - `Tune`: shares laid over the player's driver perk and kart (the parts
//!   fitted in the pit), over every rival's (the leg's pressure), and over
//!   one rival's (a showdown's boss, who also gets a driver of its own).
//! - The player's item deck (`Deck`): a box the player is the next kart to
//!   reach is filled from the top of it instead of the race's pool
//!   (arms.rs `fill`), so a row of boxes shows the player's next cards.
//!   A card can be an upgraded item (twice the uses) or a fault: a dud,
//!   which looks like a gun and gives nothing, or a backfire, which looks
//!   like a boost and spins the kart.
//! - The objectives (mission/): drawn top left as the race goes, and judged
//!   on the `Summary` at the finish.
//!
//! A run race is never raced again from its results: Enter reports it.
//! RESTART RACE from the pause menu still works, and is counted, so the run
//! can charge for it.

use super::arms::{Item, Slot};
use super::drivers::Perk;
use super::{Phase, Race};
use crate::mission::{Objective, Standing, Summary};
use crate::vehicle::Spec;
use lur_ui::hud::Hud;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Shares laid over a kart's driver perk and its kart: 1 changes nothing.
/// `slots` is the most items carried at once where it is over the driver's
/// own (0 leaves it).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Tune {
    pub harm: f32,
    pub mend: f32,
    pub ram: f32,
    pub kick: f32,
    pub dash_cool: f32,
    pub drift_charge: f32,
    pub drift_boost: f32,
    pub tow_reach: f32,
    pub tow_catch: f32,
    pub tow_push: f32,
    pub sling: f32,
    pub knock: f32,
    pub spin: f32,
    pub rough: f32,
    pub pickup: f32,
    pub slots: u32,
    pub top_speed: f32,
    pub force: f32,
    pub grip: f32,
    pub mass: f32,
}

impl Tune {
    pub const PLAIN: Tune = Tune {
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
        knock: 1.0,
        spin: 1.0,
        rough: 1.0,
        pickup: 1.0,
        slots: 0,
        top_speed: 1.0,
        force: 1.0,
        grip: 1.0,
        mass: 1.0,
    };

    /// This and `o` together: the shares multiplied, the most slots.
    pub fn and(self, o: Tune) -> Tune {
        Tune {
            harm: self.harm * o.harm,
            mend: self.mend * o.mend,
            ram: self.ram * o.ram,
            kick: self.kick * o.kick,
            dash_cool: self.dash_cool * o.dash_cool,
            drift_charge: self.drift_charge * o.drift_charge,
            drift_boost: self.drift_boost * o.drift_boost,
            tow_reach: self.tow_reach * o.tow_reach,
            tow_catch: self.tow_catch * o.tow_catch,
            tow_push: self.tow_push * o.tow_push,
            sling: self.sling * o.sling,
            knock: self.knock * o.knock,
            spin: self.spin * o.spin,
            rough: self.rough * o.rough,
            pickup: self.pickup * o.pickup,
            slots: self.slots.max(o.slots),
            top_speed: self.top_speed * o.top_speed,
            force: self.force * o.force,
            grip: self.grip * o.grip,
            mass: self.mass * o.mass,
        }
    }

    /// `p` with these shares on it.
    pub fn perk(&self, p: Perk) -> Perk {
        Perk {
            harm: p.harm * self.harm,
            mend: p.mend * self.mend,
            ram: p.ram * self.ram,
            kick: p.kick * self.kick,
            dash_cool: p.dash_cool * self.dash_cool,
            drift_charge: p.drift_charge * self.drift_charge,
            drift_boost: p.drift_boost * self.drift_boost,
            tow_reach: p.tow_reach * self.tow_reach,
            tow_catch: p.tow_catch * self.tow_catch,
            tow_push: p.tow_push * self.tow_push,
            sling: p.sling * self.sling,
            knock: p.knock * self.knock,
            spin: p.spin * self.spin,
            rough: p.rough * self.rough,
            pickup: p.pickup * self.pickup,
            slots: p.slots.max(self.slots),
            ..p
        }
    }

    /// `s` with these shares on its speed, drive, grip and weight. The
    /// inertia goes with the mass, so a heavier kart is not also a
    /// twitchier one.
    pub fn spec(&self, mut s: Spec) -> Spec {
        s.top_speed *= self.top_speed;
        s.force *= self.force;
        s.power *= self.force;
        s.grip *= self.grip;
        s.mass *= self.mass;
        for i in s.inertia.iter_mut() {
            *i *= self.mass;
        }
        s
    }

    /// `spec`, already fitted to a driver (`Perk::fit`), with these shares
    /// and the drift these shares give that driver on top.
    fn spec_fitted(&self, s: Spec) -> Spec {
        let mut s = self.spec(s);
        s.drift_charge *= self.drift_charge;
        s.drift_boost *= self.drift_boost;
        s.rough *= self.rough;
        s
    }
}

impl Default for Tune {
    fn default() -> Tune {
        Tune::PLAIN
    }
}

/// What a fault card does when its box is taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// Looks like a gun, gives nothing.
    Dud,
    /// Looks like a boost, spins the kart.
    Backfire,
}

/// A card of the player's item deck.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Card {
    /// The item its box shows, and gives unless it is a fault.
    pub item: Item,
    /// Upgraded: twice the uses (a wrench mends twice as much).
    pub plus: bool,
    pub fault: Option<Fault>,
}

impl Card {
    /// The card a run's save names: an item's key (`rocket`), with `+` for
    /// an upgraded one, or `dud` or `backfire`.
    pub fn named(name: &str) -> Option<Card> {
        match name {
            "dud" => return Some(Card { item: Item::Gun, plus: false, fault: Some(Fault::Dud) }),
            "backfire" => return Some(Card { item: Item::Boost, plus: false, fault: Some(Fault::Backfire) }),
            _ => {}
        }
        let (key, plus) = match name.strip_suffix('+') {
            Some(k) => (k, true),
            None => (name, false),
        };
        Item::named(key).map(|item| Card { item, plus, fault: None })
    }

    pub fn name(&self) -> String {
        match self.fault {
            Some(Fault::Dud) => "dud".into(),
            Some(Fault::Backfire) => "backfire".into(),
            None if self.plus => format!("{}+", self.item.key()),
            None => self.item.key().into(),
        }
    }

    /// Every card name a run can hold: each item plain and upgraded, and
    /// the two faults.
    pub fn all_names() -> Vec<String> {
        let mut out: Vec<String> = Item::ALL.iter().map(|i| i.key().to_string()).collect();
        out.extend(Item::ALL.iter().map(|i| format!("{}+", i.key())));
        out.extend(["dud".to_string(), "backfire".to_string()]);
        out
    }

    /// The item's name on the HUD, for a card named `name`.
    pub fn title_of(name: &str) -> String {
        match Card::named(name) {
            Some(Card { fault: Some(Fault::Dud), .. }) => "DUD".into(),
            Some(Card { fault: Some(Fault::Backfire), .. }) => "BACKFIRE".into(),
            Some(c) if c.plus => format!("{}+", c.item.name()),
            Some(c) => c.item.name().to_string(),
            None => name.to_uppercase(),
        }
    }

    /// The colour of the item a card named `name` shows.
    pub fn colour_of(name: &str) -> [f32; 4] {
        Card::named(name).map_or([0.8, 0.8, 0.8, 1.0], |c| c.item.row().colour)
    }
}

/// The player's deck in a race: drawn from the top, a taken card to the
/// bottom, a card put back (its box went unseen) on the top again.
#[derive(Clone, Debug, Default)]
pub struct Deck {
    cards: VecDeque<Card>,
    /// Every card of it, for when all are out in the boxes ahead.
    all: Vec<Card>,
    copies: usize,
}

impl Deck {
    /// `cards` shuffled by `seed`. An empty deck stands in nothing: the
    /// race's pool fills the boxes.
    pub fn new(cards: &[Card], seed: u32) -> Option<Deck> {
        if cards.is_empty() {
            return None;
        }
        let mut v: Vec<Card> = cards.to_vec();
        let mut s = seed | 1;
        for k in (1..v.len()).rev() {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            v.swap(k, (s >> 8) as usize % (k + 1));
        }
        Some(Deck { all: v.clone(), cards: v.into(), copies: 0 })
    }

    /// The top card that isn't one of `avoid`'s items, looking three deep;
    /// else the top card. A short deck can be wholly out in a row of boxes:
    /// then a copy of one of its cards, in turn, so the boxes never deal
    /// what the deck doesn't hold.
    pub fn draw(&mut self, avoid: &[Item]) -> Option<Card> {
        if self.cards.is_empty() {
            let c = self.all.get(self.copies % self.all.len().max(1)).copied();
            self.copies += 1;
            return c;
        }
        let k = (0..self.cards.len().min(3)).find(|&k| !avoid.contains(&self.cards[k].item)).unwrap_or(0);
        self.cards.remove(k)
    }

    /// A card back from a box that was left: the copies drawn when the
    /// deck was out are let go, so it never holds more than it was dealt.
    pub fn put_top(&mut self, c: Card) {
        if self.cards.len() < self.all.len() {
            self.cards.push_front(c);
        }
    }

    pub fn put_bottom(&mut self, c: Card) {
        if self.cards.len() < self.all.len() {
            self.cards.push_back(c);
        }
    }

    pub fn len(&self) -> usize {
        self.cards.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cards.is_empty()
    }
}

/// The rival a showdown is against: rival 0, driven by `driver` (a bot
/// build), with `tune` on top of the leg's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Boss {
    pub name: String,
    pub driver: String,
    pub tune: Tune,
}

/// What a run asks of one race.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunRace {
    /// The node's name, over the objectives on the HUD.
    pub title: String,
    /// The player's parts, and every rival's pressure.
    pub tune: Tune,
    pub rivals: Tune,
    pub boss: Option<Boss>,
    /// The player's deck by card name; empty for the race's own pool.
    pub deck: Vec<String>,
    /// What to do. The first is the cut, where there is one.
    pub objectives: Vec<Objective>,
    pub seed: u32,
}

/// How a run race went, for the app.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub summary: Summary,
    /// Each objective of the `RunRace`, met or not.
    pub met: Vec<bool>,
    /// RESTART RACE pressed during it.
    pub restarts: u32,
    /// A time trial rather than a race.
    pub trial: bool,
}

/// What the race keeps of its run.
pub(super) struct RunState {
    cfg: RunRace,
    restarts: u32,
    report: Option<Report>,
    /// A line for the player and when it was said (a dud, a backfire).
    flash: Option<(String, f32)>,
}

impl Race {
    /// Make this race an event of a run (`None` leaves it alone). Call it
    /// before the race begins: the karts are put back on the grid with it.
    pub fn set_run(&mut self, run: Option<RunRace>, lib: &crate::library::Library) {
        let Some(cfg) = run else { return };
        // The player's parts.
        if let Some(p) = self.perks.get_mut(0) {
            *p = cfg.tune.perk(*p);
        }
        self.spec = cfg.tune.spec(self.spec.clone());
        // The leg's pressure on every rival, and the boss in the first.
        let humans = self.humans;
        let av = crate::brain::avatar::build(Some(lib), &mut crate::models::palette());
        for i in 0..self.rivals.len() {
            let k = humans + i;
            let mut tune = cfg.rivals;
            if let (0, Some(b)) = (i, &cfg.boss) {
                if let Some(build) = crate::brain::avatar::builds().iter().position(|n| *n == b.driver) {
                    // The boss's own driver: the kart is refitted to it.
                    let old = self.perks[k];
                    let new = Perk::of_build(&b.driver);
                    let s = &mut self.rivals[i];
                    s.drift_charge *= new.drift_charge / old.drift_charge.max(1e-3);
                    s.drift_boost *= new.drift_boost / old.drift_boost.max(1e-3);
                    s.rough = new.rough;
                    self.perks[k] = new;
                    if build < av.bots {
                        self.riders[k] = crate::vehicle::seat::Rider::new(av.body(build), crate::vehicle::draw::kart_colour(k));
                    }
                }
                tune = tune.and(b.tune);
            }
            self.perks[k] = tune.perk(self.perks[k]);
            self.rivals[i] = tune.spec_fitted(self.rivals[i].clone());
        }
        self.run = Some(Box::new(RunState { cfg, restarts: 0, report: None, flash: None }));
        // A new race from the setup as it now stands, with the run kept.
        self.restart();
        if let Some(r) = &mut self.run {
            r.restarts = 0;
        }
    }

    /// Whether this race is an event of a run.
    pub fn in_run(&self) -> bool {
        self.run.is_some()
    }

    /// After `restart` rebuilt the race: the run's deck dealt again, and
    /// the restart counted.
    pub(super) fn run_restarted(&mut self, run: Option<Box<RunState>>) {
        let Some(mut r) = run else { return };
        r.restarts += 1;
        r.report = None;
        let cards: Vec<Card> = r.cfg.deck.iter().filter_map(|n| Card::named(n)).collect();
        self.arms.deck = Deck::new(&cards, r.cfg.seed.wrapping_add(r.restarts));
        self.run = Some(r);
    }

    /// The player's race so far, or as it ended.
    /// Before the grid is filled (the first frame drawn) there is nothing
    /// to read yet: an empty summary.
    pub(super) fn run_summary(&self) -> Summary {
        let (Some(t), Some(me)) = (self.tally.first(), self.pilots.first()) else {
            return Summary { field: self.karts(), ..Summary::default() };
        };
        let me = &me.laps;
        let standings = self.standings();
        let place = self.position(0);
        let margin = (place == 1).then(|| me.finish).flatten().map(|mine| match standings.get(1).and_then(|s| s.2) {
            Some(next) => next - mine,
            None => self.clock - mine,
        });
        Summary {
            place,
            field: self.karts(),
            finished: me.finish.is_some(),
            time: me.finish,
            best_lap: self.best_lap(0),
            margin,
            picked: t.picked.iter().sum(),
            used: t.used.iter().sum(),
            hits: Item::ALL.iter().enumerate().filter(|(i, _)| t.hits.get(*i).is_some_and(|&n| n > 0)).map(|(i, it)| (it.key().to_string(), t.hits[i])).collect(),
            rams: t.rams,
            drifts: t.drifts,
            wrecked: t.wrecked,
            off_s: t.off_s,
        }
    }

    /// Enter on the results of a run race: the report, for `outcome`.
    pub(super) fn run_over(&mut self) {
        let summary = self.run_summary();
        let trial = self.trial();
        let Some(r) = &mut self.run else { return };
        if r.report.is_some() {
            return;
        }
        let met = r.cfg.objectives.iter().map(|o| o.judge(&summary)).collect();
        r.report = Some(Report { summary, met, restarts: r.restarts, trial });
    }

    /// The run as it stands, a line each, for the headless tools: the
    /// title, what the player did, each objective's standing, the deck left.
    pub fn run_lines(&self) -> Vec<String> {
        let Some(r) = &self.run else { return Vec::new() };
        let s = self.run_summary();
        let mut v = vec![
            format!("run: {}", r.cfg.title),
            format!(
                "run: place {} of {}, finished {}, picked {}, used {}, hits {:?}, rams {}, drifts {}, wrecked {}, off {:.1} s, restarts {}",
                s.place, s.field, s.finished, s.picked, s.used, s.hits, s.rams, s.drifts, s.wrecked, s.off_s, r.restarts
            ),
        ];
        for o in &r.cfg.objectives {
            v.push(format!("run: {:?} {}", o.standing(&s, s.finished), o.line()));
        }
        if let Some(d) = &self.arms.deck {
            v.push(format!("run: {} cards left in the deck", d.len()));
        }
        v
    }

    pub(super) fn take_run_report(&mut self) -> Option<Report> {
        self.run.as_mut().and_then(|r| r.report.take())
    }

    /// The box kart `k` just took held a card of the player's deck: what
    /// a fault does, before the item is handed over. True if there is no
    /// item to hand over.
    pub(super) fn card_fault(&mut self, k: usize, card: Option<Card>) -> bool {
        let Some(fault) = card.and_then(|c| c.fault) else { return false };
        let say = match fault {
            Fault::Dud => "DUD",
            Fault::Backfire => {
                self.harm[k].spin_out(&self.arms.rules);
                "BACKFIRE"
            }
        };
        if k == 0 {
            let clock = self.clock;
            if let Some(r) = &mut self.run {
                r.flash = Some((say.to_string(), clock));
            }
        }
        true
    }

    /// An upgraded card's item, just handed to kart `k`: twice its uses,
    /// or a wrench's mending again.
    pub(super) fn card_plus(&mut self, k: usize, item: Item, card: Option<Card>) {
        if !card.is_some_and(|c| c.plus && c.fault.is_none()) {
            return;
        }
        if item == Item::Repair {
            let mend = self.arms.rules.hull_repair * self.perk(k).mend;
            self.harm[k].hurt(&self.arms.rules, -mend);
            return;
        }
        for slot in [&mut self.spare[k], &mut self.slots[k]] {
            if let Slot::Have(i, n) = *slot {
                if i == item {
                    *slot = Slot::Have(i, n * 2);
                    return;
                }
            }
        }
    }

    /// The run's objectives, top left: the node's name, then each line,
    /// ticked once met, struck once lost, with its count where it has one.
    pub(super) fn run_hud(&self, seat: usize, hud: &mut Hud, w: f32, s: f32) {
        let Some(r) = &self.run else { return };
        if seat != 0 || self.podium.is_some() {
            return;
        }
        let sum = self.run_summary();
        let over = matches!(self.phase, Phase::Done(_));
        let cream = [1.0, 0.94, 0.86, 0.92];
        let faint = [1.0, 0.94, 0.86, 0.45];
        let (x, mut y) = (24.0, 20.0);
        if !r.cfg.title.is_empty() {
            hud.label(x, y, s * 1.1, [1.0, 0.82, 0.55, 0.95], &r.cfg.title.to_uppercase());
            y += 14.0 * s;
        }
        for o in &r.cfg.objectives {
            let st = o.standing(&sum, over);
            let (mark, ink) = match st {
                Standing::Met => ("+ ", cream),
                Standing::Open => ("  ", cream),
                Standing::Lost => ("x ", faint),
            };
            let mut line = format!("{mark}{}", o.line());
            if let (Some((have, need)), Standing::Open) = (o.count(&sum), st) {
                line.push_str(&format!("  {}/{}", have.min(need), need));
            }
            hud.label(x, y, s, ink, &line);
            y += 11.0 * s;
        }
        if let Some((m, at)) = &r.flash {
            if self.clock - at < 2.0 {
                let tw = Hud::text_width(m, s * 2.0);
                hud.label(((w - tw) * 0.5).max(x), 120.0 * s, s * 2.0, [1.0, 0.45, 0.35, 1.0], m);
            }
        }
    }
}

/// Whether the player, `me` metres round the lap, is the next kart still
/// racing to reach a box `s` metres round: `field` is every racing kart's
/// distance round the lap (and its place, unused here).
pub(super) fn player_next(field: &[(f32, f32)], me: f32, s: f32, length: f32) -> bool {
    let ahead = |at: f32| (s - at).rem_euclid(length);
    let mine = ahead(me);
    field.iter().all(|f| ahead(f.0) >= mine - 1e-3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_round_trip_by_name() {
        for n in Card::all_names() {
            let c = Card::named(&n).unwrap_or_else(|| panic!("{n} doesn't read"));
            assert_eq!(c.name(), n);
        }
        assert!(Card::named("laser").is_none());
    }

    #[test]
    fn tunes_multiply_and_take_the_most_slots() {
        let a = Tune { top_speed: 1.04, force: 0.92, ..Tune::PLAIN };
        let b = Tune { top_speed: 1.02, slots: 2, ..Tune::PLAIN };
        let t = a.and(b);
        assert!((t.top_speed - 1.0608).abs() < 1e-4);
        assert_eq!(t.slots, 2);
        let p = t.perk(Perk::PLAIN);
        assert_eq!(p.slots, 2);
    }

    #[test]
    fn a_short_deck_deals_only_its_own_cards_and_never_grows() {
        let cards: Vec<Card> = ["rocket", "rocket+", "rocket"].iter().map(|n| Card::named(n).unwrap()).collect();
        let mut d = Deck::new(&cards, 3).unwrap();
        let out: Vec<Card> = (0..5).map(|_| d.draw(&[]).unwrap()).collect();
        assert!(out.iter().all(|c| c.item == Item::Rocket));
        for c in out {
            d.put_bottom(c);
        }
        assert_eq!(d.len(), 3);
    }

    #[test]
    fn a_deck_draws_round_what_its_row_already_shows() {
        let cards: Vec<Card> = ["gun", "gun", "rocket"].iter().filter_map(|n| Card::named(n)).collect();
        let mut d = Deck::new(&cards, 3).unwrap();
        let first = d.draw(&[]).unwrap();
        let second = d.draw(&[first.item]).unwrap();
        assert_ne!(first.item, second.item, "a row shows different cards where the deck has them");
        d.put_bottom(first);
        d.put_top(second);
        assert_eq!(d.len(), 3);
    }
}
