//! The shooter's arena: health, dying, coming back, who killed whom.
//! One `modes::Activity`, started by `Game` on any world whose `world.json`
//! carries a `"shooter"` block.
//!
//! `Shooter` is two parts. The `Arena` here runs what every match shares:
//! the fighters and bots, the guns, the pads, the dead, the seats, the
//! cameras and the HUD. The `Rules` (`rules.rs`) say which game it is, and
//! the arena calls them wherever the games differ: deathmatch (`rules.rs`),
//! team deathmatch (`teams.rs`), capture the flag (`ctf.rs`) and the zombie
//! round (`zombies.rs`). Nothing in this file asks which of them is playing.
//!
//! Everything about the guns themselves is `combat/`, which this calls and
//! never reaches inside; everything about what a bot decides is `brain/`,
//! likewise; where a gun sits in the player's hands is `hold.rs` and the HUD
//! is `hud.rs`. A different kind of shooter -- one life, no respawn, a rifle
//! and a long valley -- is one more type with the `Rules` trait, in a file
//! of its own (docs/SHOOTER.md, docs/BOTS.md).
//!
//! The player is fighter 0 and the bots are 1.., in one list. Nothing below
//! this file knows which one is the human, so the match would run with no
//! player in it at all.

pub mod corpse;
pub mod ctf;
mod feats;
pub mod flag;
mod killcam;
pub mod gibs;
pub(crate) mod hold;
mod hud;
pub mod juggernaut;
pub mod ladder;
pub mod mutators;
pub mod relic;
pub mod rivals;
pub mod rules;
mod seats;
pub mod series;
mod sheet;
mod show;
mod spawn;
mod start;
mod tape;
pub use start::{start, Entry, NoStart};
pub mod pickup;
pub mod round;
pub mod teams;
pub mod zombies;

use crate::anim::figure;
use crate::brain::{self, avatar, duel, nav, person, Bot, Fighter, Foe, Me, Pilot, Score};
use crate::combat::weapon::{Arsenal, Trigger};
use crate::combat::{viewmodel, Combat, Hitbox, Scene};
use crate::creatures::terrain::{hurt_at, voxel_ground};
use crate::modes::Actions;
use crate::world::clock::STEP;
use crate::library::Library;
use crate::models::{Instance, Model};
use crate::modes::{Activity, ActivityCtx, Binding, Controls, Input, ModeId};
use crate::player::{MoveInput, Player};
use lur_ui::hud::Hud;
use crate::world::fields::{ShooterDef, SpawnPoint};
use crate::world::noise::Rng;
use crate::world::store::Store;
use glam::{Quat, Vec3};
use hold::Hold;
use rules::Rules;

/// How much narrower each wheel step makes the view down a sight, and how
/// many steps there are: the sniper rifle's 0.3 goes down to about 0.07.
const SIGHT_STEP: f32 = 0.7;
/// How much of a hit's flash a fighter that bleeds shows: the blood says it
/// instead (`Cue::Flesh`).
const BLEED_FLASH: f32 = 0.25;
const SIGHT_STEPS: u8 = 4;
/// How fast the view settles back after recoil, degrees a second.
/// Damage a corpse takes for each piece shot off it: about a fifth of a
/// second of minigun, and a sixth of the arc gun's beam.
const CHIP_HP: f32 = 15.0;
/// How near a round has to pass to a part of a corpse to land on it, metres.
const CHIP_REACH: f32 = 0.4;
/// What a round that chips a piece off puts into it, as a blast's `fling`
/// (`gibs::burst` gives a chunk about a quarter of this).
const CHIP_FLING: f32 = 16.0;
const RECOVER: f32 = 34.0;
/// The most recoil may hold the view up, degrees.
const CLIMB_MAX: f32 = 14.0;
/// Seconds a hit marker stays on the crosshair.
pub(crate) const MARK_S: f32 = 0.3;
/// Seconds the killing-blow marker stays on the crosshair.
pub(crate) const KILL_MARK_S: f32 = 0.5;
/// Under this share of their health the player is badly hurt, as far as
/// `Feel::hurt` goes.
const BADLY_HURT: f32 = 0.35;
/// Seconds a line of the kill feed is shown for.
const FEED_S: f32 = 3.5;
/// How many times the nav graph is rebuilt while the world streams in, and
/// how many frames apart the attempts are. Frames and not seconds, because
/// what it is waiting for is the streamer, which is budgeted per frame: a
/// headless run goes many times faster than real time and would otherwise
/// give up after a second of it.
const NAV_TRIES: u32 = 90;
const NAV_RETRY_FRAMES: u32 = 15;
/// Spawn points drawn before the one with the most room round it wins.
const SPAWN_DRAWS: usize = 4;
/// Steps the match keeps trying to stand the player on a spawn point, for
/// the same reason as `NAV_TRIES`: the floor under one is not there until
/// the world has streamed in. A match told to leave the player where they
/// are (`pin`) sets it to zero and never looks again.
const PLACE_TRIES: u32 = 150;
/// Metres a second below which the blow that killed a body is not worth
/// throwing it with: it goes over where it stood, as a body that walked into
/// a pit does.
const FLUNG: f32 = 1.5;
/// How far above the world's own spawn floor a respawn looks for its floor.
/// Without this a roofed arena puts bodies on the roof.
const SPAWN_SLACK: f32 = 3.0;
/// How long a noise is worth walking toward, and how far a shot carries.
///
/// Three seconds because that is about how long the information is good
/// for: `HUNT_S` in `brain::duel` is the same number for the same reason,
/// and a bot that sets off toward a gun it heard five seconds ago arrives
/// somewhere nobody is. Forty metres covers Slagdeck end to end, which is
/// the point -- an arena where a firefight is private is an arena where two
/// bots can spend a minute not finding each other.
const EARSHOT_S: f32 = 3.0;
const SHOT_REACH_M: f32 = 40.0;
/// How old a teammate's sighting may be and still count as seeing somebody
/// now: a little over the interval a bot looks at (`senses::LOOK_EVERY`).
const SEEN_FRESH_S: f32 = 0.35;

/// A match: the arena, and the rules it is being played by. This is the
/// `Activity` the app holds. It reads as the arena (`Deref`), so `sh.me`,
/// `sh.bots` and the arena's own methods are reached through it; what the
/// rules own is asked for by name (`Shooter::ctf`, `Shooter::zombie_round`).
pub struct Shooter {
    arena: Arena,
    rules: Box<dyn Rules>,
}

impl std::ops::Deref for Shooter {
    type Target = Arena;
    fn deref(&self) -> &Arena {
        &self.arena
    }
}

impl std::ops::DerefMut for Shooter {
    fn deref_mut(&mut self) -> &mut Arena {
        &mut self.arena
    }
}

/// What every ruleset shares: the fighters and the bots, the guns, the pads,
/// the dead, the other seats, the cameras, the scoreboard and the HUD's own
/// parts. It knows nothing of which game is being played; where that
/// matters it is handed the rules (rules.rs) and asks.
pub struct Arena {
    /// The map's `"shooter"` block as this match plays it.
    pub(crate) def: ShooterDef,
    pub combat: Combat,
    /// Where bots may walk (brain/nav.rs). Built from the world rather
    /// than at load: see `settle_nav`.
    nav: nav::Graph,
    /// Attempts left at resolving the graph against the real geometry, and
    /// the seconds until the next one. The voxels round a node have to be
    /// streamed in before the floor under it can be found, and at the moment
    /// a match starts only the ground by the spawn point is loaded.
    nav_tries: u32,
    nav_due: u32,
    /// The same cadence for the pads whose ground had not arrived.
    pad_due: u32,
    /// The player: fighter 0.
    pub me: Fighter,
    /// Everyone else, fighter 1 upward.
    pub bots: Vec<Bot>,
    /// Degrees of recoil the player's view is still holding.
    climb: f32,
    /// The player is looking down a sight this frame: the right button on a
    /// gun with a `zoom`. The view narrows (`Activity::zoom`) and the HUD
    /// draws the scope.
    pub(crate) sighted: bool,
    /// Wheel steps of extra magnification down the sight, 0 to `SIGHT_STEPS`.
    /// Kept when the sight comes down, so the next look is at the same power.
    sight_steps: u8,
    pub mark: f32,
    /// How big the hit marker is drawn, 0 to 1 by the damage that set it
    /// off, and whether that was a head shot.
    pub(crate) mark_size: f32,
    pub mark_head: bool,
    /// Seconds left of the killing-blow marker.
    pub mark_kill: f32,
    /// What the player is told of the fight (feats.rs).
    pub(crate) feats: feats::Feats,
    /// Where the player was last step and the way they faced, for the HUD's
    /// pointers.
    pub(crate) me_at: (Vec3, f32),
    /// Chunks of bodies lying about (gibs.rs): what a blast broke a bot
    /// into, and the pieces shot off a corpse. Seconds since they came off,
    /// and seconds before they are cleared away.
    gibs: Vec<(f32, f32, Vec<gibs::Gib>, usize)>,
    /// The dead, lying where they fell (corpse.rs). Each is its own thing:
    /// the bot it was has usually respawned long before it is cleared.
    pub(crate) corpses: Vec<corpse::Corpse>,
    /// The player's boost meter, mirrored off their body each tick so the
    /// HUD (hud.rs) can draw it without being handed a `Player`. How much is
    /// left, and whether it is being spent.
    pub(crate) boost: Option<(f32, bool)>,
    /// Spawn points are drawn from this, not taken in turn.
    spawn_rng: Rng,
    /// Steps left in which to stand the player on a spawn point, and where
    /// the world left them before that happened. A match begins with the
    /// player wherever `Game` put them, which is not a spawn point, so one
    /// is found for them -- again and again until the floor under it has
    /// streamed in, and not at all once they have walked off by themselves.
    me_to_the_field: u32,
    me_was: Option<Vec3>,
    /// A new match wants the arena back as it was built: the holes the last
    /// one blew in it belong to that match, not to the map.
    clean_world: bool,
    /// The world's own spawn, which is both the fallback spawn and the floor
    /// every nav height is measured from.
    home: (Vec3, f32),
    note: Option<String>,
    /// Seconds since the match began, which the brains measure by.
    now: f32,
    /// The two mouse buttons as they were held this frame (`frame`), for
    /// the steps to pull the trigger with.
    held: (bool, bool),
    /// Enter was pressed since the last step: another match, once the
    /// scoreboard has been up long enough (round.rs).
    again: bool,
    /// Who killed whom, newest last.
    pub(crate) feed: Vec<(String, f32)>,
    /// The gun in the player's hands (hold.rs).
    hold: Hold,
    /// Set once the graph has settled: every bot is re-placed on real ground.
    bots_to_the_field: bool,
    /// The rings on the floor where fighters are about to come back, and
    /// the spawn each of those is being given, by fighter (spawn.rs).
    rings: Vec<spawn::Ring>,
    reserved: Vec<Option<SpawnPoint>>,
    /// The match: the target score, the end of it and the scoreboard
    /// (round.rs).
    round: round::Round,
    /// What the bots are drawn as: the library's robot, rigged
    /// (`brain::avatar`). Only drawing and the muzzle read it.
    avatar: avatar::Avatar,
    /// What is lying about to be picked up (pickup.rs). Placed on the same
    /// clock as the nav graph, for the same reason: the floor under a pad is
    /// not there until the world has streamed in.
    pickups: pickup::Pickups,
    /// Scratch for the pads a bot would be glad of, so thinking does not
    /// allocate once per bot per frame.
    lures: Vec<brain::Lure>,
    /// What has been heard lately. Trimmed to the last `EARSHOT_S` every
    /// time a brain is handed it, so it stays a handful of entries.
    noises: Vec<brain::Noise>,
    /// The player is not in this match (`bench_player`): nothing targets
    /// them and nothing can hurt them. For the tournament, where the only
    /// player is a `Player` standing at the spawn doing nothing -- which is
    /// not a neutral thing to leave in a measurement. It is a free kill for
    /// whoever walks past it, so a quarter of the fight bracket's score was
    /// who found the statue first, and in the movement bracket a lone bot
    /// that spotted it stopped exploring and fought it for the rest of the
    /// round, on the deck floor, which is where the spawn is.
    bench: bool,
    /// What the rules have asked of each bot this step, bot order
    /// (`Rules::plan`). All None in a deathmatch.
    pub(crate) orders: Vec<Option<brain::Order>>,
    /// The terrain class the player last stood on, where the game paces by
    /// terrain (`pace_over_ground`); for the headless report.
    pub(crate) me_ground: &'static str,
    /// The player's velocity and footing last step, for the crosshair to
    /// open with the spread the move adds (`FireDef::move_spread`).
    pub(crate) me_motion: (Vec3, bool),
    /// The opening shot (show.rs), until it has run.
    intro: Option<show::Intro>,
    /// What the player watches while they are dead (show.rs).
    death: Option<show::DeathView>,
    /// The cup this match is a round of (series.rs).
    series: series::Series,
    /// The other people at the screen, each playing one of `bots`
    /// (seats.rs), and how the first seat's body looks to them.
    pub(crate) guests: Vec<seats::Guest>,
    me_body: Option<seats::Body>,
    /// Each bot's skill, bot order, for the record against it.
    skills: Vec<String>,
    /// The player's record against the bots (rivals.rs), once the save
    /// folder is known; None where it is not kept.
    book: Option<Book>,
    /// Whether this run keeps the record at all: a headless run with the
    /// default save folder does not, so tests never touch the real one.
    pub keep_records: bool,
    /// The last few seconds, for the kill camera (tape.rs, killcam.rs).
    tape: crate::replay::Ring<tape::Sample>,
    killcam: Option<killcam::KillCam>,
    /// The KILL CAMERA setting, handed down by the game each frame.
    pub kill_camera: bool,
    /// The stats sheet is up (sheet.rs): Tab during a match, and the final
    /// board's second page after it.
    pub(crate) sheet: bool,
    /// Asked for from the pause menu: start the match again next step.
    restart_asked: bool,
    /// The final board has had its extras and head-to-head put on it.
    dressed: bool,
    /// Fire and jump as they were last step, so a press (not a hold)
    /// finishes the final board's reveal.
    skip_keys: (bool, bool),
    /// A debug view (`--watch`): the camera over the shoulder of this bot,
    /// by fighter index, instead of the player's eyes.
    pub watch: Option<usize>,
}

/// The record against the bots, and what it said when the match began.
struct Book {
    dir: std::path::PathBuf,
    rivals: rivals::Rivals,
    /// Each bot's all-time line at the start of the match, bot order.
    before: Vec<rivals::Line>,
    /// This match has been counted as played.
    counted: bool,
}

/// How tall a pickup's column of light stands on a pad of the middle size,
/// metres, and where it starts: clear of the blob turning at knee height,
/// and tall enough to clear a bot standing in front of it.
const BEACON_M: f32 = 2.4;
/// How far the foot of a pickup floats over its platform, metres.
const PICKUP_CLEAR_M: f32 = 0.22;
/// How opaque a pickup is drawn: the rounds and the guns, and the lit cross
/// and plate, which light themselves and so can be thinner and still read.
const PICKUP_A: f32 = 0.7;
const PICKUP_GLOW_A: f32 = 0.6;
const BEACON_FOOT_M: f32 = 0.75;
/// How wide the column is drawn at its foot, metres.
const BEACON_W_M: f32 = 0.07;
/// How strong it is at its foot, before the fade up it.
const BEACON_A: f32 = 0.22;
/// How many bands it is drawn in: enough to fade smoothly, few enough that
/// thirty pads are a hundred lines and not a thousand.
const BEACON_BANDS: usize = 5;
/// Nearer than this and the column is not drawn, metres.
const BEACON_NEAR_M: f32 = 2.5;

/// A fighter as this world's rules have it: its guns, its health, the
/// armour it starts in and the armour it can wear. The two armours are
/// different numbers because of the pads -- an arena with armour on its
/// floor issues none at spawn and a capacity of `armour_max` to fill from
/// them, and one without issues what it wants worn.
/// The seed for the spawn stream, which is the one thing here the clock
/// gets a say in. Everything else a match draws is seeded from the world, so
/// that a headless run repeats; but a seed from the world is the same seed
/// every time you press play, and then every match on a map opens in the
/// same corner, which is the thing this is meant to stop.
pub fn spawn_seed(seed: u32) -> u32 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u32);
    crate::world::noise::hash32(seed ^ now) | 1
}

/// Stand a body at `pos` facing `yaw`, carrying nothing over from where it
/// was: no velocity, and no trail for the draw to interpolate along.
fn stand(player: &mut Player, pos: Vec3, yaw: f32) {
    player.pos = pos;
    player.prev_pos = pos;
    player.body.vel = Vec3::ZERO;
    player.yaw = yaw;
}

fn new_fighter(lib: &Library, rules: &ShooterDef) -> Fighter {
    let mut f = Fighter::new(arsenal(lib, rules), rules.health, rules.armour);
    f.armour_cap(rules.armour_max.unwrap_or(rules.armour));
    f.health_cap(rules.health_max.unwrap_or(crate::brain::HEALTH_MAX));
    f
}

impl Shooter {
    /// `home` is the world's spawn point and bearing: the fallback when the
    /// rules list no spawns of their own, and the floor every nav node's
    /// height is measured from.
    ///
    /// The spawn draw is seeded from the clock (`spawn_seed`), so two
    /// matches on one map do not open in the same corner. `repeatable` is
    /// the same match with that drawn from `seed` instead, for anything
    /// measuring.
    pub fn new(lib: &Library, rules: &ShooterDef, home: (Vec3, f32), store: &Store, seed: u32) -> Shooter {
        Shooter::make(lib, rules, home, store, seed, spawn_seed(seed))
    }

    /// A match that repeats: the spawn points come out of `seed` rather than
    /// off the clock, so the same arguments give the same match.
    ///
    /// This exists because they did not. The tournament and the weapon bench
    /// both run a round, change one thing and run it again, and both were
    /// built on the belief -- written down in `tools::tourney`'s own header
    /// -- that there is no wall clock anywhere in the loop. There was one,
    /// in `spawn_seed`, and it put the bots somewhere else every round: the
    /// same bot on the same seed dealt 64 damage and then 101. That is most
    /// of why the fight bracket could never separate anything, and it was
    /// found by having the bracket check whether a round repeats at all.
    pub fn repeatable(lib: &Library, rules: &ShooterDef, home: (Vec3, f32), store: &Store, seed: u32) -> Shooter {
        Shooter::make(lib, rules, home, store, seed, crate::world::noise::hash32(seed ^ 0x5bd1) | 1)
    }

    fn make(lib: &Library, rules: &ShooterDef, home: (Vec3, f32), store: &Store, seed: u32, spawns: u32) -> Shooter {
        let game = rules::for_def(rules);
        // The mutators may change the map's guns and pads before anybody is
        // armed from them.
        let mut def = rules.clone();
        game.shape(&mut def);
        let arena = Arena::make(lib, &def, &*game, home, store, seed, spawns);
        Shooter { arena, rules: game }
    }

    /// The relic, when the match is played under it (relic.rs).
    pub fn relic(&self) -> Option<&relic::Relic> {
        self.rules.hook(relic::NAME).and_then(|h| h.as_any().downcast_ref())
    }

    /// Every relic event of the match so far, with when it happened.
    pub fn relic_log(&self) -> &[(f32, relic::Event)] {
        self.relic().map_or(&[], |r| &r.log)
    }

    /// Who won the match, once it is over: the top row of the board.
    pub fn winner(&self) -> Option<String> {
        self.round.winner().map(str::to_string)
    }

    /// How the relic went, for the headless report: its point, each event
    /// with its time, and how often it changed hands. None without it.
    pub fn relic_report(&self) -> Option<serde_json::Value> {
        let r = self.relic()?;
        let line = |t: f32, e: &relic::Event| {
            let what = match *e {
                relic::Event::Taken { by } => format!("taken by {}", self.name_of(by)),
                relic::Event::Dropped { by, at } => format!("dropped by {} at {:.0},{:.0},{:.0}", self.name_of(by), at.x, at.y, at.z),
                relic::Event::Returned { lost } => format!("back to its point{}", if lost { " (lost)" } else { "" }),
                relic::Event::Worth(n) => format!("worth {n} a second"),
                relic::Event::Bounty { by, who, points } => format!("{} killed the holder {} for {points}", self.name_of(by), self.name_of(who)),
                relic::Event::Closing => "last 30 seconds".to_string(),
            };
            format!("{:>6.1}s {what}", t)
        };
        let taken: Vec<usize> = r.log.iter().filter_map(|(_, e)| if let relic::Event::Taken { by } = e { Some(*by) } else { None }).collect();
        let mut holders = taken.clone();
        holders.sort_unstable();
        holders.dedup();
        Some(serde_json::json!({
            "point": r.home.map(|h| [h.x, h.y, h.z]),
            "taken": taken.len(),
            "holders": holders.iter().map(|&w| self.name_of(w)).collect::<Vec<_>>(),
            "events": r.log.iter().map(|(t, e)| line(*t, e)).collect::<Vec<_>>(),
        }))
    }

    /// How the gun ladder went, for the headless report: each step with its
    /// time, everybody's rung at the end, and the longest anybody sat on one
    /// rung. None without it.
    pub fn ladder_report(&self) -> Option<serde_json::Value> {
        let l: &ladder::Ladder = self.rules.hook(ladder::NAME).and_then(|h| h.as_any().downcast_ref())?;
        let line = |t: f32, s: &ladder::Step| {
            let what = match *s {
                ladder::Step::Up { who, to } => format!("{} up to rung {} ({})", self.name_of(who), to + 1, l.p.rungs.get(to).map_or("", |g| g.as_str())),
                ladder::Step::Down { who, to } => format!("{} down to rung {}", self.name_of(who), to + 1),
                ladder::Step::Topped { who } => format!("{} finished the ladder", self.name_of(who)),
            };
            format!("{t:>6.1}s {what}")
        };
        // Per rung, the longest anybody stood on it before moving up.
        let mut since: Vec<(usize, f32)> = vec![(0, 0.0); self.bots.len() + 1];
        let mut stall = vec![0.0f32; l.p.rungs.len()];
        for (t, s) in &l.log {
            let (who, to) = match *s {
                ladder::Step::Up { who, to } | ladder::Step::Down { who, to } => (who, Some(to)),
                ladder::Step::Topped { who } => (who, None),
            };
            if let Some(p) = since.get_mut(who) {
                if let Some(w) = stall.get_mut(p.0) {
                    *w = w.max(t - p.1);
                }
                *p = (to.unwrap_or(p.0), *t);
            }
        }
        Some(serde_json::json!({
            "rungs": l.p.rungs,
            "at_end": (0..=self.bots.len()).map(|w| format!("{} {}", self.name_of(w), l.rung.get(w).map_or(1, |r| r + 1))).collect::<Vec<_>>(),
            "longest_on_rung_s": stall,
            "steps": l.log.iter().map(|(t, s)| line(*t, s)).collect::<Vec<_>>(),
        }))
    }

