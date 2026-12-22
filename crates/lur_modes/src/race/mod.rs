//! A race: laps of a world's circuit (event `circuit`) against bots, all in
//! the same vehicle (world.json `race`). Each person playing drives their own
//! car through their seat's `Ride` as anywhere else; the race places it on
//! the grid, holds it through the countdown, keeps everyone's laps, puts a
//! car that is stuck or over back on the track, and drives the rivals with
//! `vehicle::bot`.
//!
//! Karts are numbered people first: kart `h` for `h < humans` is seat `h`'s
//! (modes.rs `Seat`; seat 0 is `Game`'s own player), and the rivals follow,
//! rival `i` being kart `humans + i`. Whatever the race keeps for a person
//! (their laps, place, splits, keys, what the HUD shows them) is a `Pilot`,
//! one a seat.
//!
//! `Game` hands the race the rides after every fixed step (`tick`), because
//! an activity's own context has no ride in it and the people's cars live
//! there.

mod arms;
mod behind;
mod board;
pub mod brain;
mod course;
pub mod drivers;
mod feel;
mod fight;
mod hud;
mod intro;
mod laps;
pub mod mutators;
mod traps;
mod polish;
pub mod records;
pub mod sky;
mod start;
mod tally;
pub mod run;
#[cfg(test)]
pub(crate) mod tests;

use crate::juice::{Feel, Moments, RaceMoment as Moment};
use crate::modes::{Activity, ActivityCtx, Binding, Input, ModeId};
use crate::player::{MoveInput, Player};
use crate::ride::Ride;
use crate::vehicle::bot::{Driver, Place, Rival, Style, Track};
use crate::vehicle::seat::Rider;
use crate::vehicle::touch::{Met, SLAM};
use crate::vehicle::{ground, yaw_along, Controls, Handling, Spec, Vehicle};
use crate::world::fields::{Circuit, RaceDef};
use crate::world::store::Store;
pub use arms::ItemRules;
use arms::{Arms, Harm, Item, Slot};
use brain::{Brain, Lineup, Tier};
pub use crate::cup::Cup;
pub use start::{kart_race, start, Entry, KARTS, LEVELS};
pub use run::{Boss, Card, Report as RunReport, RunRace, Tune};
use glam::{Vec2, Vec3};
pub use hud::clock;
use hud::{ordinal, Map};
use laps::{put_back, verge, Laps};
use lur_ui::hud::Hud;
use polish::Polish;

/// Seconds of countdown on the grid.
const COUNTDOWN: f32 = 3.5;
/// After the player finishes, how long the rest have to come home.
const RUN_IN: f32 = 30.0;
/// Names the rivals go by, in their karts' colours (vehicle/draw.rs
/// `KART_COLOURS`, which the HUD draws them in too).
const NAMES: [&str; 7] = ["BLUE", "GREEN", "YELLOW", "PURPLE", "ORANGE", "CYAN", "PINK"];
/// The most rivals a race takes: eight karts on the grid.
pub const MAX_RIVALS: u32 = 7;
/// The most karts on a grid, people and rivals together.
pub const MAX_KARTS: usize = MAX_RIVALS as usize + 1;
/// Seconds going the wrong way round before the HUD says so.
const WRONG_AFTER: f32 = 1.0;
/// Seconds a new place must hold before it is told of.
const PLACE_HOLD: f32 = 0.5;
/// A drift's squeal (`engines`) by tier, before the first and at each of
/// three: how loud at a couple of metres, and its pitch, a whole tone up
/// each tier. Its held voice's key is this plus the kart.
const SQUEAL_GAIN: [f32; 4] = [0.4, 0.5, 0.58, 0.66];
const SQUEAL_PITCH: [f32; 4] = [0.9, 1.0, 1.122, 1.26];
const SQUEAL_KEY: u32 = 3000;
/// Hull points a rival must have lost to drive out of its way for a wrench.
const WRENCH_AT: f32 = 25.0;

/// One person at the wheel, as `tick` is handed them: their seat's ride,
/// which holds their car, and their body. In seat order.
pub struct Wheel<'a> {
    pub ride: &'a mut Ride,
    pub player: &'a mut Player,
}

/// What the race keeps for one person playing it: their laps and place, the
/// keys they hold, their splits and what their HUD shows. Kart `h` is
/// `pilots[h]`'s.
struct Pilot {
    laps: Laps,
    /// Their place as last told of, and the one it may have changed to:
    /// which, and for how long (`watch_place`).
    place: usize,
    place_new: (usize, f32),
    /// Their car as the HUD shows it, with how long its boost had left and
    /// its shield's flare.
    speed: f32,
    tier: u32,
    /// Which way their drift turns, 1 right, -1 left, 0 none.
    drift_dir: f32,
    boosting: bool,
    kick_was: f32,
    turned_was: f32,
    /// Their last landing's air time and the race clock at it, for a headless
    /// stop (`--race-until landed:N`).
    landed: (f32, f32),
    /// A bot driving their car (headless runs).
    autopilot: Option<Driver>,
    /// Their lap times so far, laps counted, and when the lap under way
    /// began.
    times: Vec<f32>,
    counted: i32,
    lap_start: f32,
    /// Seconds going the wrong way round, and which way to turn round (-1
    /// left, 1 right).
    wrong: f32,
    wrong_turn: f32,
    /// The autopilot backing out of where it is stuck, seconds left.
    auto_unstick: f32,
    /// The fire button, held this frame and last step, the right mouse
    /// button (use it ahead) the same, and the weapon the digits picked
    /// (`KART_ARMS=all`).
    trigger: bool,
    trigger_was: bool,
    ahead: bool,
    ahead_was: bool,
    pick: usize,
    /// The stick or the drive keys held back (fire behind), or the stick
    /// held forward (throw a dropped item ahead), as the button is pressed;
    /// and the look-behind held (Alt, or the right stick pressed).
    stick_back: bool,
    stick_ahead: bool,
    look_back: bool,
    /// The steering held, -1 left to 1 right: which way a ram dash goes.
    steer: f32,
    /// The throttle held on the grid: whether now, and the countdown's time
    /// when it was first held without letting go; and seconds left bogged
    /// down after jumping the start.
    gas: bool,
    gas_from: Option<f32>,
    bog: f32,
    /// The driver of their lap of honour.
    cruise: Option<Driver>,
    /// How much faster the polish under them makes them, for the HUD.
    my_polish: f32,
    /// Their splits: how many of the lap's sector lines they have crossed
    /// this lap, the best time to each from the start of a lap, and the
    /// last split against the best (seconds, negative quicker) with the
    /// race clock when it was taken, for the HUD.
    sectors: u32,
    best_split: Vec<f32>,
    split: Option<(f32, f32)>,
    /// Their car on the ground, for the minimap.
    my_pos: Vec2,
    /// What has happened to them, for their juice layer (juice/).
    moments: Moments,
    /// Whether their finish has gone to the records (`result`).
    reported: bool,
    /// Out of an ELIMINATION race and watching the leader until Enter or
    /// the end (`spectate`).
    watching: bool,
}

impl Pilot {
    fn new(best_split: Vec<f32>, autopilot: Option<Driver>) -> Pilot {
        Pilot {
            laps: Laps::default(),
            place: 0,
            place_new: (0, 0.0),
            speed: 0.0,
            tier: 0,
            drift_dir: 0.0,
            boosting: false,
            kick_was: 0.0,
            turned_was: 0.0,
            landed: (0.0, f32::MIN),
            autopilot,
            times: Vec::new(),
            counted: 0,
            lap_start: 0.0,
            wrong: 0.0,
            wrong_turn: 0.0,
            auto_unstick: 0.0,
            trigger: false,
            trigger_was: false,
            ahead: false,
            ahead_was: false,
            pick: 0,
            stick_back: false,
            stick_ahead: false,
            look_back: false,
            steer: 0.0,
            gas: false,
            gas_from: None,
            bog: 0.0,
            cruise: None,
            my_polish: 1.0,
            sectors: 0,
            best_split,
            split: None,
            my_pos: Vec2::ZERO,
            moments: Moments::fresh(),
            reported: false,
            watching: false,
        }
    }

    /// This frame's keys, as `Activity::frame` hands them over.
    fn keys(&mut self, input: &MoveInput, actions: &mut crate::modes::Actions) {
        self.gas = input.forward || input.throttle > 0.5;
        // The left stick or the drive keys held back fire behind (S also
        // brakes, so a tap of it with the button is enough); the stick held
        // forward, or the right mouse button in place of the left (W is held
        // to drive, so the keys can't say ahead), throws goo or a block
        // ahead. Alt or the right stick held looks behind, and what is fired
        // then goes behind too.
        self.stick_back = input.stick.y < -0.5 || (!input.pad && input.back);
        self.stick_ahead = input.pad && input.stick.y > 0.5;
        self.look_back = input.look;
        self.steer = if input.pad { input.stick.x } else { f32::from(u8::from(input.right)) - f32::from(u8::from(input.left)) };
        // The left button uses what the kart carries; with KART_ARMS=all the
        // digits pick the weapon.
        self.trigger = actions.take(Input::Fire);
        self.ahead = actions.take(Input::AltFire);
        if let Some(k) = actions.pick() {
            self.pick = k.saturating_sub(1) % Item::WEAPONS.len();
        }
    }
}

struct Bot {
    car: Vehicle,
    driver: Driver,
    laps: Laps,
    /// Running on ground that isn't loaded (too far from the player): moved
    /// along the centreline instead of driven, until the ground is there.
    ghost: bool,
    /// Seconds left backing out of where it is stuck.
    unstick: f32,
    /// The furthest it has got round, and seconds since it last got 10 m
    /// further: a kart rocking back and forth against something never
    /// counts as stopped, so this is what finds it stuck.
    best: f32,
    stuck_t: f32,
    /// Seconds under a loop or corkscrew without riding it.
    under: f32,
}

impl Bot {
    /// Past the finish: gone from the road, drawn, heard and touched by
    /// nobody.
    fn home(&self) -> bool {
        self.laps.finish.is_some()
    }
}

enum Phase {
    /// On the grid, counting down.
    Grid(f32),
    Racing,
    /// Everybody playing is home; the rivals have a while to finish.
    Done(f32),
}

/// What a race is built from, and all of one that outlives a restart: the
/// course and its laps, the karts' own specs (the player's, then each
/// rival's), the rivals' brain and the road's grip, where the vehicle models start,
/// the headless lineup, the weapons, how many races have started, and
/// whether a bot drives the player's car. Everything else in a `Race` is
/// made new from these by `Race::fresh`.
struct Setup {
    track: Track,
    gate: Option<f32>,
    checkpoints: Vec<f32>,
    laps: u32,
    spec: Spec,
    rivals: Vec<Spec>,
    brain: Brain,
    level: f32,
    base: usize,
    lineup: Option<Lineup>,
    arms: Arms,
    races: u64,
    /// Which people a bot drives for.
    autopilot: Vec<bool>,
    /// The cup this race is one of, as it stood when the race began.
    cup: Option<Cup>,
    saved: records::Saved,
    /// The course's props and zones (course.rs).
    course: course::Course,
    /// A time trial: no rivals and no item boxes, the clock and the ghost.
    trial: bool,
    /// The best trial lap on this course in this kart, which the ghost
    /// drives and the splits are against.
    best: Option<records::Ghost>,
    /// Who drives each kart (people first): a bot build sat in it, and the
    /// perk it brings (drivers.rs).
    riders: Vec<Rider>,
    perks: Vec<drivers::Perk>,
    /// How many people are playing: karts 0 to `humans - 1` are theirs.
    humans: usize,
    /// A cup's sky for each lap of this course (sky.rs), and whether the
    /// race is drawn mirrored (it changes nothing the race does but its
    /// minimap and its results).
    plan: Option<sky::CoursePlan>,
    mirror: bool,
    /// The race mutators on (mutators.rs), their hooks and their titles.
    hooks: Vec<Box<dyn mutators::Hook>>,
    titles: Vec<String>,
}

/// A time trial's ghost and what the lap being driven will leave of it.
struct Trial {
    /// The best lap so far in this kart, the saved one or one set since:
    /// what is written to the save folder.
    best: Option<records::Ghost>,
    /// The ghost raced against, where it is not `best` (`set_rival`): the
    /// fastest lap in another kart, or none at all. `follow` while the
    /// ghost is `best`.
    rival: Option<records::Ghost>,
    follow: bool,
    /// The ghost's kart, posed where it was this far into its lap.
    car: Option<Vehicle>,
    /// The lap being driven, sampled every `GHOST_DT` seconds, and its
    /// splits.
    path: Vec<[f32; 7]>,
    splits: Vec<f32>,
    /// A new best lap or trial to be written to the save folder.
    dirty: bool,
}

/// How long the podium stands before Enter goes on, so a held key doesn't
/// skip it.
const PODIUM_HOLD: f32 = 1.0;

