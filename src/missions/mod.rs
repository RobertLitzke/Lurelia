//! MISSIONS, from the title (notes/MISSIONS.md): KART (the kart adventure,
//! the kart challenges and past runs) and ARENA (the arena challenges).
//! Photography's board is the camera's logbook, in the world.
//!
//! The whole of it is one screen, `Screen::Missions`, whose page and state
//! are kept here in `Ui`; every line is a `Choice::Mission` carrying a
//! kind and an index (`code`). The rules of a run are in src/adventure,
//! the ladders in ladder.rs, and the drawing in draw.rs.
//!
//! A run's race is loaded like any other world with the run on the launch
//! (`Chosen::run`); when it is over the race says so (`Outcome::Run`), the
//! world is saved and dropped, and the run takes the report back here
//! over the title pictures.

mod draw;
pub mod ladder;

use crate::adventure::{self, catalog::Catalogue, log::RunLog, map::Kind as map_kind, Run, Stage};
use crate::launch::Chosen;
use crate::menu::{Choice, Item};
use crate::race::RunReport;
use crate::{Back, Running, Screen};
use ladder::{Ladder, Progress, Task};
use std::time::Instant;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Home,
    Kart,
    /// The adventure's start: a new run's driver and class, or the run
    /// standing.
    Start,
    /// The run, at whatever its stage is.
    Run,
    Past,
    PastRun(usize),
    Challenges(Ladder),
}

/// A list opened from a run's page: the cards to upgrade, the cards and
/// faulty parts to scrap or pay to have taken, the deck and crate to look at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub {
    Upgrade,
    Scrap,
    Remove,
    Deck,
}

/// What a race being run is for.
#[derive(Clone, Debug, PartialEq)]
pub enum Racing {
    Adventure,
    Challenge(Ladder, String),
}

#[derive(Default)]
pub struct Ui {
    pub page: Page,
    pub sub: Option<Sub>,
    pub run: Option<Run>,
    /// The driver and class a new run would start with.
    driver: usize,
    class: usize,
    logs: Vec<RunLog>,
    /// What the last thing done came to, said over the page.
    said: Vec<String>,
    /// The race out on the course, if it is one of these.
    pub racing: Option<Racing>,
    progress: Progress,
    trophies: crate::cup::Trophies,
    /// ABANDON RUN was pressed once.
    abandon: bool,
    /// Since the run's time was last counted.
    since: Option<Instant>,
    /// MISSIONS has been opened this session.
    opened: bool,
    /// The run map's nodes as last drawn: each one's rectangle, its row and
    /// node.
    pub(crate) map_hits: std::cell::RefCell<Vec<([f32; 4], (usize, usize))>>,
    /// The map node under the mouse.
    pub(crate) hover: Option<(usize, usize)>,
}

// The kinds of line, in the high byte of `Choice::Mission`.
const NAV: u8 = 1;
const DRIVER: u8 = 2;
const CLASS: u8 = 3;
const NEW_RUN: u8 = 4;
const RESUME: u8 = 5;
const ABANDON: u8 = 6;
const NODE: u8 = 7;
const GO: u8 = 8;
const FIT: u8 = 9;
const CARD: u8 = 10;
const PART: u8 = 11;
const KART: u8 = 12;
const UPGRADE: u8 = 13;
const SKIP: u8 = 14;
const REPAIR: u8 = 15;
const SUB: u8 = 16;
const SCRAP: u8 = 17;
const BUY_CARD: u8 = 18;
const BUY_PART: u8 = 19;
const DEALER_REPAIR: u8 = 20;
const LEAVE: u8 = 21;
const ROADSIDE: u8 = 22;
const DONE: u8 = 23;
const PAST: u8 = 24;
const CHALLENGE: u8 = 25;
const BACK: u8 = 26;
const SHELVE: u8 = 27;
const REMOVE: u8 = 28;
const NOTHING: u8 = 29;

// NAV's pages.
const TO_KART: u8 = 1;
const TO_START: u8 = 2;
const TO_PAST: u8 = 3;
const TO_KART_LADDER: u8 = 4;
const TO_ARENA_LADDER: u8 = 5;

impl Ui {
    /// The map node drawn under `x, y`, if a map is up.
    fn node_at(&self, x: f32, y: f32) -> Option<(usize, usize)> {
        self.map_hits.borrow().iter().find(|(r, _)| x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3]).map(|(_, n)| *n)
    }

    /// Whether node `n` is one the run can take next, from its map.
    fn open_node(&self, n: (usize, usize)) -> bool {
        self.page == Page::Run && self.sub.is_none() && self.run.as_ref().is_some_and(|r| r.stage == Stage::Map && r.next_row() == n.0 && r.next_nodes().contains(&n.1))
    }
}

fn code(kind: u8, i: usize) -> Choice {
    Choice::Mission(((kind as u16) << 8) | (i.min(255) as u16))
}

