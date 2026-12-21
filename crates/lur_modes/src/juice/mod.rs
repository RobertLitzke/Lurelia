//! The juice layer: announcements, effects and feedback over the games,
//! which the player can turn off without changing how anything plays
//! (docs/JUICE.md).
//!
//! What goes in is a game's `Moment`s (something happened) and `Feel` (how
//! things are now). A `Director` for each way of playing turns them into
//! `Play`s: a recipe from `library/juice/`, how strongly, in what colour,
//! and the words. `Juice` runs those, and the game asks it for the camera,
//! the screen, the HUD and the rumble.
//!
//! Nothing here is handed the game, the world or its random numbers, so a
//! race or a match is the same with it on or off.

mod announce;
mod arena;
mod fight;
mod lettering;
mod moment;
mod race;
mod settings;
mod zombies;

pub use announce::Say;
pub use lettering::StyleDef;
pub use moment::{ArenaMoment, Feel, FightMoment, Kill, Moment, Moments, Outcome, RaceMoment, Reveal, Rival, Start, ZombieMoment};
pub use crate::world::drawn::ScreenFx;
use crate::defs::recipe;
pub use recipe::{RecipeDef, Slot};
pub use settings::{Channel, Context, Mix, Settings};

use lur_ui::hud::Hud;
use crate::rig::Camera;
use crate::world::noise::smoothstep;
use announce::Announcer;
use glam::{Mat4, Quat, Vec3};
use lettering::{Lettering, When, Words};
use recipe::SLOTS;

/// One effect to play.
#[derive(Clone, Debug)]
pub struct Play {
    pub recipe: &'static str,
    /// How strongly: 1 as the recipe is written.
    pub amount: f32,
    /// A colour in place of the recipe's, as the HUD takes one.
    pub ink: Option<[f32; 3]>,
    /// Where it came from.
    pub at: Option<Vec3>,
    /// Which way it goes, -1 or 1: which way the view rolls, and whether a
    /// HUD part slides in from above or below.
    pub side: f32,
    /// Its sound's pitch against the recipe's.
    pub pitch: f32,
    pub say: Option<Say>,
    /// A sound of the game's own in place of the recipe's chime, at the
    /// recipe's gain: a boost's kick by its source. The recipe's chime
    /// stays for older builds, whose `Chime` has no such name.
    pub noise: Option<crate::noises::Kind>,
}

impl Play {
    pub fn of(recipe: &'static str) -> Play {
        Play { recipe, amount: 1.0, ink: None, at: None, side: 1.0, pitch: 1.0, say: None, noise: None }
    }
}

/// The drift on the camera (`Juice::camera`): the shake at the top tier,
/// and how far the eye slides to the outside of the turn, metres, with how
/// fast it eases there and back, a second. Small: the chase must stay
/// readable.
const DRIFT_SHAKE: f32 = 0.035;
const DRIFT_SLIDE_M: f32 = 0.28;
const DRIFT_SLIDE_RATE: f32 = 2.5;
/// The pad rumble a drift builds to at the top tier.
const DRIFT_RUMBLE: f32 = 0.12;
/// The slipstream's wind (`Juice::step`): how loud at full charge, how far
/// its pitch rises, and its two held voices' keys.
const WIND_GAIN: f32 = 0.32;
const WIND_RISE: f32 = 0.35;
const WIND_KEY: u32 = 3100;

/// Decides what a game's moments and feel look like. One per way of playing.
trait Director: Send {
    fn moment(&mut self, m: &Moment, out: &mut Vec<Play>);
    fn feel(&mut self, f: &Feel, dt: f32, out: &mut Vec<Play>);
}

/// Words the player can do without, about `key`.
fn extra(text: impl Into<String>, sub: impl Into<String>, key: &'static str) -> Option<Say> {
    Some(Say { text: text.into(), sub: sub.into(), key, needed: false })
}

/// Words they need.
fn needed(text: impl Into<String>, sub: impl Into<String>, key: &'static str) -> Option<Say> {
    Some(Say { text: text.into(), sub: sub.into(), key, needed: true })
}

/// Exploring: the eased speed effects and nothing else. Flight is meant to
/// be smooth, so nothing is ever set off there.
struct Explore;

impl Director for Explore {
    fn moment(&mut self, _m: &Moment, _out: &mut Vec<Play>) {}
    fn feel(&mut self, _f: &Feel, _dt: f32, _out: &mut Vec<Play>) {}
}

/// What juice knows about one way of playing. A new game adds a `Context`,
/// a director and a row here; its switch is a field of `Settings`.
pub(super) struct Way {
    context: Context,
    /// Its name on the settings page.
    pub(super) title: &'static str,
    /// The lettering style its own numbers wear (`Pops::words`), and the
    /// one a results screen's headline wears (`Pops::headline`).
    numbers: Option<&'static str>,
    headline: Option<&'static str>,
    /// Whether a slow-motion recipe not marked for the race plays here.
    slows: bool,
    director: fn() -> Box<dyn Director>,
}