pub struct Race {
    track: Track,
    /// How far the gantry's beam stands clear over the line, if the course
    /// has one: the countdown lights hang on it (feel.rs).
    gate: Option<f32>,
    laps: u32,
    spec: Spec,
    /// Each rival's kart as loaded. Its car's own spec changes with its tier,
    /// the polish and damage.
    rivals: Vec<Spec>,
    /// The rivals' brain (the launch screen's difficulty, `Brain::level`),
    /// and the share of the dry road's grip the weather leaves, which every
    /// driver trusts as much less.
    brain: Brain,
    level: f32,
    /// Where the vehicle models start in `Game::models`.
    base: usize,
    /// How many people are playing, and what the race keeps for each.
    humans: usize,
    pilots: Vec<Pilot>,
    bots: Vec<Bot>,
    phase: Phase,
    clock: f32,
    placed: bool,
    again: bool,
    /// What has happened that everybody is told of (the countdown), for
    /// each seat's juice layer as it next asks (juice/).
    shared: Vec<Moment>,
    /// Seconds into the run-in when a cup's race was scored.
    scored_at: Option<f32>,
    /// The weapons and items (arms.rs, fight.rs): what is in the air and the
    /// boxes, and by kart what has been done to it, what it carries, seconds
    /// to its next shot of a held weapon, which kart its rocket is after,
    /// and how long it has held its item.
    arms: Arms,
    harm: Vec<Harm>,
    /// What each kart did, for headless tuning runs (tally.rs), and the
    /// last of a rocket and goo it used, which a burst's hit is put down to.
    tally: Vec<tally::Tally>,
    last_blast: Vec<Item>,
    gains: Vec<tally::Gain>,
    slots: Vec<Slot>,
    /// The second item a driver with two slots carries (`Perk::slots`),
    /// moved up when the first is used.
    spare: Vec<Slot>,
    reload: Vec<f32>,
    targets: Vec<Option<usize>>,
    held_t: Vec<f32>,
    /// Each kart's brain (a person's for their autopilot), its tier this
    /// race, its own top speed, power and drive force before the tier, and
    /// the brains' names in a headless lineup (`KART_BRAINS`).
    brains: Vec<Brain>,
    tiers: Vec<Tier>,
    raw: Vec<(f32, f32, f32)>,
    lineup: Option<Lineup>,
    /// Races started, which shuffles the tiers between them.
    races: u64,
    /// Each item box's place round the track and off the centreline.
    box_at: Vec<(f32, f32)>,
    /// Seconds each kart has been in another's slipstream (feel.rs), and
    /// its slingshot after pulling out of one: seconds left, and the
    /// share of the slipstream's push it had as it left.
    draft: Vec<f32>,
    sling: Vec<(f32, f32)>,
    /// The kart each kart is in the slipstream of this step, for the air
    /// ribbons.
    towing: Vec<Option<usize>>,
    /// The walk down the grid before the countdown (intro.rs): seconds into
    /// it, whether Space is held to skip it, and the kart on the screen.
    walk: Option<f32>,
    skip_walk: bool,
    walk_who: usize,
    /// The bursts and glitter waiting for the particles, and seconds to the
    /// next glitter.
    fx: Vec<crate::fx::Cue>,
    trail: f32,
    /// The racing line wearing in (polish.rs), and each kart's own top
    /// speed, power and drive force before polish scales them.
    polish: Polish,
    bases: Vec<(f32, f32, f32)>,
    /// The person whose finish last went to the records (`result`), for
    /// `beat` to tell.
    reported_by: usize,
    /// A new race wants the world as built: everything the last one did to
    /// it (polish, goo, blocks) is wiped, as an arena is between matches
    /// (`Activity::wants_world_clean`, `Streamer::clear_edits`).
    clean_world: bool,
    /// The countdown's last second beeped.
    beeped: u32,
    /// Where the splits are taken round the lap: the track's checkpoints,
    /// or a third and two thirds of the way round.
    split_at: Vec<f32>,
    /// The lap distances a lap must pass in order (the track's checkpoints;
    /// empty for a circuit without).
    checkpoints: Vec<f32>,
    /// Checkpoints, every `check_every` metres round: when each kart passed
    /// each one, counting on through the laps. The standings' gaps are
    /// timed between karts at the last checkpoint both have passed, and
    /// change only as checkpoints are passed.
    checks: Vec<Vec<f32>>,
    check_every: f32,
    map: Map,
    /// The cup this race is one of (cup.rs): as it stood at the start, for
    /// a restart; as it stands, scored once everyone is home; and the cup
    /// on its next course, once Enter asks for it (`take_next`).
    cup_was: Option<Cup>,
    cup: Option<Cup>,
    next: Option<Cup>,
    /// What its records, ghost and trophy are kept under (records.rs).
    pub(super) saved: records::Saved,
    /// A finished cup: seconds the podium has stood, once Enter asks for it
    /// after the last race; whether the finish has gone to the trophies; and
    /// whether Enter on the podium asked to leave (`take_leave`).
    podium: Option<f32>,
    cup_reported: bool,
    leave: bool,
    /// The course's smashable props, wind, gravity and floods (course.rs).
    course: course::Course,
    /// A time trial, and its ghost (None in a race). Its lap and ghost are
    /// seat 0's: a guest in a trial drives along, untimed against it.
    trial: Option<Trial>,
    /// Who drives each kart, people first (vehicle/seat.rs), and the perk
    /// each driver brings (drivers.rs).
    riders: Vec<Rider>,
    perks: Vec<drivers::Perk>,
    /// The cup's sky by the lap on this course (sky.rs) as written and as
    /// this race runs it, the share of the dry road's grip every kart has
    /// now, and a line for each switch, for headless runs.
    plan: Option<sky::CoursePlan>,
    sky: Option<sky::SkyPlan>,
    grip_now: f32,
    sky_log: Vec<String>,
    /// Drawn mirrored left to right (the game's MIRROR).
    mirror: bool,
    /// The results board (board.rs): whether its reveal was skipped, which
    /// page shows, whether the juice layer stages it (None until it is
    /// first drawn), and how many of its steps have been told.
    board_skip: bool,
    board_page: u8,
    staged: std::cell::Cell<Option<bool>>,
    board_told: usize,
    podium_told: usize,
    /// The run this race is an event of, if any (run.rs).
    run: Option<Box<run::RunState>>,
    /// The race mutators on (mutators.rs): their hooks, taken out while one
    /// runs, and the titles the card and the board name.
    hooks: Vec<Box<dyn mutators::Hook>>,
    titles: Vec<String>,
    /// Hits this step, by kart on kart (an item, a slam, a dash), for the
    /// hooks.
    hits: Vec<(usize, usize)>,
    /// Karts out of the race (ELIMINATION), in the order they went.
    gone: Vec<Gone>,
    /// The karts on the grid, front first.
    grid: Vec<usize>,
    /// Who led last step, since when, and how often the lead changed
    /// hands for a second or more, for headless runs.
    lead: (Option<usize>, f32, Option<usize>),
    lead_changes: u32,
    /// A headless run's stretch of lap (metres round) driven at full
    /// throttle by the autopilot (`--kart-flat`).
    flat: Option<(f32, f32)>,
}

/// How a race stands for one person (`Race::pulse`).
#[derive(Clone, Copy, Debug)]
pub struct Pulse {
    /// The countdown is over.
    pub begun: bool,
    /// They have finished.
    pub home: bool,
    pub last_lap: bool,
    /// Their place, from 1, of how many.
    pub place: usize,
    pub field: usize,
    /// Their speed as a share of the kart's top speed, 0 to 1.
    pub pace: f32,
}

/// A kart out of an ELIMINATION race: which, on what lap, and when.
#[derive(Clone, Copy, Debug)]
pub(super) struct Gone {
    pub k: usize,
    pub lap: u32,
    pub at: f32,
}

