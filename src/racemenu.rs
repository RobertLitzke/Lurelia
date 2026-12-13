//! The kart screens under PLAY: the events (a grand prix of cups, a single
//! race, a time trial), then for each a card for each cup or course, a card
//! for each driver, a card for each kart, then the event's own options, in
//! steps that Enter moves through and Esc backs out of. Every kart race
//! goes through the driver and the kart; Enter on a kart races, and Tab goes
//! on to the options. main.rs owns the steps (`Screen::Kart`,
//! `Screen::Race`) and what each choice does; this reads what the cards show
//! and draws them.

use crate::cards::{self, Frame};
use crate::launch::{Chosen, Launch, Opt};
use crate::menu::{italic, line_type, pal, soften, unit, Choice, Item, Menu};
use crate::race::clock;
use crate::race::records::{Best, Records, Trophies};
use crate::thumbs::Thumbs;
use glam::Vec2;
use lur_ui::font::Face;
use lur_ui::hud::{with_a, Hud, Ink, Type};
use std::collections::BTreeMap;

/// The game a race is (`library/games/race.json`), and a time trial.
pub const GAME: &str = "race";
pub const TRIAL: &str = "time_trial";

/// The way to every kart screen, over its heading.
const TRAIL: [&str; 2] = ["PLAY", "KART"];

/// The steps, in order (`Screen::Race`'s `step`). Every kart race goes
/// through the driver and the kart; the options after them are optional.
pub const STEP_FIRST: u8 = 0;
pub const STEP_DRIVER: u8 = 1;
pub const STEP_KART: u8 = 2;
pub const STEP_OPTIONS: u8 = 3;

/// Which kart event the race screens are setting up.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Event {
    /// A run of courses for points and a trophy.
    Cup,
    /// One race on one course.
    #[default]
    Race,
    /// One course alone against the clock and the ghost.
    Trial,
}

impl Event {
    /// The events, in the order their cards stand.
    pub const ALL: [Event; 3] = [Event::Cup, Event::Race, Event::Trial];

    pub fn title(self) -> &'static str {
        match self {
            Event::Cup => "GRAND PRIX",
            Event::Race => "SINGLE RACE",
            Event::Trial => "TIME TRIAL",
        }
    }

    /// The steps the top right names: what the first card row picks, the
    /// driver, the kart, and the event's own options (`STEP_*`).
    pub fn steps(self) -> [&'static str; 4] {
        match self {
            Event::Cup => ["CUP", "DRIVER", "KART", "CLASS"],
            Event::Race => ["COURSE", "DRIVER", "KART", "RACE"],
            Event::Trial => ["COURSE", "DRIVER", "KART", "TRIAL"],
        }
    }

    /// The game it is played as.
    pub fn game(self) -> &'static str {
        match self {
            Event::Trial => TRIAL,
            _ => GAME,
        }
    }

    /// The option lines on its last step, by their ids in `launch::options`.
    fn opts(self) -> &'static [&'static str] {
        match self {
            Event::Cup => &["difficulty", "mirror"],
            Event::Race => &["rivals", "laps", "difficulty", "hour", "sky", "season", "mirror"],
            Event::Trial => &["ghost", "hour", "sky", "season", "mirror"],
        }
    }
}

/// What a course card shows, read from the world's files without loading it.
pub struct Course {
    pub world: String,
    pub title: String,
    pub blurb: String,
    /// The circuit's centreline, a couple of metres a point, in (x, z).
    pub line: Vec<Vec2>,
    pub length: f32,
    pub laps: u32,
    pub rivals: u32,
    /// Places the circuit passes over or under itself.
    pub crossings: usize,
    /// Metres climbed in a lap, for a course with a track file (which gives
    /// the road's height).
    pub climb: Option<f32>,
}

/// Every world with a race, as cards. Read once: the files don't change
/// under a running game.
pub fn courses() -> &'static [Course] {
    static C: std::sync::OnceLock<Vec<Course>> = std::sync::OnceLock::new();
    C.get_or_init(|| crate::launch::worlds_for(GAME).iter().filter_map(|w| course(w)).collect())
}

/// Put the launch on a course: its world, played as `event`.
pub fn set_course(l: &mut Launch, world: &str, event: Event) {
    l.set_world(world);
    l.set_game(event.game());
}

fn course(world: &str) -> Option<Course> {
    let dir = crate::worldload::world_dir(world);
    let read = |f: &str| std::fs::read_to_string(dir.join(f)).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok());
    let wj = read("world.json")?;
    let race = wj.get("race")?;
    let name = race.get("circuit").and_then(|c| c.as_str()).unwrap_or("");
    // The laps and rivals it is written for, as the launch screen read them.
    let info = crate::launch::info(world);
    let xz = |p: &serde_json::Value| {
        let a = p.as_array()?;
        Some(Vec2::new(a.first()?.as_f64()? as f32, a.get(1)?.as_f64()? as f32))
    };
    let mut climb = None;
    let line = match race.get("track").and_then(|t| t.as_str()) {
        // A track file's line is a point a metre round: every other one.
        Some(file) => {
            let t = read(file)?;
            let line = t.get("line")?.as_array()?;
            let pts: Vec<Vec2> = line.iter().step_by(2).filter_map(xz).collect();
            if pts.len() < 3 {
                return None;
            }
            // Each point is x, z and the road's height: the climb is every
            // rise added up, ten metres at a time so a ripple in the road
            // doesn't count.
            let ys: Vec<f32> = line.iter().step_by(10).filter_map(|p| p.get(2)?.as_f64()).map(|y| y as f32).collect();
            if ys.len() > 2 {
                climb = Some((0..ys.len()).map(|i| (ys[(i + 1) % ys.len()] - ys[i]).max(0.0)).sum());
            }
            pts
        }
        None => {
            let chron = read("chronicle.json")?;
            let events = chron.get("events").and_then(|e| e.as_array()).or_else(|| chron.as_array())?;
            let circuit = events
                .iter()
                .filter(|e| e.get("event").and_then(|v| v.as_str()) == Some("circuit"))
                .find(|e| name.is_empty() || e.get("name").and_then(|v| v.as_str()) == Some(name))?;
            let pts: Vec<Vec2> = circuit.get("path")?.as_array()?.iter().filter_map(xz).collect();
            if pts.len() < 3 {
                return None;
            }
            crate::world::chronicle::geom::spline(&pts, true, 2.0)
        }
    };
    let n = line.len();
    let length = (0..n).map(|i| line[i].distance(line[(i + 1) % n])).sum();
    Some(Course {
        world: world.to_string(),
        title: crate::menu::world_title(world),
        blurb: wj.get("blurb").and_then(|b| b.as_str()).unwrap_or("").to_string(),
        crossings: crossings(&line),
        climb,
        line,
        length,
        laps: info.race_laps,
        rivals: info.race_rivals,
    })
}

/// How many times a closed line crosses itself.
fn crossings(line: &[Vec2]) -> usize {
    // Every few points is enough to find a crossing and quick enough to do
    // on the menu's first frame.
    let pts: Vec<Vec2> = line.iter().step_by(3).copied().collect();
    let n = pts.len();
    let cross = |a: Vec2, b: Vec2, c: Vec2, d: Vec2| {
        let (r, s) = (b - a, d - c);
        let den = r.perp_dot(s);
        if den.abs() < 1e-6 {
            return false;
        }
        let t = (c - a).perp_dot(s) / den;
        let u = (c - a).perp_dot(r) / den;
        (0.0..1.0).contains(&t) && (0.0..1.0).contains(&u)
    };
    let mut count = 0;
    for i in 0..n {
        for j in i + 2..n {
            if i == 0 && j == n - 1 {
                continue;
            }
            if cross(pts[i], pts[(i + 1) % n], pts[j], pts[(j + 1) % n]) {
                count += 1;
            }
        }
    }
    count
}