/// A `Choice::Mission`'s kind and index.
pub fn decode(c: Choice) -> Option<(u8, usize)> {
    match c {
        Choice::Mission(v) => Some(((v >> 8) as u8, (v & 0xff) as usize)),
        _ => None,
    }
}

fn line(label: &str, kind: u8, i: usize) -> Item {
    Item::new(label, code(kind, i))
}

fn noted(label: &str, note: String, kind: u8, i: usize) -> Item {
    Item { note: Some(note), ..line(label, kind, i) }
}

fn button(label: &str, kind: u8, i: usize) -> Item {
    Item { button: true, ..line(label, kind, i) }
}

fn dim(mut it: Item, d: bool) -> Item {
    it.dim = d;
    it
}

fn cat() -> &'static Catalogue {
    Catalogue::get()
}

fn part_title(p: &str) -> String {
    cat().part(p).map_or_else(|| p.to_uppercase(), |q| q.title.clone())
}

fn driver_list() -> &'static [(&'static str, &'static str)] {
    crate::launch::drivers()
}

fn date(secs: u64) -> String {
    // Days since 1970 to a calendar date (the civil-from-days algorithm).
    let z = (secs / 86400) as i64 + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y}-{m:02}-{d:02}")
}

impl Ui {
    pub fn items(&self) -> Vec<Item> {
        let mut v: Vec<Item> = Vec::new();
        match self.page {
            Page::Home => {
                v.push(noted("KART", "ADVENTURE, CHALLENGES, PAST RUNS".into(), NAV, TO_KART as usize));
                let arena = ladder::get(Ladder::Arena);
                let met = arena.iter().filter(|c| c.met(&self.progress, &self.trophies)).count();
                v.push(noted("ARENA", format!("{met} OF {} CHALLENGES", arena.len()), NAV, TO_ARENA_LADDER as usize));
                v.push(dim(noted("PHOTOGRAPHY", "THE BOARD IS IN THE CAMERA'S LOGBOOK".into(), NOTHING, 0), true));
                v.push(button("BACK", BACK, 0));
            }
            Page::Kart => {
                let note = match &self.run {
                    Some(r) => format!("ROW {} OF {}, {} CHASSIS", r.next_row().min(adventure::map::ROWS), adventure::map::ROWS, r.chassis),
                    None => "A NEW RUN".into(),
                };
                v.push(noted("KART ADVENTURE", note, NAV, TO_START as usize));
                let kart = ladder::get(Ladder::Kart);
                let met = kart.iter().filter(|c| c.met(&self.progress, &self.trophies)).count();
                v.push(noted("CHALLENGES", format!("{met} OF {} MET", kart.len()), NAV, TO_KART_LADDER as usize));
                let won = self.logs.iter().filter(|l| l.end == "won").count();
                v.push(noted("PAST RUNS", format!("{} RUNS, {won} WON", self.logs.len()), NAV, TO_PAST as usize));
                v.push(button("BACK", BACK, 0));
            }
            Page::Start => match &self.run {
                Some(_) => {
                    v.push(line("CONTINUE RUN", RESUME, 0));
                    v.push(line(if self.abandon { "ABANDON RUN: AGAIN TO CONFIRM" } else { "ABANDON RUN" }, ABANDON, 0));
                    v.push(button("BACK", BACK, 0));
                }
                None => {
                    let d = driver_list().get(self.driver).map_or("RACER", |d| d.1);
                    v.push(Item { value: Some(d.to_uppercase()), ..line("DRIVER", DRIVER, 0) });
                    let c = crate::race::LEVELS.get(self.class).copied().unwrap_or("Medium");
                    v.push(Item { value: Some(c.to_uppercase()), ..line("CLASS", CLASS, 0) });
                    v.push(button("START RUN", NEW_RUN, 0));
                    v.push(button("BACK", BACK, 0));
                }
            },
            Page::Run => self.run_items(&mut v),
            Page::Past => {
                for (i, l) in self.logs.iter().enumerate().take(200) {
                    let d = driver_list().iter().find(|d| d.0 == l.driver).map_or(l.driver.as_str(), |d| d.1);
                    v.push(noted(&format!("{}  {}", l.end.to_uppercase(), d.to_uppercase()), format!("{}, {} OF {} ROWS, {:.0} MIN", date(l.started), l.rows, adventure::map::ROWS, l.minutes), PAST, i));
                }
                v.push(button("BACK", BACK, 0));
            }
            Page::PastRun(_) => v.push(button("BACK", BACK, 0)),
            Page::Challenges(l) => {
                let all = ladder::get(l);
                for (i, c) in all.iter().enumerate() {
                    let met = c.met(&self.progress, &self.trophies);
                    let open = c.open(all, &self.progress, &self.trophies);
                    let note = if met {
                        "MET"
                    } else if open {
                        ""
                    } else {
                        "LOCKED"
                    };
                    let mut it = line(&c.title, CHALLENGE, i);
                    if !note.is_empty() {
                        it.note = Some(note.into());
                    }
                    v.push(dim(it, !open));
                }
                v.push(button("BACK", BACK, 0));
            }
        }
        v
    }

