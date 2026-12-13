//! The kart adventure (notes/MISSIONS.md): a roguelike run of about 45-50
//! minutes across a generated map of races and stops, three legs each
//! closed by a showdown. Pick a road, race or stop, take a reward, go on.
//!
//! What a run tracks: chassis (its health: lost by finishing under the cut
//! and by wrecks, mended at garages), a purse (paid by place, spent at
//! dealers), the item deck the player's boxes are filled from (race/run.rs)
//! and the parts in the crate, fitted one per slot in the pit before each
//! race. A run is won by meeting the cut in the third showdown and lost
//! when the chassis runs out or the third showdown's cut is missed.
//!
//! This file is the run's rules; map.rs draws the map, catalog.rs reads the
//! library, log.rs keeps past runs, and the screens are missions/adventure.rs.
//! The run is saved at every node boundary in `adventure/run.json` in the
//! save folder, and a node's rewards come from the node's own seed, so
//! quitting and coming back changes nothing.

pub mod catalog;
pub mod log;
pub mod map;

use crate::mission::Objective;
use crate::race::{Boss, Card, RunRace, RunReport, Tune};
use catalog::{Catalogue, Effect, Rarity, RivalKind, COMMON, RARE, UNCOMMON};
use log::{Final, NodeLog, RunLog};
use map::{Kind, Map, Node, Pools, Rng, LEGS};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const START_CHASSIS: i32 = 100;
pub const MAX_CHASSIS: i32 = 100;
/// Purse for each place, first to eighth, before the leg's share.
const PURSE: [u32; 8] = [60, 45, 35, 25, 18, 12, 8, 5];
/// The leg's share of every payment.
const LEG_PAY: [f32; LEGS] = [1.0, 1.3, 1.6];
/// Chassis lost for each place under the cut, each wreck, each restart.
pub const PER_PLACE: i32 = 10;
pub const PER_WRECK: i32 = 5;
pub const PER_RESTART: i32 = 5;
/// Rivals in a race and a grudge race.
const RIVALS: u32 = 5;
const GRUDGE_RIVALS: u32 = 3;
/// Garage repair; the dealer's repair, and what it costs.
pub const GARAGE_REPAIR: i32 = 30;
pub const DEALER_REPAIR: i32 = 15;
pub const DEALER_REPAIR_COST: u32 = 25;
pub const REMOVE_COST: u32 = 50;
/// Chassis a met showdown gives back.
const SHOWDOWN_MEND: i32 = 25;
/// Purse a met bounty pays.
const BOUNTY: u32 = 35;
/// A time trial's par speeds, metres a second round the lap: bronze,
/// silver, gold.
pub const PAR_MS: [f32; 3] = [17.0, 19.0, 21.0];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    #[default]
    Map,
    /// Fitting parts before a raced node.
    Pit,
    /// Out on the course; the race's report brings it back.
    Racing,
    Reward,
    Garage,
    Dealer,
    Roadside,
    Over,
}

/// What a race left on offer: pick one, or none.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Offer {
    pub cards: Vec<String>,
    pub parts: Vec<String>,
    pub karts: Vec<String>,
    /// A card of the deck to upgrade (a gold time trial).
    pub upgrade: bool,
    /// What the race came to, a line each.
    pub lines: Vec<String>,
}

/// A dealer's stock: cards and parts with their prices, and whether its
/// card removal and repair have been used.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stock {
    pub cards: Vec<(String, u32)>,
    pub parts: Vec<(String, u32)>,
    pub removed: bool,
    pub repaired: bool,
}

/// What a roadside left on the next race.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Next {
    pub double: bool,
    pub night_fog: bool,
    /// Win it for the first more purse; else lose the second in chassis.
    pub bet: Option<(u32, i32)>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Run {
    pub version: u32,
    pub seed: u32,
    /// Unix seconds it began, and seconds played.
    pub started: u64,
    pub played_s: f32,
    /// The bot build at the wheel, the class (`race::LEVELS`), the kart.
    pub driver: String,
    pub class: String,
    pub kart: String,
    pub chassis: i32,
    pub purse: u32,
    pub deck: Vec<String>,
    /// Every part owned, and those fitted (one a slot).
    pub parts: Vec<String>,
    pub fitted: Vec<String>,
    pub map: Map,
    /// The row and node stood on; no row before the first is picked.
    pub row: Option<usize>,
    pub node: usize,
    pub stage: Stage,
    pub offer: Offer,
    pub stock: Stock,
    pub next: Next,
    pub path: Vec<NodeLog>,
    /// "won", "wrecked", "lost" or "abandoned", once it is over.
    pub end: Option<String>,
}

/// Everything the app needs to start a raced node.
#[derive(Clone, Debug)]
pub struct RaceCall {
    pub world: String,
    pub trial: bool,
    pub laps: Option<u32>,
    pub rivals: Option<u32>,
    pub hour: Option<String>,
    pub sky: Option<String>,
    pub season: Option<String>,
    pub mirror: bool,
    pub run: RunRace,
}