    /// What share of the map's own gravity the match is played at.
    pub fn gravity_share(&self) -> f32 {
        self.def.gravity.unwrap_or(1.0)
    }

    /// The capture-the-flag rules, when that is the match.
    pub fn ctf(&self) -> Option<&ctf::Ctf> {
        self.rules.as_any().downcast_ref()
    }

    fn ctf_mut(&mut self) -> Option<&mut ctf::Ctf> {
        self.rules.as_any_mut().downcast_mut()
    }

    /// Have side `team` of a team deathmatch play without its squad brain
    /// (`brain::squad`), for the bench.
    pub fn no_squad(&mut self, team: u8) {
        if let Some(t) = self.rules.as_any_mut().downcast_mut::<teams::Teams>() {
            t.squads[team as usize].off = true;
        }
    }

    /// Run side `team` by another coach (`brain::team::Coach`), for the CTF
    /// bench's controls.
    pub fn coach(&mut self, team: u8, coach: brain::team::Coach) {
        if let Some(c) = self.ctf_mut() {
            c.coach(team, coach);
        }
    }

    /// Every flag event of the match so far, with when it happened.
    pub fn flag_log(&self) -> &[(f32, flag::Event)] {
        self.ctf().map_or(&[], |c| &c.log)
    }

    /// Side `team`'s flag as it stands this step, and where it is (on its
    /// carrier when carried), for the tools.
    pub fn flag_now(&self, team: u8, player: &Player) -> Option<(flag::State, Vec3)> {
        self.ctf()?.flag_now(&self.arena, team, player)
    }

    /// Where side `team`'s stand is, once placed.
    pub fn flag_stand(&self, team: u8) -> Option<Vec3> {
        self.ctf()?.flag_stand(team)
    }

    /// Each side's captures.
    pub fn captures(&self) -> [u32; 2] {
        self.ctf().map_or([0; 2], |c| c.captures())
    }

    /// A debug hook (`--kill-me`): the player killed now by the living foe
    /// most nearly facing them, as a shot of theirs would, so the kill
    /// camera can be seen on cue.
    pub fn kill_me(&mut self, player: &Player) {
        if !self.arena.me.alive() {
            return;
        }
        let me = player.eye(1.0);
        let team = self.arena.me.team;
        let by = self
            .arena
            .bots
            .iter()
            .enumerate()
            .filter(|(_, b)| b.fighter.alive() && (team.is_none() || b.fighter.team != team))
            .map(|(i, b)| (i + 1, b.body.forward().dot((me - b.body.eye(1.0)).normalize_or_zero()) - b.pos().distance(me) * 0.01))
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i);
        let Some(by) = by else { return };
        self.arena.feats.by_ground = false;
        self.arena.down(&mut *self.rules, 0, by, player, Vec3::ZERO, false);
    }

    /// A debug view (`--watch`): close behind and above a bot's right
    /// shoulder, looking where it looks, so what it carries can be seen.
    fn watch_camera(&self) -> Option<crate::rig::Camera> {
        let b = self.arena.bots.get(self.arena.watch?.checked_sub(1)?)?;
        let at = b.body.pos;
        let (sy, cy) = b.body.yaw.sin_cos();
        let (fwd, right) = (Vec3::new(-sy, 0.0, -cy), Vec3::new(cy, 0.0, -sy));
        let eye = at + Vec3::Y * 2.1 - fwd * 2.2 + right * 0.7;
        let look = at + Vec3::Y * 1.0 + fwd * 1.5;
        Some(crate::rig::Camera { eye, fwd: (look - eye).normalize_or(fwd), up: Vec3::Y, fov_scale: 1.0 })
    }

    /// A debug hook (`--spawn-shot`): where the first spawn ring is that
    /// has been up `s` seconds (or, `after`, whose fighter came back `s`
    /// seconds ago; respawns only, not the first spawns' flashes).
    pub fn ring_at(&self, after: bool, s: f32) -> Option<Vec3> {
        self.arena.rings.iter().find(|r| if after { r.lead > 0.0 && r.arrived.is_some_and(|a| r.age - a >= s) } else { r.arrived.is_none() && r.age >= s }).map(|r| r.at)
    }

    /// A debug hook (`--end-match`): the match over now, as its clock would
    /// end it.
    pub fn end_match(&mut self) {
        let board = self.arena.scores();
        let sides = self.arena.sides();
        let totals = self.rules.totals(&self.arena);
        self.arena.round.end_now(totals, &board, &sides);
    }

    /// What seat `seat`'s HUD reads of its own fighter.
    pub(crate) fn seen(&self, seat: usize) -> hud::Seen<'_> {
        self.arena.seen(&*self.rules, seat)
    }
}

impl Arena {
    /// The arena for a match of `game` on the map `rules` describes.
    fn make(lib: &Library, rules: &ShooterDef, game: &dyn Rules, home: (Vec3, f32), store: &Store, seed: u32, spawns: u32) -> Arena {
        let mut me = new_fighter(lib, rules);
        me.revive(rules.give_all);
        let mut sh = Arena {
            def: rules.clone(),
            combat: Combat::new(seed ^ 0x5110),
            nav: nav::Graph::default(),
            nav_tries: NAV_TRIES,
            nav_due: 0,
            pad_due: 0,
            me,
            bots: Vec::new(),
            climb: 0.0,
            sighted: false,
            sight_steps: 0,
            mark: 0.0,
            mark_size: 0.0,
            mark_head: false,
            mark_kill: 0.0,
            feats: feats::Feats::fresh(),
            me_at: (home.0, home.1),
            gibs: Vec::new(),
            corpses: Vec::new(),
            boost: None,
            spawn_rng: Rng::new(spawns),
            me_to_the_field: PLACE_TRIES,
            me_was: None,
            clean_world: false,
            home,
            note: None,
            now: 0.0,
            held: (false, false),
            again: false,
            feed: Vec::new(),
            hold: Hold::default(),
            bots_to_the_field: false,
            rings: Vec::new(),
            reserved: Vec::new(),
            bench: false,
            round: game.round(rules),
            // The palette slots were filled when the models were built
            // (`Game::add_ride_models`); this call wants the rig, and
            // `build` is pure in the library, so the two agree.
            avatar: avatar::build(Some(lib), &mut crate::models::palette()),
            pickups: pickup::Pickups::default(),
            lures: Vec::new(),
            noises: Vec::new(),
            orders: Vec::new(),
            me_ground: "",
            me_motion: (Vec3::ZERO, true),
            intro: None,
            death: None,
            series: series::Series::default(),
            guests: Vec::new(),
            me_body: None,
            skills: Vec::new(),
            book: None,
            keep_records: true,
            tape: crate::replay::Ring::default(),
            killcam: None,
            kill_camera: true,
            sheet: false,
            restart_asked: false,
            dressed: false,
            skip_keys: (true, true),
            watch: None,
        };
        let want = rules.bots.clone();
        let mut taken: Vec<Vec3> = Vec::new();
        // The sides, in a team match: the player's and each bot's.
        let sides = game.sides(rules);
        if let Some((me, _)) = &sides {
            sh.me.team = Some(*me);
        }
        let mut members = [0usize; 2];
        for (i, def) in want.iter().enumerate() {
            let team = sides.as_ref().map(|(_, t)| t[i]);
            let Some(base) = person::level(&def.skill) else {
                eprintln!("world.json shooter: no difficulty called {} (one of {:?})", def.skill, person::NAMES);
                continue;
            };
            let at = sh.next_spawn(&taken, team);
            let pos = sh.floor_at(store, at.at[0], at.at[1], at.ceiling, sh.home.0.y).0;
            taken.push(pos);
            let mut body = Player::new(pos, -at.bearing.to_radians());
            body.pitch = 0.0;
            // The shooter's rules are what put a body on the arena's
            // movement -- the boost, the dodges, three jumps -- and a bot
            // walks rather than rides (`Player::walk`), so it is set here
            // rather than read off a ride every step.
            body.arena = true;
            body.air_jumps = 3;
            // Its own colour out of the roster, unless the world insisted
            // on one. Nobody has to name a colour for a match to have every
            // bot in it told apart.
            // In a team match the side's colour, which is the point of a
            // side, and the world's own colour for a bot is not used.
            let tint = match team {
                Some(t) => {
                    members[t as usize] += 1;
                    teams::tint(t, members[t as usize] - 1)
                }
                None => def.colour.map_or_else(|| avatar::team_tint(i), |c| [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]),
            };
            let mut fighter = new_fighter(lib, rules);
            fighter.revive(rules.give_all);
            fighter.team = team;
            sh.skills.push(def.skill.clone());
            sh.bots.push(Bot::new(
                &def.name,
                body,
                fighter,
                base.flavour(def.bold, def.steady),
                Box::new(duel::Duel::playing(
                    seed ^ 0x9e37 ^ (i as u32 + 1).wrapping_mul(0x85eb),
                    duel::Style::switched(&def.without, &def.with, |w| eprintln!("world.json shooter: bot {}: {w}", def.name)).tuned(&def.tune, |w| eprintln!("world.json shooter: bot {}: {w}", def.name)),
                )),
                tint,
                &sh.avatar,
                seed ^ (i as u32 + 1).wrapping_mul(0x27d4),
            ));
        }
        if !sh.bots.is_empty() && sh.def.nav.nodes.is_empty() {
            eprintln!("world.json shooter: {} bots and no nav graph, so they will stand still", sh.bots.len());
        }
        sh.combat.spoil_mat = rules.spoil.as_deref().and_then(|n| lib.material(n)).unwrap_or(0);
        sh
    }

    /// The floor the world's own spawn point stands on: the datum every
    /// height in `world.json` is measured from, nav nodes and pads alike,
    /// and the same one `Game` hands the platforms.
    ///
    /// Not the floor under the player, which is where this used to look. By
    /// the time anything asks, the player is standing on one of the match's
    /// spawn points, and on a map with storeys that is some other floor: on
    /// one imported map it put the datum 4.75 m up and carried every node and pad with
    /// it, which is what the "wanted 31.2 m and found floor at 26.5 m"
    /// warnings were. The player's floor is kept as the fallback, because it
    /// is the one column certain to be loaded, and the retries are there for
    /// the spawn's own chunk arriving late.
    fn datum(&self, store: &Store, player: &Player) -> f32 {
        let home = self.home.0;
        voxel_ground(store, home.x, home.z, home.y + 1.0)
            .or_else(|| voxel_ground(store, player.pos.x, player.pos.z, player.pos.y + 1.0))
            .map_or(home.y, |(y, _)| y)
    }

    /// Try to resolve the nav graph against the voxels, and keep trying
    /// until every node finds its floor.
    ///
    /// A world states each node's height as metres above the floor its own
    /// spawn point stands on, and the real floor is whatever the structure
    /// that was built there actually left. Both of those need the chunk to
    /// be loaded, and at the moment a match starts only the ground round the
    /// spawn is. So this runs every half second until nothing is missing,
    /// and gives up after a few seconds rather than retrying forever on a
    /// graph whose nodes are simply in the wrong place.
    fn settle_nav(&mut self, rules: &mut dyn Rules, store: &Store, player: &Player) {
        self.nav_due = self.nav_due.saturating_sub(1);
        if self.nav_tries == 0 || self.nav_due > 0 {
            return;
        }
        self.nav_due = NAV_RETRY_FRAMES;
        self.nav_tries -= 1;
        let last = self.nav_tries == 0;
        let base = self.datum(store, player);
        let mut missing = 0;
        let nav = nav::Graph::build(
            &self.def.nav,
            base,
            |x, z, under| voxel_ground(store, x, z, under).map(|(y, _)| y),
            |at| hurt_at(store, at, 0.3) > 0.0,
            |w| {
                missing += 1;
                if last {
                    eprintln!("world.json shooter nav: {w}");
                }
            },
        );
        // Take the best graph going every time rather than holding out for
        // a perfect one: a node whose chunk is still loading keeps the
        // height the world stated, which is roughly right, and a bot with
        // most of a map is far better off than a bot with none of it.
        self.nav = nav;
        let settled = missing == 0 || last;
        if settled {
            self.nav_tries = 0;
        }
        // Only once the graph has settled, which is also when the ground
        // under the spawn points has streamed in. Placing them on the first
        // attempt drops every bot two metres at the start of a match,
        // because `floor_at` falls back to the world's spawn height when
        // the column it is asking about is not loaded yet.
        if settled {
            // The ground under the bots exists now, so put them on it: when
            // they were made it did not, and they were left standing at the
            // world's own spawn height.
            self.bots_to_the_field = true;
        }
        // The pads go down on the first pass, settled or not.
        //
        // They used to wait for the graph with the bots, and on Slagdeck the
        // graph never settles -- a handful of its nodes never find a floor --
        // so the pads were laid by the give-up branch ninety tries later.
        // That is twenty-two seconds of a match with nothing on the floor of
        // the arena at all, which is most of what "I never see a health pack"
        // was. A pad whose column has not loaded takes the height the world
        // stated, which is right to a voxel or two, and `settle_pads` asks
        // again for the ones that need it -- the machinery was already there
        // and had nothing to do, because nothing was ever placed early.
        rules.place(self, store, base);
        if self.pickups.is_empty() && !self.def.pickups.is_empty() {
            let defs = self.def.pickups.clone();
            let mut bad = Vec::new();
            self.pickups = pickup::Pickups::new(&defs, |x, z, up| self.pad_floor(store, base, x, z, up), |w| bad.push(w));
            for p in &mut self.pickups.pads {
                p.stash = self.def.ammo_without_gun;
            }
            for w in bad {
                eprintln!("world.json shooter pickups: {w}");
            }
        }
    }

    pub fn alive(&self) -> bool {
        self.me.alive()
    }

    /// Whether the match is over, and if so whether the player won it, on
    /// their own or with their side. A draw is not a win.
    pub fn ended(&self) -> Option<bool> {
        let r = &self.round;
        r.frozen().then(|| r.won_by_me() || r.winning_side().is_some_and(|t| self.sides().first() == Some(&Some(t))))
    }

    /// Seconds left of a match with a clock.
    pub fn time_left(&self) -> Option<f32> {
        self.round.left()
    }

    /// The nav graph, for the headless tools.
    /// Seconds of match the activity has seen, which is not wall clock.
    pub fn elapsed(&self) -> f32 {
        self.now
    }

    pub fn nav(&self) -> &nav::Graph {
        &self.nav
    }

    /// Everyone's name and score, player first. The one way to read the
    /// state of a match from outside: a score limit, a final scoreboard or a
    /// test wants this and not the fighters themselves.
    pub fn scores(&self) -> Vec<(String, Score)> {
        let mut out = vec![("YOU".to_string(), self.me.score)];
        for b in &self.bots {
            out.push((b.name.to_uppercase(), b.fighter.score));
        }
        out
    }

    /// What each bot is doing and where, for the headless tools: enough to
    /// tell a bot that is fighting from one stuck in a corner.
    /// A column of light over every pad still standing.
    ///
    /// Before this the only mark on a pickup was the blob turning over it,
    /// a quarter of a metre across, at knee height, on a deck fifty metres
    /// end to end -- and the blob was drawing an empty mesh, so there was
    /// no mark at all and a health pack was something you found by walking
    /// into it. The column is depth-tested, so a wall still hides one: it
    /// says where a thing is from across a room, not through the floor.
    ///
    /// It fades out with height rather than ending, because a column drawn
    /// to full height at full strength reads as a post you could walk into.
    fn beacons(&self, player: &Player, out: &mut lur_scene::overlay::Overlay) {
        for p in &self.pickups.pads {
            if !p.ready() {
                continue;
            }
            // Standing on it, the column is in your face and says nothing
            // you do not already know.
            let flat = Vec3::new(p.at.x - player.pos.x, 0.0, p.at.z - player.pos.z).length();
            if flat < BEACON_NEAR_M {
                continue;
            }
            let tall = BEACON_M * p.scale();
            let t = p.kind.tint();
            for i in 0..BEACON_BANDS {
                let up = |k: usize| p.at + Vec3::Y * (BEACON_FOOT_M + tall * k as f32 / BEACON_BANDS as f32);
                let fade = 1.0 - i as f32 / BEACON_BANDS as f32;
                out.line(up(i), up(i + 1), BEACON_W_M * fade.max(0.3), [t[0], t[1], t[2], BEACON_A * fade * fade]);
            }
        }
    }

    /// How many pads are standing, out of how many there are: the cheapest
    /// way to see from outside whether anybody is picking anything up.
    pub fn pads_standing(&self) -> (usize, usize) {
        (self.pickups.pads.iter().filter(|p| p.ready()).count(), self.pickups.pads.len())
    }

    /// Force every bot's aim to the same value, so a measurement of
    /// anything else is not really a measurement of aim (`tools::tourney`).
    /// Perception and judgement are left alone: it is the cone that
    /// dominates, and flattening the whole personality would leave nothing
    /// to tell entrants apart.
    /// Give one fighter a weapon table of its own -- 0 is the player, 1 up
    /// are the bots. The bench puts one gun against another, and a world
    /// hands the same arsenal to everybody, so this is the one way to ask
    /// what the skipjack does to the sniper rifle (`tools::duel`). The
    /// arsenal object survives every respawn, so one call holds for a
    /// whole match.
    pub fn arm(&mut self, who: usize, lib: &Library, weapons: &[String], full: bool) {
        let mut bad = Vec::new();
        let a = Arsenal::new(lib, weapons, full, |n| bad.push(n.to_string()));
        for n in &bad {
            eprintln!("arm: no weapon called {n}");
        }
        let f = if who == 0 {
            &mut self.me
        } else {
            match self.bots.get_mut(who - 1) {
                Some(b) => &mut b.fighter,
                None => return,
            }
        };
        f.arsenal = a;
        f.revive(full);
    }

    /// Take the player out of the match: nothing aims at them, nothing
    /// hurts them, and nothing they are hit by scores. For a measurement
    /// with no human in it (`tools::tourney`), where the player is a body
    /// standing at the spawn and would otherwise be both a free kill and a
    /// reason for a bot to stop walking the map.
    /// The pads, for the league's report and for the sound of one coming
    /// back.
    pub fn pads(&self) -> &[pickup::Pad] {
        &self.pickups.pads
    }

    pub fn bench_player(&mut self) {
        self.bench = true;
    }

    /// One line a bot for `--frame-trace`: its number for `--watch`, name,
    /// feet, facing in degrees, size (`Fighter::size`), kills and whether it
    /// is alive.
    pub fn trace_lines(&self) -> Vec<String> {
        self.bots
            .iter()
            .enumerate()
            .map(|(i, b)| {
                let p = b.pos();
                format!("BOT {} {} {:.2} {:.2} {:.2} yaw {:.0} size {:.2} kills {} {}", i + 1, b.name, p.x, p.y, p.z, b.body.yaw.to_degrees(), b.fighter.size, b.fighter.score.kills, if b.fighter.alive() { "alive" } else { "dead" })
            })
            .collect()
    }

    pub fn handicap(&mut self, aim: f32) {
        for b in &mut self.bots {
            b.person.aim = aim;
        }
    }

    /// What is wrong with this world's nav graph, as a body standing at the
    /// spawn sees it (`nav::Graph::audit`). For the headless report: a map
    /// whose graph has one-way pockets in it plays like a map whose bots are
    /// broken, and there is nothing else that would say which it is.
    pub fn nav_audit(&self) -> serde_json::Value {
        let from = self.nav.nearest(self.home.0).unwrap_or(0);
        let (hurts, marooned, trapped) = self.nav.audit(from, crate::brain::nav::Able::default());
        serde_json::json!({
            "from": from,
            "hurts": hurts,
            "marooned": marooned,
            "trapped": trapped,
            "refused": self.nav.refused,
        })
    }

    pub fn bot_report(&self) -> Vec<serde_json::Value> {
        self.bots
            .iter()
            .map(|b| {
                let r = b.brain.reported();
                serde_json::json!({
                    "name": b.name,
                    "doing": b.brain.doing(),
                    "health": b.fighter.health,
                    "at": [b.pos().x, b.pos().y, b.pos().z],
                    "alive": b.fighter.alive(),
                    "size": b.fighter.size,
                    "vel": [b.vel().x, b.vel().y, b.vel().z],
                    "on_ground": b.on_ground(),
                    "gun": b.fighter.arsenal.current().map(|g| g.def.display.clone()),
                    "decides": r.decides,
                    "looks": r.looks,
                    // How often it has had to shove itself out of something
                    // it was wedged in. The number to watch on a map nobody
                    // walked: on a hand-drawn arena it should stay near zero.
                    "jams": r.jams,
                    // Dodges taken. Four body steps each, so no sampled
                    // frame would ever catch one.
                    "dodges": r.dodges,
                    // Rounds on each button, and orbs it set off itself:
                    // whether a bot ever uses the right button is otherwise
                    // invisible from outside.
                    "left": r.left,
                    "right": r.right,
                    "banks": r.banks,
                    "armour": b.fighter.armour,
                    // The floor: what it wanted, what it set off for, and
                    // what it actually picked up.
                    "picked": b.fighter.picked,
                    "fetches": r.scout.fetches,
                    "gave_up": r.scout.gave_up,
                    "lures": r.scout.lures,
                    "want": r.scout.want,
                    "blocked": r.scout.blocked,
                    "reach": [r.scout.reach, r.scout.nodes],
                    "portal_routes": r.scout.portal_routes,
                    "lift_routes": r.scout.lift_routes,
                    "routes": [r.asked, r.failed, r.arrived],
                    "buried": b.buried,
                    "buried_at": [b.buried_at.x, b.buried_at.y, b.buried_at.z],
                    "carrying": b.fighter.arsenal.guns.iter().filter(|g| g.have).count(),
                    "foe": r.foe,
                    "range": r.range,
                    "known": r.known,
                    "seen": r.seen,
                    // Capture the flag: its job, and decisions spent on it.
                    "job": self.orders.get(b_index(&self.bots, b)).copied().flatten().map(|o| o.role.name()),
                    "errands": r.errands,
                })
            })
            .collect()
    }