impl Race {
    /// A race on `circuit` for `humans` people, each in `spec`, rival `i` in
    /// `rivals[i]` (a mix of karts in a kart race), driven by `brain` (the
    /// launch screen's difficulty, `Brain::level`), on a road whose grip the
    /// weather has brought down to `grip` of the dry: every kart's tyres,
    /// and what the rivals trust of them. The rivals fill the grid's eight
    /// places after the people.
    ///
    /// `driver` is the build seat 0's kart is driven by (avatar.rs
    /// `builds`); None draws it at random like the rivals'. The other seats'
    /// are drawn.
    #[allow(clippy::too_many_arguments)]
    pub fn new(def: &RaceDef, circuit: &Circuit, spec: Spec, rivals: Vec<Spec>, brain: Brain, grip: f32, base: usize, driver: Option<usize>, humans: usize, lib: &crate::library::Library) -> Race {
        let humans = humans.clamp(1, MAX_KARTS);
        let wet = |mut s: Spec| {
            s.grip *= grip;
            s
        };
        let spec = wet(spec);
        // A rival with no kart of its own drives the player's.
        // A game with no rivals (library/games/time_trial.json) is a time
        // trial: the player alone, with nothing in the boxes.
        let trial = def.rivals == 0;
        let n = if trial { 0 } else { (def.rivals.clamp(1, MAX_RIVALS) as usize).min(MAX_KARTS - humans) };
        let rivals: Vec<Spec> = (0..n).map(|i| rivals.get(i).cloned().map(wet).unwrap_or_else(|| spec.clone())).collect();
        let track = Track::of(circuit);
        let length = track.length;
        // A bot build at the wheel of each kart, its uniform in the kart's
        // colour: seat 0's as chosen, the rest drawn at random.
        let av = crate::brain::avatar::build(Some(lib), &mut crate::models::palette());
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos());
        // RACE_BUILD=N puts every driver in build N (avatar.rs `builds`), for
        // a look at one in a kart.
        let fixed = lur_base::knob::RACE_BUILD.parse::<usize>();
        // The player's own choice of driver, and the rivals in the others
        // where there are others to draw from.
        let mine = driver.filter(|b| *b < av.bots);
        let (riders, perks): (Vec<Rider>, Vec<drivers::Perk>) = (0..humans + n)
            .map(|k| {
                let drawn = |k: u32| av.bot_build(seed.wrapping_add(k.wrapping_mul(0x2545_f491)));
                let build = match (fixed, k, mine) {
                    (Some(b), _, _) => b,
                    (None, 0, Some(b)) => b,
                    (None, _, Some(b)) if av.bots > 1 => (0..8).map(|t| drawn(k as u32 + t * 97)).find(|d| *d != b).unwrap_or((b + 1 + k % (av.bots - 1)) % av.bots),
                    _ => drawn(k as u32),
                };
                // KART_DRIVERS=racer,armour,...: each kart's driver, the
                // people's first, for headless tuning runs.
                let seat = lur_base::knob::KART_DRIVERS.get().and_then(|v| v.split(',').nth(k).map(|s| format!("bot_{}", s.trim())));
                let build = seat.and_then(|s| crate::brain::avatar::builds().iter().position(|b| *b == s)).unwrap_or(build);
                let perk = drivers::Perk::of_build(crate::brain::avatar::builds().get(build).copied().unwrap_or(""));
                (Rider::new(av.body(build), crate::vehicle::draw::kart_colour(k)), perk)
            })
            .unzip();
        // Each driver's drift is its kart's, fitted to the driver (a
        // person's when their kart is put on the grid, `spec_of`).
        let rivals: Vec<Spec> = rivals.into_iter().enumerate().map(|(i, s)| perks[humans + i].fit(s)).collect();
        let mut arms = Arms::new(lib, &track, &circuit.items, tally::rules(def.items.clone().unwrap_or_default()));
        if trial {
            arms.boxes.clear();
        }
        Race::fresh(Setup {
            track,
            gate: circuit.gate,
            checkpoints: circuit.checkpoints.clone(),
            laps: def.laps.max(1),
            spec,
            rivals,
            brain,
            level: grip,
            base,
            lineup: Lineup::from_env(),
            arms,
            races: 0,
            autopilot: vec![false; humans],
            cup: None,
            saved: records::Saved::default(),
            trial,
            best: None,
            riders,
            perks,
            humans,
            plan: None,
            mirror: false,
            hooks: Vec::new(),
            titles: Vec::new(),
            course: course::Course::new(
                circuit.zones.clone(),
                circuit.smash.clone(),
                circuit
                    .zones
                    .iter()
                    .filter(|z| !z.mat.is_empty())
                    .find_map(|z| lib.material(&z.mat))
                    .or(lib.engine().river_water),
                circuit.walls.clone(),
                length,
            ),
        })
    }

    /// Make this race one of a cup's.
    pub fn set_cup(&mut self, cup: Option<Cup>) {
        self.cup_was = cup.clone();
        self.cup = cup;
    }

    /// Race this course under a cup's sky by the lap (sky.rs).
    pub fn set_plan(&mut self, plan: Option<sky::CoursePlan>) {
        self.sky = plan.as_ref().and_then(|c| sky::SkyPlan::new(c, self.laps));
        self.plan = plan;
        self.grip_now = self.level;
    }

    /// Draw the race mirrored left to right: its minimap turns over with
    /// the world, and the results say so.
    pub fn set_mirror(&mut self, on: bool) {
        self.mirror = on;
    }

    /// Race with the race mutators `on` (mutators.rs), on world `world`. A
    /// race with any saves no records.
    pub fn set_mutators(&mut self, on: &[crate::world::fields::MutatorOn], world: &str) {
        self.hooks = mutators::hooks_of(on, world);
        self.titles = on.iter().map(|m| m.title.clone()).collect();
    }

    /// Whether any race mutator is on.
    pub fn mutated(&self) -> bool {
        !self.titles.is_empty()
    }

    /// The titles of the mutators on, for headless runs and the board.
    pub fn mutator_titles(&self) -> &[String] {
        &self.titles
    }

    /// Drive the autopilot at full throttle, no brake, between these lap
    /// distances (a headless run's `--kart-flat`).
    pub fn set_flat(&mut self, span: Option<(f32, f32)>) {
        self.flat = span;
    }

    /// Run `f` with the hooks taken out, so it can be handed the race.
    fn with_hooks(&mut self, f: impl FnOnce(&mut Race, &mut Vec<Box<dyn mutators::Hook>>)) {
        let mut hooks = std::mem::take(&mut self.hooks);
        f(self, &mut hooks);
        self.hooks = hooks;
    }

    /// The share of gravity a kart in the air feels under the mutators.
    fn air_gravity(&self) -> f32 {
        self.hooks.iter().map(|h| h.air_gravity()).product()
    }

    /// Whether kart `k` may take from the boxes.
    fn takes_items(&self, k: usize) -> bool {
        self.hooks.iter().all(|h| h.takes_items(k))
    }

    /// The kart the rivals go after first, if a mutator names one.
    fn wanted(&self) -> Option<usize> {
        self.hooks.iter().find_map(|h| h.wanted())
    }

    /// Whether rival `k` should spend what it has now.
    fn hurry(&self, k: usize) -> bool {
        self.hooks.iter().any(|h| h.hurry(self, k))
    }

    /// Kart `k` out of the race (ELIMINATION): it takes the last place
    /// still open, goes in a wreck's burst, and leaves the road. A person
    /// out watches the leader (`spectate`).
    pub(super) fn eliminate(&mut self, w: &mut [Wheel], k: usize) {
        let place = self.karts() - self.gone.len();
        let lap = self.laps_of(k).lap(self.track.length, self.laps);
        self.gone.push(Gone { k, lap, at: self.clock });
        let at = match self.bot_of(k) {
            Some(i) => self.bots[i].car.pos(),
            None => w.get(k).and_then(|wh| wh.ride.car()).map_or(Vec3::ZERO, |c| c.pos()),
        } + Vec3::Y * 0.6;
        crate::noises::emit(crate::noises::Noise::at(crate::noises::Kind::Slam, at, 1.0));
        for (name, amount) in [("burst_flash", 1.5), ("kart_chips", 4.0), ("burst_sparks", 2.5), ("landing_dust", 2.0)] {
            self.course.burst(name, at, amount);
        }
        match self.bot_of(k) {
            Some(i) => self.bots[i].laps.finish = Some(self.clock),
            None => {
                let p = &mut self.pilots[k];
                p.laps.finish = Some(self.clock);
                p.watching = true;
                if let Some(wh) = w.get_mut(k) {
                    wh.ride.hide = true;
                    wh.ride.jolt(14.0);
                }
            }
        }
        for h in 0..self.humans {
            let m = Moment::Out { rival: self.rival(k), mine: h == k, ordinal: ordinal(place) };
            self.pilots[h].moments.push(m);
        }
    }

    /// Whether `what` is happening now, for a headless run to stop on for
    /// a shot: "out" a kart near seat 0 just eliminated, "me-out" seat 0
    /// out a moment, "bounty" the bounty kart a little way ahead of seat 0,
    /// or what a mutator says ("danger", "final-two").
    pub fn stop_for(&self, what: &str) -> bool {
        let gap = |k: usize| self.laps_of(k).progress - self.laps_of(0).progress;
        match what {
            "out" => self.gone.last().is_some_and(|g| g.k != 0 && (0.3..1.0).contains(&(self.clock - g.at)) && gap(g.k).abs() < 150.0),
            // The card on the grid, in a cup from its second race.
            "card" => matches!(self.phase, Phase::Grid(t) if t < 2.5) && self.cup.as_ref().is_none_or(|c| !c.results.is_empty()),
            "me-out" => self.gone.iter().any(|g| g.k == 0 && self.clock - g.at > 2.0),
            "bounty" => self.wanted().is_some_and(|k| k != 0 && (6.0..30.0).contains(&gap(k))),
            // The markers for karts behind (behind.rs): exactly one,
            // "behind:N" at least N, "passing" one about to pass.
            "behind" => self.clock > 4.0 && self.behind(0).len() == 1,
            "passing" => self.clock > 4.0 && self.behind(0).iter().any(|m| m.passing),
            // Seat 0's drift at "drift:N" or above, a slipstream charging
            // past half ("draft"), its slingshot just fired, and a boost
            // just begun: seat 0's ("boost"), or a rival's a little way
            // ahead of it ("boost-rival").
            "draft" => self.clock > 5.0 && self.draft_charge(0) > 0.6 && self.towing.first().copied().flatten().is_some(),
            "slingshot" => self.sling.first().is_some_and(|s| s.0 > 0.0) && self.pilots[0].laps.finish.is_none(),
            "boost" => self.pilots[0].boosting && self.pilots[0].kick_was > 0.6 && self.pilots[0].laps.finish.is_none(),
            "boost-rival" => self.bots.iter().enumerate().any(|(i, b)| b.car.kick_t > 0.6 && !b.ghost && (4.0..25.0).contains(&gap(self.humans + i))),
            // Seat 0 came down from N seconds or more of air, a moment ago:
            // "landed:N:S" stops S seconds after (default 0.12).
            _ if what.starts_with("landed:") => {
                let mut it = what[7..].split(':').map(|s| s.parse::<f32>().ok());
                let (n, s) = (it.next().flatten().unwrap_or(1.0), it.next().flatten().unwrap_or(0.12));
                let (air, at) = self.pilots[0].landed;
                let since = self.clock - at;
                air >= n && since >= s && since < s + 0.1
            }
            _ if what.starts_with("behind:") => self.clock > 4.0 && what[7..].parse::<usize>().is_ok_and(|n| self.behind(0).len() >= n),
            _ if what.starts_with("drift:") => what[6..].parse::<u32>().is_ok_and(|n| self.pilots[0].tier >= n),
            // A rival a little way ahead of seat 0 drifting at tier N or above.
            _ if what.starts_with("drift-rival:") => what[12..]
                .parse::<u32>()
                .is_ok_and(|n| self.bots.iter().enumerate().any(|(i, b)| !b.ghost && b.car.drift_tier() >= n && (3.0..20.0).contains(&gap(self.humans + i)))),
            _ => self.hooks.iter().any(|h| h.flag(self, what)),
        }
    }

    /// Whether kart `k` is out of the race (ELIMINATION).
    fn is_gone(&self, k: usize) -> bool {
        self.gone.iter().any(|g| g.k == k)
    }

    /// Person `h`, out, watches the leader from behind: the camera the race
    /// sets (`Ride::shot`), their own kart parked and not drawn.
    fn spectate(&mut self, h: usize, ride: &mut Ride, store: &Store) {
        ride.hold = true;
        ride.hide = true;
        let lead = self.standings().into_iter().find(|s| s.2.is_none() && !self.is_gone(s.0)).map(|s| s.0);
        let car = lead.and_then(|k| self.bot_of(k)).map(|i| (self.bots[i].car.pos(), self.bots[i].car.forward(), self.bots[i].laps.place.map_or(0.0, |p| p.s)));
        let Some((pos, fwd, s)) = car else { return };
        // The kart, not drawn, kept on the road a little behind the leader,
        // so the world is loaded where the camera looks and the leader is
        // driven, not carried round out of sight.
        if let Some(mine) = ride.car_mut().filter(|c| c.pos().distance(pos) > 30.0) {
            put_back(mine, &self.track, (s - 15.0).rem_euclid(self.track.length), store);
        }
        let flat = Vec3::new(fwd.x, 0.0, fwd.z).normalize_or(Vec3::Z);
        let eye = pos - flat * 7.5 + Vec3::Y * 3.2;
        let aim = pos + flat * 5.0 + Vec3::Y * 0.8;
        let (e0, a0) = ride.shot.map_or((eye, aim), |s| s[1]);
        // Eased after it, so a bump does not shake the view.
        let (e1, a1) = (e0.lerp(eye, 0.2), a0.lerp(aim, 0.25));
        ride.shot = Some([(e0, a0), (e1, a1)]);
        let _ = h;
    }

    /// The lines the sky's switches left, once, for headless runs.
    pub fn sky_lines(&mut self) -> Vec<String> {
        std::mem::take(&mut self.sky_log)
    }

    /// The cup on its next course, once the player has asked for it on the
    /// results: main.rs loads that course with it.
    pub fn take_next(&mut self) -> Option<Cup> {
        self.next.take()
    }

    /// Back to the grid for the race again (the pause menu's RESTART RACE,
    /// Enter on the results): a new race from the same `Setup`, with nothing
    /// of the last one in it.
    pub fn restart(&mut self) {
        let run = self.run.take();
        let rival = self.trial.as_ref().filter(|t| !t.follow).map(|t| (t.rival.clone(), t.car.as_ref().map(|c| c.spec.clone())));
        *self = Race::fresh(Setup {
            track: self.track.clone(),
            gate: self.gate,
            checkpoints: self.checkpoints.clone(),
            laps: self.laps,
            spec: self.spec.clone(),
            rivals: self.rivals.clone(),
            brain: self.brain,
            level: self.level,
            base: self.base,
            lineup: self.lineup.clone(),
            arms: self.arms.fresh(),
            races: self.races,
            autopilot: self.pilots.iter().map(|p| p.autopilot.is_some()).collect(),
            cup: self.cup_was.clone(),
            saved: self.saved.clone(),
            course: self.course.fresh(),
            trial: self.trial.is_some(),
            best: self.trial.as_ref().and_then(|t| t.best.clone()),
            riders: self.riders.clone(),
            perks: self.perks.clone(),
            humans: self.humans,
            plan: self.plan.clone(),
            mirror: self.mirror,
            hooks: std::mem::take(&mut self.hooks),
            titles: self.titles.clone(),
        });
        if let Some((g, spec)) = rival {
            self.set_rival(g.zip(spec));
        }
        self.run_restarted(run);
    }

    /// A race not yet on its grid (`place_all` puts it there at the next
    /// step): every kart, timer, item and note as a race starts with them.
    fn fresh(setup: Setup) -> Race {
        let Setup {
            track,
            gate,
            checkpoints,
            laps,
            spec,
            rivals,
            brain,
            level,
            base,
            lineup,
            arms,
            races,
            autopilot,
            cup,
            saved,
            course,
            trial,
            best,
            riders,
            perks,
            humans,
            plan,
            mirror,
            hooks,
            titles,
        } = setup;
        let sky = plan.as_ref().and_then(|c| sky::SkyPlan::new(c, laps));
        let n = rivals.len();
        let split_at = if checkpoints.is_empty() {
            vec![track.length / 3.0, track.length * 2.0 / 3.0]
        } else {
            checkpoints.clone()
        };
        // A trial's splits are against its best lap from the start.
        let best_split: Vec<f32> = (0..split_at.len()).map(|k| best.as_ref().and_then(|g| g.splits.get(k).copied()).unwrap_or(f32::MAX)).collect();
        let trial = trial.then(|| Trial {
            car: best.as_ref().map(|_| Vehicle::new(spec.clone(), Vec3::ZERO, 0.0)),
            best,
            rival: None,
            follow: true,
            path: Vec::new(),
            splits: Vec::new(),
            dirty: false,
        });
        // The rivals all race as the style bred for this vehicle (karts have
        // their own, fitted to each kart), with their brain's shares of it.
        // What sets them apart is their tier (`place_all`): a third of them
        // a little faster, a third a little slower.
        // A person's kart, when a bot drives it, has the default brain.
        let brains: Vec<Brain> = (0..humans + n).map(|k| lineup.as_ref().and_then(|l| l.brains.get(k).copied()).unwrap_or(if k < humans { Brain::default() } else { brain })).collect();
        let bots: Vec<Bot> = rivals
            .iter()
            .enumerate()
            .map(|(i, theirs)| {
                let style = perks[humans + i].style(driver_style(theirs, brains[humans + i], level));
                Bot {
                    car: Vehicle::new(theirs.clone(), Vec3::ZERO, 0.0),
                    driver: Driver::new(style),
                    laps: Laps::default(),
                    ghost: false,
                    unstick: 0.0,
                    best: f32::MIN,
                    stuck_t: 0.0,
                    under: 0.0,
                }
            })
            .collect();
        let map = Map::new(&track);
        let check_every = (track.length / (track.length / CHECK_M).round().max(4.0)).max(1.0);
        let box_at = arms.boxes.iter().map(|b| track.place(b.at, None)).map(|p| (p.s, p.off)).collect();
        let own = |s: &Spec| (s.top_speed, s.power, s.force);
        let bases: Vec<(f32, f32, f32)> = std::iter::repeat_n(own(&spec), humans).chain(rivals.iter().map(own)).collect();
        let pilots = (0..humans).map(|h| Pilot::new(best_split.clone(), autopilot.get(h).copied().unwrap_or(false).then(|| Driver::new(perks[h].style(driver_style(&spec, brains[h], level)))))).collect();
        Race {
            raw: bases.clone(),
            tiers: vec![Tier::Normal; humans + n],
            brains,
            lineup,
            races,
            rivals,
            brain,
            level,
            box_at,
            polish: Polish::fresh(),
            bases,
            reported_by: 0,
            clean_world: false,
            arms,
            harm: Vec::new(),
            tally: Vec::new(),
            last_blast: Vec::new(),
            gains: Vec::new(),
            slots: Vec::new(),
            spare: Vec::new(),
            reload: Vec::new(),
            targets: Vec::new(),
            held_t: Vec::new(),
            draft: Vec::new(),
            sling: Vec::new(),
            towing: Vec::new(),
            walk: None,
            skip_walk: false,
            walk_who: 0,
            fx: Vec::new(),
            trail: 0.0,
            map,
            beeped: 0,
            split_at,
            checkpoints,
            checks: Vec::new(),
            check_every,
            track,
            gate,
            cup_was: cup.clone(),
            saved,
            cup,
            next: None,
            podium: None,
            cup_reported: false,
            leave: false,
            trial,
            laps,
            spec,
            base,
            humans,
            pilots,
            bots,
            phase: Phase::Grid(COUNTDOWN),
            clock: 0.0,
            placed: false,
            again: false,
            shared: Vec::new(),
            scored_at: None,
            course,
            riders,
            perks,
            plan,
            sky,
            grip_now: level,
            sky_log: Vec::new(),
            mirror,
            board_skip: false,
            board_page: 0,
            staged: std::cell::Cell::new(None),
            board_told: 0,
            podium_told: 0,
            run: None,
            hooks,
            titles,
            hits: Vec::new(),
            gone: Vec::new(),
            grid: Vec::new(),
            lead: (None, 0.0, None),
            lead_changes: 0,
            flat: None,
        }
    }

    /// Let a bot drive every person's car, as the rivals drive (headless
    /// runs).
    pub fn autopilot(&mut self) {
        for h in 0..self.humans {
            self.autopilot_seat(h);
        }
        // The grid was placed before the bot took over: no walk after all.
        if !self.walks() {
            self.walk = None;
        }
    }

    /// How many people are playing.
    /// Let a bot drive person `h`'s car: a guest with no controls of their
    /// own, or every person in a headless run.
    pub fn autopilot_seat(&mut self, h: usize) {
        if h < self.humans {
            let style = self.perks[h].style(driver_style(&self.spec, self.brains[h], self.level));
            self.pilots[h].autopilot = Some(Driver::new(style));
        }
    }

    pub fn humans(&self) -> usize {
        self.humans
    }

    /// How the race stands for seat 0, for the music (sound/mood.rs).
    pub fn pulse(&self) -> Pulse {
        let me = &self.pilots[0];
        let place = self.standings().iter().position(|s| s.0 == 0).map_or(1, |p| p + 1);
        Pulse {
            begun: !matches!(self.phase, Phase::Grid(_)),
            home: me.laps.finish.is_some() || matches!(self.phase, Phase::Done(_)),
            last_lap: self.trial.is_none() && self.laps > 1 && me.laps.lap(self.track.length, self.laps) == self.laps,
            place,
            field: self.karts(),
            pace: (me.speed / self.spec.top_speed.max(1.0)).clamp(0.0, 1.0),
        }
    }

    /// Kart `k`'s rival, if it is one: its place in `bots`.
    fn bot_of(&self, k: usize) -> Option<usize> {
        k.checked_sub(self.humans).filter(|&i| i < self.bots.len())
    }

    /// Rival `i`'s kart number.
    fn bot_k(&self, i: usize) -> usize {
        self.humans + i
    }

    /// How many karts are racing, people and rivals.
    fn karts(&self) -> usize {
        self.humans + self.bots.len()
    }

    /// Whether kart `k` is a rival carried round out of sight (`Bot::ghost`).
    fn ghosted(&self, k: usize) -> bool {
        self.bot_of(k).is_some_and(|i| self.bots[i].ghost)
    }

    /// Person `h`'s kart as loaded, fitted to their driver.
    fn spec_of(&self, h: usize) -> Spec {
        self.perk(h).fit(self.spec.clone())
    }

    /// Whether everybody playing is home.
    fn all_in(&self) -> bool {
        self.pilots.iter().all(|p| p.laps.finish.is_some() && !p.watching)
    }

    /// Who leads, and a change of hands once a new leader has held it a
    /// second, counted for headless runs.
    fn lead_step(&mut self, dt: f32) {
        let leader = self.standings().first().filter(|s| s.2.is_none()).map(|s| s.0);
        if leader != self.lead.0 {
            self.lead.0 = leader;
            self.lead.1 = 0.0;
        } else {
            self.lead.1 += dt;
            if self.lead.1 >= 1.0 && leader != self.lead.2 {
                if self.lead.2.is_some() {
                    self.lead_changes += 1;
                }
                self.lead.2 = leader;
            }
        }
    }

    /// Every kart in the air feels the mutators' share of its gravity
    /// (LOW GRAVITY), on top of the course's own; on the ground and on a
    /// ribbon it feels the course's alone.
    fn air_step(&mut self, w: &mut [Wheel]) {
        let air = self.air_gravity();
        let own = self.course.sets_gravity();
        let set = |car: &mut Vehicle| {
            let course = if own { car.gravity_k } else { 1.0 };
            car.gravity_k = mutators::air_factor(course, air, car.grounded, car.riding());
        };
        if air == 1.0 && !own {
            return;
        }
        for wh in w.iter_mut() {
            if let Some(car) = wh.ride.car_mut() {
                set(car);
            }
        }
        for b in self.bots.iter_mut().filter(|b| !b.ghost) {
            set(&mut b.car);
        }
    }

    /// Each kart's finish, for a headless lineup (`KART_BRAINS`): place,
    /// kart, brain, tier, its kart's name and its time (or distance run).
    pub fn result_lines(&self) -> Vec<String> {
        self.standings()
            .iter()
            .enumerate()
            .map(|(place, &(who, p, fin))| {
                let brain = self.lineup.as_ref().and_then(|l| l.names.get(who)).map_or("default", |n| n.as_str());
                let kart = match self.bot_of(who) {
                    None => &self.spec.name,
                    Some(i) => &self.bots[i].car.spec.name,
                };
                let time = match self.gone.iter().find(|g| g.k == who) {
                    Some(g) => format!("out lap {} {:.2}", g.lap, g.at),
                    None => fin.map_or(format!("dnf {p:.0}m"), |t| format!("{t:.2}")),
                };
                format!("RESULT {} {who} {brain} {} {kart} {time}", place + 1, self.tiers.get(who).map_or('N', |t| t.letter()))
            })
            .collect()
    }

    /// How often the lead changed hands, the karts out, the grid (front
    /// first), the bounties paid and the mutators on, one line for headless
    /// runs.
    pub fn lead_line(&self) -> String {
        let out: Vec<String> = self.gone.iter().map(|g| format!("{}@lap{}", self.name(g.k), g.lap)).collect();
        let titles = if self.titles.is_empty() { "none".to_string() } else { self.titles.join(", ") };
        let grid: Vec<&str> = self.grid.iter().map(|&k| self.name(k)).collect();
        let paid: u32 = self.tally.iter().map(|t| t.bounties).sum();
        format!("LEAD changes {}  out [{}]  grid [{}]  bounties {paid}  mutators {titles}", self.lead_changes, out.join(" "), grid.join(" "))
    }

    /// What each kart did (tally.rs), a `STATS` line each, for the same
    /// headless runs as `result_lines`.
    pub fn stats_lines(&mut self) -> Vec<String> {
        self.tally
            .iter_mut()
            .enumerate()
            .map(|(k, t)| {
                t.close();
                format!("STATS {k} {}", serde_json::to_string(t).unwrap_or_default())
            })
            .collect()
    }

    /// Whether every kart is home, or the time after the people's finish is
    /// up.
    pub fn all_home(&self) -> bool {
        matches!(self.phase, Phase::Done(t) if t > RUN_IN) || (self.all_in() && self.bots.iter().all(|b| b.home()))
    }

    /// A line on how the race stands, for headless runs: seat 0's lap and
    /// speed, and everyone's place.
    pub fn status(&self) -> String {
        let phase = match self.phase {
            Phase::Grid(t) => format!("GRID {t:.1}"),
            Phase::Racing => "RACING".into(),
            Phase::Done(t) => format!("DONE {t:.1}"),
        };
        let order: Vec<String> = self
            .standings()
            .iter()
            .map(|(who, p, fin)| {
                let name = self.name(*who);
                match fin {
                    Some(t) => format!("{name} {}", clock(*t, 1)),
                    None if self.ghosted(*who) => format!("{name} {:.0}m~", p),
                    None => format!("{name} {:.0}m", p),
                }
            })
            .collect();
        let off: Vec<String> = (0..self.karts()).map(|k| format!("{:.0}", self.laps_of(k).place.map_or(0.0, |p| p.off))).collect();
        // What each kart carries, and * for one spun out.
        let items: Vec<String> = (0..self.karts())
            .map(|k| {
                let item = match self.slots.get(k) {
                    Some(Slot::Have(i, n)) => format!("{}{n}", &i.name()[..1]),
                    _ => "-".into(),
                };
                let spun = if self.harm.get(k).is_some_and(|h| h.spin > 0.0) { "*" } else { "" };
                let hurt = self.harm.get(k).map_or(0.0, |h| h.damage);
                let hurt = if hurt > 0.05 { format!("d{hurt:.0}") } else { String::new() };
                let shield = if self.harm.get(k).is_some_and(|h| h.shield > 0.0) { "S" } else { "" };
                format!("{item}{spun}{shield}{hurt}")
            })
            .collect();
        let me = &self.pilots[0];
        format!(
            "{phase}  {}  lap {}/{}  {}  off {}  items {}  {:.0} km/h{}",
            clock(self.clock, 1),
            me.laps.lap(self.track.length, self.laps),
            self.laps,
            order.join(", "),
            off.join("/"),
            items.join("/"),
            me.speed * 3.6,
            self.course.status()
        )
    }

    /// Grid slot `i` (0 at the front): behind the line, two abreast.
    fn slot(&self, i: usize) -> (Vec2, Vec2, f32, f32) {
        let s = -6.0 * (i as f32 + 1.0);
        let lane = if i.is_multiple_of(2) { -2.2 } else { 2.2 };
        let (p, d) = self.track.at(s);
        (p + Vec2::new(-d.y, d.x) * lane, d, lane, s)
    }

    /// Kart `k`'s laps: the people's, then the rivals'.
    fn laps_of(&self, k: usize) -> &Laps {
        match self.bot_of(k) {
            Some(i) => &self.bots[i].laps,
            None => &self.pilots[k.min(self.humans - 1)].laps,
        }
    }

    /// Person `h`'s best lap so far.
    fn best_lap(&self, h: usize) -> Option<f32> {
        self.pilots[h].times.iter().copied().reduce(f32::min)
    }

    /// What person `h`'s lap is timed against: their best this race, or in
    /// a trial the ghost's lap (else the best ever set on this course in
    /// this kart).
    fn lap_target(&self, h: usize) -> Option<f32> {
        let saved = self.trial_ghost().or(self.trial_best()).map(|g| g.lap);
        match (self.best_lap(h), saved) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    /// The people's kart's library name.
    pub fn kart(&self) -> &str {
        &self.spec.name
    }

    /// Whether this is a time trial.
    pub fn trial(&self) -> bool {
        self.trial.is_some()
    }

    /// A trial's best lap so far in this kart, saved or set since.
    fn trial_best(&self) -> Option<&records::Ghost> {
        self.trial.as_ref().and_then(|t| t.best.as_ref())
    }

    /// Whether a trial's ghost is its best lap in this kart.
    fn trial_follows(&self) -> bool {
        self.trial.as_ref().is_some_and(|t| t.follow)
    }

    /// The ghost a trial is raced against, if there is one.
    fn trial_ghost(&self) -> Option<&records::Ghost> {
        self.trial.as_ref().and_then(|t| if t.follow { t.best.as_ref() } else { t.rival.as_ref() })
    }

    /// Race a trial against another ghost than the best in this kart: the
    /// fastest lap in another kart (with that kart's spec, so it looks like
    /// it), or with None no ghost. The best in this kart is still kept and
    /// saved as before. Call after `set_ghost`.
    pub fn set_rival(&mut self, g: Option<(records::Ghost, Spec)>) {
        let Some(tr) = &mut self.trial else { return };
        tr.follow = false;
        tr.car = g.as_ref().map(|(_, spec)| Vehicle::new(spec.clone(), Vec3::ZERO, 0.0));
        tr.rival = g.map(|(g, _)| g);
        for p in &mut self.pilots {
            for (k, b) in p.best_split.iter_mut().enumerate() {
                *b = tr.rival.as_ref().and_then(|g| g.splits.get(k).copied()).unwrap_or(f32::MAX);
            }
        }
    }

    /// The ghost a trial is driven against, read from the save folder by
    /// whoever started the race; its splits are the ones to beat.
    pub fn set_ghost(&mut self, g: Option<records::Ghost>) {
        let Some(tr) = &mut self.trial else { return };
        for p in &mut self.pilots {
            for (k, b) in p.best_split.iter_mut().enumerate() {
                *b = g.as_ref().and_then(|g| g.splits.get(k).copied()).unwrap_or(f32::MAX);
            }
        }
        tr.car = g.as_ref().map(|_| Vehicle::new(self.spec.clone(), Vec3::ZERO, 0.0));
        tr.best = g;
    }

    /// A new best trial lap or trial, once, for the save folder.
    pub(super) fn take_ghost(&mut self) -> Option<records::Ghost> {
        if self.pilots[0].autopilot.is_some() {
            return None;
        }
        let tr = self.trial.as_mut().filter(|t| t.dirty)?;
        tr.dirty = false;
        tr.best.clone()
    }

    /// A cup's final table, once its last race is scored: the cup's name and
    /// where the player finished, for the trophies.
    fn cup_final(&mut self) -> Option<(String, records::Finish)> {
        let c = self.cup.as_ref().filter(|c| c.done())?;
        if self.cup_reported || self.pilots[0].autopilot.is_some() {
            return None;
        }
        let (place, points) = c.standing();
        let name = c.name.clone();
        self.cup_reported = true;
        Some((name, records::Finish { place, points }))
    }

    /// Enter on a finished cup's podium: back to the cups.
    pub fn take_leave(&mut self) -> bool {
        std::mem::take(&mut self.leave)
    }

    /// The lap seat 0 is driving into the trial's path, and the ghost posed
    /// where the best lap was as far into it.
    fn trial_step(&mut self, ride: &Ride) {
        let into = self.clock - self.pilots[0].lap_start;
        let racing = matches!(self.phase, Phase::Racing) && self.pilots[0].laps.finish.is_none();
        let Some(tr) = &mut self.trial else { return };
        if let (true, Some(car)) = (racing, ride.car()) {
            if into >= tr.path.len() as f32 * records::GHOST_DT {
                let (p, r) = (car.b.pos, car.b.rot);
                tr.path.push([p.x, p.y, p.z, r.x, r.y, r.z, r.w]);
            }
        }
        let shown = if tr.follow { &tr.best } else { &tr.rival };
        if let (Some(g), Some(gc)) = (shown, &mut tr.car) {
            if let Some((p, r)) = g.at(into.max(0.0)) {
                // Round to the start again: no smear back across the lap.
                let jump = p.distance(gc.b.pos) > 8.0;
                gc.prev_pos = if jump { p } else { gc.b.pos };
                gc.prev_rot = if jump { r } else { gc.b.rot };
                gc.b.pos = p;
                gc.b.rot = r;
            }
        }
    }

    /// A new race's karts onto the grid: the rivals in front, the people at
    /// the back, and the tiers dealt.
    fn place_all(&mut self, w: &mut [Wheel], store: &Store) {
        let length = self.track.length;
        let n = self.bots.len();
        let humans = self.humans;
        // The tiers for this race: a lineup's own, or a third of the rivals
        // good and a third bad, shuffled each race. The people's karts are
        // as they are.
        self.races += 1;
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64) ^ self.races.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        self.tiers = match self.lineup.as_ref().and_then(|l| l.tiers.clone()) {
            Some(t) => (0..humans + n).map(|k| t.get(k).copied().unwrap_or(Tier::Normal)).collect(),
            None => std::iter::repeat_n(Tier::Normal, humans).chain(Tier::deal(n, seed)).collect(),
        };
        // The pickups too, but a lineup's races have to repeat.
        self.arms.deal(if self.lineup.is_some() { self.races as u32 } else { seed as u32 });
        self.bases = self
            .raw
            .iter()
            .zip(&self.tiers)
            .zip(&self.brains)
            .map(|((&(top, power, force), t), b)| {
                let k = t.share() * b.pace;
                (top * k, power * k, force * k)
            })
            .collect();
        let near_y = w.first().map_or(0.0, |w| w.player.pos.y);
        // The grid: the rivals in front, the people behind, unless a
        // mutator orders it otherwise (REVERSE GRID).
        let mut order: Vec<usize> = (humans..humans + n).chain(0..humans.min(w.len())).collect();
        for hk in &self.hooks {
            hk.grid(self, &mut order);
        }
        for (slot, &k) in order.iter().enumerate() {
            let (p, d, lane, s) = self.slot(slot);
            match self.bot_of(k) {
                Some(i) => {
                    let at = Vec3::new(p.x, ground(store, p, near_y), p.y);
                    let b = &mut self.bots[i];
                    b.car = Vehicle::new(b.car.spec.clone(), at, yaw_along(d));
                    b.driver.lane = lane;
                    b.laps = Laps::start(s, length);
                }
                None => {
                    let h = k;
                    let wh = &mut w[h];
                    let at = Vec3::new(p.x, ground(store, p, wh.player.pos.y), p.y);
                    wh.ride.clear_race();
                    wh.ride.race_car(wh.player, self.spec_of(h), at, yaw_along(d));
                    wh.ride.rider = self.riders.get(h).cloned();
                    wh.ride.colour = h;
                    wh.ride.hide = false;
                    self.pilots[h].laps = Laps::start(s, length);
                }
            }
        }
        self.grid = order;
        self.with_hooks(|r, hooks| hooks.iter_mut().for_each(|h| h.reset(r)));
        self.clean_world = true;
        self.placed = true;
        self.walk = self.walks().then_some(0.0);
    }

    /// One fixed step, after the people's own (`Activity::after_bodies`).
    /// `w` is every seat's ride and body, seat 0 first.
    #[allow(clippy::needless_range_loop)] // each bot reads the others by index
    fn tick(&mut self, w: &mut [Wheel], store: &Store, sea: f32, slopes: bool, dt: f32) {
        // A person found out of their car starts the race again.
        if self.placed && w.iter().any(|wh| wh.ride.car().is_none()) {
            self.restart();
        }
        if !self.placed {
            self.place_all(w, store);
        }
        if matches!(self.phase, Phase::Grid(_)) && self.walk_step(w, store, dt) {
            for b in &mut self.bots {
                b.car.step(&Controls::default(), store, sea, slopes, dt);
            }
            for p in &mut self.pilots {
                p.gas_from = None;
            }
            return;
        }
        if let Phase::Grid(t) = &mut self.phase {
            *t -= dt;
            let t_now = *t;
            for wh in w.iter_mut() {
                wh.ride.hold = true;
            }
            let go = t_now <= 0.0;
            // A beep at 3, 2 and 1, and a higher one for GO.
            let left = t_now.max(0.0).ceil() as u32;
            if left <= 3 && left != self.beeped {
                self.beeped = left;
                crate::noises::emit(crate::noises::Noise::ear(crate::noises::Kind::Beep(left == 0), 0.8));
                if left > 0 {
                    self.shared.push(Moment::Count(left));
                }
            }
            for b in &mut self.bots {
                b.car.step(&Controls::default(), store, sea, slopes, dt);
            }
            // The rocket start: when the throttle went down and stayed down.
            for p in &mut self.pilots {
                if p.gas {
                    p.gas_from.get_or_insert(t_now);
                } else {
                    p.gas_from = None;
                }
            }
            if go {
                self.phase = Phase::Racing;
                for wh in w.iter_mut() {
                    wh.ride.hold = false;
                }
                self.rocket_start(w);
            }
            self.watch(w);
            return;
        }
        for (wh, p) in w.iter_mut().zip(&self.pilots) {
            wh.ride.look_back = p.look_back && p.laps.finish.is_none();
        }
        self.clock += dt;
        // Bogged down after jumping the start: held a moment longer.
        for (wh, p) in w.iter_mut().zip(&mut self.pilots) {
            if p.bog > 0.0 {
                p.bog -= dt;
                wh.ride.hold = p.bog > 0.0;
            }
        }
        let length = self.track.length;
        let total = length * self.laps as f32;
        let humans = self.humans;

        // Where everyone is, then the rivals' moves.
        let mine: Vec<Option<Place>> = w.iter().zip(&self.pilots).map(|(wh, p)| wh.ride.car().map(|c| self.track.place_of(c, p.laps.place))).collect();
        let places: Vec<Place> = self.bots.iter().map(|b| self.track.place_of(&b.car, b.laps.place)).collect();
        // The people still racing, as the drivers see them.
        let people: Vec<(usize, Rival)> = w
            .iter()
            .enumerate()
            .filter(|(h, _)| self.pilots[*h].laps.finish.is_none())
            .filter_map(|(h, wh)| {
                let car = wh.ride.car()?;
                Some((h, Rival { place: mine[h]?, speed: car.v_fwd(), braking: car.braking }))
            })
            .collect();
        let spun: Vec<bool> = self.harm.iter().map(|h| h.spin > 0.0).collect();
        // Goo and blocks on the road, seen by the drivers as stopped cars, so
        // they move over to pass them as they would a kart.
        let hazards: Vec<Rival> = self
            .arms
            .hazards()
            .into_iter()
            .map(|h| Rival {
                place: self.track.place(h, None),
                speed: 0.0,
                braking: false,
            })
            .collect();
        for i in 0..self.bots.len() {
            if self.bots[i].home() {
                self.cruise_bot(i, places[i].s, places[i].off, store, sea, slopes, dt);
                continue;
            }
            let mut rivals: Vec<Rival> = (0..self.bots.len())
                .filter(|&j| j != i && !self.bots[j].home())
                .map(|j| Rival {
                    place: places[j],
                    speed: self.bots[j].car.v_fwd(),
                    braking: self.bots[j].car.braking,
                })
                .collect();
            rivals.extend(people.iter().map(|(_, r)| *r));
            rivals.extend(hazards.iter().copied());
            let k = humans + i;
            let goal = self.box_goal(k, places[i].s);
            let chase = self.chasing(k);
            let b = &mut self.bots[i];
            b.driver.goal = goal;
            b.driver.chase = chase;
            let mut c = b.driver.race(&b.car, &self.track, &rivals);
            if let Some(back) = unstick(&mut b.unstick, b.laps.slow, places[i].off, dt) {
                c = back;
            }
            trace_kart(k, self.clock, &places[i], &b.car, &b.driver, &c, &self.track);
            // Spun out: no controls until it is over.
            if spun.get(k).copied().unwrap_or(false) {
                c = Controls::default();
            }
            b.car.step(&c, store, course::water_level(store, sea, b.car.pos()), slopes, dt);
            if b.car.waiting {
                // Out where the world isn't loaded: carried round the
                // centreline at the speed its driver wants, out of sight.
                let v = b.driver.want.min(b.car.spec.top_speed).max(8.0);
                let s = places[i].s + v * dt;
                let (p, d) = self.track.at(s);
                // At the road's height, where known, so it is placed on its
                // own stretch at a crossing and up a climb.
                let y = self.track.height_at(s).map_or(b.car.pos().y, |h| h + 0.4);
                b.car.b.pos = Vec3::new(p.x, y, p.y);
                b.car.b.rot = glam::Quat::from_rotation_y(yaw_along(d));
                b.car.prev_pos = b.car.b.pos;
                b.car.prev_rot = b.car.b.rot;
                b.ghost = true;
            } else if b.ghost {
                // Back on loaded ground: set down on it where it has got to.
                put_back(&mut b.car, &self.track, places[i].s, store);
                b.driver.place = None;
                b.car.b.vel = b.car.forward() * b.driver.want.min(b.car.spec.top_speed) * 0.8;
                b.ghost = false;
            }
        }
        // Each autopilot chooses its person's controls for the next step.
        for h in 0..humans {
            let goal = mine[h].and_then(|p| self.box_goal(h, p.s));
            let chase = self.chasing(h);
            let mut rivals: Vec<Rival> = (0..self.bots.len())
                .filter(|&j| !self.bots[j].home())
                .map(|j| Rival {
                    place: places[j],
                    speed: self.bots[j].car.v_fwd(),
                    braking: self.bots[j].car.braking,
                })
                .collect();
            rivals.extend(people.iter().filter(|(o, _)| *o != h).map(|(_, r)| *r));
            rivals.extend(hazards.iter().copied());
            let pilot = &mut self.pilots[h];
            if let (Some(d), Some(car), None) = (pilot.autopilot.as_mut(), w[h].ride.car(), pilot.laps.finish) {
                d.goal = goal;
                d.chase = chase;
                let mut c = d.race(car, &self.track, &rivals);
                if let (Some(back), Some(p)) = (unstick(&mut pilot.auto_unstick, pilot.laps.slow, 0.0, dt), mine[h]) {
                    c = Controls { steer: p.off.signum(), ..back };
                }
                // A headless run's stretch held flat out (`--kart-flat`).
                if let (Some((a, b)), Some(p)) = (self.flat, mine[h]) {
                    if (a..b).contains(&p.s) {
                        c.throttle = 1.0;
                        c.brake = 0.0;
                    }
                }
                if let Some(p) = &mine[h] {
                    trace_kart(h, self.clock, p, car, d, &c, &self.track);
                }
                w[h].ride.auto = Some(c);
            }
        }

        // Drift boosts fired this step, counted.
        for k in 0..self.karts() {
            let fired = match self.bot_of(k) {
                None => w[k].ride.drive_events.drift_boost,
                Some(i) => self.bots[i].car.events.drift_boost,
            };
            if let (true, Some(t)) = (fired > 0.0, self.tally.get_mut(k)) {
                t.drifts += 1;
                t.drift_tiers += fired;
            }
        }

        // Cars that touch push each other. A rival carried round out of the
        // loaded world (`ghost`) touches nobody, nor does a kart home.
        // The hardest knock each person took, for the jolt.
        let mut hardest = vec![0.0f32; humans];
        // Which karts touched, for overdrive.
        let mut touched: Vec<(usize, usize)> = Vec::new();
        // The slams a person was in (whose view, who with, where, how big a
        // blow, whether it was theirs), and the rivals' among themselves.
        let mut slams: Vec<(usize, usize, Vec3, f32, bool)> = Vec::new();
        let mut theirs: Vec<(Vec3, f32, usize, usize)> = Vec::new();
        let racing = |p: &Pilot| p.laps.finish.is_none() && p.laps.ghost <= 0.0;
        for h in 0..humans {
            if !racing(&self.pilots[h]) {
                continue;
            }
            let Some(mine_car) = w[h].ride.car_mut() else { continue };
            for (i, b) in self.bots.iter_mut().enumerate().filter(|(_, b)| !b.ghost && !b.home() && b.laps.ghost <= 0.0) {
                let (Met { hard, blow, by_first }, at) = meet(mine_car, &mut b.car, store);
                if hard > 0.0 {
                    hardest[h] = hardest[h].max(hard);
                    knock_sound(at, hard);
                    touched.push((h, humans + i));
                    if blow > SLAM {
                        slams.push((h, humans + i, at, blow, by_first));
                    }
                }
            }
        }
        // The people against each other.
        for a in 0..humans {
            for b in a + 1..humans {
                if !racing(&self.pilots[a]) || !racing(&self.pilots[b]) {
                    continue;
                }
                let (lo, hi) = w.split_at_mut(b);
                let (Some(ca), Some(cb)) = (lo[a].ride.car_mut(), hi[0].ride.car_mut()) else { continue };
                let (Met { hard, blow, by_first }, at) = meet(ca, cb, store);
                if hard > 0.0 {
                    hardest[a] = hardest[a].max(hard);
                    hardest[b] = hardest[b].max(hard);
                    knock_sound(at, hard);
                    touched.push((a, b));
                    if blow > SLAM {
                        slams.push((a, b, at, blow, by_first));
                        slams.push((b, a, at, blow, !by_first));
                    }
                }
            }
        }
        let near_anyone = |at: Vec3| w.iter().any(|wh| (at - wh.player.pos).length() < 60.0);
        for i in 0..self.bots.len() {
            for j in i + 1..self.bots.len() {
                let (a, b) = self.bots.split_at_mut(j);
                if a[i].ghost || b[0].ghost || a[i].home() || b[0].home() || a[i].laps.ghost > 0.0 || b[0].laps.ghost > 0.0 {
                    continue;
                }
                let (Met { hard, blow, by_first }, at) = meet(&mut a[i].car, &mut b[0].car, store);
                if hard > 2.0 && near_anyone(at) {
                    knock_sound(at, hard);
                }
                if hard > 0.0 {
                    touched.push((humans + i, humans + j));
                    if blow > SLAM {
                        // Who ran into whom, for the results.
                        let (by, to) = if by_first { (humans + i, humans + j) } else { (humans + j, humans + i) };
                        theirs.push((at, blow, by, to));
                    }
                }
            }
        }
        for (wh, hard) in w.iter_mut().zip(&hardest) {
            if *hard > 3.0 {
                wh.ride.jolt(*hard);
            }
        }
        let mut thudded: Vec<Vec3> = Vec::new();
        self.tally.resize(self.karts(), Default::default());
        for (h, who, at, hard, mine) in slams {
            // Counted for the results: a slam between two people is listed
            // once for each, so each counts only its own side of it.
            let (by, to) = if mine { (h, who) } else { (who, h) };
            self.hits.push((by, to));
            if by == h || by >= humans {
                self.tally[by].slams_given += 1;
            }
            if to == h || to >= humans {
                self.tally[to].slams_taken += 1;
            }
            // A slam between two people is one thud, told to both.
            if !thudded.contains(&at) {
                self.slammed(at, hard);
                thudded.push(at);
            }
            let rival = self.rival(who);
            self.pilots[h].moments.push(Moment::Slam {
                rival,
                at,
                power: power(hard),
                mine,
            });
        }
        for (at, hard, by, to) in theirs {
            self.hits.push((by, to));
            self.tally[by].slams_given += 1;
            self.tally[to].slams_taken += 1;
            self.slammed(at, hard);
        }
        self.rammed(w, &touched);

        // Boost pads under anyone on the ground.
        self.pads(w, &mine, &places);
        // Onto a loop or a corkscrew, anyone who has just reached one.
        self.board(w);
        // The course's props, wind, gravity and floods.
        self.course_step(w, &mine, &places, store, dt);
        self.air_step(w);

        // The weapons: where everyone is, the boxes and what is used, and
        // what the hits did.
        self.poses(w);
        self.fight(w, dt);
        self.harmed(w, dt);
        self.slipstream(w, dt);
        self.polished(w);

        // Laps, finishes, and cars put back on the track.
        let mut bursts: Vec<(Vec3, Vec3)> = Vec::new();
        for i in 0..self.bots.len() {
            let k = humans + i;
            let b = &mut self.bots[i];
            if b.laps.finish.is_some() {
                continue;
            }
            let width = self.track.width_at(places[i].s);
            if self.harm.get(k).is_none_or(|h| h.over <= 0.0) {
                verge(&mut b.car, places[i].off, width, dt);
            }
            let road_y = self.track.height_at(places[i].s);
            let beyond = laps::beyond(self.course.wall_at(places[i].s));
            let lost = b.laps.follow(places[i], &b.car, length, width, beyond, road_y, &self.checkpoints, dt, self.course.gliding(k) || b.car.riding());
            if let Some(t) = self.tally.get_mut(k).filter(|_| !b.ghost) {
                let line = self.track.line_at(places[i].s) * b.driver.style.line;
                t.watch(places[i].s, (places[i].off - line).abs(), b.laps.slow, dt);
                if places[i].off.abs() > width * 0.5 {
                    t.off_s += dt;
                }
            }
            // Stuck in a flood (on its far bank, in water too shallow to
            // float in) counts as drowned.
            let flooded = self.course.past_flood(places[i].s).is_some() && b.laps.idle > FLOOD_STUCK;
            // Getting nowhere: rocking against a wall or a prop, or circling.
            if b.laps.progress > b.best + NOWHERE_M {
                b.best = b.laps.progress;
                b.stuck_t = 0.0;
            } else if !b.ghost {
                b.stuck_t += dt;
            }
            let nowhere = b.stuck_t > NOWHERE_S;
            // On the ground under a loop or a corkscrew, having missed
            // boarding it: put back before it, to board it this time. Not a
            // ghost: carried round the centreline out of sight, it boards
            // nothing, and its `grounded` is left over from before it went.
            let ribbon = self.track.ribbons.iter().find(|r| (places[i].s - r.from).rem_euclid(length) < (r.to - r.from).rem_euclid(length));
            b.under = if ribbon.is_some() && !b.ghost && !b.car.riding() && b.car.grounded > 0 { b.under + dt } else { 0.0 };
            let under = (b.under > UNDER_S).then(|| ribbon.map(|r| (r.from - UNDER_BACK).rem_euclid(length))).flatten();
            let lost = lost || flooded || nowhere || under.is_some();
            if b.laps.progress >= total {
                b.laps.finish = Some(self.clock);
                bursts.push((b.car.pos(), b.car.forward()));
            } else if lost || b.laps.slow > BOT_GIVE_UP {
                // Far out of bounds, or (a bot only) stuck past backing out;
                // one drowned in a flood comes out on its far bank.
                let at = if b.car.stalled || flooded {
                    self.course.past_flood(places[i].s).unwrap_or(b.laps.road_s)
                } else {
                    b.laps.road_s
                };
                if let Some(back) = under {
                    // Back before the loop: the metres between taken off.
                    let lost_m = (places[i].s - back).rem_euclid(length);
                    b.laps.progress -= lost_m;
                    b.laps.last_s = back;
                    b.laps.road_s = back;
                    b.best = b.laps.progress;
                    put_back(&mut b.car, &self.track, back, store);
                    b.driver.place = None;
                    b.laps.clear();
                    b.unstick = 0.0;
                    b.under = 0.0;
                    b.stuck_t = 0.0;
                    if let Some(t) = self.tally.get_mut(k) {
                        t.put_back += 1;
                        t.backs.push((places[i].s, "under"));
                    }
                    continue;
                }
                let why = if flooded {
                    "flood"
                } else if nowhere {
                    "nowhere"
                } else if lost {
                    "lost"
                } else {
                    "stuck"
                };
                b.stuck_t = 0.0;
                if at != b.laps.road_s {
                    // Across the flood: the metres skipped count as driven.
                    b.laps.progress += (at - places[i].s).rem_euclid(length);
                    b.laps.last_s = at;
                    b.laps.road_s = at;
                }
                let s = places[i].s;
                put_back(&mut b.car, &self.track, at, store);
                b.driver.place = None;
                b.laps.clear();
                b.unstick = 0.0;
                if let Some(t) = self.tally.get_mut(k) {
                    t.put_back += 1;
                    t.backs.push((s, why));
                }
            }
        }
        for h in 0..humans {
            if let (Some(p), None) = (mine[h], self.pilots[h].laps.finish) {
                self.person_laps(h, w[h].ride, p, total, store, dt);
            }
        }
        // The mutators, now the laps are counted.
        if matches!(self.phase, Phase::Racing) {
            self.with_hooks(|r, hooks| hooks.iter_mut().for_each(|hk| hk.step(r, w, dt)));
            self.lead_step(dt);
        }
        self.hits.clear();
        // Out and watching: Enter, or the race over, goes to the results.
        if self.pilots.iter().any(|p| p.watching) && (self.again || self.bots.iter().all(|b| b.home())) {
            self.pilots.iter_mut().for_each(|p| p.watching = false);
            self.again = false;
        }
        if matches!(self.phase, Phase::Racing) && self.all_in() {
            self.phase = Phase::Done(0.0);
        }
        if let Some(wh) = w.first() {
            self.trial_step(wh.ride);
        }
        self.sky_step(w);
        self.stats_step(w, dt);
        for (at, fwd) in bursts {
            self.finish_burst(at, fwd);
        }
        self.trails(w, dt);
        for h in 0..humans {
            if self.is_gone(h) {
                if self.pilots[h].watching {
                    self.spectate(h, w[h].ride, store);
                } else {
                    w[h].ride.hold = true;
                    w[h].ride.hide = true;
                    w[h].ride.shot = None;
                }
                continue;
            }
            if let Some(home) = self.pilots[h].laps.finish {
                // A driver takes it round, the camera circling it.
                self.cruise_me(h, w[h].ride, mine[h].map(|p| p.s), store);
                let since = self.clock - home;
                let ride = &mut *w[h].ride;
                ride.orbit = Some((ride.orbit.map_or(since, |o| o.1), since));
            }
        }
        if let Phase::Done(t) = &mut self.phase {
            *t += dt;
            let since = *t;
            // A cup's race is scored once everyone is home, or the time for
            // them is up, or the people move on.
            if self.cup.is_some() && (self.again || self.all_home()) {
                let order: Vec<usize> = self.standings().iter().map(|s| s.0).collect();
                if let Some(c) = &mut self.cup {
                    c.score(&order);
                    self.scored_at.get_or_insert(since);
                }
            }
            if let Some(t) = &mut self.podium {
                *t += dt;
            }
            self.board_step(since);
            if self.again {
                // Enter: a cup goes on to its next course, or after its last
                // race to the podium and then back to the cups; a race on its
                // own is raced again.
                // A run's race is reported, never raced again from here.
                if self.run.is_some() {
                    self.run_over();
                    self.again = false;
                    return;
                }
                match &self.cup {
                    Some(c) if c.done() => match self.podium {
                        None => self.podium = Some(0.0),
                        Some(t) if t >= PODIUM_HOLD => self.leave = true,
                        Some(_) => {}
                    },
                    Some(c) => self.next = Some(c.next()),
                    None => {
                        self.restart();
                        return;
                    }
                }
            }
        }
        self.again = false;
        self.checkpoints();
        self.watch(w);
        self.watch_place(dt);
        self.engines(w);
    }

    /// Person `h`'s laps this step, at `p` on the track, while they are
    /// still racing: kept on the road, a lap or a sector timed, the wrong
    /// way noticed, the finish, or put back on the track when lost.
    fn person_laps(&mut self, h: usize, ride: &mut Ride, p: Place, total: f32, store: &Store, dt: f32) {
        let length = self.track.length;
        let width = self.track.width_at(p.s);
        if let (Some(car), true) = (ride.car_mut(), self.harm.get(h).is_none_or(|hm| hm.over <= 0.0)) {
            verge(car, p.off, width, dt);
        }
        let road_y = self.track.height_at(p.s);
        let beyond = laps::beyond(self.course.wall_at(p.s));
        let flying = self.course.gliding(h) || ride.car().is_some_and(|c| c.riding());
        let checkpoints = &self.checkpoints;
        let lost = ride.car().is_some_and(|c| self.pilots[h].laps.follow(p, c, length, width, beyond, road_y, checkpoints, dt, flying));
        if let Some(t) = self.tally.get_mut(h) {
            let line = self.track.line_at(p.s) * self.pilots[h].autopilot.as_ref().map_or(1.0, |d| d.style.line);
            t.watch(p.s, (p.off - line).abs(), self.pilots[h].laps.slow, dt);
            if p.off.abs() > width * 0.5 {
                t.off_s += dt;
            }
        }
        let flooded = self.course.past_flood(p.s).is_some() && self.pilots[h].laps.idle > FLOOD_STUCK;
        // A bot at a person's wheel (a headless run, a guest with no
        // controls) is put back when stuck past backing out, as a rival is,
        // so a race always finishes. A person driving is never.
        let given_up = self.pilots[h].autopilot.is_some() && self.pilots[h].laps.slow > BOT_GIVE_UP;
        let lost = lost || flooded || given_up;
        // A wheel on the kerb at speed: the controller buzzes.
        if ride.car().is_some_and(|c| c.grounded > 0 && c.b.vel.length() > 5.0) && (p.off.abs() - width * 0.5).abs() < 0.6 {
            ride.rumble = ride.rumble.max(0.12);
        }
        // A lap done: each counted once, however often the line is
        // crossed back and forth. The first runs from the start.
        let done = (self.pilots[h].laps.progress / length).floor() as i32;
        if done > self.pilots[h].counted {
            let target = self.lap_target(h);
            let pilot = &mut self.pilots[h];
            pilot.counted = done;
            let t = self.clock - pilot.lap_start;
            let beat = target.is_some_and(|best| t < best);
            if let Some(best) = target {
                pilot.split = Some((t - best, self.clock));
            }
            pilot.times.push(t);
            // A trial's lap better than its best is the new ghost (seat 0's
            // laps only).
            if let (0, Some(tr)) = (h, &mut self.trial) {
                let splits = std::mem::take(&mut tr.splits);
                let path = std::mem::take(&mut tr.path);
                if tr.best.as_ref().is_none_or(|g| t < g.lap) && path.len() > 2 {
                    let total = tr.best.as_ref().and_then(|g| g.total);
                    tr.best = Some(records::Ghost { lap: t, splits, path, total });
                    tr.dirty = true;
                    if tr.follow && tr.car.is_none() {
                        tr.car = Some(Vehicle::new(self.spec.clone(), Vec3::ZERO, 0.0));
                    }
                    // Faster than another kart's ghost: this lap is the
                    // fastest now, and the one to chase.
                    if !tr.follow && tr.rival.as_ref().is_some_and(|r| t < r.lap) {
                        tr.rival = tr.best.clone();
                        tr.car = Some(Vehicle::new(self.spec.clone(), Vec3::ZERO, 0.0));
                    }
                }
            }
            pilot.lap_start = self.clock;
            pilot.sectors = 0;
            let next = done as u32 + 1;
            if next <= self.laps {
                crate::noises::emit(crate::noises::Noise::ear(crate::noises::Kind::Lap(next == self.laps), 0.7));
                pilot.moments.push(Moment::Lap {
                    next,
                    of: self.laps,
                    time: clock(t, 1),
                    best: beat,
                });
            }
        }
        // The sector lines (`split_at`): the time to each against the
        // best so far.
        let pilot = &mut self.pilots[h];
        let in_lap = pilot.laps.progress - pilot.counted.max(0) as f32 * length;
        if pilot.counted >= 0 && (pilot.sectors as usize) < self.split_at.len() && in_lap >= self.split_at[pilot.sectors as usize] {
            let k = pilot.sectors as usize;
            let t = self.clock - pilot.lap_start;
            if pilot.best_split[k] < f32::MAX {
                pilot.split = Some((t - pilot.best_split[k], self.clock));
                if t < pilot.best_split[k] {
                    pilot.moments.push(Moment::BestSector);
                }
            }
            pilot.best_split[k] = pilot.best_split[k].min(t);
            if let (0, Some(tr)) = (h, &mut self.trial) {
                tr.splits.push(t);
            }
            pilot.sectors += 1;
        }
        // Going the wrong way round: back along the track, or facing
        // back and not getting anywhere forward.
        if let Some(car) = ride.car() {
            let f = car.forward();
            // The way round where the kart is: along the line on the
            // ground; on a ribbon, along the ribbon itself, so over a
            // loop's top or rolled in a corkscrew the right way is still
            // the way the road goes, whichever way that points in the world.
            let (v, ahead, right) = match &car.rail {
                Some(rail) => {
                    let (along, right) = rail.way();
                    (car.b.vel.dot(along), f.dot(along), f.dot(right))
                }
                None => {
                    let (_, d) = self.track.at(p.s);
                    let f2 = Vec2::new(f.x, f.z).normalize_or_zero();
                    // In (x, z), z south, right of d is (-d.y, d.x).
                    (Vec2::new(car.b.vel.x, car.b.vel.z).dot(d), f2.dot(d), f2.dot(Vec2::new(-d.y, d.x)))
                }
            };
            let facing = ahead < -0.3;
            pilot.wrong = if v < -2.0 || (facing && v < 1.0) { pilot.wrong + dt } else { 0.0 };
            // The shorter way round to face along the road: turn toward
            // whichever side of the kart the road's way lies on.
            pilot.wrong_turn = if right > 0.0 { -1.0 } else { 1.0 };
        }
        if pilot.laps.progress >= total {
            pilot.laps.finish = Some(self.clock);
            // A trial's whole run, against its best.
            let run = self.clock;
            if let (0, Some(tr)) = (h, &mut self.trial) {
                if let Some(g) = tr.best.as_mut().filter(|g| g.total.is_none_or(|b| run < b)) {
                    g.total = Some(run);
                    tr.dirty = true;
                }
            }
            let pos = self.position(h);
            let said = if self.trial.is_some() { String::new() } else { ordinal(pos) };
            self.pilots[h].moments.push(Moment::Finish {
                place: pos,
                ordinal: said,
                time: clock(self.clock, 1),
            });
            crate::noises::emit(crate::noises::Noise::ear(crate::noises::Kind::Finish, 0.8));
            // The last of the people home: the rivals have a while to come in.
            if self.all_in() {
                self.phase = Phase::Done(0.0);
            }
            // Home: a driver takes the kart on round a lap of honour and
            // the camera circles it (`Ride::orbit`) while the rest come in
            // over the results (intro.rs). Nobody else touches it.
            if let Some(car) = ride.car() {
                let (at, fwd) = (car.pos(), car.forward());
                self.finish_burst(at, fwd);
            }
            if self.trial.is_none() {
                self.photo_finish(h, total, ordinal(pos));
            }
        } else if lost {
            let drowned = flooded || ride.car().is_some_and(|c| c.stalled);
            let road_s = pilot.laps.road_s;
            let at = if drowned { self.course.past_flood(p.s).unwrap_or(road_s) } else { road_s };
            let pilot = &mut self.pilots[h];
            if at != road_s {
                pilot.laps.progress += (at - p.s).rem_euclid(length);
                pilot.laps.last_s = at;
                pilot.laps.road_s = at;
            }
            if let Some(car) = ride.car_mut() {
                put_back(car, &self.track, at, store);
            }
            pilot.laps.clear();
            pilot.moments.push(Moment::BackOnTrack);
            if let Some(t) = self.tally.get_mut(h) {
                t.put_back += 1;
                t.backs.push((p.s, if drowned { "flood" } else { "lost" }));
            }
        }
    }

    /// Two karts have met squarely at `at`, a blow of `blow` m/s: a thud,
    /// and sparks and dust from between them, all bigger the bigger it is.
    fn slammed(&mut self, at: Vec3, blow: f32) {
        let p = power(blow);
        crate::noises::emit(crate::noises::Noise::at(crate::noises::Kind::Slam, at, 0.35 + 0.65 * p));
        for (name, amount) in [("burst_sparks", p), ("impact_sparks", 0.5 + 1.5 * p), ("landing_dust", 0.5 + 1.5 * p)] {
            self.course.burst(name, at, amount);
        }
    }

    /// Rival `who`'s kart has run into an animal of `bulk` kilograms
    /// (`Vehicle::brush`). Returns whether it hadn't just hit another.
    pub fn brush(&mut self, who: usize, bulk: f32) -> bool {
        match self.bot_of(who) {
            Some(i) => self.bots[i].car.brush(bulk),
            None => false,
        }
    }

    /// Whether kart `who` has its shield up, so running into an animal
    /// costs it no speed.
    pub fn shielded(&self, who: usize) -> bool {
        self.harm.get(who).is_some_and(|h| h.shield > 0.0)
    }

    /// Person `h` has sent an animal flying at `at`.
    pub fn bowled(&mut self, h: usize, at: Vec3) {
        if let Some(p) = self.pilots.get_mut(h) {
            p.moments.push(Moment::Bowled { at });
        }
    }

    /// Where kart `k`, `s` metres round, should drive for an item box: with
    /// a brain that looks for them, the lane of the nearest box standing
    /// within its reach ahead when it carries nothing, and of a wrench a
    /// little further off when it has lost `WRENCH_AT` of its hull.
    fn box_goal(&self, k: usize, s: f32) -> Option<f32> {
        let reach = self.brains.get(k)?.boxes;
        if reach <= 0.0 {
            return None;
        }
        let len = self.track.length;
        let nearest = |wrench: bool, reach: f32| {
            self.arms
                .boxes
                .iter()
                .zip(&self.box_at)
                .filter(|(b, _)| b.back <= 0.5 && (!wrench || b.item == Item::Repair))
                .map(|(_, &(bs, off))| ((bs - s).rem_euclid(len), off))
                .filter(|&(d, _)| (4.0..reach).contains(&d))
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, off)| off)
        };
        // Dented, it goes out of its way for a wrench, carrying or not.
        if self.harm.get(k).is_some_and(|h| h.damage >= WRENCH_AT) {
            if let Some(off) = nearest(true, reach * 1.5) {
                return Some(off);
            }
        }
        // A driver with two slots goes for boxes until both are full, and
        // further out of its way for them.
        let two = self.perk(k).slots > 1;
        let full = |v: &Vec<Slot>| v.get(k).is_some_and(|sl| *sl != Slot::Empty);
        if full(&self.slots) && (!two || full(&self.spare)) {
            return None;
        }
        nearest(false, if two { reach * 2.0 } else { reach })
    }

    /// Put anyone who has just driven onto the start of a ribbon (a loop, a
    /// corkscrew) on it: from there the ribbon carries them (vehicle rail.rs).
    fn board(&mut self, w: &mut [Wheel]) {
        let ribbons = &self.track.ribbons;
        if ribbons.is_empty() {
            return;
        }
        for wh in w.iter_mut() {
            if let Some(car) = wh.ride.car_mut() {
                ribbons.iter().any(|r| car.board(r));
            }
        }
        for b in self.bots.iter_mut().filter(|b| !b.ghost) {
            ribbons.iter().any(|r| b.car.board(r));
        }
    }

    /// A kart on the ground on a boost pad gets the kick a full drift gives,
    /// once for each pad it drives over. `mine` is where each person is.
    fn pads(&mut self, w: &mut [Wheel], mine: &[Option<Place>], places: &[Place]) {
        if self.track.pads.is_empty() {
            return;
        }
        let (secs, k) = (self.arms.rules.pad_s, self.arms.rules.pad_kick);
        let kick = |car: &mut Vehicle| {
            let fresh = car.grounded > 0 && car.kick_t < 0.2;
            if fresh {
                boost_kick_by(car, secs, k);
            }
            fresh
        };
        let mut took = Vec::new();
        for (h, (wh, p)) in w.iter_mut().zip(mine).enumerate() {
            if let (Some(p), Some(car)) = (p, wh.ride.car_mut()) {
                if self.track.on_pad(*p) && kick(car) {
                    took.push(h);
                }
            }
        }
        for (i, (b, p)) in self.bots.iter_mut().zip(places).enumerate() {
            if !b.ghost && self.track.on_pad(*p) && kick(&mut b.car) {
                took.push(self.humans + i);
            }
        }
        for k in took {
            if let Some(t) = self.tally.get_mut(k) {
                t.pads += 1;
            }
            if let Some(p) = self.pilots.get_mut(k) {
                p.moments.push(Moment::Boost(crate::noises::Kick::Pad));
            }
        }
    }

    /// The person furthest round, still racing if any are: whose lap the
    /// course's floods and herds follow.
    fn lead_person(&self) -> usize {
        (0..self.humans).max_by(|&a, &b| {
            let key = |h: usize| (self.pilots[h].laps.finish.is_none(), self.pilots[h].laps.progress);
            let (ka, kb) = (key(a), key(b));
            ka.0.cmp(&kb.0).then(ka.1.total_cmp(&kb.1))
        }).unwrap_or(0)
    }

    /// What the course does to every kart this step (course.rs): the wind
    /// and the gravity where each is, the props each drives into, and the
    /// floods at the leader's lap. The dust and herds are laid round the
    /// person furthest round.
    fn course_step(&mut self, w: &mut [Wheel], mine: &[Option<Place>], places: &[Place], store: &Store, dt: f32) {
        if self.course.is_empty() {
            return;
        }
        let lead = self.lead_person();
        let me = w.get(lead).and_then(|wh| wh.ride.car()).map(|c| c.pos());
        let my_place = mine.get(lead).copied().flatten();
        self.course.tick(dt, me, &self.track, my_place.map_or(0.0, |p| p.s));
        for (h, (wh, p)) in w.iter_mut().zip(mine).enumerate() {
            if let (Some(p), Some(car)) = (p, wh.ride.car_mut()) {
                self.course.drive(h, car, p.s, dt);
                self.course.smash(car, store);
            }
        }
        for (i, (b, p)) in self.bots.iter_mut().zip(places).enumerate() {
            if !b.ghost {
                self.course.drive(self.humans + i, &mut b.car, p.s, dt);
                self.course.smash(&mut b.car, store);
            }
        }
        let length = self.track.length.max(1.0);
        let most = self.pilots.iter().map(|p| p.laps.progress).chain(self.bots.iter().map(|b| b.laps.progress)).fold(0.0f32, f32::max);
        let lap = (most / length).floor().max(0.0) as usize;
        self.course.flood(lap, store);
        self.course.tide_step(lap, dt);
        let karts: Vec<(f32, Vec3)> = w
            .iter()
            .zip(mine)
            .filter_map(|(wh, p)| Some((p.as_ref()?.s, wh.ride.car()?.pos())))
            .chain(self.bots.iter().zip(places).filter(|(b, _)| !b.ghost).map(|(b, p)| (p.s, b.car.pos())))
            .collect();
        self.course.events(&karts, &self.track, me);
        if let Some(p) = my_place {
            self.course.herds(lap, p.s, &self.track);
        }
    }

    /// Each person's car, copied for their HUD, and what its drift and
    /// shield did this step.
    fn watch(&mut self, w: &[Wheel]) {
        for (h, wh) in w.iter().enumerate() {
            let turned = self.harm.get(h).map_or(0.0, |hm| hm.turned);
            let clock = self.clock;
            let p = &mut self.pilots[h];
            if let Some(c) = wh.ride.car() {
                p.my_pos = Vec2::new(c.pos().x, c.pos().z);
                p.speed = c.v_fwd();
                let tier = c.drift_tier();
                if tier > p.tier {
                    p.moments.push(Moment::DriftTier(tier));
                } else if p.tier > 0 && c.drift.is_none() && c.kick_t > p.kick_was {
                    // Let go rather than lost: it fired its boost.
                    p.moments.push(Moment::DriftBoost(p.tier));
                }
                // Came down clean, and the landing paid a boost.
                if wh.ride.drive_events.clean_landing && c.kick_t > p.kick_was {
                    p.moments.push(Moment::Boost(crate::noises::Kick::Landing));
                }
                // Any landing after a flight: the juice letters the air time
                // and celebrates the clean ones (juice/race.rs `landed`).
                if let Some(l) = wh.ride.drive_events.landed {
                    p.moments.push(Moment::Landed { air: l.air, impact: l.impact, clean: l.clean, trick: l.tricks.name() });
                    p.landed = (l.air, clock);
                }
                p.tier = tier;
                p.drift_dir = c.drift.map_or(0.0, |d| d.dir.signum());
                p.kick_was = c.kick_t;
                p.boosting = c.kick_t > 0.0;
                if turned > p.turned_was {
                    p.moments.push(Moment::ShieldTurned { at: c.pos() });
                }
            }
            p.turned_was = turned;
        }
    }

    /// Tell each person of a change in their place once it has held for
    /// `PLACE_HOLD`, so two karts side by side don't trade it every moment.
    fn watch_place(&mut self, dt: f32) {
        let order = self.standings();
        for h in 0..self.humans {
            if self.pilots[h].laps.finish.is_some() {
                continue;
            }
            let now = order.iter().position(|s| s.0 == h).map_or(1, |p| p + 1);
            let rival = |k: usize| order.get(k).map(|&(who, _, _)| self.rival(who));
            let p = &self.pilots[h];
            let mut told = None;
            let place = if p.place == 0 { now } else { p.place };
            let place_new = if now == p.place_new.0 { (now, p.place_new.1 + dt) } else { (now, 0.0) };
            let mut place_now = place;
            if now != place && place_new.1 >= PLACE_HOLD {
                // Who was passed is just behind, and who went by just ahead.
                let k = if now < place { now } else { now - 2 };
                if let Some(r) = rival(k) {
                    told = Some(Moment::Place { from: place, to: now, rival: r });
                }
                place_now = now;
            }
            let p = &mut self.pilots[h];
            p.place = place_now;
            p.place_new = place_new;
            if let Some(m) = told {
                p.moments.push(m);
            }
        }
    }

    /// The rivals' engines, each a held voice at its car, near anyone
    /// playing; and the guests' own, which the sound has no seat for.
    fn engines(&self, w: &[Wheel]) {
        let near = |at: Vec3| w.iter().any(|wh| (at - wh.player.pos).length() < 120.0);
        for (i, b) in self.bots.iter().enumerate() {
            if near(b.car.pos()) {
                crate::noises::emit(crate::noises::Noise::engine(b.car.pos(), b.car.rpm, i as u32));
            }
        }
        for (h, wh) in w.iter().enumerate().skip(1) {
            if let Some(c) = wh.ride.car() {
                crate::noises::emit(crate::noises::Noise::engine(c.pos(), c.rpm, (self.bots.len() + h) as u32));
            }
        }
        // Tyres squealing through a drift, every kart's near anyone, a step
        // higher each tier; gone the step the drift ends.
        let squeal = |k: usize, c: &Vehicle| {
            if c.drift.is_none() || c.grounded == 0 || !near(c.pos()) {
                return;
            }
            let tier = c.drift_tier().min(3) as usize;
            let mut n = crate::noises::Noise::at(crate::noises::Kind::Squeal, c.pos(), SQUEAL_GAIN[tier]);
            n.key = SQUEAL_KEY + k as u32;
            n.pitch = SQUEAL_PITCH[tier];
            crate::noises::emit(n);
        };
        for (h, wh) in w.iter().enumerate() {
            if let (Some(c), false) = (wh.ride.car(), self.pilots.get(h).is_none_or(|p| p.laps.finish.is_some())) {
                squeal(h, c);
            }
        }
        for (i, b) in self.bots.iter().enumerate() {
            if !b.ghost && !b.home() {
                squeal(self.humans + i, &b.car);
            }
        }
    }

    /// A person's finish, once each: laps, the race time, their best lap and
    /// the kart, for the records.
    pub(super) fn result(&mut self) -> Option<(u32, f32, Option<f32>, String)> {
        // A bot driving a person's kart (headless runs) sets no records,
        // and a trial's go in its ghost file instead.
        if self.trial.is_some() {
            return None;
        }
        let h = (0..self.humans).find(|&h| {
            let p = &self.pilots[h];
            p.laps.finish.is_some() && !p.reported && p.autopilot.is_none()
        })?;
        self.pilots[h].reported = true;
        self.reported_by = h;
        let race = self.pilots[h].laps.finish?;
        Some((self.laps, race, self.best_lap(h), self.spec.name.clone()))
    }

    /// The finish line on the HUD of whoever's finish last went to the
    /// records says what the race beat.
    pub(super) fn beat(&mut self, b: records::Beaten) {
        let what = match (b.race, b.lap) {
            (true, true) => "COURSE AND LAP RECORD",
            (true, false) => "COURSE RECORD",
            (false, true) => "LAP RECORD",
            (false, false) => return,
        };
        let h = self.reported_by;
        self.pilots[h].moments.push(Moment::Record(what));
    }

    /// Person `h`'s place in the race, 1 for leading.
    fn position(&self, h: usize) -> usize {
        self.standings().iter().position(|(who, _, _)| *who == h).map_or(1, |p| p + 1)
    }

    /// Everyone in race order: (kart, progress, finish time). Finishers by
    /// time, then by distance run.
    fn standings(&self) -> Vec<(usize, f32, Option<f32>)> {
        let mut out: Vec<(usize, f32, Option<f32>)> = self.pilots.iter().enumerate().map(|(h, p)| (h, p.laps.progress, p.laps.finish)).collect();
        out.extend(self.bots.iter().enumerate().map(|(i, b)| (self.humans + i, b.laps.progress, b.laps.finish)));
        // Karts out of an ELIMINATION race last, the latest out first.
        let gone = |k: usize| self.gone.iter().position(|g| g.k == k);
        out.sort_by(|a, b| match (gone(a.0), gone(b.0)) {
            (Some(x), Some(y)) => y.cmp(&x),
            (Some(_), None) => std::cmp::Ordering::Greater,
            (None, Some(_)) => std::cmp::Ordering::Less,
            (None, None) => match (a.2, b.2) {
                (Some(x), Some(y)) => x.total_cmp(&y),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => b.1.total_cmp(&a.1),
            },
        });
        out
    }
}