    fn run_items(&self, v: &mut Vec<Item>) {
        let Some(run) = &self.run else {
            v.push(button("BACK", BACK, 0));
            return;
        };
        let cat = cat();
        if self.sub == Some(Sub::Deck) {
            v.push(button("BACK", BACK, 0));
            return;
        }
        match (run.stage, self.sub) {
            (_, Some(Sub::Upgrade)) => {
                for (i, c) in run.deck.iter().enumerate() {
                    if adventure::upgradable(c) {
                        v.push(line(&format!("{} -> {}+", crate::race::Card::title_of(c), crate::race::Card::title_of(c)), UPGRADE, i));
                    }
                }
                v.push(button("BACK", BACK, 0));
            }
            (_, Some(s @ (Sub::Scrap | Sub::Remove))) => {
                let kind = if s == Sub::Scrap { SCRAP } else { REMOVE };
                for (i, c) in run.scrappable(cat).iter().enumerate() {
                    let label = if i < run.deck.len() { crate::race::Card::title_of(c) } else { format!("{} (PART)", part_title(c)) };
                    v.push(dim(line(&label, kind, i), i < run.deck.len() && run.deck.len() <= 4));
                }
                v.push(button("BACK", BACK, 0));
            }
            (Stage::Map, _) => {
                let r = run.next_row();
                for j in run.next_nodes() {
                    if let Some(n) = run.map.node(r, j) {
                        let name = run.node_title(n, cat);
                        let label = if name == n.kind.title() { name } else { format!("{}  {name}", n.kind.title()) };
                        let mut it = line(&label, NODE, j);
                        let c = n.conditions();
                        if !c.is_empty() {
                            it.note = Some(c.join(", "));
                        }
                        v.push(it);
                    }
                }
                v.push(button("DECK AND CRATE", SUB, Sub::Deck as usize));
                v.push(button("SAVE AND LEAVE", SHELVE, 0));
            }
            (Stage::Pit | Stage::Racing, _) => {
                for (i, p) in run.parts.iter().enumerate() {
                    let fitted = run.fitted.contains(p);
                    let fault = cat.part(p).is_some_and(|q| q.rarity == adventure::catalog::Rarity::Fault);
                    let slot = cat.part(p).map_or(String::new(), |q| q.slot.to_uppercase());
                    let note = match (fitted, fault) {
                        (true, true) => format!("{slot}, STUCK ON"),
                        (true, false) => format!("{slot}, FITTED"),
                        _ => format!("{slot}, IN THE CRATE"),
                    };
                    v.push(noted(&part_title(p), note, FIT, i));
                }
                v.push(button("RACE", GO, 0));
                v.push(button("DECK AND CRATE", SUB, Sub::Deck as usize));
            }
            (Stage::Reward, _) => {
                let o = &run.offer;
                for (i, c) in o.cards.iter().enumerate() {
                    v.push(noted(&format!("TAKE {}", crate::race::Card::title_of(c)), "A CARD".into(), CARD, i));
                }
                for (i, p) in o.parts.iter().enumerate() {
                    let slot = cat.part(p).map_or(String::new(), |q| q.slot.to_uppercase());
                    v.push(noted(&format!("TAKE {}", part_title(p)), format!("A PART, {slot}"), PART, i));
                }
                for (i, k) in o.karts.iter().enumerate() {
                    v.push(noted(&format!("TAKE THE {}", adventure::kart_title(k)), "PARTS MOVE ACROSS".into(), KART, i));
                }
                if o.upgrade {
                    for (i, c) in run.deck.iter().enumerate() {
                        if adventure::upgradable(c) {
                            v.push(line(&format!("UPGRADE {}", crate::race::Card::title_of(c)), UPGRADE, i));
                        }
                    }
                }
                v.push(button("SKIP", SKIP, 0));
            }
            (Stage::Garage, _) => {
                v.push(dim(noted("REPAIR", format!("+{} CHASSIS", adventure::GARAGE_REPAIR), REPAIR, 0), run.chassis >= adventure::MAX_CHASSIS));
                v.push(dim(line("UPGRADE A CARD", SUB, Sub::Upgrade as usize), !run.deck.iter().any(|c| adventure::upgradable(c))));
                v.push(line("SCRAP A CARD OR A FAULTY PART", SUB, Sub::Scrap as usize));
                v.push(button("LEAVE", LEAVE, 0));
            }
            (Stage::Dealer, _) => {
                let s = &run.stock;
                for (i, (c, price)) in s.cards.iter().enumerate() {
                    v.push(dim(noted(&crate::race::Card::title_of(c), format!("{price}"), BUY_CARD, i), run.purse < *price));
                }
                for (i, (p, price)) in s.parts.iter().enumerate() {
                    v.push(dim(noted(&part_title(p), format!("{price}"), BUY_PART, i), run.purse < *price));
                }
                v.push(dim(noted("TAKE A CARD AWAY", format!("{}", adventure::REMOVE_COST), SUB, Sub::Remove as usize), s.removed || run.purse < adventure::REMOVE_COST));
                v.push(dim(
                    noted("REPAIR", format!("+{} FOR {}", adventure::DEALER_REPAIR, adventure::DEALER_REPAIR_COST), DEALER_REPAIR, 0),
                    s.repaired || run.purse < adventure::DEALER_REPAIR_COST || run.chassis >= adventure::MAX_CHASSIS,
                ));
                v.push(button("LEAVE", LEAVE, 0));
            }
            (Stage::Roadside, _) => {
                if let Some(scene) = run.current().and_then(|n| n.event.as_deref()).and_then(|e| cat.scene(e)) {
                    for (i, c) in scene.choices.iter().enumerate() {
                        let mut it = line(&c.label, ROADSIDE, i);
                        if c.cost > 0 {
                            it.note = Some(format!("{}", c.cost));
                        }
                        v.push(dim(it, run.purse < c.cost));
                    }
                } else {
                    v.push(line("DRIVE ON", ROADSIDE, 0));
                }
            }
            (Stage::Over, _) => v.push(button("DONE", DONE, 0)),
        }
    }