// ---- cups ----

/// One of a cup's courses: its name, and its card in `courses()` where it
/// is built.
pub struct Slot {
    pub title: String,
    pub course: Option<usize>,
}

/// What a cup card shows.
pub struct CupCard {
    pub name: String,
    pub title: String,
    pub slots: Vec<Slot>,
}

impl CupCard {
    /// The courses built, in the order they are raced.
    pub fn built(&self) -> Vec<&'static Course> {
        self.slots.iter().filter_map(|s| s.course.map(|i| &courses()[i])).collect()
    }
}

/// Every cup in `library/cups/`, in order; a cup with no course built yet is
/// left out.
pub fn cups() -> &'static [CupCard] {
    static C: std::sync::OnceLock<Vec<CupCard>> = std::sync::OnceLock::new();
    C.get_or_init(|| {
        // The kart cups: the arena's are on the arena's cards (worldmenu.rs).
        let files: Vec<crate::cup::CupDef> = crate::cup::load_all(&crate::library::data_root()).into_iter().filter(|f| f.way == crate::cup::Way::Race).collect();
        files
            .into_iter()
            .map(|f| CupCard {
                slots: f
                    .courses
                    .iter()
                    .map(|w| {
                        let course = courses().iter().position(|c| &c.world == w);
                        let title = course.map_or_else(|| soften(&w.replace('_', " ").to_uppercase()), |i| soften(&courses()[i].title));
                        Slot { title, course }
                    })
                    .collect(),
                name: f.name,
                title: f.title,
            })
            .filter(|c| c.slots.iter().any(|s| s.course.is_some()))
            .collect()
    })
}

/// The launch a cup starts from: its first course, raced, with the cup on
/// it and as many rivals in every race as that course is written for. The
/// kart and class are what was last picked on the first course.
pub fn cup_chosen(l: &Launch, cup: &CupCard) -> Option<Chosen> {
    let built = cup.built();
    let first = built.first()?;
    let mut l = l.clone();
    set_course(&mut l, &first.world, Event::Cup);
    let mut c = l.resolve();
    let stops = built.iter().map(|c| crate::cup::Stop::at(&c.world, &c.title)).collect();
    c.cup = Some(crate::race::Cup::of(&cup.name, &cup.title, stops));
    c.rivals = Some(first.rivals);
    c.laps = None;
    c.cup_sky();
    Some(c)
}

/// The class picked for the cups: the difficulty line of the course the
/// launch is on.
pub fn class(l: &Launch) -> String {
    opt(l, "difficulty").map_or_else(|| "Medium".to_string(), |(_, o)| l.value(&o))
}

// ---- time trials ----

/// Every best trial lap, by world, then by kart: (lap, best whole trial).
/// Read from `saves/ghosts/` when the trial's screens open.
#[derive(Default)]
pub struct TrialBests(BTreeMap<String, Vec<(String, f32, Option<f32>)>>);

impl TrialBests {
    pub fn load(save_dir: &std::path::Path) -> TrialBests {
        let mut out = TrialBests::default();
        for c in courses() {
            for (kart, _) in crate::launch::KARTS {
                if let Some(g) = crate::race::records::Ghost::load(save_dir, &c.world, kart) {
                    out.0.entry(c.world.clone()).or_default().push((kart.to_string(), g.lap, g.total));
                }
            }
        }
        out
    }

    pub fn of(&self, world: &str) -> &[(String, f32, Option<f32>)] {
        self.0.get(world).map_or(&[], |v| v.as_slice())
    }

    /// How many courses have a best lap set.
    pub fn courses(&self) -> usize {
        self.0.len()
    }
}

// ---- karts ----

/// What a kart card shows.
pub struct Kart {
    pub title: &'static str,
    pub about: &'static str,
    /// Top speed (km/h), pick-up (drive force over mass), grip and weight
    /// (kg), read from the library.
    pub stats: [f32; 4],
}

const KART_ABOUT: [&str; 3] = [
    "Even all round: the kart the courses were first tuned for.",
    "Fastest on the straights and wins the shoves, but slow off the line and slower to turn in.",
    "Off the line and out of the bends first, with a lower top speed. Easily shoved.",
];
const STAT_NAMES: [&str; 4] = ["SPEED", "PICK-UP", "GRIP", "WEIGHT"];

pub fn karts() -> &'static [Kart] {
    static K: std::sync::OnceLock<Vec<Kart>> = std::sync::OnceLock::new();
    K.get_or_init(|| {
        let cat = crate::vehicle::Catalogue::load(&crate::library::data_root());
        crate::launch::KARTS
            .iter()
            .enumerate()
            .map(|(i, (name, title))| {
                let s = cat.get(name);
                Kart {
                    title,
                    about: KART_ABOUT.get(i).copied().unwrap_or(""),
                    stats: [s.top_speed * 3.6, s.force / s.mass.max(1.0), s.grip, s.mass],
                }
            })
            .collect()
    })
}

/// How full each stat's bar is: against the other karts, so the small
/// differences between them read, from a third full for the least to full
/// for the most.
fn bars(karts: &[Kart]) -> Vec<[f32; 4]> {
    karts
        .iter()
        .map(|k| {
            let mut out = [0.0; 4];
            for (s, o) in out.iter_mut().enumerate() {
                let (lo, hi) = karts.iter().map(|k| k.stats[s]).fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)));
                *o = if hi - lo < 1e-4 { 0.66 } else { 0.33 + 0.67 * (k.stats[s] - lo) / (hi - lo) };
            }
            out
        })
        .collect()
}

/// The option a race offers by this id, and where it is in the full list
/// (`Choice::LaunchOpt` indexes that list).
fn opt(l: &Launch, id: &str) -> Option<(usize, Opt)> {
    crate::launch::options(&l.world, l.def()).into_iter().enumerate().find(|(_, o)| o.id == id)
}

/// Which kart is picked now; None where the course isn't raced in karts.
pub fn kart_at(l: &Launch) -> Option<usize> {
    let (_, o) = opt(l, "kart")?;
    Some(l.index(&o))
}

/// Which driver is picked now; None where the course isn't raced in karts.
pub fn driver_at(l: &Launch) -> Option<usize> {
    let (_, o) = opt(l, "driver")?;
    Some(l.index(&o))
}

/// Put option `id` (the "driver" or "kart" line) on its `i`th value.
pub fn set_pick(l: &mut Launch, id: &str, i: usize) {
    let opts = crate::launch::options(&l.world, l.def());
    if let Some(o) = opts.iter().find(|o| o.id == id) {
        if let Some(v) = o.values.get(i) {
            let v = v.clone();
            l.set(o, &v);
        }
    }
}

// ---- drivers ----

/// What each driver is good and bad at (`launch::driver_perk`): green and
/// red on its card.
const PRO_INK: [f32; 4] = [0.5, 0.95, 0.55, 1.0];
const CON_INK: [f32; 4] = [1.0, 0.5, 0.45, 1.0];

/// The folder the kart screens' pictures are in, drawn by
/// `tools/kart_cards.py` from a headless race.
fn pictures_dir() -> std::path::PathBuf {
    crate::library::data_root().join("library").join("kart_cards")
}

/// A driver's picture: the driver close up in the kart.
pub fn driver_picture(build: &str) -> std::path::PathBuf {
    pictures_dir().join(format!("driver_{build}.png"))
}