impl Race {
    /// Every kart polishes the tiles under its wheels, and goes as fast as
    /// the polish under them lets it: its own top speed, power and drive
    /// force scaled by it (polish.rs). A rival carried round out of sight
    /// polishes along where it is carried, its wheels on the road.
    fn polished(&mut self, w: &mut [Wheel]) {
        for k in 0..self.karts() {
            let ghost = self.ghosted(k);
            let Some(&(top, power, force)) = self.bases.get(k) else { continue };
            // Damage takes its share off whatever the polish gives.
            let hurt = 1.0 - self.harm.get(k).map_or(0.0, |h| self.arms.rules.speed_lost(h.damage));
            let Some(car) = fight::kart(&mut self.bots, w, k) else { continue };
            let wheels = polish_wheels(car, ghost);
            self.polish.roll(k, &wheels);
            let f = self.polish.factor(&wheels) * hurt;
            car.spec.top_speed = top * f;
            car.spec.power = power * f;
            car.spec.force = force * f;
            if let Some(p) = self.pilots.get_mut(k) {
                p.my_polish = f / hurt;
            }
        }
    }

    /// Each kart's checkpoints passed since last step, timed.
    fn checkpoints(&mut self) {
        if !matches!(self.phase, Phase::Racing | Phase::Done(_)) {
            return;
        }
        let n = self.karts();
        self.checks.resize(n, Vec::new());
        for k in 0..n {
            let l = self.laps_of(k);
            if l.finish.is_some() {
                continue;
            }
            let passed = (l.progress / self.check_every).floor().max(0.0) as usize;
            while self.checks[k].len() < passed {
                self.checks[k].push(self.clock);
            }
        }
    }