/// The courses each leg draws from: the kart cups in order, two to a leg
/// and overlapping (the first and second, the second and third...), with
/// the showdowns and grudges from the catalogue.
pub fn pools(cat: &Catalogue) -> Pools {
    let cups: Vec<Vec<String>> = crate::racemenu::cups().iter().map(|c| c.built().iter().map(|k| k.world.clone()).collect()).filter(|v: &Vec<String>| !v.is_empty()).collect();
    let all: Vec<String> = crate::racemenu::courses().iter().map(|c| c.world.clone()).collect();
    let leg = |i: usize| -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        for k in [i, i + 1] {
            if let Some(c) = cups.get(k.min(cups.len().saturating_sub(1))) {
                for w in c {
                    if !v.contains(w) {
                        v.push(w.clone());
                    }
                }
            }
        }
        if v.len() < 3 {
            all.clone()
        } else {
            v
        }
    };
    let built = |w: &String| all.contains(w);
    let showdowns = |l: usize| -> Vec<(String, Vec<String>)> {
        cat.rivals
            .iter()
            .filter(|r| r.kind == RivalKind::Showdown && r.leg == l + 1)
            .map(|r| (r.name.clone(), r.courses.iter().filter(|w| built(w)).cloned().collect::<Vec<_>>()))
            .filter(|(_, c)| !c.is_empty())
            .collect()
    };
    Pools {
        legs: [leg(0), leg(1), leg(2)],
        showdowns: [showdowns(0), showdowns(1), showdowns(2)],
        grudges: cat.rivals.iter().filter(|r| r.kind == RivalKind::Grudge).map(|r| r.name.clone()).collect(),
        events: cat.scenes.iter().map(|s| s.name.clone()).collect(),
    }
}

/// A course's name as the cards show it.
/// A node's name: its rival's, its course's or its scene's.
pub fn node_title(n: &Node, cat: &Catalogue) -> String {
    match (n.kind, &n.rival, &n.course) {
        (Kind::Grudge | Kind::Showdown, Some(r), _) => cat.rival(r).map_or_else(|| r.to_uppercase(), |r| r.title.clone()),
        (_, _, Some(c)) => course_title(c),
        (Kind::Roadside, _, _) => n.event.as_deref().and_then(|e| cat.scene(e)).map_or_else(|| "ROADSIDE".into(), |s| s.title.clone()),
        (k, _, _) => k.title().to_string(),
    }
}

pub fn course_title(world: &str) -> String {
    crate::racemenu::courses().iter().find(|c| c.world == world).map_or_else(|| world.replace('_', " ").to_uppercase(), |c| c.title.to_uppercase())
}

/// A course's length round the lap, metres.
pub fn course_length(world: &str) -> Option<f32> {
    crate::racemenu::courses().iter().find(|c| c.world == world).map(|c| c.length)
}

/// A course's own laps.
fn course_laps(world: &str) -> Option<u32> {
    crate::racemenu::courses().iter().find(|c| c.world == world).map(|c| c.laps)
}