const WAYS: [Way; 4] = [
    Way { context: Context::Arena, title: "ARENA", numbers: Some("arena"), headline: Some("arena_win"), slows: true, director: || Box::<arena::Arena>::default() },
    Way { context: Context::Race, title: "RACING", numbers: Some("race"), headline: Some("race_gold"), slows: false, director: || Box::<race::Race>::default() },
    Way { context: Context::Zombies, title: "ZOMBIES", numbers: Some("horror"), headline: Some("horror"), slows: true, director: || Box::<zombies::Zombies>::default() },
    Way { context: Context::Explore, title: "EXPLORING", numbers: None, headline: None, slows: false, director: || Box::new(Explore) },
];

/// The row for `c`. `every_context_has_a_row` (tests.rs) keeps the table whole.
pub(super) fn way(c: Context) -> &'static Way {
    WAYS.iter().find(|w| w.context == c).unwrap_or(&WAYS[WAYS.len() - 1])
}

fn director(c: Context) -> Box<dyn Director> {
    (way(c).director)()
}

/// Effects playing at once; past this the oldest goes.
const LIVE: usize = 24;
/// The most the effects together may do, however many are playing: the
/// field of view's share either way, the roll in degrees, the shake, the
/// fringes and the edge colour.
const FOV_MOST: [f32; 2] = [-0.08, 0.14];
const ROLL_MOST: f32 = 2.5;
const SHAKE_MOST: f32 = 0.3;
const FRINGE_MOST: f32 = 1.0;
/// The most the eye drops for the recipes' `dip` together, metres.
const DIP_MOST: f32 = 0.3;
const TINT_MOST: f32 = 0.6;
/// Edge flashes start at least this far apart, so there are never more than
/// three in a second.
const FLASH_GAP: f32 = 0.34;

/// How a heavy footfall rocks the view at full strength (an elephant at
/// arm's length): metres the eye drops, and radians it rolls
/// (`Game::feel_steps`). Kept small on purpose: it should be felt more than
/// seen. And how fast it settles, per second.
const THUMP_M: f32 = 0.012;
const THUMP_ROLL: f32 = 0.0022;
const THUMP_FADE: f32 = 16.0;

/// One recipe playing.
#[derive(Clone, Debug)]
struct Live {
    def: usize,
    age: f32,
    amount: f32,
    ink: [f32; 3],
    at: Option<Vec3>,
    side: f32,
}

/// The colour at the screen's edges now.
#[derive(Clone, Copy, Debug)]
struct Flash {
    age: f32,
    secs: f32,
    attack: f32,
    alpha: f32,
    ink: [f32; 3],
    toward: Option<Vec3>,
    sweep: bool,
}

/// The damage done to one fighter lately, shown where it landed.
#[derive(Clone, Copy, Debug)]
struct Number {
    who: usize,
    at: Vec3,
    /// How fast what was hit was going, so the number keeps up with a kart.
    vel: Vec3,
    total: f32,
    age: f32,
    head: bool,
}

/// Hull points in one race hit that make its number red.
const RACE_BIG: f32 = 20.0;

/// Numbers up at once, and how long each stays after its last hit.
const NUMBERS: usize = 12;
const NUMBER_S: f32 = 0.9;

/// How long a slowed world takes to come back up to speed, seconds.
const SLOW_OUT_S: f32 = 0.35;
/// How much quieter somewhere safe is.
const SAFE_HUSH: f32 = 0.2;

/// Rises over `attack` seconds, then falls away to nothing at `secs`.
fn envelope(age: f32, attack: f32, secs: f32) -> f32 {
    if age < attack {
        return age / attack.max(1e-3);
    }
    let left = 1.0 - ((age - attack) / (secs - attack).max(1e-3)).clamp(0.0, 1.0);
    left * left
}

/// A part of the HUD as an effect has it now: its size against its own, how
/// far down it is from its place in HUD units, and a colour over its own by
/// the fourth number's share.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pop {
    pub scale: f32,
    pub slide: f32,
    pub ink: [f32; 4],
}

impl Pop {
    /// `c` with the effect's colour over it.
    pub fn over(&self, c: [f32; 4]) -> [f32; 4] {
        let k = self.ink[3];
        [c[0] + (self.ink[0] - c[0]) * k, c[1] + (self.ink[1] - c[1]) * k, c[2] + (self.ink[2] - c[2]) * k, c[3]]
    }
}