    /// Seconds kart `b` passed the last checkpoint both have passed after
    /// kart `a` did: how far `b` trails `a`, as of then.
    pub(super) fn check_gap(&self, a: usize, b: usize) -> Option<f32> {
        let (ca, cb) = (self.checks.get(a)?, self.checks.get(b)?);
        let c = ca.len().min(cb.len()).checked_sub(1)?;
        Some(cb[c] - ca[c])
    }
}

/// Where `car`'s wheels meet the road: each wheel that is down, or all four
/// for a rival carried out of sight (`ghost`), which is held at the road's
/// height and has no wheels touching anything.
fn polish_wheels(car: &Vehicle, ghost: bool) -> Vec<Vec3> {
    let down = car.up() * -1.0;
    (0..4)
        .filter(|&i| ghost || car.wheels[i].down)
        .map(|i| {
            let w = &car.wheels[i];
            let mount = car.b.pos + car.b.rot * car.spec.mount(i);
            if ghost {
                Vec3::new(mount.x, car.b.pos.y - 0.4, mount.z)
            } else {
                mount + down * (w.t + car.spec.wheel_radius)
            }
        })
        .collect()
}

/// `KART_TRACE=K[,K..][@FROM-TO]`: kart K's driving printed every tenth of a
/// second (between FROM and TO seconds of racing), for finding out why a
/// rival does what it does.
fn trace_kart(k: usize, clock: f32, p: &Place, car: &Vehicle, d: &Driver, c: &Controls, track: &Track) {
    static WHO: std::sync::OnceLock<Option<(Vec<usize>, f32, f32)>> = std::sync::OnceLock::new();
    let Some((who, from, to)) = WHO.get_or_init(|| {
        let v = lur_base::knob::KART_TRACE.get()?;
        let (ks, span) = v.split_once('@').unwrap_or((&v, "0-9999"));
        let (a, b) = span.split_once('-').unwrap_or(("0", "9999"));
        Some((ks.split(',').filter_map(|x| x.parse().ok()).collect(), a.parse().unwrap_or(0.0), b.parse().unwrap_or(9999.0)))
    }) else {
        return;
    };
    if !who.contains(&k) || clock < *from || clock > *to || (clock * 10.0).fract() > (1.0 / 6.0) {
        return;
    }
    let (_, dir) = track.at(p.s);
    let f = car.forward();
    let head = Vec2::new(f.x, f.z).normalize_or_zero();
    let ang = (dir.x * head.y - dir.y * head.x).atan2(dir.dot(head)).to_degrees();
    let vel = Vec2::new(car.b.vel.x, car.b.vel.z);
    let slip = if vel.length() > 1.0 { (head.x * vel.y - head.y * vel.x).atan2(head.dot(vel)).to_degrees() } else { 0.0 };
    println!(
        "TRACE {k} t {clock:.1} s {:.0} off {:.1} half {:.1} lane {:.1} line {:.1} v {:.1} want {:.1} head {ang:.0} slip {slip:.0} steer {:.2} thr {:.2} brk {:.2} hop {} drift {} ground {} mu {:.2} yaw {:.2}",
        p.s,
        p.off,
        track.width_at(p.s) * 0.5,
        d.lane,
        track.line_at(p.s) * d.style.line,
        car.v_fwd(),
        d.want,
        c.steer,
        c.throttle,
        c.brake,
        c.hop as u8,
        car.drift.is_some() as u8,
        car.grounded,
        car.ground_mu,
        car.b.ang.y,
    );
}

