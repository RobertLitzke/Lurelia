//! The announcements: two lanes of words, each showing one at a time. A more
//! important one takes the lane and the one it pushed out comes back after
//! it; one about the same thing as another (`Say::key`) replaces it; one
//! that has waited too long is dropped.
//!
//! The lanes run whether juice is on or off. Off, they show only the lines
//! the player needs (`Say::needed`), as plain text, so turning juice off
//! never hides anything that matters.

use super::lettering::{Lettering, When};
use super::recipe::{Lane, SayDef};
use crate::render::hud::Hud;

/// The words of an announcement.
#[derive(Clone, Debug, PartialEq)]
pub struct Say {
    pub text: String,
    /// A smaller line under it, if not empty.
    pub sub: String,
    /// What it is about.
    pub key: &'static str,
    /// Shown even with juice off.
    pub needed: bool,
}

/// Waiting lines a lane keeps.
const WAITING: usize = 4;
/// With something waiting, a line is up for at least this long.
const LEAST_S: f32 = 0.8;
const FADE_S: f32 = 0.3;
/// How long after its words the line under them comes in, seconds.
const SUB_S: f32 = 0.12;
/// The least gap between the two, in HUD units: the letters of some styles
/// wave about or stand crooked.
const SUB_GAP: f32 = 2.0;
/// The size and colour of a plain line, as `Game::note` draws its own.
const PLAIN: f32 = 1.5;

#[derive(Clone, Debug)]
struct Line {
    say: Say,
    def: SayDef,
    /// How it is lettered, and a colour in place of the style's. None for
    /// a style the library lacks: plain type.
    look: Option<Lettering>,
    ink: Option<[f32; 3]>,
    age: f32,
    waited: f32,
}

#[derive(Default)]
struct Queue {
    now: Option<Line>,
    next: Vec<Line>,
}

impl Queue {
    fn push(&mut self, l: Line) {
        self.next.retain(|w| w.say.key != l.say.key);
        match &self.now {
            Some(n) if n.say.key != l.say.key && l.def.priority <= n.def.priority => {
                self.next.push(l);
                if self.next.len() > WAITING {
                    // The least important goes, the oldest of those first.
                    if let Some(i) = (0..self.next.len()).min_by_key(|&i| (self.next[i].say.needed, self.next[i].def.priority)) {
                        self.next.remove(i);
                    }
                }
            }
            _ => {
                let was = self.now.replace(l);
                let key = self.now.as_ref().map(|n| n.say.key);
                // Pushed out before it could be read: it comes back.
                if let Some(w) = was.filter(|w| Some(w.say.key) != key && w.age < LEAST_S) {
                    self.next.insert(0, Line { age: 0.0, ..w });
                }
            }
        }
    }

    fn step(&mut self, dt: f32, plain: bool) {
        // What is not drawn takes no turn.
        self.next.retain(|w| !plain || w.say.needed);
        if plain && self.now.as_ref().is_some_and(|n| !n.say.needed) {
            self.now = None;
        }
        for w in &mut self.next {
            w.waited += dt;
        }
        self.next.retain(|w| w.waited < w.def.expire_s);
        if let Some(n) = &mut self.now {
            n.age += dt;
            let cut = !self.next.is_empty() && n.age >= LEAST_S;
            if n.age >= n.def.hold_s + FADE_S || cut {
                self.now = None;
            }
        }
        if self.now.is_none() && !self.next.is_empty() {
            let best = self.next.iter().map(|w| w.def.priority).max().unwrap_or(0);
            if let Some(i) = self.next.iter().position(|w| w.def.priority == best) {
                self.now = Some(self.next.remove(i));
            }
        }
    }
}

#[derive(Default)]
pub struct Announcer {
    banner: Queue,
    callout: Queue,
}

impl Announcer {
    pub fn say(&mut self, say: Say, def: SayDef, look: Option<Lettering>, ink: Option<[f32; 3]>) {
        if def.clears {
            self.callout = Queue::default();
        }
        let lane = match def.lane {
            Lane::Banner => &mut self.banner,
            Lane::Callout => &mut self.callout,
        };
        lane.push(Line { say, def, look, ink, age: 0.0, waited: 0.0 });
    }

    /// `level` is the announcements' share: 0 is plain text.
    pub fn step(&mut self, dt: f32, level: f32) {
        self.banner.step(dt, level <= 0.0);
        self.callout.step(dt, level <= 0.0);
    }

    /// What each lane shows at `level`: the banner's words, the callout's.
    #[cfg(test)]
    pub fn showing(&self, level: f32) -> [Option<&str>; 2] {
        [&self.banner, &self.callout].map(|q| q.now.as_ref().filter(|n| level > 0.0 || n.say.needed).map(|n| n.say.text.as_str()))
    }

    pub fn draw(&self, hud: &mut Hud, level: f32, ahead: f32, w: f32, h: f32, s: f32) {
        for (q, y) in [(&self.banner, 0.13), (&self.callout, 0.24)] {
            if let Some(n) = q.now.as_ref().filter(|n| level > 0.0 || n.say.needed) {
                line(hud, n, level, ahead, w, (h * y).floor(), s);
            }
        }
    }
}