/// A time trial's bronze, silver and gold lap times on a course.
pub fn pars(world: &str) -> Option<[f32; 3]> {
    let l = course_length(world)?;
    Some(PAR_MS.map(|v| (l / v * 2.0).round() / 2.0))
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

impl Run {
    pub fn path(save_dir: &Path) -> PathBuf {
        save_dir.join("adventure").join("run.json")
    }

    /// A new run on `seed`, for `driver` (a bot build) at `class`.
    pub fn new(seed: u32, driver: &str, class: &str, cat: &Catalogue) -> Run {
        let parts = catalog::starting_parts(driver);
        Run {
            version: 1,
            seed,
            started: now(),
            played_s: 0.0,
            driver: driver.to_string(),
            class: class.to_string(),
            kart: crate::race::KARTS[0].0.to_string(),
            chassis: START_CHASSIS,
            purse: 0,
            deck: catalog::starting_deck(driver),
            fitted: parts.clone(),
            parts,
            map: Map::generate(seed, &pools(cat)),
            row: None,
            node: 0,
            stage: Stage::Map,
            ..Run::default()
        }
    }

    /// The run standing, if there is one. A run that ended is still read
    /// until its end has been seen (DONE closes it).
    pub fn load(save_dir: &Path) -> Option<Run> {
        let mut r: Run = serde_json::from_str(&std::fs::read_to_string(Run::path(save_dir)).ok()?).ok()?;
        if r.map.rows.is_empty() {
            return None;
        }
        // A run from before the map changed size can't go on under the new
        // legs: it goes to PAST RUNS as abandoned.
        if r.map.rows.len() != map::ROWS {
            r.end.get_or_insert_with(|| "abandoned".into());
            r.close(save_dir);
            return None;
        }
        Some(r)
    }

    pub fn save(&self, save_dir: &Path) {
        log::write_json(&Run::path(save_dir), self);
    }

    /// The run is over: its log written to `runs/`, the run file gone.
    pub fn close(&self, save_dir: &Path) {
        self.to_log().write(save_dir);
        let _ = std::fs::remove_file(Run::path(save_dir));
    }

    pub fn to_log(&self) -> RunLog {
        RunLog {
            version: 1,
            seed: self.seed,
            started: self.started,
            minutes: self.played_s / 60.0,
            driver: self.driver.clone(),
            class: self.class.clone(),
            end: self.end.clone().unwrap_or_else(|| "abandoned".into()),
            rows: self.row.map_or(0, |r| r + 1),
            chassis: self.chassis,
            purse: self.purse,
            map: self.map.clone(),
            path: self.path.clone(),
            last: Final { kart: self.kart.clone(), parts: self.parts.clone(), fitted: self.fitted.clone(), deck: self.deck.clone() },
        }
    }

    /// The node stood on.
    pub fn current(&self) -> Option<&Node> {
        self.map.node(self.row?, self.node)
    }

    /// The leg of the node stood on, or of the next one.
    pub fn leg(&self) -> usize {
        map::leg_of(self.row.unwrap_or(0)).0
    }

    /// The nodes of the next row a road leads to.
    pub fn next_nodes(&self) -> Vec<usize> {
        match self.row {
            None => (0..self.map.rows.first().map_or(0, Vec::len)).collect(),
            Some(r) if r + 1 < self.map.rows.len() => self.current().map(|n| n.to.clone()).unwrap_or_default(),
            Some(_) => Vec::new(),
        }
    }

    /// The row the next nodes are in.
    pub fn next_row(&self) -> usize {
        self.row.map_or(0, |r| r + 1)
    }

    fn rng(&self, salt: u32) -> Rng {
        Rng::new(self.current().map_or(self.seed, |n| n.seed), salt)
    }

    /// The parts fitted, as one set of shares.
    pub fn tune(&self, cat: &Catalogue) -> Tune {
        self.fitted.iter().filter_map(|p| cat.part(p)).fold(Tune::PLAIN, |t, p| t.and(p.tune))
    }

    /// Go to node `j` of the next row.
    pub fn enter(&mut self, j: usize, cat: &Catalogue) {
        if !self.next_nodes().contains(&j) {
            return;
        }
        let r = self.next_row();
        self.row = Some(r);
        self.node = j;
        let Some(n) = self.current().cloned() else { return };
        let title = self.node_title(&n, cat);
        self.path.push(NodeLog {
            row: r,
            node: j,
            kind: n.kind.title().to_string(),
            course: n.course.clone(),
            title,
            conditions: n.conditions(),
            chassis: [self.chassis, self.chassis],
            purse: [self.purse, self.purse],
            ..NodeLog::default()
        });
        self.offer = Offer::default();
        self.stage = match n.kind {
            k if k.races() => Stage::Pit,
            Kind::Garage => Stage::Garage,
            Kind::Dealer => {
                self.stock = self.stock_up(cat);
                Stage::Dealer
            }
            _ => Stage::Roadside,
        };
    }

    /// A node's name for its card: "GRUDGE: KILN", "HEMLOW LANES".
    pub fn node_title(&self, n: &Node, cat: &Catalogue) -> String {
        node_title(n, cat)
    }

    /// What the node stood on is raced under, for the race.
    pub fn race_call(&self, cat: &Catalogue) -> Option<RaceCall> {
        let n = self.current()?;
        if !n.kind.races() {
            return None;
        }
        let world = n.course.clone()?;
        let leg = self.leg();
        let rival = n.rival.as_deref().and_then(|r| cat.rival(r));
        let trial = n.kind == Kind::Trial;
        let mut objectives = Vec::new();
        if trial {
            if let Some(p) = pars(&world) {
                objectives = p.iter().map(|&secs| Objective::LapUnder { secs }).collect();
            }
        } else {
            objectives.push(Objective::Place { at_most: rival.and_then(|r| r.cut).unwrap_or(n.cut) });
            if let Some(b) = &n.bounty {
                objectives.push(b.clone());
            }
        }
        // The rivals push harder each leg, and more where the node says.
        let pressure = [Tune::PLAIN, Tune { harm: 0.9, drift_boost: 1.08, force: 1.03, ..Tune::PLAIN }, Tune { harm: 0.8, drift_boost: 1.15, force: 1.05, grip: 1.02, ..Tune::PLAIN }][leg.min(2)];
        let mut rivals_tune = pressure;
        if n.hot {
            rivals_tune = rivals_tune.and(Tune { top_speed: 1.02, force: 1.04, ..Tune::PLAIN });
        }
        let mut tune = self.tune(cat);
        if let Some(r) = rival {
            if let Some(t) = r.rivals {
                rivals_tune = rivals_tune.and(t);
            }
            if let Some(t) = r.player {
                tune = tune.and(t);
            }
        }
        let boss = rival.map(|r| Boss { name: r.title.clone(), driver: r.driver.clone(), tune: r.tune });
        let (mut hour, mut sky) = (n.hour.clone(), n.sky.clone());
        if let Some(r) = rival {
            hour = r.hour.clone().or(hour);
            sky = r.sky.clone().or(sky);
        }
        if self.next.night_fog {
            hour = Some("NIGHT".into());
            sky = Some("fog".into());
        }
        let laps = rival.and_then(|r| r.laps).or_else(|| course_laps(&world).map(|l| l + n.extra_laps));
        let rivals = if trial {
            Some(0)
        } else {
            Some(match n.kind {
                Kind::Grudge => rival.and_then(|r| r.rivals_count).unwrap_or(GRUDGE_RIVALS),
                _ => rival.and_then(|r| r.rivals_count).unwrap_or(RIVALS),
            })
        };
        let title = format!("{}  {}", n.kind.title(), self.node_title(n, cat));
        Some(RaceCall {
            world,
            trial,
            laps,
            rivals,
            hour,
            sky,
            season: n.season.clone(),
            mirror: n.mirror,
            run: RunRace {
                title,
                tune,
                rivals: rivals_tune,
                boss,
                deck: self.deck.clone(),
                objectives,
                seed: n.seed,
            },
        })
    }

    /// The pit is done: out onto the course.
    pub fn go(&mut self) {
        if self.stage == Stage::Pit {
            self.stage = Stage::Racing;
        }
    }

    /// A raced node's report: chassis, purse, the offer, and the run's end
    /// where it ends here.
    pub fn report(&mut self, rep: &RunReport, cat: &Catalogue) {
        if self.stage != Stage::Racing && self.stage != Stage::Pit {
            return;
        }
        let Some(n) = self.current().cloned() else { return };
        let leg = self.leg();
        let pay = |v: u32| (v as f32 * LEG_PAY[leg.min(LEGS - 1)]).round() as u32;
        let s = &rep.summary;
        let mut lines: Vec<String> = Vec::new();
        let (chassis0, purse0) = (self.chassis, self.purse);
        let cut = rep.met.first().copied().unwrap_or(false);
        let mut offer = Offer::default();
        let mut rng = self.rng(7);
        if rep.trial {
            let tiers = rep.met.iter().filter(|m| **m).count();
            let (word, purse) = match tiers {
                3 => ("GOLD", 30),
                2 => ("SILVER", 50),
                1 => ("BRONZE", 25),
                _ => ("NO MEDAL", 0),
            };
            lines.push(match s.best_lap {
                Some(l) => format!("{word}: BEST LAP {}", crate::mission::clock(l)),
                None => "NO LAP SET".into(),
            });
            if purse > 0 {
                self.purse += pay(purse);
                lines.push(format!("+{} PURSE", pay(purse)));
            }
            if tiers == 3 && self.deck.iter().any(|c| upgradable(c)) {
                offer.upgrade = true;
                lines.push("UPGRADE A CARD".into());
            }
        } else {
            let place = s.place.max(1);
            // The cut this race was run to: a showdown's may be its own.
            let at_most = self
                .race_call(cat)
                .and_then(|c| c.run.objectives.iter().find_map(|o| if let Objective::Place { at_most } = o { Some(*at_most) } else { None }))
                .unwrap_or(n.cut)
                .max(1);
            let under = place.saturating_sub(at_most);
            let mut lost = if cut { 0 } else { under.max(1) as i32 * PER_PLACE };
            lost += s.wrecked as i32 * PER_WRECK;
            lines.push(format!("{} OF {}", crate::mission::ordinal(place), s.field.max(place)));
            if !cut {
                lines.push(format!("UNDER THE CUT: -{} CHASSIS", under.max(1) as i32 * PER_PLACE));
            }
            if s.wrecked > 0 {
                lines.push(format!("WRECKED {}x: -{} CHASSIS", s.wrecked, s.wrecked as i32 * PER_WRECK));
            }
            let mut purse = pay(PURSE.get(place - 1).copied().unwrap_or(5));
            if self.next.double {
                purse *= 2;
                lines.push("DOUBLE PURSE".into());
            }
            if rep.met.get(1).copied().unwrap_or(false) && n.bounty.is_some() {
                purse += pay(BOUNTY);
                lines.push(format!("BOUNTY MET: +{}", pay(BOUNTY)));
            }
            if let Some((stake, ch)) = self.next.bet {
                if place == 1 {
                    purse += stake;
                    lines.push(format!("BET WON: +{stake}"));
                } else {
                    lost += ch;
                    lines.push(format!("BET LOST: -{ch} CHASSIS"));
                }
            }
            self.purse += purse;
            lines.push(format!("+{purse} PURSE"));
            self.chassis -= lost;
            match n.kind {
                Kind::Grudge if cut => {
                    offer.parts = self.part_offer(cat, &mut rng, 0.4);
                    if rng.chance(0.5) {
                        offer.karts = crate::race::KARTS.iter().map(|k| k.0.to_string()).filter(|k| *k != self.kart).take(1).collect();
                    }
                }
                Kind::Showdown if cut => {
                    self.chassis = (self.chassis + SHOWDOWN_MEND).min(MAX_CHASSIS);
                    lines.push(format!("SHOWDOWN BEATEN: +{SHOWDOWN_MEND} CHASSIS"));
                    if leg + 1 >= LEGS {
                        self.end = Some("won".into());
                    } else {
                        offer.parts = self.part_offer(cat, &mut rng, 0.7);
                        offer.karts = crate::race::KARTS.iter().map(|k| k.0.to_string()).filter(|k| *k != self.kart).take(if leg == 0 { 1 } else { 0 }).collect();
                    }
                }
                Kind::Showdown if leg + 1 >= LEGS => self.end = Some("lost".into()),
                _ => offer.cards = card_offer(&mut rng, place, leg),
            }
        }
        if rep.restarts > 0 {
            let r = rep.restarts as i32 * PER_RESTART;
            self.chassis -= r;
            lines.push(format!("RESTARTED {}x: -{r} CHASSIS", rep.restarts));
        }
        self.next = Next::default();
        if self.chassis <= 0 && self.end.is_none() {
            self.chassis = 0;
            self.end = Some("wrecked".into());
        }
        offer.lines = lines;
        let objectives: Vec<(String, bool)> = self.race_call(cat).map(|c| c.run.objectives.iter().map(|o| o.line()).zip(rep.met.iter().copied()).collect()).unwrap_or_default();
        if let Some(l) = self.path.last_mut() {
            l.place = (!rep.trial).then_some(s.place);
            l.field = Some(s.field);
            l.time = s.time;
            l.best_lap = s.best_lap;
            l.wrecked = s.wrecked;
            l.restarts = rep.restarts;
            l.chassis = [chassis0, self.chassis];
            l.purse = [purse0, self.purse];
            l.objectives = objectives;
            l.offered = offer.cards.iter().chain(&offer.parts).chain(&offer.karts).cloned().collect();
            l.note = offer.lines.join(", ");
        }
        self.offer = offer;
        self.stage = if self.end.is_some() { Stage::Over } else { Stage::Reward };
    }

    /// Three parts not owned: rare ones with chance `rare`.
    fn part_offer(&self, cat: &Catalogue, rng: &mut Rng, rare: f32) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for _ in 0..12 {
            if out.len() >= 3 {
                break;
            }
            let pool = cat.parts_of(if rng.chance(rare) { Rarity::Rare } else { Rarity::Common });
            if let Some(p) = rng.pick(&pool) {
                if !self.parts.contains(&p.name) && !out.contains(&p.name) {
                    out.push(p.name.clone());
                }
            }
        }
        out
    }

    /// Take a card of the offer into the deck.
    pub fn take_card(&mut self, i: usize) {
        if let Some(c) = self.offer.cards.get(i).cloned() {
            self.deck.push(c.clone());
            self.took(&c);
            self.done();
        }
    }

    /// Take a part of the offer into the crate; fitted at once where its
    /// slot is empty.
    pub fn take_part(&mut self, i: usize, cat: &Catalogue) {
        if let Some(p) = self.offer.parts.get(i).cloned() {
            self.add_part(&p, cat);
            self.took(&p);
            self.done();
        }
    }

    /// Into the offered kart, with every part.
    pub fn take_kart(&mut self, i: usize) {
        if let Some(k) = self.offer.karts.get(i).cloned() {
            self.kart = k.clone();
            self.took(&k);
            self.done();
        }
    }

    /// Upgrade deck card `i` (a gold time trial, or a garage).
    pub fn upgrade(&mut self, i: usize) {
        if let Some(c) = self.deck.get(i).cloned().filter(|c| upgradable(c)) {
            self.deck[i] = format!("{c}+");
            self.took(&format!("{c} -> {c}+"));
            self.done();
        }
    }

    /// Leave the offer.
    pub fn skip(&mut self) {
        self.done();
    }

    fn took(&mut self, what: &str) {
        if let Some(l) = self.path.last_mut() {
            l.took.push(what.to_string());
        }
    }

    fn note(&mut self, what: &str) {
        if let Some(l) = self.path.last_mut() {
            if !l.note.is_empty() {
                l.note.push_str(", ");
            }
            l.note.push_str(what);
            l.chassis[1] = self.chassis;
            l.purse[1] = self.purse;
        }
    }

    /// The node is finished with: back to the map, or the end.
    fn done(&mut self) {
        if let Some(l) = self.path.last_mut() {
            l.chassis[1] = self.chassis;
            l.purse[1] = self.purse;
        }
        self.offer = Offer::default();
        if self.chassis <= 0 && self.end.is_none() {
            self.chassis = 0;
            self.end = Some("wrecked".into());
        }
        if self.end.is_none() && self.next_nodes().is_empty() && self.row.is_some() {
            // Past the last showdown: only reached when it was won.
            self.end = Some("won".into());
        }
        self.stage = if self.end.is_some() { Stage::Over } else { Stage::Map };
    }

    pub fn add_part(&mut self, p: &str, cat: &Catalogue) {
        if !self.parts.iter().any(|q| q == p) {
            self.parts.push(p.to_string());
        }
        let Some(part) = cat.part(p) else { return };
        // A faulty part is bolted on over whatever is there.
        if part.rarity == Rarity::Fault {
            self.fitted.retain(|f| cat.part(f).is_none_or(|q| q.slot != part.slot));
            self.fitted.push(p.to_string());
        } else if !self.fitted.iter().any(|f| cat.part(f).is_some_and(|q| q.slot == part.slot)) {
            self.fitted.push(p.to_string());
        }
    }

    /// The part fitted in `slot`, if any.
    pub fn in_slot(&self, slot: &str, cat: &Catalogue) -> Option<String> {
        self.fitted.iter().find(|f| cat.part(f).is_some_and(|p| p.slot == slot)).cloned()
    }

    /// Fit part `p` in its slot, or take it off if it is fitted. A faulty
    /// part can't be taken off, nor covered. Whether anything changed.
    pub fn toggle_fit(&mut self, p: &str, cat: &Catalogue) -> bool {
        let Some(part) = cat.part(p) else { return false };
        if let Some(k) = self.fitted.iter().position(|f| f == p) {
            if part.rarity == Rarity::Fault {
                return false;
            }
            self.fitted.remove(k);
            return true;
        }
        if let Some(old) = self.in_slot(&part.slot, cat) {
            if cat.part(&old).is_some_and(|q| q.rarity == Rarity::Fault) {
                return false;
            }
            self.fitted.retain(|f| *f != old);
        }
        self.fitted.push(p.to_string());
        true
    }

    // ---- the garage ----

    pub fn garage_repair(&mut self) {
        if self.stage != Stage::Garage {
            return;
        }
        let was = self.chassis;
        self.chassis = (self.chassis + GARAGE_REPAIR).min(MAX_CHASSIS);
        self.note(&format!("REPAIRED +{}", self.chassis - was));
        self.done();
    }

    pub fn garage_upgrade(&mut self, i: usize) {
        if self.stage == Stage::Garage {
            self.upgrade(i);
        }
    }

    /// Scrap deck card `i`, or (past the deck) faulty part `i - deck`.
    pub fn garage_scrap(&mut self, i: usize, cat: &Catalogue) {
        if self.stage != Stage::Garage {
            return;
        }
        if self.scrap(i, cat) {
            self.done();
        }
    }

    /// What the garage can scrap: the deck, then the faulty parts.
    pub fn scrappable(&self, cat: &Catalogue) -> Vec<String> {
        let mut v = self.deck.clone();
        v.extend(self.parts.iter().filter(|p| cat.part(p).is_some_and(|q| q.rarity == Rarity::Fault)).cloned());
        v
    }

    fn scrap(&mut self, i: usize, cat: &Catalogue) -> bool {
        let list = self.scrappable(cat);
        let Some(what) = list.get(i).cloned() else { return false };
        if i < self.deck.len() {
            if self.deck.len() <= 4 {
                return false;
            }
            self.deck.remove(i);
        } else {
            self.parts.retain(|p| *p != what);
            self.fitted.retain(|p| *p != what);
        }
        self.note(&format!("SCRAPPED {}", what.to_uppercase()));
        true
    }

    // ---- the dealer ----

    fn stock_up(&self, cat: &Catalogue) -> Stock {
        let mut rng = self.rng(11);
        let leg = self.leg();
        let mut cards: Vec<(String, u32)> = Vec::new();
        for k in 0..3 {
            let pool: &[&str] = match k {
                0 => &COMMON,
                1 => &UNCOMMON,
                _ if rng.chance(0.4 + 0.15 * leg as f32) => &RARE,
                _ => &UNCOMMON,
            };
            if let Some(c) = rng.pick(pool) {
                if !cards.iter().any(|(n, _)| n == c) {
                    cards.push((c.to_string(), catalog::card_price(c)));
                }
            }
        }
        let parts = self.part_offer(cat, &mut rng, 0.3 + 0.1 * leg as f32).into_iter().take(2).map(|p| {
            let price = cat.part(&p).map_or(100, |q| q.price);
            (p, price)
        });
        Stock { cards, parts: parts.collect(), removed: false, repaired: false }
    }

    pub fn buy_card(&mut self, i: usize) -> bool {
        let Some((c, price)) = self.stock.cards.get(i).cloned() else { return false };
        if self.purse < price || self.stage != Stage::Dealer {
            return false;
        }
        self.purse -= price;
        self.deck.push(c.clone());
        self.stock.cards.remove(i);
        self.took(&c);
        self.note(&format!("BOUGHT {}", Card::title_of(&c)));
        true
    }

    pub fn buy_part(&mut self, i: usize, cat: &Catalogue) -> bool {
        let Some((p, price)) = self.stock.parts.get(i).cloned() else { return false };
        if self.purse < price || self.stage != Stage::Dealer {
            return false;
        }
        self.purse -= price;
        self.add_part(&p, cat);
        self.stock.parts.remove(i);
        self.took(&p);
        self.note(&format!("BOUGHT {}", cat.part(&p).map_or(p.to_uppercase(), |q| q.title.clone())));
        true
    }

    /// Pay to have deck card or faulty part `i` taken away, once a visit.
    pub fn dealer_remove(&mut self, i: usize, cat: &Catalogue) -> bool {
        if self.stock.removed || self.purse < REMOVE_COST || self.stage != Stage::Dealer {
            return false;
        }
        if self.scrap(i, cat) {
            self.purse -= REMOVE_COST;
            self.stock.removed = true;
            return true;
        }
        false
    }

    pub fn dealer_repair(&mut self) -> bool {
        if self.stock.repaired || self.purse < DEALER_REPAIR_COST || self.chassis >= MAX_CHASSIS || self.stage != Stage::Dealer {
            return false;
        }
        self.purse -= DEALER_REPAIR_COST;
        self.chassis = (self.chassis + DEALER_REPAIR).min(MAX_CHASSIS);
        self.stock.repaired = true;
        self.note(&format!("REPAIRED +{DEALER_REPAIR}"));
        true
    }

    pub fn leave(&mut self) {
        if matches!(self.stage, Stage::Dealer | Stage::Garage) {
            self.done();
        }
    }

    // ---- the roadside ----

    /// Choice `i` of the scene stood at. Returns what came of it.
    pub fn roadside(&mut self, i: usize, cat: &Catalogue) -> Vec<String> {
        if self.stage != Stage::Roadside {
            return Vec::new();
        }
        let Some(scene) = self.current().and_then(|n| n.event.as_deref()).and_then(|e| cat.scene(e)).cloned() else {
            self.done();
            return Vec::new();
        };
        let Some(choice) = scene.choices.get(i).cloned() else { return Vec::new() };
        if self.purse < choice.cost {
            return Vec::new();
        }
        self.purse -= choice.cost;
        let mut rng = self.rng(13 + i as u32);
        let mut said = Vec::new();
        for e in &choice.effects {
            self.effect(e, cat, &mut rng, &mut said);
        }
        self.took(&choice.label);
        let note = if said.is_empty() { choice.label.clone() } else { said.join(", ") };
        self.note(&note);
        self.done();
        said
    }

    fn effect(&mut self, e: &Effect, cat: &Catalogue, rng: &mut Rng, said: &mut Vec<String>) {
        match e {
            Effect::Purse { amount } => {
                self.purse = (self.purse as i32 + amount).max(0) as u32;
                said.push(format!("{amount:+} PURSE"));
            }
            Effect::Chassis { amount } => {
                self.chassis = (self.chassis + amount).min(MAX_CHASSIS);
                said.push(format!("{amount:+} CHASSIS"));
            }
            Effect::Card { name, rare } => {
                let c = name.clone().or_else(|| rng.pick(if *rare { &UNCOMMON[..] } else { &COMMON[..] }).map(|s| s.to_string()));
                if let Some(c) = c {
                    said.push(format!("{} INTO THE DECK", Card::title_of(&c)));
                    self.deck.push(c);
                }
            }
            Effect::RemoveCard => {
                let ok: Vec<usize> = (0..self.deck.len()).filter(|&i| !is_fault(&self.deck[i])).collect();
                if self.deck.len() > 4 {
                    if let Some(&i) = rng.pick(&ok) {
                        said.push(format!("LOST A {}", Card::title_of(&self.deck[i])));
                        self.deck.remove(i);
                    }
                }
            }
            Effect::RemoveFaults => {
                let before = self.deck.len();
                self.deck.retain(|c| !is_fault(c));
                if self.deck.len() < before {
                    said.push("FAULTS CLEARED".into());
                }
            }
            Effect::Upgrade => {
                let ok: Vec<usize> = (0..self.deck.len()).filter(|&i| upgradable(&self.deck[i])).collect();
                if let Some(&i) = rng.pick(&ok) {
                    let c = self.deck[i].clone();
                    said.push(format!("{} UPGRADED", Card::title_of(&c)));
                    self.deck[i] = format!("{c}+");
                }
            }
            Effect::Part { name, rarity } => {
                let p = name.clone().or_else(|| {
                    let pool: Vec<&catalog::Part> = cat.parts_of(rarity.unwrap_or(Rarity::Common)).into_iter().filter(|p| !self.parts.contains(&p.name)).collect();
                    rng.pick(&pool).map(|p| p.name.clone())
                });
                if let Some(p) = p {
                    said.push(format!("{} INTO THE CRATE", cat.part(&p).map_or(p.to_uppercase(), |q| q.title.clone())));
                    self.add_part(&p, cat);
                }
            }
            Effect::DoublePurse => {
                self.next.double = true;
                said.push("NEXT RACE PAYS DOUBLE".into());
            }
            Effect::NightFog => {
                self.next.night_fog = true;
                self.next.double = true;
                said.push("NEXT RACE AT NIGHT IN FOG, FOR DOUBLE".into());
            }
            Effect::Bet { stake, chassis } => {
                self.next.bet = Some((*stake, *chassis));
                said.push(format!("BET: WIN THE NEXT RACE FOR +{stake}"));
            }
            Effect::Kart => {
                let others: Vec<&str> = crate::race::KARTS.iter().map(|k| k.0).filter(|k| *k != self.kart).collect();
                if let Some(k) = rng.pick(&others) {
                    self.kart = k.to_string();
                    said.push(format!("INTO THE {}", kart_title(k)));
                }
            }
            Effect::Chance { p, then, otherwise } => {
                let list = if rng.chance(*p) { then } else { otherwise };
                for e in list {
                    self.effect(e, cat, rng, said);
                }
            }
        }
    }

    /// Give up the run.
    pub fn abandon(&mut self) {
        self.end = Some("abandoned".into());
        self.stage = Stage::Over;
    }
}