    /// The run's time, counted up to now.
    fn count_time(&mut self) {
        if let (Some(r), Some(t)) = (self.run.as_mut(), self.since) {
            r.played_s += t.elapsed().as_secs_f32();
        }
        self.since = Some(Instant::now());
    }

    fn save_run(&mut self, save_dir: &std::path::Path) {
        self.count_time();
        // A run that is over is kept until DONE, so its end can be read;
        // the log is written then.
        if let Some(r) = &self.run {
            r.save(save_dir);
        }
    }
}

/// A race launch: `world` played as a race or a time trial, with the
/// run's settings on it.
#[allow(clippy::too_many_arguments)]
fn race_chosen(world: &str, trial: bool, class: &str, kart: Option<String>, driver: Option<String>, laps: Option<u32>, rivals: Option<u32>, hour: Option<&str>, sky: Option<String>, season: Option<String>, mirror: bool, run: crate::race::RunRace) -> Chosen {
    let mut c = Chosen::for_world(world);
    if let Some(g) = crate::games::get(if trial { crate::racemenu::TRIAL } else { crate::racemenu::GAME }) {
        c.set_game(g);
    }
    c.difficulty = class.to_string();
    c.kart = kart;
    c.driver = driver;
    c.laps = laps;
    c.rivals = if trial { None } else { rivals };
    c.ghost = "off".into();
    if let Some(h) = hour {
        c.hour = crate::world::clock::PRESETS.iter().find(|p| p.1.eq_ignore_ascii_case(h)).map(|p| p.0);
        c.day_night = false;
    }
    if sky.is_some() {
        c.sky = sky;
        c.weather = false;
    }
    if season.is_some() {
        c.season = season;
    }
    c.mirror = mirror;
    c.run = Some(run);
    c
}

impl Running {
    /// MISSIONS from the title.
    pub(crate) fn open_missions(&mut self, args: &crate::Args) {
        let ui = &mut self.missions;
        if !ui.opened {
            // A new run starts at Medium until another class is picked.
            ui.class = crate::race::LEVELS.iter().position(|l| *l == "Medium").unwrap_or(0);
            ui.opened = true;
        }
        ui.progress = Progress::load(&args.save_dir);
        ui.trophies = crate::cup::Trophies::load(&args.save_dir);
        ui.logs = adventure::log::all(&args.save_dir);
        ui.page = Page::Home;
        ui.sub = None;
        self.set_screen(Screen::Missions { back: Back::Title });
        self.menu.at = 0;
        self.menu.top = 0;
    }

    fn mission_page(&mut self, page: Page) {
        self.missions.page = page;
        self.missions.sub = None;
        self.missions.abandon = false;
        let back = self.back_from();
        self.set_screen(Screen::Missions { back });
        self.menu.at = 0;
        self.menu.top = 0;
    }

    /// Onto the run's page, with the run read from the save if it isn't
    /// held yet. A run left out on the course (the game shut, or MAIN MENU
    /// mid-race) is back in the pit, a restart's chassis down.
    fn open_run(&mut self, args: &crate::Args) {
        let ui = &mut self.missions;
        if ui.run.is_none() {
            ui.run = Run::load(&args.save_dir);
        }
        if ui.racing == Some(Racing::Adventure) && self.game.is_none() {
            ui.racing = None;
        }
        if let Some(r) = ui.run.as_mut() {
            if r.stage == Stage::Racing && ui.racing.is_none() {
                r.chassis -= adventure::PER_RESTART;
                r.stage = Stage::Pit;
                ui.said = vec![format!("THE RACE WAS LEFT: -{} CHASSIS", adventure::PER_RESTART)];
                if r.chassis <= 0 {
                    r.chassis = 0;
                    r.end = Some("wrecked".into());
                    r.stage = Stage::Over;
                }
            }
        }
        ui.since = Some(Instant::now());
        self.mission_page(Page::Run);
    }