/// What an activity's HUD asks as it draws itself (`Activity::hud`).
#[derive(Clone, Copy, Debug)]
pub struct Pops {
    slots: [Pop; SLOTS],
    /// Whether lists may come in line by line and numbers count up.
    pub reveal: bool,
    /// A decided match is being let run on, slowed: its board waits.
    pub running_on: bool,
    /// How `words` are lettered; None for the HUD's own type.
    look: Option<Lettering>,
    /// How a results screen's headline is lettered (`headline`).
    head: Option<Lettering>,
}

impl Default for Pops {
    fn default() -> Self {
        Pops { slots: [Pop { scale: 1.0, slide: 0.0, ink: [0.0; 4] }; SLOTS], reveal: false, running_on: false, look: None, head: None }
    }
}

impl Pops {
    /// Pops with lists revealed line by line and nothing lettered: for a
    /// results screen's tests.
    pub fn revealing() -> Pops {
        Pops { reveal: true, ..Pops::default() }
    }

    pub fn at(&self, s: Slot) -> Pop {
        self.slots[s as usize]
    }

    /// How wide `words` draws `text`.
    pub fn width(&self, text: &str, size: f32) -> f32 {
        self.look.map_or_else(|| Hud::text_width(text, size), |l| l.measure(size, text))
    }

    /// How wide `headline` draws `text`.
    pub fn headline_width(&self, text: &str, size: f32) -> f32 {
        self.head.map_or_else(|| Hud::text_width(text, size), |l| l.measure(size, text))
    }

    /// The lettering a headline wears: the loudest, unless it is to be in
    /// one colour (a side's), which the numbers' style takes and a rainbow
    /// would not.
    fn head_look(&self, ink: Option<[f32; 3]>) -> Option<Lettering> {
        if ink.is_some() {
            self.look.or(self.head)
        } else {
            self.head
        }
    }

    /// How wide `headline` draws `text` in `ink`.
    pub fn headline_width_in(&self, text: &str, size: f32, ink: Option<[f32; 3]>) -> f32 {
        self.head_look(ink).map_or_else(|| Hud::text_width(text, size), |l| l.measure(size, text))
    }

    /// A results screen's headline (the winner's name), top left at (x, y):
    /// in the game's loudest lettering with announcements on, its letters
    /// coming in from `age` 0 and moving after, and a plain label without.
    #[allow(clippy::too_many_arguments)] // as `words`, and its age
    pub fn headline(&self, hud: &mut Hud, x: f32, y: f32, size: f32, ink: Option<[f32; 3]>, plain: [f32; 4], age: f32, text: &str) {
        match &self.head_look(ink) {
            Some(l) => l.draw(hud, x, y + 6.4 * size, size, ink, 1.0, When { age, left: 100.0, out_s: 1.0, motion: 1.0 }, text),
            None => {
                hud.label(x, y, size, plain, text);
            }
        }
    }

    /// The same set in the numbers' lettering, its letters coming in from
    /// `age` 0: a row or a line arriving on a results screen.
    #[allow(clippy::too_many_arguments)] // as `words`, and its age
    pub fn words_in(&self, hud: &mut Hud, x: f32, y: f32, size: f32, ink: Option<[f32; 3]>, plain: [f32; 4], age: f32, text: &str) {
        match &self.look {
            Some(l) => l.draw(hud, x, y + 6.4 * size, size, ink, plain[3], When { age, left: 100.0, out_s: 1.0, motion: 0.3 }, text),
            None => {
                hud.label(x, y, size, plain, text);
            }
        }
    }

    /// A few words or a number of the activity's own HUD with its top left
    /// at (x, y), as `Hud::label` takes it: lettered in the game's style in
    /// `ink` if given with announcements on, and a label in `plain` without.
    #[allow(clippy::too_many_arguments)] // as Hud::label, with two colours
    pub fn words(&self, hud: &mut Hud, x: f32, y: f32, size: f32, ink: Option<[f32; 3]>, plain: [f32; 4], text: &str) {
        match &self.look {
            Some(l) => l.draw(hud, x, y + 6.4 * size, size, ink, 1.0, When::STILL, text),
            None => {
                hud.label(x, y, size, plain, text);
            }
        }
    }
}

pub struct Juice {
    defs: Vec<RecipeDef>,
    styles: Vec<StyleDef>,
    /// The library the recipes came from, so a new world's are picked up.
    lib_tag: usize,
    context: Context,
    director: Box<dyn Director>,
    words: Announcer,
    live: Vec<Live>,
    flash: Option<Flash>,
    /// The strongest flash held back by `FLASH_GAP`, and seconds since the
    /// last one began.
    held: Option<Flash>,
    since_flash: f32,
    feel: Feel,
    /// The speed effects, eased after `feel`; the field of view as it was
    /// last step too, for drawing between steps. None before the first step.
    fov: Option<f32>,
    prev_fov: f32,
    blur: f32,
    streaks: f32,
    t: f32,
    /// The last heavy footfall: how hard, and how long ago.
    thump: (f32, f32),
    rumble: f32,
    numbers: Vec<Number>,
    /// The danger, the safety and the hold on the player, eased.
    danger: f32,
    safe: f32,
    grip: f32,
    /// The slowing under way: the world's speed, and real seconds left.
    slow: Option<(f32, f32)>,
    /// How far the eye has slid to the outside of a drift, metres to the
    /// right, now and last step.
    slide: f32,
    prev_slide: f32,
}