    /// The floor at a spawn. Looked for from just above the world's own
    /// spawn floor unless the point names its own ceiling: a roofed arena
    /// searched from the top of the world puts bodies on the roof.
    /// Also says whether it found ground: a column that has not streamed
    /// in yet gives `miss` back, and whoever asked may want to ask again.
    fn floor_at(&self, store: &Store, x: f32, z: f32, ceiling: Option<f32>, miss: f32) -> (Vec3, bool) {
        // The graph's own base once it has settled, because that is the
        // floor the geometry actually left rather than the one the world
        // file guessed at.
        let base = self.nav.at(0).map_or(self.home.0.y, |n| n.at.y);
        let under = ceiling.unwrap_or(base + SPAWN_SLACK);
        match voxel_ground(store, x, z, under) {
            Some((gy, _)) => (Vec3::new(x, gy + 0.1, z), true),
            None => (Vec3::new(x, miss, z), false),
        }
    }

    /// The floor under a pad. A pad states its own height, and that height
    /// -- not the world's spawn, which on a map with storeys can be a storey out -- is what
    /// it keeps while its column is still loading.
    fn pad_floor(&self, store: &Store, base: f32, x: f32, z: f32, up: Option<f32>) -> (Vec3, bool) {
        let stated = up.map(|u| base + u);
        self.floor_at(store, x, z, stated, stated.unwrap_or(self.home.0.y))
    }

    /// Ask again for the floor under any pad that had none when the graph
    /// settled. The arena is big and the pads are all over it, so on the
    /// frame the graph settles half their columns are still streaming;
    /// without this they keep the stated height for the whole match, which
    /// is a gun sunk in the floor wherever the world file rounded.
    fn settle_pads(&mut self, rules: &mut dyn Rules, store: &Store, player: &Player) {
        if self.pickups.unplaced() == 0 && rules.unplaced() == 0 {
            return;
        }
        self.pad_due = self.pad_due.saturating_sub(1);
        if self.pad_due > 0 {
            return;
        }
        self.pad_due = NAV_RETRY_FRAMES;
        let base = self.datum(store, player);
        // Out and back so the closure may read the rest of `self`.
        let mut pads = std::mem::take(&mut self.pickups);
        pads.settle(|x, z, up| self.pad_floor(store, base, x, z, up));
        self.pickups = pads;
        rules.settle(self, store, base);
    }

    /// Where the next body comes back: of a few spawn points drawn at
    /// random, the one standing farthest from everybody in `away_from`. The
    /// world's own spawn when the rules list none.
    ///
    /// It used to march down the list in turn, which hands out the same
    /// opening corner every match and, on a list that begins somewhere
    /// awkward, hands out that corner again and again.
    fn next_spawn(&mut self, away_from: &[Vec3], team: Option<u8>) -> SpawnPoint {
        // A side's own spawns, and the shared ones; all of them on a map
        // that marks none for this side.
        let ours: Vec<SpawnPoint> = self.def.spawns.iter().filter(|s| team.is_none() || s.team.is_none() || s.team == team).copied().collect();
        let list = if ours.is_empty() { self.def.spawns.clone() } else { ours };
        if list.is_empty() {
            return SpawnPoint {
                at: [self.home.0.x, self.home.0.z],
                bearing: self.home.1,
                ceiling: None,
                team: None,
            };
        }
        let mut best: Option<(f32, SpawnPoint)> = None;
        for _ in 0..SPAWN_DRAWS {
            let i = ((self.spawn_rng.unit() * list.len() as f32) as usize).min(list.len() - 1);
            let s = list[i];
            let room = away_from.iter().map(|p| (p.x - s.at[0]).hypot(p.z - s.at[1])).fold(f32::INFINITY, f32::min);
            if best.map_or(true, |(r, _)| room > r) {
                best = Some((room, s));
            }
        }
        best.expect("SPAWN_DRAWS is not zero").1
    }

    /// Stand the player on a spawn point at the start of a match.
    ///
    /// `Game` starts them where the world says, or where `progress.json`
    /// remembers -- neither of which is a spawn point. A deathmatch opens on
    /// one, the way every other life in it begins.
    /// Leave the player where they are: they were put there on purpose
    /// (`--pos`, which is how the arena is measured and screenshotted), and
    /// a match that stood them on a spawn point instead would report on
    /// somewhere other than the place the caller asked about.
    pub fn pin(&mut self) {
        self.me_to_the_field = 0;
    }

    fn stand_me(&mut self, player: &mut Player, store: &Store) {
        if self.me_to_the_field == 0 || !self.me.alive() {
            return;
        }
        let was = *self.me_was.get_or_insert(player.pos);
        if (player.pos.x - was.x).hypot(player.pos.z - was.z) > 0.75 {
            self.me_to_the_field = 0; // up and playing: leave them where they are
            return;
        }
        self.me_to_the_field -= 1;
        let mine = self.me.team;
        let away: Vec<Vec3> = self.bots.iter().filter(|b| mine.is_none() || b.fighter.team != mine).map(|b| b.pos()).collect();
        let s = self.next_spawn(&away, mine);
        let (pos, found) = self.floor_at(store, s.at[0], s.at[1], s.ceiling, self.home.0.y);
        if !found {
            return; // that corner of the world is not in yet: try again
        }
        // The pitch is left alone. It is level at the start of a match
        // anyway, and this is a placement rather than a respawn.
        stand(player, pos, -s.bearing.to_radians());
        self.me_to_the_field = 0;
    }

    /// Everyone who can be shot, player first. Rebuilt every step, because
    /// it is what every shot this step is resolved against.
    fn hitboxes(&self, player: &Player) -> Vec<Hitbox> {
        let mut out = Vec::with_capacity(self.bots.len() + 1);
        // A grown fighter (`Fighter::size`) is that much bigger to hit, head
        // and all: the head is the top of the box, so it grows with it.
        out.push(Hitbox {
            foot: player.pos,
            height: player.body.height * self.me.size,
            half_w: player.body.half_w * self.me.size,
            alive: self.me.alive(),
            team: self.me.team,
        });
        for b in &self.bots {
            // Wide enough to cover where the bot was drawn as well as where
            // it now is.
            //
            // Bodies move on a fixed tick and are drawn between the last
            // tick and this one (`instances` interpolates), so the figure
            // you are shooting at is up to one tick behind the box the shot
            // is tested against. Standing still that is nothing. Strafing at
            // six metres a second it is ten centimetres against a body
            // thirty wide -- a third of it, gone, and worst on exactly the
            // bot that is already hardest to hit. The player keeps its true
            // box: a bot fires on the tick and has no lag to allow for, so
            // widening that one would only mean being shot by a bot that
            // missed.
            let lag = b.pos().distance(b.body.prev_pos).min(0.25);
            // A zombie crawler lies along the way it faces with its head out
            // ahead of the hips, where the body stands: the upright box is
            // moved forward and widened to take in the head and shoulders.
            let (foot, wide) = if b.figure.walk == crate::anim::figure::Walk::Crawler {
                let f = b.body.forward();
                (b.pos() + Vec3::new(f.x, 0.0, f.z).normalize_or_zero() * 0.25, 0.45)
            } else {
                (b.pos(), b.half_w())
            };
            let k = b.fighter.size;
            out.push(Hitbox {
                foot,
                height: b.height() * k,
                half_w: wide * k + lag,
                alive: b.fighter.alive(),
                team: b.fighter.team,
            });
        }
        out
    }

    /// Stop fighters standing inside each other.
    ///
    /// Bodies move through `Body::update`, which knows about the world and
    /// nothing else, and making it know about every other body would put a
    /// list of fighters inside the movement code the whole bot design rests
    /// on being free of. So they are allowed to overlap for an instant and
    /// then pushed apart here, which is a weaker guarantee than a solver and
    /// is the right one: two bodies shoving each other resolve over a few
    /// ticks instead of locking.
    ///
    /// The dead are left out. A corpse is scenery and walking through one is
    /// better than being walled in by it.
    fn unstack(&mut self, store: &Store, player: &mut Player) {
        let mut pos: Vec<Vec3> = Vec::with_capacity(self.bots.len() + 1);
        let mut size: Vec<(f32, f32, bool)> = Vec::with_capacity(self.bots.len() + 1);
        pos.push(player.pos);
        size.push((player.body.half_w, player.body.height, self.me.alive()));
        for b in &self.bots {
            pos.push(b.pos());
            size.push((b.half_w(), b.height(), b.fighter.alive()));
        }
        let mut shove = vec![Vec3::ZERO; pos.len()];
        for i in 0..pos.len() {
            for j in (i + 1)..pos.len() {
                if !size[i].2 || !size[j].2 {
                    continue;
                }
                let push = crate::physics::separate(pos[i], size[i].0, size[i].1, pos[j], size[j].0, size[j].1);
                shove[i] += push * 0.5;
                shove[j] -= push * 0.5;
            }
        }
        for (i, by) in shove.into_iter().enumerate() {
            if by == Vec3::ZERO {
                continue;
            }
            let (hw, h, _) = size[i];
            if i == 0 {
                crate::physics::nudge(store, &mut player.pos, by, hw, h);
            } else {
                crate::physics::nudge(store, &mut self.bots[i - 1].body.pos, by, hw, h);
            }
        }
    }

    /// Hand out whatever anybody is standing on.
    ///
    /// After the bodies have moved and before anything is fired, so a bot
    /// that runs over an ammo pad has the rounds this step rather than next.
    fn collect(&mut self, player: &mut Player, dt: f32) {
        if self.pickups.is_empty() {
            return;
        }
        self.pickups.step(dt);
        if self.me.alive() {
            if let Some(note) = self.pickups.walk_over(player.pos, &mut self.me) {
                self.note = Some(note);
            }
        }
        for b in &mut self.bots {
            if b.fighter.alive() {
                // A bot takes its pickups in silence.
                self.pickups.walk_over(b.body.pos, &mut b.fighter);
            }
        }
    }

    /// The same list as a brain sees it. A grown fighter is seen at its
    /// grown height, so a bot aims at the middle of the body it can see.
    fn foes(&self, player: &Player) -> Vec<Foe> {
        let mut out = Vec::with_capacity(self.bots.len() + 1);
        out.push(Foe {
            who: 0,
            foot: player.pos,
            vel: player.body.vel,
            height: player.body.height * self.me.size,
            alive: self.me.alive() && !self.bench,
            team: self.me.team,
        });
        for (i, b) in self.bots.iter().enumerate() {
            out.push(Foe {
                who: i + 1,
                foot: b.pos(),
                vel: b.vel(),
                height: b.height() * b.fighter.size,
                alive: b.fighter.alive(),
                team: b.fighter.team,
            });
        }
        out
    }

    /// Where fighter `who` is, if anybody on side `team` other than the
    /// player can see them right now: a bot's memory, fresh within a look.
    pub(crate) fn side_sees(&self, team: u8, who: usize) -> Option<Vec3> {
        let mut seen = Vec::new();
        for b in self.bots.iter().filter(|b| b.fighter.team == Some(team) && b.fighter.alive()) {
            seen.clear();
            b.brain.sightings(&mut seen);
            if let Some(s) = seen.iter().find(|s| s.who == who && self.now - s.when < SEEN_FRESH_S) {
                return Some(s.at);
            }
        }
        None
    }

    /// Fighter `who`'s side, in a team match.
    fn team_of(&self, who: usize) -> Option<u8> {
        if who == 0 {
            self.me.team
        } else {
            self.bots.get(who - 1).and_then(|b| b.fighter.team)
        }
    }

    /// Two different fighters on the same side.
    fn teammates(&self, a: usize, b: usize) -> bool {
        a != b && self.team_of(a).is_some() && self.team_of(a) == self.team_of(b)
    }

    /// Everybody's side in fighter order, for the round's team board.
    pub fn sides(&self) -> Vec<Option<u8>> {
        (0..=self.bots.len()).map(|w| self.team_of(w)).collect()
    }

    pub(crate) fn name_of(&self, who: usize) -> String {
        match who {
            0 => "YOU".to_string(),
            i => self.bots.get(i - 1).map_or_else(|| format!("#{i}"), |b| b.name.to_uppercase()),
        }
    }

    /// Bot `i` has just been killed: sparks fly off its chest lamps, and if a
    /// burst did it the body comes apart, lamps and all. Done here, at the
    /// moment of death, because the pose it died in is the one the pieces
    /// start from.
    fn break_lamps(&mut self, i: usize, fling: Vec3, blast: bool, life: f32) {
        let Some(b) = self.bots.get(i) else { return };
        let av = self.avatar.body(b.build);
        let lamps = av.lamps(&b.figure, b.body.pos, b.body.yaw, 1.0);
        for l in lamps {
            self.combat.sparks(l.at);
        }
        let pose = b.figure.at(1.0);
        let mut fk = Vec::new();
        crate::anim::forward(&av.rig, &pose, av.voxel, av.pivot, &mut fk);
        let yq = Quat::from_rotation_y(b.body.yaw);
        let seed = (i as u32 + 1).wrapping_mul(0x2545_f491) ^ b.fighter.score.deaths.wrapping_mul(0x9e37_79b9);
        if !blast {
            // Down whole: a body of its own, which falls the way the blow
            // sends it and lies there after the bot has come back.
            let parents: Vec<Option<usize>> = av.rig.bones.iter().map(|b| b.parent).collect();
            let parts: Vec<(Vec3, Quat)> = fk.iter().map(|&(p, q)| (b.body.pos + yq * p, yq * q)).collect();
            let lamps: Vec<(Vec3, Quat)> = lamps.iter().map(|l| (l.at, l.rot)).collect();
            self.corpses.push(corpse::Corpse::new(i, &parents, &parts, &lamps, fling, life, seed, STEP));
            if self.corpses.len() > corpse::MOST {
                self.corpses.remove(0);
            }
            return;
        }
        let mut parts: Vec<(gibs::Part, Vec3, Quat)> = fk.iter().enumerate().map(|(k, &(p, q))| (gibs::Part::Bone(k), b.body.pos + yq * p, yq * q)).collect();
        parts.extend(lamps.iter().map(|l| (gibs::Part::Lamp, l.at, l.rot)));
        let chest = b.body.pos + Vec3::Y * b.height() * 0.55;
        let chunks = gibs::burst(&parts, chest, fling, seed);
        self.gibs.push((0.0, life, chunks, b.build));
    }