    /// A line of the missions screen, chosen (`dir` 0) or stepped.
    pub(crate) fn mission_choice(&mut self, args: &crate::Args, c: Choice, dir: i32) {
        let Some((kind, i)) = decode(c) else { return };
        // Left and right only step the lines with a value.
        if dir != 0 && !matches!(kind, DRIVER | CLASS) {
            return;
        }
        let cat = cat();
        let save = args.save_dir.clone();
        let ui = &mut self.missions;
        let mut said: Option<Vec<String>> = None;
        match kind {
            NAV => match i as u8 {
                TO_KART => {
                    if ui.run.is_none() {
                        ui.run = Run::load(&save);
                    }
                    self.mission_page(Page::Kart);
                }
                TO_START => {
                    if ui.run.is_none() {
                        ui.run = Run::load(&save);
                    }
                    self.mission_page(Page::Start);
                }
                TO_PAST => {
                    ui.logs = adventure::log::all(&save);
                    self.mission_page(Page::Past);
                }
                TO_KART_LADDER => self.mission_page(Page::Challenges(Ladder::Kart)),
                TO_ARENA_LADDER => self.mission_page(Page::Challenges(Ladder::Arena)),
                _ => {}
            },
            DRIVER => {
                let n = driver_list().len().max(1);
                ui.driver = (ui.driver as i32 + if dir < 0 { -1 } else { 1 }).rem_euclid(n as i32) as usize;
            }
            CLASS => {
                let n = crate::race::LEVELS.len();
                ui.class = (ui.class as i32 + if dir < 0 { -1 } else { 1 }).rem_euclid(n as i32) as usize;
            }
            NEW_RUN => {
                let driver = driver_list().get(ui.driver).map_or("bot_racer", |d| d.0);
                let class = crate::race::LEVELS.get(ui.class).copied().unwrap_or("Medium");
                let seed = (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos()) & 0xffff_ffff) as u32;
                ui.run = Some(Run::new(seed, driver, class, cat));
                ui.said.clear();
                ui.save_run(&save);
                self.open_run(args);
            }
            RESUME => self.open_run(args),
            ABANDON => {
                if ui.abandon {
                    if let Some(mut r) = ui.run.take() {
                        r.abandon();
                        r.close(&save);
                    }
                    ui.logs = adventure::log::all(&save);
                    self.mission_page(Page::Kart);
                } else {
                    ui.abandon = true;
                }
            }
            NODE => {
                if let Some(r) = ui.run.as_mut() {
                    r.enter(i, cat);
                    ui.said.clear();
                }
                ui.save_run(&save);
                self.menu.at = 0;
            }
            GO => return self.mission_race(args),
            FIT => {
                if let Some(r) = ui.run.as_mut() {
                    if let Some(p) = r.parts.get(i).cloned() {
                        if !r.toggle_fit(&p, cat) {
                            said = Some(vec![format!("{} IS STUCK ON", part_title(&p))]);
                        }
                    }
                }
                ui.save_run(&save);
            }
            CARD | PART | KART | UPGRADE | SKIP => {
                if let Some(r) = ui.run.as_mut() {
                    match kind {
                        CARD => r.take_card(i),
                        PART => r.take_part(i, cat),
                        KART => r.take_kart(i),
                        UPGRADE if r.stage == Stage::Garage => r.garage_upgrade(i),
                        UPGRADE => r.upgrade(i),
                        _ => r.skip(),
                    }
                }
                ui.sub = None;
                ui.save_run(&save);
                self.menu.at = 0;
            }
            REPAIR => {
                if let Some(r) = ui.run.as_mut() {
                    r.garage_repair();
                }
                ui.save_run(&save);
                self.menu.at = 0;
            }
            SUB => {
                ui.sub = match i {
                    x if x == Sub::Upgrade as usize => Some(Sub::Upgrade),
                    x if x == Sub::Scrap as usize => Some(Sub::Scrap),
                    x if x == Sub::Remove as usize => Some(Sub::Remove),
                    _ => Some(Sub::Deck),
                };
                if ui.sub == Some(Sub::Remove) && ui.run.as_ref().is_some_and(|r| r.stock.removed || r.purse < adventure::REMOVE_COST) {
                    ui.sub = None;
                    return;
                }
                self.menu.at = 0;
                self.menu.top = 0;
            }
            SCRAP | REMOVE => {
                if let Some(r) = ui.run.as_mut() {
                    if kind == SCRAP {
                        r.garage_scrap(i, cat);
                    } else if !r.dealer_remove(i, cat) {
                        said = Some(vec!["THE DECK CAN'T GO UNDER FOUR CARDS".into()]);
                    }
                }
                ui.sub = None;
                ui.save_run(&save);
                self.menu.at = 0;
            }
            BUY_CARD | BUY_PART | DEALER_REPAIR => {
                if let Some(r) = ui.run.as_mut() {
                    let ok = match kind {
                        BUY_CARD => r.buy_card(i),
                        BUY_PART => r.buy_part(i, cat),
                        _ => r.dealer_repair(),
                    };
                    if !ok {
                        said = Some(vec!["NOT ENOUGH PURSE".into()]);
                    }
                }
                ui.save_run(&save);
            }
            LEAVE => {
                if let Some(r) = ui.run.as_mut() {
                    r.leave();
                }
                ui.save_run(&save);
                self.menu.at = 0;
            }
            ROADSIDE => {
                if let Some(r) = ui.run.as_mut() {
                    let out = r.roadside(i, cat);
                    said = Some(out);
                }
                ui.save_run(&save);
                self.menu.at = 0;
            }
            DONE => {
                if let Some(r) = ui.run.take() {
                    r.close(&save);
                }
                ui.logs = adventure::log::all(&save);
                ui.said.clear();
                self.mission_page(Page::Past);
                // The run just closed is the newest.
                self.menu.at = 0;
            }
            PAST => self.mission_page(Page::PastRun(i)),
            CHALLENGE => return self.mission_challenge(args, i),
            SHELVE => {
                ui.save_run(&save);
                self.mission_page(Page::Kart);
            }
            BACK => self.mission_back(),
            _ => {}
        }
        if let Some(s) = said {
            self.missions.said = s;
        }
    }

    /// Esc on the missions screen: a list onto its page, a page onto the
    /// one it opened from, the first page onto the title.
    pub(crate) fn mission_back(&mut self) {
        let ui = &mut self.missions;
        if ui.sub.is_some() {
            ui.sub = None;
            self.menu.at = 0;
            return;
        }
        let to = match ui.page {
            Page::Home => {
                self.set_screen(Screen::Title);
                self.menu.at = 0;
                return;
            }
            Page::Kart | Page::Challenges(Ladder::Arena) => Page::Home,
            Page::Start | Page::Past | Page::Challenges(Ladder::Kart) => Page::Kart,
            Page::Run => {
                ui.count_time();
                Page::Kart
            }
            Page::PastRun(_) => Page::Past,
        };
        self.mission_page(to);
    }

    /// Out onto the course of the node stood on.
    fn mission_race(&mut self, args: &crate::Args) {
        let cat = cat();
        let ui = &mut self.missions;
        let Some(run) = ui.run.as_mut() else { return };
        let Some(call) = run.race_call(cat) else { return };
        run.go();
        let c = race_chosen(
            &call.world,
            call.trial,
            &run.class,
            Some(run.kart.clone()),
            Some(run.driver.clone()),
            call.laps,
            call.rivals,
            call.hour.as_deref(),
            call.sky.clone(),
            call.season.clone(),
            call.mirror,
            call.run,
        );
        ui.racing = Some(Racing::Adventure);
        ui.save_run(&args.save_dir);
        self.mission_load(args, c);
    }

    /// Load a mission's world without it becoming what CONTINUE opens.
    fn mission_load(&mut self, args: &crate::Args, c: Chosen) {
        let keep = self.prefs.last.clone();
        self.start_load(args, c, false);
        self.prefs.last = keep;
        self.save_prefs(args);
    }

    /// Challenge `i` of the ladder on screen, if it is open.
    fn mission_challenge(&mut self, args: &crate::Args, i: usize) {
        let Page::Challenges(l) = self.missions.page else { return };
        let all = ladder::get(l);
        let Some(ch) = all.get(i) else { return };
        if !ch.open(all, &self.missions.progress, &self.missions.trophies) {
            self.missions.said = vec!["LOCKED: MEET THE ONES BEFORE IT FIRST".into()];
            return;
        }
        let chosen = match &ch.task {
            Task::Race { course, objectives, class, kart, driver, rivals, laps, hour, sky, season, mirror, deck } => {
                let run = crate::race::RunRace {
                    title: ch.title.clone(),
                    objectives: objectives.clone(),
                    deck: deck.clone(),
                    seed: (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos()) & 0xffff_ffff) as u32,
                    ..crate::race::RunRace::default()
                };
                Some(race_chosen(
                    course,
                    false,
                    class.as_deref().unwrap_or("Medium"),
                    kart.clone(),
                    driver.clone(),
                    *laps,
                    *rivals,
                    hour.as_deref(),
                    sky.clone(),
                    season.clone(),
                    *mirror,
                    run,
                ))
            }
            Task::Cup { cup, class, .. } => crate::racemenu::cups().iter().find(|c| &c.name == cup).and_then(|card| crate::racemenu::cup_chosen(&self.prefs.last, card)).map(|mut c| {
                c.difficulty = class.clone();
                c
            }),
            Task::Arena { cup, mutators, .. } => Chosen::arena_cup(cup).map(|mut c| {
                c.mutators = mutators.clone();
                c
            }),
        };
        match chosen {
            Some(c) => {
                self.missions.racing = Some(Racing::Challenge(l, ch.id.clone()));
                self.missions.said.clear();
                self.mission_load(args, c);
            }
            None => self.missions.said = vec!["THAT COURSE OR MAP ISN'T BUILT".into()],
        }
    }

    /// A run's race is over: the world saved and dropped, and the report
    /// taken back to the run or the challenge.
    pub(crate) fn mission_race_done(&mut self, args: &crate::Args, rep: RunReport) {
        if let Some(mut g) = self.game.take() {
            g.save();
        }
        self.bench = None;
        let cat = cat();
        let ui = &mut self.missions;
        ui.progress = Progress::load(&args.save_dir);
        ui.trophies = crate::cup::Trophies::load(&args.save_dir);
        let page = match ui.racing.take() {
            Some(Racing::Challenge(l, id)) => {
                let all = rep.met.iter().all(|m| *m) && !rep.met.is_empty();
                if all {
                    ui.progress.note(&id, &args.save_dir);
                }
                ui.said = vec![if all { "CHALLENGE MET".to_string() } else { "NOT THIS TIME".to_string() }];
                Page::Challenges(l)
            }
            _ => {
                if ui.run.is_none() {
                    ui.run = Run::load(&args.save_dir);
                }
                if let Some(r) = ui.run.as_mut() {
                    r.report(&rep, cat);
                }
                ui.said.clear();
                ui.save_run(&args.save_dir);
                Page::Run
            }
        };
        ui.page = page;
        ui.sub = None;
        self.set_screen(Screen::Missions { back: Back::Title });
        self.menu.at = 0;
        self.menu.top = 0;
    }

    /// A challenge's cup is over (its table left): back to its ladder.
    /// Whether the cup was one.
    pub(crate) fn mission_cup_left(&mut self, args: &crate::Args) -> bool {
        let Some(Racing::Challenge(l, _)) = self.missions.racing.clone() else { return false };
        if let Some(mut g) = self.game.take() {
            g.save();
        }
        self.bench = None;
        self.missions.racing = None;
        self.missions.trophies = crate::cup::Trophies::load(&args.save_dir);
        self.missions.progress = Progress::load(&args.save_dir);
        self.missions.page = Page::Challenges(l);
        self.missions.sub = None;
        self.set_screen(Screen::Missions { back: Back::Title });
        self.menu.at = 0;
        true
    }

    /// The mouse moved over MISSIONS: the map node under it gets its tip,
    /// and one that can be taken next picks its line in the list.
    pub(crate) fn mission_mouse(&mut self) {
        let (x, y) = self.cursor;
        self.missions.hover = self.missions.node_at(x, y);
        if let Some(n) = self.missions.hover.filter(|&n| self.missions.open_node(n)) {
            if let Some(i) = self.missions.items().iter().position(|it| decode(it.choice) == Some((NODE, n.1))) {
                self.menu.at = i;
            }
        }
    }

    /// A click on the run map: a node that can be taken next is taken, as
    /// its line in the list would be. True if the click was on a node.
    pub(crate) fn mission_map_click(&mut self, args: &crate::Args) -> bool {
        let Some(n) = self.missions.node_at(self.cursor.0, self.cursor.1) else { return false };
        if self.missions.open_node(n) {
            self.choose(args, code(NODE, n.1), 0);
        }
        true
    }

    pub(crate) fn draw_missions(&mut self, items: &[Item], w: f32, h: f32) {
        draw::draw(&self.missions, &mut self.hud, &mut self.menu, items, w, h);
    }
}