/// A kart's picture with this driver in it.
pub fn kart_picture(kart: &str, build: &str) -> std::path::PathBuf {
    pictures_dir().join(format!("kart_{kart}_{build}.png"))
}

/// Every picture the driver and kart cards can show, by the name the
/// thumbnail sheet keeps it under (`picture_key`).
#[cfg(test)]
fn card_pictures() -> Vec<(String, std::path::PathBuf)> {
    let mut out = Vec::new();
    for (b, _) in crate::launch::drivers() {
        out.push((picture_key("driver", b), driver_picture(b)));
        out.extend(step_pictures(STEP_KART, b));
    }
    out
}

/// The pictures a step's cards show: every driver's, or each kart with
/// `driver` in it. Only these are asked of the thumbnail sheet, which has
/// the worlds' pictures to hold too.
pub fn step_pictures(step: u8, driver: &str) -> Vec<(String, std::path::PathBuf)> {
    if step == STEP_DRIVER {
        crate::launch::drivers().iter().map(|(b, _)| (picture_key("driver", b), driver_picture(b))).collect()
    } else {
        crate::launch::KARTS.iter().map(|(k, _)| (picture_key(k, driver), kart_picture(k, driver))).collect()
    }
}

/// The thumbnail sheet's name for a picture: `what` is "driver" or a kart.
pub fn picture_key(what: &str, build: &str) -> String {
    format!("kart_card:{what}:{build}")
}

/// The driver picked, by build; the first where none is.
pub fn driver_build(l: &Launch) -> &'static str {
    let i = driver_at(l).unwrap_or(0);
    let ds = crate::launch::drivers();
    ds.get(i).or(ds.first()).map_or(crate::brain::avatar::SPECIES, |d| d.0)
}

// ---- the items each step's cards and lines are ----

/// The three event cards.
pub fn event_items() -> Vec<Item> {
    Event::ALL.iter().enumerate().map(|(i, e)| Item::new(e.title(), Choice::KartEvent(i as u8))).collect()
}

/// A step of cards: the cards, then the buttons under them, then the
/// arrows either side of the row. Only the cards are stepped through with
/// the keys; the rest are for the mouse.
fn card_items(mut cards: Vec<Item>, buttons: &[(&str, Choice)]) -> Vec<Item> {
    cards.extend(buttons.iter().map(|(l, c)| Item::button(l, *c)));
    cards.push(Item::new("", Choice::RaceShift(false)));
    cards.push(Item::new("", Choice::RaceShift(true)));
    cards
}

/// The first step's cards (the cups, or the courses), and the button that
/// goes on from the one picked (`pick`).
pub fn first_items(event: Event, pick: usize) -> Vec<Item> {
    let p = pick as u8;
    let (cards, on): (Vec<Item>, Choice) = match event {
        Event::Cup => (cups().iter().enumerate().map(|(i, c)| Item::new(&c.title, Choice::CupPick(i as u8))).collect(), Choice::CupPick(p)),
        _ => (
            courses().iter().enumerate().map(|(i, c)| Item::new(&c.title, Choice::RaceCourse(i as u8))).collect(),
            Choice::RaceCourse(p),
        ),
    };
    card_items(cards, &[(FIRST_BUTTON, on)])
}

/// The button under the first step's cards.
const FIRST_BUTTON: &str = "CHOOSE A DRIVER";
const DRIVER_BUTTON: &str = "CHOOSE A KART";

/// The buttons under the karts: race now, or on to the options.
fn kart_buttons(event: Event) -> [&'static str; 2] {
    match event {
        Event::Cup => ["RACE THE CUP", "CLASS"],
        Event::Race => ["RACE", "OPTIONS"],
        Event::Trial => ["DRIVE", "OPTIONS"],
    }
}

/// How many cards the first step has.
pub fn first_count(event: Event) -> usize {
    match event {
        Event::Cup => cups().len(),
        _ => courses().len(),
    }
}

/// The drivers, and the button on to the kart for the one picked.
pub fn driver_items(pick: usize) -> Vec<Item> {
    let cards = crate::launch::drivers().iter().enumerate().map(|(i, (_, t))| Item::new(t, Choice::RaceDriver(i as u8))).collect();
    card_items(cards, &[(DRIVER_BUTTON, Choice::RaceDriver(pick as u8))])
}

/// The karts, and the buttons to race the one picked or go on to the
/// options with it.
pub fn kart_items(event: Event, pick: usize) -> Vec<Item> {
    let cards = karts().iter().enumerate().map(|(i, k)| Item::new(k.title, Choice::RaceKart(i as u8))).collect();
    let [go, more] = kart_buttons(event);
    card_items(cards, &[(go, Choice::RaceKart(pick as u8)), (more, Choice::RaceMore)])
}

/// How many cards a step of cards has.
pub fn card_count(event: Event, step: u8) -> usize {
    match step {
        STEP_DRIVER => crate::launch::drivers().len(),
        STEP_KART => karts().len(),
        _ => first_count(event),
    }
}

/// The last step's lines: the event's options, then GO.
pub fn race_items(l: &Launch, event: Event) -> Vec<Item> {
    let all = crate::launch::options(&l.world, l.def());
    let mut out: Vec<Item> = event
        .opts()
        .iter()
        .filter_map(|id| all.iter().position(|o| o.id == *id))
        .map(|i| {
            let o = &all[i];
            // A cup's difficulty is its class: one for the whole cup.
            let (label, help) = if event == Event::Cup && o.id == "difficulty" {
                ("CLASS".to_string(), "How hard the rivals drive, all through the cup. The trophy is kept for each class.")
            } else {
                (o.label.clone(), o.help)
            };
            Item {
                help,
                changed: l.changed(o),
                sub: l.sub(o),
                ..Item::value(&label, Choice::LaunchOpt(i as u8), l.value(o))
            }
        })
        .collect();
    // A race's mutators, ticked on a page of their own; never a trial's.
    if event != Event::Trial && !crate::mutators::offered(crate::launch::Mode::Race).is_empty() {
        let on = l.mutators();
        let value = if on.is_empty() { "None".to_string() } else { crate::mutators::titles(&on, crate::launch::Mode::Race).to_lowercase() };
        out.push(Item {
            help: "Changes to the race, as many as you like: elimination, a bounty on the leader, a reversed grid, low gravity.",
            changed: !on.is_empty(),
            ..Item::drop("MUTATORS", Choice::LaunchMutators, crate::menu::capitalise_first(&value))
        });
    }
    out.push(Item {
        help: match event {
            Event::Cup => "Onto the grid for the first race.",
            Event::Trial => "Onto the course.",
            Event::Race => "Onto the grid.",
        },
        ..Item::button("GO", Choice::Start)
    });
    out.push(Item::button("BACK", Choice::Back));
    out
}

/// Why race mutator `m` cannot be ticked for `event` on the course picked,
/// if it cannot: barred on this course in a single race (LOW GRAVITY), or
/// needing a cup (REVERSE GRID). In a cup a course mutator is raced only on
/// the courses that allow it, so it is never barred there.
pub fn mutator_bar(l: &Launch, event: Event, m: &crate::mutators::MutatorDef) -> Option<&'static str> {
    let why = m.barred(&l.world, event == Event::Cup)?;
    (event != Event::Cup).then_some(why)
}