/// A bot that gets less than `NOWHERE_M` further round in `NOWHERE_S`
/// seconds is put back on the track.
const NOWHERE_M: f32 = 10.0;
const NOWHERE_S: f32 = 6.0;
/// A bot on the ground under a ribbon this long is put back this far before
/// its start.
const UNDER_S: f32 = 1.0;
const UNDER_BACK: f32 = 25.0;

/// Checkpoints about this many metres apart round the course (`checks`).
const CHECK_M: f32 = 100.0;

/// A bot stuck this long (under 1 m/s) backs out...
const STUCK_AFTER: f32 = 1.5;
/// ...for this long...
const BACK_SECS: f32 = 1.2;
/// ...and one still stuck after this long is put back on the track: a bot
/// only, so a race always finishes. The player's car only ever goes back
/// when far out of bounds.
const BOT_GIVE_UP: f32 = 10.0;

/// The driver for a car of `spec` with `brain`, at `level` of the grip and
/// braking it trusts: a kart's fitted to its kart, any other car's the
/// style bred for racing.
fn driver_style(spec: &Spec, brain: Brain, level: f32) -> Style {
    let base = if spec.handling == Handling::Kart { Style::for_kart(spec) } else { Style::racer() };
    let st = brain.style(base);
    let drift = if brain.drift_fit && spec.handling == Handling::Kart {
        st.drift * Style::drift_fit(spec)
    } else {
        st.drift
    };
    Style {
        corner_g: st.corner_g * level,
        brake_g: st.brake_g * level,
        drift,
        ..st
    }
}