    /// Shoot pieces off the dead. Every round and beam this step
    /// (`Combat::take_strikes`) that passes through a corpse puts its damage
    /// towards the next piece, and every `CHIP_HP` of it knocks one off: the
    /// outermost part left nearest where the fire is landing (a hand before
    /// its forearm, a forearm before the arm), which flies off along the
    /// shot and lies where it lands. Hold a minigun or an arc gun's beam on one
    /// and it comes apart a bit at a time until nothing is left.
    ///
    /// The dead are not hitboxes, so nothing here stops a round: it goes on
    /// through what it chipped.
    fn chip(&mut self) {
        let strikes = self.combat.take_strikes();
        if strikes.is_empty() {
            return;
        }
        // Every build has the same bones, so any of them says whose parent
        // is whose.
        let parents: Vec<Option<usize>> = self.avatar.body(0).rig.bones.iter().map(|b| b.parent).collect();
        let mut thrown: Vec<(f32, f32, gibs::Gib, usize)> = Vec::new();
        let mut sparks = Vec::new();
        for (n, c) in self.corpses.iter_mut().enumerate() {
            let build = self.bots.get(c.bot).map_or(0, |b| b.build);
            // Every part still on it, where it is now.
            let mut parts: Vec<(gibs::Part, u32, Vec3, Quat)> = c.parts(1.0).map(|(k, p, q)| (gibs::Part::Bone(k), k as u32, p, q)).collect();
            parts.extend(c.lamps(1.0).map(|(j, l, r)| (gibs::Part::Lamp, (corpse::LAMP_BIT + j) as u32, l, r)));
            if parts.is_empty() {
                continue;
            }
            let (mut aim, mut along) = (None, Vec3::Y);
            for &(a, z, damage) in &strikes {
                let seg = z - a;
                let near = parts
                    .iter()
                    .map(|p| {
                        let t = ((p.2 - a).dot(seg) / seg.length_squared().max(1e-6)).clamp(0.0, 1.0);
                        let c = a + seg * t;
                        (c.distance(p.2), c)
                    })
                    .min_by(|x, y| x.0.total_cmp(&y.0));
                if let Some((d, at)) = near {
                    if d < CHIP_REACH {
                        c.owed += damage;
                        aim = Some(at);
                        along = seg.normalize_or(Vec3::Y);
                    }
                }
            }
            let Some(aim) = aim else { continue };
            while c.owed >= CHIP_HP && !parts.is_empty() {
                c.owed -= CHIP_HP;
                // The outermost parts: a part with nothing still hanging
                // off it, and the lamps, which hang off nothing.
                let pick = parts
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| match p.0 {
                        gibs::Part::Bone(k) => !c.holds(&parents, k),
                        gibs::Part::Lamp => true,
                    })
                    .min_by(|x, y| x.1 .2.distance(aim).total_cmp(&y.1 .2.distance(aim)))
                    .map(|(i, _)| i);
                let Some(i) = pick else { break };
                let (part, bit, at, rot) = parts.swap_remove(i);
                c.missing |= 1 << bit;
                if part == gibs::Part::Lamp {
                    sparks.push(at);
                }
                let seed = (n as u32 + 1).wrapping_mul(0x2545_f491) ^ c.missing.count_ones().wrapping_mul(0x9e37_79b9) ^ (c.bot as u32);
                // Thrown along the shot and out of the body, as a blast
                // throws a chunk out of a chest.
                let from = at - along * 0.3;
                thrown.extend(gibs::burst(&[(part, at, rot)], from, along * CHIP_FLING, seed).into_iter().map(|g| (c.age, c.left, g, build)));
            }
        }
        for at in sparks {
            self.combat.sparks(at);
        }
        for (age, left, g, build) in thrown {
            self.gibs.push((age, left, vec![g], build));
        }
    }

    /// Nothing is asked of any bot this step.
    pub(crate) fn no_orders(&mut self) {
        self.orders.resize(self.bots.len(), None);
        self.orders.iter_mut().for_each(|o| *o = None);
    }

    fn say(&mut self, line: String) {
        self.feed.push((line, FEED_S));
        while self.feed.len() > 4 {
            self.feed.remove(0);
        }
    }

    /// Fighter `who` is down, killed by `by`. `fling` is what the killing
    /// blow leaves in the body (`physics::tumble`); `blast` says a burst did
    /// it, and a bot a burst kills comes apart (gibs.rs).
    fn down(&mut self, rules: &mut dyn Rules, who: usize, by: usize, player: &Player, fling: Vec3, blast: bool) {
        let at = if who == 0 { player.pos } else { self.bots.get(who - 1).map_or(Vec3::ZERO, |b| b.pos()) };
        if who > 0 {
            self.break_lamps(who - 1, fling, blast, rules.corpse_s(&self.def));
        }
        let respawn = self.def.respawn_s;
        let credited = by != who && !self.teammates(who, by);
        if who == 0 && !self.bench {
            self.death = Some(show::DeathView::new(player, (credited && by > 0).then_some(by)));
        }
        let ground = self.feats.by_ground;
        self.tell_down(rules, who, by, at, credited, blast);
        if credited && !self.bench && rules.records() && self.keep_records {
            self.book_kill(who, by);
        }
        // Shown again through the killer's eyes (killcam.rs), after the
        // feats so the caption has this kill's numbers.
        if who == 0 && credited && !self.bench {
            self.start_killcam(&*rules, by, ground, player);
        }
        // The longest run and the head-shot kills, for the awards.
        if credited {
            let (run, head) = (self.feats.run_of(by), self.feats.head);
            let sc = if by == 0 { Some(&mut self.me.score) } else { self.bots.get_mut(by - 1).map(|b| &mut b.fighter.score) };
            if let Some(sc) = sc {
                sc.best_run = sc.best_run.max(run);
                sc.heads += u32::from(head);
            }
        }
        if credited && by == 0 {
            rules.killed_by_me(self, who);
        }
        rules.fell(self, who);
        rules.killed(self, who, by, credited && !(self.bench && (who == 0 || by == 0)));
        if who == 0 {
            self.me.die(at, respawn, fling);
            // No note: the HUD already puts YOU DIED across the middle of
            // the screen, and a second copy in the corner message is one
            // too many ways of saying it.
        } else if let Some(b) = self.bots.get_mut(who - 1) {
            b.fighter.die(at, respawn, fling);
        }
        self.combat.clear_sludge_of(who);
        // A fighter who walked into their own rocket does not get the frag,
        // and nor does one who killed a teammate.
        if self.teammates(who, by) {
            let line = format!("{} KILLED A TEAMMATE, {}", self.name_of(by), self.name_of(who));
            self.say(line);
        } else if by != who {
            if by == 0 {
                self.me.score.kills += 1;
            } else if let Some(k) = self.bots.get_mut(by - 1) {
                k.fighter.score.kills += 1;
            }
            // Only a death the rules count as the match's own is news.
            if rules.contender(who) {
                let line = format!("{} KILLED {}", self.name_of(by), self.name_of(who));
                self.say(line);
            }
            if by == 0 {
                self.mark_kill = KILL_MARK_S;
            }
        } else {
            if who == 0 {
                self.me.score.own_deaths += 1;
            } else if let Some(b) = self.bots.get_mut(who - 1) {
                b.fighter.score.own_deaths += 1;
            }
            if lur_base::knob::LEAGUE_SELF.is_set() {
                eprintln!("own death {who} blast{} at {:.1},{:.1},{:.1}", blast as u8, at.x, at.y, at.z);
            }
            let line = format!("{} MANAGED IT ALONE", self.name_of(who));
            self.say(line);
        }
        // The match may have just been won (round.rs).
        let board = self.scores();
        let sides = self.sides();
        self.round.after_kill_in(who, by, &board, &sides);
    }

    /// Put the match back to nothing and stand everyone at a spawn again.
    fn restart(&mut self, rules: &mut dyn Rules, r: round::Reset, player: &mut Player, store: &Store) {
        if r.scores {
            self.me.score = Score::default();
            for b in &mut self.bots {
                b.fighter.score = Score::default();
            }
        }
        self.feed.clear();
        self.combat.clear();
        rules.reset();
        self.death = None;
        self.feats = feats::Feats::fresh();
        self.killcam = None;
        self.tape.clear();
        self.sheet = false;
        self.dressed = false;
        self.restart_book();
        self.rings.clear();
        self.reserved.clear();
        for who in 0..=self.bots.len() {
            self.come_back(who, player, store);
        }
        self.all_arrive(&*rules);
        self.clean_world = true;
        self.note = Some("A NEW MATCH".into());
    }

    /// Put a body back at the next spawn point.
    fn come_back(&mut self, who: usize, player: &mut Player, store: &Store) {
        self.put_at_spawn(who, player, store, true);
    }

    /// Put a fighter on a fresh spawn. `heal` says whether this is a
    /// respawn or only a move.
    ///
    /// The two are not the same thing and used to be. A bot is placed once
    /// more when the nav graph finally settles, because until the world has
    /// streamed in there is no floor to stand it on -- and that placement
    /// was handing every bot a full heal at whatever point the fight had
    /// reached. On a small arena the graph settles before anyone has been
    /// shot and nothing shows; on a big one it lands ten or twenty seconds
    /// in, and a bot you have worked down to a quarter is suddenly whole
    /// again with its death count untouched.
    fn put_at_spawn(&mut self, who: usize, player: &mut Player, store: &Store, heal: bool) {
        // A respawn whose ring is already on the floor comes back there.
        let held = if heal { self.reserved.get_mut(who).and_then(|r| r.take()) } else { None };
        let s = match held {
            Some(s) => s,
            None => self.spawn_for(who, player),
        };
        let pos = self.floor_at(store, s.at[0], s.at[1], s.ceiling, self.home.0.y).0;
        let yaw = -s.bearing.to_radians();
        if who == 0 {
            stand(player, pos, yaw);
            player.pitch = 0.0;
            self.me_to_the_field = 0;
            if heal {
                self.me.revive(self.def.give_all);
            }
            self.climb = 0.0;
        } else if let Some(b) = self.bots.get_mut(who - 1) {
            b.body.pos = pos;
            b.body.prev_pos = pos;
            b.body.body.vel = Vec3::ZERO;
            b.body.yaw = yaw;
            b.body.pitch = 0.0;
            b.pilot = Pilot { yaw, ..Default::default() };
            if heal {
                b.fighter.revive(self.def.give_all);
                b.figure.revive();
            }
        }
        // Seen arriving, where a ring was waiting for them or not.
        if heal && self.rings.iter().any(|r| r.who == who && r.arrived.is_none()) {
            self.arrived(who, pos);
        }
    }

    /// The spawn point fighter `who` would be given now.
    fn spawn_for(&mut self, who: usize, player: &Player) -> SpawnPoint {
        // Away from whoever is still up, so a body does not come back in
        // the lap of the one that just shot it.
        // In a team match, away from the other side: coming back beside a
        // teammate is no danger.
        let team = self.team_of(who);
        let enemy = |t: Option<u8>| team.is_none() || t != team;
        let mut away = Vec::with_capacity(self.bots.len() + 1);
        if who != 0 && self.me.alive() && enemy(self.me.team) {
            away.push(player.pos);
        }
        away.extend(
            self.bots
                .iter()
                .enumerate()
                .filter(|(i, b)| i + 1 != who && b.fighter.alive() && enemy(b.fighter.team))
                .map(|(_, b)| b.pos()),
        );
        self.next_spawn(&away, team)
    }

    /// Every fighter but the player flashes in where they stand: the first
    /// spawns of a match, which have no wait to show a ring in. Not zombies.
    fn all_arrive(&mut self, rules: &dyn Rules) {
        self.rings.clear();
        self.reserved.clear();
        let zombie = rules.as_any().downcast_ref::<zombies::Run>();
        for who in 1..=self.bots.len() {
            if zombie.is_some_and(|z| z.is_zombie(who)) || !self.bots[who - 1].fighter.alive() {
                continue;
            }
            let at = self.bots[who - 1].body.pos;
            self.arrived(who, at);
        }
    }

    /// Somebody fired at `at`. Bots within `SHOT_REACH_M` may walk toward
    /// it (`brain::duel`), which is the cheapest thing that makes two bots
    /// on a map find each other, and is what a player does.
    ///
    /// Only one entry per shooter at a time: a minigun would otherwise put
    /// six hundred noises a minute in here and every one of them says the
    /// same thing.
    /// Shots heard lately (`heard`), for the live grid (game/live.rs).
    pub fn noises(&self) -> &[brain::Noise] {
        &self.noises
    }

    fn heard(&mut self, at: Vec3, by: usize) {
        let when = self.now;
        if let Some(n) = self.noises.iter_mut().find(|n| n.by == by) {
            *n = brain::Noise { at, when, reach: SHOT_REACH_M, by };
        } else {
            self.noises.push(brain::Noise { at, when, reach: SHOT_REACH_M, by });
        }
    }

    /// Let every brain think, once per step. Thinking reads only shared
    /// state, so this cannot move anything.
    fn think(&mut self, store: &Store, foes: &[Foe], dt: f32) {
        let now = self.now;
        let nav = &self.nav;
        let pads = &self.pickups;
        let lures = &mut self.lures;
        self.noises.retain(|n| now - n.when < EARSHOT_S);
        let noises = &self.noises;
        let threats: Vec<brain::Threat> = self
            .combat
            .shells
            .iter()
            .filter(|s| !s.stuck)
            .map(|s| brain::Threat {
                at: s.pos,
                vel: s.vel,
                // What it falls at here, which the world scales (`Shell::step`).
                gravity: s.gravity * store.gravity.g,
                reach: s.splash.as_ref().map_or(0.6, |x| x.radius),
                by: s.by,
            })
            .collect();
        let mines: Vec<brain::Threat> = self
            .combat
            .mines()
            .map(|(at, reach)| brain::Threat {
                at,
                vel: Vec3::ZERO,
                gravity: 0.0,
                reach,
                by: 0,
            })
            .collect();
        let bolts: Vec<brain::Threat> = self
            .combat
            .shells
            .iter()
            .filter(|s| s.stuck && s.lodge > 0.0 && !s.back)
            .map(|s| brain::Threat { at: s.pos, vel: s.vel, gravity: 0.0, reach: 0.0, by: s.by })
            .collect();
        let orders = &self.orders;
        for (i, b) in self.bots.iter_mut().enumerate() {
            if !b.fighter.alive() {
                continue;
            }
            // What is on the floor, scored for this bot: the pads answer the
            // question, so the brain never learns what any of them is.
            pads.lures(&b.fighter, lures);
            let cx = brain::Ctx {
                store,
                nav,
                now,
                fighters: foes,
                lures,
                noises,
                threats: &threats,
                mines: &mines,
                bolts: &bolts,
            };
            let me = Me {
                who: i + 1,
                foot: b.body.pos,
                eye: b.body.eye(1.0),
                vel: b.body.body.vel,
                on_ground: b.body.body.on_ground,
                half_w: b.body.body.half_w,
                height: b.body.body.height,
                health: b.fighter.health,
                full: b.fighter.full_health,
                struck: b.fighter.struck.take(),
                guns: &b.fighter.arsenal,
                person: &b.person,
                team: b.fighter.team,
                order: orders.get(i).copied().flatten(),
            };
            b.brain.think(&me, &cx, &mut b.pilot, dt);
            if let Some(slot) = b.pilot.want_slot.take() {
                b.fighter.arsenal.pick(slot);
            }
            if std::mem::take(&mut b.pilot.reload) {
                b.fighter.arsenal.reload();
            }
        }
    }

    /// Move the bots' bodies, on the same fixed step the player's body runs
    /// on and through the same function. This is the claim the whole bot
    /// design rests on: a bot can do what the player can do and no more,
    /// because there is only one piece of movement code.
    /// The game's pace by terrain class (`ShooterDef::terrain_pace`), for the
    /// player and every bot; nothing at all in a game that sets none.
    /// Haste (`Fighter::pace_mult`) goes on top of it, in every game.
    fn pace_over_ground(&mut self, rules: &dyn Rules, player: &mut Player, store: &Store, land: Option<&crate::world::fields::World>) {
        let survey = land.and_then(|w| w.survey.as_ref()).filter(|_| !self.def.terrain_pace.is_empty());
        let pace = |p: Vec3| survey.map_or(1.0, |s| *self.def.terrain_pace.get(crate::world::survey::terrain::at(s, store, p).name()).unwrap_or(&1.0));
        // What the rules make of it: a flag on your back slows you.
        let laden = |who: usize| rules.pace(&self.def, who);
        player.ground_pace = pace(player.pos) * self.me.pace_mult() * laden(0);
        if let Some(s) = survey {
            self.me_ground = crate::world::survey::terrain::at(s, store, player.pos).name();
        }
        let paces: Vec<f32> = self.bots.iter().enumerate().map(|(i, b)| if b.fighter.alive() { pace(b.body.pos) * b.fighter.pace_mult() * laden(i + 1) } else { 1.0 }).collect();
        for (b, p) in self.bots.iter_mut().zip(paces) {
            b.body.ground_pace = p;
        }
    }

    fn step_bodies(&mut self, store: &Store, sea: f32, land: Option<&crate::world::fields::World>, slopes: bool) {
        for b in &mut self.bots {
            if !b.fighter.alive() {
                let fall = (b.name.len() as u32).wrapping_mul(2654435761) ^ b.fighter.score.deaths.wrapping_mul(0x9e3779b9) | 1;
                if !b.figure.dead() {
                    // The step it goes down on. Nothing is holding it up
                    // any more, and what killed it is still in it: a
                    // shot tips it over where it stood, a rocket throws
                    // it off the gantry (`physics::tumble`).
                    b.body.pos = b.fighter.fell;
                    b.body.prev_pos = b.fighter.fell;
                    b.figure.die(&self.avatar.body(b.build).rig, self.avatar.body(b.build).voxel, fall);
                    let thrown = b.fighter.fling.length();
                    if thrown > FLUNG {
                        b.body.body.vel = b.fighter.fling;
                        b.body.body.on_ground = false;
                        b.figure.hurl(&self.avatar.body(b.build).rig, thrown, fall);
                    } else {
                        // Shot off its feet by nothing much: it drops
                        // where it stood.
                        b.body.body.vel = Vec3::ZERO;
                    }
                }
                b.body.prev_pos = b.body.pos;
                crate::physics::tumble(store, &mut b.body.pos, &mut b.body.body, STEP);
                // What the limbs are told: where the body is going, and
                // whether it is still in the air.
                let d = figure::Drive {
                    dt: STEP,
                    vel: b.body.body.vel,
                    yaw: b.body.yaw,
                    on_ground: b.body.body.on_ground,
                    ..Default::default()
                };
                b.figure.step(&self.avatar.body(b.build).rig, self.avatar.body(b.build).voxel, &d);
                continue;
            }
            b.body.yaw = b.pilot.yaw;
            b.body.pitch = b.pilot.pitch;
            // Water is not being buried in rock: a bot swims in a
            // pool rather than standing on it (physics::hits_wet).
            let inside = crate::physics::hits_wet(store, b.body.pos, b.body.body.half_w, b.body.body.height);
            if inside && !b.was_buried {
                b.buried += 1;
                b.buried_at = b.body.pos;
            }
            b.was_buried = inside;
            let water = crate::physics::water_at(land, sea, store, b.body.pos);
            // A dodge the brain asked for is tapped out here, on the
            // body's own step: the keys that reach `walk` are the keys
            // a player's hand would be holding, and the body reads a
            // bot's double-tap by the rule it reads the player's.
            let keys = b.tap.step(b.pilot.dodge.take(), b.pilot.mv);
            b.body.walk(&keys, store, water, slopes, STEP);
            // Drawing only, and after the step, so the pose is of the
            // body as it now is. `Figure` never writes back.
            let d = figure::Drive {
                dt: STEP,
                vel: b.body.body.vel,
                yaw: b.body.yaw,
                pitch: b.body.pitch,
                on_ground: b.body.body.on_ground,
                crouch: b.body.crouch,
                sprint: b.pilot.mv.sprint,
                holding: b.fighter.arsenal.current().is_some(),
                grasp: b.fighter.arsenal.current().map_or_else(Default::default, |g| viewmodel::grasp(viewmodel::shape(&g.def.view))),
            };
            b.figure.step(&self.avatar.body(b.build).rig, self.avatar.body(b.build).voxel, &d);
        }
    }

    /// Every bot pulls its trigger.
    fn bots_fire(&mut self, store: &Store, ents: &mut crate::entities::Entities, models: &[Model], boxes: &[Hitbox], dt: f32) {
        for i in 0..self.bots.len() {
            if !self.bots[i].fighter.alive() {
                continue;
            }
            let trigger = self.bots[i].pilot.trigger;
            self.bots[i].fighter.arsenal.share();
            let quick = self.bots[i].fighter.fire_mult();
            let shot = self.bots[i].fighter.arsenal.current_mut().map_or(Default::default(), |g| g.pull(trigger, dt * quick));
            let (vel, ground) = (self.bots[i].body.body.vel, self.bots[i].body.body.on_ground);
            let mode = self.bots[i].fighter.arsenal.current().and_then(|g| {
                g.fired_mode(&shot, trigger).cloned().map(|mut f| {
                    f.spread_deg += g.bloom() + f.move_spread.map_or(0.0, |m| m.degrees(vel, ground));
                    f
                })
            });
            // The spade, which is not a shot: a bot holding the Digger cuts
            // the wall in front of it, which is how one at the bottom of a
            // borer hole gets out of it.
            if shot.dig {
                let spade = self.bots[i].fighter.arsenal.current().and_then(|g| g.def.dig);
                if let Some(d) = spade {
                    let (eye, aim) = (self.bots[i].body.eye(1.0), self.bots[i].body.forward());
                    self.combat.bite(store, eye, aim, d.radius, d.range);
                }
            }
            let (Some(f), true) = (mode, shot.shots > 0 || shot.beam) else { continue };
            let eye = self.bots[i].body.eye(1.0);
            let shape = self.bots[i].fighter.arsenal.current().map_or(0, |g| viewmodel::shape(&g.def.view));
            let muzzle = self.bots[i].muzzle(&self.avatar, shape);
            self.bots[i].figure.fired(f.kick * shot.shots as f32);
            let aim = self.bots[i].body.forward();
            {
                let mut scene = Scene { store, ents, models, fighters: boxes };
                if shot.beam {
                    self.combat.hold_beam(&mut scene, eye, muzzle, aim, &f, i + 1, dt);
                }
                let gun = self.bots[i].fighter.arsenal.current().map(|g| g.def.clone());
                for _ in 0..shot.shots {
                    self.combat.fire(&mut scene, eye, muzzle, aim, &f, i + 1, shot.strength);
                    if let Some(g) = &gun {
                        self.combat.spent(i + 1, &g.name, f.kind, muzzle, aim);
                    }
                }
            }
            self.bots[i].fighter.score.shots += shot.shots;
            self.heard(eye, i + 1);
        }
    }

    /// Hand out the damage and the pushes this step produced.
    /// What the ground does to whoever is standing on it: molten slag, lava,
    /// anything with `hurt` in its material file. It is a property of the
    /// stuff, so the arena's own pit bites exactly as an imported map's lava
    /// does, and no world carries a list of hazards.
    ///
    /// A death here belongs to whoever last hurt or shoved the fighter, if
    /// that was within `brain::BLAME_S`: rocketed into the slag is a kill.
    /// Otherwise it is credited to nobody, through `down(who, who, ..)`, the
    /// path for a fighter who managed it alone.
    fn scald(&mut self, rules: &mut dyn Rules, store: &Store, player: &mut Player, dt: f32) {
        self.me.forget_blame(dt);
        for b in &mut self.bots {
            b.fighter.forget_blame(dt);
        }
        let mut fallen: Vec<usize> = Vec::new();
        // Off the edge of a map in space: past `void_m` there is nothing to
        // land on, so the fall is a death, and like the slag it is the
        // last shover's kill.
        let void = self.def.void_m.unwrap_or(f32::NEG_INFINITY);
        if self.me.alive() && !self.bench && player.pos.y < void && self.me.take(f32::MAX) {
            fallen.push(0);
        }
        if self.me.alive() && !self.bench {
            let dps = hurt_at(store, player.pos, player.body.half_w);
            if dps > 0.0 {
                self.me.score.scalded += dps * dt;
                self.feats.hurt(dps * dt / self.me.full_health.max(1.0), None);
                if self.me.take(dps * dt) {
                    self.me.score.scald_deaths += 1;
                    fallen.push(0);
                }
            }
        }
        for (i, b) in self.bots.iter_mut().enumerate() {
            if !b.fighter.alive() {
                continue;
            }
            if b.body.pos.y < void && b.fighter.take(f32::MAX) {
                fallen.push(i + 1);
                continue;
            }
            let dps = hurt_at(store, b.body.pos, b.body.body.half_w);
            if dps > 0.0 {
                b.fighter.score.scalded += dps * dt;
                if b.fighter.take(dps * dt) {
                    b.fighter.score.scald_deaths += 1;
                    fallen.push(i + 1);
                }
            }
        }
        for who in fallen {
            let f = if who == 0 { Some(&self.me) } else { self.bots.get(who - 1).map(|b| &b.fighter) };
            let by = f.map_or(who, |f| f.ground_killer(who));
            self.feats.by_ground = true;
            self.down(rules, who, by, player, Vec3::ZERO, false);
            self.feats.by_ground = false;
        }
    }

    /// What each bot is doing, by name, for the tools: its job when it is on
    /// one.
    pub fn doings(&self) -> Vec<(Option<u8>, &'static str)> {
        self.bots.iter().filter(|b| b.fighter.alive()).map(|b| (b.fighter.team, b.brain.doing())).collect()
    }

    /// Fighter `who`'s score, for the rules to add to.
    fn score_of(&mut self, who: usize) -> Option<&mut Score> {
        if who == 0 {
            Some(&mut self.me.score)
        } else {
            self.bots.get_mut(who - 1).map(|b| &mut b.fighter.score)
        }
    }

    fn settle(&mut self, rules: &mut dyn Rules, player: &mut Player) {
        // A harpoon bolt caught on its way home goes back in the pouch.
        for by in self.combat.take_caught() {
            let f = if by == 0 { Some(&mut self.me) } else { self.bots.get_mut(by - 1).map(|b| &mut b.fighter) };
            if let Some(g) = f.and_then(|f| f.arsenal.guns.iter_mut().find(|g| g.have && g.def.alt.as_ref().is_some_and(|a| a.recall.is_some()))) {
                g.give(1);
            }
        }
        let hits = self.combat.take_hits();
        for mut h in hits {
            // The damage amp: every blow its owner lands, their own
            // rocket's included.
            h.damage *= if h.by == 0 { self.me.damage_mult() } else { self.bots.get(h.by - 1).map_or(1.0, |b| b.fighter.damage_mult()) };
            // A teammate's round lands at `friendly_fire` of its damage and
            // all of its push: the push is what makes a rocket a lift. A
            // blow from something that could have hurt its own firer (a
            // rocket, goo, a bouncing shard) lands in full: aiming a blast
            // near your own side is a risk you take, as it is near yourself.
            let friend = self.teammates(h.who, h.by);
            if friend && !h.risky {
                h.damage *= self.def.friendly_fire.clamp(0.0, 1.0);
            }
            // What the rules make of the blow, and of whoever struck it.
            rules.judge(self, &mut h, friend);
            rules.landed(self, &h, friend);
            if h.push.length_squared() > 0.0 {
                if h.who == 0 {
                    player.body.vel += h.push;
                    player.body.on_ground = false;
                } else if let Some(b) = self.bots.get_mut(h.who - 1) {
                    b.body.body.vel += h.push;
                    b.body.body.on_ground = false;
                }
            }
            if h.by == 0 && h.who != 0 && h.damage > 0.0 {
                // A bigger hit is a bigger marker, and one landing on top of
                // another keeps the bigger of the two.
                let size = (h.damage / 40.0).clamp(0.25, 1.0);
                let fresh = self.mark <= 0.0;
                self.mark_size = if fresh { size } else { self.mark_size.max(size) };
                self.mark_head = h.head || (!fresh && self.mark_head);
                self.mark = MARK_S + 0.15 * size;
                if let Some(b) = self.bots.get(h.who - 1).filter(|b| b.fighter.alive()) {
                    let (at, armour) = (b.pos() + Vec3::Y * b.height(), b.fighter.armour > 0.0);
                    self.feats.tell(crate::juice::FightMoment::Hit { who: h.who, at, damage: h.damage, head: h.head, armour });
                }
            }
            // What landed on somebody else, credited to whoever fired it.
            // This is the one number that says whether the aim model is
            // doing what it is meant to: a stationary player cannot show it,
            // because a target that is not crossing the view is the case the
            // crossing term is defined not to touch (aim.rs).
            if self.bench && (h.who == 0 || h.by == 0) {
                continue;
            }
            if h.by != h.who && h.damage > 0.0 {
                let credit = if h.by == 0 {
                    Some(&mut self.me.score)
                } else {
                    self.bots.get_mut(h.by - 1).map(|b| &mut b.fighter.score)
                };
                if let Some(sc) = credit {
                    sc.hits += 1;
                    sc.dealt += h.damage;
                }
                if let Some(sc) = self.score_of(h.who) {
                    sc.taken += h.damage;
                }
            }
            // Anybody else's blow, even one that only pushes: the ground may
            // finish what it started (`scald`).
            if h.by != h.who && (h.damage > 0.0 || h.push.length_squared() > 0.0) {
                let f = if h.who == 0 { Some(&mut self.me) } else { self.bots.get_mut(h.who - 1).map(|b| &mut b.fighter) };
                if let Some(f) = f {
                    f.blame = Some((h.by, crate::brain::BLAME_S));
                }
            }
            self.feats.head = h.head;
            let killed = if h.who == 0 {
                if self.me.alive() {
                    let from = if h.by == 0 { None } else { self.bots.get(h.by - 1).map(|b| b.pos()) };
                    self.feats.hurt(h.damage / self.me.full_health.max(1.0), from);
                }
                self.me.take(h.damage)
            } else {
                self.bots.get_mut(h.who - 1).is_some_and(|b| {
                    // Who it was, for the brain. Not its own blast, or a
                    // rocket jump would read as somebody shooting at it.
                    if h.by != h.who && !friend {
                        b.fighter.struck = Some(h.by);
                    }
                    b.fighter.take(h.damage)
                })
            };
            if killed {
                self.down(rules, h.who, h.by, player, h.fling, h.blast);
            }
        }
        self.feats.head = false;
        rules.after_hits(self);
    }
}