/// The race mutators page: a line for each, On or Off, and DONE. One that
/// clashes with one on, or is barred on this course, is faint with why.
pub fn mutator_items(l: &Launch, event: Event) -> Vec<Item> {
    let kind = crate::launch::Mode::Race;
    let on = l.mutators();
    let mut out: Vec<Item> = crate::mutators::offered(kind)
        .into_iter()
        .enumerate()
        .map(|(i, m)| {
            let ticked = on.contains(&m.name);
            let bar = mutator_bar(l, event, m);
            let clash = !ticked && !l.mutator_free(&m.name);
            let sub = match (bar, clash) {
                (Some(why), _) => Some(why.to_string()),
                (None, true) => Some("clashes with one that is on".to_string()),
                _ => None,
            };
            Item {
                help: m.help(),
                changed: ticked,
                dim: !ticked && sub.is_some(),
                sub,
                ..Item::value(&m.title, Choice::Mutator(i as u8), if ticked { "On" } else { "Off" }.to_string())
            }
        })
        .collect();
    out.push(Item::button("DONE", Choice::Back));
    out
}

/// The race on one line, under the options: "Peregrine, Racer in the heavy
/// kart, 3 laps, 5 rivals, hard, night, snow".
pub fn summary(l: &Launch) -> String {
    let v = |id: &str| opt(l, id).map(|(_, o)| l.value(&o));
    let info = crate::launch::info(&l.world);
    let mut parts = vec![soften(&crate::menu::world_title(&l.world))];
    match (v("driver"), v("kart")) {
        (Some(d), Some(k)) => parts.push(format!("{d} in the {}", k.to_lowercase())),
        (None, Some(k)) => parts.push(k.to_lowercase()),
        _ => {}
    }
    if l.def().rivals == Some(0) {
        parts.push("against the clock".to_string());
    } else {
        let laps = v("laps").and_then(|s| s.parse::<u32>().ok()).unwrap_or(info.race_laps);
        parts.push(format!("{laps} lap{}", if laps == 1 { "" } else { "s" }));
        let rivals = v("rivals").and_then(|s| s.parse::<u32>().ok()).unwrap_or(info.race_rivals);
        parts.push(format!("{rivals} rival{}", if rivals == 1 { "" } else { "s" }));
    }
    // The lines left on their default say nothing, but for the difficulty,
    // which always has a level.
    for id in ["difficulty", "hour", "sky", "season"] {
        if let Some(s) = opt(l, id).filter(|(_, o)| l.under(o).is_none()).map(|(_, o)| l.value(&o)) {
            parts.push(s.to_lowercase());
        }
    }
    parts.join(", ")
}

/// A cup on one line: "Chalk cup, 3 races, heavy kart, hard".
pub fn cup_summary(l: &Launch, cup: &CupCard) -> String {
    let mut l = l.clone();
    if let Some(first) = cup.built().first() {
        set_course(&mut l, &first.world, Event::Cup);
    }
    let n = cup.built().len();
    let mut parts = vec![soften(&cup.title), format!("{n} race{}", if n == 1 { "" } else { "s" })];
    match (opt(&l, "driver"), opt(&l, "kart")) {
        (Some((_, d)), Some((_, k))) => parts.push(format!("{} in the {}", l.value(&d), l.value(&k).to_lowercase())),
        (None, Some((_, k))) => parts.push(l.value(&k).to_lowercase()),
        _ => {}
    }
    parts.push(class(&l).to_lowercase());
    parts.join(", ")
}

// ---- drawing ----

/// The circuit, north up, in `r` (x, y, w, h), its start marked.
fn circuit_in(hud: &mut Hud, line: &[Vec2], r: [f32; 4], ink: [f32; 4], dot: f32, start: bool, u: f32) {
    let p = pal();
    let [x, y, w, h] = r;
    let (lo, hi) = line.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(lo, hi), q| (lo.min(*q), hi.max(*q)));
    let span = (hi - lo).max(Vec2::splat(1.0));
    let k = (w / span.x).min(h / span.y) * 0.92;
    let mid = (lo + hi) * 0.5;
    let centre = Vec2::new(x + w * 0.5, y + h * 0.5);
    let to = |q: Vec2| centre + (q - mid) * k;
    // Fewer dots on a small drawing: one every metre or so of screen.
    let every = ((line.len() as f32 * dot * 0.6) / (2.0 * (w + h))).floor().max(1.0) as usize;
    for q in line.iter().step_by(every) {
        let s = to(*q);
        hud.rect((s.x - dot * 0.5).round(), (s.y - dot * 0.5).round(), dot, dot, ink);
    }
    if start {
        let s = to(line[0]);
        hud.star(s.x, s.y, 1.6 * u, p.apricot);
    }
}