impl Default for Juice {
    fn default() -> Self {
        Juice {
            defs: Vec::new(),
            styles: Vec::new(),
            lib_tag: 0,
            context: Context::default(),
            director: director(Context::default()),
            words: Announcer::default(),
            live: Vec::new(),
            flash: None,
            held: None,
            since_flash: FLASH_GAP,
            feel: Feel::default(),
            fov: None,
            prev_fov: 1.0,
            blur: 0.0,
            streaks: 0.0,
            t: 0.0,
            thump: (0.0, 9.0),
            rumble: 0.0,
            numbers: Vec::new(),
            danger: 0.0,
            safe: 0.0,
            grip: 0.0,
            slow: None,
            slide: 0.0,
            prev_slide: 0.0,
        }
    }
}

impl Juice {
    /// Take the recipes from a library, unless they are already its.
    pub fn use_library(&mut self, lib: &crate::library::Library) {
        let tag = lib as *const _ as usize;
        if tag != self.lib_tag {
            self.lib_tag = tag;
            self.defs = lib.juice.to_vec();
            self.styles = lib.lettering.to_vec();
            self.live.clear();
        }
    }

    pub fn context(&self) -> Context {
        self.context
    }

    /// Follow the game to another way of playing, dropping what was up.
    pub fn enter(&mut self, c: Context) {
        if c != self.context {
            self.context = c;
            self.reset();
        }
    }

    /// Drop every effect. The speed effects stay: they follow the body.
    fn reset(&mut self) {
        self.director = director(self.context);
        self.words = Announcer::default();
        self.live.clear();
        self.flash = None;
        self.held = None;
        self.thump = (0.0, 9.0);
        self.rumble = 0.0;
        self.numbers.clear();
        (self.danger, self.safe, self.grip) = (0.0, 0.0, 0.0);
        self.slow = None;
    }

    /// Show what the game reported.
    pub fn take(&mut self, moments: Vec<Moment>, mix: &Mix) {
        // `VG_JUICE_LOG=1` prints each one, with the juice clock: what a game
        // reports, seen from a headless run.
        let log = lur_base::knob::VG_JUICE_LOG.is_set();
        for m in moments {
            if log {
                eprintln!("juice {:7.2} {:?} {m:?}", self.t, self.context);
            }
            if m == Moment::Reset {
                self.reset();
            }
            if let (Moment::Fight(FightMoment::Hit { who, at, damage, head, .. }), true) = (&m, mix.numbers) {
                self.count(*who, *at, Vec3::ZERO, *damage, *head);
            }
            if let (Moment::Race(RaceMoment::Damaged { who, at, vel, points, .. }), true) = (&m, mix.numbers) {
                self.count(*who, *at, *vel, *points, *points >= RACE_BIG);
            }
            let mut out = Vec::new();
            self.director.moment(&m, &mut out);
            for p in out {
                self.play(p, mix);
            }
        }
    }

    /// Play recipe `name` on its own, with stand-in words and colour, for
    /// looking at (`--juice-demo`). False if there is no such recipe.
    pub fn demo(&mut self, name: &str, at: Vec3, mix: &Mix) -> bool {
        let Some(i) = self.defs.iter().position(|d| d.name == name) else { return false };
        let say = self.defs[i].say.is_some().then(|| Say {
            text: name.trim_start_matches("race_").replace('_', " ").to_uppercase(),
            sub: "1:23.4".into(),
            key: "demo",
            needed: false,
        });
        self.start(Some(i), Play { at: Some(at), say, ..Play::of("") }, mix);
        true
    }

    fn play(&mut self, p: Play, mix: &Mix) {
        // Words are shown even where the library has no such recipe.
        let i = self.defs.iter().position(|d| d.name == p.recipe);
        self.start(i, p, mix);
    }

    fn style(&self, name: &str) -> Option<Lettering> {
        self.styles.iter().find(|s| s.name == name).map(|s| s.look)
    }

    /// The style an activity's own numbers wear (`Pops::words`).
    fn numbers(&self) -> Option<Lettering> {
        self.style(way(self.context).numbers?)
    }

