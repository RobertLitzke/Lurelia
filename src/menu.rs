//! The screens around the game: the title screen with screenshots cycling
//! behind the logo, the world list, settings, the loading screen and the pause
//! menu. They are drawn with the HUD; main.rs owns the window and decides what
//! each choice does. Settings that belong to the player rather than to a world
//! (fullscreen, style, view distance...) are kept in `settings.json` in the
//! save folder.

use crate::juice::{Channel, Context};
use crate::render::Renderer;
pub(crate) use crate::widgets::{border, button, button_height, button_type, heading_type, italic, line_type};
pub use crate::widgets::{dim, draw_controls, draw_dropdown, draw_menu, pal, scale, soften, unit, Menu, Place};
use lur_ui::font::{hex, Face};
use lur_ui::hud::{with_a, Hud, Ink, Type, BACKDROP_H, BACKDROP_W};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::thread::JoinHandle;

/// The game's name (the window title; the title screen shows the logo).
pub const TITLE: &str = "Lurelia";

/// The player's settings, shared by every world.
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub fullscreen: bool,
    /// Style, shadows, sloped ground, the stats and the minimap: what a game
    /// is handed when it starts and changes in play (`game::Settings`).
    #[serde(flatten)]
    pub settings: crate::game::Settings,
    /// Antialiasing samples: 4, 2 or 1 (off). Applies when the game starts.
    #[serde(default = "default_msaa")]
    pub msaa: u32,
    /// Full-detail radius in metres; applies when a world loads.
    pub view: f32,
    pub vsync: bool,
    /// With vsync off, present in mailbox mode ("Fast" on the VSYNC line):
    /// no tearing, and on most drivers the loop settles at the refresh rate
    /// instead of running at an uneven rate past it.
    pub mailbox: bool,
    /// The most frames a second while vsync is off; 0 for no cap.
    pub fps_cap: u32,
    /// A launch choice this build cannot read takes its default and leaves
    /// the other settings alone. What CONTINUE opens: the world, the way of playing it and its options
    /// (src/launch.rs).
    #[serde(deserialize_with = "crate::util::or_default")]
    pub last: crate::launch::Launch,
    /// Sound on or off, and the volume of each bus (src/sound).
    pub sound: crate::sound::Levels,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs {
            fullscreen: true,
            settings: crate::game::Settings::default(),
            msaa: default_msaa(),
            view: 128.0,
            vsync: false,
            mailbox: false,
            fps_cap: 0,
            last: crate::launch::Launch::default(),
            sound: crate::sound::Levels::default(),
        }
    }
}

fn default_msaa() -> u32 {
    4
}

/// The antialiasing sample counts SETTINGS steps through. 4x costs 0.4 to
/// 0.75 ms of GPU time a frame. 2x is not offered: on a 3060 it measured no
/// cheaper than 4x and looks worse, so the choice is off or 4x. A settings
/// file that still says 2 lands on 4 (see `step`).
pub const SAMPLES: [u32; 2] = [1, 4];

/// The frame caps SETTINGS steps through; 0 is off.
pub const FPS_CAPS: [u32; 8] = [0, 30, 60, 90, 120, 144, 165, 240];

/// The view distances SETTINGS steps through.
pub const VIEWS: [f32; 5] = [64.0, 96.0, 128.0, 192.0, 256.0];

impl Prefs {
    fn path(save_dir: &Path) -> PathBuf {
        save_dir.join("settings.json")
    }

    pub fn load(save_dir: &Path) -> Prefs {
        // A file that is there and will not parse is set aside before the
        // defaults stand in for it: the next change to any setting saves, and
        // that used to be the end of every setting in the old file.
        let path = Self::path(save_dir);
        let mut p: Prefs = match std::fs::read_to_string(&path) {
            Ok(t) => serde_json::from_str(&t).unwrap_or_else(|e| {
                crate::util::set_aside(&path, format_args!("{e}; starting from the default settings"));
                Prefs::default()
            }),
            Err(_) => Prefs::default(),
        };
        // A file written when 2x was on offer: snap it to the nearest count
        // still offered, so the line reads what is running.
        if !SAMPLES.contains(&p.msaa) {
            p.msaa = if p.msaa <= 1 { 1 } else { 4 };
        }
        p
    }