/// A dead bot's lamp `t` seconds after it went down: a white flare, then a
/// flickering fade to the dark of `lamp_tint(_, false)` over most of a
/// second. The flare is what says "that one is dead" from across the hall.
fn lamp_dying(t: f32) -> [f32; 3] {
    let dark = avatar::lamp_tint(0.0, false);
    if t < 0.08 {
        return [3.0, 2.8, 2.5];
    }
    let k = ((t - 0.08) / 0.8).clamp(0.0, 1.0);
    let flicker = if k < 1.0 { 0.75 + 0.25 * (t * 47.0).sin() } else { 1.0 };
    let hot = [2.2, 1.0, 0.3];
    [0, 1, 2].map(|c| dark[c] + (hot[c] - dark[c]) * (1.0 - k) * (1.0 - k) * flicker)
}

/// Which bot in the list `b` is, for a report that walks the list.
fn b_index(bots: &[Bot], b: &Bot) -> usize {
    bots.iter().position(|x| std::ptr::eq(x, b)).unwrap_or(usize::MAX)
}

/// The weapons a world hands out, complaining about names it does not know.
fn arsenal(lib: &Library, rules: &ShooterDef) -> Arsenal {
    let mut bad = Vec::new();
    let a = Arsenal::tuned(lib, &rules.weapons, rules.give_all, &rules.weapon_tune, |n| bad.push(n.to_string()));
    for n in &bad {
        eprintln!("world.json shooter: no weapon called {n}");
    }
    a
}

impl crate::world_parts::Bodies for Shooter {
    fn bodies(&mut self, each: &mut dyn FnMut(&mut crate::player::Player)) {
        let Shooter { arena, rules } = self;
        for (i, b) in arena.bots.iter_mut().enumerate() {
            // A bot the rules keep out of play is no body at all: it opens
            // no door.
            if !rules.embodied(i, b.fighter.alive()) {
                continue;
            }
            each(&mut b.body);
        }
    }
}

impl Arena {
    /// The keys, once a frame: the trigger is held and kept for the steps,
    /// and a press (a weapon, a reload, another match) is taken here so it
    /// lands once however many steps the frame holds.
    fn frame(&mut self, rules: &mut dyn Rules, cx: &mut ActivityCtx, actions: &mut Actions) {
        // The mouse buttons are the trigger here, so nothing digs the arena
        // out from under itself.
        self.held = (actions.take(Input::Fire), actions.take(Input::AltFire));
        actions.tilt_left = false;
        self.again |= std::mem::take(&mut actions.accept);
        // Tab: the stats sheet during a match, the final board's second
        // page after it.
        if actions.take(Input::Sheet) && !self.bench {
            if self.round.frozen() {
                self.round.page = !self.round.page;
            } else {
                self.sheet = !self.sheet;
            }
        }
        // Any key the rules have a use of their own for.
        rules.keys(self, cx.player, actions);
        if !self.me.alive() {
            actions.select = None;
            actions.brush_delta = 0;
            actions.reload = false;
            return;
        }
        if let Some(i) = actions.pick() {
            // Nine digits and then 0, which is the tenth slot the way
            // every arena shooter has had it.
            let slot = i as u32 + 1;
            if self.me.arsenal.pick(slot) {
                if let Some(g) = self.me.arsenal.current() {
                    self.note = Some(g.def.display.to_uppercase());
                }
            }
        }
        // Topping up a magazine that is merely low. A gun that runs dry
        // reloads itself (combat/weapon.rs); this is the key for doing it
        // before you have to.
        if actions.take(Input::Reload) && self.me.arsenal.reload() {
            self.note = Some("RELOADING".into());
        }
        // Down a sight the wheel is the sight's power rather than the gun:
        // up for closer, down for wider, never wider than the gun's own zoom.
        let sight = self.held.1 && self.me.arsenal.current().is_some_and(|g| g.def.zoom > 0.0);
        let wheel = actions.wheel();
        if sight && wheel != 0 {
            self.sight_steps = if wheel > 0 { (self.sight_steps + 1).min(SIGHT_STEPS) } else { self.sight_steps.saturating_sub(1) };
        } else if wheel != 0 {
            self.me.arsenal.cycle(-wheel);
            if let Some(g) = self.me.arsenal.current() {
                self.note = Some(g.def.display.to_uppercase());
            }
        }
    }

    /// One step of the match.
    fn step(&mut self, rules: &mut dyn Rules, cx: ActivityCtx, input: &MoveInput) {
        let dt = STEP;
        // Taken apart, because moving a second body needs the world while
        // the player is already borrowed.
        let ActivityCtx {
            player,
            store,
            ents,
            models,
            sea,
            land,
            slopes,
            screenshot_request: _,
            edits,
            guests,
            saves,
            ..
        } = cx;
        self.open_book(rules, saves);
        if std::mem::take(&mut self.restart_asked) {
            self.round.reset();
            self.restart(rules, round::Reset { scores: true }, player, store);
            return;
        }
        self.seat_guests(rules, guests.len());
        self.pose_me(player);
        self.follow_guests(guests);
        self.now += dt;
        let (fire, alt) = self.held;
        let kills_before = self.combat.kills;
        self.me_at = (player.pos, player.yaw);
        self.feats.step(dt, rules.party(), self.bots.iter().map(|b| b.body.body.on_ground || b.body.swimming));

        // --- the bots: think, move, shoot ---------------------------------
        self.settle_nav(rules, store, player);
        self.settle_pads(rules, store, player);
        self.pickups.platforms(store, edits);
        self.stand_me(player, store);
        if std::mem::take(&mut self.bots_to_the_field) && rules.fields_bots() {
            // Standing them on ground that has finally arrived. Not a
            // respawn: nobody gets their health back for this.
            for i in 1..=self.bots.len() {
                self.put_at_spawn(i, player, store, false);
            }
            self.all_arrive(&*rules);
        }
        // The opening shot holds everything else back until it has run.
        if self.intro_step(player, store, dt) {
            return;
        }
        if let Some(d) = &mut self.death {
            d.t += dt;
        }
        self.step_rings(dt);
        self.killcam_step(fire, input.jump, dt);
        rules.plan(self, player, store, land, dt);
        let foes = self.foes(player);
        self.think(store, &foes, dt);
        self.pace_over_ground(rules, player, store, land);
        self.step_bodies(store, sea, land, slopes);
        self.unstack(store, player);
        self.follow_guests(guests);
        rules.after_bodies(self, player, store, STEP);
        self.collect(player, dt);
        let boxes = self.hitboxes(player);
        self.bots_fire(store, ents, models, &boxes, dt);
        for b in &mut self.bots {
            b.fighter.fade(dt);
            if !b.fighter.alive() {
                b.fighter.respawn -= dt;
            }
        }
        {
            // A ring on the floor for whoever comes back soon (spawn.rs).
            let zombie = rules.as_any().downcast_ref::<zombies::Run>();
            self.ring_spawns(player, store, |who| zombie.is_some_and(|z| z.is_zombie(who)));
        }
        for i in 1..=self.bots.len() {
            if self.bots[i - 1].fighter.respawn <= 0.0 && self.bots[i - 1].fighter.health <= 0.0 {
                self.come_back(i, player, store);
            }
        }

        // --- the player ---------------------------------------------------
        if !self.me.alive() {
            // The body lies where it fell until the clock runs out.
            player.pos = self.me.fell;
            player.prev_pos = self.me.fell;
            player.body.vel = Vec3::ZERO;
            self.me.respawn -= dt;
            if self.me.respawn <= 0.0 {
                self.come_back(0, player, store);
            }
        } else {
            let trigger = match self.me.arsenal.current_mut() {
                Some(g) => g.hands(fire, alt),
                None if fire => Trigger::Fire,
                None if alt => Trigger::Alt,
                None => Trigger::Off,
            };
            let eye = player.eye(1.0);
            let aim = player.forward();
            // The sight is held, not fired, and holding it is not pressing a
            // trigger: it is read off the right button itself rather than
            // off `trigger`, which the left button wins. Reading it off
            // `trigger` meant the view snapped back to full width for every
            // frame the trigger was down, so a sniper could line a shot up
            // down the sight and never take one down it.
            self.sighted = alt && self.me.arsenal.current().is_some_and(|g| g.def.zoom > 0.0);
            self.me.arsenal.share();
            let quick = self.me.fire_mult();
            let shot = self.me.arsenal.current_mut().map_or(Default::default(), |g| g.pull(trigger, dt * quick));
            let (vel, ground) = (player.body.vel, player.body.on_ground);
            self.me_motion = (vel, ground);
            self.feats.me_aloft = if ground { 0.0 } else { self.feats.me_aloft + dt };
            let mode = self.me.arsenal.current().and_then(|g| {
                g.fired_mode(&shot, trigger).cloned().map(|mut f| {
                    // Aim that suffers on the move, where the game says so.
                    f.spread_deg += g.bloom() + f.move_spread.map_or(0.0, |m| m.degrees(vel, ground));
                    f
                })
            });
            // The spade on the end of the Digger, which bites on its own
            // clock rather than the blast's (`library::DigDef`). It is the
            // one thing in a match that cuts the arena on purpose.
            if let (true, Some(d)) = (shot.dig, self.me.arsenal.current().and_then(|g| g.def.dig)) {
                self.combat.bite(store, eye, aim, d.radius, d.range);
            }
            if let (Some(f), true) = (mode, shot.shots > 0 || shot.beam) {
                let shape = self.me.arsenal.current().map_or(0, |g| viewmodel::shape(&g.def.view));
                let muzzle = hold::muzzle(&self.hold, player, 1.0, shape);
                {
                    let mut scene = Scene {
                        store,
                        ents,
                        models,
                        fighters: &boxes,
                    };
                    if shot.beam {
                        self.combat.hold_beam(&mut scene, eye, muzzle, aim, &f, 0, dt);
                    }
                    let gun = self.me.arsenal.current().map(|g| g.def.clone());
                    for _ in 0..shot.shots {
                        self.combat.fire(&mut scene, eye, muzzle, aim, &f, 0, shot.strength);
                        if let Some(g) = &gun {
                            self.combat.spent(0, &g.name, f.kind, muzzle, aim);
                        }
                    }
                }
                self.me.score.shots += shot.shots;
                if shot.shots > 0 || shot.beam {
                    self.heard(eye, 0);
                }
                if shot.shots > 0 {
                    self.hold.fired(f.kick * shot.strength, shot.shots);
                    let climb = f.kick * shot.strength * shot.shots as f32;
                    self.climb = (self.climb + climb).min(CLIMB_MAX);
                    player.pitch = (player.pitch + climb.to_radians()).min(1.5);
                }
            }
            // The view settles back down.
            if self.climb > 0.0 {
                let back = (RECOVER * dt).min(self.climb);
                self.climb -= back;
                player.pitch -= back.to_radians();
            }
        }

        // --- everything in the air ----------------------------------------
        self.combat.aims.clear();
        self.combat.aims.push((0, player.eye(1.0), player.forward()));
        for (i, b) in self.bots.iter().enumerate() {
            self.combat.aims.push((i + 1, b.body.eye(1.0), b.body.forward()));
        }
        {
            let mut scene = Scene {
                store,
                ents,
                models,
                fighters: &boxes,
            };
            self.combat.step(&mut scene, dt);
        }
        // Whatever a bore ate this tick goes to `Game`, which owns the
        // store and the streamer that has to rebuild what changed.
        let mut cut = self.combat.take_edits();
        rules.keep(&mut cut);
        edits.append(&mut cut);
        self.settle(rules, player);
        self.chip();
        self.scald(rules, cx.store, player, dt);
        rules.after_deaths(self, cx.store, player, dt);
        self.me.fade(dt);
        if self.combat.kills > kills_before {
            self.mark = MARK_S;
        }
        self.mark = (self.mark - dt).max(0.0);
        self.mark_kill = (self.mark_kill - dt).max(0.0);
        // The dead and the pieces of them, until each is cleared away.
        self.gibs.retain(|g| g.1 > 0.0);
        for (age, left, g, _) in &mut self.gibs {
            *age += dt;
            *left -= dt;
            gibs::step(g, cx.store, dt);
        }
        self.corpses.retain(|c| c.left > 0.0);
        for c in &mut self.corpses {
            c.step(cx.store, dt);
        }
        self.feed.retain_mut(|(_, t)| {
            *t -= dt;
            *t > 0.0
        });
        let spin = self.me.arsenal.current().map_or(0.0, |g| g.spin);
        self.hold.reload = self.me.arsenal.current().filter(|g| g.reloading()).map(|g| g.reload_frac());
        self.hold.step(player, input.sprint, spin, dt);
        self.boost = player.boost_meter();
        // The match itself: is it won, and is another one wanted?
        let board = self.scores();
        // A match with a clock ends on it; the side ahead in what the match
        // counts wins.
        if self.round.left().is_some() {
            let sides = self.sides();
            let totals = rules.totals(self);
            self.round.tick(dt, totals, &board, &sides);
        }
        self.watch_match(rules, &board);
        if self.round.frozen() {
            self.dress_board(rules);
            // Fire or jump pressed finishes the board's reveal; Enter does
            // in `Round::step`.
            let pressed = (fire && !self.skip_keys.0) || (input.jump && !self.skip_keys.1);
            if pressed {
                self.round.skip();
            }
            if !self.bench {
                for r in self.round.reveal_due() {
                    self.feats.tell_after(crate::juice::ArenaMoment::Reveal(r));
                }
            }
        } else {
            self.tape_step(player);
        }
        self.skip_keys = (fire, input.jump);
        let enter = std::mem::take(&mut self.again);
        self.series_score();
        if self.series.cup.is_some() {
            // A cup goes on to its next round, or to its final table, rather
            // than playing this map again: the board stays up meanwhile.
            let mut keys = Actions::default();
            self.round.step(dt, &board, &mut keys);
            if enter && self.round.ready() {
                self.series_enter();
            }
        } else {
            let mut keys = Actions { accept: enter, ..Default::default() };
            if let Some(r) = self.round.step(dt, &board, &mut keys) {
                self.restart(rules, r, player, store);
            }
        }
        self.series_step(dt, enter);
    }
}

/// How many burst radii away a burst is still felt.
const BLAST_FELT: f32 = 2.5;

impl Activity for Shooter {
    fn id(&self) -> ModeId {
        ModeId::Shooter
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn cues(&mut self, eye: Vec3, felt: &mut Vec<crate::juice::Moment>) -> Vec<crate::combat::Cue> {
        let mut cues = self.combat.take_cues();
        for c in &cues {
            if let crate::combat::Cue::Burst { at, radius, .. } = *c {
                let near = 1.0 - at.distance(eye) / (radius * BLAST_FELT);
                if near > 0.0 {
                    felt.push(crate::juice::FightMoment::Blast { at, near }.into());
                }
            }
        }
        // Only what bleeds bleeds.
        cues.retain(|c| !matches!(c, crate::combat::Cue::Flesh { who, .. } if !self.rules.bleeds(*who)));
        cues
    }

    fn flashes(&self) -> Vec<(Vec3, f32, [f32; 3], f32)> {
        self.combat.flashes().collect()
    }

    fn juice_context(&self) -> Option<crate::juice::Context> {
        Some(self.rules.juice_context())
    }

    fn controls(&self) -> Option<Controls> {
        let mut rows = vec![
            Binding { input: Input::Fire, does: "FIRE" },
            Binding { input: Input::AltFire, does: "THE OTHER FIRE MODE" },
            Binding { input: Input::Pick, does: "PICK A WEAPON" },
            Binding { input: Input::Wheel, does: "THE NEXT WEAPON; DOWN A SIGHT, ITS POWER" },
            Binding { input: Input::Reload, does: "RELOAD" },
            Binding { input: Input::Note("JUMP TWICE"), does: "DOUBLE JUMP" },
            Binding { input: Input::Note("AIM AT YOUR FEET"), does: "ROCKET JUMP" },
            Binding { input: Input::Sheet, does: "STATS SHEET ON AND OFF; EVERY NUMBER ON THE FINAL BOARD" },
        ];
        rows.extend(self.rules.bindings());
        Some(Controls { title: "ARENA", rows })
    }

    fn keeps_when_parked(&self) -> bool {
        true
    }

    /// RESTART MATCH on the pause menu: the match starts over at the next
    /// step, which has the world to stand everyone in.
    fn restart(&mut self) {
        self.restart_asked = true;
    }

    fn mended_note(&self) -> Option<&'static str> {
        Some("THE ARENA IS MENDED")
    }

    fn frame(&mut self, cx: &mut ActivityCtx, _input: &MoveInput, actions: &mut Actions, _dt: f32) {
        self.arena.frame(&mut *self.rules, cx, actions);
    }

    fn step(&mut self, cx: ActivityCtx, input: &MoveInput) {
        self.arena.step(&mut *self.rules, cx, input);
    }
    /// The world holds still behind the final scoreboard, so the bots stop
    /// fighting over a match that is already decided.
    fn wants_world_clean(&mut self) -> bool {
        std::mem::take(&mut self.clean_world)
    }

    fn pauses_world(&self) -> bool {
        self.round.frozen() || self.intro.is_some()
    }

    fn camera(&self, seat: usize, player: &Player) -> Option<crate::rig::Camera> {
        // A guest sees through its fighter's eyes, dead or alive: its seat's
        // body follows the bot's (`follow_guests`).
        if seat > 0 {
            return self.intro_camera(player);
        }
        self.watch_camera().or_else(|| self.intro_camera(player)).or_else(|| self.killcam_camera()).or_else(|| self.death_camera())
    }

    fn drives_guests(&self) -> bool {
        true
    }

    fn outcome(&mut self) -> Option<crate::cup::Outcome> {
        use crate::cup::Outcome;
        if let Some((cup, finish)) = self.series_final() {
            // An arena cup's rounds set their own difficulty, so it has one class.
            return Some(Outcome::Trophy { cup, class: crate::cup::ARENA_CLASS.to_string(), finish });
        }
        if let Some(cup) = self.series.next.take() {
            return Some(Outcome::Next(cup));
        }
        std::mem::take(&mut self.series.leave).then_some(Outcome::Leave)
    }

    fn note(&mut self, seat: usize) -> Option<String> {
        if seat > 0 {
            return None;
        }
        self.note.take()
    }

    fn moments(&mut self, seat: usize) -> Vec<crate::juice::Moment> {
        // A guest's fight is not yet told to them: their feats are seat 0's
        // alone (feats.rs).
        if seat > 0 {
            return Vec::new();
        }
        self.feats.take()
    }

    fn feel(&self, seat: usize, feel: &mut crate::juice::Feel) {
        if let Some(i) = self.guest_bot(seat) {
            let f = &self.bots[i].fighter;
            if f.alive() && !self.round.frozen() {
                feel.hurt = (1.0 - f.health / f.full_health.max(1.0) / BADLY_HURT).clamp(0.0, 1.0);
            }
            return;
        }
        if self.alive() && !self.round.frozen() {
            let whole = self.me.health / self.me.full_health.max(1.0);
            feel.hurt = (1.0 - whole / BADLY_HURT).clamp(0.0, 1.0);
            self.rules.feel(&self.arena, feel);
        }
    }



    /// Down the sniper's sight the view narrows to the gun's own `zoom`, and
    /// each wheel step up narrows it by `SIGHT_STEP` again.
    fn zoom(&self, seat: usize) -> f32 {
        match self.sighted && seat == 0 {
            true => self.me.arsenal.current().map_or(1.0, |g| (g.def.zoom * SIGHT_STEP.powi(self.sight_steps as i32)).clamp(0.05, 1.0)),
            false => 1.0,
        }
    }

