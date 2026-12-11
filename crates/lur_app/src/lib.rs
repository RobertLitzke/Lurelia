//! What a small game on these crates runs in: a window, input, a fixed-step
//! clock and clickable buttons. It can also run without a window, for
//! screenshots, and time itself in real time (`meter`). A game implements
//! `Game` and calls `run`. The prototypes in `protos/` use it.
//!
//! Lurelia has its own window and frame loop (src/main.rs), which know its
//! screens, its settings and how its worlds load.

mod headless;
pub mod meter;
mod window;

use glam::Vec2;
use lur_render::SceneRenderer;
use lur_scene::{Air, Camera, Sun};
use lur_ui::hud::Hud;
use lur_ui::widgets;
use std::collections::HashSet;
pub use winit::keyboard::KeyCode as Key;

/// What the frame's input is. Positions are in pixels.
#[derive(Clone, Default, Debug)]
pub struct Input {
    pub size: Vec2,
    pub mouse: Vec2,
    /// How far the mouse has moved since the last frame.
    pub drag: Vec2,
    /// Left, right and middle.
    pub down: [bool; 3],
    pub pressed: [bool; 3],
    pub released: [bool; 3],
    pub wheel: f32,
    pub keys: HashSet<Key>,
    pub keys_pressed: HashSet<Key>,
}

impl Input {
    /// Where the mouse is on the screen, 0 to 1.
    pub fn uv(&self) -> Vec2 {
        self.mouse / self.size.max(Vec2::ONE)
    }

    pub fn aspect(&self) -> f32 {
        self.size.x / self.size.y.max(1.0)
    }

    /// 1, 0 or -1 for a pair of keys.
    pub fn axis(&self, less: Key, more: Key) -> f32 {
        self.keys.contains(&more) as i32 as f32 - self.keys.contains(&less) as i32 as f32
    }

    /// Forget what only lasted a frame.
    fn next_frame(&mut self) {
        (self.pressed, self.released, self.wheel, self.drag) = ([false; 3], [false; 3], 0.0, Vec2::ZERO);
        self.keys_pressed.clear();
    }
}

/// Buttons drawn and clicked in one call. `over` is true when the mouse is
/// over any of it, so that the game can leave those clicks alone.
pub struct Ui<'a> {
    pub hud: &'a mut Hud,
    pub input: &'a Input,
    pub over: bool,
    pub u: f32,
}

impl<'a> Ui<'a> {
    pub fn new(hud: &'a mut Hud, input: &'a Input) -> Self {
        // The shared buttons are sized for a title screen. A toolbar's are
        // drawn at a smaller unit.
        let u = widgets::unit(input.size.x, input.size.y) * 0.6;
        Self { hud, input, over: false, u }
    }

    fn inside(&self, [x, y, w, h]: [f32; 4]) -> bool {
        let m = self.input.mouse;
        m.x >= x && m.y >= y && m.x < x + w && m.y < y + h
    }

    /// A panel that stops clicks going through it.
    pub fn panel(&mut self, r: [f32; 4]) {
        self.over |= self.inside(r);
        self.hud.rect(r[0], r[1], r[2], r[3], lur_ui::hud::with_a(widgets::pal().plum, 0.72));
    }

    /// Draw a button, and say whether it was clicked.
    pub fn button(&mut self, r: [f32; 4], label: &str, on: bool) -> bool {
        let hover = self.inside(r);
        self.over |= hover;
        widgets::button(self.hud, r, label, on || hover, self.u);
        hover && self.input.pressed[0]
    }

    /// A row of buttons from the left, and which was clicked.
    pub fn row(&mut self, x: f32, y: f32, labels: &[(&str, bool)]) -> Option<usize> {
        let (h, pad, t) = (widgets::button_height(self.u), 0.6 * self.u, widgets::button_type(self.u));
        let mut at = x;
        let mut hit = None;
        for (i, (label, on)) in labels.iter().enumerate() {
            let w = (Hud::measure(t, label) + 2.4 * self.u).round();
            if self.button([at, y, w, h], label, *on) {
                hit = Some(i);
            }
            at += w + pad;
        }
        hit
    }
}