    fn start(&mut self, def: Option<usize>, p: Play, mix: &Mix) {
        let d = def.map(|i| &self.defs[i]);
        let ink = p.ink.unwrap_or_else(|| d.map_or([1.0; 3], |d| d.color.map(|c| c as f32 / 255.0)));
        if let Some(say) = p.say {
            let def = d.and_then(|d| d.say.clone()).unwrap_or_default();
            let look = self.style(&def.style);
            self.words.say(say, def, look, p.ink);
        }
        let (Some(d), Some(i)) = (d, def) else { return };
        if let Some(s) = d.sound.as_ref().filter(|_| mix.sound > 0.0) {
            let kind = p.noise.unwrap_or(crate::noises::Kind::Chime(s.chime));
            let mut n = crate::noises::Noise::ear(kind, s.gain * p.amount * mix.sound);
            n.pitch = s.pitch * p.pitch;
            crate::noises::emit(n);
        }
        self.rumble = self.rumble.max((d.rumble * p.amount * mix.rumble).min(1.0));
        if let Some(t) = &d.tint {
            let toward = p.at.filter(|_| t.toward);
            let f = Flash { age: 0.0, secs: t.secs, attack: t.attack, alpha: t.alpha * p.amount, ink, toward, sweep: t.sweep };
            if self.held.is_none_or(|h| f.alpha >= h.alpha) {
                self.held = Some(f);
            }
        }
        // Never in a race, where the rivals are still racing.
        // A photo finish is the exception: it slows every kart alike.
        let slows = |s: &&recipe::SlowDef| (mix.slow && way(self.context).slows) || (s.race && matches!(self.context, Context::Race) && mix.motion > 0.0);
        if let Some(s) = d.slow.as_ref().filter(slows) {
            self.slow = Some((s.scale.clamp(0.05, 1.0), s.secs));
        }
        if d.secs() > 0.0 {
            if self.live.len() >= LIVE {
                self.live.remove(0);
            }
            self.live.push(Live { def: i, age: 0.0, amount: p.amount, ink, at: p.at, side: p.side });
        }
    }

    /// One fixed step, after the game's own.
    pub fn step(&mut self, feel: Feel, mix: &Mix, dt: f32) {
        self.feel = feel;
        self.t += dt;
        self.thump.1 += dt;
        self.ease(dt);
        // A drift: the eye eases to the outside of the turn and back, and a
        // small rumble builds with the tier.
        self.prev_slide = self.slide;
        let want = if feel.on_foot { 0.0 } else { -feel.drift_dir * DRIFT_SLIDE_M * feel.drift.clamp(0.0, 1.0) };
        self.slide += (want - self.slide) * (1.0 - (-DRIFT_SLIDE_RATE * dt).exp());
        if feel.drift > 0.0 {
            self.rumble = self.rumble.max(DRIFT_RUMBLE * feel.drift.min(1.0) * mix.rumble);
        }
        // The slipstream's wind: the open rush gives way to the whistle as
        // it charges, both rising. Held while posted, so it stops when the
        // slipstream does.
        if feel.draft > 0.0 && mix.sound > 0.0 && self.context == Context::Race {
            let c = feel.draft.min(1.0);
            for (tight, gain) in [(false, 1.0 - 0.8 * c), (true, c)] {
                let mut n = crate::noises::Noise::ear(crate::noises::Kind::Wind(tight), WIND_GAIN * gain * mix.sound);
                n.key = WIND_KEY + u32::from(tight);
                n.pitch = 1.0 + WIND_RISE * c;
                crate::noises::emit(n);
            }
        }
        let mut out = Vec::new();
        self.director.feel(&feel, dt, &mut out);
        for p in out {
            self.play(p, mix);
        }
        self.words.step(dt, mix.announce);
        self.numbers.retain_mut(|n| {
            n.age += dt;
            n.age < NUMBER_S
        });
        let defs = &self.defs;
        self.live.retain_mut(|l| {
            l.age += dt;
            l.age < defs[l.def].secs()
        });
        if let Some(f) = &mut self.flash {
            f.age += dt;
            if f.age >= f.secs {
                self.flash = None;
            }
        }
        self.since_flash += dt;
        if self.since_flash >= FLASH_GAP {
            if let Some(f) = self.held.take() {
                self.flash = Some(f);
                self.since_flash = 0.0;
            }
        }
    }