    /// Everything solid this activity draws: the shells in the air, every
    /// bot's shell and gun, and the gun in the player's own hands.
    fn parked_instances(&self, seat: usize, player: &Player, alpha: f32, base: usize, models: &[Model], out: &mut Vec<(usize, Instance)>) {
        let shells = base + viewmodel::COUNT;
        // The kill camera draws the fighters and what was in the air from
        // its recording; the pads and the rules' own things are as they are.
        if seat == 0 && self.killcam_instances(base, models, out) {
            self.draw_pads(base, models, out);
            self.rules.instances(&self.arena, player, alpha, shells, models, out);
            return;
        }
        // Everything in the air, whoever fired it. A shell is laid nose
        // toward model -z like a gun is, so the yaw that points it along its
        // flight is the yaw that would point a gun there, and the pitch
        // rides in `rot` with the tumble rolled in first.
        let eye = player.eye(alpha);
        for s in &self.combat.shells {
            let Some(md) = models.get(base + s.look) else { continue };
            // A shell in the lens fills the screen; one leaving the muzzle
            // is about a third of a metre away, so this only cuts the frame
            // it is born in.
            if (s.pos - eye).length() < 0.22 {
                continue;
            }
            let d = s.vel.normalize_or(Vec3::NEG_Z);
            let yaw = (-d.x).atan2(-d.z);
            let rot = Quat::from_rotation_x(d.y.asin()) * Quat::from_rotation_z(s.spin);
            out.push((
                base + s.look,
                Instance {
                    pos_yaw: [s.pos.x, s.pos.y, s.pos.z, yaw],
                    info: [md.voxel, md.pivot.x, md.pivot.y, md.pivot.z],
                    tint: [1.0, 1.0, 1.0, 0.0],
                    rot: [rot.x, rot.y, rot.z, rot.w],
                    shift: [0.0; 4],
                    flesh: [[0.0; 4]; 3],
                    glow: [0.0; 4],
                    fade: [0.0; 4],
                },
            ));
        }
        // Every bot, living and lately dead: a body that vanished the
        // instant it was killed would take the one piece of feedback a kill
        // gives you with it. Drawing a corpse is not the same as being able
        // to shoot one -- `hitboxes` still says only the living are there.
        let mut fk = Vec::new();
        // The first seat's body, for a guest's view; a guest's own body is
        // not drawn in its own.
        if seat > 0 {
            self.draw_me(alpha, base, models, out);
        }
        let own = self.guest_bot(seat);
        for (k, b) in self.bots.iter().enumerate() {
            if own == Some(k) {
                continue;
            }
            let av = self.avatar.body(b.build);
            let alive = b.fighter.alive();
            if !alive && b.fighter.respawn <= 0.0 {
                continue;
            }
            // The dead are drawn as their corpses and chunks, below.
            if !alive {
                continue;
            }
            let side = b.fighter.team.map_or(b.tint, |t| teams::tint(t, 0));
            let lit = avatar::lamp_colour(side, b.whole());
            let at = b.body.prev_pos.lerp(b.body.pos, alpha);
            // A hit shows as a flash of the body; on one that bleeds, which
            // shows its hits in blood instead, only a faint one.
            let flash = if self.rules.bleeds(k + 1) { BLEED_FLASH } else { 1.0 };
            let tint = [b.tint[0], b.tint[1], b.tint[2], b.fighter.hurt / brain::HURT_S * flash];
            let gun = b.fighter.arsenal.current().map(|g| viewmodel::shape(&g.def.view));
            let k = b.fighter.size;
            draw_bot_sized(av, &b.figure, at, b.body.yaw, alpha, tint, lit, gun, k, base, models, &mut fk, out);
            // A bot under a power-up wears its mark over its head, small and
            // turning, so the one to run from can be told from across a hall.
            let mut over = 0.0;
            for (left, kind, model) in [(b.fighter.amp, pickup::Kind::Amp, avatar::AMP_M), (b.fighter.haste, pickup::Kind::Haste, avatar::HASTE_M)] {
                if left <= 0.0 {
                    continue;
                }
                // The last three seconds it blinks: about to run out.
                if left < 3.0 && (self.now * 6.0).sin() < 0.0 {
                    continue;
                }
                let head = at + Vec3::Y * (b.height() * k + 0.35 + over);
                out.extend(hold::sized(shells + model, models, head - Vec3::Y * 16.0 * avatar::LAMP_VOX * 0.3, self.now * 3.0, Quat::IDENTITY, kind.tint(), 0.3).map(|(m, i)| (m, i.glass(PICKUP_GLOW_A))));
                over += 0.4;
            }
        }
        // The dead: grey all over, their lamps flaring and guttering out.
        for c in &self.corpses {
            let av = self.avatar.body(self.bots.get(c.bot).map_or(0, |b| b.build));
            let lit = lamp_dying(c.age);
            for (k, p, q) in c.parts(alpha) {
                out.extend(hold::placed(shells + av.rig.bones[k].model, models, p, 0.0, q, avatar::DEAD_TINT));
            }
            for (_, l, r) in c.lamps(alpha) {
                out.extend(hold::placed(shells + avatar::LAMP_M, models, l, 0.0, r, lit));
            }
        }
        for (age, _, chunks, build) in &self.gibs {
            let av = self.avatar.body(*build);
            let lit = lamp_dying(*age);
            for g in chunks {
                let p = g.prev.lerp(g.pos, alpha);
                let q = g.prev_rot.slerp(g.rot, alpha);
                let (model, tint) = match g.part {
                    gibs::Part::Bone(k) => (shells + av.rig.bones[k].model, avatar::DEAD_TINT),
                    gibs::Part::Lamp => (shells + avatar::LAMP_M, lit),
                };
                out.extend(hold::placed(model, models, p, 0.0, q, tint));
            }
        }
        self.draw_pads(base, models, out);
        self.rules.instances(&self.arena, player, alpha, shells, models, out);
    }

    fn instances(&self, seat: usize, player: &Player, alpha: f32, base: usize, models: &[Model], out: &mut Vec<(usize, Instance)>) {
        self.parked_instances(seat, player, alpha, base, models, out);
    }

    fn held_instances(&self, seat: usize, player: &Player, alpha: f32, base: usize, models: &[Model], out: &mut Vec<(usize, Instance)>) {
        self.held_gun(seat, player, alpha, base, models, out);
    }

    /// What the rules mark for the player through walls.
    fn marks(&self, _seat: usize, player: &Player) -> Vec<crate::modes::Mark> {
        self.rules.marks(&self.arena, player)
    }

    fn overlay(&self, seat: usize, player: &Player, out: &mut lur_scene::overlay::Overlay) {
        if seat > 0 || !self.killcam_overlay(out) {
            self.combat.draw(player.eye(1.0), out);
        }
        self.beacons(player, out);
        self.arena.draw_rings(out);
        self.rules.overlay(&self.arena, player, out);
    }

    fn hud(&self, seat: usize, h: &mut Hud, pops: &crate::juice::Pops, w: f32, ht: f32, s: f32, _fov: f32) {
        // The opening shot has only its words, which the juice layer draws.
        if self.intro.is_some() {
            return;
        }
        hud::draw(&self.seen(seat), h, pops, w, ht, s);
        // Tab's sheet over the match, the first seat's.
        if seat == 0 && self.sheet && !self.round.frozen() {
            self.draw_sheet(&*self.rules, h, w, ht, s);
        }
        // Over everything, and only once the match is over.
        if !self.series.final_up() {
            self.round.draw(h, pops, w, ht, s);
        }
        self.series_draw(h, pops, w, ht, s);
    }
}

impl Arena {
    /// Every pad's pickup, turning over its platform.
    fn draw_pads(&self, base: usize, models: &[Model], out: &mut Vec<(usize, Instance)>) {
        let shells = base + viewmodel::COUNT;
        // Whatever is lying about, turning over its platform: a cross over
        // health, a breastplate over armour, each as big as what it gives;
        // the rounds themselves over a pad of ammunition, one look per kind;
        // the gun over a gun. All of it see-through, so a pickup is a thing
        // floating there to be taken and not a solid in the way, and the
        // cross and the plate in the lamp's emissive slot, so they read at
        // the end of an unlit corridor, which is where a health pack most
        // needs to be seen from.
        for p in &self.pickups.pads {
            if !p.ready() {
                continue;
            }
            let spin = self.now * 1.5;
            let bob = Vec3::Y * (self.now * 2.0 + p.at.x + p.at.z).sin() * 0.05;
            let k = p.scale();
            let glass = |i: Option<(usize, Instance)>, a: f32| i.map(|(m, inst)| (m, inst.glass(a)));
            let gun = p.weapon.as_deref().and_then(|name| self.me.arsenal.guns.iter().find(|g| g.def.name == name));
            match (p.kind, gun) {
                (pickup::Kind::Health, _) | (pickup::Kind::Armour, _) => {
                    let (model, size, half) = match p.kind {
                        pickup::Kind::Health => (avatar::CROSS_M, 0.72 * k, 8.0),
                        _ => (avatar::ARMOUR_M, 0.66 * k, 8.0),
                    };
                    // Held so its foot clears the platform whatever its size:
                    // `half` is the shape's half height in its own voxels, and
                    // both stand on the middle of a 32-cube.
                    let tall = half * avatar::LAMP_VOX * size;
                    let foot = p.at + Vec3::Y * (PICKUP_CLEAR_M + tall - 16.5 * avatar::LAMP_VOX * size) + bob;
                    out.extend(glass(hold::sized(shells + model, models, foot, spin, Quat::IDENTITY, p.kind.tint(), size), PICKUP_GLOW_A));
                }
                (pickup::Kind::Ammo, Some(g)) => {
                    let look = viewmodel::ammo_look(&g.def);
                    let foot = p.at + Vec3::Y * PICKUP_CLEAR_M + bob;
                    out.extend(glass(hold::placed(base + look, models, foot, spin, Quat::IDENTITY, [1.0; 3]), PICKUP_A));
                }
                (pickup::Kind::Weapon, Some(g)) => {
                    // The gun itself, so you can tell a rocket launcher from a
                    // scrap gun without reading anything.
                    let shape = viewmodel::shape(&g.def.view);
                    let up = p.at + Vec3::Y * (avatar::PAD_RISE + 0.16) + bob;
                    out.extend(glass(hold::placed(base + shape, models, up, spin, Quat::from_rotation_x(0.35), [1.0; 3]), PICKUP_A));
                }
                // A power-up: its mark, bigger than a health cross and
                // turning faster, over the lit blob.
                (pickup::Kind::Amp, _) | (pickup::Kind::Haste, _) => {
                    let model = if p.kind == pickup::Kind::Amp { avatar::AMP_M } else { avatar::HASTE_M };
                    let size = 0.8;
                    let foot = p.at + Vec3::Y * (PICKUP_CLEAR_M + 0.2 - 16.5 * avatar::LAMP_VOX * size + 8.0 * avatar::LAMP_VOX * size) + bob;
                    out.extend(glass(hold::sized(shells + model, models, foot, spin * 1.8, Quat::IDENTITY, p.kind.tint(), size), PICKUP_GLOW_A));
                }
                // A pad for a gun nobody carries: the lit blob, which says
                // something is there if not what.
                _ => {
                    let at = p.at + Vec3::Y * avatar::PAD_RISE + bob;
                    out.extend(glass(hold::sized(shells + avatar::PAD_M, models, at, spin, Quat::IDENTITY, p.kind.tint(), 1.0), PICKUP_GLOW_A));
                }
            }
        }
    }

    /// The gun in the player's own hands, or a guest's in theirs.
    fn held_gun(&self, seat: usize, player: &Player, alpha: f32, base: usize, models: &[Model], out: &mut Vec<(usize, Instance)>) {
        if seat > 0 && self.intro.is_none() {
            self.guest_held(seat, player, alpha, base, models, out);
            return;
        }
        // Nothing in hand while the opening shot is away from the eyes.
        if !self.alive() || self.intro.is_some() {
            return;
        }
        let Some(g) = self.me.arsenal.current() else { return };
        let shape = viewmodel::shape(&g.def.view);
        let grip = hold::grip(&self.hold, player, alpha, shape);
        out.extend(grip.instance(base + shape, models, grip.pos, Quat::IDENTITY));
        hold::arms(&self.hold, player, alpha, shape, &grip, base, models, out);
        if viewmodel::spins(shape) {
            // The barrels turn about their own axis, which is where their
            // model's pivot is.
            let at = grip.at(viewmodel::spin_axis());
            out.extend(grip.instance(base + viewmodel::BARRELS, models, at, Quat::from_rotation_z(self.hold.spin)));
        }
        // A blade or a shovel has no muzzle to flash.
        if self.hold.flash > 0.0 && !matches!(viewmodel::hands(shape), crate::combat::real::Hands::One | crate::combat::real::Hands::Haft) {
            let at = grip.at(viewmodel::muzzle(shape) - Vec3::Z * 4.0);
            out.extend(grip.instance(base + viewmodel::FLASH, models, at, Quat::IDENTITY));
        }
    }
}

/// One living bot's instances: its parts, its lamp bars and the gun in its
/// hands. `base` is where the guns' models start and the avatar's follow
/// them (`Game::add_ride_models`). Shared with the pose sheet
/// (`tools::bot_sheet`), so the sheet shows exactly what a match draws.
#[allow(clippy::too_many_arguments)]
pub fn draw_bot(
    body: &avatar::Body,
    fig: &figure::Figure,
    at: Vec3,
    yaw: f32,
    alpha: f32,
    tint: [f32; 4],
    lit: [f32; 3],
    gun: Option<usize>,
    base: usize,
    models: &[Model],
    fk: &mut Vec<(Vec3, Quat)>,
    out: &mut Vec<(usize, Instance)>,
) {
    draw_bot_sized(body, fig, at, yaw, alpha, tint, lit, gun, 1.0, base, models, fk, out);
}

/// `draw_bot` at `k` times its own size, grown about its feet: the parts,
/// the lamps and the gun in its hands together (`Fighter::size`).
#[allow(clippy::too_many_arguments)]
pub fn draw_bot_sized(
    body: &avatar::Body,
    fig: &figure::Figure,
    at: Vec3,
    yaw: f32,
    alpha: f32,
    tint: [f32; 4],
    lit: [f32; 3],
    gun: Option<usize>,
    k: f32,
    base: usize,
    models: &[Model],
    fk: &mut Vec<(Vec3, Quat)>,
    out: &mut Vec<(usize, Instance)>,
) {
    let shells = base + viewmodel::COUNT;
    let pose = fig.at(alpha);
    // The robot's own colours, flashing with the rest when it is hit, and
    // its side's colour on the uniform.
    let plain = [1.0, 1.0, 1.0, tint[3]];
    crate::anim::push_parts_at(&body.base, shells, &pose, models, body.voxel, k, 1.0, body.pivot, at, yaw, plain, [0.0; 3], fk, out);
    crate::anim::push_parts_at(&body.paint, shells, &pose, models, body.voxel, k, 1.0, body.pivot, at, yaw, avatar::plate(tint), [0.0; 3], fk, out);
    // Its lamps, front and back: how much of it is left.
    for lamp in body.lamps(fig, at, yaw, alpha).into_iter().filter(|_| body.lit) {
        out.extend(hold::sized(shells + avatar::LAMP_M, models, at + (lamp.at - at) * k, 0.0, lamp.rot, lit, k));
    }
    if let Some(shape) = gun {
        let (gat, gyaw, grot) = fig.grip(&body.rig, body.voxel, k, body.pivot, at, yaw, 0.0, alpha);
        out.extend(hold::sized(base + shape, models, gat, gyaw, grot, [1.0; 3], k));
        // The minigun's barrels are a model of their own, placed at their
        // axis in the gun.
        if viewmodel::spins(shape) {
            let o = (viewmodel::spin_axis() - Vec3::new(16.0, 0.0, 16.0)) * viewmodel::VOXEL * k;
            let at = gat + Quat::from_rotation_y(gyaw) * (grot * o);
            out.extend(hold::sized(base + viewmodel::BARRELS, models, at, gyaw, grot, [1.0; 3], k));
        }
    }
}