    pub fn save(&self, save_dir: &Path) {
        let _ = std::fs::create_dir_all(save_dir);
        if let Ok(t) = serde_json::to_string_pretty(self) {
            // Written beside the file and moved over it, so a crash halfway
            // leaves the old settings rather than half of the new ones.
            let path = Self::path(save_dir);
            let tmp = path.with_extension("tmp");
            if let Err(e) = std::fs::write(&tmp, t).and_then(|_| std::fs::rename(&tmp, &path)) {
                eprintln!("settings: {e}");
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Setting {
    Fullscreen,
    Style,
    Shadows,
    Slopes,
    Feathers,
    Msaa,
    View,
    Vsync,
    FpsCap,
    Stats,
    Sound,
    Volume,
    Ambience,
    Effects,
    Wildlife,
    MusicOn,
    Music,
    /// Juice as a whole for one way of playing, and one kind of effect
    /// (juice/).
    Juice(Context),
    JuiceLevel(Channel),
    DamageNumbers,
    SlowMotion,
    /// The arena's replay of the player's death through the killer's eyes.
    KillCamera,
    /// People in the towns while exploring.
    Townspeople,
}

/// What a menu line does when chosen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Choice {
    /// Open the world CONTINUE names again, where it was left.
    Continue,
    /// MISSIONS (src/missions), and a line of it: a kind and an index
    /// (`missions::decode`).
    Missions,
    Mission(u16),
    /// PLAY: a card for each way to play (playmenu.rs).
    Play,
    /// One of PLAY's cards, by its place in `playmenu::Way::ALL`.
    PlayMode(u8),
    /// A world's card on the explore, zombies or arena grid (worldmenu.rs),
    /// and the GAME line of its page.
    WorldCard(u8),
    PageGame,
    /// One of the arena's cups, on its grid ahead of the worlds: play it.
    ArenaCup(u8),
    /// The launch screen: every world, every game and their options.
    Open,
    /// Step the launch screen's world, mode, or one of its option lines.
    LaunchWorld,
    LaunchMode,
    LaunchOpt(u8),
    /// Go, with what the launch screen says.
    Start,
    /// Put this world and game's options back as the world wrote them.
    LaunchReset,
    /// Open the mutators page (`mutator_items`), and tick or untick one of
    /// its lines, by its place in `mutators::offered`.
    LaunchMutators,
    Mutator(u8),
    /// The kart screens (racemenu.rs): the events, then one by its place in
    /// `racemenu::Event::ALL`.
    RaceSetup,
    KartEvent(u8),
    /// This cup, or this course, on to the driver (or straight to the race
    /// options where the course isn't raced in karts).
    CupPick(u8),
    RaceCourse(u8),
    /// Move the pick on a row of cards one card left (false) or right.
    RaceShift(bool),
    /// Take this driver (an index into `launch::drivers`), on to the kart.
    RaceDriver(u8),
    /// Take this kart (an index into `launch::KARTS`) and race.
    RaceKart(u8),
    /// On from the kart to the event's options (laps, rivals, class...).
    RaceMore,
    /// Put the race being run back on its grid, from the pause menu.
    RaceRestart,
    /// A line of an open dropdown: the world, or the game, at this index.
    ChooseWorld(u8),
    ChooseMode(u8),
    Settings,
    /// SETTINGS, its JUICE page.
    Juice,
    Controls,
    Quit,
    Resume,
    Save,
    MainMenu,
    Set(Setting),
    Back,
    // ---- the LOOK page (lookpage.rs) ----
    /// Open the LOOK page, or one of its groups (0 = the group list).
    Look(u8),
    /// Step one of lookpage::KNOBS.
    Knob(u8),
    /// Step one of the renderer's experiments (render/exp.rs).
    Exp(u8),
    /// A colour: open the picker on it (lookpage swatch code). Left and right
    /// move a gradient stop along its strip instead.
    Stop(u8),
    AddStop(u8),
    DelStop(u8),
    /// Hue, saturation or value inside the picker.
    Pick(u8),
    /// Close the picker, back to the group it was opened from.
    PickDone,
    /// Write the look back to library/looks/<style>.json.
    Export,
    /// Write what differs from the style file to this world's own
    /// look.json: 0 for every style, 1 for this style alone.
    ExportWorld(u8),
    /// Throw the edits away and read the look file again.
    ResetLook,
    // ---- the EDIT page (src/editor) ----
    /// Open the EDIT page from a menu that may have no world behind it:
    /// load one first if that is the case, then open the page on it.
    OpenEdit,
    /// Open the EDIT page, or one of its groups (0 = the front page).
    EditPage(u8),
    /// Creatures or plants.
    EditKind,
    /// Which entry of that kind.
    EditEntry,
    /// Roll another individual.
    EditRegen,
    /// Which age the subject is shown at.
    EditAge,
    /// What the subject is doing: a pose it holds, or loose in the world.
    EditPose,
    /// The grey platform, or the world's own ground.
    EditGrid,
    /// The studio's fixed light, or the world's.
    EditLight,
    /// Step one of the entry's fields (`editor::knobs`).
    EditKnob(u8),
    /// Open the picker on one of the entry's colours: which heading it sits
    /// under, and which of that heading's colours it is.
    EditColour(u8, u8),
    /// Write the entry back to its file.
    EditExport,
    /// Read the entry's file again, losing the edits.
    EditReload,
    /// A line of a list the EDIT page has dropped open.
    EditChoose(u16),
}

/// A line of one of these menus, and of the LOOK and EDIT pages' forms.
pub type Item = crate::widgets::Item<Choice>;
pub type Row = crate::form::Row<Choice>;

/// How a world's folder name is shown.
pub fn world_title(name: &str) -> String {
    if name == "random" {
        "RANDOM ISLAND".to_string()
    } else if let Some(t) = crate::launch::info(name).title {
        t.to_uppercase()
    } else {
        name.replace('_', " ").to_uppercase()
    }
}

pub fn title_items(prefs: &Prefs) -> Vec<Item> {
    vec![
        Item {
            note: Some(launch_words(&prefs.last)),
            help: "The world you were last in, as you left it.",
            ..Item::new("CONTINUE", Choice::Continue)
        },
        Item {
            help: "Explore a world, race karts, fight in an arena, or cross a world full of zombies.",
            ..Item::new("PLAY", Choice::Play)
        },
        Item {
            help: "The kart adventure, and challenges for the karts and the arena.",
            ..Item::new("MISSIONS", Choice::Missions)
        },
        Item {
            help: "The studio: a creature or a plant on a platform, with its library entry beside it.",
            ..Item::new("CREATURES AND PLANTS", Choice::OpenEdit)
        },
        Item::new("SETTINGS", Choice::Settings),
        Item::new("CONTROLS", Choice::Controls),
        Item::new("QUIT", Choice::Quit),
    ]
}

/// The pause menu; in a race, with the race's own lines under RESUME.
/// What is being played, for the pause menu's own lines: a race, or a
/// match on the PLAY card `way` (the arena's, or the zombie round's).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Paused {
    Other,
    Race,
    Match { way: u8 },
}

pub fn pause_items(playing: Paused) -> Vec<Item> {
    let mut out = vec![Item::new("RESUME", Choice::Resume)];
    match playing {
        Paused::Race => {
            out.push(Item::new("RESTART RACE", Choice::RaceRestart));
            out.push(Item::new("CHANGE RACE", Choice::RaceSetup));
        }
        // The race's restart is any activity's `restart`.
        Paused::Match { way } => {
            out.push(Item::new("RESTART MATCH", Choice::RaceRestart));
            out.push(Item::new("CHANGE MAP", Choice::PlayMode(way)));
        }
        Paused::Other => {}
    }
    out.extend([
        Item::new("SAVE", Choice::Save),
        Item::new("SETTINGS", Choice::Settings),
        Item::new("LOOK AND COLOUR", Choice::Look(0)),
        Item::new("CREATURES AND PLANTS", Choice::OpenEdit),
        Item::new("CONTROLS", Choice::Controls),
        Item::new("BACK TO MAIN MENU", Choice::MainMenu),
        Item::new("EXIT GAME", Choice::Quit),
    ]);
    out
}

/// The launch screen: the game, a world that offers it, the options those
/// two put on offer, and GO. The game comes first because it decides which
/// worlds are on the list. `here` is the world on screen now, if any, so a
/// line can say so.
pub fn launch_items(l: &crate::launch::Launch, here: Option<&str>) -> Vec<Item> {
    let game = l.def();
    let mut out = vec![
        Item {
            help: game.help.as_str(),
            ..Item::drop("GAME", Choice::LaunchMode, game.title.clone())
        },
        Item {
            note: (here == Some(l.world.as_str())).then(|| "here now".to_string()),
            help: Some(crate::launch::info(&l.world).foot).filter(|f| !f.is_empty()).unwrap_or("Which world to open."),
            ..Item::drop("WORLD", Choice::LaunchWorld, world_title(&l.world))
        },
    ];
    for (i, o) in l.opts().iter().enumerate() {
        out.push(Item {
            help: o.help,
            changed: l.changed(o),
            sub: l.sub(o),
            ..Item::value(&o.label, Choice::LaunchOpt(i as u8), l.value(o))
        });
    }
    // A match's mutators, ticked on a page of their own.
    if !crate::mutators::offered(game.kind).is_empty() {
        let on = l.mutators();
        let value = if on.is_empty() { "None".to_string() } else { crate::mutators::titles(&on, game.kind).to_lowercase() };
        out.push(Item {
            help: "Changes to the match, as many as you like: low gravity, vampire, the relic and more.",
            changed: !on.is_empty(),
            ..Item::drop("MUTATORS", Choice::LaunchMutators, capitalise_first(&value))
        });
    }
    out.push(Item {
        help: "Open the world with these settings.",
        ..Item::button("GO", Choice::Start)
    });
    out.push(Item::button("BACK", Choice::Back));
    out.push(Item {
        help: "Put every line above back to what this world and game start with.",
        ..Item::button("DEFAULTS", Choice::LaunchReset)
    });
    out
}

/// "the relic, vampire" -> "The relic, vampire": a value in the menu's voice.
pub fn capitalise_first(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// The mutators page: a line for each mutator the game can be played with,
/// On or Off, and DONE. One that clashes with a mutator already on is faint
/// and cannot be ticked until that one is off.
pub fn mutator_items(l: &crate::launch::Launch) -> Vec<Item> {
    let kind = l.def().kind;
    let on = l.mutators();
    let mut out: Vec<Item> = crate::mutators::offered(kind)
        .into_iter()
        .enumerate()
        .map(|(i, m)| {
            let ticked = on.contains(&m.name);
            let free = ticked || l.mutator_free(&m.name);
            Item {
                help: m.help(),
                changed: ticked,
                dim: !free,
                sub: (!free).then(|| "clashes with one that is on".to_string()),
                ..Item::value(&m.title, Choice::Mutator(i as u8), if ticked { "On" } else { "Off" }.to_string())
            }
        })
        .collect();
    out.push(Item::button("DONE", Choice::Back));
    out
}

/// The lines of an open dropdown: every game some world offers, or every
/// world that offers the game in force. `which` is the row it hangs from:
/// 0 for the game and 1 for the world.
pub fn drop_items(l: &crate::launch::Launch, which: u8) -> Vec<Item> {
    if which == 1 {
        l.world_rows()
            .iter()
            .enumerate()
            .map(|(i, r)| Item {
                group: r.head,
                help: crate::launch::info(&r.world).foot,
                ..Item::new(&world_title(&r.world), Choice::ChooseWorld(i as u8))
            })
            .collect()
    } else {
        crate::launch::all_games()
            .iter()
            .enumerate()
            .map(|(i, g)| Item {
                help: g.help.as_str(),
                ..Item::new(&g.title, Choice::ChooseMode(i as u8))
            })
            .collect()
    }
}

/// Where a dropdown's list stands open now: the row it hangs under and the
/// line of that row that is picked.
pub fn drop_at(l: &crate::launch::Launch, which: u8) -> usize {
    if which == 1 {
        l.world_rows().iter().position(|r| r.world == l.world).unwrap_or(0)
    } else {
        let now = l.def();
        crate::launch::all_games().iter().position(|g| g.name == now.name).unwrap_or(0)
    }
}

/// "Glassfall, explore" for the note beside CONTINUE.
pub fn launch_words(l: &crate::launch::Launch) -> String {
    format!("{}, {}", world_words(&l.world), l.def().title.to_lowercase())
}

/// The antialiasing line's value. The renderer reads it when it is made, so a
/// choice that differs from what is running waits for the next start.
fn msaa_label(n: u32, now: u32) -> String {
    let v = if n <= 1 { "Off".to_string() } else { format!("{n}x") };
    if n == now {
        v
    } else {
        format!("{v}, next start")
    }
}

/// The VSYNC line's values: off (immediate, can tear), fast (mailbox: no
/// tearing, the newest frame shown at each refresh) and on (FIFO).
const SYNCS: [&str; 3] = ["Off", "Fast", "On"];

fn sync_index(p: &Prefs) -> usize {
    if p.vsync {
        2
    } else if p.mailbox {
        1
    } else {
        0
    }
}

/// The frame cap line's value. Vsync paces the frames itself, so the cap
/// waits for it to be off.
fn fps_cap_label(cap: u32, vsync: bool) -> String {
    match (cap, vsync) {
        (0, _) => "Off".to_string(),
        (n, false) => format!("{n} fps"),
        (n, true) => format!("{n} fps, with vsync off"),
    }
}

/// `msaa_now` is the sample count the renderer is actually running.
pub fn settings_items(p: &Prefs, in_world: bool, msaa_now: u32) -> Vec<Item> {
    let on = |b: bool| if b { "On" } else { "Off" }.to_string();
    let set = |label: &str, s: Setting, v: String| Item::value(label, Choice::Set(s), v);
    let view = if in_world { format!("{:.0} m, next load", p.view) } else { format!("{:.0} m", p.view) };
    vec![
        set("FULLSCREEN", Setting::Fullscreen, on(p.fullscreen)),
        set("STYLE", Setting::Style, soften(&p.settings.style.name().to_uppercase())),
        set("SHADOWS", Setting::Shadows, on(p.settings.shadows)),
        set("SLOPED GROUND", Setting::Slopes, on(p.settings.slopes)),
        set("FEATHERS", Setting::Feathers, on(p.settings.feathers)),
        set("ANTIALIASING", Setting::Msaa, msaa_label(p.msaa, msaa_now)),
        set("VIEW DISTANCE", Setting::View, view),
        set("VSYNC", Setting::Vsync, SYNCS[sync_index(p)].to_string()),
        set("FRAME CAP", Setting::FpsCap, fps_cap_label(p.fps_cap, p.vsync)),
        set("PERFORMANCE STATS", Setting::Stats, on(p.settings.show_stats)),
        set("KILL CAMERA", Setting::KillCamera, on(p.settings.kill_camera)),
        set("TOWNSPEOPLE", Setting::Townspeople, on(p.settings.townspeople)),
        Item::new("JUICE", Choice::Juice),
        set("SOUND", Setting::Sound, on(p.sound.on)),
        set("VOLUME", Setting::Volume, p.sound.volume.to_string()),
        set("AMBIENCE", Setting::Ambience, p.sound.ambience.to_string()),
        set("EFFECTS", Setting::Effects, p.sound.effects.to_string()),
        set("WILDLIFE", Setting::Wildlife, p.sound.wildlife.to_string()),
        set("MUSIC", Setting::MusicOn, on(p.sound.music_on)),
        set("MUSIC LEVEL", Setting::Music, p.sound.music.to_string()),
        Item::new("BACK", Choice::Back),
    ]
}

/// The line under the JUICE page.
pub const JUICE_FOOT: &str = "Announcements, effects and feedback; \\ in the game switches the one you are playing";

/// The JUICE page: which ways of playing have it, then how much of each
/// kind of effect they all get.
pub fn juice_items(j: &crate::juice::Settings) -> Vec<Item> {
    let mut out: Vec<Item> = Context::ALL
        .iter()
        .map(|&c| Item::value(c.title(), Choice::Set(Setting::Juice(c)), if j.on(c) { "On" } else { "Off" }.to_string()))
        .collect();
    out.extend(Channel::ALL.iter().map(|&c| Item::value(c.title(), Choice::Set(Setting::JuiceLevel(c)), j.level(c).name().to_string())));
    let on = |b: bool| if b { "On" } else { "Off" }.to_string();
    out.push(Item::value("DAMAGE NUMBERS", Choice::Set(Setting::DamageNumbers), on(j.damage_numbers)));
    out.push(Item::value("SLOW MOTION", Choice::Set(Setting::SlowMotion), on(j.slow_motion)));
    out.push(Item::new("BACK", Choice::Back));
    out
}

/// A level one step of ten up or down, held between 0 and 100.
fn tens(v: u8, dir: i32) -> u8 {
    (v as i32 / 10 * 10 + dir.signum() * 10).clamp(0, 100) as u8
}

/// Change a setting one step (`dir` +1 or -1). The caller applies it.
pub fn step(p: &mut Prefs, s: Setting, dir: i32) {
    match s {
        Setting::Fullscreen => p.fullscreen = !p.fullscreen,
        Setting::Style => p.settings.style = p.settings.style.next(),
        Setting::Shadows => p.settings.shadows = !p.settings.shadows,
        Setting::Slopes => p.settings.slopes = !p.settings.slopes,
        Setting::Feathers => p.settings.feathers = !p.settings.feathers,
        Setting::Msaa => {
            let n = SAMPLES.len() as i32;
            let at = SAMPLES.iter().position(|v| *v == p.msaa).unwrap_or(n as usize - 1) as i32;
            p.msaa = SAMPLES[(at + dir).rem_euclid(n) as usize];
        }
        Setting::Vsync => {
            let at = (sync_index(p) as i32 + dir).rem_euclid(SYNCS.len() as i32);
            (p.vsync, p.mailbox) = (at == 2, at == 1);
        }
        Setting::FpsCap => {
            let n = FPS_CAPS.len() as i32;
            let at = FPS_CAPS.iter().position(|v| *v >= p.fps_cap).unwrap_or(0) as i32;
            p.fps_cap = FPS_CAPS[(at + dir).rem_euclid(n) as usize];
        }
        Setting::Stats => p.settings.show_stats = !p.settings.show_stats,
        Setting::Sound => p.sound.on = !p.sound.on,
        // Levels step by ten and stop at the ends rather than wrapping: a
        // volume that jumps from 100 to 0 under a held key is a fright.
        Setting::Volume => p.sound.volume = tens(p.sound.volume, dir),
        Setting::Ambience => p.sound.ambience = tens(p.sound.ambience, dir),
        Setting::Effects => p.sound.effects = tens(p.sound.effects, dir),
        Setting::Wildlife => p.sound.wildlife = tens(p.sound.wildlife, dir),
        Setting::MusicOn => p.sound.music_on = !p.sound.music_on,
        Setting::Music => p.sound.music = tens(p.sound.music, dir),
        Setting::Juice(c) => p.settings.juice.toggle(c),
        Setting::JuiceLevel(c) => p.settings.juice.step(c, dir),
        Setting::DamageNumbers => p.settings.juice.damage_numbers = !p.settings.juice.damage_numbers,
        Setting::SlowMotion => p.settings.juice.slow_motion = !p.settings.juice.slow_motion,
        Setting::KillCamera => p.settings.kill_camera = !p.settings.kill_camera,
        Setting::Townspeople => p.settings.townspeople = !p.settings.townspeople,
        Setting::View => {
            let n = VIEWS.len() as i32;
            let at = VIEWS.iter().position(|v| (*v - p.view).abs() < 1.0).unwrap_or(2) as i32;
            p.view = VIEWS[(at + dir).rem_euclid(n) as usize];
        }
    }
}

/// A world's folder name in words, for notes: "Glassfall", "Random island".
pub fn world_words(name: &str) -> String {
    soften(&world_title(name))
}

/// The Lurelia logo, top left, its L on the menu's left edge.
pub fn draw_logo(hud: &mut Hud, w: f32, h: f32) {
    let u = unit(w, h);
    let lw = 36.0 * u;
    // The L's stem sits 7.3% in from the logo's own left edge.
    hud.logo((7.0 * u - lw * 0.073).round(), (5.0 * u).round(), lw, 1.0);
}

// ---------------------------------------------------------------------------
// Pictures behind the menus.

/// Seconds each picture is shown, and of the cross-fade into the next.
const HOLD: f32 = 9.0;
const FADE: f32 = 1.6;

/// Screenshots cycling behind the menus, cross-faded, with a slow push in.
/// Pictures are decoded and cropped to 16:9 on a background thread.
pub struct Slides {
    paths: Vec<PathBuf>,
    next: usize,
    loader: Option<JoinHandle<Option<Vec<u8>>>>,
    /// The slot showing now (0 or 1) and when it came in; None before the first.
    cur: Option<(usize, f32)>,
    /// The slot fading out, if any.
    prev: Option<usize>,
}

/// Every picture the menus can show: the player's screenshots and camera
/// photos, then each world's bundled pictures in `<world folder>/pictures/`.
/// `world` keeps only that world's.
pub fn picture_paths(world: Option<&str>) -> Vec<PathBuf> {
    let mut dirs = vec![PathBuf::from("screenshots"), PathBuf::from("photos")];
    match world {
        Some(w) => dirs.push(crate::worldload::world_dir(w).join("pictures")),
        None => dirs.extend(crate::launch::available().iter().map(|w| crate::worldload::world_dir(w).join("pictures"))),
    }
    let mut out = Vec::new();
    for (i, dir) in dirs.iter().enumerate() {
        let Ok(rd) = std::fs::read_dir(dir) else {
            continue;
        };
        let bundled = i >= 2;
        let mut v: Vec<PathBuf> = rd
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("png")))
            .filter(|p| {
                // A world's own folder holds only its pictures, whatever their names;
                // the player's are named world-0001.png.
                let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
                bundled || world.map_or(true, |w| stem == w || stem.strip_prefix(w).is_some_and(|r| r.starts_with('-')))
            })
            .collect();
        v.sort();
        out.extend(v);
    }
    out
}

impl Slides {
    pub fn new(mut paths: Vec<PathBuf>, seed: u64) -> Slides {
        // A different order each run: a small shuffle from the seed.
        let mut x = seed | 1;
        for i in (1..paths.len()).rev() {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            paths.swap(i, (x % (i as u64 + 1)) as usize);
        }
        let mut s = Slides {
            paths,
            next: 0,
            loader: None,
            cur: None,
            prev: None,
        };
        s.start_next();
        s
    }