    /// The speed effects: the field of view widens with speed, the rim
    /// blurs, and streaks run out from the middle. Flying close to anything
    /// adds to the rush, and so does a slipstream as it charges.
    fn ease(&mut self, dt: f32) {
        let f = &self.feel;
        let fov = 1.0 + 0.34 * smoothstep(7.0, 38.0, f.speed) + 0.08 * f.boost + 0.10 * f.close;
        let was = self.fov.unwrap_or(fov);
        self.prev_fov = was;
        self.fov = Some(was + (fov - was) * (1.0 - (-3.0 * dt).exp()));
        let blur = (smoothstep(12.0, 42.0, f.speed) + 0.35 * f.boost + 0.6 * f.close + 0.15 * f.draft).min(1.0) * if f.on_foot { 0.5 } else { 1.0 };
        self.blur += (blur - self.blur) * (1.0 - (-4.0 * dt).exp());
        // Streaks only when really moving, and never on foot, where nothing
        // is fast enough to earn them.
        let streaks = if f.on_foot { 0.0 } else { (smoothstep(13.0, 26.0, f.speed) + 0.3 * f.boost + 0.35 * f.draft).min(1.0) };
        self.streaks += (streaks - self.streaks) * (1.0 - (-3.0 * dt).exp());
        // Danger comes on quickly and is slow to leave, so the relief is felt.
        let rate = if f.danger > self.danger { 1.5 } else { 0.35 };
        self.danger += (f.danger - self.danger) * (1.0 - (-rate * dt).exp());
        self.safe += (f32::from(u8::from(f.safe)) - self.safe) * (1.0 - (-0.6 * dt).exp());
        // A hold closes in, and lets go at once.
        let held = (f.held as f32 / 3.0).min(1.0);
        let rate = if held > self.grip { 5.0 } else { 14.0 };
        self.grip += (held - self.grip) * (1.0 - (-rate * dt).exp());
    }

    /// Add a hit to its target's number, or start one.
    fn count(&mut self, who: usize, at: Vec3, vel: Vec3, damage: f32, head: bool) {
        if let Some(n) = self.numbers.iter_mut().find(|n| n.who == who) {
            let total = n.total + damage;
            *n = Number { who, at, vel, total, age: 0.0, head: n.head || head || (vel != Vec3::ZERO && total >= RACE_BIG) };
            return;
        }
        if self.numbers.len() >= NUMBERS {
            self.numbers.remove(0);
        }
        self.numbers.push(Number { who, at, vel, total: damage, age: 0.0, head });
    }

    /// How much of the world's time passes in `dt` real seconds.
    pub fn pass(&mut self, dt: f32) -> f32 {
        let Some((scale, left)) = &mut self.slow else { return dt };
        let k = 1.0 - (*left / SLOW_OUT_S).min(1.0);
        let out = dt * (*scale + (1.0 - *scale) * k);
        *left -= dt;
        if *left <= 0.0 {
            self.slow = None;
        }
        out
    }

    /// Whether the world is slowed, and so let run on past a match's end.
    pub fn slowing(&self) -> bool {
        self.slow.is_some()
    }

    /// How loud everything is against its own level.
    pub fn loudness(&self, mix: &Mix) -> f32 {
        let hush = self.sum(0.0, |d| d.hush.as_ref().map(|h| (h.depth, h.attack, h.secs)));
        1.0 - (hush + SAFE_HUSH * self.safe).clamp(0.0, 0.8) * mix.sound
    }

    /// A heavy footfall, `k` hard. The strongest recent one wins rather than
    /// adding up, so a herd going by is a steady tremor, not an earthquake.
    pub fn footfall(&mut self, k: f32) {
        let left = self.thump.0 * (-self.thump.1 * THUMP_FADE).exp();
        if k > left {
            self.thump = (k.min(2.5), 0.0);
        }
    }

    /// The hardest rumble asked for since last taken.
    pub fn take_rumble(&mut self) -> f32 {
        std::mem::take(&mut self.rumble)
    }

    /// Every live recipe's part picked by `part`, with how strong it is now.
    fn sum(&self, ahead: f32, part: impl Fn(&RecipeDef) -> Option<(f32, f32, f32)>) -> f32 {
        self.live
            .iter()
            .filter_map(|l| part(&self.defs[l.def]).map(|(v, attack, secs)| v * l.amount * envelope(l.age + ahead, attack, secs)))
            .sum()
    }