/// A page of MISSIONS for `--show-menu missions-...`, on a run played by
/// always taking the first road (or the first of the kind the page wants)
/// and winning every race.
/// `-tip` on the end (`missions-map-tip`, `missions-past-run-tip`) hovers a
/// map node for its tip: the second road open, or the fourth node walked.
pub fn shot(hud: &mut lur_ui::hud::Hud, menu: &mut crate::menu::Menu, which: &str, w: f32, h: f32) {
    let cat = cat();
    let mut ui = Ui::default();
    let tipped = which.ends_with("-tip");
    let which = which.trim_end_matches("-tip");
    let want = match which {
        "missions-garage" => Some(Stage::Garage),
        "missions-dealer" => Some(Stage::Dealer),
        "missions-roadside" => Some(Stage::Roadside),
        "missions-pit" => Some(Stage::Pit),
        "missions-reward" => Some(Stage::Reward),
        _ => None,
    };
    let win = |r: &mut Run| {
        let Some(call) = r.race_call(cat) else { return };
        r.go();
        let rep = RunReport {
            summary: crate::mission::Summary { place: 2, field: 6, finished: true, time: Some(150.0), best_lap: Some(48.0), ..Default::default() },
            met: call.run.objectives.iter().map(|_| true).collect(),
            restarts: 0,
            trial: call.trial,
        };
        r.report(&rep, cat);
    };
    let mut r = Run::new(20261212, "bot_racer", "Medium", cat);
    // Six rows in, or to the first node of the kind wanted.
    let steps = if which == "missions-over" || matches!(want, Some(Stage::Garage | Stage::Dealer | Stage::Roadside)) { usize::MAX } else { 6 };
    let mut k = 0;
    while r.end.is_none() && k < steps {
        let next = r.next_nodes();
        let Some(&first) = next.first() else { break };
        let kind = |j: usize| r.map.node(r.next_row(), j).map(|n| n.kind);
        let j = match want {
            Some(Stage::Garage) => next.iter().copied().find(|&j| kind(j) == Some(map_kind::Garage)),
            Some(Stage::Dealer) => next.iter().copied().find(|&j| kind(j) == Some(map_kind::Dealer)),
            Some(Stage::Roadside) => next.iter().copied().find(|&j| kind(j) == Some(map_kind::Roadside)),
            _ => None,
        };
        let stop = j.is_some() || (matches!(want, Some(Stage::Pit | Stage::Reward)) && k >= 2 && kind(first).is_some_and(|x| x.races()));
        r.enter(j.unwrap_or(first), cat);
        k += 1;
        if stop {
            if want == Some(Stage::Reward) {
                win(&mut r);
            }
            break;
        }
        match r.stage {
            Stage::Pit => {
                win(&mut r);
                if r.stage == Stage::Reward {
                    if !r.offer.cards.is_empty() {
                        r.take_card(0);
                    } else if !r.offer.parts.is_empty() {
                        r.take_part(0, cat);
                    } else {
                        r.skip();
                    }
                }
            }
            Stage::Garage => r.garage_repair(),
            Stage::Dealer => r.leave(),
            Stage::Roadside => {
                r.roadside(0, cat);
            }
            _ => {}
        }
    }
    if which == "missions-over" && r.end.is_none() {
        r.abandon();
    }
    ui.page = match which {
        "missions-kart" => Page::Kart,
        "missions-start" => Page::Start,
        "missions-past" => Page::Past,
        "missions-past-run" => Page::PastRun(0),
        "missions-ladder" => Page::Challenges(Ladder::Kart),
        "missions-arena" => Page::Challenges(Ladder::Arena),
        "missions" => Page::Home,
        _ => Page::Run,
    };
    if which.starts_with("missions-past") {
        let mut l = r.to_log();
        l.end = "won".into();
        ui.logs = vec![l.clone(), { let mut b = l; b.end = "wrecked".into(); b.started -= 86400 * 2; b }];
    }
    if which != "missions-start" {
        ui.run = Some(r);
    }
    if tipped {
        ui.hover = match (&ui.run, ui.page) {
            (Some(r), Page::Run) => r.next_nodes().get(1).or(r.next_nodes().first()).map(|&j| (r.next_row(), j)),
            (_, Page::PastRun(_)) => ui.logs.first().and_then(|l| l.path.get(3)).map(|n| (n.row, n.node)),
            _ => None,
        };
    }
    let items = ui.items();
    menu.at = if which == "missions-ladder" { 1 } else { 0 };
    if let Some(i) = ui.hover.filter(|&n| ui.open_node(n)).and_then(|n| items.iter().position(|it| decode(it.choice) == Some((NODE, n.1)))) {
        menu.at = i;
    }
    draw::draw(&ui, hud, menu, &items, w, h);
}


