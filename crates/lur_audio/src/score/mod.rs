//! Music, made up as it plays, that follows what is going on.
//!
//! A game says what the moment is like as a few numbers (`Mood`): what kind
//! of thing is happening, how busy and how dangerous it is, how bright the
//! place feels. The score turns them into music in three layers.
//!
//! - **The clock and the form.** Bars of sixteen steps, in periods of eight
//!   bars. Out walking, a piece lasts three or four minutes and then there
//!   are some minutes of nothing. In a fight or a race it plays throughout.
//! - **The writing.** `place` seeds a theme: two short figures and the
//!   rhythms they go in. Everything played there is made from that theme,
//!   whether it is a piano alone at night or a lead over drums, so a place
//!   has a tune of its own. The brighter the moment the brighter the mode,
//!   from Phrygian up to Lydian, and the chords move by the usual weights
//!   (up a fourth most, never onto a diminished chord, home at the start of
//!   a period).
//!   Music with no end goes round sections as well (`Part`): the tune, a
//!   contrasting one in another key, a thin one, the tune turned over.
//! - **The playing.** `energy` brings the parts in one by one: held chords,
//!   then a plucked figure, a bass, and drums. They change on the beat.
//!
//! It runs in the audio callback and keeps its rule: nothing here allocates
//! once the score is made.

mod swell;
mod voices;

use crate::dsp::{Glide, OnePole, Rng, Room};
use crate::BLOCK;
use swell::{wall_level, Amp, Vast};
pub use voices::hz;
use voices::*;

/// What kind of thing is going on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scene {
    /// The menus, with no world open.
    #[default]
    Menu,
    /// Out in a world with nothing to win.
    Explore,
    Fight,
    Race,
    /// Something is after you.
    Dread,
    /// It is over, and whether that is good news.
    Over {
        won: bool,
    },
}

impl Scene {
    pub fn name(self) -> &'static str {
        match self {
            Scene::Menu => "menu",
            Scene::Explore => "explore",
            Scene::Fight => "fight",
            Scene::Race => "race",
            Scene::Dread => "dread",
            Scene::Over { won: true } => "won",
            Scene::Over { won: false } => "lost",
        }
    }

    /// Whether the music goes on for as long as the scene does.
    fn driven(self) -> bool {
        matches!(self, Scene::Fight | Scene::Race | Scene::Dread)
    }
}

/// Which instrument has the tune.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lead {
    #[default]
    Piano,
    Guitar,
    Kalimba,
    Glass,
    Flute,
}

impl Lead {
    pub fn name(self) -> &'static str {
        match self {
            Lead::Piano => "piano",
            Lead::Guitar => "guitar",
            Lead::Kalimba => "kalimba",
            Lead::Glass => "glass",
            Lead::Flute => "flute",
        }
    }
}

/// The moment, for the score. Every number runs 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mood {
    pub scene: Scene,
    /// How much is going on.
    pub energy: f32,
    /// How badly it could go.
    pub tension: f32,
    /// How bright the place and the hour feel.
    pub bright: f32,
    /// How far from the ordinary the place is.
    pub strange: f32,
    /// How hollow it is: a cave, a hall.
    pub hollow: f32,
    /// The ear is under water.
    pub under: f32,
    /// Seeds the theme and the key: one number per world.
    pub place: u32,
    /// Moves the key to a near one: one number per kind of country.
    pub ground: u32,
    pub lead: Lead,
    /// Semitones to raise the key by: a race's last lap.
    pub lift: u8,
    /// How likely the next piece out walking is to be a long build
    /// (swell.rs) rather than the usual kind: how wide and bare the country.
    pub wide: f32,
}

/// The modes, darkest first: Phrygian, Aeolian, Dorian, Mixolydian, Ionian,
/// Lydian.
const MODES: [[i32; 7]; 6] = [
    [0, 1, 3, 5, 7, 8, 10],
    [0, 2, 3, 5, 7, 8, 10],
    [0, 2, 3, 5, 7, 9, 10],
    [0, 2, 4, 5, 7, 9, 10],
    [0, 2, 4, 5, 7, 9, 11],
    [0, 2, 4, 6, 7, 9, 11],
];

/// Rhythms a figure can go in: the step of the bar each note starts on.
const RHYTHMS: [&[u8]; 12] = [
    &[0, 6, 8],
    &[0, 4, 8, 12],
    &[0, 3, 6, 12],
    &[0, 8, 12],
    &[4, 8, 10, 12],
    &[0, 2, 4, 8],
    &[0, 6, 12],
    &[0, 4, 6, 8],
    &[0, 3, 6, 8, 12],
    &[2, 4, 8, 14],
    &[0, 8, 10, 12, 14],
    &[0, 6, 8, 14],
];

/// Orders the plucked figure goes over its chord in.
const ORDERS: [[u8; 8]; 5] = [
    [0, 2, 1, 3, 2, 4, 3, 1],
    [0, 1, 2, 3, 4, 3, 2, 1],
    [0, 3, 1, 4, 2, 4, 1, 3],
    [0, 2, 4, 2, 3, 1, 2, 1],
    [0, 4, 3, 2, 4, 3, 2, 1],
];

/// Where the drums fall in a bar: kick, and the snare's or the tom's steps.
const KICKS: [&[u8]; 4] = [&[0, 6, 8], &[0, 3, 8, 11], &[0, 7, 10], &[0, 8, 14]];