    fn start_next(&mut self) {
        if self.paths.is_empty() || self.loader.is_some() {
            return;
        }
        let p = self.paths[self.next % self.paths.len()].clone();
        self.next += 1;
        self.loader = Some(std::thread::spawn(move || load_picture(&p)));
    }

    /// Bring in the next picture when it's time and ready. `t` is seconds
    /// since some fixed start.
    pub fn update(&mut self, renderer: &Renderer, t: f32) {
        let due = match self.cur {
            None => true,
            Some((_, since)) => t - since >= HOLD && self.paths.len() > 1,
        };
        if !due || !self.loader.as_ref().is_some_and(|l| l.is_finished()) {
            return;
        }
        let got = self.loader.take().and_then(|l| l.join().ok()).flatten();
        if let Some(px) = got {
            let slot = self.cur.map_or(0, |(s, _)| 1 - s);
            renderer.upload_backdrop(slot, &px);
            self.prev = self.cur.map(|(s, _)| s);
            self.cur = Some((slot, t));
        }
        if self.paths.len() > 1 || self.cur.is_none() {
            self.start_next();
        }
    }

    /// Show a different set of pictures (the launch screen, when the world
    /// on the line changes). The one on screen stays until the first of the
    /// new set is decoded, so stepping through the worlds crossfades rather
    /// than blinking to black.
    pub fn retarget(&mut self, paths: Vec<PathBuf>, seed: u64, t: f32) {
        let keep = self.cur.map(|(slot, _)| (slot, t - HOLD));
        *self = Slides::new(paths, seed);
        self.cur = keep;
    }