/// The launch for `--mission ID`: a race challenge of the kart ladder, or
/// (`adventure`) the first race of a new run on seed 1.
pub fn cli_chosen(id: &str) -> Option<Chosen> {
    if id == "adventure" {
        let cat = cat();
        let mut r = Run::new(1, "bot_racer", "Medium", cat);
        let j = *r.next_nodes().first()?;
        r.enter(j, cat);
        let call = r.race_call(cat)?;
        return Some(race_chosen(&call.world, call.trial, &r.class, Some(r.kart.clone()), Some(r.driver.clone()), call.laps, call.rivals, call.hour.as_deref(), call.sky, call.season, call.mirror, call.run));
    }
    let ch = ladder::get(Ladder::Kart).iter().find(|c| c.id == id)?;
    let Task::Race { course, objectives, class, kart, driver, rivals, laps, hour, sky, season, mirror, deck } = &ch.task else { return None };
    let run = crate::race::RunRace { title: ch.title.clone(), objectives: objectives.clone(), deck: deck.clone(), seed: 1, ..crate::race::RunRace::default() };
    Some(race_chosen(course, false, class.as_deref().unwrap_or("Medium"), kart.clone(), driver.clone(), *laps, *rivals, hour.as_deref(), sky.clone(), season.clone(), *mirror, run))
}