fn line(hud: &mut Hud, n: &Line, level: f32, ahead: f32, w: f32, y: f32, s: f32) {
    let a = ((n.def.hold_s + FADE_S - n.age) / FADE_S).clamp(0.0, 1.0);
    let centred = |hud: &mut Hud, y: f32, size: f32, ink: [f32; 4], text: &str| {
        // A long line is set smaller rather than run off the screen.
        let size = size * (w * 0.8 / Hud::text_width(text, size).max(1.0)).min(1.0);
        hud.label((w * 0.5 - Hud::text_width(text, size) * 0.5).floor(), y, size, ink, text);
    };
    if level <= 0.0 {
        let text = if n.say.sub.is_empty() { n.say.text.clone() } else { format!("{}   {}", n.say.text, n.say.sub) };
        centred(hud, y, s * PLAIN, [1.0, 1.0, 1.0, a], &text);
        return;
    }
    let size = s * (PLAIN + (n.def.size - PLAIN) * level);
    if let Some(look) = &n.look {
        let age = n.age + ahead;
        let when = When { age, left: n.def.hold_s + FADE_S - age, out_s: FADE_S, motion: level };
        // A long line is set smaller rather than run off the screen.
        let fit = |size: f32, text: &str| size * (w * 0.84 / look.measure(size, text).max(1.0)).min(1.0);
        let big = fit(size, &n.say.text);
        let x = (w - look.measure(big, &n.say.text)) * 0.5;
        // Its capitals' feet where a plain line's would be.
        look.draw(hud, x, y + 6.4 * size, big, n.ink, 1.0, when, &n.say.text);
        if !n.say.sub.is_empty() {
            // White, in after the words it is under, and it keeps still.
            let sub = Lettering { idle: Default::default(), shine_s: 0.0, rainbow: false, fill: [[255; 3], [235, 235, 245]], ..*look };
            let small = fit(s * PLAIN * 1.1, &n.say.sub);
            let x = (w - sub.measure(small, &n.say.sub)) * 0.5;
            let when = When { age: (age - SUB_S).max(0.0), ..when };
            // Clear of the words' shadow, however large they are set.
            let below = look.reach(size).1 + SUB_GAP * s + sub.reach(small).0;
            sub.draw(hud, x, y + 6.4 * size + below, small, None, 1.0, when, &n.say.sub);
        }
        return;
    }
    let ink = n.ink.unwrap_or([1.0; 3]);
    centred(hud, y, size, [ink[0], ink[1], ink[2], a], &n.say.text);
    if !n.say.sub.is_empty() {
        centred(hud, y + 10.0 * size, s * PLAIN, [1.0, 1.0, 1.0, a * 0.95], &n.say.sub);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn say(a: &mut Announcer, text: &str, key: &'static str, priority: u8, needed: bool) {
        a.say(Say { text: text.into(), sub: String::new(), key, needed }, SayDef { priority, ..Default::default() }, None, None);
    }

    fn run(a: &mut Announcer, secs: f32, level: f32) {
        for _ in 0..(secs / DT) as usize {
            a.step(DT, level);
        }
    }

    #[test]
    fn a_warning_interrupts_and_what_it_interrupted_comes_back() {
        let mut a = Announcer::default();
        say(&mut a, "PASSED BLUE", "place", 1, false);
        run(&mut a, 0.2, 1.0);
        say(&mut a, "ROCKET", "lock", 5, true);
        assert_eq!(a.showing(1.0)[1], Some("ROCKET"));
        say(&mut a, "REPAIRED", "repair", 0, true);
        assert_eq!(a.showing(1.0)[1], Some("ROCKET"), "a lesser line took the lane");
        run(&mut a, 1.0, 1.0);
        assert_eq!(a.showing(1.0)[1], Some("PASSED BLUE"));
        run(&mut a, 1.0, 1.0);
        assert_eq!(a.showing(1.0)[1], Some("REPAIRED"));
        run(&mut a, 3.0, 1.0);
        assert_eq!(a.showing(1.0)[1], None);
    }

    #[test]
    fn the_same_subject_replaces_and_a_stale_line_is_dropped() {
        let mut a = Announcer::default();
        say(&mut a, "PASSED BLUE", "place", 1, false);
        say(&mut a, "PASSED GREEN", "place", 1, false);
        assert_eq!(a.showing(1.0)[1], Some("PASSED GREEN"));
        // Held up by one warning after another, the line it waits behind
        // goes out of date.
        say(&mut a, "REPAIRED", "repair", 0, true);
        for _ in 0..6 {
            say(&mut a, "ROCKET", "lock", 5, true);
            run(&mut a, 0.5, 1.0);
        }
        run(&mut a, 1.0, 1.0);
        assert_ne!(a.showing(1.0)[1], Some("REPAIRED"));
    }

    #[test]
    fn with_juice_off_only_what_is_needed_shows_and_nothing_holds_it_up() {
        let mut a = Announcer::default();
        say(&mut a, "PASSED BLUE", "place", 5, false);
        say(&mut a, "ROCKET", "lock", 1, true);
        assert_eq!(a.showing(0.0)[1], None);
        a.step(DT, 0.0);
        assert_eq!(a.showing(0.0)[1], Some("ROCKET"));
    }
}