/// A driver backing out of where it is stuck: reversing, steered so the
/// nose swings back toward the road (a car `off` metres right of the
/// centreline reverses steering right, which turns its nose left). None
/// while it isn't. `left` is the time left backing out.
fn unstick(left: &mut f32, slow: f32, off: f32, dt: f32) -> Option<Controls> {
    if *left <= 0.0 && slow > STUCK_AFTER {
        *left = BACK_SECS;
    }
    if *left <= 0.0 {
        return None;
    }
    *left -= dt;
    Some(Controls {
        brake: 1.0,
        steer: off.signum(),
        ..Default::default()
    })
}

/// Two cars touching (`vehicle::meet`): how they met, and where.
fn meet(a: &mut Vehicle, b: &mut Vehicle, store: &Store) -> (Met, Vec3) {
    let at = (a.pos() + b.pos()) * 0.5;
    (crate::vehicle::meet(a, b, Some(store)), at)
}

/// Seconds getting nowhere in a flood before a kart counts as drowned.
const FLOOD_STUCK: f32 = 4.0;

/// The BOOST item's kick, `ITEM_KICK` times a full drift's, and `secs` held
/// at the boosted top speed.
fn boost_kick(car: &mut Vehicle, secs: f32) {
    boost_kick_by(car, secs, ITEM_KICK);
}