/// What a frame is drawn from, given back by `Game::frame`.
pub struct Picture {
    pub camera: Camera,
    pub sun: Sun,
    pub air: Air,
    pub changes: u64,
    pub shadows: bool,
}

pub struct FrameIn<'a> {
    pub input: &'a Input,
    /// Real seconds since the last frame, whatever the game's speed.
    pub dt: f32,
    /// Real seconds since the start.
    pub time: f32,
    /// How far between the last step (0) and the next (1) this frame is.
    pub alpha: f32,
}

pub trait Game: Sized {
    const TITLE: &'static str;
    /// Seconds of the game's time to a step.
    const STEP: f32;

    fn new(r: &mut SceneRenderer, opts: &Opts) -> Self;
    /// How fast the game's time runs; 0 is paused. Frames go on regardless.
    fn speed(&self) -> f32;
    fn tick(&mut self);
    /// Take the input, give `r.meshes` its copies, and draw the HUD.
    fn frame(&mut self, r: &mut SceneRenderer, f: &FrameIn, hud: &mut Hud) -> Picture;
    /// Named numbers for the headless report.
    fn report(&self) -> Vec<(&'static str, f64)>;
    /// The input for frame `n` of a headless run, for scripted play.
    fn script(&self, _n: u32, _input: &mut Input) {}
}

/// Turns real time into fixed steps.
struct Clock {
    step: f32,
    owed: f32,
    /// Game seconds due in the last frame, and those run.
    due: f32,
    ran: f32,
}

impl Clock {
    fn new(step: f32) -> Self {
        Self { step, owed: 0.0, due: 0.0, ran: 0.0 }
    }

    /// Run the steps that are due, and say how far it is to the next. After a
    /// long stall it drops time rather than trying to catch up.
    fn run<G: Game>(&mut self, game: &mut G, dt: f32) -> f32 {
        (self.due, self.ran) = (dt * game.speed(), 0.0);
        self.owed += self.due.min(self.step * 8.0);
        while self.owed >= self.step {
            game.tick();
            self.owed -= self.step;
            self.ran += self.step;
        }
        (self.owed / self.step).clamp(0.0, 1.0)
    }
}

/// The command line. Anything else is `--name value`, for the game to read.
#[derive(Clone, Debug)]
pub struct Opts {
    pub size: (u32, u32),
    pub samples: u32,
    /// Run without a window for this many frames, then report.
    pub headless: Option<u32>,
    /// Run in real time for this many seconds with no vsync, in a window
    /// unless headless, and report the frame rate (`meter`).
    pub time: Option<f32>,
    pub shot: Option<String>,
    rest: Vec<(String, String)>,
}

impl Opts {
    fn parse(args: impl Iterator<Item = String>) -> Opts {
        let mut o = Opts { size: (1600, 900), samples: 4, headless: None, time: None, shot: None, rest: Vec::new() };
        let mut args = args.peekable();
        while let Some(a) = args.next() {
            let name = a.trim_start_matches("--").to_string();
            let value = args.next_if(|v| !v.starts_with("--")).unwrap_or_default();
            match name.as_str() {
                "size" => {
                    if let Some((w, h)) = value.split_once('x') {
                        o.size = (w.parse().unwrap_or(1600), h.parse().unwrap_or(900));
                    }
                }
                "msaa" => o.samples = value.parse().unwrap_or(4),
                "headless" => o.headless = Some(value.parse().unwrap_or(120)),
                "time" => o.time = Some(value.parse().unwrap_or(30.0)),
                "shot" => o.shot = Some(value),
                _ => o.rest.push((name, value)),
            }
        }
        o
    }

    pub fn get<T: std::str::FromStr>(&self, name: &str) -> Option<T> {
        self.rest.iter().find(|(n, _)| n == name)?.1.parse().ok()
    }

    pub fn has(&self, name: &str) -> bool {
        self.rest.iter().any(|(n, _)| n == name)
    }
}

/// Run a game, in a window or without one.
pub fn run<G: Game + 'static>() {
    let opts = Opts::parse(std::env::args().skip(1));
    match opts.headless {
        Some(_) if opts.time.is_some() => headless::time::<G>(&opts),
        Some(frames) => headless::run::<G>(&opts, frames),
        None => window::run::<G>(opts),
    }
}