    /// Move `c`, the camera as the game has it, `ahead` seconds into the
    /// step (a share `alpha` of it). On foot it is only rolled, dropped and
    /// widened: shots go where the player looks, not where the camera does,
    /// so turning it would move the crosshair off them.
    pub fn camera(&self, c: &mut Camera, mix: &Mix, alpha: f32, ahead: f32) {
        let m = mix.motion;
        if m <= 0.0 {
            return;
        }
        let eased = self.fov.map_or(1.0, |f| self.prev_fov + (f - self.prev_fov) * alpha).max(1.0);
        let kick = self.sum(ahead, |d| d.view.as_ref().map(|v| (v.fov, v.attack, v.secs))).clamp(FOV_MOST[0], FOV_MOST[1]);
        c.fov_scale *= 1.0 + (eased - 1.0 + kick) * m;

        let right = c.fwd.cross(Vec3::Y).normalize_or(Vec3::X);
        // A drift's slide to the outside of the turn, between the steps.
        if !self.feel.on_foot {
            let slide = self.prev_slide + (self.slide - self.prev_slide) * alpha;
            c.eye += right * slide * m;
        }
        let drift = DRIFT_SHAKE * self.feel.drift.clamp(0.0, 1.0);
        let shake = (self.feel.shake + drift + self.sum(ahead, |d| d.view.as_ref().map(|v| (v.shake, v.attack, v.secs)))).min(SHAKE_MOST) * m;
        if !self.feel.on_foot && shake > 1e-4 {
            // Part way into the step, as everything drawn is: the clock
            // moves in 60 Hz steps, and a shake read off it stood still for
            // several frames at a time at a high frame rate.
            let t = self.t + ahead;
            let yaw = ((t * 37.0).sin() + (t * 23.3).sin() * 0.6) * shake * 0.05;
            let pitch = ((t * 41.0).sin() + (t * 17.9).cos() * 0.6) * shake * 0.05;
            let turn = Quat::from_rotation_y(yaw) * Quat::from_axis_angle(right, pitch);
            c.fwd = turn * c.fwd;
            c.up = turn * c.up;
        }

        // A landing: the eye drops and comes back, along the view's own up.
        let dip = self.sum(ahead, |d| d.view.as_ref().map(|v| (v.dip, v.attack, v.secs))).clamp(0.0, DIP_MOST);
        if dip > 1e-4 {
            c.eye -= c.up.normalize_or(Vec3::Y) * dip * m;
        }

        let roll: f32 = self.live.iter().filter_map(|l| self.defs[l.def].view.as_ref().map(|v| v.roll_deg * l.side * l.amount * envelope(l.age + ahead, v.attack, v.secs))).sum();
        let (k, t) = (self.thump.0, self.thump.1 + ahead);
        let step = k * (-t * THUMP_FADE).exp() * m;
        // Held, the view is pulled about.
        let roll = roll + self.grip * 1.4 * ((self.t + ahead) * 3.1).sin();
        let mut turn = roll.clamp(-ROLL_MOST, ROLL_MOST).to_radians() * m;
        // Only out exploring is there anything heavy enough to feel.
        if step > 1e-3 && self.context == Context::Explore {
            c.eye.y -= THUMP_M * step * (t * 45.0).cos();
            turn += THUMP_ROLL * step * (t * 38.0).sin();
        }
        if turn != 0.0 {
            c.up = Quat::from_axis_angle(c.fwd.normalize(), turn) * c.up;
        }
    }

    /// The post effects for a frame seen from `c`, `ahead` seconds into the
    /// step.
    pub fn screen(&self, c: &Camera, mix: &Mix, ahead: f32) -> ScreenFx {
        let m = mix.screen;
        if m <= 0.0 {
            return ScreenFx::default();
        }
        let rush = |f: fn(&recipe::RushDef) -> f32| self.sum(ahead, move |d| d.rush.as_ref().map(|r| (f(r), r.attack, r.secs)));
        let mut out = ScreenFx {
            blur: ((self.blur + rush(|r| r.blur)) * m).clamp(0.0, 1.0),
            streaks: ((self.streaks + rush(|r| r.streaks)) * m).clamp(0.0, 1.0),
            fringe: (rush(|r| r.fringe) * m).clamp(0.0, FRINGE_MOST),
            ..ScreenFx::default()
        };
        if let Some(f) = &self.flash {
            let a = (f.alpha * envelope(f.age + ahead, f.attack, f.secs)).min(TINT_MOST) * m;
            out.tint = [f.ink[0], f.ink[1], f.ink[2], a];
            if let Some(at) = f.toward {
                out.lean = lean(c, at);
            } else if f.sweep {
                let (sn, cs) = (std::f32::consts::PI * ((f.age + ahead) / f.secs).clamp(0.0, 1.0)).sin_cos();
                out.lean = [-cs, -sn];
            }
        }
        out.drain = (self.feel.hurt * 0.75 * m).clamp(0.0, 1.0);
        out.dark = ((self.danger * 0.45 + self.grip * 0.5) * m).clamp(0.0, 0.8);
        out.warmth = self.safe * m;
        out
    }

    /// How the activity's own HUD is to be drawn.
    pub fn pops(&self, mix: &Mix, ahead: f32) -> Pops {
        let on = mix.announce > 0.0;
        let head = way(self.context).headline.and_then(|n| self.style(n));
        let mut out = Pops { reveal: on, running_on: self.slowing(), look: self.numbers().filter(|_| on), head: head.filter(|_| on), ..Pops::default() };
        for l in &self.live {
            let Some(p) = &self.defs[l.def].pop else { continue };
            let share = if p.slot == Slot::Cross { mix.hits } else { mix.announce };
            let k = envelope(l.age + ahead, 0.0, p.secs) * share;
            // The latest in a slot has it.
            out.slots[p.slot as usize] = Pop { scale: 1.0 + p.scale * l.amount * k, slide: p.slide * l.side * k, ink: [l.ink[0], l.ink[1], l.ink[2], k] };
        }
        out
    }