/// The BOOST item's kick as a multiple of a full drift's (a pad's is
/// `ItemRules::pad_kick`).
const ITEM_KICK: f32 = 1.5;

/// The kick a full drift gives `k` times over, and `secs` held at the
/// boosted top speed: a pad's (`ItemRules::pad_kick`).
fn boost_kick_by(car: &mut Vehicle, secs: f32, k: f32) {
    let fwd = car.forward();
    car.b.vel += fwd * car.spec.drift_boost.max(3.0) * 2.0 * k;
    car.boost_for(secs);
}

/// How big a slam is, 0 to 1: full at a blow of `SLAM_FULL` m/s.
fn power(blow: f32) -> f32 {
    ((blow - SLAM) / (SLAM_FULL - SLAM)).clamp(0.0, 1.0)
}
const SLAM_FULL: f32 = 20.0;

/// The knock of two karts meeting, louder the harder.
fn knock_sound(at: Vec3, hard: f32) {
    if hard > 1.5 {
        crate::noises::emit(crate::noises::Noise::at(crate::noises::Kind::Clank, at, (0.2 + hard / 12.0).min(1.0)));
    }
}

impl crate::world_parts::Bodies for Race {}

impl Activity for Race {
    fn id(&self) -> ModeId {
        ModeId::Race
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    /// A kart bleeds nothing.
    fn cues(&mut self, _eye: Vec3, _felt: &mut Vec<crate::juice::Moment>) -> Vec<crate::combat::Cue> {
        let mut cues = self.combat_cues();
        cues.retain(|c| !matches!(c, crate::combat::Cue::Flesh { .. }));
        cues
    }

    fn flashes(&self) -> Vec<(Vec3, f32, [f32; 3], f32)> {
        Race::flashes(self)
    }

    /// Each rival's number and car, for their lights and their drift smoke.
    fn vehicles(&self, f: &mut dyn FnMut(usize, &Vehicle)) {
        for (i, b) in self.bots.iter().enumerate().filter(|(_, b)| !b.ghost) {
            f(self.humans + i, &b.car);
        }
    }

    fn vehicle_shielded(&self, who: usize) -> bool {
        self.shielded(who)
    }

    fn vehicle_brush(&mut self, who: usize, bulk: f32) -> bool {
        self.brush(who, bulk)
    }

    fn vehicle_bowled(&mut self, seat: usize, at: Vec3) {
        self.bowled(seat, at);
    }

    fn juice_context(&self) -> Option<crate::juice::Context> {
        Some(crate::juice::Context::Race)
    }

    fn keeps_when_parked(&self) -> bool {
        true
    }

    fn restart(&mut self) {
        Race::restart(self);
    }

    fn controls(&self) -> Option<crate::modes::Controls> {
        let mut rows = vec![
            Binding { input: Input::Fire, does: "USE WHAT THE KART CARRIES" },
            Binding { input: Input::AltFire, does: "THROW IT AHEAD" },
        ];
        if self.arms.all {
            rows.push(Binding { input: Input::Pick, does: "PICK A WEAPON" });
        }
        if self.trial() {
            rows.push(Binding { input: Input::Restart, does: "BACK TO THE LINE" });
        }
        Some(crate::modes::Controls { title: "RACE", rows })
    }

    fn outcome(&mut self) -> Option<crate::cup::Outcome> {
        use crate::cup::Outcome;
        if let Some(r) = self.take_run_report() {
            return Some(Outcome::Run(Box::new(r)));
        }
        if let Some((cup, finish)) = self.cup_final() {
            // A kart cup's class is the one it was raced at.
            return Some(Outcome::Trophy { cup, class: self.saved.class.clone(), finish });
        }
        if let Some(cup) = self.take_next() {
            return Some(Outcome::Next(cup));
        }
        self.take_leave().then_some(Outcome::Leave)
    }

    fn frame(&mut self, cx: &mut ActivityCtx, input: &MoveInput, actions: &mut crate::modes::Actions, _dt: f32) {
        self.skip_walk = input.jump || cx.guests.iter().any(|g| g.input.jump);
        self.again |= std::mem::take(&mut actions.accept);
        // On the results: Space or the item buttons skip the board's reveal,
        // Tab skips it or turns its page. Enter still does what it says.
        if matches!(self.phase, Phase::Done(_)) {
            let tab = actions.take(Input::Sheet);
            let skip = input.jump || actions.take(Input::Fire) || actions.take(Input::AltFire);
            self.board_keys(skip, tab);
        }
        self.pilots[0].keys(input, actions);
        for (g, p) in cx.guests.iter_mut().zip(self.pilots.iter_mut().skip(1)) {
            self.again |= std::mem::take(&mut g.actions.accept);
            p.keys(&g.input, &mut g.actions);
        }
        // In a race you stay in the car.
        for a in std::iter::once(actions).chain(cx.guests.iter_mut().map(|g| &mut g.actions)) {
            a.vehicle_toggle = false;
            a.bike_toggle = false;
            a.kayak_toggle = false;
            a.glide = false;
        }
    }

    fn holds_rides(&self) -> bool {
        true
    }

    /// The race itself, on every seat's ride and body as this step left
    /// them, and then what it has to show for it: the polish on the road,
    /// and a finish or a trial's best lap written to the save folder.
    fn after_bodies(&mut self, cx: ActivityCtx) {
        let mut wheels: Vec<Wheel> = std::iter::once(Wheel { ride: cx.ride, player: cx.player })
            .chain(cx.guests.iter_mut().map(|g| Wheel { ride: &mut g.ride, player: &mut g.player }))
            .collect();
        self.tick(&mut wheels, cx.store, cx.sea, cx.slopes, crate::world::clock::STEP);
        let (cleared, marks) = self.polish.take_marks();
        cx.polish.take(cleared, marks);
        self.keep_records(cx.saves);
    }

    /// Everything in the air, with the context's store and creatures, which
    /// `tick` doesn't have.
    fn step(&mut self, cx: ActivityCtx, _input: &MoveInput) {
        // The step the world is wiped in lays nothing: the wipe comes after
        // this step's edits and would take them with it.
        if self.clean_world {
            return;
        }
        self.arms.step(cx.store, cx.ents, cx.models, &self.track, cx.edits, crate::world::clock::STEP);
        self.course.take(cx.edits, &mut cx.ents.cues);
        for c in self.fx.drain(..) {
            crate::fx::cue(&mut cx.ents.cues, c);
        }
        // A lap's herd replaces the last lap's, and a race started over
        // begins with none of the last race's animals about.
        for e in self.course.take_gone() {
            let _ = cx.ents.world.despawn(e);
        }
        for (zone, name, x, z, seed) in self.course.take_spawns() {
            if let Some(s) = cx.ents.species.iter().position(|s| s.name == name) {
                if let Some(put) = cx.ents.place_one(s, (x, z), cx.store, cx.models, seed) {
                    self.course.placed(zone, put);
                }
            }
        }
    }

    fn wants_world_clean(&mut self) -> bool {
        std::mem::take(&mut self.clean_world)
    }

    fn overlay(&self, seat: usize, player: &Player, out: &mut lur_scene::overlay::Overlay) {
        self.arms.combat.draw(player.eye(1.0), out);
        self.draw_lock(seat, player, out);
        self.draw_draft(seat, out);
    }

    fn marks(&self, seat: usize, player: &Player) -> Vec<crate::modes::Mark> {
        let mut out: Vec<crate::modes::Mark> = self.lock_mark(seat, player).into_iter().collect();
        // What the mutators mark over a kart for everyone (the bounty, the
        // kart in last place): over its head, never the seat's own.
        if matches!(self.phase, Phase::Racing) {
            for hk in &self.hooks {
                for (k, word, ink) in hk.marked(self) {
                    let Some(p) = self.arms.poses.get(k).filter(|p| p.on && k != seat) else { continue };
                    out.push(crate::modes::Mark { at: p.pos + Vec3::Y * 2.2, ink, label: word.to_string() });
                }
            }
        }
        out
    }

    fn moments(&mut self, seat: usize) -> Vec<crate::juice::Moment> {
        let Some(p) = self.pilots.get_mut(seat) else { return Vec::new() };
        // Its own first: a new race's reset leads them.
        let mut out = p.moments.take();
        out.extend(self.shared.iter().map(|m| crate::juice::Moment::from(m.clone())));
        // The last seat to ask has been told what everybody is told.
        if seat + 1 == self.humans {
            self.shared.clear();
        }
        out
    }

    fn tide(&self) -> Option<f32> {
        self.course.tide()
    }

    fn sky_hold(&self) -> Option<crate::modes::SkyHold> {
        let plan = self.sky.as_ref()?;
        let (from, to, t) = plan.weather(self.clock);
        Some(crate::modes::SkyHold { from, to, t, hour: plan.hour(self.track.length) })
    }

    fn feel(&self, seat: usize, feel: &mut Feel) {
        if matches!(self.phase, Phase::Racing) {
            feel.draft = self.draft_charge(seat);
            feel.threat = self.threat(seat);
            if let Some(p) = self.pilots.get(seat).filter(|p| p.drift_dir != 0.0 && p.laps.finish.is_none()) {
                feel.drift = (p.tier.min(3) as f32 + 1.0) / 4.0;
                feel.drift_dir = p.drift_dir;
            }
        }
    }

    fn instances(&self, seat: usize, player: &Player, alpha: f32, weapons: usize, models: &[crate::models::Model], out: &mut Vec<(usize, crate::models::Instance)>) {
        self.arms_instances(player, alpha, weapons, models, out);
        self.gantry_instances(weapons, models, out);
        // A trial's ghost: the best lap's kart, faint, in seat 0's colour.
        let ghost = self.trial_ghost().and_then(|_| self.trial.as_ref()?.car.as_ref());
        if let (Some(car), Phase::Racing, None) = (ghost, &self.phase, self.pilots[0].laps.finish) {
            let from = out.len();
            crate::vehicle::draw::instances_ridden(car, alpha, self.base, models, true, false, 0, self.riders.first(), out);
            for (_, inst) in &mut out[from..] {
                *inst = inst.glass(0.35);
            }
        }
        let _ = seat;
        for (i, b) in self.bots.iter().enumerate() {
            let k = self.humans + i;
            // Out of an ELIMINATION race: gone from the road.
            if (b.home() && (b.ghost || b.car.waiting)) || self.is_gone(k) {
                continue;
            }
            let from = out.len();
            crate::vehicle::draw::instances_ridden(&b.car, alpha, self.base, models, true, false, k, self.riders.get(k), out);
            // Just put back on the track, or home on its lap of honour:
            // drawn faint while it passes through the others.
            if b.laps.ghost > 0.0 || b.home() {
                for (_, inst) in &mut out[from..] {
                    *inst = inst.glass(0.45);
                }
            }
            if self.harm.get(k).is_some_and(|h| h.flashing()) {
                crate::vehicle::draw::flash(&mut out[from..]);
            }
            if let Some(c) = self.harm.get(k).map(|h| h.chrome()).filter(|&c| c > 0.0) {
                crate::vehicle::draw::chrome(&mut out[from..], c);
            }
        }
    }

    fn hud(&self, seat: usize, hud: &mut Hud, pops: &crate::juice::Pops, w: f32, h: f32, s: f32, _fov: f32) {
        if seat < self.humans {
            self.draw_hud(seat, hud, pops, w, h, s);
            self.run_hud(seat, hud, w, s);
        }
    }
}