    /// Wait for the first picture (for headless screenshots of the menus).
    pub fn wait_first(&mut self, renderer: &Renderer) {
        if let Some(l) = self.loader.take() {
            if let Some(px) = l.join().ok().flatten() {
                renderer.upload_backdrop(0, &px);
                self.cur = Some((0, -100.0));
            }
        }
    }

    /// Draw the pictures over the whole window (black when there are none).
    pub fn draw(&self, hud: &mut Hud, w: f32, h: f32, t: f32) {
        hud.rect(0.0, 0.0, w, h, [0.03, 0.03, 0.04, 1.0]);
        let Some((slot, since)) = self.cur else {
            return;
        };
        // Cover the window at 16:9, pushing in 6% over a picture's life.
        let cover = |hud: &mut Hud, slot: usize, age: f32, alpha: f32| {
            let zoom = 1.0 + 0.06 * (age / (HOLD + FADE)).clamp(0.0, 1.0);
            let aspect = BACKDROP_W as f32 / BACKDROP_H as f32;
            let (mut bw, mut bh) = (w, w / aspect);
            if bh < h {
                bh = h;
                bw = h * aspect;
            }
            bw *= zoom;
            bh *= zoom;
            hud.backdrop(slot, (w - bw) * 0.5, (h - bh) * 0.5, bw, bh, alpha);
        };
        let age = t - since;
        let fade = (age / FADE).clamp(0.0, 1.0);
        if let (Some(p), true) = (self.prev, fade < 1.0) {
            cover(hud, p, age + HOLD, 1.0);
        }
        cover(hud, slot, age, fade);
    }
}

/// Decode a PNG and crop it to fill BACKDROP_W x BACKDROP_H, as sRGB RGBA.
pub fn load_picture(path: &Path) -> Option<Vec<u8>> {
    load_picture_at(path, BACKDROP_W as usize, BACKDROP_H as usize)
}

/// Decode a PNG and crop it to fill `dw` x `dh`, as sRGB RGBA.
pub fn load_picture_at(path: &Path, dw: usize, dh: usize) -> Option<Vec<u8>> {
    let file = std::fs::File::open(path).ok()?;
    let mut dec = png::Decoder::new(std::io::BufReader::new(file));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = dec.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let (sw, sh) = (info.width as usize, info.height as usize);
    let ch = match info.color_type {
        png::ColorType::Rgba => 4,
        png::ColorType::Rgb => 3,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Grayscale => 1,
        _ => return None,
    };
    let px = |x: usize, y: usize| -> [u8; 3] {
        let i = (y * sw + x) * ch;
        if ch >= 3 {
            [buf[i], buf[i + 1], buf[i + 2]]
        } else {
            [buf[i]; 3]
        }
    };
    // The largest window of the source in the output's shape, centred.
    let (cw, chh) = if sw * dh > sh * dw { (sh * dw / dh, sh) } else { (sw, sw * dh / dw) };
    let (ox, oy) = ((sw - cw) / 2, (sh - chh) / 2);
    let f = cw as f32 / dw as f32;
    // Supersample n x n points per output pixel when shrinking.
    let n = (f.ceil() as usize).clamp(1, 4);
    let mut out = vec![255u8; dw * dh * 4];
    for y in 0..dh {
        for x in 0..dw {
            let mut acc = [0u32; 3];
            for j in 0..n {
                for i in 0..n {
                    let sx = ox + (((x as f32 + (i as f32 + 0.5) / n as f32) * f) as usize).min(cw - 1);
                    let sy = oy + (((y as f32 + (j as f32 + 0.5) / n as f32) * f) as usize).min(chh - 1);
                    let p = px(sx, sy);
                    acc[0] += p[0] as u32;
                    acc[1] += p[1] as u32;
                    acc[2] += p[2] as u32;
                }
            }
            let k = (n * n) as u32;
            let o = (y * dw + x) * 4;
            out[o] = (acc[0] / k) as u8;
            out[o + 1] = (acc[1] / k) as u8;
            out[o + 2] = (acc[2] / k) as u8;
        }
    }
    Some(out)
}

/// The loading screen: the world's name, what's happening, and a hairline
/// that fills as the view comes in (or sweeps while the land is being built).
pub fn draw_loading(hud: &mut Hud, world: &str, phase: &str, progress: Option<f32>, w: f32, h: f32, t: f32) {
    let u = unit(w, h);
    let p = pal();
    hud.grad_v(0.0, h * 0.45, w, h * 0.55, with_a(p.plum, 0.0), with_a(p.plum, 0.8));
    let x = 7.0 * u;
    let nt = Type::new(Face::CapsBold, 4.3 * u, 0.12);
    let base = (h - 13.0 * u).round();
    hud.set_lit(nt, x, base, Ink::Flat(hex(0xfff1ea, 1.0)), 0.8, &world_title(world));
    let by = (base + 2.6 * u).round();
    let bw = w - 14.0 * u;
    let bh = (0.12 * u).max(1.0);
    hud.rect(x, by, bw, bh, [1.0, 1.0, 1.0, 0.16]);
    let (a, b) = match progress {
        Some(f) => (x, x + bw * f.clamp(0.0, 1.0)),
        None => {
            let seg = bw * 0.18;
            let sx = x + (bw + seg) * (t * 0.6).fract() - seg;
            (sx.max(x), (sx + seg).min(x + bw))
        }
    };
    if b > a {
        hud.grad_h(a, by, b - a, bh, p.coral, p.mauve);
        hud.star(b, by + bh * 0.5, 1.1 * u, p.apricot);
    }
    hud.set_lit(italic(u, 1.7), x, by + 3.6 * u, Ink::Flat(p.note), 0.7, &soften(phase));
}

#[cfg(test)]
mod settings_tests {
    use super::*;