    /// The words, the rings round what was hit and the confetti.
    #[allow(clippy::too_many_arguments)] // a frame's measurements
    pub fn hud(&self, hud: &mut Hud, mix: &Mix, view_proj: Mat4, ahead: f32, w: f32, h: f32, s: f32) {
        for l in &self.live {
            let d = &self.defs[l.def];
            let age = l.age + ahead;
            if let (Some(m), Some(at)) = (&d.mark, l.at) {
                if let Some((x, y, false)) = crate::modes::screen_spot(at, view_proj, w, h, 0.0) {
                    let u = (age / m.secs).clamp(0.0, 1.0);
                    let r = m.size * s * 0.5 * (0.35 + 0.65 * (1.0 - (1.0 - u) * (1.0 - u)));
                    ring(hud, x, y, r, 1.6 * s, [l.ink[0], l.ink[1], l.ink[2], (1.0 - u) * mix.hits]);
                }
            }
            if let Some(c) = &d.confetti {
                let n = (c.count as f32 * l.amount * mix.screen) as u32;
                confetti(hud, n, age, c.secs, w, h, s);
            }
        }
        if mix.numbers {
            for n in &self.numbers {
                let age = n.age + ahead;
                let up = n.at + n.vel * age + Vec3::Y * (0.35 + 0.5 * age);
                let Some((x, y, false)) = crate::modes::screen_spot(up, view_proj, w, h, 0.0) else { continue };
                let size = s * (1.3 + (n.total / 150.0).min(0.7));
                let ink = if n.head { [1.0, 0.3, 0.2] } else { [1.0, 0.85, 0.3] };
                let fade = ((NUMBER_S - age) / 0.4).clamp(0.0, 1.0);
                let text = format!("{:.0}", n.total.max(1.0));
                // Up and to the right of it, so one far off that is being
                // aimed at doesn't put its number on the crosshair.
                let (x, y) = (x + 12.0 * s, y - 16.0 * s);
                match self.numbers() {
                    Some(l) => l.draw(hud, x, y + 6.4 * size, size, Some(ink), fade, When::STILL, &text),
                    None => {
                        hud.label(x, y, size, [ink[0], ink[1], ink[2], fade], &text);
                    }
                }
            }
        }
        self.words.draw(hud, mix.announce, ahead, w, h, s);
    }
}

/// Which way on the screen `at` lies, seen from `c`: x right, y down, so
/// what is behind is down and what is ahead is up.
fn lean(c: &Camera, at: Vec3) -> [f32; 2] {
    let to = at - c.eye;
    let to = Vec3::new(to.x, 0.0, to.z).normalize_or_zero();
    let fwd = Vec3::new(c.fwd.x, 0.0, c.fwd.z).normalize_or(Vec3::NEG_Z);
    let right = fwd.cross(Vec3::Y);
    [to.dot(right), -to.dot(fwd)]
}

/// A ring of small squares: the HUD draws only upright rectangles.
fn ring(hud: &mut Hud, x: f32, y: f32, r: f32, t: f32, ink: [f32; 4]) {
    if ink[3] <= 0.01 {
        return;
    }
    let n = (r * std::f32::consts::TAU / (t * 1.5)).clamp(12.0, 96.0) as u32;
    for i in 0..n {
        let (sn, cs) = (i as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
        hud.rect(x + cs * r - t * 0.5, y + sn * r - t * 0.5, t, t, ink);
    }
}

/// `n` bits of paper falling down the screen, each on a path of its own
/// worked out from its number, so nothing is kept between frames.
fn confetti(hud: &mut Hud, n: u32, age: f32, secs: f32, w: f32, h: f32, s: f32) {
    const INKS: [[f32; 3]; 5] = [[1.0, 0.82, 0.35], [1.0, 0.36, 0.4], [0.35, 0.75, 1.0], [0.45, 0.95, 0.5], [0.8, 0.5, 1.0]];
    let fade = ((secs - age) / 0.6).clamp(0.0, 1.0);
    for i in 0..n {
        let r = |k: u32| (crate::world::noise::hash32(i.wrapping_mul(31).wrapping_add(k)) >> 8) as f32 / (1u32 << 24) as f32;
        let t = age - r(0) * 0.8;
        let y = -0.05 + t * (0.22 + 0.2 * r(1));
        if t <= 0.0 || y > 1.0 {
            continue;
        }
        let x = r(2) + 0.02 * (t * (2.0 + 2.0 * r(3)) + r(4) * 6.0).sin();
        // Turning over: its height comes and goes.
        let turn = (t * (4.0 + 5.0 * r(5))).cos().abs().max(0.15);
        let (bw, bh) = (3.0 * s, 5.0 * s * turn);
        let c = INKS[i as usize % INKS.len()];
        hud.rect(x * w, y * h, bw, bh, [c[0], c[1], c[2], 0.9 * fade]);
    }
}

#[cfg(test)]
mod tests;