/// Three cards for a race's place: rarer for a better place, and a little
/// rarer each leg.
fn card_offer(rng: &mut Rng, place: usize, leg: usize) -> Vec<String> {
    let (rare, uncommon) = match place {
        1 => (0.25, 0.45),
        2 | 3 => (0.12, 0.4),
        _ => (0.05, 0.25),
    };
    let rare = rare + 0.05 * leg as f32;
    let mut out: Vec<String> = Vec::new();
    for _ in 0..20 {
        if out.len() >= 3 {
            break;
        }
        let roll = rng.next() as f32 / u32::MAX as f32;
        let pool: &[&str] = if roll < rare {
            &RARE
        } else if roll < rare + uncommon {
            &UNCOMMON
        } else {
            &COMMON
        };
        if let Some(c) = rng.pick(pool) {
            if !out.iter().any(|o| o == c) {
                out.push(c.to_string());
            }
        }
    }
    out
}

pub fn is_fault(card: &str) -> bool {
    Card::named(card).is_some_and(|c| c.fault.is_some())
}

/// A card that can still be upgraded: a plain item.
pub fn upgradable(card: &str) -> bool {
    Card::named(card).is_some_and(|c| c.fault.is_none() && !c.plus)
}

pub fn kart_title(kart: &str) -> String {
    crate::race::KARTS.iter().find(|k| k.0 == kart).map_or_else(|| kart.to_uppercase(), |k| k.1.to_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mission::Summary;

    fn cat() -> Catalogue {
        Catalogue::load(Path::new(env!("CARGO_MANIFEST_DIR")))
    }

    fn report(place: usize, met: Vec<bool>) -> RunReport {
        RunReport { summary: Summary { place, field: 6, finished: true, time: Some(140.0), best_lap: Some(45.0), ..Summary::default() }, met, restarts: 0, trial: false }
    }

    /// A run played by always taking the first road and racing to the cut
    /// gets through all twelve rows and is won.
    #[test]
    fn a_run_goes_from_the_first_row_to_the_end() {
        let cat = cat();
        let mut run = Run::new(9, "bot_racer", "Medium", &cat);
        let mut rows = 0;
        while run.end.is_none() {
            let next = run.next_nodes();
            assert!(!next.is_empty(), "no road on from row {:?}", run.row);
            run.enter(next[0], &cat);
            rows += 1;
            match run.stage {
                Stage::Pit => {
                    let call = run.race_call(&cat).expect("a raced node with no race");
                    assert!(!call.world.is_empty());
                    run.go();
                    let met = call.run.objectives.iter().map(|_| true).collect();
                    let mut r = report(1, met);
                    r.trial = call.trial;
                    run.report(&r, &cat);
                    if run.stage == Stage::Reward {
                        if !run.offer.cards.is_empty() {
                            run.take_card(0);
                        } else if !run.offer.parts.is_empty() {
                            run.take_part(0, &cat);
                        } else if run.offer.upgrade {
                            let i = run.deck.iter().position(|c| upgradable(c)).unwrap();
                            run.upgrade(i);
                        } else {
                            run.skip();
                        }
                    }
                }
                Stage::Garage => run.garage_repair(),
                Stage::Dealer => run.leave(),
                Stage::Roadside => {
                    run.roadside(0, &cat);
                }
                s => panic!("entered a node onto {s:?}"),
            }
            assert!(rows <= map::ROWS);
        }
        assert_eq!(run.end.as_deref(), Some("won"));
        assert_eq!(rows, map::ROWS);
        let log = run.to_log();
        assert_eq!(log.path.len(), map::ROWS);
    }

    #[test]
    fn missing_the_cut_costs_chassis_and_enough_of_it_ends_the_run() {
        let cat = cat();
        let mut run = Run::new(3, "bot_racer", "Medium", &cat);
        run.enter(0, &cat);
        assert_eq!(run.stage, Stage::Pit);
        run.go();
        let cut = run.current().unwrap().cut;
        run.report(&report(cut + 2, vec![false]), &cat);
        assert_eq!(run.chassis, START_CHASSIS - 2 * PER_PLACE);
        run.chassis = 5;
        run.skip();
        let j = run.next_nodes()[0];
        run.enter(j, &cat);
        if run.stage == Stage::Pit {
            run.go();
            run.report(&report(6, vec![false]), &cat);
            assert_eq!(run.end.as_deref(), Some("wrecked"));
            assert_eq!(run.stage, Stage::Over);
        }
    }

    #[test]
    fn a_faulty_part_cannot_be_taken_off_in_the_pit() {
        let cat = cat();
        let mut run = Run::new(1, "bot_racer", "Medium", &cat);
        let fault = cat.parts_of(Rarity::Fault).first().map(|p| p.name.clone()).expect("no faulty parts in the library");
        run.add_part(&fault, &cat);
        assert!(run.fitted.contains(&fault));
        assert!(!run.toggle_fit(&fault, &cat));
    }

    #[test]
    fn a_saved_run_reads_back_the_same() {
        let cat = cat();
        let run = Run::new(77, "bot_screen", "Hard", &cat);
        let t = serde_json::to_string(&run).unwrap();
        let back: Run = serde_json::from_str(&t).unwrap();
        assert_eq!(back.map, run.map);
        assert_eq!(back.deck, run.deck);
    }
}