    /// The game's settings sit flat in settings.json, as they did before
    /// `game::Settings` was split out: a file from then reads into it, and
    /// what is written back has the same keys at the top.
    #[test]
    fn game_settings_read_and_write_flat() {
        let p: Prefs = serde_json::from_str(r#"{"view":96.0,"slopes":false,"show_stats":true,"minimap":true,"shadows":false}"#).unwrap();
        let s = p.settings;
        assert_eq!((s.slopes, s.show_stats, s.minimap, s.shadows, p.view), (false, true, true, false, 96.0));
        let back = serde_json::to_value(&p).unwrap();
        assert_eq!(back["slopes"], false);
        assert_eq!(back["minimap"], true);
        assert!(back.get("settings").is_none(), "the settings were nested rather than flat");
    }

    /// settings.json: a style or a game mode this build does not know costs
    /// that one choice, not every setting in the file; and a file that will
    /// not parse at all is copied aside before the defaults replace it.
    #[test]
    fn settings_survive_what_they_cannot_read() {
        let dir = std::env::temp_dir().join(format!("voxel_settings_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        let bad = dir.join("settings.json.bad");

        std::fs::write(
            &path,
            r#"{"view":256.0,"vsync":true,"style":"sepia","last":{"world":"hemlow","mode":"capture the flag","kept":{"hemlow/explore":{"hour":"dawn"}}}}"#,
        )
        .unwrap();
        let p = Prefs::load(&dir);
        assert_eq!((p.view, p.vsync), (256.0, true), "an unknown style took the other settings with it");
        assert!(p.settings.style == crate::render::Style::default());
        assert_eq!(p.last.world, "hemlow");
        assert!(p.last.def().kind == crate::launch::Mode::Explore);
        assert_eq!(p.last.kept.len(), 1, "an unknown mode took the kept choices with it");
        assert!(!bad.exists());

        std::fs::write(&path, "view = 256").unwrap();
        let p = Prefs::load(&dir);
        assert_eq!(p.view, Prefs::default().view);
        assert_eq!(std::fs::read_to_string(&bad).unwrap(), "view = 256");

        // Saving goes through a temporary file and leaves none behind.
        p.save(&dir);
        assert!(!dir.join("settings.tmp").exists());
        assert_eq!(Prefs::load(&dir).view, p.view);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The juice choices are kept, and ones this build cannot read cost
    /// only themselves.
    #[test]
    fn juice_settings_are_kept() {
        let mut p = Prefs::default();
        step(&mut p, Setting::Juice(Context::Race), 1);
        step(&mut p, Setting::JuiceLevel(Channel::Motion), -1);
        let back: Prefs = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert!(back.settings.juice == p.settings.juice && back.settings.juice != crate::juice::Settings::default());
        let odd: Prefs = serde_json::from_str(r#"{"view":96.0,"shadows":false,"juice":{"race":"sometimes"}}"#).unwrap();
        assert!(odd.settings.juice == crate::juice::Settings::default());
        assert_eq!((odd.view, odd.settings.shadows), (96.0, false));
        assert_eq!(juice_items(&p.settings.juice).len(), 13);
    }

    /// The frame cap is off until asked for, steps round its list from a
    /// value the list does not hold, and is kept in the settings file.
    #[test]
    fn the_frame_cap_is_off_by_default_and_steps_round() {
        let mut p = Prefs::default();
        assert_eq!(p.fps_cap, 0);
        let old: Prefs = serde_json::from_str(r#"{"view":96.0,"vsync":false}"#).unwrap();
        assert_eq!(old.fps_cap, 0, "a settings file from before the cap");
        step(&mut p, Setting::FpsCap, -1);
        assert_eq!(p.fps_cap, 240);
        step(&mut p, Setting::FpsCap, 1);
        assert_eq!(p.fps_cap, 0);
        p.fps_cap = 100;
        step(&mut p, Setting::FpsCap, 1);
        assert_eq!(p.fps_cap, 144);
        let back: Prefs = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(back.fps_cap, 144);
        assert_eq!((fps_cap_label(0, true), fps_cap_label(60, false), fps_cap_label(60, true)), ("Off".to_string(), "60 fps".to_string(), "60 fps, with vsync off".to_string()));
    }

    /// VSYNC steps Off, Fast (mailbox), On and round, and an old settings
    /// file with vsync off lands on Off.
    #[test]
    fn vsync_steps_through_fast() {
        let old: Prefs = serde_json::from_str(r#"{"view":96.0,"vsync":false}"#).unwrap();
        assert_eq!(sync_index(&old), 0);
        let mut p = Prefs::default();
        let mut seen = vec![];
        for _ in 0..3 {
            step(&mut p, Setting::Vsync, 1);
            seen.push((p.vsync, p.mailbox));
        }
        assert_eq!(seen, [(false, true), (true, false), (false, false)]);
        step(&mut p, Setting::Vsync, -1);
        assert_eq!((p.vsync, p.mailbox), (true, false));
        let back: Prefs = serde_json::from_str(&serde_json::to_string(&Prefs { mailbox: true, ..Prefs::default() }).unwrap()).unwrap();
        assert!(back.mailbox);
    }

    /// Antialiasing is off or 4x: 2x measured no cheaper than 4x on a 3060
    /// and looks worse, so it is not on offer. A settings file written when
    /// it was lands on 4 rather than on a value no line can show.
    #[test]
    fn antialiasing_is_off_or_four() {
        assert_eq!(SAMPLES, [1, 4]);
        let mut p = Prefs { msaa: 1, ..Default::default() };
        step(&mut p, Setting::Msaa, 1);
        assert_eq!(p.msaa, 4);
        step(&mut p, Setting::Msaa, 1);
        assert_eq!(p.msaa, 1, "it steps round");
        step(&mut p, Setting::Msaa, -1);
        assert_eq!(p.msaa, 4, "and back the other way");
    }
}