#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::world::fields::{BotDef, NavDef, NavLink, NavNode};
    use crate::world::material::STONE;
    use crate::world::store::Voxels;

    /// A flat slab to fight on.
    ///
    /// The chunk range has to reach past the spawn points, not just past the
    /// voxels the loop below writes: `Store::set` outside an inserted chunk
    /// is dropped, and everything outside the store reads as solid, so a
    /// body placed there cannot move in any direction. That is what it looks
    /// like when a bot presses forward on open ground for thirty seconds
    /// with its velocity pinned at exactly zero, which is what this fixture
    /// did to a bot spawning at x = -14 while its floor stopped at -8.
    pub(crate) fn floor() -> Store {
        let mut s = Store::default();
        for cz in -3..=3 {
            for cy in 0..=1 {
                for cx in -3..=3 {
                    s.chunks.insert((cx, cy, cz), Voxels::Uniform(0));
                }
            }
        }
        for x in -60..60 {
            for z in -60..60 {
                for y in 0..8 {
                    s.set(x, y, z, STONE);
                }
            }
        }
        s
    }

    pub(crate) fn rules() -> ShooterDef {
        ShooterDef {
            max_bots: None,
            weapons: vec!["rocket_launcher".into()],
            kit: None,
            spoil: None,
            health: 100.0,
            armour: 0.0,
            armour_max: None,
            health_max: None,
            respawn_s: 1.0,
            spawns: vec![SpawnPoint {
                at: [2.0, 3.0],
                bearing: 90.0,
                ceiling: None,
                team: None,
            }],
            give_all: true,
            ammo_without_gun: false,
            bots: Vec::new(),
            nav: NavDef::default(),
            pickups: Vec::new(),
            // No target: these tests fight a match that never ends.
            target_score: 0,
            void_m: None,
            friendly_fire: 0.0,
            weapon_tune: Default::default(),
            terrain_pace: Default::default(),
            player_team: None,
            teams: false,
            ctf: None,
            mutators: Vec::new(),
            gravity: None,
            time_s: 0.0,
        }
    }

    /// Two bots on a flat floor with a line of nav nodes to walk.
    pub(crate) fn with_bots() -> ShooterDef {
        let mut r = rules();
        r.weapons = vec!["minigun".into(), "rocket_launcher".into(), "scrap_gun".into()];
        r.respawn_s = 3.0;
        r.spawns = (0..4)
            .map(|i| SpawnPoint {
                at: [i as f32 * 9.0 - 14.0, 3.0],
                bearing: 90.0,
                ceiling: None,
                team: None,
            })
            .collect();
        r.bots = ["rig", "slag"]
            .iter()
            .map(|n| BotDef {
                name: (*n).into(),
                skill: "easy".into(),
                colour: None,
                bold: 0.0,
                steady: 0.0,
                without: Vec::new(),
                with: Vec::new(),
                tune: Default::default(),
                team: None,
            })
            .collect();
        r.nav = NavDef {
            nodes: (0..5)
                .map(|i| NavNode {
                    at: [i as f32 * 8.0 - 16.0, 0.0],
                    up: 0.0,
                    cover: 0.0,
                    poi: None,
                })
                .collect(),
            links: (0..4)
                .map(|i| NavLink {
                    a: i,
                    b: i + 1,
                    reach: "walk".into(),
                    cost: 0.0,
                    platform: None,
                    portal: None,
                })
                .collect(),
        };
        r
    }

    /// `with_bots` with a pad of each kind the mutators touch.
    pub(crate) fn rules_with_pads() -> ShooterDef {
        let mut r = with_bots();
        let pad = |kind: &str, weapon: Option<&str>, x: f32| crate::world::fields::PickupDef {
            kind: kind.into(),
            at: [x, 6.0],
            up: None,
            amount: None,
            weapon: weapon.map(|w| w.to_string()),
            respawn_s: None,
            pad_of: None,
        };
        r.pickups = vec![pad("weapon", Some("minigun"), -8.0), pad("ammo", Some("scrap_gun"), 0.0), pad("health", None, 8.0), pad("amp", None, 4.0)];
        r
    }

    /// A match with two bots, for the mutators' hooks to be tried on.
    pub(crate) fn arena_for_hooks() -> Shooter {
        let (lib, errs) = Library::load(&lur_world::library::data_root());
        assert!(errs.is_empty(), "{errs:#?}");
        Shooter::repeatable(&lib, &with_bots(), (Vec3::new(0.0, 2.0, 0.0), 0.0), &floor(), 5)
    }

    pub(crate) fn run(sh: &mut Shooter, player: &mut Player, store: &Store, steps: usize, mut each: impl FnMut(usize, &mut Actions)) {
        let input = MoveInput::default();
        let mut actions = Actions::default();
        let mut ents = crate::entities::Entities::new(Default::default(), 1);
        for i in 0..steps {
            actions.dig = false;
            each(i, &mut actions);
            let cx = ActivityCtx {
                player,
                store,
                ents: &mut ents,
                models: &[],
                sea: 0.0,
                land: None,
                slopes: false,
                screenshot_request: &mut false,
                edits: &mut Vec::new(),
                guests: &mut [],
                ride: &mut Default::default(),
                polish: &mut Default::default(),
                saves: std::path::Path::new(""),
            };
            let mut cx = cx;
            sh.frame(&mut cx, &input, &mut actions, 1.0 / 60.0);
            sh.step(cx, &input);
        }
    }

    /// A bot dodges, and only when its style allows it. That it dodges by
    /// tapping the keys rather than by being handed a move the player has
    /// not got is `player::tests::a_tapper_dodges_the_body_the_way_a_player_does`;
    /// this is the half that says a brain ever asks.
    #[test]
    fn a_bot_breaks_the_circle_with_a_dodge() {
        let (lib, errs) = Library::load(&lur_world::library::data_root());
        assert!(errs.is_empty(), "{errs:#?}");
        let store = floor();
        let play = |without: &[&str]| {
            let mut def = with_bots();
            // Keen enough to use it: `tactics` is what says how willing a
            // bot is to strafe, dodge and jump, and an easy one is 0.2.
            for b in &mut def.bots {
                b.skill = "godlike".into();
                b.without = without.iter().map(|s| (*s).to_string()).collect();
            }
            let mut sh = Shooter::repeatable(&lib, &def, (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 23);
            let mut player = Player::new(Vec3::new(0.0, 2.0, 0.0), 0.0);
            sh.bench_player();
            run(&mut sh, &mut player, &store, 2400, |_, _| {});
            sh.bots.iter().map(|b| b.brain.reported().dodges).sum::<u32>()
        };
        assert_eq!(play(&["dodge"]), 0, "it dodged with the switch off");
        assert!(play(&[]) > 0, "two godlike bots fought for eighty seconds and never dodged");
    }

    /// Squeezing the Digger at the floor cuts a hole in it, and the voxels
    /// reach `Game` through the activity's edit queue. This is the whole of
    /// how a body gets out of a borer hole, so it is worth a test that would
    /// notice the queue being dropped on the floor.
    #[test]
    fn the_digger_cuts_the_floor_and_hands_the_voxels_up() {
        let (lib, errs) = Library::load(&lur_world::library::data_root());
        assert!(errs.is_empty(), "{errs:#?}");
        let store = floor();
        let mut def = rules();
        def.weapons = vec!["digger".into()];
        def.bots.clear();
        let mut sh = Shooter::repeatable(&lib, &def, (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 11);
        let mut player = Player::new(Vec3::new(0.0, 2.2, 0.0), 0.0);
        // Straight down at the floor, and the left button held.
        player.pitch = -1.5;
        let mut out: Vec<([i32; 3], crate::world::material::Mat)> = Vec::new();
        let input = MoveInput::default();
        let mut actions = Actions::default();
        let mut ents = crate::entities::Entities::new(Default::default(), 1);
        for _ in 0..30 {
            actions.dig = true;
            let cx = ActivityCtx {
                player: &mut player,
                store: &store,
                ents: &mut ents,
                models: &[],
                sea: 0.0,
                land: None,
                slopes: false,
                screenshot_request: &mut false,
                edits: &mut out,
                guests: &mut [],
                ride: &mut Default::default(),
                polish: &mut Default::default(),
                saves: std::path::Path::new(""),
            };
            let mut cx = cx;
            sh.frame(&mut cx, &input, &mut actions, 1.0 / 60.0);
            sh.step(cx, &input);
        }
        // Half a second at 430 bites a minute is three or four bites, and
        // every one of them takes air out of the floor under the player.
        assert!(!out.is_empty(), "the Digger cut nothing at all");
        assert!(out.iter().all(|(_, m)| *m == crate::world::material::AIR), "the Digger put something back");
        let lowest = out.iter().map(|(v, _)| v[1]).min().unwrap();
        assert!(lowest < 8, "it cut above the floor's surface, at voxel {lowest}");

        // A gun with no spade on it leaves the floor alone, however long the
        // button is held. Not the rocket launcher: its burst takes a few
        // voxels out of whatever it lands on (`SplashDef::crater`).
        let mut def = rules();
        def.weapons = vec!["sidearm".into()];
        def.bots.clear();
        let mut sh = Shooter::repeatable(&lib, &def, (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 11);
        let mut player = Player::new(Vec3::new(0.0, 2.2, 0.0), 0.0);
        player.pitch = -1.5;
        let mut none: Vec<([i32; 3], crate::world::material::Mat)> = Vec::new();
        for _ in 0..30 {
            actions.dig = true;
            let cx = ActivityCtx {
                player: &mut player,
                store: &store,
                ents: &mut ents,
                models: &[],
                sea: 0.0,
                land: None,
                slopes: false,
                screenshot_request: &mut false,
                edits: &mut none,
                guests: &mut [],
                ride: &mut Default::default(),
                polish: &mut Default::default(),
                saves: std::path::Path::new(""),
            };
            let mut cx = cx;
            sh.frame(&mut cx, &input, &mut actions, 1.0 / 60.0);
            sh.step(cx, &input);
        }
        assert!(none.is_empty(), "the sidearm dug {} voxels", none.len());
    }

    /// Firing a rocket into the floor hurts but does not kill, and the push
    /// is upward: a rocket jump leaves you alive and in the air.
    #[test]
    fn a_rocket_jump_hurts_and_lifts() {
        let (lib, errs) = Library::load(&lur_world::library::data_root());
        assert!(errs.is_empty(), "{errs:#?}");
        let store = floor();
        let mut sh = Shooter::repeatable(&lib, &rules(), (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 3);
        let mut player = Player::new(Vec3::new(0.0, 2.0, 0.0), 0.0);
        player.body.on_ground = true;
        player.pitch = -1.4;
        run(&mut sh, &mut player, &store, 40, |i, a| a.dig = i == 0);
        assert_eq!(sh.me.score.shots, 1, "the rocket never left");
        assert!(sh.me.health < 100.0 && sh.me.health > 40.0, "health {}", sh.me.health);
        assert!(player.body.vel.y > 5.0, "it did not lift: {}", player.body.vel.y);
        assert!(sh.alive());
    }

    /// A new match asks for the arena back. The craters the last one blew in
    /// it belong to that match and not to the map, and `Game` is the only
    /// one that can mend them, since putting a column back needs the
    /// streamer and the shooter is handed the world to read.
    #[test]
    fn a_new_match_asks_for_the_arena_back() {
        let (lib, _) = Library::load(&lur_world::library::data_root());
        let store = floor();
        let mut sh = Shooter::repeatable(&lib, &rules(), (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 3);
        let mut player = Player::new(Vec3::new(0.0, 2.0, 0.0), 0.0);
        assert!(!sh.wants_world_clean(), "a match that has not restarted wants nothing mended");
        sh.arena.restart(&mut *sh.rules, round::Reset { scores: true }, &mut player, &store);
        assert!(sh.wants_world_clean(), "the new match was left the craters of the last one");
        assert!(!sh.wants_world_clean(), "the world was mended twice");
    }

    /// Dying holds the body still and brings it back at a spawn point, whole.
    #[test]
    fn dying_brings_you_back_at_a_spawn() {
        let (lib, _) = Library::load(&lur_world::library::data_root());
        let store = floor();
        let mut sh = Shooter::repeatable(&lib, &rules(), (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 3);
        let mut player = Player::new(Vec3::new(0.0, 2.0, 0.0), 0.0);
        assert!(sh.me.take(140.0));
        sh.arena.down(&mut *sh.rules, 0, 0, &player, Vec3::ZERO, false);
        assert!(!sh.alive() && sh.me.score.deaths == 1);
        run(&mut sh, &mut player, &store, 90, |_, _| {});
        assert!(sh.alive(), "never came back");
        assert_eq!(sh.me.health, 100.0);
        assert!((player.pos.x - 2.0).abs() < 0.01 && (player.pos.z - 3.0).abs() < 0.01, "came back at {:?}", player.pos);
    }

    /// A corpse held under fire comes apart a piece at a time, outermost
    /// pieces first, until nothing of it is left standing; fire that passes
    /// nowhere near it takes nothing off.
    #[test]
    fn a_corpse_is_shot_apart_bit_by_bit() {
        let (lib, _) = Library::load(&lur_world::library::data_root());
        let store = floor();
        let def = with_bots();
        let mut sh = Shooter::repeatable(&lib, &def, (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 7);
        let mut player = Player::new(Vec3::new(0.0, 2.0, 0.0), 0.0);
        run(&mut sh, &mut player, &store, 30, |_, _| {});
        sh.arena.down(&mut *sh.rules, 1, 0, &player, Vec3::ZERO, false);
        let body = sh.bots[0].body.pos + Vec3::Y * 0.6;
        let total = sh.avatar.body(0).rig.bones.len() + 2;
        // Fire a metre wide of it: nothing.
        for _ in 0..20 {
            sh.combat.strike(body + Vec3::new(-5.0, 0.0, 1.5), body + Vec3::new(5.0, 0.0, 1.5), 4.0);
            sh.chip();
        }
        assert_eq!(sh.corpses.len(), 1, "the kill left no corpse");
        assert_eq!(sh.corpses[0].missing, 0, "fire that missed took a piece off");
        // A minigun's worth, a round a step, straight through it.
        let mut counts = Vec::new();
        for _ in 0..40 {
            sh.combat.strike(body - Vec3::X * 5.0, body + Vec3::X * 5.0, 4.0);
            sh.chip();
            counts.push(sh.corpses[0].missing.count_ones());
        }
        // One at a time, not all at once.
        assert!(counts.windows(2).all(|w| w[1] - w[0] <= 1), "more than one piece came off a round: {counts:?}");
        assert!(counts[3] >= 1, "four rounds took nothing off");
        let gone = *counts.last().unwrap() as usize;
        assert!(gone >= 10, "only {gone} pieces came off after forty rounds");
        let chunks: usize = sh.gibs.iter().map(|g| g.2.len()).sum();
        assert_eq!(chunks, gone, "every piece that came off should be a chunk");
        // Keep at it and nothing is left.
        for _ in 0..200 {
            sh.combat.strike(body - Vec3::X * 5.0, body + Vec3::X * 5.0, 4.0);
            sh.chip();
        }
        let left = total - sh.corpses[0].missing.count_ones() as usize;
        assert!(left <= 2, "{left} parts were still on it after a long burst");
    }

    /// A match with a target score ends when somebody reaches it, the world
    /// stops behind the scoreboard, and Enter starts another one with the
    /// scores back to nothing (round.rs).
    #[test]
    fn a_match_ends_at_the_target_and_plays_again() {
        let (lib, _) = Library::load(&lur_world::library::data_root());
        let store = floor();
        let mut def = with_bots();
        def.target_score = 2;
        let mut sh = Shooter::repeatable(&lib, &def, (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 7);
        let mut player = Player::new(Vec3::new(0.0, 2.0, 0.0), 0.0);
        sh.arena.down(&mut *sh.rules, 1, 0, &player, Vec3::ZERO, false);
        assert!(!sh.round.frozen(), "one kill of two ended the match");
        sh.arena.down(&mut *sh.rules, 2, 0, &player, Vec3::ZERO, false);
        assert!(sh.round.frozen() && sh.pauses_world(), "the second kill did not end it");
        assert_eq!(sh.me.score.kills, 2);
        // Enter, once the scoreboard has had its moment.
        run(&mut sh, &mut player, &store, 120, |i, a| a.accept = i == 90);
        assert!(!sh.round.frozen(), "it never started again");
        assert_eq!(sh.me.score.kills, 0, "the new match kept the old score");
        assert!(sh.alive() && sh.bots.iter().all(|b| b.fighter.alive()), "somebody was left dead");
    }

    /// Killed twice by one bot without an answer, the player has a nemesis,
    /// and killing it is payback. Each kill goes in the record at once, the
    /// kill camera replays the death from the recording through the killer's
    /// eyes with its caption, and the final board counts the match played.
    #[test]
    fn a_nemesis_is_paid_back_and_kept_on_record() {
        let (lib, _) = Library::load(&lur_world::library::data_root());
        let store = floor();
        let dir = std::env::temp_dir().join(format!("lurelia_rivals_arena_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut def = with_bots();
        def.target_score = 50;
        let mut sh = Shooter::repeatable(&lib, &def, (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 7);
        let mut player = Player::new(Vec3::new(0.0, 2.0, 0.0), 0.0);
        sh.arena.open_book(&*sh.rules, &dir);
        // Long enough for the recording to be worth replaying.
        run(&mut sh, &mut player, &store, 90, |_, _| {});
        assert!(sh.tape.len() >= 44, "the arena recorded {} samples in a second and a half", sh.tape.len());
        let _ = sh.moments(0);
        sh.arena.down(&mut *sh.rules, 0, 1, &player, Vec3::ZERO, false);
        assert!(sh.killcam.as_ref().is_some_and(|k| k.killer == 1), "no kill camera on the killer");
        let cam = sh.camera(0, &player).expect("no camera");
        assert!(cam.eye.distance(player.eye(1.0)) > 0.5, "the kill camera looks from the player's own eyes");
        assert_eq!(sh.killcam_camera().map(|c| c.eye), Some(cam.eye));
        let told = sh.moments(0);
        assert!(told.iter().any(|m| matches!(m, crate::juice::Moment::Arena(crate::juice::ArenaMoment::KilledBy { name, .. }) if name == "RIG")), "no KILLED BY caption: {told:?}");
        sh.arena.come_back(0, &mut player, &store);
        sh.arena.down(&mut *sh.rules, 0, 1, &player, Vec3::ZERO, false);
        assert_eq!(sh.feats.feud.nemesis(), Some(0), "two unanswered kills did not make a nemesis");
        sh.arena.come_back(0, &mut player, &store);
        let _ = sh.moments(0);
        sh.arena.down(&mut *sh.rules, 1, 0, &player, Vec3::ZERO, false);
        let k = sh.moments(0).into_iter().find_map(|m| match m {
            crate::juice::Moment::Fight(crate::juice::FightMoment::Kill(k)) => Some(k),
            _ => None,
        });
        let k = k.expect("the kill was not told of");
        assert!(k.payback && k.medals().first().map(String::as_str) == Some("PAYBACK"), "no payback: {k:?}");
        assert_eq!(sh.feats.feud.nemesis(), None);
        let rec = rivals::Rivals::load(&dir);
        let rig = rec.get("RIG").expect("nothing was written for RIG");
        assert!(rig.all.kills >= 1 && rig.all.deaths >= 2 && rig.all.played == 0, "{rig:?}");
        // The end: counted as played, the board dressed with the head to head.
        sh.end_match();
        run(&mut sh, &mut player, &store, 1, |_, _| {});
        let rec = rivals::Rivals::load(&dir);
        assert_eq!(rec.get("RIG").map(|r| r.all.played), Some(1));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A kill puts up the banner and the killing-blow marker, a second one
    /// soon after is a DOUBLE KILL, and a bot a blast kills is drawn as
    /// chunks -- every part of its body and its lamps -- until it is back.
    #[test]
    fn a_kill_is_announced_and_a_blast_breaks_the_body() {
        let (lib, _) = Library::load(&lur_world::library::data_root());
        let store = floor();
        let def = with_bots();
        let mut sh = Shooter::repeatable(&lib, &def, (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 7);
        let mut player = Player::new(Vec3::new(0.0, 2.0, 0.0), 0.0);
        run(&mut sh, &mut player, &store, 30, |_, _| {});
        sh.arena.down(&mut *sh.rules, 1, 0, &player, Vec3::new(4.0, 3.0, 0.0), true);
        assert!(sh.mark_kill > 0.0, "no killing-blow marker");
        let kill = |sh: &mut Shooter| {
            let found = sh.moments(0).into_iter().find_map(|m| match m {
                crate::juice::Moment::Fight(crate::juice::FightMoment::Kill(k)) => Some(k),
                _ => None,
            });
            found.expect("the kill was not told of")
        };
        let k = kill(&mut sh);
        assert_eq!((k.name, k.streak), (sh.bots[0].name.to_uppercase(), 1));
        assert!(sh.corpses.is_empty(), "a blast kill left a whole corpse");
        let chunks = sh.gibs.first().map(|g| g.2.len()).expect("a blast kill left the body whole");
        assert_eq!(chunks, sh.avatar.body(0).rig.bones.len() + 2, "not every part came off");
        // Somebody else's kill does not break the streak; a second of the
        // player's own inside STREAK_S is a double.
        run(&mut sh, &mut player, &store, 30, |_, _| {});
        sh.arena.down(&mut *sh.rules, 2, 0, &player, Vec3::ZERO, false);
        assert_eq!(kill(&mut sh).streak, 2, "the second kill was not a double");
        assert_eq!(sh.gibs.len(), 1, "a kill with no blast broke the body up");
        assert_eq!(sh.corpses.len(), 1, "a kill with no blast left no corpse");
        // Back from the dead, with the chunks still lying where they fell:
        // the dead last twice as long as the wait to respawn.
        for _ in 0..60 {
            if sh.bots[0].fighter.alive() {
                break;
            }
            run(&mut sh, &mut player, &store, 10, |_, _| {});
        }
        assert!(sh.bots[0].fighter.alive(), "the bot never came back");
        assert!(!sh.gibs.is_empty(), "the chunks went with the bot's respawn");
        // Both kinds are cleared once their time is up. Judged by age, not
        // by the lists being empty: the bots go on fighting through the
        // wait, and a kill of theirs leaves dead of its own.
        let life = def.respawn_s * rules::CORPSE_LIFE;
        let steps = ((life + 1.0) / STEP).ceil() as usize;
        run(&mut sh, &mut player, &store, steps, |_, _| {});
        let waited = steps as f32 * STEP;
        assert!(sh.gibs.iter().all(|g| g.0 < waited - 0.5), "the chunks of the first kill were never cleared away");
        assert!(sh.corpses.iter().all(|c| c.age < waited - 0.5), "the corpse of the second kill was never cleared away");
        assert!(
            sh.gibs.iter().all(|g| g.0 <= life + STEP) && sh.corpses.iter().all(|c| c.age <= life + STEP),
            "something outlived its time"
        );
    }

    /// Two easy bots on a floor with the player in the open: they move, they
    /// find each other, somebody takes damage, and nobody is left stuck.
    ///
    /// Every test here builds the match with `Shooter::repeatable`, not
    /// `Shooter::new`, and that is not tidiness. `new` draws its spawn
    /// points off the system clock on purpose, so these matches started
    /// somewhere different every run: this one was red in the full suite and
    /// green on its own for weeks, and the material table got the blame.
    #[test]
    fn two_bots_fight() {
        let (lib, errs) = Library::load(&lur_world::library::data_root());
        assert!(errs.is_empty(), "{errs:#?}");
        let store = floor();
        let def = with_bots();
        let mut sh = Shooter::repeatable(&lib, &def, (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 11);
        assert_eq!(sh.bots.len(), 2);
        // The graph is resolved against the voxels by ticking, not at load,
        // so it is empty until the match has run (`settle_nav`).
        assert!(sh.nav.is_empty(), "the graph was built before the world was there");
        let started: Vec<Vec3> = sh.bots.iter().map(|b| b.pos()).collect();
        let mut player = Player::new(Vec3::new(0.0, 2.0, 0.0), 0.0);
        // Thirty seconds of match, in seconds, so how far each bot ever got
        // from its spawn can be watched rather than only where it ended up.
        let mut far = vec![0.0f32; sh.bots.len()];
        for _ in 0..30 {
            run(&mut sh, &mut player, &store, 60, |_, _| {});
            for (k, b) in sh.bots.iter().enumerate() {
                far[k] = far[k].max(b.pos().distance(started[k]));
            }
        }
        assert_eq!(sh.nav.len(), 5, "the graph never settled");
        // Every bot got somewhere, not just one of them, and the measure is
        // how far it ever got from where it started rather than where it
        // finished: a bot circling a fight ends up back near where it began
        // and has not been stuck for a moment.
        for (k, b) in sh.bots.iter().enumerate() {
            assert!(far[k] > 4.0, "{} never got further than {:.1} m from its spawn", b.name, far[k]);
        }
        let shots: u32 = sh.bots.iter().map(|b| b.fighter.score.shots).sum();
        assert!(shots > 0, "neither bot fired a round in thirty seconds");
        let frags: u32 = sh.scores().iter().map(|(_, s)| s.kills).sum();
        let hurt = sh.me.health < 100.0 || sh.bots.iter().any(|b| b.fighter.health < 100.0) || frags > 0;
        assert!(hurt, "thirty seconds and nobody was so much as scratched");
        for b in &sh.bots {
            assert!(b.fighter.alive() || b.fighter.respawn > 0.0, "{} is stuck dead", b.name);
        }
        assert_eq!(sh.scores().len(), 3, "the scoreboard lost somebody");
    }

    /// A bot that has been killed is still drawn, lying where it fell, for
    /// as long as it takes to come back.
    ///
    /// This is worth a test rather than a look, because the look is the
    /// hard part: catching a bot's death in front of a headless camera took
    /// a probe run, a bisection and a fixed firing window, and the body was
    /// behind a wall when it was finally found. A body that quietly stopped
    /// being drawn would take the one piece of feedback a kill gives you
    /// with it, and nothing else in the suite would notice.
    #[test]
    fn a_dead_bot_is_still_drawn() {
        let (lib, errs) = Library::load(&lur_world::library::data_root());
        assert!(errs.is_empty(), "{errs:#?}");
        let store = floor();
        let def = with_bots();
        let mut sh = Shooter::repeatable(&lib, &def, (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 11);
        let player = Player::new(Vec3::new(0.0, 2.0, 0.0), 0.0);
        // Models enough to index: the guns, then the bodies, which is the
        // order `Game::add_ride_models` appends them in.
        let mut models = crate::combat::viewmodel::models();
        let parts = avatar::build(Some(&lib), &mut crate::models::palette()).models.len();
        models.extend(avatar::build(Some(&lib), &mut crate::models::palette()).models);
        let drawn = |sh: &Shooter| -> Vec<usize> {
            let mut out = Vec::new();
            sh.instances(0, &player, 1.0, 0, &models, &mut out);
            let body = crate::combat::viewmodel::COUNT;
            out.iter().map(|(m, _)| *m).filter(|m| (body..body + parts).contains(m)).collect()
        };
        let whole = drawn(&sh);
        let body_base = crate::combat::viewmodel::COUNT;
        assert!(whole.len() > 20, "two living bots drew only {} parts", whole.len());

        let fell = sh.bots[0].pos();
        sh.arena.down(&mut *sh.rules, 1, 0, &player, Vec3::ZERO, false);
        let dead = drawn(&sh);
        // Every part: a body that has fallen is drawn limb for limb like a
        // standing one, lamps included, only whole rather than split into
        // its uniform and the rest. Only the gun goes.
        let shown = |r: &crate::anim::Rig| r.bones.iter().filter(|x| !models[body_base + x.model].mesh.quads.is_empty()).count();
        let b0 = sh.avatar.body(sh.bots[0].build);
        let living = shown(&b0.base) + shown(&b0.paint) + 2;
        let fallen = shown(&b0.rig) + 2;
        assert_eq!(dead.len(), whole.len() - living + fallen, "the dead bot stopped being drawn");
        // A second on, it is down where it fell rather than standing.
        for _ in 0..60 {
            sh.corpses[0].step(&store, 1.0 / 60.0);
        }
        let c = &sh.corpses[0];
        let top = c.parts(1.0).map(|p| p.1.y).fold(f32::MIN, f32::max);
        assert!(top - fell.y < 0.9, "the body is still upright: its top is {:.2} m up", top - fell.y);
        assert!(c.parts(1.0).all(|p| p.1.with_y(0.0).distance(fell.with_y(0.0)) < 2.5), "the body wandered off where it fell");
        // Shooting one is another matter: `hitboxes` says only the living
        // are there, so a corpse cannot be hit or farmed for frags.
        let boxes = sh.hitboxes(&player);
        assert!(!boxes[1].alive, "a corpse is still a target");
    }

    /// A body still has in it whatever killed it. A rocket throws a corpse
    /// away from where it died; it comes down, slides and stops.
    ///
    /// The bug this is against is the one you see rather than measure: a
    /// body used to be pinned at the point of death, so a bot shot in a
    /// jump, off a gantry or on a stair hung in the air in the pose it was
    /// running in until it respawned.
    #[test]
    fn a_blast_throws_the_body() {
        let (lib, _) = Library::load(&lur_world::library::data_root());
        let store = floor();
        let def = with_bots();
        let mut sh = Shooter::repeatable(&lib, &def, (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 11);
        let fell = sh.bots[0].pos();
        // Thrown the way a rocket going off beside it would throw it, and
        // thrown inward, since the test floor runs out before the arena's
        // does.
        let away = if fell.x > 0.0 { -9.0 } else { 9.0 };
        sh.bots[0].fighter.die(fell, 30.0, Vec3::new(away, 7.0, 0.0));
        for _ in 0..6 {
            sh.step_bodies(&store, 0.0, None, false);
        }
        let up = sh.bots[0].pos();
        assert!(up.y > fell.y + 0.3, "the body never left the floor: {:.2} m up", up.y - fell.y);

        for _ in 0..150 {
            sh.step_bodies(&store, 0.0, None, false);
        }
        let rest = sh.bots[0].pos();
        let went = rest.distance(fell);
        assert!(went > 3.0, "the blast moved the body only {went:.1} m");
        assert!((rest.y - fell.y).abs() < 0.3, "it came to rest {:.2} m off the floor it fell on", rest.y - fell.y);
        let left = sh.bots[0].vel().length();
        assert!(left < 0.6, "it is still going at {left:.1} m/s");
        // And it is lying on the floor rather than standing where it slid to.
        let pose = sh.bots[0].figure.at(1.0);
        let over = pose.bones[0].x.abs().max(pose.bones[0].z.abs());
        assert!(over > 0.8, "the body landed on its feet: {:?}", pose.bones[0]);
    }

    /// A bot is a body like the player's: given the same keys from the same
    /// place, the two end up in the same spot. This is the claim the whole
    /// design rests on, so it is worth a test that would notice if a bot
    /// ever started moving itself.
    #[test]
    fn a_bot_moves_exactly_as_the_player_does() {
        let (lib, _) = Library::load(&lur_world::library::data_root());
        let store = floor();
        let mut def = with_bots();
        def.bots.truncate(1);
        let mut sh = Shooter::repeatable(&lib, &def, (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 5);
        let start = sh.bots[0].pos();
        let mut mine = Player::new(start, 0.0);
        mine.arena = true;
        mine.air_jumps = 3;
        let keys = MoveInput {
            forward: true,
            jump: true,
            ..Default::default()
        };
        sh.bots[0].pilot.mv = keys;
        sh.bots[0].pilot.yaw = 0.0;
        for _ in 0..120 {
            mine.walk(&keys, &store, (0.0, glam::Vec2::ZERO), false, STEP);
            // The bot's body only, with the brain left out of it.
            let b = &mut sh.bots[0];
            b.body.yaw = b.pilot.yaw;
            b.body.walk(&keys, &store, (0.0, glam::Vec2::ZERO), false, STEP);
        }
        let d = sh.bots[0].pos().distance(mine.pos);
        assert!(d < 1e-3, "the bot ended {d} m from where the player did");
    }

    /// `Shooter::repeatable` means it. Every measurement this engine makes of
    /// a match -- the tournament, the weapon bench, a headless report -- is a
    /// difference between two runs, and all of them were quietly reading
    /// spawn luck instead, because `Shooter::new` draws its spawn points off
    /// the system clock. Thirty seconds of the same two bots, twice, has to
    /// come out in the same place.
    #[test]
    fn a_measured_match_repeats() {
        let (lib, errs) = Library::load(&lur_world::library::data_root());
        assert!(errs.is_empty(), "{errs:#?}");
        let store = floor();
        let def = with_bots();
        let home = (Vec3::new(0.0, 2.0, 0.0), 0.0);
        let play = || {
            let mut sh = Shooter::repeatable(&lib, &def, home, &store, 23);
            let mut player = Player::new(home.0, home.1);
            run(&mut sh, &mut player, &store, 1800, |_, _| {});
            let ends: Vec<Vec3> = sh.bots.iter().map(|b| b.pos()).collect();
            let hurt: Vec<f32> = sh.bots.iter().map(|b| b.fighter.score.dealt).collect();
            (ends, hurt)
        };
        let (a_ends, a_hurt) = play();
        let (b_ends, b_hurt) = play();
        assert_eq!(a_ends, b_ends, "the bots ended somewhere else the second time");
        assert_eq!(a_hurt, b_hurt, "the same match dealt {a_hurt:?} and then {b_hurt:?}");
        // And something happened, or this would pass on two empty matches.
        assert!(a_hurt.iter().sum::<f32>() > 0.0, "thirty seconds and no damage at all");
    }

    /// A benched player is not in the match: nothing shoots them and nothing
    /// they are hit by scores. The tournament needs it, because a body
    /// standing at the spawn for a whole round is a free kill.
    #[test]
    fn a_benched_player_is_not_a_target() {
        let (lib, errs) = Library::load(&lur_world::library::data_root());
        assert!(errs.is_empty(), "{errs:#?}");
        let store = floor();
        let def = with_bots();
        let home = (Vec3::new(0.0, 2.0, 0.0), 0.0);
        let mut sh = Shooter::repeatable(&lib, &def, home, &store, 23);
        sh.bench_player();
        let mut player = Player::new(home.0, home.1);
        run(&mut sh, &mut player, &store, 1800, |_, _| {});
        assert_eq!(sh.me.health, sh.me.full_health, "the benched player was hurt");
        assert_eq!(sh.me.score.deaths, 0, "the benched player died");
        let frags: u32 = sh.bots.iter().map(|b| b.fighter.score.kills).sum();
        let dealt: f32 = sh.bots.iter().map(|b| b.fighter.score.dealt).sum();
        // The bots fought each other, so the match ran; they just cannot
        // have been scoring off the statue, which is what the two
        // assertions above say. This one is only a bound on two bots
        // trading on an open floor with nothing to hide behind. It was 2
        // when a body walked at 5 m/s with one jump; on the arena's pace,
        // with three jumps and a dodge, they close and trade faster.
        assert!(dealt > 0.0, "thirty seconds and no damage at all");
        assert!(frags <= 6, "{frags} kills between two bots in thirty seconds");
    }

    /// Two sides of one bot and the player: the bots are team 0, the player
    /// team 1, by the launch screen's choice.
    pub(crate) fn teams_of_two() -> ShooterDef {
        let mut r = with_bots();
        r.teams = true;
        r.player_team = Some(1);
        r
    }

    #[test]
    fn a_team_match_deals_the_sides_and_paints_them() {
        let (lib, _) = Library::load(&lur_world::library::data_root());
        let store = floor();
        let sh = Shooter::repeatable(&lib, &teams_of_two(), (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 5);
        assert_eq!(sh.sides(), vec![Some(1), Some(0), Some(0)]);
        assert_eq!(sh.bots[0].tint.map(|c| (c * 10.0) as i32)[2], (teams::tint(0, 0)[2] * 10.0) as i32);
        assert_eq!(sh.round.goal(), round::Goal::TeamKills);
        let dm = Shooter::repeatable(&lib, &with_bots(), (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 5);
        assert_eq!(dm.sides(), vec![None, None, None], "a deathmatch grew sides");
    }

    /// A teammate's rocket lifts and does not hurt, and a teammate killed by
    /// one (friendly fire on) is nobody's kill.
    #[test]
    fn a_teammates_blow_pushes_and_scores_nothing() {
        let (lib, _) = Library::load(&lur_world::library::data_root());
        let store = floor();
        let mut sh = Shooter::repeatable(&lib, &teams_of_two(), (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 5);
        let mut player = Player::new(Vec3::new(0.0, 2.0, 0.0), 0.0);
        let blow = |who, by, damage, risky| crate::combat::Hit {
            who,
            by,
            damage,
            push: Vec3::Y * 6.0,
            fling: Vec3::ZERO,
            head: false,
            blast: risky,
            risky,
            look: None,
        };
        sh.combat.land(blow(2, 1, 60.0, false));
        sh.arena.settle(&mut *sh.rules, &mut player);
        assert_eq!(sh.bots[1].fighter.health, 100.0, "a teammate's round hurt");
        assert!(sh.bots[1].body.body.vel.y > 5.0, "a teammate's blow did not push");
        assert_eq!(sh.bots[0].fighter.score.hits, 0, "a blow on a teammate was counted as a hit");
        // A teammate's rocket, which could as well have hurt its firer,
        // lands in full.
        sh.combat.land(blow(2, 1, 20.0, true));
        sh.arena.settle(&mut *sh.rules, &mut player);
        assert!((sh.bots[1].fighter.health - 80.0).abs() < 0.01, "a teammate's rocket did {}", 100.0 - sh.bots[1].fighter.health);
        // An enemy's lands in full.
        sh.combat.land(blow(2, 0, 30.0, false));
        sh.arena.settle(&mut *sh.rules, &mut player);
        assert!(sh.bots[1].fighter.health < 100.0, "the other side's rocket did nothing");
        // With friendly fire on, a teammate can kill, and nobody scores.
        sh.def.friendly_fire = 1.0;
        sh.combat.land(blow(2, 1, 500.0, false));
        sh.arena.settle(&mut *sh.rules, &mut player);
        assert!(!sh.bots[1].fighter.alive());
        assert_eq!(sh.bots[0].fighter.score.kills, 0, "a team kill scored");
    }

    /// Two bots on one side never fight each other: half a minute together
    /// on an open floor and neither lands a round on the other.
    #[test]
    fn teammates_do_not_fight() {
        let (lib, _) = Library::load(&lur_world::library::data_root());
        let store = floor();
        let mut sh = Shooter::repeatable(&lib, &teams_of_two(), (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 9);
        sh.bench_player();
        let mut player = Player::new(Vec3::new(0.0, 2.0, 0.0), 0.0);
        run(&mut sh, &mut player, &store, 60 * 30, |_, _| {});
        let dealt: f32 = sh.bots.iter().map(|b| b.fighter.score.dealt).sum();
        let shots: u32 = sh.bots.iter().map(|b| b.fighter.score.shots).sum();
        assert_eq!(shots, 0, "teammates fired {shots} rounds with nobody else about");
        assert_eq!(dealt, 0.0);
    }

    /// Capture the flag on the test floor: cyan's stand at x = -20, magenta's
    /// at x = +20, the player on magenta and no bots.
    pub(crate) fn ctf_alone() -> ShooterDef {
        let mut r = rules();
        r.player_team = Some(1);
        r.ctf = Some(crate::world::fields::CtfDef {
            flags: vec![
                crate::world::fields::FlagDef { team: 0, at: [-12.0, 0.0], up: None },
                crate::world::fields::FlagDef { team: 1, at: [12.0, 0.0], up: None },
            ],
            captures: 2,
            time_s: 0.0,
            return_s: 25.0,
            need_home: true,
            carrier_pace: 1.0,
        });
        r
    }

    /// The player walks onto cyan's stand, is told so, carries the flag home
    /// and scores; a second capture wins the match.
    #[test]
    fn the_player_takes_the_flag_home_and_scores() {
        let (lib, _) = Library::load(&lur_world::library::data_root());
        let store = floor();
        let mut sh = Shooter::repeatable(&lib, &ctf_alone(), (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 4);
        sh.pin();
        let mut player = Player::new(Vec3::new(0.0, 2.0, 0.0), 0.0);
        run(&mut sh, &mut player, &store, 30, |_, _| {});
        assert_eq!(sh.ctf().expect("a capture-the-flag match").flags.flags.len(), 2, "the flags were never placed");
        assert!(sh.ctf().expect("a capture-the-flag match").flags.flags.iter().all(|f| f.placed), "a stand never found its floor");
        assert_eq!(sh.round.goal(), round::Goal::Captures);
        for k in 0..2 {
            player.pos = Vec3::new(-12.0, 2.0, 0.0);
            run(&mut sh, &mut player, &store, 2, |_, _| {});
            assert_eq!(sh.ctf().expect("a capture-the-flag match").flags.carried_by(0), Some(0), "standing on cyan's stand did not take its flag");
            let told = sh.moments(0);
            assert!(
                told.iter().any(|m| matches!(m, crate::juice::Moment::Arena(crate::juice::ArenaMoment::Flag { text, .. }) if text == "YOU HAVE THE ENEMY FLAG")),
                "no alert: {told:?}"
            );
            player.pos = Vec3::new(12.0, 2.0, 0.0);
            run(&mut sh, &mut player, &store, 2, |_, _| {});
            assert_eq!(sh.captures(), [0, k + 1]);
        }
        assert_eq!(sh.me.score.caps, 2);
        assert!(sh.round.frozen() && sh.round.winning_side() == Some(1), "two captures of two did not win it");
    }

    /// A carrier who dies drops the flag where they fell.
    #[test]
    fn a_carrier_who_dies_drops_the_flag() {
        let (lib, _) = Library::load(&lur_world::library::data_root());
        let store = floor();
        let mut sh = Shooter::repeatable(&lib, &ctf_alone(), (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 4);
        sh.pin();
        let mut player = Player::new(Vec3::new(0.0, 2.0, 0.0), 0.0);
        run(&mut sh, &mut player, &store, 30, |_, _| {});
        player.pos = Vec3::new(-12.0, 2.0, 0.0);
        run(&mut sh, &mut player, &store, 2, |_, _| {});
        player.pos = Vec3::new(-5.0, 2.0, 0.0);
        run(&mut sh, &mut player, &store, 2, |_, _| {});
        sh.combat.land(crate::combat::Hit {
            who: 0,
            by: 0,
            damage: 500.0,
            push: Vec3::ZERO,
            fling: Vec3::ZERO,
            head: false,
            blast: false,
            risky: false,
            look: None,
        });
        run(&mut sh, &mut player, &store, 2, |_, _| {});
        match sh.ctf().expect("a capture-the-flag match").flags.of(0).map(|f| f.state) {
            Some(flag::State::Dropped { at, .. }) => assert!((at.x + 5.0).abs() < 0.5, "dropped at {at}"),
            other => panic!("the flag is {other:?}, not on the floor"),
        }
    }

    /// Carrying the flag, the player sees the alert, a border round the
    /// screen and a mark on the way home, and all of it stays on the screen.
    #[test]
    fn carrying_the_flag_is_on_the_hud() {
        let (lib, _) = Library::load(&lur_world::library::data_root());
        let store = floor();
        let mut sh = Shooter::repeatable(&lib, &ctf_alone(), (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 4);
        sh.pin();
        let mut player = Player::new(Vec3::new(0.0, 2.0, 0.0), 0.0);
        run(&mut sh, &mut player, &store, 30, |_, _| {});
        let (w, h) = (1600.0, 900.0);
        let mut before = Hud::default();
        hud::draw(&sh.seen(0), &mut before, &Default::default(), w, h, 2.0);
        player.pos = Vec3::new(-12.0, 2.0, 0.0);
        run(&mut sh, &mut player, &store, 2, |_, _| {});
        let mut during = Hud::default();
        hud::draw(&sh.seen(0), &mut during, &Default::default(), w, h, 2.0);
        let border = |hd: &Hud| hd.items.iter().any(|it| it.rect[2] >= w - 1.0 && it.rect[3] < 20.0);
        assert!(!border(&before) && border(&during), "no border while carrying the flag");
        let alert = |m: &crate::juice::Moment| matches!(m, crate::juice::Moment::Arena(crate::juice::ArenaMoment::Flag { .. }));
        assert!(sh.moments(0).iter().any(alert), "the flag was taken and nothing was said of it");
        let marks = sh.marks(0, &player);
        assert!(marks.iter().any(|m| m.label.starts_with("HOME")), "no way home marked: {marks:?}");
        for it in &during.items {
            let [x, y, iw, ih] = it.rect;
            assert!(x >= -1.0 && y >= -1.0 && x + iw <= w + 1.0 && y + ih <= h + 1.0, "drawn off the screen: {:?}", it.rect);
        }
    }

    /// Capture the flag on the test floor with bots on both sides, the
    /// player on cyan and benched. The graph is a line of nodes along x with
    /// the stands at its ends.
    fn ctf_with(cyan: usize, magenta: usize) -> ShooterDef {
        let mut r = with_bots();
        r.player_team = Some(0);
        r.nav.nodes = (0..7)
            .map(|i| NavNode {
                at: [i as f32 * 4.0 - 12.0, 0.0],
                up: 0.0,
                cover: 0.0,
                poi: None,
            })
            .collect();
        r.nav.links = (0..6)
            .map(|i| NavLink {
                a: i,
                b: i + 1,
                reach: "walk".into(),
                cost: 0.0,
                platform: None,
                portal: None,
            })
            .collect();
        r.spawns = vec![
            SpawnPoint {
                at: [-13.0, 3.0],
                bearing: 90.0,
                ceiling: None,
                team: Some(0),
            },
            SpawnPoint {
                at: [-13.0, -3.0],
                bearing: 90.0,
                ceiling: None,
                team: Some(0),
            },
            SpawnPoint {
                at: [13.0, 3.0],
                bearing: 270.0,
                ceiling: None,
                team: Some(1),
            },
            SpawnPoint {
                at: [13.0, -3.0],
                bearing: 270.0,
                ceiling: None,
                team: Some(1),
            },
        ];
        let bot = |k: usize, team: u8| BotDef {
            name: format!("b{k}"),
            skill: "average".into(),
            colour: None,
            bold: 0.0,
            steady: 0.0,
            without: Vec::new(),
            with: Vec::new(),
            tune: Default::default(),
            team: Some(team),
        };
        r.bots = (0..cyan).map(|k| bot(k, 0)).chain((0..magenta).map(|k| bot(cyan + k, 1))).collect();
        r.ctf = Some(crate::world::fields::CtfDef {
            flags: vec![
                crate::world::fields::FlagDef { team: 0, at: [-12.0, 0.0], up: None },
                crate::world::fields::FlagDef { team: 1, at: [12.0, 0.0], up: None },
            ],
            captures: 0,
            time_s: 0.0,
            return_s: 25.0,
            need_home: true,
            carrier_pace: 1.0,
        });
        r
    }

    /// A lone magenta bot with nobody to stop it is sent for cyan's flag,
    /// takes it, carries it home and scores, and the team brain is what
    /// sent it: it is on a job the whole way.
    #[test]
    fn a_bot_alone_takes_the_flag_home() {
        let (lib, _) = Library::load(&lur_world::library::data_root());
        let store = floor();
        let mut sh = Shooter::repeatable(&lib, &ctf_with(0, 1), (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 21);
        sh.bench_player();
        let mut player = Player::new(Vec3::new(0.0, 2.0, 40.0), 0.0);
        let mut jobs = std::collections::BTreeSet::new();
        for _ in 0..40 {
            run(&mut sh, &mut player, &store, 60, |_, _| {});
            jobs.insert(sh.bots[0].brain.doing());
            if sh.captures()[1] > 0 {
                break;
            }
        }
        assert!(
            sh.captures()[1] > 0,
            "forty seconds alone and no capture; jobs seen {jobs:?}, flags {:?}",
            sh.ctf().expect("a capture-the-flag match").flags.flags.iter().map(|f| f.state).collect::<Vec<_>>()
        );
        assert!(jobs.contains("attack") && jobs.contains("carry"), "it was never given the jobs: {jobs:?}");
    }

    /// With a flag taken, a defender does not stand at its post: it goes
    /// after the thief.
    #[test]
    fn a_taken_flag_sends_the_side_after_it() {
        let (lib, _) = Library::load(&lur_world::library::data_root());
        let store = floor();
        let mut sh = Shooter::repeatable(&lib, &ctf_with(2, 0), (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 22);
        sh.bench_player();
        sh.me.team = Some(1);
        let mut player = Player::new(Vec3::new(0.0, 2.0, 40.0), 0.0);
        run(&mut sh, &mut player, &store, 60, |_, _| {});
        // The player, on magenta for this, walks off with cyan's flag.
        sh.bench = false;
        player.pos = Vec3::new(-12.0, 2.0, 0.0);
        run(&mut sh, &mut player, &store, 2, |_, _| {});
        assert_eq!(sh.ctf().expect("a capture-the-flag match").flags.carried_by(0), Some(0));
        player.pos = Vec3::new(4.0, 2.0, 10.0);
        run(&mut sh, &mut player, &store, 30, |_, _| {});
        let roles: Vec<_> = (0..2).filter_map(|i| sh.orders[i].map(|o| o.role)).collect();
        assert!(roles.contains(&brain::Role::Retrieve), "nobody went after the flag: {roles:?}");
    }

    /// A bot told to hold a post near home gets there and, once it has been
    /// there a while, stays round it.
    #[test]
    fn a_defender_holds_its_post() {
        let (lib, _) = Library::load(&lur_world::library::data_root());
        let store = floor();
        let mut sh = Shooter::repeatable(&lib, &ctf_with(3, 0), (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 23);
        sh.bench_player();
        // Jobs for life, so the defence does not change hands at every
        // capture: what is under test is the defending, not the planning.
        sh.coach(0, brain::team::Coach::Fixed);
        let mut player = Player::new(Vec3::new(0.0, 2.0, 40.0), 0.0);
        let mut on = [0.0f32; 3];
        let (mut checked, mut far) = (0, 0.0f32);
        for _ in 0..60 * 30 {
            run(&mut sh, &mut player, &store, 1, |_, _| {});
            for i in 0..3 {
                match sh.orders[i] {
                    Some(brain::Order {
                        role: brain::Role::Defend,
                        goal: brain::Goal::Hold { post, .. },
                        ..
                    }) => {
                        on[i] += 1.0 / 60.0;
                        if on[i] > 4.0 {
                            let p = sh.bots[i].pos();
                            far = far.max(Vec3::new(p.x - post.x, 0.0, p.z - post.z).length());
                            checked += 1;
                        }
                    }
                    _ => on[i] = 0.0,
                }
            }
        }
        assert!(checked > 60, "nobody held a post for long enough to check: {checked} steps; orders {:?}", sh.orders);
        assert!(far < 6.0, "a defender wandered {far:.1} m from its post");
    }

    /// A capture-the-flag match with a clock ends on it, a level one as a
    /// draw. The clock was once never wound, and a timed match played on.
    #[test]
    fn a_timed_match_ends_on_the_clock() {
        let (lib, _) = Library::load(&lur_world::library::data_root());
        let store = floor();
        let mut def = ctf_alone();
        if let Some(c) = def.ctf.as_mut() {
            c.time_s = 1.0;
        }
        let mut sh = Shooter::repeatable(&lib, &def, (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 4);
        sh.pin();
        let mut player = Player::new(Vec3::new(0.0, 2.0, 0.0), 0.0);
        run(&mut sh, &mut player, &store, 50, |_, _| {});
        assert!(!sh.round.frozen(), "it ended early");
        run(&mut sh, &mut player, &store, 20, |_, _| {});
        assert!(sh.round.frozen(), "a minute's clock ran out and the match played on");
        assert_eq!(sh.round.winning_side(), None, "nobody scored and somebody won");
    }
}