/// The best times a course card lists along its foot.
pub enum Times<'a> {
    /// A race's: the best race over `laps` laps and the best lap.
    Race(Option<&'a Best>, u32),
    /// A trial's: the best lap in each kart.
    Trial(&'a [(String, f32, Option<f32>)]),
}

fn kart_word(k: &str) -> String {
    crate::launch::KARTS.iter().find(|(n, _)| *n == k).map_or(k.to_string(), |(_, t)| t.to_lowercase())
}

/// One course's card in `r`: its name, the circuit drawn (or with `pic` the
/// page image, the track from overhead), the facts, the player's best times
/// on it, and what the course is.
fn course_card(hud: &mut Hud, c: &Course, times: Times, pic: bool, r: [f32; 4], lit: bool, u: f32) {
    let p = pal();
    cards::card_box(hud, r, lit, u);
    let [x, y, cw, ch] = r;
    let pad = 2.4 * u;
    let (ix, iw) = (x + pad, cw - pad * 2.0);
    let mut by = cards::title(hud, r, &c.title, lit, u);
    // The track from overhead, a square as wide as the card or as the
    // room under the title and over the facts and bests allows.
    if pic {
        let side = iw.min(ch - (by - y) - 14.0 * u).max(0.0);
        hud.page((ix + (iw - side) * 0.5).round(), by.round(), side.round(), side.round());
        by += side + 2.2 * u;
    } else {
        let map_h = (ch * 0.32).min(iw * 0.7);
        let ink = if lit { with_a(p.ink_value, 0.95) } else { with_a(p.ink, 0.7) };
        circuit_in(hud, &c.line, [ix, by, iw, map_h], ink, (0.32 * u).max(2.0), true, u);
        by += map_h + 2.2 * u;
    }
    // The facts.
    let ft = italic(u, 1.55);
    let mut facts = format!("{:.0} m round", c.length);
    if let Some(m) = c.climb.filter(|m| *m >= 1.0) {
        facts.push_str(&format!(", {m:.0} m climb"));
    }
    facts.push_str(&format!(", {} laps, {} rivals", c.laps, c.rivals));
    if c.crossings > 0 {
        facts.push_str(&format!(", {} crossing{}", c.crossings, if c.crossings == 1 { "" } else { "s" }));
    }
    by = cards::para(hud, ft, ix, by, iw, 2.0 * u, 2, p.note, &facts) + 0.6 * u;
    // The bests, along the foot of the card.
    let mut lines: Vec<(String, String)> = Vec::new();
    match times {
        Times::Race(best, laps) => {
            if let Some(b) = best {
                if let Some(t) = b.race.get(&laps.to_string()) {
                    lines.push((format!("BEST {laps}-LAP RACE"), format!("{}  {}", clock(t.secs, 2), kart_word(&t.kart))));
                }
                if let Some(t) = &b.lap {
                    lines.push(("BEST LAP".to_string(), format!("{}  {}", clock(t.secs, 2), kart_word(&t.kart))));
                }
            }
        }
        Times::Trial(bests) => {
            for (kart, lap, _) in bests {
                lines.push((format!("LAP, {}", kart_word(kart).to_uppercase()), clock(*lap, 2)));
            }
        }
    }
    let pitch = 2.4 * u;
    let foot = y + ch - pad - pitch * lines.len().max(1) as f32;
    // A hairline over them.
    hud.rect(ix, (foot - 1.0 * u).round(), iw, (0.08 * u).max(1.0), with_a(p.ink, 0.22));
    let rt = Type::new(Face::Caps, 1.2 * u, 0.15);
    if lines.is_empty() {
        hud.set_lit(rt, ix, foot + 0.6 * u + rt.cap(), Ink::Flat(with_a(p.ink, 0.5)), 0.5, "NO TIMES YET");
    } else {
        for (k, (l, v)) in lines.iter().enumerate() {
            cards::fact(hud, ix, foot + 0.6 * u + rt.cap() + k as f32 * pitch, iw, l, v, u);
        }
    }
    // What the course is, in the room between the facts and the bests.
    let bt = italic(u, 1.4);
    let room = ((foot - 1.6 * u - by) / (1.85 * u)).floor().max(0.0) as usize;
    cards::para(hud, bt, ix, by + 0.8 * u, iw, 1.85 * u, room, with_a(p.foot, 0.85), &c.blurb);
}

/// A trophy's words and colour for a place in a cup's final table.
fn trophy(place: usize) -> (&'static str, [f32; 4]) {
    match place {
        1 => ("GOLD", [1.0, 0.82, 0.2, 1.0]),
        2 => ("SILVER", [0.78, 0.86, 0.95, 1.0]),
        3 => ("BRONZE", [0.95, 0.6, 0.3, 1.0]),
        _ => ("RACED", with_a(pal().ink, 0.7)),
    }
}

/// One cup's card: its courses drawn small, two by two, then their names
/// in order (one not built yet faint), then the trophy won at each class.
fn cup_card(hud: &mut Hud, cup: &CupCard, trophies: &Trophies, r: [f32; 4], lit: bool, u: f32) {
    let p = pal();
    cards::card_box(hud, r, lit, u);
    let [x, y, cw, ch] = r;
    let pad = 2.4 * u;
    let (ix, iw) = (x + pad, cw - pad * 2.0);
    let by = cards::title(hud, r, &cup.title, lit, u);
    // From the foot up: the trophies, a line for each class, then the
    // courses by name; the circuits take the room left over them.
    let pitch = 2.4 * u;
    let classes = crate::launch::RACE_LEVELS;
    let foot = y + ch - pad - pitch * classes.len() as f32;
    let name_pitch = 2.0 * u;
    let names_top = foot - 1.8 * u - name_pitch * cup.slots.len() as f32;
    // The circuits in a row, as tall as the room allows.
    let cols = cup.slots.len().clamp(1, 4);
    let gap = 1.2 * u;
    let cell = ((iw - gap * (cols - 1) as f32) / cols as f32).floor();
    let room = names_top - 1.0 * u - by;
    let cell_h = (cell * if cols > 2 { 1.0 } else { 0.62 }).min(room).floor();
    for (k, s) in cup.slots.iter().enumerate().filter(|_| cell_h > 2.0 * u) {
        let cx = ix + (k % cols) as f32 * (cell + gap);
        let cy = by + (k / cols) as f32 * (cell_h + gap);
        hud.rect(cx, cy, cell, cell_h, with_a(p.plum, 0.5));
        match s.course {
            Some(i) => {
                let ink = if lit { with_a(p.ink_value, 0.95) } else { with_a(p.ink, 0.75) };
                circuit_in(
                    hud,
                    &courses()[i].line,
                    [cx + 0.6 * u, cy + 0.6 * u, cell - 1.2 * u, cell_h - 1.2 * u],
                    ink,
                    (0.22 * u).max(1.5),
                    false,
                    u,
                );
            }
            None => {
                let qt = italic(u, 3.0);
                let qw = Hud::measure(qt, "?");
                hud.set_lit(
                    qt,
                    (cx + (cell - qw) * 0.5).round(),
                    (cy + cell_h * 0.5 + qt.cap() * 0.5).round(),
                    Ink::Flat(with_a(p.ink, 0.3)),
                    0.5,
                    "?",
                );
            }
        }
        // Its number in the cup, top left.
        let nt = Type::new(Face::Caps, 1.0 * u, 0.1);
        hud.set_lit(nt, cx + 0.6 * u, cy + 0.6 * u + nt.cap(), Ink::Flat(with_a(p.apricot, 0.8)), 0.4, &(k + 1).to_string());
    }
    // The courses by name: a course not built yet is faint and says so.
    let lt = italic(u, 1.45);
    for (k, s) in cup.slots.iter().enumerate() {
        let built = s.course.is_some();
        // Under a sky by the lap, each lap's weather after the name.
        let sky = s.course.and_then(|i| plan_marks(&cup.name, &courses()[i].world));
        let text = if let (true, Some(m)) = (built, &sky) {
            format!("{}  {}   {m}", k + 1, s.title)
        } else if built {
            format!("{}  {}", k + 1, s.title)
        } else {
            format!("{}  {}, not built yet", k + 1, s.title)
        };
        hud.set_lit(
            lt,
            ix,
            names_top + name_pitch * k as f32 + lt.cap(),
            Ink::Flat(if built { p.note } else { with_a(p.ink, 0.4) }),
            0.5,
            &text,
        );
    }
    // The trophies along the foot.
    let rt = Type::new(Face::Caps, 1.2 * u, 0.15);
    hud.rect(ix, (foot - 1.0 * u).round(), iw, (0.08 * u).max(1.0), with_a(p.ink, 0.22));
    for (k, class) in classes.iter().enumerate() {
        let base = foot + 0.6 * u + rt.cap() + k as f32 * pitch;
        hud.set_lit(rt, ix, base, Ink::Flat(with_a(p.apricot, 0.9)), 0.6, &class.to_uppercase());
        let (words, ink) = match trophies.best(&cup.name, class) {
            Some(f) => {
                let (w, ink) = trophy(f.place);
                (format!("{w}, {} pts", f.points), ink)
            }
            None => ("not raced".to_string(), with_a(p.ink, 0.45)),
        };
        let vt = italic(u, 1.5);
        let vw = Hud::measure(vt, &words);
        hud.set_lit(vt, ix + iw - vw, base, Ink::Flat(ink), 0.6, &words);
        // A gold one gets its star.
        if words.starts_with("GOLD") {
            hud.star(ix + iw - vw - 1.8 * u, base - rt.cap() * 0.4, 0.9 * u, ink);
        }
    }
}

/// A cup's weather by the lap on one course (`library/cup_plans/`), as
/// its card shows it: "FOG > CLOUDS > RAIN". The plans are read once.
fn plan_marks(cup: &str, world: &str) -> Option<String> {
    static PLANS: std::sync::OnceLock<Vec<crate::race::sky::CupPlan>> = std::sync::OnceLock::new();
    let plans = PLANS.get_or_init(|| {
        let root = crate::library::data_root();
        let Ok(rd) = std::fs::read_dir(root.join("library").join("cup_plans")) else { return Vec::new() };
        rd.flatten().filter_map(|e| e.path().file_stem().and_then(|n| crate::race::sky::CupPlan::load(&root, &n.to_string_lossy()))).collect()
    });
    let c = plans.iter().find(|p| p.name == cup)?.course(world)?;
    Some(c.laps.iter().map(|l| l.weather.to_uppercase()).collect::<Vec<_>>().join(" > "))
}

/// The layout every first-step row of cards shares: cards above, two
/// buttons centred on the bottom, arrows either side when there are more.
fn first_row(hud: &mut Hud, menu: &mut Menu, n: usize, pick: usize, labels: &[&str], w: f32, h: f32, draw: impl FnMut(&mut Hud, usize, [f32; 4], bool)) {
    let u = unit(w, h);
    card_row(hud, menu, n, pick, labels, 30.0 * u, 3, w, h, draw);
}

/// A row of cards `cw` wide (at most `most` of them across) as tall as
/// fits over the buttons, the buttons, and the arrows for cards off the row.
#[allow(clippy::too_many_arguments)]
fn card_row(hud: &mut Hud, menu: &mut Menu, n: usize, pick: usize, labels: &[&str], cw: f32, most: usize, w: f32, h: f32, mut draw: impl FnMut(&mut Hud, usize, [f32; 4], bool)) {
    let u = unit(w, h);
    let at = pick.min(n.saturating_sub(1));
    // The buttons sit on the bottom of the screen, as on the menus; the
    // cards take what is left above them.
    let bh = crate::menu::button_height(u);
    let by = (h - 6.5 * u - bh).floor();
    let top = 13.0 * u;
    let ch = (by - 2.5 * u - top).min(58.0 * u);
    // All of them when they fit with a margin, else room for the arrows.
    let whole = n as f32 * (cw + 3.0 * u) - 3.0 * u <= w - 8.0 * u;
    let fit = if whole { n } else { cards::fit(cw, w, u) }.min(most).max(1);
    let (first, rects) = cards::row(n, at, menu.row_first, fit, cw, ch, top, w, u);
    menu.row_first = first;
    for (k, r) in rects.iter().enumerate() {
        draw(hud, first + k, *r, first + k == at);
    }
    cards::hits(menu, n, first, &rects);
    cards::buttons(hud, menu, labels, n, by, w, u);
    cards::more_marks(hud, menu, first, n, labels.len(), &rects, u);
}

/// The events: a card each, with what is in it and how far you have got.
pub fn draw_events(hud: &mut Hud, menu: &mut Menu, trophies: &Trophies, records: &Records, trials: &TrialBests, w: f32, h: f32) {
    let u = unit(w, h);
    let p = pal();
    cards::frame(
        hud,
        menu,
        &Frame {
            trail: &["PLAY"],
            heading: "KART",
            steps: &[],
            step: 0,
            foot: "Left and right to choose, Enter to go on, Esc for the ways to play",
        },
        w,
        h,
    );
    let n = Event::ALL.len();
    let at = menu.at.min(n - 1);
    let top = 15.0 * u;
    let (cw, ch) = (28.0 * u, (h - top - 10.0 * u).min(50.0 * u));
    let (first, rects) = cards::row(n, at, menu.row_first, 3, cw, ch, top, w, u);
    menu.row_first = first;
    let won = trophies.cups.values().flat_map(|c| c.values()).filter(|f| f.place <= 3).count();
    for (k, r) in rects.iter().enumerate() {
        let i = first + k;
        let lit = i == at;
        let e = Event::ALL[i];
        cards::card_box(hud, *r, lit, u);
        let [x, y, cw, ch] = *r;
        let pad = 2.4 * u;
        let (ix, iw) = (x + pad, cw - pad * 2.0);
        let mut by = cards::title(hud, *r, e.title(), lit, u);
        // A drawing of what is in it: the first cup's courses, or one
        // course's circuit.
        let art_h = (ch * 0.3).floor();
        let ink = if lit { with_a(p.ink_value, 0.95) } else { with_a(p.ink, 0.7) };
        match e {
            Event::Cup => {
                // The cup with the most courses built, so the card is full.
                let lines: Vec<&Course> = cups().iter().max_by_key(|c| c.built().len()).map(|c| c.built()).unwrap_or_default();
                let cell = ((iw - 1.2 * u) * 0.5).floor();
                let cell_h = ((art_h - 1.2 * u) * 0.5).floor();
                for (k, c) in lines.iter().take(4).enumerate() {
                    let cx = ix + (k % 2) as f32 * (cell + 1.2 * u);
                    let cy = by + (k / 2) as f32 * (cell_h + 1.2 * u);
                    circuit_in(hud, &c.line, [cx, cy, cell, cell_h], ink, (0.22 * u).max(1.5), false, u);
                }
            }
            Event::Race | Event::Trial => {
                // The course of the middle card for a race, the next for a
                // trial, so the two don't look the same.
                let cs = courses();
                if !cs.is_empty() {
                    let c = &cs[if e == Event::Race { 0 } else { cs.len() / 2 }];
                    circuit_in(hud, &c.line, [ix, by, iw, art_h], ink, (0.3 * u).max(2.0), true, u);
                }
            }
        }
        by += art_h + 2.4 * u;
        let about = match e {
            Event::Cup => "A run of courses against the same rivals, with points for every place and a table after each race. The top three stand on the podium at the end.",
            Event::Race => "One course against as many rivals as you like, with the items and the weather of your choosing.",
            Event::Trial => "The course to yourself: no rivals and no items, three laps against the clock. Your best lap comes back as a ghost to race.",
        };
        let bt = italic(u, 1.5);
        let room = ((y + ch - pad - 4.4 * u - by) / (2.0 * u)).floor().max(0.0) as usize;
        cards::para(hud, bt, ix, by + bt.size * 0.4, iw, 2.0 * u, room, with_a(p.foot, 0.9), about);
        // How far you have got in it, along the foot.
        let (label, value) = match e {
            Event::Cup => (format!("{} CUPS", cups().len()), format!("{won} trophies won")),
            Event::Race => (format!("{} COURSES", courses().len()), format!("{} raced", records.courses.len())),
            Event::Trial => (format!("{} COURSES", courses().len()), format!("{} with a ghost", trials.courses())),
        };
        let foot = y + ch - pad - 1.0 * u;
        hud.rect(ix, (foot - 2.6 * u).round(), iw, (0.08 * u).max(1.0), with_a(p.ink, 0.22));
        cards::fact(hud, ix, foot, iw, &label, &value, u);
    }
    cards::hits(menu, n, first, &rects);
}

/// Step one: the cups, or the courses, the picked one (`pick`) lit, and
/// under the row the button on to the driver. The foot says what was last
/// picked for it (`summary`).
#[allow(clippy::too_many_arguments)]
pub fn draw_first(hud: &mut Hud, menu: &mut Menu, event: Event, records: &Records, trophies: &Trophies, trials: &TrialBests, laps: Option<u32>, pick: usize, summary: &str, w: f32, h: f32) {
    let heading = match event {
        Event::Cup => "CHOOSE A CUP",
        _ => "CHOOSE A COURSE",
    };
    let foot = format!("{summary}. Enter for the driver and kart");
    cards::frame(
        hud,
        menu,
        &Frame {
            trail: &TRAIL,
            heading,
            steps: &event.steps(),
            step: 0,
            foot: &foot,
        },
        w,
        h,
    );
    let u = unit(w, h);
    let labels = [FIRST_BUTTON];
    match event {
        Event::Cup => {
            let cs = cups();
            first_row(hud, menu, cs.len(), pick, &labels, w, h, |hud, i, r, lit| cup_card(hud, &cs[i], trophies, r, lit, u));
        }
        _ => {
            let cs = courses();
            first_row(hud, menu, cs.len(), pick, &labels, w, h, |hud, i, r, lit| {
                let c = &cs[i];
                let times = match event {
                    Event::Trial => Times::Trial(trials.of(&c.world)),
                    _ => Times::Race(records.best(&c.world), laps.unwrap_or(c.laps)),
                };
                course_card(hud, c, times, false, r, lit, u)
            });
        }
    }
}

/// A card's picture from the thumbnail sheet, cut to the rect's shape from
/// the middle of the 16:9 picture rather than stretched; the placeholder
/// until it has come in, or where there is none.
fn card_picture(hud: &mut Hud, thumbs: &Thumbs, key: &str, r: [f32; 4], lit: bool, u: f32) {
    let [x, y, pw, ph] = r;
    let p = pal();
    let wide = 16.0 / 9.0;
    let aspect = pw / ph.max(1.0);
    let part = if aspect < wide {
        let f = aspect / wide;
        [0.5 - f * 0.5, 0.0, 0.5 + f * 0.5, 1.0]
    } else {
        let g = wide / aspect;
        [0.0, 0.5 - g * 0.5, 1.0, 0.5 + g * 0.5]
    };
    match thumbs.cell(key) {
        Some((cell, a)) => {
            if a < 1.0 {
                cards::no_picture(hud, x, y, pw, ph, key, u);
            }
            hud.thumb_part(cell, x, y, pw, ph, a, part);
        }
        None => cards::no_picture(hud, x, y, pw, ph, key, u),
    }
    // The pictures not picked sit a little back.
    let shine = cards::glow([x, y, pw, ph], lit);
    if shine < 0.99 {
        hud.rect(x, y, pw, ph, with_a(p.plum, 0.25 * (1.0 - shine)));
    }
}

/// Step two: the drivers, each close up in the kart on a tall card. What
/// the picked one is goes in the foot.
pub fn draw_drivers(hud: &mut Hud, menu: &mut Menu, event: Event, thumbs: &Thumbs, w: f32, h: f32) {
    let u = unit(w, h);
    let p = pal();
    let ds = crate::launch::drivers();
    let at = menu.at.min(ds.len().saturating_sub(1));
    let foot = ds.get(at).map_or("", |(b, _)| crate::launch::driver_perk(b).says);
    cards::frame(
        hud,
        menu,
        &Frame {
            trail: &[TRAIL[0], TRAIL[1], event.title()],
            heading: "CHOOSE A DRIVER",
            steps: &event.steps(),
            step: STEP_DRIVER as usize,
            foot,
        },
        w,
        h,
    );
    card_row(hud, menu, ds.len(), at, &[DRIVER_BUTTON], 13.5 * u, ds.len(), w, h, |hud, i, r, lit| {
        let (build, title) = ds[i];
        cards::card_box(hud, r, lit, u);
        let [x, y, cw, ch] = r;
        let inset = (0.25 * u).max(1.0);
        let ph = (ch - 11.0 * u).floor();
        card_picture(hud, thumbs, &picture_key("driver", build), [x + inset, y + inset, cw - 2.0 * inset, ph], lit, u);
        // The name under it, as large as fits the card.
        let pad = 1.4 * u;
        let iw = cw - pad * 2.0;
        let name = title.to_uppercase();
        let base = line_type(u, lit);
        let fit = (iw / Hud::measure(base, &name).max(1.0)).min(1.0);
        let tt = Type::new(base.face, base.size * fit, base.track);
        let nw = Hud::measure(tt, &name);
        let by = y + inset + ph + 2.2 * u + tt.cap();
        hud.set_lit(tt, (x + (cw - nw) * 0.5).round(), by.round(), if lit { Ink::Grad(&p.lit) } else { Ink::Flat(p.ink_value) }, 0.8, &name);
        // What it is good at and bad at, a line each under the name.
        let perk = crate::launch::driver_perk(build);
        let mut ly = by + 2.6 * u;
        for (sign, text, ink) in [("+ ", perk.pro, PRO_INK), ("- ", perk.con, CON_INK)] {
            let line = format!("{sign}{text}");
            let base = Type::new(Face::Caps, 1.15 * u, 0.15);
            let fit = (iw / Hud::measure(base, &line).max(1.0)).min(1.0);
            let st = Type::new(base.face, base.size * fit, base.track);
            let lw = Hud::measure(st, &line);
            hud.set_lit(st, (x + (cw - lw) * 0.5).round(), (ly + st.cap()).round(), Ink::Flat(with_a(ink, if lit { 1.0 } else { 0.8 })), 0.6, &line);
            ly += 2.0 * u;
        }
    });
}

/// Step three: the karts, each with the driver picked in it and bars for
/// what it is good at. What the picked one is goes in the foot.
pub fn draw_karts(hud: &mut Hud, menu: &mut Menu, event: Event, l: &Launch, thumbs: &Thumbs, w: f32, h: f32) {
    let u = unit(w, h);
    let p = pal();
    let ks = karts();
    let at = menu.at.min(ks.len().saturating_sub(1));
    let foot = ks.get(at).map_or("", |k| k.about);
    cards::frame(
        hud,
        menu,
        &Frame {
            trail: &[TRAIL[0], TRAIL[1], event.title()],
            heading: "CHOOSE A KART",
            steps: &event.steps(),
            step: STEP_KART as usize,
            foot,
        },
        w,
        h,
    );
    let fill = bars(ks);
    let driver = driver_build(l);
    card_row(hud, menu, ks.len(), at, &kart_buttons(event), 28.0 * u, 3, w, h, |hud, i, r, lit| {
        let kart = &ks[i];
        cards::card_box(hud, r, lit, u);
        let [x, y, cw, ch] = r;
        let inset = (0.25 * u).max(1.0);
        let ph = (ch - 13.5 * u).clamp(6.0 * u, ((cw - 2.0 * inset) * 9.0 / 16.0).floor()).floor();
        let name = crate::launch::KARTS.get(i).map_or("kart", |k| k.0);
        card_picture(hud, thumbs, &picture_key(name, driver), [x + inset, y + inset, cw - 2.0 * inset, ph], lit, u);
        let pad = 2.0 * u;
        let (ix, iw) = (x + pad, cw - pad * 2.0);
        let tt = line_type(u, lit);
        let mut by = y + inset + ph + 1.8 * u + tt.cap();
        hud.set_lit(tt, ix, by, if lit { Ink::Grad(&p.lit) } else { Ink::Flat(p.ink_value) }, 0.8, &kart.title.to_uppercase());
        by += 1.8 * u;
        // The four stats in two columns of two.
        let st = Type::new(Face::Caps, 1.1 * u, 0.15);
        let vt = italic(u, 1.3);
        let gap = 2.0 * u;
        let colw = ((iw - gap) * 0.5).floor();
        let bh = (0.6 * u).max(3.0);
        let row_h = st.cap() + 0.8 * u + bh + 1.4 * u;
        for s in 0..4 {
            let cx = ix + (s % 2) as f32 * (colw + gap);
            let cy = by + (s / 2) as f32 * row_h;
            hud.set_lit(st, cx, cy + st.cap(), Ink::Flat(with_a(p.ink, 0.8)), 0.5, STAT_NAMES[s]);
            let v = match s {
                0 => format!("{:.0} km/h", kart.stats[0]),
                3 => format!("{:.0} kg", kart.stats[3]),
                _ => String::new(),
            };
            if !v.is_empty() {
                let vw = Hud::measure(vt, &v);
                hud.set_lit(vt, cx + colw - vw, cy + st.cap(), Ink::Flat(p.note), 0.5, &v);
            }
            let bar_y = cy + st.cap() + 0.8 * u;
            hud.rect(cx, bar_y, colw, bh, with_a(p.ink, 0.14));
            hud.grad_h(cx, bar_y, colw * fill[i][s], bh, with_a(p.coral, 0.95), with_a(p.mauve, 0.95));
        }
    });
}

/// A race world's picture of its track from overhead, if it has one
/// (`<world folder>/track.png`, a square shot from above the circuit).
pub fn track_picture(world: &str) -> Option<std::path::PathBuf> {
    Some(crate::worldload::world_dir(world).join("track.png")).filter(|p| p.is_file())
}

/// Step four: the event's options down the left, as the launch screen's
/// list, and to the right the course picked on a card (with the track from
/// overhead in it when `pic`: the page image holds `track_picture`), or the
/// cup's card.
#[allow(clippy::too_many_arguments)]
pub fn draw_race(hud: &mut Hud, menu: &mut Menu, l: &Launch, event: Event, cup: Option<&CupCard>, records: &Records, trophies: &Trophies, trials: &TrialBests, pic: bool, w: f32, h: f32) {
    let u = unit(w, h);
    let items = race_items(l, event);
    let help = items.get(menu.at).map(|i| i.help).filter(|h| !h.is_empty()).unwrap_or("Left and right to change, Enter to go");
    let line = match (event, cup) {
        (Event::Cup, Some(c)) => cup_summary(l, c),
        _ => summary(l),
    };
    let foot = format!("{help}\n{line}");
    let heading = match (event, cup) {
        (Event::Cup, Some(c)) => c.title.as_str(),
        (Event::Trial, _) => "TIME TRIAL",
        _ => "RACE",
    };
    crate::menu::draw_menu(hud, menu, heading, &items, &foot, crate::menu::Place::Left, w, h);
    // The steps line, over the list's own heading row.
    cards::steps(hud, menu, &event.steps(), STEP_OPTIONS as usize, w, h);
    let (cw, ch) = (30.0 * u, (h - 30.0 * u).min(56.0 * u));
    if w <= 58.0 * u + cw {
        return;
    }
    match (event, cup) {
        (Event::Cup, Some(c)) => cup_card(hud, c, trophies, [w - 7.0 * u - cw, 16.0 * u, cw, ch], false, u),
        _ => {
            if let Some(c) = courses().iter().find(|c| c.world == l.world) {
                let laps = opt(l, "laps").and_then(|(_, o)| l.value(&o).parse().ok()).unwrap_or(c.laps);
                // With the track's picture the card runs down to the foot.
                let ch = if pic { (h - 19.0 * u).max(ch) } else { ch };
                let times = if event == Event::Trial {
                    Times::Trial(trials.of(&c.world))
                } else {
                    Times::Race(records.best(&c.world), laps)
                };
                course_card(hud, c, times, pic, [w - 7.0 * u - cw, 16.0 * u, cw, ch], false, u);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every driver and kart card has its picture (tools/kart_cards.py),
    /// and every driver is a bot build.
    #[test]
    fn kart_cards_have_pictures() {
        let missing: Vec<_> = card_pictures().into_iter().filter(|(_, p)| !p.is_file()).map(|(_, p)| p).collect();
        assert!(missing.is_empty(), "no picture {missing:?}: run tools/kart_cards.py");
        assert_eq!(card_pictures().len(), crate::launch::drivers().len() * (1 + crate::launch::KARTS.len()));
        for (b, _) in crate::launch::drivers() {
            assert!(crate::brain::avatar::builds().contains(b), "{b} is not a bot build");
        }
    }

    /// A figure-eight crosses itself once; a ring never.
    #[test]
    fn crossings_are_counted() {
        let ring: Vec<Vec2> = (0..200).map(|i| Vec2::from_angle(i as f32 * std::f32::consts::TAU / 200.0) * 50.0).collect();
        assert_eq!(crossings(&ring), 0);
        let eight: Vec<Vec2> = (0..400)
            .map(|i| {
                let t = i as f32 * std::f32::consts::TAU / 400.0;
                Vec2::new(t.sin() * 60.0, (2.0 * t).sin() * 30.0)
            })
            .collect();
        assert_eq!(crossings(&eight), 1);
    }

    /// The race's worlds come back as course cards with a circuit drawn.
    #[test]
    fn every_race_world_has_a_card() {
        let cs = courses();
        assert!(cs.iter().any(|c| c.world == "peregrine"), "{:?}", cs.iter().map(|c| &c.world).collect::<Vec<_>>());
        for c in cs {
            assert!(c.length > 300.0 && c.line.len() > 100, "{}: {} m", c.world, c.length);
        }
        let k = cs.iter().find(|c| c.world == "vermilion").unwrap();
        assert_eq!(k.crossings, 1);
    }

    /// The bars set the karts apart: the heavy kart the heaviest and the
    /// quick one the quickest off the line.
    #[test]
    fn the_kart_bars_follow_the_specs() {
        let ks = karts();
        let b = bars(ks);
        // The cards stand in the order of `launch::KARTS`.
        let at = |n: &str| crate::launch::KARTS.iter().position(|(name, _)| *name == n).unwrap();
        assert!(b[at("kart_heavy")][3] > b[at("kart")][3] && b[at("kart")][3] > b[at("kart_quick")][3]);
        assert!(b[at("kart_quick")][1] > b[at("kart_heavy")][1]);
    }

    /// Every cup file reads, every course it names is a race world or
    /// clearly one still to build, and every course built is in a cup.
    #[test]
    fn the_cups_cover_the_courses() {
        let cs = cups();
        assert!(cs.len() >= 2, "{} cups", cs.len());
        for (i, c) in courses().iter().enumerate() {
            assert!(cs.iter().any(|cup| cup.slots.iter().any(|s| s.course == Some(i))), "{} is in no cup", c.world);
        }
        // No course twice in one cup, nor in two of the plain cups. A cup
        // with a sky by the lap (`library/cup_plans/`, the Opal Cup) races
        // courses from the others under its own weather.
        for c in cs.iter() {
            let mut own: Vec<&str> = c.slots.iter().map(|s| s.title.as_str()).collect();
            let n = own.len();
            own.sort();
            own.dedup();
            assert_eq!(own.len(), n, "{} has a course twice", c.name);
        }
        let root = crate::library::data_root();
        let plain = cs.iter().filter(|c| crate::race::sky::CupPlan::load(&root, &c.name).is_none());
        let all: Vec<&str> = plain.flat_map(|c| c.slots.iter().map(|s| s.title.as_str())).collect();
        let mut seen = all.clone();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), all.len(), "a course is in two cups");
    }

    /// A cup starts on its first built course, raced, with its courses in
    /// order and the first course's rivals.
    #[test]
    fn a_cup_starts_on_its_first_built_course() {
        let cup = cups().iter().find(|c| c.slots.iter().any(|s| s.course.is_none())).unwrap_or(&cups()[0]);
        let chosen = cup_chosen(&Launch::default(), cup).unwrap();
        let built = cup.built();
        assert_eq!(chosen.world, built[0].world);
        assert_eq!(chosen.game, GAME);
        let c = chosen.cup.unwrap();
        assert_eq!(c.stops.iter().map(|s| s.world.clone()).collect::<Vec<_>>(), built.iter().map(|c| c.world.clone()).collect::<Vec<_>>());
        assert_eq!(chosen.rivals, Some(built[0].rivals));
    }

    /// Every race world offers the time trial beside the race, with no
    /// rival or difficulty lines.
    #[test]
    fn a_race_world_offers_the_trial() {
        for c in courses() {
            let mut l = Launch::default();
            set_course(&mut l, &c.world, Event::Trial);
            assert_eq!(l.def().name, TRIAL, "{}", c.world);
            let ids: Vec<String> = crate::launch::options(&l.world, l.def()).into_iter().map(|o| o.id).collect();
            assert!(!ids.iter().any(|i| i == "rivals" || i == "difficulty"), "{}: {ids:?}", c.world);
            assert_eq!(l.resolve().mode, crate::launch::Mode::Race);
        }
    }
}