const MOST: usize = 5;

/// A bar of tune: when each note starts, and how many steps of the scale it
/// is from the first.
#[derive(Clone, Copy, Default)]
struct Figure {
    n: usize,
    at: [u8; MOST],
    up: [i8; MOST],
}

impl Figure {
    fn new(rng: &mut Rng) -> Figure {
        let r = RHYTHMS[(rng.next() % RHYTHMS.len() as u32) as usize];
        let mut f = Figure {
            n: r.len().min(MOST),
            ..Figure::default()
        };
        f.at[..f.n].copy_from_slice(&r[..f.n]);
        // Mostly steps, now and then a leap, and a leap is answered by a
        // step back the other way: what makes a line singable.
        let (mut at, mut leapt) = (0i8, 0i8);
        for k in 1..f.n {
            let d = if leapt != 0 {
                -leapt.signum()
            } else if rng.unit() < 0.3 {
                [2, 3, 4, -2, -3][(rng.next() % 5) as usize]
            } else if rng.unit() < 0.5 {
                1
            } else {
                -1
            };
            leapt = if d.abs() > 1 { d } else { 0 };
            at = (at + d).clamp(-4, 5);
            f.up[k] = at;
        }
        f
    }
}

/// What a place's music is made from.
#[derive(Clone, Copy, Default)]
struct Theme {
    a: Figure,
    b: Figure,
    /// The contrasting section's figure, plucked order and kick.
    c: Figure,
    order: [usize; 2],
    kick: [usize; 2],
    key: i32,
}

/// The sections music that goes on and on is made of, a period each.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Part {
    /// The place's tune, as it is.
    #[default]
    Home,
    /// Another figure, another pattern under it, and under drums a key a
    /// fourth up.
    Other,
    /// Four bars with the drums and the tune out, and the way back in.
    Thin,
    /// The tune upside down.
    Turned,
}

/// The order they come in. Chords are drawn afresh for most of them, so
/// going round this is not going round the same music.
const PARTS: [Part; 8] = [Part::Home, Part::Home, Part::Other, Part::Thin, Part::Turned, Part::Home, Part::Other, Part::Home];

impl Theme {
    fn new(place: u32) -> Theme {
        let mut rng = Rng::new(place ^ 0x5c0e);
        for _ in 0..4 {
            rng.next();
        }
        let a = Figure::new(&mut rng);
        let mut b = Figure::new(&mut rng);
        for _ in 0..4 {
            if b.at[..b.n] != a.at[..a.n] {
                break;
            }
            b = Figure::new(&mut rng);
        }
        let (order, kick) = ((rng.next() % ORDERS.len() as u32) as usize, (rng.next() % KICKS.len() as u32) as usize);
        let key = (rng.next() % 12) as i32;
        Theme {
            a,
            b,
            c: Figure::new(&mut rng),
            order: [order, (order + 1 + (rng.next() % 4) as usize) % ORDERS.len()],
            kick: [kick, (kick + 1 + (rng.next() % 3) as usize) % KICKS.len()],
            key,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    /// Nothing is playing for this many more seconds.
    Rest(f32),
    /// Playing, with this many bars to go (a driven scene has no end).
    Play(u32),
    /// Playing out: the last bars, home on the last of them.
    Close(u32),
}

/// Seconds before the first piece once the music comes on.
const FIRST: f32 = 2.0;
/// Seconds between pieces out walking: this, and up to as much again and a
/// half.
const REST: f32 = 110.0;
/// Bars in a period.
const PERIOD: u32 = 8;

pub struct Score {
    sr: f32,
    mood: Mood,
    /// What is being played, which follows `mood` on the beat.
    scene: Scene,
    state: State,
    rng: Rng,
    energy: Glide,
    tension: Glide,
    hollow: Glide,
    under: Glide,
    /// Samples to the next step.
    left: f32,
    bpm: f32,
    step: u32,
    bar: u32,
    /// Bars the piece will run, for its swell.
    span: u32,
    /// This piece is a long build, and its key and chords are chosen.
    swells: bool,
    settled: bool,
    theme: Theme,
    /// The place `theme` was made for.
    of: Option<u32>,
    /// Drawn afresh for a menu with no world to take a theme from.
    key: i32,
    mode: usize,
    chords: [i32; PERIOD as usize],
    chord: i32,
    part: Part,
    /// This period has the last one's chords, so something else changes.
    again: bool,
    pads: [f32; 4],
    /// The degree of the scale the tune is on, counted from MIDI 0.
    tune: i32,
    sings: bool,
    /// The note of it sounding now.
    sung: i32,
    strikes: Strikes,
    strings: Strings,
    held: Section,
    chorus: Section,
    drums: Drums,
    echo: Echo,
    smear: Smear,
    hall: Room,
    /// The build's own: the distorted guitars and how loud they are, the
    /// great hall, how much is going to it, and blocks since anything did.
    wall: Section,
    amp: Amp,
    loud: Glide,
    vast: Vast,
    into: Glide,
    /// The whole mix, which a build rides up.
    ride: Glide,
    dry: u32,
    wet: [[OnePole; 2]; 2],
    /// Blocks since anything sounded; past a hall's length there is nothing
    /// to work out.
    still: u32,
    #[cfg(test)]
    log: Vec<(f32, usize, i32)>,
}

impl Score {
    pub fn new(sr: f32, seed: u32) -> Score {
        let br = sr / BLOCK as f32;
        let mut hall = Room::new(sr);
        hall.shape(0.9, sr);
        Score {
            sr,
            mood: Mood::default(),
            scene: Scene::Menu,
            state: State::Rest(FIRST),
            rng: Rng::new(seed),
            energy: Glide::new(0.0, 0.9, br),
            tension: Glide::new(0.0, 1.5, br),
            hollow: Glide::new(0.0, 2.0, br),
            under: Glide::new(0.0, 0.25, br),
            left: 0.0,
            bpm: 62.0,
            step: 0,
            bar: 0,
            span: 48,
            swells: false,
            settled: false,
            theme: Theme::default(),
            of: None,
            key: 0,
            mode: 3,
            chords: [0; PERIOD as usize],
            chord: 0,
            part: Part::Home,
            again: false,
            pads: [55.0, 60.0, 64.0, 67.0],
            tune: 42,
            sings: true,
            sung: 42,
            strikes: Strikes::new(),
            strings: Strings::new(sr),
            held: Section::new(8),
            chorus: Section::new(12),
            drums: Drums::new(),
            echo: Echo::new(sr),
            smear: Smear::new(sr),
            hall,
            wall: Section::new(10),
            amp: Amp::new(sr),
            loud: Glide::new(0.0, 0.8, br),
            vast: Vast::new(sr),
            into: Glide::new(0.0, 0.5, br),
            ride: Glide::new(1.0, 0.5, br),
            dry: u32::MAX,
            wet: Default::default(),
            still: u32::MAX,
            #[cfg(test)]
            log: Vec::new(),
        }
    }

    pub fn set(&mut self, m: Mood) {
        self.mood = m;
    }

    /// The music was switched off: the next time it comes on it starts with
    /// a new piece rather than in the middle of this one.
    pub fn stop(&mut self) {
        if self.state != State::Rest(FIRST) {
            self.state = State::Rest(FIRST);
            self.hush();
        }
    }

    /// Let go of everything held.
    fn hush(&mut self) {
        self.held.release();
        self.chorus.release();
        self.wall.release();
    }

    // ---- the form ------------------------------------------------------

    /// Seconds a sixteenth takes.
    fn step_secs(&self) -> f32 {
        15.0 / self.bpm
    }

    /// Begin a piece for the scene as it is now.
    fn begin(&mut self) {
        self.scene = self.mood.scene;
        (self.step, self.bar, self.left) = (0, 0, 0.0);
        self.hush();
        self.span = 40 + self.rng.next() % 4 * PERIOD;
        let walking = matches!(self.scene, Scene::Explore);
        self.swells = walking && self.mood.wide > 0.0 && self.rng.unit() < self.mood.wide;
        self.settled = false;
        if self.swells {
            self.span = swell::BARS;
        }
        self.state = match self.scene {
            Scene::Over { .. } => State::Close(4),
            s if s.driven() => State::Play(u32::MAX),
            _ => State::Play(self.span),
        };
    }

    fn pace(&self) -> f32 {
        let e = self.energy.v;
        match self.scene {
            Scene::Menu => 62.0,
            Scene::Explore if self.swells => 68.0 + 14.0 * e,
            Scene::Explore => 60.0 + 34.0 * e,
            Scene::Fight => 108.0 + 22.0 * e,
            Scene::Race => 126.0 + 16.0 * e,
            Scene::Dread => 72.0 + 44.0 * e,
            Scene::Over { won: true } => 84.0,
            Scene::Over { won: false } => 66.0,
        }
    }

    /// How busy the playing is, 0 to 1. A piece out walking swells and thins
    /// again over its length.
    fn drive(&self) -> f32 {
        let e = self.energy.v;
        match self.scene {
            Scene::Menu | Scene::Explore => (e * 0.85 + 0.2 * arch(self.bar as f32 / self.span.max(1) as f32)).min(0.72),
            Scene::Over { won: true } => 0.3,
            Scene::Over { won: false } => 0.1,
            _ => e,
        }
    }

    /// Once a period: the key, the mode and the chords.
    fn period(&mut self) {
        // A build stays in one key and on one progression to the end.
        if self.swells && self.settled {
            return;
        }
        self.settled = true;
        let m = self.mood;
        if self.of != Some(m.place) {
            self.theme = Theme::new(m.place);
            self.of = Some(m.place);
        }
        // Keys a step or a fifth off, so walking into other country turns
        // the harmony without a jolt.
        let near = [0, 5, 7, 2, 10, 9][(m.ground % 6) as usize];
        let turn = (self.bar / PERIOD) as usize;
        self.part = match self.scene {
            Scene::Over { .. } => Part::Home,
            // At its height, or on a last lap, nothing thins out.
            s if s.driven() => match PARTS[turn % PARTS.len()] {
                Part::Thin if self.energy.v > 0.9 || m.lift > 0 => Part::Home,
                p => p,
            },
            // Out walking the other figure comes in every third time.
            _ if turn % 3 == 2 => Part::Other,
            _ => Part::Home,
        };
        let away = if self.part == Part::Other && matches!(self.scene, Scene::Fight | Scene::Race) { 5 } else { 0 };
        let key = (self.theme.key + near + away + m.lift as i32) % 12;
        let light = match self.scene {
            Scene::Menu => 0.72,
            Scene::Explore => m.bright - 0.3 * m.tension,
            Scene::Fight => 0.12 + 0.36 * m.bright - 0.25 * m.tension,
            Scene::Race => 0.42 + 0.4 * m.bright - 0.1 * m.tension,
            Scene::Dread => 0.24 * m.bright - 0.1 * m.tension,
            Scene::Over { won } => {
                if won {
                    0.75
                } else {
                    0.2
                }
            }
        };
        let mut mode = ((light * 6.0) as i32).clamp(0, 5) as usize;
        if m.strange > 0.45 && light > 0.35 && !self.scene.driven() {
            mode = 5;
        }
        if self.swells {
            (self.key, self.mode) = (key, mode.max(1));
            self.turns();
            return;
        }
        // Under drums a progression comes round again before it changes.
        self.again = self.scene.driven() && self.bar % (PERIOD * 2) == PERIOD && (key, mode) == (self.key, self.mode);
        (self.key, self.mode) = (key, mode);
        if !self.again {
            self.compose();
        }
        let e = self.drive();
        // The tune is not always there. It is in the first period, so a
        // piece says where it is, and then comes and goes.
        self.sings = self.bar == 0 || self.part == Part::Other || self.rng.unit() < 0.45 + 0.35 * e;
    }

    /// Whether the chord on `d` has a perfect fifth.
    fn sound(&self, d: i32) -> bool {
        let s = &MODES[self.mode];
        (s[((d + 4) % 7) as usize] - s[d as usize]).rem_euclid(12) == 7
    }

    /// Fill `chords`, one a bar, holding each for two bars when it is calm.
    fn compose(&mut self) {
        if self.scene == Scene::Dread {
            // Home, and the chord that leans on it.
            let lean = if self.sound(1) { 1 } else { 5 };
            let far = if self.sound(3) { 3 } else { 5 };
            self.chords = [
                [0, 0, 0, lean, 0, 0, far, lean],
                [0, lean, 0, 0, far, far, lean, 0],
                [0, 0, far, 0, 0, lean, 0, 0],
                [far, 0, lean, 0, far, 0, lean, lean],
                [0, 0, 5, 5, lean, lean, 0, 0],
            ][(self.rng.next() % 5) as usize];
            return;
        }
        let long = if self.scene.driven() { 1 } else { 2 };
        let count = PERIOD / long;
        let mut last = 0;
        for i in 0..count {
            let mut pick = 0;
            if i > 0 {
                let mut w = [0.0f32; 7];
                for (d, w) in w.iter_mut().enumerate() {
                    let d = d as i32;
                    if !self.sound(d) {
                        continue;
                    }
                    *w = [0.04, 0.8, 0.35, 1.4, 0.9, 1.1, 0.6][(d - last).rem_euclid(7) as usize];
                    if d == 0 {
                        *w *= 0.5;
                    }
                    if i + 1 == count {
                        // The last chord wants to go home.
                        *w *= [0.0, 0.6, 0.3, 2.0, 3.0, 0.8, 1.6][d as usize];
                    }
                }
                let mut at = self.rng.unit() * w.iter().sum::<f32>();
                for (d, w) in w.iter().enumerate() {
                    if *w > 0.0 {
                        pick = d as i32;
                        at -= w;
                        if at <= 0.0 {
                            break;
                        }
                    }
                }
            }
            for b in 0..long {
                self.chords[(i * long + b) as usize] = pick;
            }
            last = pick;
        }
        // Under drums four bars and the same four with another ending.
        if self.scene.driven() {
            for i in 0..3 {
                self.chords[4 + i] = self.chords[i];
            }
        }
    }

    // ---- pitches -------------------------------------------------------

    /// The MIDI pitch of scale degree `d`, counted up from the key at the
    /// bottom of MIDI's range.
    fn pitch(&self, d: i32) -> i32 {
        self.key + 12 * d.div_euclid(7) + MODES[self.mode][d.rem_euclid(7) as usize]
    }

    /// The degree in the class of `d` whose pitch is nearest `midi`.
    fn near(&self, d: i32, midi: f32) -> i32 {
        let c = d.rem_euclid(7);
        (2..10).map(|o| c + 7 * o).min_by_key(|&d| ((self.pitch(d) as f32 - midi).abs() * 8.0) as i32).unwrap_or(c + 35)
    }

    /// The nearest note of the chord to degree `d`.
    fn on_chord(&self, d: i32) -> i32 {
        for k in [0, -1, 1, -2, 2] {
            if matches!((d + k - self.chord).rem_euclid(7), 0 | 2 | 4) {
                return d + k;
            }
        }
        d
    }

    /// The `k`th note up a chord spread over two octaves from about `low`.
    fn rung(&self, k: u8, low: f32) -> i32 {
        let root = self.near(self.chord, low);
        root + [0, 4, 7, 9, 11, 14][k.min(5) as usize]
    }

    fn note(&mut self, midi: i32, vel: f32, pan: f32, late: f32) -> Note {
        #[cfg(test)]
        self.log.push((self.bar as f32 + self.step as f32 / 16.0, self.mode, midi - self.key));
        Note {
            midi: midi as f32,
            vel: vel.clamp(0.0, 1.0),
            pan,
            wait: (late * self.sr / BLOCK as f32) as u32,
        }
    }

    /// A hand's looseness: seconds late, up to `most`.
    fn loose(&mut self, most: f32) -> f32 {
        self.rng.unit() * most
    }

    // ---- the parts -----------------------------------------------------

    /// The held chord: each voice goes to the nearest note it can.
    fn chords_in(&mut self, vel: f32, secs: f32) {
        let mut t = PAD;
        if self.scene.driven() {
            (t.attack, t.release) = (0.25, 0.5);
        }
        self.chords_on(t, vel, secs, true);
    }

    /// The same on a given tone, `rich` with its sevenths and ninths.
    fn chords_on(&mut self, t: Tone, vel: f32, secs: f32, rich: bool) {
        let calm = !self.scene.driven() && rich;
        // Out walking a ninth or a seventh is left in; under drums the
        // chord is plain, and open when things are bad.
        let extra = match self.rng.next() % 3 {
            0 if calm => 8,
            1 if calm && self.mode != 0 => 6,
            _ => 0,
        };
        let middle = if self.scene.driven() && self.tension.v > 0.6 { 4 } else { 2 };
        let want = [self.chord, self.chord + middle, self.chord + 4, self.chord + extra];
        let mut free = [true; 4];
        let mut to = self.pads;
        for d in want {
            let mut best = (0, 0i32, f32::MAX);
            for v in (0..4).filter(|&v| free[v]) {
                // Kept within a hand or two of the middle of the keyboard.
                let home = 55.0 + 5.0 * v as f32;
                let at = self.pitch(self.near(d, self.pads[v] * 0.7 + home * 0.3));
                let far = (at as f32 - self.pads[v]).abs();
                if far < best.2 {
                    best = (v, at, far);
                }
            }
            free[best.0] = false;
            to[best.0] = best.1 as f32;
        }
        self.pads = to;
        for (v, &p) in to.iter().enumerate() {
            let n = self.note(p as i32, vel, [-0.5, 0.35, -0.2, 0.5][v], 0.0);
            self.held.play(t, n, secs, self.sr);
        }
    }

    /// A note of the tune on whatever has it.
    fn sing(&mut self, d: i32, vel: f32, secs: f32) {
        let late = if self.scene.driven() { 0.0 } else { self.loose(0.018) };
        let p = self.pitch(d);
        let n = self.note(p, vel, 0.12, late);
        if matches!(self.scene, Scene::Fight | Scene::Race) {
            self.chorus.play(LEAD, Note { vel: vel * 0.62, ..n }, secs * 0.8, self.sr);
            return;
        }
        match self.mood.lead {
            Lead::Piano => self.strikes.play(&FELT, n, self.sr),
            Lead::Guitar => self.strings.play(n, 4.5, self.sr),
            Lead::Kalimba => self.strikes.play(&KALIMBA, n, self.sr),
            Lead::Glass => self.strikes.play(&GLASS, Note { midi: n.midi + 12.0, ..n }, self.sr),
            Lead::Flute => self.chorus.play(FLUTE, Note { vel: vel * 0.75, ..n }, secs * 0.92, self.sr),
        }
    }

    /// The plucked figure under the tune.
    fn pluck(&mut self, d: i32, vel: f32) {
        let late = if self.scene.driven() { 0.0 } else { self.loose(0.012) };
        let side = if self.step % 4 == 0 { -0.45 } else { -0.2 };
        let p = self.pitch(d);
        let n = self.note(p, vel, side, late);
        match (self.scene.driven(), self.mood.lead) {
            // Muted, so sixteenths stay apart.
            (true, _) => self.strings.play(n, 0.7, self.sr),
            (_, Lead::Guitar | Lead::Flute) => self.strings.play(n, 3.0, self.sr),
            (_, Lead::Piano) => self.strikes.play(&FELT, Note { vel: vel * 0.8, ..n }, self.sr),
            (_, Lead::Kalimba) => self.strikes.play(&KALIMBA, n, self.sr),
            (_, Lead::Glass) => self.strings.play(n, 2.2, self.sr),
        }
    }

    /// The tune: the place's first figure, that again where the chord has
    /// moved to, the second figure, and a long note to end on.
    fn tune_step(&mut self, e: f32) {
        let within = self.bar % 4;
        let last = within == 3;
        // In a calm place the tune leaves every other four bars empty.
        if !self.sings || self.thin() || (e < 0.3 && !self.scene.driven() && self.bar / 4 % 2 == 1) {
            return;
        }
        let (lo, hi) = if self.mood.lead == Lead::Guitar && !self.scene.driven() { (60, 77) } else { (64, 82) };
        if self.step == 0 {
            // Start each bar on the chord, near where the tune was.
            let mut d = self.on_chord(self.tune);
            while self.pitch(d) < lo {
                d += 7;
            }
            while self.pitch(d) > hi {
                d -= 7;
            }
            self.tune = d;
        }
        if last {
            if self.step == 0 {
                let d = self.on_chord(self.tune);
                self.sing(d, 0.5 + 0.2 * e, self.step_secs() * 12.0);
            }
            return;
        }
        let f = match (self.part, within) {
            (Part::Other, 1) => self.theme.a,
            (Part::Other, _) => self.theme.c,
            (_, 2) => self.theme.b,
            _ => self.theme.a,
        };
        let Some(k) = f.at[..f.n].iter().position(|&s| s as u32 == self.step) else { return };
        let mut d = self.tune + f.up[k] as i32 * if self.part == Part::Turned { -1 } else { 1 };
        if self.step % 8 == 0 {
            d = self.on_chord(d);
        }
        if self.pitch(d) > hi + 3 {
            d -= 7;
        } else if self.pitch(d) < lo - 5 {
            d += 7;
        }
        let until = if k + 1 < f.n { f.at[k + 1] } else { 16 } as f32 - self.step as f32;
        let vel = 0.48 + 0.2 * e + if self.step == 0 { 0.1 } else { 0.0 } + self.loose(0.1);
        self.sing(d, vel, self.step_secs() * until);
        // The next bar carries on from where this one ended.
        if k + 1 == f.n {
            self.tune = d;
        }
    }

    /// The bars with the drums and the tune out.
    fn thin(&self) -> bool {
        self.part == Part::Thin && self.bar % PERIOD < 4
    }

    /// Over the dread: a scrap of the place's tune, slow and high, as if
    /// from somewhere else.
    fn scrap_step(&mut self) {
        let within = self.bar % 4;
        if self.step == 0 && within == 2 {
            self.sings = self.rng.unit() < 0.75;
        }
        if within < 2 || !self.sings || self.step % 8 != 0 {
            return;
        }
        let f = if self.part == Part::Other { self.theme.c } else { self.theme.a };
        let k = ((within - 2) * 2 + self.step / 8) as usize;
        if k >= f.n.min(3) {
            return;
        }
        let turned = if self.part == Part::Turned { -1 } else { 1 };
        let d = self.near(self.chord + 4, 77.0) + f.up[k] as i32 * turned;
        let p = self.pitch(d);
        let n = self.note(p, 0.3, 0.4, 0.0);
        self.strikes.play(&GLASS, n, self.sr);
    }

    fn bass_step(&mut self, e: f32) {
        let root = self.near(self.chord, 38.0);
        let p = self.pitch(root);
        let s = self.step;
        let beat = self.step_secs();
        if e < 0.34 || self.scene == Scene::Dread || self.thin() {
            // One long note a chord.
            let new = self.bar == 0 || self.bar % 2 == 0 || self.scene == Scene::Dread;
            if s == 0 && new && (e > 0.12 || self.scene == Scene::Dread) {
                let bars = if self.scene == Scene::Dread { 1.0 } else { 2.0 };
                let n = self.note(p, 0.42, 0.0, 0.0);
                self.chorus.play(DRONE, n, beat * 15.0 * bars, self.sr);
            }
            return;
        }
        let (on, len) = if e < 0.55 {
            (matches!(s, 0 | 6 | 8), 4.0)
        } else if self.scene == Scene::Race {
            // Off the beat, between the kicks.
            (s % 4 == 2 || s % 8 == 7, 1.6)
        } else {
            (s % 2 == 0, 1.5)
        };
        if on {
            let up = if e > 0.55 && matches!(s, 6 | 14) { 12 } else { 0 };
            let n = self.note(p + up, 0.62 + 0.15 * e, 0.0, 0.0);
            self.chorus.play(BASS, n, beat * len, self.sr);
        }
    }

    fn pluck_step(&mut self, e: f32) {
        let fast = self.scene.driven() && e > 0.7;
        if e < 0.2 || (!fast && self.step % 2 != 0) {
            return;
        }
        // Calm, it leaves holes: more of the figure is there as things pick
        // up.
        if !self.scene.driven() && self.step != 0 && self.rng.unit() > 0.35 + 1.1 * e {
            return;
        }
        // Among zombies it falters, and is steadier the more of them come.
        if self.scene == Scene::Dread && self.step != 0 && self.rng.unit() > 0.3 + 0.7 * e {
            return;
        }
        let k = ORDERS[self.theme.order[usize::from((self.part == Part::Other) != self.again)]][(if fast { self.step } else { self.step / 2 } % 8) as usize];
        let d = self.rung(k, if self.scene.driven() { 50.0 } else { 52.0 });
        let vel = if self.step % 8 == 0 { 0.55 } else { 0.38 } + 0.12 * e;
        self.pluck(d, vel);
    }

    fn drum_step(&mut self, e: f32) {
        let s = self.step;
        let sr = self.sr;
        if self.scene == Scene::Dread {
            // A heart, which is nearer the worse it gets.
            let t = self.tension.v.max(e);
            if matches!(s, 0 | 3) || (t > 0.65 && matches!(s, 8 | 11)) {
                self.drums.play(Hit::Heart, (if s % 8 == 0 { 0.55 } else { 0.36 }) * (0.4 + 0.6 * t), sr);
            }
            if e > 0.55 && s % 4 == 2 {
                self.drums.play(Hit::Shaker, 0.25 * e, sr);
            }
            if e > 0.75 && matches!(s, 4 | 6 | 12 | 13 | 14) {
                self.drums.play(Hit::Tom, 0.55 * e, sr);
            }
            return;
        }
        if e < 0.4 {
            return;
        }
        // Fading in from nothing at the threshold.
        let g = ((e - 0.4) / 0.25).clamp(0.25, 1.0);
        let driven = self.scene.driven();
        if self.thin() {
            // A shaker on the beat, and a roll into the drums coming back.
            if s % 4 == 0 {
                self.drums.play(Hit::Shaker, 0.35 * g, sr);
            }
            if self.bar % 4 == 3 && s >= 8 && e > 0.5 {
                self.drums.play(Hit::Snare, 0.05 * (s - 6) as f32 * g, sr);
            }
            return;
        }
        if s % 2 == 0 || (e > 0.65 && driven) {
            let accent = if s % 4 == 2 { 0.5 } else { 0.28 };
            self.drums.play(Hit::Shaker, accent * g, sr);
        }
        if !driven {
            // Out walking it is a hand drum and no more.
            if matches!(s, 0 | 10) {
                self.drums.play(Hit::Tom, 0.34 * g, sr);
            }
            return;
        }
        let fill = self.bar % 4 == 3 && s >= 12;
        let kick = if self.scene == Scene::Race {
            s % 4 == 0
        } else {
            KICKS[self.theme.kick[usize::from(self.part == Part::Other)]].contains(&(s as u8))
        };
        if kick && !(fill && s > 12) {
            self.drums.play(Hit::Kick, 0.85 * g, sr);
        }
        if e > 0.5 && matches!(s, 4 | 12) && !fill {
            self.drums.play(Hit::Snare, 0.5 * g, sr);
        }
        if fill && e > 0.5 {
            let hit = match self.bar / 4 % 3 {
                0 if s % 2 == 0 => Hit::Tom,
                1 if s < 14 => Hit::Tom,
                2 if s != 13 => Hit::Tom,
                _ => Hit::Snare,
            };
            self.drums.play(hit, (0.35 + 0.1 * (s - 12) as f32) * g, sr);
        }
    }

    /// One sixteenth.
    fn tick(&mut self) {
        if self.step == 0 {
            self.bpm = self.pace();
            if let State::Play(n) = self.state {
                if self.bar % PERIOD == 0 {
                    if n == 0 {
                        self.state = State::Close(4);
                    } else {
                        self.period();
                    }
                }
            }
            if let State::Close(n) = self.state {
                if n == 0 {
                    self.finish();
                    return;
                }
                if n == 4 {
                    // Down through the fourth and the fifth, and home.
                    self.bar = 0;
                    self.sings = true;
                    self.period();
                    let soft = |d: i32, or: i32| if self.sound(d) { d } else { or };
                    let (iv, v) = (soft(3, 5), soft(4, 6));
                    self.chords = [0, iv, v, 0, 0, 0, 0, 0];
                }
            }
            let was = self.chord;
            self.chord = self.chords[(self.bar % PERIOD) as usize];
            let bar = self.step_secs() * 16.0;
            let closing = matches!(self.state, State::Close(_));
            if self.swells {
                // It has its own way with them (swell_tick).
            } else if self.scene.driven() || closing {
                self.chords_in(if self.scene == Scene::Dread { 0.6 } else { 0.5 }, bar * 0.98);
            } else if self.bar % 2 == 0 && (self.bar == 0 || was != self.chord || self.bar % 4 == 0) {
                self.chords_in(0.46, bar * 1.9);
            }
        }
        if self.swells {
            self.swell_tick();
        } else {
            self.parts();
        }
        self.step += 1;
        if self.step == 16 {
            self.step = 0;
            self.bar += 1;
            self.state = match self.state {
                State::Play(n) if n != u32::MAX => State::Play(n.saturating_sub(1)),
                State::Close(n) => State::Close(n - 1),
                s => s,
            };
        }
    }

    /// Everybody's sixteenth, in the usual kind of piece.
    fn parts(&mut self) {
        let e = self.drive();
        let end = matches!(self.state, State::Close(1));
        if self.scene != Scene::Dread {
            self.tune_step(e);
        } else {
            self.scrap_step();
        }
        if end {
            // The last bar is one chord, rolled.
            if self.step == 0 {
                for k in 0..4u8 {
                    let p = self.pitch(self.rung(k, 48.0));
                    let n = self.note(p, 0.5, 0.0, 0.05 * k as f32);
                    self.strikes.play(&FELT, n, self.sr);
                }
            }
        } else {
            self.bass_step(e);
            // A cave keeps the chords and the tune and loses the rest.
            if self.hollow.v < 0.6 || self.scene.driven() {
                self.pluck_step(e);
            }
            if !matches!(self.scene, Scene::Over { .. }) {
                self.drum_step(e);
            }
        }
    }

    /// A piece is over: some minutes of nothing.
    fn finish(&mut self) {
        let long = if self.scene == Scene::Menu { 0.25 } else { 1.0 };
        self.state = State::Rest(REST * long * (1.0 + 1.5 * self.rng.unit()));
    }

    /// What the scene changing does. Called once a beat while a piece is
    /// playing and once a block while none is.
    fn follow(&mut self) {
        let to = self.mood.scene;
        if to == self.scene {
            return;
        }
        if to.driven() || matches!(to, Scene::Over { .. }) && self.scene.driven() {
            self.begin();
        } else if !matches!(self.scene, Scene::Over { .. }) || matches!(self.state, State::Rest(_)) {
            // Back to quiet: let what is sounding ring, and wait a little. A
            // rest already begun is only ever cut short.
            self.scene = to;
            self.hush();
            let wait = 6.0 + 10.0 * self.rng.unit();
            self.state = State::Rest(if let State::Rest(t) = self.state { t.min(wait) } else { wait });
        }
    }

    /// Add a block of music to `l` and `r`, at about -24 dBFS when calm.
    pub fn block(&mut self, l: &mut [f32; BLOCK], r: &mut [f32; BLOCK], gain: [f32; 2]) {
        let m = self.mood;
        self.energy.to = m.energy.clamp(0.0, 1.0);
        self.tension.to = m.tension.clamp(0.0, 1.0);
        self.hollow.to = m.hollow.clamp(0.0, 1.0);
        self.under.to = m.under.clamp(0.0, 1.0);
        let e = self.energy.step();
        self.tension.step();
        let hollow = self.hollow.step();
        let under = self.under.step();
        match self.state {
            State::Rest(t) => {
                self.state = State::Rest(t - BLOCK as f32 / self.sr);
                self.follow();
                if let State::Rest(t) = self.state {
                    // After a match the board is up: nothing till it goes.
                    if t <= 0.0 && !matches!(m.scene, Scene::Over { .. }) {
                        self.begin();
                    }
                }
            }
            _ => {
                self.left -= BLOCK as f32;
                while self.left <= 0.0 && !matches!(self.state, State::Rest(_)) {
                    if self.step % 4 == 0 {
                        self.follow();
                    }
                    if !matches!(self.state, State::Rest(_)) {
                        self.tick();
                        self.left += self.step_secs() * self.sr;
                    }
                }
            }
        }
        let mut d = Desk::new();
        let open = match self.scene {
            s if s.driven() => 0.7 + 1.1 * e,
            _ if self.swells => 0.6 + 1.2 * self.height(),
            _ => 0.65 + 0.6 * m.bright + 0.5 * e,
        };
        let mut any = self.strikes.run(&mut d);
        any |= self.strings.run(&mut d);
        any |= self.held.run(&mut d, open, self.sr);
        any |= self.chorus.run(&mut d, open, self.sr);
        any |= self.drums.run(&mut d, self.sr);
        // The guitars go through the amplifier, and then to the hall.
        self.loud.to = if self.swells && matches!(self.state, State::Play(_)) { wall_level(self.height()) } else { 0.0 };
        let loud = [self.loud.v, self.loud.step()];
        let mut w = Desk::new();
        if self.wall.run(&mut w, 1.0, self.sr) || loud[0].max(loud[1]) > 1e-4 {
            any = true;
            for i in 0..BLOCK {
                let g = (loud[0] + (loud[1] - loud[0]) * i as f32 / BLOCK as f32) * WALL_LEVEL;
                let (a, b) = (self.amp.run(0, w.l[i]) * g, self.amp.run(1, w.r[i]) * g);
                d.l[i] += a;
                d.r[i] += b;
                d.hall[i] += (a + b) * 0.2;
            }
        }
        self.into.to = if self.swells { 1.0 } else { 0.0 };
        let into = self.into.step();
        self.ride.to = if self.swells { 0.56 + 0.32 * self.height() } else { 1.0 };
        let ride = [self.ride.v, self.ride.step()];
        self.dry = if into > 1e-4 { 0 } else { self.dry.saturating_add(1) };
        self.still = if any { 0 } else { self.still.saturating_add(1) };
        // The great hall takes twice as long to empty.
        let ringing = (self.dry as f32) * (BLOCK as f32) < 25.0 * self.sr;
        let tail = if ringing { 25.0 } else { 12.0 };
        if self.still as f32 * BLOCK as f32 > tail * self.sr {
            return;
        }
        // The echo is a dotted eighth, so it answers between the beats.
        let mut send = [0.0; BLOCK];
        for (s, x) in send.iter_mut().zip(&d.echo) {
            *s = x * (0.7 + 0.5 * hollow);
        }
        let (mut el, mut er) = ([0.0; BLOCK], [0.0; BLOCK]);
        self.echo.run(&send, self.step_secs() * 3.0, &mut el, &mut er, self.sr);
        let cut = 17_000.0 * (550.0f32 / 17_000.0).powf(under);
        for ch in &mut self.wet {
            for p in ch.iter_mut() {
                p.set(cut, self.sr);
            }
        }
        let wet = 0.5 + 0.5 * hollow;
        let (mut vl, mut vr) = ([0.0; BLOCK], [0.0; BLOCK]);
        if ringing {
            let send = std::array::from_fn(|i| (d.hall[i] + (el[i] + er[i]) * 0.35) * into);
            self.vast.run(&send, &mut vl, &mut vr);
        }
        for i in 0..BLOCK {
            let x = self.smear.run((d.hall[i] + (el[i] + er[i]) * 0.2) * (1.0 - into));
            let (hl, hr) = self.hall.run(x);
            let mut a = d.l[i] + el[i] * 0.8 + hl * wet + vl[i];
            let mut b = d.r[i] + er[i] * 0.8 + hr * wet + vr[i];
            a = self.wet[0][0].lp(a);
            a = self.wet[0][1].lp(a);
            b = self.wet[1][0].lp(b);
            b = self.wet[1][1].lp(b);
            let t = i as f32 / BLOCK as f32;
            let g = (gain[0] + (gain[1] - gain[0]) * t) * (ride[0] + (ride[1] - ride[0]) * t) * LEVEL;
            l[i] += a * g;
            r[i] += b * g;
        }
    }

    /// Whether it is between pieces.
    pub fn resting(&self) -> bool {
        matches!(self.state, State::Rest(_))
    }
}

/// The whole score's level at full gain, set so that a calm piece is about
/// -24 dBFS and nothing reaches the mixer's ceiling
/// (`tests::every_scene_is_heard_and_none_clips`).
const LEVEL: f32 = 0.35;

/// The wall of guitars against the rest.
const WALL_LEVEL: f32 = 0.42;

#[cfg(test)]
mod tests;
