//! Voxel adventure engine. Run with no arguments for the game window; see `--help`
//! for the headless screenshot and benchmark modes.

mod camera;
mod cards;
mod cli;
mod editor;
mod game;
mod games;
mod input;
mod adventure;
mod launch;
#[cfg(test)]
mod layers;
mod libcheck;
mod lookpage;
mod menu;
mod missions;
mod mutators;
mod pad;
mod playmenu;
mod racemenu;
mod screenshot;
mod sound;
mod thumbs;
mod tools;
mod worldmenu;

// Short names for the shared crates' modules, so `crate::util` still works.
use lur_base::{pacing, sunpath, trace, util};
use lur_modes::{cup, juice, mission, modes, race, shooter};
use lur_play::{anim, brain, combat, creatures, entities, folk, fx, models, physics, platforms, player, portals, ride, rig, vehicle, weapon_kit, world_parts, worldmodels};
use lur_ui::{form, widgets};
use lur_voxel_render::render;
use lur_world::{inherit, library, mesh, noises, stream, variety, world, worldload};

use cli::{parse_args, Args};

/// The system heap, with a private heap for each low-priority thread so a
/// starved chunk worker never holds a lock the frame loop needs (lur_base/alloc.rs).
#[global_allocator]
static ALLOC: lur_base::alloc::Split = lur_base::alloc::Split;
use game::{Actions, Game};
use glam::Vec3;
use input::Action;
use menu::{Choice, Menu, Place, Prefs, Setting, Slides};
use pacing::Pacer;
use player::MoveInput;
use render::hud::Hud;
use render::{Gpu, Renderer};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tools::bench::Bench;
use tools::headless::run_headless;
use tools::inspect::{check_world, profile_gen, write_map};
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{CursorGrabMode, Fullscreen, Window, WindowId};

/// Add every panic to `path` as well as the console: under Sunshine there is
/// no console, and a crash left nothing behind to say where it was. The
/// time, thread, file and line, and message; the default hook still prints.
fn crash_log(path: PathBuf) {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        default(info);
        let when = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let what = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "(no message)".to_string());
        let at = info.location().map_or("(unknown place)".to_string(), |l| format!("{}:{}:{}", l.file(), l.line(), l.column()));
        let thread = std::thread::current().name().unwrap_or("unnamed").to_string();
        // No world name: `worldload::selected` takes a lock, and a panic
        // while it was held would hang or panic again here.
        let line = format!("unix {when} | thread {thread} | {at}\n  {what}\n");
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
            use std::io::Write;
            let _ = f.write_all(line.as_bytes());
        }
    }));
}

/// Run from the exe's own folder when the data is there and not here, so a
/// packaged copy started from anywhere finds its library, worlds and saves.
fn find_data() {
    if std::path::Path::new("library").is_dir() {
        return;
    }
    let beside = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.to_path_buf()));
    if let Some(dir) = beside.filter(|d| d.join("library").is_dir()) {
        let _ = std::env::set_current_dir(dir);
    }
}

fn main() {
    find_data();
    // The frame loop runs above normal, so another program at normal priority
    // (a build, a browser) cannot hold its core for a scheduler quantum and
    // show as a hitch. The sound device's thread is time-critical, above it.
    util::set_thread_priority(util::Priority::AboveNormal);
    lur_ui::font::set_logo(include_bytes!("../library/logo/lurelia-black-outline.png"));
    let args = parse_args();
    crash_log(args.save_dir.join("crash.log"));
    if let Some(w) = &args.world {
        worldload::select(w);
    }
    if args.survey {
        std::process::exit(world::survey::command(&worldload::selected()));
    }
    if args.site_report {
        std::process::exit(world::site::command(&worldload::selected()));
    }
    if args.gazetteer || args.validate {
        std::process::exit(check_world(&args));
    }
    if let Some(path) = &args.seam {
        std::process::exit(tools::inspect::seam(path));
    }
    if let Some(path) = &args.map {
        if world::tiles::is_atlas(&worldload::selected()) {
            std::process::exit(tools::inspect::atlas_map(&worldload::selected(), path));
        }
        if let Ok(l) = crate::launch::load(&worldload::selected()) {
            // VG_MAP_PX sets the image width; the fields are 1 m a cell, so the
            // world's size in metres is full resolution.
            let px = lur_base::knob::VG_MAP_PX.or(1024);
            world::atlas::write(&l.world, path, px).expect("map file");
            println!("{}", world::chronicle::gazetteer(&l.world).lines().last().unwrap_or(""));
            return;
        }
        write_map(&args, path);
        return;
    }
    if args.duel.is_some() {
        tools::duel::run(&args);
        return;
    }
    if args.tdm.is_some() {
        tools::tdm::run(&args);
        return;
    }
    if args.ctf.is_some() {
        tools::ctf::run(&args);
        return;
    }
    if args.league.is_some() {
        tools::league::run(&args);
        return;
    }
    if args.tourney.is_some() {
        tools::tourney::run(&args);
        return;
    }
    if args.schematic {
        std::process::exit(tools::schematic::run(&args));
    }
    if args.moss_report {
        tools::inspect::moss_report(&args);
        return;
    }
    if args.profile_gen {
        profile_gen(&args);
        return;
    }
    if args.catalog.is_some() {
        tools::catalog::run(&args);
        return;
    }
    if args.call_bake.is_some() {
        sound::bake::calls(&args);
        return;
    }
    if args.sound_bake.is_some() {
        sound::bake::run(&args);
        return;
    }
    // The world cache is brought under its cap before anything is read from
    // it, and the sprite textures, the same for every world, are painted
    // while the window opens or the world loads (render/sprite_tex.rs).
    world::cache::evict_at_start();
    render::sprite_tex::prepaint();
    if args.headless {
        run_headless(args);
    } else {
        let event_loop = EventLoop::new().expect("event loop");
        event_loop.set_control_flow(ControlFlow::Poll);
        let mut app = App { args, run: None };
        event_loop.run_app(&mut app).expect("run");
    }
}

pub(crate) fn new_game(args: &Args) -> Result<Game, String> {
    // The launch screen's choices, or the world's own defaults when a world
    // is opened from the command line.
    let mut chosen = args.launch.clone().unwrap_or_else(|| launch::Chosen::for_world(&worldload::selected()));
    if let Some(name) = &args.cup {
        let defs = cup::load_all(&crate::library::data_root());
        // A kart cup from the command line: its built courses as stops, at
        // the one --world names (`--race-cup` races on through the rest).
        if let Some(def) = defs.iter().find(|c| c.name == *name && c.way == cup::Way::Race) {
            let built: Vec<String> = def.courses.iter().filter(|w| launch::available().contains(w)).cloned().collect();
            let stops = built.iter().map(|w| cup::Stop::at(w, &menu::world_title(w))).collect();
            let mut c = cup::Cup::of(&def.name, &def.title, stops);
            c.at = built.iter().position(|w| *w == worldload::selected()).unwrap_or(0);
            if args.launch.as_ref().is_some_and(|l| l.cup.is_some()) {
                // Already on its way through (tools/headless.rs).
            } else if built.get(c.at) == Some(&worldload::selected()) {
                chosen = chosen.at_cup_stop(c);
            } else {
                eprintln!("--cup {name}: --world is not one of its built courses {built:?}");
            }
        } else {
            match defs.iter().find(|c| c.name == *name && c.way == cup::Way::Arena).and_then(launch::Chosen::arena_cup) {
                Some(c) if c.world == worldload::selected() => chosen = c,
                Some(c) => eprintln!("--cup {name}: its first map is {}; pass --world {}", c.world, c.world),
                None => eprintln!("--cup {name}: no arena cup of that name with its first map built"),
            }
        }
    }
    // A kart challenge or an adventure race from the command line.
    if let Some(id) = &args.mission {
        match missions::cli_chosen(id) {
            Some(c) if c.world == worldload::selected() => chosen = c,
            Some(c) => eprintln!("--mission {id}: its course is {}; pass --world {}", c.world, c.world),
            None => eprintln!("--mission {id}: no race challenge of that name"),
        }
    }
    if let Some(g) = args.mode.as_deref().and_then(games::get) {
        chosen.set_game(g);
    }
    if args.kit.is_some() {
        chosen.kit = args.kit.clone();
    }
    if !args.mutators.is_empty() {
        chosen.mutators = args.mutators.clone();
    }
    if let Some(m) = args.minutes {
        chosen.minutes = m;
    }
    if args.rivals.is_some() {
        chosen.rivals = args.rivals;
    }
    if args.laps.is_some() {
        chosen.laps = args.laps;
    }
    if args.kart.is_some() {
        chosen.kart = args.kart.clone();
    }
    if args.hooks.mirror {
        chosen.mirror = true;
    }
    if args.driver.is_some() {
        chosen.driver = args.driver.clone();
    }
    // A season asked for on the command line is part of the launch, not
    // something done to the world afterwards: the first columns are then
    // built in it and nothing has to be built twice.
    if let Some(s) = args.season.as_deref() {
        if crate::world::season::Season::parse(s).is_none() {
            return Err(format!("--season: no such season as {s}"));
        }
        chosen.season = Some(s.to_string());
    }
    let settings = crate::game::Settings {
        shadows: args.shadows,
        style: args.style.unwrap_or_default(),
        slopes: !args.blocky,
        smooth_creatures: !args.voxel_creatures,
        feathers: !args.no_feathers,
        show_stats: true,
        minimap: false,
        drive_chase: args.drive_chase.unwrap_or(crate::game::Settings::default().drive_chase),
        juice: match (args.no_juice, args.juice_extras) {
            (true, _) => juice::Settings::off(),
            (_, true) => juice::Settings::default().with_extras(),
            _ => juice::Settings::default(),
        },
        kill_camera: true,
        townspeople: args.people,
    };
    // A headless run starts fresh, unless --load-game asks it to read the
    // --save folder (to test saves, with --save-game: tools/headless.rs).
    let fresh = args.fresh || (args.headless && !args.hooks.load_game);
    let mut game = Game::new(args.save_dir.clone(), args.view, args.threads, fresh, chosen, settings)?;
    game.set_seats(args.seats);
    // The material blocks for this world's materials, painted here on the
    // loading thread rather than in the first frame (render/textures.rs).
    render::textures::prebuild(settings.style == render::Style::Saturated);
    // The horizon map of this land, baked on a thread of its own while the
    // rest of the load goes on (render/horizon.rs).
    {
        let gen = game.generator();
        let side = |base: u32| render::map_side(base, gen.spec.size_m) as usize;
        let n = side(render::HEIGHTS_N);
        render::horizon::prebake(gen.height_grid(n), n, gen.spec.size_m, side(render::horizon::HORIZON_N));
    }
    if let Some(f) = args.full_detail {
        game.streamer.full_m = f.min(args.view);
    }
    game.add_ride_models();
    let (yaw, pitch) = args.look.map(|(y, p)| (y.to_radians(), p.to_radians())).unwrap_or((game.player.yaw, game.player.pitch));
    if let Some(p) = args.pos {
        game.set_camera(p, yaw, pitch, true);
        game.pin();
    } else if let Some((x, z)) = args.ground {
        let h = game.generator().height(x, z);
        game.set_camera(Vec3::new(x, h + 2.0, z), yaw, pitch, false);
    } else if args.look.is_some() {
        let p = game.player.pos;
        game.set_camera(p, yaw, pitch, false);
    }
    Ok(game)
}

/// The window, the GPU and whatever the window is showing: a menu, the
/// loading screen, or a world.
struct Running {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    present_modes: Vec<wgpu::PresentMode>,
    gpu: Gpu,
    renderer: Renderer,
    gpu_name: String,
    /// The world being played; None on the title screen and while loading.
    game: Option<Game>,
    hud: Hud,
    /// Each seat's HUD when the window is split (`--seats`); `hud` then
    /// holds only what goes over the whole window.
    seat_huds: Vec<Hud>,
    input: MoveInput,
    actions: Actions,
    /// The mouse buttons as they are held, left and right. `Actions` is a
    /// list of things to do once, and whoever does one takes it out of the
    /// struct; a held trigger is a state, not an event, so it is kept here
    /// and written back into `actions` every frame. Without this a minigun
    /// fires one round per click however long the button is down.
    held: (bool, bool),
    /// The Xbox controller (src/pad.rs), and what it holds this frame: the
    /// held part of `MoveInput`, merged with the keyboard's when the world
    /// steps, and the triggers as the mouse buttons on foot.
    pad: pad::Pad,
    pad_input: MoveInput,
    pad_fire: (bool, bool),
    /// The last thing used was the controller, not the keyboard or mouse.
    pad_on: bool,
    /// A held direction in a menu, and how long until it steps again.
    pad_repeat: (u32, f32),
    /// Run with `--stream`: the help screen shows the controller alone.
    stream: bool,
    /// When the last frame panicked (`recover_from_panic`), seconds since t0.
    last_panic: Option<f32>,
    /// Screenshots and camera photos being written to disk.
    writing: Vec<std::thread::JoinHandle<Result<PathBuf, String>>>,
    last: Instant,
    /// When the last frame was due under the frame cap (`about_to_wait`).
    cap_due: Instant,
    /// Turns the loop's intervals into the world's step (`pacing`).
    pacer: Pacer,
    /// `VOXEL_TRACE=1`: print each hitch's parts (`trace`).
    trace: bool,
    /// The clock for the menus' pictures and the loading bar.
    t0: Instant,
    grabbed: bool,
    /// The ecology map has the mouse (game/eco.rs): the cursor is free over it.
    map_free: bool,
    bench: Option<Bench>,
    screen: Screen,
    menu: Menu,
    /// The mouse, in window pixels.
    cursor: (f32, f32),
    prefs: Prefs,
    /// Pictures behind the title screen.
    slides: Slides,
    loading: Option<Loading>,
    /// A short line under the pause menu ("SAVED") and when it was set.
    flash: Option<(String, f32)>,
    /// LOOK page edits not yet exported, per style, as the style's own
    /// values (what the world graded for itself put back): kept when a world
    /// is let go and laid under the next world's grading, so switching world
    /// before EXPORT doesn't lose them.
    held_look: Vec<(render::Style, render::Look, render::grade::Grade)>,
    /// The colour the LOOK page's picker is on, and the row it was opened
    /// from, so closing it comes back to the same line.
    pick_hsv: [f32; 3],
    look_at: usize,
    /// Which part of the picker the mouse is dragging (0 the square, 1 the hue).
    drag: Option<u8>,
    /// True while the mouse is holding an open dropdown's scrollbar thumb.
    scrolling: bool,
    /// A tuning panel line being dragged on the pause screen: the line, the
    /// cursor's x when it was pressed, and the tune then.
    tune_drag: Option<(usize, f32, crate::vehicle::Spec)>,
    /// Open the EDIT page as soon as the world being loaded is in: what
    /// CREATURES AND PLANTS does from the title screen, where there is no
    /// world to stand a creature in yet.
    edit_on_load: bool,
    /// How far away whatever the cursor is over is, on the LOOK page.
    probe: Option<f32>,
    /// Shown under the title menu after a world failed to load.
    load_error: Option<String>,
    /// The EDIT page: the entry being edited and the studio it stands in
    /// (src/editor). Both are made when the page opens and dropped when it
    /// closes, so nothing of them is left in the world behind it.
    edit: Option<editor::Editor>,
    studio: Option<editor::studio::Studio>,
    /// The line the EDIT page was on when its colour picker, or a dropdown,
    /// opened.
    edit_at: usize,
    /// The EDIT page's camera is being dragged: Some(true) turning around the
    /// subject, Some(false) sliding the view across it.
    cam_drag: Option<bool>,
    /// Where the cursor was last frame while it drags the camera.
    cam_last: (f32, f32),
    /// The launch screen's line a dropdown was opened from, so closing it
    /// comes back to the same place, and how far its list was scrolled.
    launch_at: usize,
    launch_top: usize,
    /// The course card picked on the race's first step. Kept apart from the
    /// highlight, which the mouse can move onto the buttons under the row.
    race_pick: usize,
    /// Which kart event the race's screens are setting up, and the cup card
    /// last picked.
    kart_event: racemenu::Event,
    cup_pick: usize,
    /// The player's best times, trophies and best trial laps, for the kart
    /// cards: read when those screens open.
    race_records: race::records::Records,
    trophies: race::records::Trophies,
    trial_bests: racemenu::TrialBests,
    /// The world cards' pictures on the HUD's thumbnail sheet.
    thumbs: thumbs::Thumbs,
    /// The screen changed since it was last drawn (its fade in, cards.rs).
    screen_fresh: bool,
    /// The line picked when the screen was last drawn, for the tick a move
    /// makes.
    heard_at: usize,
    /// Which world's pictures are behind the menus, if only one world's are
    /// (the launch screen shows the world on the line; the title screen
    /// shows them all).
    slides_world: Option<String>,
    /// The world whose track picture the page image holds, and whether it had one.
    track_pic: Option<(String, bool)>,
    /// The window is hidden (minimized, or covered on a compositor that says
    /// so). Nothing is drawn and the swapchain is left alone until it is back.
    hidden: bool,
    /// Whether the window has the keyboard. Out of focus the loop idles.
    focused: bool,
    quit: bool,
    /// The sound device and the listener's survey of the world (src/sound).
    sound: sound::Sound,
    ear: sound::bed::Ear,
    watch: sound::watch::Watch,
    /// What the music makes of the game (src/sound/mood.rs).
    feel: sound::mood::Feel,
    /// The sound readout (F9): every number the ambience is made of.
    hearing: bool,
    /// The MISSIONS screen's page and the kart adventure's run (src/missions).
    missions: missions::Ui,
}

/// Where a screen goes back to: the title, the pause menu, or straight into
/// the game (the controls opened with H, the world list with L).
#[derive(Clone, Copy, PartialEq)]
enum Back {
    Title,
    Paused,
    Playing,
}

/// What the window is showing. Only Playing runs the game and holds the mouse.
#[derive(Clone, PartialEq)]
enum Screen {
    Title,
    /// The launch screen: which world, which way of playing it, and the
    /// options those two put on offer (src/launch.rs).
    Launch {
        back: Back,
        /// A list standing open on the world (0) or the game (1).
        open: Option<u8>,
    },
    Settings {
        back: Back,
    },
    /// PLAY: a card for each way to play (playmenu.rs).
    Modes {
        back: Back,
    },
    /// The kart events: grand prix, single race, time trial (racemenu.rs).
    Kart {
        back: Back,
    },
    /// A grid of world cards for a way to play (worldmenu.rs), by its place
    /// in `playmenu::Way::ALL`; and the page of the world picked on it.
    Worlds {
        back: Back,
        way: u8,
    },
    WorldPage {
        back: Back,
        way: u8,
    },
    /// SETTINGS, its JUICE page.
    Juice {
        back: Back,
    },
    /// The race's own launch screens (racemenu.rs): `step` 0 the course
    /// cards, 1 the kart cards, 2 the race's options and GO.
    Race {
        back: Back,
        step: u8,
    },
    /// The LOOK page: `page` 0 is the group list, 1-3 a group; `pick` is the
    /// swatch whose colour the picker is on.
    Look {
        page: u8,
        pick: Option<u8>,
        back: Back,
    },
    /// The EDIT page: `page` 0 is the front page, 1 up a group of the
    /// entry's fields; `pick` is the colour the picker is on.
    Edit {
        page: u8,
        pick: Option<u8>,
        /// The row a list is dropped open under (`editor::DROP_*`).
        open: Option<u16>,
        back: Back,
    },
    Help {
        back: Back,
    },
    /// The mutators checklist (menu.rs `mutator_items`), opened from the
    /// launch screen (`way` None) or from a world's page (`way` its grid),
    /// or the race's (`race`, racemenu.rs `mutator_items`) from the last
    /// step before a single race or a cup.
    Mutators {
        back: Back,
        way: Option<u8>,
        race: bool,
    },
    /// MISSIONS (src/missions): its page is kept in `Running::missions`.
    Missions {
        back: Back,
    },
    Loading,
    Playing,
    /// The pause menu over the stopped world (Esc, or the window losing focus).
    Paused,
}

impl Screen {
    /// The menu screens over a world rather than over the title pictures.
    fn over_world(&self) -> bool {
        match self {
            Screen::Playing | Screen::Paused => true,
            Screen::Launch { back, .. }
            | Screen::Race { back, .. }
            | Screen::Modes { back }
            | Screen::Kart { back }
            | Screen::Worlds { back, .. }
            | Screen::WorldPage { back, .. }
            | Screen::Settings { back }
            | Screen::Juice { back }
            | Screen::Look { back, .. }
            | Screen::Edit { back, .. }
            | Screen::Mutators { back, .. }
            | Screen::Missions { back }
            | Screen::Help { back } => *back != Back::Title,
            Screen::Title | Screen::Loading => false,
        }
    }
}

/// A world on its way in: built on a worker thread, then streamed around the
/// spawn point before play starts.
struct Loading {
    name: String,
    job: Option<std::thread::JoinHandle<Result<Game, String>>>,
    game: Option<Game>,
    /// When streaming started.
    streaming: Option<Instant>,
    progress: f32,
    slides: Slides,
    /// Use the command line's position and look (the first world from `--world`).
    from_args: bool,
}

/// Longest to wait for the view to fill before starting anyway.
const STREAM_WAIT: f32 = 30.0;

struct App {
    args: Args,
    run: Option<Running>,
}

/// The window's monitor's refresh interval in seconds, if it reports one.
fn refresh_interval(window: &Window) -> Option<f32> {
    let mhz = window.current_monitor()?.refresh_rate_millihertz()?;
    (mhz > 0).then(|| 1000.0 / mhz as f32)
}

/// The keyboard's held input with the controller's on top: either one
/// holding a key holds it, and the sticks and triggers come from the pad.
fn merge(k: &MoveInput, p: &MoveInput) -> MoveInput {
    let keys = k.forward || k.back || k.left || k.right;
    MoveInput {
        forward: k.forward || p.forward,
        back: k.back || p.back,
        left: k.left || p.left,
        right: k.right || p.right,
        jump: k.jump || p.jump,
        sprint: k.sprint || p.sprint,
        down: k.down || p.down,
        hook: k.hook || p.hook,
        look: k.look || p.look,
        focus_near: k.focus_near || p.focus_near,
        focus_far: k.focus_far || p.focus_far,
        vehicle: k.vehicle || p.vehicle,
        // A direction key pressed beside the stick wins: the stick only
        // counts on its own.
        stick: if keys { glam::Vec2::ZERO } else { p.stick },
        throttle: p.throttle,
        brake: p.brake,
        pad: p.pad,
    }
}

/// A way to play by its place in `playmenu::Way::ALL`.
fn way_of(i: u8) -> playmenu::Way {
    playmenu::Way::ALL.get(i as usize).copied().unwrap_or(playmenu::Way::Explore)
}

/// The key that steps along a row of cards: Some(true) for the next card
/// (D, S, right, down), Some(false) for the one before (A, W, left, up).
fn row_step(code: KeyCode) -> Option<bool> {
    match code {
        KeyCode::KeyA | KeyCode::ArrowLeft | KeyCode::KeyW | KeyCode::ArrowUp => Some(false),
        KeyCode::KeyD | KeyCode::ArrowRight | KeyCode::KeyS | KeyCode::ArrowDown => Some(true),
        _ => None,
    }
}

/// How many frames the swapchain may queue ahead of the display. Under vsync
/// each queued frame is another refresh between moving the mouse and seeing
/// it, and the GPU frame is a few milliseconds, so one is enough. Without
/// vsync it needs three: with two, mailbox frames on the RTX 3060 at 60 Hz
/// came in uneven pairs and averaged 120 to 190 fps; with three they ran an
/// even 260 (field route, 1080p, shadows on).
/// `VOXEL_FRAME_LATENCY=N` overrides it for comparisons.
fn frame_latency(mode: wgpu::PresentMode) -> u32 {
    if let Some(n) = lur_base::knob::VOXEL_FRAME_LATENCY.parse() {
        return n;
    }
    if mode == wgpu::PresentMode::Fifo {
        1
    } else {
        3
    }
}

/// How frames reach the display. With vsync off, immediate comes before
/// mailbox unless `mailbox` (VSYNC "Fast") asks for it: mailbox never tears,
/// but it swaps at a refresh and can make the loop wait for a free image,
/// which ties the frame rate to the display's. That is the point of Fast: at
/// 150 fps on a 120 Hz display immediate shows frames at uneven ages and
/// judders, where mailbox settles at 120. Immediate doesn't wait for a
/// refresh, and can tear.
/// `VOXEL_PRESENT=mailbox` puts mailbox first whatever the setting.
fn present_mode(modes: &[wgpu::PresentMode], vsync: bool, mailbox: bool) -> wgpu::PresentMode {
    use wgpu::PresentMode::{Immediate, Mailbox};
    let mailbox = mailbox || lur_base::knob::VOXEL_PRESENT.is("mailbox");
    let order = if mailbox { [Mailbox, Immediate] } else { [Immediate, Mailbox] };
    if vsync {
        wgpu::PresentMode::Fifo
    } else if let Some(&m) = order.iter().find(|m| modes.contains(m)) {
        m
    } else {
        wgpu::PresentMode::Fifo
    }
}

/// How much of a capped frame's wait is spun through rather than slept.
const CAP_SPIN: Duration = Duration::from_millis(2);

/// The interval a frame cap of `cap` frames a second holds the loop to, with
/// vsync off: `VOXEL_FPS_CAP` if it is set, else the FRAME CAP setting. None
/// for no cap (0), and under vsync, which paces the frames itself.
fn cap_interval(setting: u32, switch: Option<f32>, vsync: bool) -> Option<Duration> {
    let fps = switch.unwrap_or(setting as f32);
    (!vsync && fps.is_finite() && fps >= 1.0).then(|| Duration::from_secs_f32(1.0 / fps))
}

impl Running {
    /// The frame cap's interval now (`cap_interval`). Loading runs flat out,
    /// and so does a benchmark unless the switch asks for a cap.
    fn frame_gap(&self) -> Option<Duration> {
        let switch = lur_base::knob::VOXEL_FPS_CAP.parse::<f32>();
        if self.screen == Screen::Loading || (self.bench.is_some() && switch.is_none()) {
            return None;
        }
        cap_interval(self.prefs.fps_cap, switch, self.config.present_mode == wgpu::PresentMode::Fifo)
    }

    fn now(&self) -> f32 {
        self.t0.elapsed().as_secs_f32()
    }

    fn grab(&mut self, on: bool) {
        if on {
            let ok = self
                .window
                .set_cursor_grab(CursorGrabMode::Locked)
                .or_else(|_| self.window.set_cursor_grab(CursorGrabMode::Confined))
                .is_ok();
            self.window.set_cursor_visible(!ok);
            self.grabbed = ok;
        } else {
            let _ = self.window.set_cursor_grab(CursorGrabMode::None);
            self.window.set_cursor_visible(true);
            self.grabbed = false;
            self.input = MoveInput::default();
            self.held = (false, false);
            self.actions.dig = false;
            self.actions.place = false;
        }
    }

    /// Change screens: the mouse is held only while playing.
    fn set_screen(&mut self, s: Screen) {
        self.grab(s == Screen::Playing);
        if s != self.screen {
            self.menu = Menu::default();
            self.screen_fresh = true;
        }
        self.screen = s;
    }

    fn save_prefs(&self, args: &Args) {
        self.prefs.save(&args.save_dir);
    }

    /// Copy the settings the in-game keys change (G, T, B, F3, F6) into the
    /// prefs. `frame` does the same after each tick, for the car's view (V).
    fn prefs_from_game(&mut self, args: &Args) {
        if let Some(g) = &self.game {
            if self.prefs.settings != g.settings {
                self.prefs.settings = g.settings;
                self.save_prefs(args);
            }
        }
    }

    /// Put the race being run, if there is one, back on its grid.
    fn restart_race(&mut self) {
        if let Some(a) = self.game.as_mut().and_then(|g| g.activity.as_mut()) {
            a.restart();
        }
    }

    fn set_fullscreen(&mut self, on: bool) {
        self.window.set_fullscreen(if on { Some(Fullscreen::Borderless(None)) } else { None });
    }

    /// Put a changed setting into effect.
    fn apply(&mut self, s: Setting) {
        let p = self.prefs.clone();
        match s {
            Setting::Fullscreen => self.set_fullscreen(p.fullscreen),
            Setting::Vsync => {
                self.config.present_mode = present_mode(&self.present_modes, p.vsync, p.mailbox);
                self.config.desired_maximum_frame_latency = frame_latency(self.config.present_mode);
                self.surface.configure(&self.gpu.device, &self.config);
            }
            Setting::View | Setting::Msaa | Setting::FpsCap => {}
            Setting::Sound | Setting::Volume | Setting::Ambience | Setting::Effects | Setting::Wildlife | Setting::MusicOn | Setting::Music => self.sound.set_levels(p.sound),
            Setting::Style | Setting::Shadows | Setting::Slopes | Setting::Feathers | Setting::Stats | Setting::Juice(_) | Setting::JuiceLevel(_) | Setting::DamageNumbers | Setting::SlowMotion | Setting::KillCamera | Setting::Townspeople => {
                if let Some(g) = &mut self.game {
                    let resmooth = g.settings.slopes != p.settings.slopes;
                    g.settings = p.settings;
                    if resmooth {
                        let pos = g.player.pos;
                        g.streamer.set_smooth(p.settings.slopes, pos);
                    }
                }
            }
        }
    }

    /// After a frame panicked: save the world if it will still save, let it
    /// go, and show the title with a line saying what happened. A stream
    /// keeps running, where quitting left Moonlight hung on the TV. A second
    /// panic within 10 s means the title itself is broken: quit then.
    fn recover_from_panic(&mut self) {
        use std::panic::{catch_unwind, AssertUnwindSafe};
        let now = self.t0.elapsed().as_secs_f32();
        if self.last_panic.is_some_and(|t| now - t < 10.0) {
            std::process::exit(101);
        }
        self.last_panic = Some(now);
        self.loading = None;
        self.bench = None;
        let mut saved = false;
        if let Some(mut g) = self.game.take() {
            // Either of these may panic again on what the first one broke;
            // then the save is lost, but not the game.
            saved = catch_unwind(AssertUnwindSafe(|| g.save())).is_ok();
            let _ = catch_unwind(AssertUnwindSafe(move || drop(g)));
        }
        self.input = MoveInput::default();
        self.pad_input = MoveInput::default();
        self.pad_fire = (false, false);
        self.held = (false, false);
        self.actions = Actions::default();
        self.set_screen(Screen::Title);
        // One sentence: the footer is set in sentence case.
        self.load_error = Some(if saved {
            "SOMETHING BROKE, SO THE WORLD CLOSED WITH YOUR PROGRESS SAVED (DETAILS IN SAVES/CRASH.LOG)".to_string()
        } else {
            "SOMETHING BROKE, SO THE WORLD CLOSED (DETAILS IN SAVES/CRASH.LOG)".to_string()
        });
    }

    /// Start loading a world as the launch screen says: the current one is
    /// saved and let go first.
    fn start_load(&mut self, args: &Args, chosen: launch::Chosen, from_args: bool) {
        if !from_args {
            self.sound.menu(sound::Chime::Up, 0.5);
        }
        let name = chosen.world.clone();
        let name = name.as_str();
        self.hold_look();
        if let Some(mut g) = self.game.take() {
            g.save();
        }
        self.bench = None;
        self.load_error = None;
        worldload::select(name);
        self.prefs.last.world = name.to_string();
        self.prefs.last.game = chosen.game.clone();
        self.prefs.last.opened(name);
        self.save_prefs(args);
        let mut a = args.clone();
        a.launch = Some(chosen);
        if !from_args {
            a.pos = None;
            a.ground = None;
            a.look = None;
            a.fresh = false;
        }
        a.style = Some(self.prefs.settings.style);
        a.shadows = self.prefs.settings.shadows;
        a.blocky = !self.prefs.settings.slopes;
        a.voxel_creatures = !self.prefs.settings.smooth_creatures;
        a.no_feathers = !self.prefs.settings.feathers;
        a.people = self.prefs.settings.townspeople;
        a.drive_chase = Some(self.prefs.settings.drive_chase);
        a.view = self.prefs.view;
        let job = std::thread::Builder::new().name("load world".into()).spawn(move || new_game(&a).inspect(|_| render::horizon::wait())).expect("load thread");
        let mut pics = menu::picture_paths(Some(name));
        if pics.is_empty() {
            pics = menu::picture_paths(None);
        }
        let seed = self.t0.elapsed().as_nanos() as u64;
        self.loading = Some(Loading {
            name: name.to_string(),
            job: Some(job),
            game: None,
            streaming: None,
            progress: 0.0,
            slides: Slides::new(pics, seed),
            from_args,
        });
        self.set_screen(Screen::Loading);
    }

    /// One frame of loading: take the built world, then stream until the view
    /// around the player is in.
    fn loading_step(&mut self, args: &Args) {
        let Some(l) = &mut self.loading else { return };
        if l.job.as_ref().is_some_and(|j| j.is_finished()) {
            match l.job.take().unwrap().join() {
                Ok(Ok(mut game)) => {
                    game.gpu_name = self.gpu_name.clone();
                    game.settings = self.prefs.settings;
                    game.dot_aim = args.stream;
                    show_world(&mut self.renderer, &game);
                    let world = game.generator().world.as_ref().and_then(|w| w.look.clone());
                    for (style, look, grade) in &self.held_look {
                        let (look, grade) = lookpage::over(*look, grade.clone(), world.as_ref(), *style);
                        self.renderer.set_look(*style, look);
                        self.renderer.set_grade(*style, grade);
                    }
                    l.game = Some(game);
                    l.streaming = Some(Instant::now());
                }
                failed => {
                    let why = match failed {
                        Ok(Err(e)) => e,
                        _ => "the loader crashed".to_string(),
                    };
                    eprintln!("loading {} failed: {why}", l.name);
                    self.load_error = Some(format!("COULD NOT LOAD {} (DETAILS IN THE CONSOLE)", menu::world_title(&l.name)));
                    self.loading = None;
                    self.set_screen(Screen::Title);
                    return;
                }
            }
        }
        let (Some(g), Some(since)) = (&mut l.game, l.streaming) else {
            return;
        };
        let input = MoveInput::default();
        g.stream(&mut self.renderer.terrain, Duration::from_millis(12));
        g.tick(0.0, &input, &mut self.actions);
        let st = &g.streamer.stats;
        let p = st.columns as f32 / (st.columns + st.queued + st.busy).max(1) as f32;
        l.progress = l.progress.max(p.min(0.99));
        let waited = since.elapsed().as_secs_f32();
        if (g.spawned && g.streamer.idle() && waited > 0.2) || waited > STREAM_WAIT {
            let l = self.loading.take().unwrap();
            let game = l.game.unwrap();
            if args.bench {
                let mut b = Bench::new(game.player.pos + Vec3::Y * 2.0, args.bench_route);
                b.prepare(&game);
                self.bench = Some(b);
            }
            self.game = Some(game);
            self.last = Instant::now();
            // The window may not have focus (or the cursor may be far away):
            // a world opened from the command line waits on the pause menu.
            let play = !l.from_args || self.window.has_focus();
            self.set_screen(if play { Screen::Playing } else { Screen::Paused });
            // --edit opens the page on a named creature or plant as soon as
            // there is a world to stand it in.
            let want = args.edit.clone().or_else(|| std::mem::take(&mut self.edit_on_load).then(String::new));
            if let Some(want) = want {
                // NAME[:SECTION] -- the heading to open on its own, so a
                // screenshot can show one group rather than the whole form.
                let (want, sec) = match want.split_once(':') {
                    Some((n, rest)) => (n.to_string(), rest.split(':').next().and_then(|v| v.parse::<usize>().ok())),
                    None => (want, None),
                };
                let name = (!want.is_empty()).then_some(want);
                self.open_edit(name.as_deref());
                if let (Some(e), Some(sec)) = (self.edit.as_mut(), sec) {
                    if sec > 0 {
                        e.only_section(sec);
                    }
                }
                if self.edit.is_some() {
                    self.menu.at = 0;
                    self.set_screen(Screen::Edit {
                        page: 0,
                        pick: None,
                        open: None,
                        back: Back::Playing,
                    });
                }
            }
        }
    }

    /// The lines of the menu on screen now.
    fn items(&self) -> Vec<menu::Item> {
        match &self.screen {
            Screen::Title => menu::title_items(&self.prefs),
            Screen::Paused => menu::pause_items(self.paused()),
            Screen::Modes { .. } => playmenu::items(),
            Screen::Kart { .. } => racemenu::event_items(),
            Screen::Worlds { way, .. } => worldmenu::items(way_of(*way)),
            Screen::WorldPage { .. } => worldmenu::page_items(&self.prefs.last),
            Screen::Race { step: racemenu::STEP_FIRST, .. } => racemenu::first_items(self.kart_event, self.race_pick),
            Screen::Race { step: racemenu::STEP_DRIVER, .. } => racemenu::driver_items(self.race_pick),
            Screen::Race { step: racemenu::STEP_KART, .. } => racemenu::kart_items(self.kart_event, self.race_pick),
            Screen::Race { .. } => racemenu::race_items(&self.prefs.last, self.kart_event),
            Screen::Launch { open: Some(which), .. } => menu::drop_items(&self.prefs.last, *which),
            Screen::Launch { .. } => {
                let here = self.game.as_ref().map(|_| worldload::selected());
                menu::launch_items(&self.prefs.last, here.as_deref())
            }
            Screen::Settings { .. } => menu::settings_items(&self.prefs, self.game.is_some(), self.renderer.msaa()),
            Screen::Juice { .. } => menu::juice_items(&self.prefs.settings.juice),
            Screen::Mutators { race: true, .. } => racemenu::mutator_items(&self.prefs.last, self.kart_event),
            Screen::Mutators { .. } => menu::mutator_items(&self.prefs.last),
            Screen::Missions { .. } => self.missions.items(),
            Screen::Look { page, pick, .. } => match pick {
                Some(code) => {
                    let g = self.renderer.grade_of(self.style_now());
                    lookpage::pick_items(self.pick_hsv, lookpage::stop_distance(g, *code))
                }
                None => {
                    let style = self.style_now();
                    lookpage::items(*page, &self.renderer.look_of(style), self.renderer.grade_of(style))
                }
            },
            Screen::Edit { pick, open, .. } => match (self.edit.as_ref(), pick, open) {
                (Some(_), Some(_), _) => lookpage::pick_items(self.pick_hsv, None),
                (Some(e), None, Some(which)) => match self.game.as_ref().and_then(|g| g.library()) {
                    Some(lib) => e.drop_items(*which, lib),
                    None => Vec::new(),
                },
                (Some(e), None, None) => e.items(),
                (None, _, _) => Vec::new(),
            },
            Screen::Help { .. } | Screen::Loading | Screen::Playing => Vec::new(),
        }
    }

    /// Whether the world on screen is in a race.
    /// What the pause menu is over: a race, a match (and which PLAY card
    /// its CHANGE MAP goes back to), or anything else.
    fn paused(&self) -> menu::Paused {
        if self.in_race() {
            return menu::Paused::Race;
        }
        let Some(sh) = self.game.as_ref().and_then(|g| g.activity.as_ref()).and_then(|a| a.shooter()) else { return menu::Paused::Other };
        let way = if sh.zombie_round().is_some() { playmenu::Way::Zombies } else { playmenu::Way::Arena };
        match playmenu::Way::ALL.iter().position(|w| *w == way) {
            Some(i) => menu::Paused::Match { way: i as u8 },
            None => menu::Paused::Other,
        }
    }

    fn in_race(&self) -> bool {
        self.game.as_ref().and_then(|g| g.activity.as_ref()).is_some_and(|a| a.id() == modes::ModeId::Race)
    }

    /// Onto one of the race's screens, with what is picked on it highlighted.
    fn race_step(&mut self, back: Back, step: u8) {
        self.set_screen(Screen::Race { back, step });
        let l = &self.prefs.last;
        self.menu.at = match (step, self.kart_event) {
            (racemenu::STEP_FIRST, racemenu::Event::Cup) => self.cup_pick.min(racemenu::cups().len().saturating_sub(1)),
            (racemenu::STEP_FIRST, _) => racemenu::courses().iter().position(|c| c.world == l.world).unwrap_or(0),
            (racemenu::STEP_DRIVER, _) => racemenu::driver_at(l).unwrap_or(0),
            (racemenu::STEP_KART, _) => racemenu::kart_at(l).unwrap_or(0),
            // GO, so Enter races what the lines already say.
            _ => racemenu::race_items(l, self.kart_event).iter().position(|i| i.choice == Choice::Start).unwrap_or(0),
        };
        // On a step of cards, the card the buttons under it act on.
        if step < racemenu::STEP_OPTIONS {
            self.race_pick = self.menu.at;
        }
    }

    /// Onto the race's step `step`, from a click on its name. The steps
    /// ahead can't be skipped to, so every kart race goes through the
    /// driver and the kart; the two are passed over where the course isn't
    /// raced in karts.
    fn race_tab(&mut self, back: Back, step: u8) {
        let Screen::Race { step: now, .. } = self.screen else { return };
        if step > now + 1 {
            return;
        }
        if step > now {
            // On, as the step's own button goes on from what it picked.
            let c = match now {
                racemenu::STEP_FIRST if self.kart_event == racemenu::Event::Cup => Choice::CupPick(self.race_pick as u8),
                racemenu::STEP_FIRST => Choice::RaceCourse(self.race_pick as u8),
                racemenu::STEP_DRIVER => Choice::RaceDriver(self.race_pick as u8),
                _ => Choice::RaceMore,
            };
            return self.race_choice(back, c);
        }
        let karts = racemenu::kart_at(&self.prefs.last).is_some();
        let step = if !karts && (step == racemenu::STEP_DRIVER || step == racemenu::STEP_KART) { racemenu::STEP_FIRST } else { step };
        self.race_step(back, step);
    }

    /// The step after the first: the driver, or the options where the
    /// course isn't raced in karts.
    fn after_first(&self) -> u8 {
        if racemenu::kart_at(&self.prefs.last).is_some() {
            racemenu::STEP_DRIVER
        } else {
            racemenu::STEP_OPTIONS
        }
    }

    /// The kart screens' choices that move between their steps.
    fn race_choice(&mut self, back: Back, c: Choice) {
        match c {
            Choice::CupPick(i) => {
                let Some(first) = racemenu::cups().get(i as usize).and_then(|c| c.built().first().copied()) else {
                    return;
                };
                self.cup_pick = i as usize;
                racemenu::set_course(&mut self.prefs.last, &first.world, racemenu::Event::Cup);
                let to = self.after_first();
                self.race_step(back, to);
            }
            Choice::RaceCourse(i) => {
                if let Some(c) = racemenu::courses().get(i as usize) {
                    racemenu::set_course(&mut self.prefs.last, &c.world, self.kart_event);
                    let to = self.after_first();
                    self.race_step(back, to);
                }
            }
            Choice::RaceDriver(i) => {
                racemenu::set_pick(&mut self.prefs.last, "driver", i as usize);
                self.race_step(back, racemenu::STEP_KART);
            }
            Choice::RaceMore => {
                // The kart under the highlight goes with you to the options.
                if let Screen::Race { step: racemenu::STEP_KART, .. } = self.screen {
                    racemenu::set_pick(&mut self.prefs.last, "kart", self.race_pick);
                }
                self.race_step(back, racemenu::STEP_OPTIONS);
            }
            _ => {}
        }
    }

    /// Onto the kart events, the one last chosen picked.
    fn open_kart(&mut self, back: Back) {
        self.set_screen(Screen::Kart { back });
        self.menu.at = racemenu::Event::ALL.iter().position(|e| *e == self.kart_event).unwrap_or(0);
    }

    fn back_from(&self) -> Back {
        match &self.screen {
            Screen::Title => Back::Title,
            Screen::Playing => Back::Playing,
            Screen::Launch { back, .. }
            | Screen::Race { back, .. }
            | Screen::Modes { back }
            | Screen::Kart { back }
            | Screen::Worlds { back, .. }
            | Screen::WorldPage { back, .. }
            | Screen::Settings { back }
            | Screen::Juice { back }
            | Screen::Look { back, .. }
            | Screen::Edit { back, .. }
            | Screen::Mutators { back, .. }
            | Screen::Missions { back }
            | Screen::Help { back } => *back,
            _ => Back::Paused,
        }
    }

    /// Shut an open dropdown, back onto the line it hangs from.
    fn close_drop(&mut self) {
        if let Screen::Launch { back, open: Some(_) } = self.screen {
            self.set_screen(Screen::Launch { back, open: None });
            self.menu.at = self.launch_at;
            self.menu.top = self.launch_top;
            self.menu.shown = 0;
        }
    }

    fn go_back(&mut self) {
        if !matches!(self.screen, Screen::Paused | Screen::Playing | Screen::Title) {
            self.sound.menu(sound::Chime::Down, 0.3);
        }
        // Closing the EDIT page drops the entry as it stands, so edits that
        // were never written are gone. Say so once and wait for a second
        // press: the page used to shut on the first Esc and take an
        // afternoon's tuning with it.
        if matches!(self.screen, Screen::Edit { page: 0, pick: None, open: None, .. }) {
            let asked = match self.edit.as_mut() {
                Some(e) if e.dirty && !e.asked_discard => {
                    e.asked_discard = true;
                    let m = "UNSAVED EDITS -- WRITE, OR CLOSE AGAIN TO DISCARD".to_string();
                    e.msg = Some(m.clone());
                    Some(m)
                }
                _ => None,
            };
            if let Some(m) = asked {
                self.note_flash(m);
                return;
            }
        }
        let to = match &self.screen {
            // An open list closes onto the line it hangs from, not the
            // screen behind it.
            Screen::Launch { open: Some(_), .. } => {
                self.close_drop();
                return;
            }
            Screen::Paused => Screen::Playing,
            Screen::Title => return,
            // The mutators close onto their line on the screen they were
            // opened from.
            Screen::Mutators { back, way, race } => {
                let (back, way, race) = (*back, *way, *race);
                match way {
                    _ if race => self.set_screen(Screen::Race { back, step: racemenu::STEP_OPTIONS }),
                    Some(way) => self.set_screen(Screen::WorldPage { back, way }),
                    None => self.set_screen(Screen::Launch { back, open: None }),
                }
                self.menu.at = self.items().iter().position(|i| i.choice == Choice::LaunchMutators).unwrap_or(0);
                return;
            }
            // The JUICE page closes onto its own line.
            Screen::Juice { back } => {
                self.set_screen(Screen::Settings { back: *back });
                self.menu.at = self.items().iter().position(|i| i.choice == Choice::Juice).unwrap_or(0);
                return;
            }
            // The race's steps back out one at a time, each onto what was
            // picked on it, and the first onto the events.
            Screen::Race { back, step } if *step > racemenu::STEP_FIRST => {
                let (back, step) = (*back, *step);
                let to = if racemenu::kart_at(&self.prefs.last).is_some() { step - 1 } else { racemenu::STEP_FIRST };
                self.race_step(back, to);
                return;
            }
            Screen::Race { back, .. } => {
                let back = *back;
                self.open_kart(back);
                return;
            }
            // A world's page closes onto its card, the grid onto PLAY.
            Screen::WorldPage { back, way } => {
                let (back, way) = (*back, *way);
                let at = worldmenu::card_of(way_of(way), &self.prefs.last.world);
                self.set_screen(Screen::Worlds { back, way });
                self.menu.at = at;
                self.grid_reveal();
                return;
            }
            Screen::Worlds { back, way } => {
                let (back, way) = (*back, *way);
                self.set_screen(Screen::Modes { back });
                self.menu.at = way as usize;
                return;
            }
            // The events and the full launch screen close onto PLAY, from
            // the title.
            Screen::Kart { back } | Screen::Launch { back, open: None } if *back == Back::Title => {
                let (back, at) = match self.screen {
                    Screen::Kart { back } => (back, playmenu::Way::ALL.iter().position(|w| *w == playmenu::Way::Kart).unwrap_or(0)),
                    _ => (Back::Title, playmenu::Way::ALL.len()),
                };
                self.set_screen(Screen::Modes { back });
                self.menu.at = at;
                return;
            }
            // The picker closes onto the line it was opened from; a group of
            // the LOOK page closes onto the group list.
            Screen::Look { page, pick: Some(_), back } => {
                let to = Screen::Look { page: *page, pick: None, back: *back };
                self.set_screen(to);
                self.menu.at = self.look_at;
                return;
            }
            Screen::Look { page, back, .. } if *page != 0 => Screen::Look { page: 0, pick: None, back: *back },
            // The EDIT page's picker closes onto the colour it opened from,
            // a group onto the front page, and the front page shuts the
            // studio down and puts the world back as it was.
            // A list closes onto the row it dropped from.
            Screen::Edit { page, pick, open: Some(_), back } => {
                let to = Screen::Edit {
                    page: *page,
                    pick: *pick,
                    open: None,
                    back: *back,
                };
                self.set_screen(to);
                self.menu.at = self.edit_at;
                self.menu.top = 0;
                self.menu.shown = 0;
                return;
            }
            Screen::Edit {
                page,
                pick: Some(_),
                open: None,
                back,
            } => {
                let to = Screen::Edit {
                    page: *page,
                    pick: None,
                    open: None,
                    back: *back,
                };
                self.set_screen(to);
                self.menu.at = self.edit_at;
                return;
            }
            Screen::Edit { page, back, .. } if *page != 0 => Screen::Edit {
                page: 0,
                pick: None,
                open: None,
                back: *back,
            },
            Screen::Edit { back, .. } => {
                let to = match *back {
                    Back::Title => Screen::Title,
                    Back::Paused => Screen::Paused,
                    Back::Playing => Screen::Playing,
                };
                self.close_edit();
                self.set_screen(to);
                return;
            }
            Screen::Missions { .. } => {
                self.mission_back();
                return;
            }
            _ => match self.back_from() {
                Back::Title => Screen::Title,
                Back::Paused => Screen::Paused,
                Back::Playing => Screen::Playing,
            },
        };
        self.set_screen(to);
    }

    /// The style whose look the LOOK page edits: the world the player is in,
    /// or the one a world would load with.
    fn style_now(&self) -> render::Style {
        self.game.as_ref().map_or(self.prefs.settings.style, |g| g.settings.style)
    }

    /// The world on screen, if any: where its own look.json lives.
    fn world_dir(&self) -> Option<std::path::PathBuf> {
        let g = self.game.as_ref()?;
        g.generator().world.as_ref().map(|w| w.dir.clone())
    }

    /// The grading this world keeps for itself, if any.
    fn world_look(&self) -> Option<library::WorldLook> {
        let g = self.game.as_ref()?;
        g.generator().world.as_ref().and_then(|w| w.look.clone())
    }

    /// Before the world is let go: keep every style the LOOK page has
    /// changed from its files, as the style's own values, for the next world.
    fn hold_look(&mut self) {
        if self.game.is_none() {
            return;
        }
        let world = self.world_look();
        self.held_look = render::Style::ALL
            .iter()
            .filter_map(|&style| {
                let (look, grade) = (self.renderer.look_of(style), self.renderer.grade_of(style).clone());
                let (fl, fg) = lookpage::from_file(style, world.as_ref())?;
                if lookpage::same(&look, &grade, &fl, &fg) {
                    return None;
                }
                let (look, grade) = lookpage::style_part(style, look, grade, world.as_ref())?;
                Some((style, look, grade))
            })
            .collect();
    }

    fn note_flash(&mut self, m: String) {
        self.flash = Some((m, self.t0.elapsed().as_secs_f32()));
    }

    /// Put the picker hue, saturation and value onto the colour it was opened
    /// for.
    fn apply_pick(&mut self) {
        if let Screen::Edit { page, pick: Some(i), .. } = self.screen {
            let c = lookpage::from_hsv(self.pick_hsv);
            if let Some(e) = self.edit.as_mut() {
                e.set_colour(page, i as usize, c);
            }
            return;
        }
        let Screen::Look { pick: Some(code), .. } = self.screen else {
            return;
        };
        let c = lookpage::from_hsv(self.pick_hsv);
        let style = self.style_now();
        let (look, grade) = self.renderer.look_and_grade_mut(style);
        lookpage::swatch_set(look, grade, code, c);
    }

    fn cursor_probe(&self) -> Option<f32> {
        let g = self.game.as_ref()?;
        lookpage::probe(g, self.cursor, self.config.width as f32, self.config.height as f32)
    }

    /// Which part of the picker the cursor is over.
    fn pick_region(&self) -> Option<u8> {
        if !matches!(self.screen, Screen::Look { pick: Some(_), .. } | Screen::Edit { pick: Some(_), .. }) {
            return None;
        }
        let (sq, hb, sl) = lookpage::picker_rects(self.config.width as f32, self.config.height as f32);
        let (x, y) = self.cursor;
        let inside = |r: [f32; 4]| x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3];
        if inside(sq) {
            Some(0)
        } else if inside(hb) {
            Some(1)
        } else if inside(sl) && self.pick_has_distance() {
            Some(2)
        } else {
            None
        }
    }

    /// True when the picker is open on a stop that has a distance.
    fn pick_has_distance(&self) -> bool {
        let Screen::Look { pick: Some(code), .. } = self.screen else {
            return false;
        };
        lookpage::stop_distance(self.renderer.grade_of(self.style_now()), code).is_some()
    }

    /// Follow a stop that changed place, so a drag keeps hold of it.
    fn set_pick_code(&mut self, code: u8) {
        if let Screen::Look { page, back, pick: Some(old) } = self.screen {
            if old != code {
                self.screen = Screen::Look { page, back, pick: Some(code) };
            }
        }
    }

    /// Read a colour straight off the picker square or hue strip.
    fn pick_drag(&mut self, which: u8) {
        let (sq, hb, sl) = lookpage::picker_rects(self.config.width as f32, self.config.height as f32);
        let (x, y) = self.cursor;
        match which {
            0 => {
                self.pick_hsv[1] = ((x - sq[0]) / sq[2]).clamp(0.0, 1.0);
                self.pick_hsv[2] = (1.0 - (y - sq[1]) / sq[3]).clamp(0.0, 1.0) * lookpage::V_MAX;
            }
            1 => self.pick_hsv[0] = ((x - hb[0]) / hb[2]).clamp(0.0, 1.0) * 360.0,
            _ => {
                let Screen::Look { pick: Some(code), .. } = self.screen else {
                    return;
                };
                let style = self.style_now();
                let moved = {
                    let (_, grade) = self.renderer.look_and_grade_mut(style);
                    let far = lookpage::slider_far(grade);
                    let d = ((x - sl[0]) / sl[2]).clamp(0.0, 1.0) * far;
                    lookpage::set_stop_distance(grade, code, d)
                };
                self.set_pick_code(moved);
                return;
            }
        }
        self.apply_pick();
    }

    /// `dir` is -1 or +1 to step a value, and 0 to open or do the line.
    fn choose(&mut self, args: &Args, c: Choice, dir: i32) {
        let back = self.back_from();
        // Stepping a value ticks; choosing a line clicks.
        if dir == 0 {
            self.sound.menu(sound::Chime::Snick, 0.55);
        } else {
            self.sound.menu(sound::Chime::Tick, 0.3);
        }
        match c {
            Choice::Continue => {
                if !crate::launch::available().contains(&self.prefs.last.world) {
                    self.prefs.last.world = crate::launch::default_world();
                }
                let chosen = self.prefs.last.resolve();
                self.start_load(args, chosen, false);
            }
            Choice::Open => {
                // settings.json may name a game this world no longer offers.
                self.prefs.last.settle();
                self.set_screen(Screen::Launch { back, open: None })
            }
            Choice::Play => self.set_screen(Screen::Modes { back }),
            Choice::PlayMode(i) => match playmenu::Way::ALL.get(i as usize) {
                Some(playmenu::Way::Kart) => self.choose(args, Choice::RaceSetup, 0),
                // The worlds to explore, to cross with zombies and to fight
                // in, as cards.
                Some(way @ (playmenu::Way::Explore | playmenu::Way::Zombies | playmenu::Way::Arena)) => {
                    let at = worldmenu::card_of(*way, &self.prefs.last.world);
                    self.set_screen(Screen::Worlds { back, way: i });
                    self.menu.at = at;
                    self.grid_reveal();
                }
                None => {}
            },
            // A click or Enter opens the list; the arrow keys still step the
            // value without it, which is quicker once you know the worlds.
            Choice::LaunchWorld | Choice::LaunchMode => {
                let world = c == Choice::LaunchWorld;
                if dir == 0 {
                    // The row the list hangs from: the game is the first.
                    let which = u8::from(world);
                    self.launch_at = self.menu.at;
                    self.launch_top = self.menu.top;
                    if let Screen::Launch { back, .. } = self.screen {
                        self.set_screen(Screen::Launch { back, open: Some(which) });
                    }
                    self.menu.at = menu::drop_at(&self.prefs.last, which);
                    // Open on the choice in force rather than at the top of
                    // a list it may be a long way down.
                    self.menu.top = self.menu.at.saturating_sub(2);
                } else if world {
                    self.prefs.last.step_world(dir);
                } else {
                    self.prefs.last.step_mode(dir);
                }
            }
            Choice::LaunchReset => self.prefs.last.reset(),
            Choice::PageGame => worldmenu::step_game(&mut self.prefs.last, dir),
            Choice::ArenaCup(i) => {
                let Some(def) = worldmenu::cups(playmenu::Way::Arena).get(i as usize) else { return };
                if let Some(chosen) = crate::launch::Chosen::arena_cup(def) {
                    self.start_load(args, chosen, false);
                }
            }
            Choice::WorldCard(i) => {
                let Screen::Worlds { back, way } = self.screen else { return };
                let w = way_of(way);
                let Some(world) = worldmenu::worlds(w).get(i as usize).cloned() else { return };
                let game = worldmenu::game_for(w, &world, &self.prefs.last.game);
                self.prefs.last.set_world(&world);
                self.prefs.last.set_game(&game);
                self.set_screen(Screen::WorldPage { back, way });
                // GO, so Enter plays it as the lines already say.
                self.menu.at = worldmenu::page_items(&self.prefs.last).iter().position(|i| i.choice == Choice::Start).unwrap_or(0);
            }
            Choice::RaceSetup => {
                self.race_records = race::records::Records::load(&args.save_dir);
                self.trophies = race::records::Trophies::load(&args.save_dir);
                self.trial_bests = racemenu::TrialBests::load(&args.save_dir);
                self.open_kart(back);
            }
            Choice::KartEvent(i) => {
                let Some(&e) = racemenu::Event::ALL.get(i as usize) else { return };
                self.kart_event = e;
                if e != racemenu::Event::Cup {
                    let world = match racemenu::courses().iter().find(|c| c.world == self.prefs.last.world).or_else(|| racemenu::courses().first()) {
                        Some(c) => c.world.clone(),
                        None => return,
                    };
                    racemenu::set_course(&mut self.prefs.last, &world, e);
                }
                self.race_step(back, 0);
            }
            Choice::CupPick(_) | Choice::RaceCourse(_) | Choice::RaceDriver(_) | Choice::RaceMore => self.race_choice(back, c),
            Choice::RaceShift(right) => {
                let Screen::Race { step, .. } = self.screen else { return };
                let n = racemenu::card_count(self.kart_event, step);
                self.race_pick = if right { (self.race_pick + 1).min(n.saturating_sub(1)) } else { self.race_pick.saturating_sub(1) };
                self.menu.at = self.race_pick;
            }
            // The last pick before the race: the kart, and away.
            Choice::RaceKart(i) => {
                racemenu::set_pick(&mut self.prefs.last, "kart", i as usize);
                self.choose(args, Choice::Start, 0);
            }
            Choice::RaceRestart => {
                self.restart_race();
                self.set_screen(Screen::Playing);
            }
            Choice::ChooseWorld(i) => {
                let list = self.prefs.last.world_rows();
                if let Some(name) = list.get(i as usize).map(|r| r.world.clone()) {
                    self.prefs.last.set_world(&name);
                }
                self.close_drop();
            }
            Choice::ChooseMode(i) => {
                let list = launch::all_games();
                if let Some(g) = list.get(i as usize) {
                    self.prefs.last.set_game(&g.name);
                }
                self.close_drop();
            }
            Choice::LaunchOpt(i) => {
                let opts = self.prefs.last.opts();
                if let Some(o) = opts.get(i as usize) {
                    self.prefs.last.step(o, dir);
                }
            }
            Choice::LaunchMutators => {
                let way = match self.screen {
                    Screen::WorldPage { way, .. } => Some(way),
                    _ => None,
                };
                let race = matches!(self.screen, Screen::Race { .. });
                self.set_screen(Screen::Mutators { back, way, race });
            }
            Choice::Mutator(i) => {
                let kind = self.prefs.last.def().kind;
                let race = matches!(self.screen, Screen::Mutators { race: true, .. });
                if let Some(m) = crate::mutators::offered(kind).get(i as usize) {
                    // A race mutator barred here (a course it is not safe
                    // on, a cup's alone) cannot be ticked, only unticked.
                    let on = self.prefs.last.mutators().contains(&m.name);
                    if on || !race || racemenu::mutator_bar(&self.prefs.last, self.kart_event, m).is_none() {
                        self.prefs.last.toggle_mutator(&m.name);
                    }
                }
            }
            // A cup goes from its first course, whatever the lines say.
            Choice::Start if self.kart_event == racemenu::Event::Cup && matches!(self.screen, Screen::Race { .. }) => {
                if let Some(chosen) = racemenu::cups().get(self.cup_pick).and_then(|c| racemenu::cup_chosen(&self.prefs.last, c)) {
                    self.start_load(args, chosen, false);
                }
            }
            Choice::Start => {
                let chosen = self.prefs.last.resolve();
                // Already in that world, with the same rules? Just go back to
                // it; from the race's own screens, back to the grid.
                if self.game.is_some() && chosen.world == worldload::selected() && self.game.as_ref().is_some_and(|g| g.launch.same_run(&chosen)) {
                    if matches!(self.screen, Screen::Race { .. }) {
                        self.restart_race();
                    }
                    self.set_screen(Screen::Playing);
                } else {
                    self.start_load(args, chosen, false);
                }
            }
            Choice::Settings => self.set_screen(Screen::Settings { back }),
            Choice::Juice => self.set_screen(Screen::Juice { back }),
            Choice::Controls => self.set_screen(Screen::Help { back }),
            Choice::Quit => self.quit = true,
            Choice::Resume => self.set_screen(Screen::Playing),
            Choice::Save => {
                if let Some(g) = &mut self.game {
                    g.save();
                    self.flash = Some(("SAVED".to_string(), self.t0.elapsed().as_secs_f32()));
                }
            }
            Choice::Missions => self.open_missions(args),
            Choice::Mission(_) => self.mission_choice(args, c, dir),
            Choice::MainMenu => {
                self.prefs_from_game(args);
                self.hold_look();
                if let Some(mut g) = self.game.take() {
                    g.save();
                }
                self.bench = None;
                self.set_screen(Screen::Title);
            }
            Choice::Set(s) => {
                menu::step(&mut self.prefs, s, if dir == 0 { 1 } else { dir });
                self.apply(s);
                self.save_prefs(args);
            }
            Choice::Back => self.go_back(),
            Choice::Look(page) => {
                self.look_at = 0;
                self.set_screen(Screen::Look { page, pick: None, back });
            }
            Choice::Knob(i) => {
                let style = self.style_now();
                let (look, grade) = self.renderer.look_and_grade_mut(style);
                lookpage::step_knob(look, grade, i, if dir == 0 { 1 } else { dir });
            }
            Choice::Exp(i) => {
                let remesh = render::exp::DEFS.get(i as usize).is_some_and(|d| d.remesh);
                if lookpage::step_exp(i, if dir == 0 { 1 } else { dir }) && remesh {
                    if let Some(g) = self.game.as_mut() {
                        let p = g.player.pos;
                        g.streamer.regen_all(p);
                    }
                }
            }
            Choice::Stop(code) => {
                let style = self.style_now();
                if dir == 0 {
                    let c = {
                        let (look, grade) = self.renderer.look_and_grade_mut(style);
                        lookpage::swatch_get(look, grade, code)
                    };
                    self.pick_hsv = lookpage::to_hsv(c);
                    self.look_at = self.menu.at;
                    if let Screen::Look { page, back, .. } = self.screen {
                        self.set_screen(Screen::Look { page, pick: Some(code), back });
                    }
                } else {
                    let (_, grade) = self.renderer.look_and_grade_mut(style);
                    let moved = lookpage::move_stop(grade, code, dir);
                    // The stop may have passed a neighbour; follow its row.
                    self.menu.at = (self.menu.at as i32 + moved as i32 - code as i32).max(0) as usize;
                }
            }
            Choice::AddStop(base) => {
                let style = self.style_now();
                let (_, grade) = self.renderer.look_and_grade_mut(style);
                let row = lookpage::strip_of(base);
                let gap = lookpage::widest_gap(grade, row);
                grade.add_stop(row, gap);
            }
            Choice::DelStop(base) => {
                let style = self.style_now();
                let (_, grade) = self.renderer.look_and_grade_mut(style);
                let row = lookpage::strip_of(base);
                let i = lookpage::middle_stop(grade, row);
                grade.remove_stop(row, i);
            }
            Choice::Pick(3) => {
                // The distance row steps the stop itself, in metres.
                let Screen::Look { pick: Some(code), .. } = self.screen else {
                    return;
                };
                if dir != 0 {
                    let style = self.style_now();
                    let moved = {
                        let (_, grade) = self.renderer.look_and_grade_mut(style);
                        lookpage::move_stop(grade, code, dir)
                    };
                    self.set_pick_code(moved);
                }
            }
            Choice::Pick(which) => {
                if dir != 0 {
                    lookpage::step_pick(&mut self.pick_hsv, which, dir);
                    self.apply_pick();
                }
            }
            Choice::PickDone => self.go_back(),
            Choice::Export => {
                let style = self.style_now();
                let look = self.renderer.look_of(style);
                let world = self.world_look();
                let m = match lookpage::export(style, &look, self.renderer.grade_of(style), world.as_ref()) {
                    Ok((p, 0)) => format!("WRITTEN TO {}", p.display()),
                    Ok((p, n)) => format!("WRITTEN TO {}; {n} LEFT TO THIS WORLD", p.display()),
                    Err(e) => format!("NOT WRITTEN: {e}"),
                };
                self.note_flash(m);
            }
            Choice::ExportWorld(which) => {
                let style = self.style_now();
                let look = self.renderer.look_of(style);
                let m = match self.world_dir() {
                    Some(dir) => match lookpage::export_world(&dir, style, &look, self.renderer.grade_of(style), which == 0) {
                        Ok(p) => format!("WRITTEN TO {}", p.display()),
                        Err(e) => format!("NOT WRITTEN: {e}"),
                    },
                    None => "NO WORLD TO WRITE TO".to_string(),
                };
                self.note_flash(m);
            }
            Choice::OpenEdit => {
                // The studio needs a world: it stands its subject on that
                // world's own ground, and the library it edits is the one
                // the world loaded. From the title screen there is none, so
                // the last world is opened and the page comes up on top of
                // it.
                if self.game.is_some() {
                    self.open_edit(None);
                    if self.edit.is_some() {
                        self.menu.at = 0;
                        self.set_screen(Screen::Edit {
                            page: 0,
                            pick: None,
                            open: None,
                            back: Back::Playing,
                        });
                    }
                } else {
                    if !crate::launch::available().contains(&self.prefs.last.world) {
                        self.prefs.last.world = crate::launch::default_world();
                    }
                    // Always as a world to walk, whatever was last played:
                    // the page opened in the middle of a deathmatch, with
                    // bots shooting at the studio.
                    let mut chosen = self.prefs.last.resolve();
                    chosen.set_game(games::base(launch::Mode::Explore));
                    self.edit_on_load = true;
                    self.start_load(args, chosen, false);
                }
            }
            Choice::EditPage(sec) => {
                // Opened from a menu with no page up, this is still "open the
                // EDIT page"; on the page itself it opens and shuts a heading.
                if self.edit.is_none() {
                    self.open_edit(None);
                    if self.edit.is_some() {
                        self.menu.at = 0;
                        self.set_screen(Screen::Edit {
                            page: 0,
                            pick: None,
                            open: None,
                            back,
                        });
                    }
                    return;
                }
                if let Some(e) = self.edit.as_mut() {
                    e.toggle_section(sec as usize);
                }
            }
            Choice::EditChoose(i) => {
                let Some(which) = (match self.screen {
                    Screen::Edit { open, .. } => open,
                    _ => None,
                }) else {
                    return;
                };
                if let Some(mut e) = self.edit.take() {
                    if let Some(lib) = self.game.as_ref().and_then(|g| g.library()) {
                        e.take(which, i as usize, lib);
                    }
                    self.edit = Some(e);
                }
                self.close_edit_drop();
            }
            Choice::EditKind if dir == 0 => self.open_edit_drop(editor::DROP_KIND),
            Choice::EditEntry if dir == 0 => self.open_edit_drop(editor::DROP_ENTRY),
            Choice::EditKnob(i) if dir == 0 && self.edit.as_ref().is_some_and(|e| e.has_drop(editor::DROP_KNOB + i as u16)) => self.open_edit_drop(editor::DROP_KNOB + i as u16),
            Choice::EditKind => {
                let Some(e) = self.edit.as_ref() else { return };
                let kind = e.kind.other();
                let Some(lib) = self.game.as_ref().and_then(|g| g.library()) else { return };
                // The library lives in the loaded world; take what the move
                // needs and let go of it.
                let mut e = self.edit.take().unwrap();
                e.open(kind, 0, lib);
                self.edit = Some(e);
            }
            Choice::EditEntry => {
                let Some(e) = self.edit.as_ref() else { return };
                let n = e.names.len();
                let step = if dir == 0 { 1 } else { dir };
                let at = (e.at as i32 + step).rem_euclid(n as i32) as usize;
                let kind = e.kind;
                let Some(lib) = self.game.as_ref().and_then(|g| g.library()) else { return };
                let mut e = self.edit.take().unwrap();
                e.open(kind, at, lib);
                self.edit = Some(e);
            }
            Choice::EditRegen => {
                if let Some(e) = self.edit.as_mut() {
                    e.regen();
                }
            }
            Choice::EditAge => {
                if let Some(e) = self.edit.as_mut() {
                    use crate::creatures::age::Stage;
                    const AGES: [Stage; 4] = [Stage::Juvenile, Stage::Adult, Stage::Aged, Stage::Dead];
                    let at = AGES.iter().position(|s| *s == e.stage).unwrap_or(1) as i32;
                    let step = if dir == 0 { 1 } else { dir };
                    e.stage = AGES[(at + step).rem_euclid(4) as usize];
                    // A different age is a different dressing of the same
                    // animal, not a different animal.
                    e.wants(editor::Impact::Row);
                }
            }
            Choice::EditPose if dir == 0 => self.open_edit_drop(editor::DROP_POSE),
            Choice::EditPose => {
                if let Some(e) = self.edit.as_mut() {
                    let all = e.poses();
                    if !all.is_empty() {
                        let at = all.iter().position(|p| *p == e.pose).unwrap_or(0) as i32;
                        e.pose = all[(at + dir).rem_euclid(all.len() as i32) as usize];
                        e.wants(editor::Impact::Row);
                    }
                }
            }
            Choice::EditGrid => {
                if let Some(e) = self.edit.as_mut() {
                    e.grid = !e.grid;
                    // The platform is part of the generated ground, so the
                    // plant or the block standing on it goes in again with it.
                    e.wants(editor::Impact::Whole);
                }
                self.edit_floor();
            }
            Choice::EditLight => {
                if let Some(e) = self.edit.as_mut() {
                    e.world_light = !e.world_light;
                    if let Some(g) = self.game.as_mut() {
                        g.studio_light = !e.world_light;
                    }
                    e.wants(editor::Impact::Row);
                }
            }
            Choice::EditKnob(i) => {
                let Some(mut e) = self.edit.take() else { return };
                if let Some(lib) = self.game.as_ref().and_then(|g| g.library()) {
                    e.step(i as usize, if dir == 0 { 1 } else { dir }, lib);
                }
                self.edit = Some(e);
            }
            Choice::EditColour(sec, i) => {
                let Some(e) = self.edit.as_ref() else { return };
                self.pick_hsv = lookpage::to_hsv(e.colour(sec, i as usize));
                self.edit_at = self.menu.at;
                if let Screen::Edit { back, .. } = self.screen {
                    // The heading the colour sits under is kept in `page`, so
                    // the picker knows which row it is painting.
                    self.set_screen(Screen::Edit {
                        page: sec,
                        pick: Some(i),
                        open: None,
                        back,
                    });
                }
            }
            Choice::EditExport => {
                let m = match self.edit.as_mut().map(|e| e.export()) {
                    Some(Ok(p)) => format!("WRITTEN TO {}", p.display()),
                    Some(Err(e)) => format!("NOT WRITTEN: {e}"),
                    None => "NOTHING OPEN".to_string(),
                };
                if let Some(e) = self.edit.as_mut() {
                    e.msg = Some(m.clone());
                }
                self.note_flash(m);
            }
            Choice::EditReload => {
                if let Some(e) = self.edit.as_mut() {
                    let m = match e.read() {
                        Ok(()) => "READ THE FILE AGAIN".to_string(),
                        Err(x) => format!("NOT READ: {x}"),
                    };
                    e.msg = Some(m);
                    e.wants(editor::Impact::Whole);
                }
            }
            Choice::ResetLook => {
                let style = self.style_now();
                let world = self.world_look();
                match lookpage::from_file(style, world.as_ref()) {
                    Some((l, g)) => {
                        self.renderer.set_look(style, l);
                        self.renderer.set_grade(style, g);
                        self.note_flash("READ THE LOOK FILE AGAIN".to_string());
                    }
                    None => self.note_flash("NO LOOK FILE TO READ".to_string()),
                }
            }
        }
    }

    /// Turn the world grid to the page with the picked card.
    fn grid_reveal(&mut self) {
        let g = worldmenu::grid(self.config.width as f32, self.config.height as f32);
        let n = self.items().len();
        worldmenu::reveal(&mut self.menu, n, &g);
    }

    /// What the menu's scroll counts: the world grid scrolls by rows, every
    /// other list by lines.
    fn scroll_len(&self) -> usize {
        let n = self.items().len();
        match self.screen {
            Screen::Worlds { .. } => worldmenu::row_count(n, &worldmenu::grid(self.config.width as f32, self.config.height as f32)),
            _ => n,
        }
    }

    /// Is the mouse on the scrollbar's track (a little wider than drawn)?
    fn on_track(&self) -> bool {
        let (x, y) = self.cursor;
        let t = self.menu.track;
        t[3] > 0.0 && x >= t[0] - 4.0 && x < t[0] + t[2] + 4.0 && y >= t[1] && y < t[1] + t[3]
    }

    /// Keep the EDIT page's highlight inside its scrolling body.
    fn edit_reveal(&mut self) {
        let at = self.menu.at;
        if let Some(e) = self.edit.as_mut() {
            e.reveal(at);
        }
    }

    /// The aspect the EDIT page's camera frames for.
    fn aspect(&self) -> f32 {
        self.config.width as f32 / self.config.height.max(1) as f32
    }

    /// Whether the cursor is out over the studio rather than on the entry's
    /// list, which takes the right 44 units of the screen
    /// (`form::BAND`). Drags and the wheel belong to the camera on
    /// one side of that line and to the list on the other.
    fn on_studio(&self) -> bool {
        let (w, h) = (self.config.width as f32, self.config.height as f32);
        matches!(self.screen, Screen::Edit { open: None, pick: None, .. }) && self.cursor.0 < w - 44.0 * menu::unit(w, h)
    }

    /// A key the EDIT page's camera takes. The page is a studio you stand in
    /// rather than a menu, so WASD turns and zooms the view; the arrows are
    /// what walk the list.
    fn edit_cam_key(&mut self, code: KeyCode) -> bool {
        if !matches!(self.screen, Screen::Edit { open: None, pick: None, .. }) {
            return false;
        }
        let aspect = self.aspect();
        let Some(st) = self.studio.as_mut() else { return false };
        use editor::cam::KEY_TURN;
        match code {
            KeyCode::KeyA => st.cam.turn(-KEY_TURN, 0.0),
            KeyCode::KeyD => st.cam.turn(KEY_TURN, 0.0),
            KeyCode::KeyW => st.cam.dolly(1.0),
            KeyCode::KeyS => st.cam.dolly(-1.0),
            KeyCode::KeyQ => st.cam.turn(0.0, KEY_TURN),
            KeyCode::KeyE => st.cam.turn(0.0, -KEY_TURN),
            KeyCode::KeyF => st.reframe(aspect),
            KeyCode::KeyT => st.cam.spinning = !st.cam.spinning,
            _ => return false,
        }
        true
    }

    /// A key on a menu screen.
    fn menu_key(&mut self, args: &Args, code: KeyCode) {
        if self.edit_cam_key(code) {
            return;
        }
        if matches!(self.screen, Screen::Help { .. }) {
            if matches!(code, KeyCode::Escape | KeyCode::KeyH | KeyCode::F1 | KeyCode::Enter | KeyCode::Space) {
                self.go_back();
            }
            return;
        }
        let items = self.items();
        let n = items.len();
        let at = self.menu.at.min(n.saturating_sub(1));
        // The kart screens' rows of cards (courses or cups, drivers, karts):
        // the arrows move the pick along the row (not onto the buttons under
        // it). Tab goes on, from the karts to the options.
        if let Screen::Race { step, back } = self.screen {
            if step < racemenu::STEP_OPTIONS {
                let cards = racemenu::card_count(self.kart_event, step);
                if let Some(right) = row_step(code) {
                    self.menu.at = self.race_pick.min(cards.saturating_sub(1));
                    self.menu.nav(cards, right);
                    self.race_pick = self.menu.at;
                    if step == racemenu::STEP_FIRST && self.kart_event == racemenu::Event::Cup {
                        self.cup_pick = self.race_pick;
                    }
                    return;
                }
                if code == KeyCode::Tab {
                    return self.race_tab(back, step + 1);
                }
            }
        }
        // The world grid: left and right along a row, up and down a column,
        // a page at a time.
        if let Screen::Worlds { .. } = self.screen {
            let g = worldmenu::grid(self.config.width as f32, self.config.height as f32);
            if worldmenu::step(&mut self.menu, n, &g, code) {
                return;
            }
        }
        // The ways to play and the kart events stand in a row: every
        // direction moves along it (PLAY's on to the button after it).
        if matches!(self.screen, Screen::Modes { .. } | Screen::Kart { .. }) {
            if let Some(right) = row_step(code) {
                return self.menu.nav(n, right);
            }
        }
        match code {
            KeyCode::KeyW | KeyCode::ArrowUp => {
                self.menu.nav(n, false);
                self.edit_reveal();
            }
            KeyCode::KeyS | KeyCode::ArrowDown => {
                self.menu.nav(n, true);
                self.edit_reveal();
            }
            // The ends of a list, and a screenful at a time: the world list
            // is long enough to want them.
            KeyCode::Home | KeyCode::End | KeyCode::PageUp | KeyCode::PageDown if n > 0 => {
                let page = self.menu.shown.saturating_sub(1).max(4);
                self.menu.at = match code {
                    KeyCode::Home => 0,
                    KeyCode::End => n - 1,
                    KeyCode::PageUp => at.saturating_sub(page),
                    _ => (at + page).min(n - 1),
                };
                self.menu.reveal(n);
                self.edit_reveal();
            }
            KeyCode::KeyA | KeyCode::ArrowLeft | KeyCode::KeyD | KeyCode::ArrowRight => {
                if let Some(it) = items.get(at) {
                    if matches!(
                        it.choice,
                        Choice::Set(_)
                            | Choice::Knob(_)
                            | Choice::Exp(_)
                            | Choice::Stop(_)
                            | Choice::Pick(_)
                            | Choice::LaunchWorld
                            | Choice::LaunchMode
                            | Choice::PageGame
                            | Choice::LaunchOpt(_)
                            | Choice::Mutator(_)
                            | Choice::EditKnob(_)
                            | Choice::EditKind
                            | Choice::EditEntry
                            | Choice::EditAge
                            | Choice::EditPose
                            | Choice::EditGrid
                            | Choice::EditLight
                            | Choice::Mission(_)
                    ) {
                        let dir = if matches!(code, KeyCode::KeyA | KeyCode::ArrowLeft) { -1 } else { 1 };
                        self.choose(args, it.choice, dir);
                    }
                }
            }
            KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space => {
                if let Some(it) = items.get(at) {
                    self.choose(args, it.choice, 0);
                }
            }
            KeyCode::Escape => self.go_back(),
            KeyCode::KeyL if matches!(self.screen, Screen::Launch { back, open: None } if back != Back::Title) => self.go_back(),
            _ => {}
        }
    }

    /// A click on a menu screen: choose the line under the mouse (a right
    /// click steps a setting back).
    fn menu_click(&mut self, args: &Args, right: bool) {
        if matches!(self.screen, Screen::Help { .. }) {
            self.go_back();
            return;
        }
        // A node on the kart adventure's map.
        if matches!(self.screen, Screen::Missions { .. }) && !right && self.mission_map_click(args) {
            return;
        }
        // The race's step names along the top.
        if let Screen::Race { back, .. } = self.screen {
            let (x, y) = self.cursor;
            if let Some(s) = self.menu.tabs.iter().position(|r| x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3]) {
                return self.race_tab(back, s as u8);
            }
        }
        let Some(i) = self.menu.hit(self.cursor.0, self.cursor.1) else {
            // A click off an open list shuts it, as a dropdown should.
            self.close_drop();
            return;
        };
        let items = self.items();
        if let Some(it) = items.get(i) {
            self.menu.at = i;
            let steps = matches!(
                it.choice,
                Choice::Set(_)
                    | Choice::Knob(_)
                    | Choice::Exp(_)
                    | Choice::Stop(_)
                    | Choice::Pick(_)
                    | Choice::LaunchWorld
                    | Choice::LaunchMode
                    | Choice::PageGame
                    | Choice::LaunchOpt(_)
                    | Choice::Mutator(_)
                    | Choice::EditKnob(_)
                    | Choice::EditKind
                    | Choice::EditEntry
                    | Choice::EditAge
                    | Choice::EditPose
                    | Choice::EditGrid
                    | Choice::EditLight
                    | Choice::Mission(_)
            );
            if right && !steps {
                return;
            }
            // A left click opens or does the line; on a number it nudges it
            // up, unless it landed on the left arrow, and a right click always
            // nudges down.
            let arrow = self.menu.on_arrow(i, self.cursor.0, self.cursor.1);
            let dir = if right || arrow < 0 {
                -1
            } else if arrow > 0 {
                1
            } else if matches!(it.choice, Choice::Set(_) | Choice::Knob(_) | Choice::Exp(_) | Choice::Pick(_) | Choice::LaunchOpt(_) | Choice::EditKnob(_)) {
                1
            } else {
                0
            };
            self.choose(args, it.choice, dir);
        }
    }

    /// What on the tuning panel the cursor is over, on the pause screen.
    fn tune_hover(&self) -> Option<game::TuneHit> {
        let g = self.game.as_ref()?;
        g.tune_hit(self.config.width as f32, self.config.height as f32, self.cursor.0, self.cursor.1)
    }

    /// A mouse press on the pause screen's tuning panel: left on a line
    /// starts a drag (a choice flips), right puts the line back to the
    /// file's value, a click on the bottom line saves. False when the press
    /// was not on the panel.
    fn tune_press(&mut self, button: MouseButton) -> bool {
        let Some(hit) = self.tune_hover() else { return false };
        let t = self.t0.elapsed().as_secs_f32();
        let x = self.cursor.0;
        let Some(g) = self.game.as_mut() else { return false };
        match (hit, button) {
            (game::TuneHit::Line(i), MouseButton::Left) => {
                let choice = matches!(crate::vehicle::tune::KNOBS[i].key, "steering" | "driven");
                if choice {
                    g.ride.tune_step(i, 1.0);
                } else if let Some(base) = g.ride.tune_spec() {
                    g.ride.tune_apply(i, &base, 0.0);
                    self.tune_drag = Some((i, x, base));
                }
            }
            (game::TuneHit::Line(i), MouseButton::Right) => g.ride.tune_reset(i),
            (game::TuneHit::Save, MouseButton::Left) => {
                g.ride.tune_save();
                if let Some(m) = g.ride.note.take() {
                    self.flash = Some((m, t));
                }
            }
            _ => return false,
        }
        true
    }

    /// Read the controller and act on it for this frame: in the world its
    /// buttons become the keys they stand for and its sticks and triggers
    /// fill `pad_input`; on a menu it moves the choice and picks.
    fn pad_frame(&mut self, args: &Args, dt: f32) {
        use pad::*;
        let playing = self.screen == Screen::Playing;
        let kick = self.game.as_mut().map_or(0.0, |g| std::mem::take(&mut g.ride.rumble).max(g.juice.take_rumble()));
        let Some(s) = self.pad.poll(dt) else {
            self.pad_input = MoveInput::default();
            self.pad_fire = (false, false);
            return;
        };
        // A press, or a stick or trigger moved well off centre, hands the
        // game to the pad until a key or mouse button is pressed.
        if s.pressed != 0 || s.left.length() > 0.3 || s.right.length() > 0.3 || s.rt > 0.3 || s.lt > 0.3 {
            self.pad_on = true;
        }
        // Without focus the game is silent, and there is no mouse at the far
        // end of a stream to click on it: any button brings it back.
        if args.stream && !self.focused && s.pressed != 0 {
            self.window.focus_window();
        }
        self.pad.rumble(kick, playing && self.focused && self.pad_on, dt);
        if !playing {
            self.pad_input = MoveInput::default();
            self.pad_fire = (false, false);
            if self.screen == Screen::Loading {
                return;
            }
            // Directions from the d-pad or the left stick, held to repeat.
            let dirs = [
                (UP as u32, s.left.y > 0.6, KeyCode::ArrowUp),
                (DOWN as u32, s.left.y < -0.6, KeyCode::ArrowDown),
                (LEFT as u32, s.left.x < -0.6, KeyCode::ArrowLeft),
                (RIGHT as u32, s.left.x > 0.6, KeyCode::ArrowRight),
            ];
            match dirs.iter().find(|(b, st, _)| s.down(*b) || *st) {
                Some(&(b, _, code)) => {
                    let (was, t) = self.pad_repeat;
                    if was != b {
                        self.pad_repeat = (b, 0.4);
                        self.key(args, code, true);
                    } else if t - dt <= 0.0 {
                        self.pad_repeat = (b, 0.08);
                        self.key(args, code, true);
                    } else {
                        self.pad_repeat.1 = t - dt;
                    }
                }
                None => self.pad_repeat = (0, 0.0),
            }
            let presses = [
                (A as u32, KeyCode::Enter),
                (B as u32, KeyCode::Escape),
                (START as u32, KeyCode::Escape),
                (LB as u32, KeyCode::PageUp),
                (RB as u32, KeyCode::PageDown),
            ];
            for (b, code) in presses {
                if s.hit(b) {
                    self.key(args, code, true);
                    if self.screen == Screen::Playing {
                        // That press went back into the world; the rest is for it.
                        break;
                    }
                }
            }
            return;
        }
        self.pad_repeat = (0, 0.0);
        // Both sticks clicked together is F2: screenshot mode, in and out,
        // so a stream with no keyboard at the far end can take one. In it
        // RT is the shutter, Start (or the sticks again) leaves, and the
        // d-pad zooms (up and down) and tilts (left and right) instead of
        // being the keys below.
        let sticks = (L_STICK | R_STICK) as u32;
        if s.held & sticks == sticks && s.pressed & sticks != 0 {
            self.actions.screenshot_toggle = true;
        }
        let shooting = self.game.as_ref().is_some_and(|g| g.in_screenshot());
        if shooting {
            if s.hit(UP as u32) {
                self.actions.brush_delta += 1;
            }
            if s.hit(DOWN as u32) {
                self.actions.brush_delta -= 1;
            }
            self.actions.tilt_left |= s.hit(LEFT as u32);
            self.actions.tilt_right |= s.hit(RIGHT as u32);
        }
        // Buttons that stand for a key pressed once (or, for U, held).
        let keys = [
            (X as u32, KeyCode::KeyU),
            (Y as u32, KeyCode::KeyV),
            (START as u32, KeyCode::Escape),
            (BACK as u32, KeyCode::KeyH),
            (UP as u32, KeyCode::KeyC),
            (DOWN as u32, KeyCode::KeyK),
            (LEFT as u32, KeyCode::KeyX),
            (RIGHT as u32, KeyCode::KeyF),
        ];
        for (b, code) in keys {
            if shooting && b & (UP | DOWN | LEFT | RIGHT) as u32 != 0 {
                continue;
            }
            if s.pressed & b != 0 {
                self.key(args, code, true);
            } else if s.released & b != 0 {
                self.key(args, code, false);
            }
            if self.screen != Screen::Playing {
                // Paused, or the help: the pad's held keys let go.
                self.pad_input = MoveInput::default();
                self.pad_fire = (false, false);
                return;
            }
        }
        if s.hit(A as u32) {
            // "Go on" where something waits: another race, another match.
            self.actions.accept = true;
        }
        let driving = !shooting && self.game.as_ref().is_some_and(|g| g.ride.car().is_some());
        // In a race, the usual kart-racing layout: A or RT
        // drives, B or LT brakes, RB hops and, held into a turn, drifts; LB
        // or X uses the item (and LB, with nothing carried, is the small
        // boost). X is for a thumb kept on the face buttons.
        let racing = driving && self.in_race();
        let l = s.left;
        let press = |b: u16| if s.down(b as u32) { 1.0f32 } else { 0.0 };
        let common = MoveInput {
            forward: l.y > 0.5,
            back: l.y < -0.5,
            left: l.x < -0.5,
            right: l.x > 0.5,
            sprint: s.down((LB | L_STICK) as u32),
            look: s.down(R_STICK as u32),
            stick: l,
            pad: self.pad_on,
            ..Default::default()
        };
        self.pad_input = if racing {
            MoveInput {
                // The stick up or down only aims the item (race/mod.rs reads
                // `stick`): held back to fire behind it must not brake.
                forward: false,
                back: false,
                jump: s.down(RB as u32),
                throttle: s.rt.max(press(A)),
                brake: s.lt.max(press(B)),
                ..common
            }
        } else {
            MoveInput {
                jump: s.down((A | RB) as u32),
                down: s.down(B as u32),
                throttle: s.rt,
                brake: s.lt,
                ..common
            }
        };
        // On foot the triggers are the mouse buttons: dig and build, fire.
        // In a race LB is the left button: it uses the item.
        let fire = if racing {
            (s.down((LB | X) as u32), false)
        } else if driving {
            (false, false)
        } else {
            (s.rt > 0.5, s.lt > 0.5)
        };
        // Letting go takes the action back out, as a mouse release does.
        // Nothing else clears `dig` on foot, so one press of RT used to
        // leave the player digging until the mouse was clicked.
        if self.pad_fire.0 && !fire.0 && !self.held.0 {
            self.actions.dig = false;
        }
        if self.pad_fire.1 && !fire.1 && !self.held.1 {
            self.actions.place = false;
        }
        self.pad_fire = fire;
        // The right stick looks round, faster the further it is pushed.
        if let (Some(g), true) = (&mut self.game, s.right != glam::Vec2::ZERO) {
            let k = g.fov() / game::FOV_Y;
            let r = s.right * s.right.length();
            // Mirrored, the view turns the way the stick points on screen.
            let turn = if g.mirrored() { -1.0 } else { 1.0 };
            g.player.yaw -= turn * r.x * 3.2 * k * dt;
            g.player.pitch = (g.player.pitch + r.y * 2.2 * k * dt).clamp(-1.55, 1.55);
        }
    }

    fn key(&mut self, args: &Args, code: KeyCode, down: bool) {
        if down && code == KeyCode::F9 {
            self.hearing = !self.hearing;
            return;
        }
        // A dev key: start a display (creatures/display) on the creature
        // under the crosshair, the next of its kinds each press. Only with
        // the animal debug view on (backquote), so play never sets one off.
        if down && code == KeyCode::F10 && matches!(self.screen, Screen::Playing) {
            if let Some(g) = self.game.as_mut().filter(|g| g.eco.on) {
                g.force_display();
            }
            return;
        }
        // In a zoo world (creatures/zoo.rs), the next and previous pen.
        if down && matches!(code, KeyCode::PageDown | KeyCode::PageUp) && matches!(self.screen, Screen::Playing) {
            if let Some(g) = self.game.as_mut().filter(|g| g.ents.zoo.is_some()) {
                g.zoo_jump(if code == KeyCode::PageDown { 1 } else { -1 });
                return;
            }
        }
        if down && code == KeyCode::F11 {
            self.prefs.fullscreen = self.window.fullscreen().is_none();
            self.set_fullscreen(self.prefs.fullscreen);
            self.save_prefs(args);
            return;
        }
        match &self.screen {
            Screen::Playing => {}
            Screen::Loading => return,
            _ => {
                if down {
                    self.menu_key(args, code);
                }
                return;
            }
        }
        // The vehicle tuning panel, open with the stats while driving.
        if down {
            if let Some(g) = self.game.as_mut().filter(|g| g.settings.show_stats) {
                if input::tune_key(code).is_some_and(|k| g.ride.tune_key(k)) {
                    return;
                }
            }
        }
        // Backspace in a time trial: straight back to the line.
        if down && code == KeyCode::Backspace && self.game.as_ref().and_then(|g| g.activity.as_ref()).and_then(|a| a.controls()).is_some_and(|c| c.takes(crate::modes::Input::Restart)) {
            self.restart_race();
            return;
        }
        // Enter is not a binding: it is "go on" wherever something is
        // waiting, which today means playing another match (shooter/round.rs).
        if matches!(code, KeyCode::Enter | KeyCode::NumpadEnter) {
            self.actions.accept = true;
            return;
        }
        let action = input::action(code);
        if let Some(a) = action {
            if input::hold(&mut self.input, a, down) {
                return;
            }
        }
        if !down {
            return;
        }
        let Some(a) = action else { return };
        let Some(g) = &mut self.game else { return };
        match a {
            Action::Help => self.set_screen(Screen::Help { back: Back::Playing }),
            Action::Worlds => self.choose(args, Choice::Open, 0),
            Action::Escape => {
                if g.in_screenshot() {
                    self.actions.screenshot_toggle = true;
                } else if g.camera.wants_escape() {
                    self.actions.back = true;
                } else {
                    self.set_screen(Screen::Paused);
                }
            }
            Action::Glide => self.actions.glide = true,
            Action::FreeCamera => self.actions.toggle_fly = true,
            Action::Screenshot => self.actions.screenshot_toggle = true,
            Action::TakeScreenshot => self.actions.screenshot_take = true,
            Action::Photography => self.actions.photography = true,
            Action::Logbook => self.actions.logbook = true,
            Action::Frame => self.actions.frame = true,
            Action::Reload => self.actions.reload = true,
            Action::TiltRight => self.actions.tilt_right = true,
            Action::TiltLeft => self.actions.tilt_left = true,
            Action::Bike => self.actions.bike_toggle = true,
            Action::Kayak => self.actions.kayak_toggle = true,
            Action::Vehicle => self.actions.vehicle_toggle = true,
            Action::Camera => self.actions.cam_toggle = true,
            Action::Select(n) => self.actions.select = Some(n as usize),
            Action::Shadows => {
                g.settings.shadows = !g.settings.shadows;
                g.note(if g.settings.shadows { "SHADOWS ON" } else { "SHADOWS OFF" });
            }
            Action::Slopes => {
                let on = !g.settings.slopes;
                g.settings.slopes = on;
                let p = g.player.pos;
                g.streamer.set_smooth(on, p);
                g.note(if on { "SLOPES: ON" } else { "SLOPES: OFF" });
            }
            Action::NextHour => {
                let (h, name) = crate::world::clock::next_preset(g.hour);
                g.hour = h;
                g.note(name);
            }
            Action::NextWeather => {
                let k = g.weather.next_kind();
                g.weather.set(k);
                let m = k.name().to_uppercase();
                g.note(&m);
            }
            Action::NextSeason => {
                // Round the year to the next season this world has, arriving
                // in it at once rather than turning into it over half a
                // season: a key that takes a while to show what it did is
                // worse than no key.
                let s = g.year.calendar().after(g.year.season);
                g.year.set(s);
                let turn = g.year.turn();
                let p = g.player.pos;
                g.streamer.set_turn(turn, p);
                let m = s.name().to_uppercase();
                g.note(&m);
            }
            Action::Style => {
                g.settings.style = g.settings.style.next();
                let m = format!("STYLE: {}", g.settings.style.name().to_uppercase());
                g.note(&m);
            }
            Action::Stats => g.settings.show_stats = !g.settings.show_stats,
            Action::Minimap => g.settings.minimap = !g.settings.minimap,
            Action::WorldMap => g.map_toggle(),
            Action::Juice => g.toggle_juice(),
            Action::Lantern => {
                g.lantern_on = !g.lantern_on;
                g.note(if g.lantern_on { "LANTERN ON" } else { "LANTERN OFF" });
            }
            Action::Look => self.set_screen(Screen::Look {
                page: 0,
                pick: None,
                back: Back::Playing,
            }),
            Action::Edit => {
                self.open_edit(None);
                if self.edit.is_some() {
                    self.menu.at = 0;
                    self.set_screen(Screen::Edit {
                        page: 0,
                        pick: None,
                        open: None,
                        back: Back::Playing,
                    });
                }
            }
            Action::Save => g.save(),
            Action::EcoDebug => g.eco_toggle(),
            Action::EcoMap => g.eco_toggle_map(),
            Action::Pin => g.eco_pin(),
            Action::Freeze => g.eco_freeze(),
            Action::EcoStep => g.eco_step(),
            Action::EcoSpeed => g.eco_speed(),
            Action::EcoLayerBack => g.eco_layer(-1),
            Action::EcoLayerOn => g.eco_layer(1),
            // F11 is handled above, on every screen.
            Action::Fullscreen => {}
            // Held actions returned above.
            Action::Forward | Action::Back | Action::Left | Action::Right | Action::Jump | Action::Sprint | Action::Down | Action::Hook | Action::LookAround => {}
        }
        if matches!(a, Action::Shadows | Action::Slopes | Action::Style | Action::Stats | Action::Minimap | Action::Juice) {
            self.prefs_from_game(args);
        }
    }

    /// Open the EDIT page on `name` (a creature or a plant), with a studio
    /// in front of the player for whatever it turns out to be.
    fn open_edit(&mut self, name: Option<&str>) {
        if self.edit.is_some() {
            return;
        }
        let Some(game) = self.game.as_mut() else {
            self.note_flash("NO WORLD TO EDIT IN".to_string());
            return;
        };
        let aspect = self.config.width as f32 / self.config.height.max(1) as f32;
        match editor::open(game, name, aspect) {
            Ok((page, studio)) => {
                self.edit = Some(page);
                self.studio = Some(studio);
            }
            Err(x) => self.note_flash(format!("NOT OPENED: {}", x.to_uppercase())),
        }
    }

    /// Drop a list open under one of the page's rows, on the choice in
    /// force rather than at the top of a list it may be a long way down.
    fn open_edit_drop(&mut self, which: u16) {
        let Some(e) = self.edit.as_ref() else { return };
        let Some(lib) = self.game.as_ref().and_then(|g| g.library()) else { return };
        if e.options(which, lib).len() < 2 {
            return;
        }
        let at = e.drop_at(which, lib);
        self.edit_at = self.menu.at;
        if let Screen::Edit { page, pick, back, .. } = self.screen {
            self.set_screen(Screen::Edit { page, pick, open: Some(which), back });
        }
        self.menu.at = at;
        self.menu.top = at.saturating_sub(2);
    }

    /// Close whatever list the page has open, back onto its row.
    fn close_edit_drop(&mut self) {
        if let Screen::Edit { page, pick, open: Some(_), back } = self.screen {
            self.set_screen(Screen::Edit { page, pick, open: None, back });
            self.menu.at = self.edit_at;
            self.menu.top = 0;
            self.menu.shown = 0;
        }
    }

    /// Shut the studio down and put the world back as it was.
    fn close_edit(&mut self) {
        if let (Some(st), Some(game)) = (&mut self.studio, &mut self.game) {
            st.close(game);
            game.persist = st.persist_was;
        }
        self.studio = None;
        self.edit = None;
    }

    /// Rebuild the subject from the entry as it stands.
    fn edit_floor(&mut self) {
        if let (Some(e), Some(st), Some(game)) = (&self.edit, &mut self.studio, &mut self.game) {
            editor::floor(e, st, game);
        }
    }

    /// The page's retries while the ground under the studio streams in.
    fn edit_tick(&mut self, dt: f32) {
        let aspect = self.config.width as f32 / self.config.height.max(1) as f32;
        if let (Some(e), Some(st), Some(game)) = (&mut self.edit, &mut self.studio, &mut self.game) {
            editor::tick(e, st, game, aspect, dt);
        }
    }

    /// The race world on the line's overhead track picture into the page
    /// image, once per world; whether there is one to draw.
    fn track_picture(&mut self) -> bool {
        let world = self.prefs.last.world.clone();
        if self.track_pic.as_ref().map(|(w, _)| w) != Some(&world) {
            let img = racemenu::track_picture(&world).and_then(|p| menu::load_picture_at(&p, render::hud::IMAGE_PX, render::hud::IMAGE_PX));
            if let Some(img) = &img {
                self.renderer.upload_map(img);
                // A book page drawn before is gone from the image: drawn again.
                if let Some(g) = &mut self.game {
                    g.camera.page_dirty = true;
                }
            }
            self.track_pic = Some((world, img.is_some()));
        }
        self.track_pic.as_ref().is_some_and(|(_, ok)| *ok)
    }

    /// Put one world's pictures behind the menus, or every world's. Nothing
    /// happens while it is already showing the right set, and a world with
    /// no pictures of its own falls back to all of them rather than to a
    /// black screen.
    fn show_pictures(&mut self, world: Option<&str>, t: f32) {
        if self.slides_world.as_deref() == world {
            return;
        }
        self.slides_world = world.map(str::to_string);
        let mut pics = menu::picture_paths(world);
        if pics.is_empty() {
            pics = menu::picture_paths(None);
        }
        let seed = self.t0.elapsed().as_nanos() as u64;
        self.slides.retarget(pics, seed, t);
    }

    /// Draw the menus and the loading screen into the HUD.
    fn draw_screen(&mut self, w: f32, h: f32) {
        let t = self.now();
        let items = self.items();
        let over_world = self.screen.over_world();
        let fresh = std::mem::take(&mut self.screen_fresh);
        cards::begin(t, fresh);
        // A move to another line ticks, by key or under the mouse.
        if !fresh && self.menu.at != self.heard_at && !matches!(self.screen, Screen::Playing | Screen::Loading) {
            self.sound.menu(sound::Chime::Tick, 0.25);
        }
        self.heard_at = self.menu.at;
        // The screens under PLAY move (cards.rs): the card screens fade in
        // and lift the picked card, the list screens among them only fade
        // in, and every other screen lets a calm shade left from one of
        // them fade out.
        let cardy = matches!(self.screen, Screen::Modes { .. } | Screen::Kart { .. } | Screen::Worlds { .. } | Screen::Race { step: 0..=2, .. });
        let listy = matches!(self.screen, Screen::WorldPage { .. } | Screen::Race { .. } | Screen::Launch { .. } | Screen::Missions { .. });
        if !over_world && self.screen != Screen::Loading {
            // The launch screen shows the world on the line, the way the
            // loading screen does; everywhere else shows them all.
            let world = match self.screen {
                Screen::Launch { .. } | Screen::Race { .. } | Screen::WorldPage { .. } => Some(self.prefs.last.world.clone()),
                _ => None,
            };
            self.show_pictures(world.as_deref(), t);
            self.slides.update(&self.renderer, t);
            self.slides.draw(&mut self.hud, w, h, t);
        }
        match self.screen {
            Screen::Playing => cards::calm_off(),
            Screen::Loading => {}
            _ if !cardy => cards::shade_out(&mut self.hud, w, h),
            _ => {}
        }
        let start = self.hud.items.len();
        self.draw_menus(&items, over_world, t, w, h);
        if cardy || listy {
            cards::finish(&mut self.hud, &self.menu, start, cardy, menu::unit(w, h));
        }
    }

    /// `draw_screen`'s part for each screen.
    fn draw_menus(&mut self, items: &[menu::Item], over_world: bool, t: f32, w: f32, h: f32) {
        let s = menu::scale(h);
        let place = if over_world { Place::Centre } else { Place::Left };
        match &self.screen {
            Screen::Playing => {}
            Screen::Loading => {
                if let Some(l) = &mut self.loading {
                    l.slides.update(&self.renderer, t);
                    l.slides.draw(&mut self.hud, w, h, t);
                    let (phase, progress) = match l.streaming {
                        None => ("BUILDING THE LAND".to_string(), None),
                        Some(_) => ("GROWING THE VIEW".to_string(), Some(l.progress)),
                    };
                    menu::draw_loading(&mut self.hud, &l.name, &phase, progress, w, h, t);
                }
            }
            Screen::Title => {
                let foot = self.load_error.as_deref().unwrap_or("");
                menu::draw_menu(&mut self.hud, &mut self.menu, "", &items, foot, place, w, h);
                menu::draw_logo(&mut self.hud, w, h);
            }
            Screen::Paused => {
                let foot = match &self.flash {
                    Some((m, at)) if t - at < 2.0 => m.as_str(),
                    _ => "Esc to resume",
                };
                menu::draw_menu(&mut self.hud, &mut self.menu, "PAUSED", &items, foot, place, w, h);
                if let Some(g) = &self.game {
                    g.build_tune(&mut self.hud, w, h, true);
                }
            }
            Screen::Modes { .. } => playmenu::draw(&mut self.hud, &mut self.menu, w, h),
            Screen::Worlds { way, .. } => {
                let way = way_of(*way);
                self.thumbs.want(&worldmenu::worlds(way));
                self.thumbs.update(&self.renderer);
                worldmenu::draw_grid(&mut self.hud, &mut self.menu, way, &self.thumbs, &self.trophies, w, h)
            }
            Screen::WorldPage { way, .. } => {
                let way = way_of(*way);
                self.thumbs.want(&worldmenu::worlds(way));
                self.thumbs.update(&self.renderer);
                worldmenu::draw_page(&mut self.hud, &mut self.menu, &self.prefs.last, way, &self.thumbs, w, h)
            }
            Screen::Kart { .. } => racemenu::draw_events(&mut self.hud, &mut self.menu, &self.trophies, &self.race_records, &self.trial_bests, w, h),
            Screen::Race { step, .. } => match *step {
                0 => {
                    // The card under the mouse is the one picked; the
                    // buttons and arrows past the cards leave the pick be.
                    let event = self.kart_event;
                    let cards = racemenu::first_count(event);
                    if self.menu.at < cards {
                        self.race_pick = self.menu.at;
                        if event == racemenu::Event::Cup {
                            self.cup_pick = self.race_pick;
                        }
                    }
                    // What the first button starts: the picked cup or course
                    // with what was last chosen for it.
                    let mut l = self.prefs.last.clone();
                    let summary = match event {
                        racemenu::Event::Cup => racemenu::cups().get(self.race_pick).map(|c| racemenu::cup_summary(&l, c)).unwrap_or_default(),
                        _ => {
                            if let Some(c) = racemenu::courses().get(self.race_pick) {
                                racemenu::set_course(&mut l, &c.world, event);
                            }
                            racemenu::summary(&l)
                        }
                    };
                    let laps = launch::options(&l.world, l.def()).iter().find(|o| o.id == "laps").and_then(|o| l.value(o).parse().ok());
                    racemenu::draw_first(
                        &mut self.hud,
                        &mut self.menu,
                        event,
                        &self.race_records,
                        &self.trophies,
                        &self.trial_bests,
                        laps,
                        self.race_pick,
                        &summary,
                        w,
                        h,
                    )
                }
                racemenu::STEP_DRIVER | racemenu::STEP_KART => {
                    // The card under the mouse is the one the buttons act on.
                    if self.menu.at < racemenu::card_count(self.kart_event, *step) {
                        self.race_pick = self.menu.at;
                    }
                    self.thumbs.want_files(&racemenu::step_pictures(*step, racemenu::driver_build(&self.prefs.last)));
                    self.thumbs.update(&self.renderer);
                    if *step == racemenu::STEP_DRIVER {
                        racemenu::draw_drivers(&mut self.hud, &mut self.menu, self.kart_event, &self.thumbs, w, h)
                    } else {
                        racemenu::draw_karts(&mut self.hud, &mut self.menu, self.kart_event, &self.prefs.last, &self.thumbs, w, h)
                    }
                }
                _ => {
                    let event = self.kart_event;
                    let pic = event != racemenu::Event::Cup && self.track_picture();
                    let cup = racemenu::cups().get(self.cup_pick);
                    racemenu::draw_race(
                        &mut self.hud,
                        &mut self.menu,
                        &self.prefs.last,
                        event,
                        cup,
                        &self.race_records,
                        &self.trophies,
                        &self.trial_bests,
                        pic,
                        w,
                        h,
                    )
                }
            },
            Screen::Launch { open, .. } => {
                let open = *open;
                // With a list open, the screen behind it is drawn as it was
                // (the line it hangs from still picked) into a menu of its
                // own, so the hit boxes belong to the list.
                let here = self.game.as_ref().map(|_| worldload::selected());
                let base_items = menu::launch_items(&self.prefs.last, here.as_deref());
                let at = if open.is_some() { self.launch_at } else { self.menu.at };
                // The world list open: the line under the highlight says
                // what that world is, so the list can be read down.
                let foot = match open {
                    Some(1) => items.get(self.menu.at).map(|i| i.help),
                    _ => base_items.get(at).map(|i| i.help),
                }
                .filter(|h| !h.is_empty())
                .unwrap_or("Left and right to change, Enter to go");
                let mut behind = Menu {
                    at,
                    top: self.launch_top,
                    ..Menu::default()
                };
                let menu = if open.is_some() { &mut behind } else { &mut self.menu };
                menu::draw_menu(&mut self.hud, menu, "PLAY", &base_items, foot, place, w, h);
                if let Some(which) = open {
                    let anchor = behind.drops.get(which as usize).copied().unwrap_or([0.0; 4]);
                    let in_force = menu::drop_at(&self.prefs.last, which);
                    menu::dim(&mut self.hud, w, h);
                    menu::draw_dropdown(&mut self.hud, &mut self.menu, &items, anchor, in_force, w, h);
                }
            }
            Screen::Settings { .. } => {
                menu::draw_menu(&mut self.hud, &mut self.menu, "SETTINGS", &items, "Left and right, or a click, to change", place, w, h);
            }
            Screen::Juice { .. } => {
                menu::draw_menu(&mut self.hud, &mut self.menu, "JUICE", &items, menu::JUICE_FOOT, place, w, h);
            }
            Screen::Mutators { .. } => {
                // The picked mutator's own line, so the list can be read down.
                let foot = items.get(self.menu.at).map(|i| i.help).filter(|h| !h.is_empty()).unwrap_or("Enter, a click or left and right to tick; Esc when done");
                menu::draw_menu(&mut self.hud, &mut self.menu, "MUTATORS", &items, foot, place, w, h);
            }
            Screen::Look { page, pick, .. } => {
                let (page, pick) = (*page, *pick);
                // The cursor's range, out over the world beside the list.
                self.probe = if self.cursor.0 > menu::unit(w, h) * 44.0 { self.cursor_probe() } else { None };
                match pick {
                    Some(code) => {
                        let name = lookpage::swatch_name(code);
                        let foot = "Drag in the square, the hue bar or the distance bar; Esc when it is right";
                        let bar = {
                            let g = self.renderer.grade_of(self.style_now());
                            lookpage::stop_distance(g, code).map(|at| lookpage::DistBar::new(g, at, self.probe))
                        };
                        lookpage::draw(&mut self.hud, &mut self.menu, &name, &items, foot, w, h);
                        lookpage::draw_picker(&mut self.hud, self.pick_hsv, &name, bar, w, h);
                    }
                    None => {
                        let fresh = self.flash.as_ref().filter(|(_, at)| t - at < 4.0).map(|(m, _)| m.clone());
                        let foot = fresh.as_deref().unwrap_or_else(|| lookpage::page_foot(page));
                        lookpage::draw(&mut self.hud, &mut self.menu, lookpage::page_title(page), &items, foot, w, h);
                    }
                }
                if let (Some(d), Some(g)) = (self.probe, self.game.as_ref()) {
                    let grade = self.renderer.grade_of(g.settings.style);
                    lookpage::draw_probe(&mut self.hud, grade, d, self.cursor, w, h);
                }
            }
            Screen::Edit { page, pick, open, .. } => {
                let (page, pick, open) = (*page, *pick, *open);
                let heading = self.edit.as_ref().map(|e| e.title()).unwrap_or_default();
                let foot = self.edit.as_ref().map(|e| e.foot()).unwrap_or_default();
                // With a list open the panel behind it is drawn as it was,
                // into a menu of its own, so the hit boxes belong to the list.
                let mut behind = Menu {
                    at: if open.is_some() { self.edit_at } else { self.menu.at },
                    ..Menu::default()
                };
                if let Some(e) = self.edit.as_mut() {
                    let rows = e.rows();
                    let menu = if open.is_some() { &mut behind } else { &mut self.menu };
                    editor::panel::draw(&mut self.hud, menu, e, &rows, &heading, &foot, w, h);
                }
                if let Some(which) = open {
                    let anchor = behind.drops.get(self.edit_at).copied().unwrap_or([0.0; 4]);
                    let in_force = self.edit.as_ref().zip(self.game.as_ref().and_then(|g| g.library())).map_or(0, |(e, lib)| e.drop_at(which, lib));
                    menu::draw_dropdown(&mut self.hud, &mut self.menu, &items, anchor, in_force, w, h);
                }
                if let Some(i) = pick {
                    let name = self.edit.as_ref().map(|e| e.colour_label(page, i as usize)).unwrap_or_default();
                    lookpage::draw_picker(&mut self.hud, self.pick_hsv, &name, None, w, h);
                }
            }
            Screen::Missions { .. } => self.draw_missions(items, w, h),
            Screen::Help { back } => {
                let allowed = self.game.as_ref().map_or(modes::Allowed::all(), |g| g.ride.allowed);
                // Streamed to a TV, the controller is all there is: its box alone.
                let foot = match (self.stream, *back == Back::Playing) {
                    (true, true) => "B to resume",
                    (true, false) => "B to go back",
                    (false, true) => "H, Esc or a click to resume",
                    (false, false) => "H, Esc or a click to go back",
                };
                let controls = self.game.as_ref().and_then(|g| g.activity.as_ref()).and_then(|a| a.controls());
                game::draw_help(&mut self.hud, allowed, controls, w, h, s, foot, self.stream);
            }
        }
    }

    fn frame(&mut self, args: &Args) {
        // A hidden or zero-sized window has no swapchain worth drawing to:
        // acquiring one anyway is how clicking away used to end the run.
        let wsize = self.window.inner_size();
        if self.hidden || wsize.width == 0 || wsize.height == 0 {
            self.last = Instant::now();
            return;
        }
        let now = Instant::now();
        // The clamp keeps one long stall (a world loading, the window coming
        // back) from throwing the simulation forward in a single step. The
        // benchmark reports `raw`, not the clamped step: clamping it reported
        // a 300 ms hitch as 100 ms, so max_ms and p99 were capped at the
        // clamp and the worst frames of a run were invisible. Under vsync the
        // step is evened out to the refresh (`pacing`), because the loop's own
        // intervals bunch up while the display still shows one frame a refresh.
        // Parts left from a frame that ended early belong to no frame.
        trace::take();
        let loading = self.screen == Screen::Loading;
        let raw = (now - self.last).as_secs_f32();
        let dt = self.pacer.step(raw, self.config.present_mode == wgpu::PresentMode::Fifo);
        self.last = now;
        // The ecology map frees the mouse while it is open, and the view takes
        // it back when it closes.
        if self.screen == Screen::Playing {
            let free = self.game.as_ref().is_some_and(|g| g.eco.map || g.world_map.open);
            if free != self.map_free {
                self.map_free = free;
                if let (true, Some(g)) = (free, self.game.as_mut()) {
                    g.eco.cursor = Some(self.cursor);
                    g.world_map.cursor = Some(self.cursor);
                }
                self.grab(!free);
            } else if free && self.grabbed {
                self.grab(false);
            }
        }
        if self.screen == Screen::Loading {
            self.loading_step(args);
        }
        self.pad_frame(args, dt);
        // SITE LUSHNESS on the LOOK page: the ground's colour follows it on
        // the GPU at once; the grass is baked into the chunks, so once the
        // knob has held still the land round the player is built again.
        if let Some(g) = self.game.as_mut() {
            let want = self.renderer.grade_of(g.settings.style).site_lush;
            if world::site::settle_strength(want) {
                let p = g.player.pos;
                g.streamer.regen_all(p);
            }
        }
        let input = merge(&self.input, &self.pad_input);
        let (w, h) = (self.config.width, self.config.height);
        let in_world = self.game.is_some() && self.screen.over_world();
        self.hud.clear();
        // A cup's next course, asked for on the results (race/cup.rs), or
        // the cups again after its podium.
        let mut next_cup = None;
        let mut leave_cup = None;
        let mut run_done = None;
        if in_world {
            let g = self.game.as_mut().unwrap();
            if let Some(b) = &mut self.bench {
                if b.route == tools::bench::Route::Race {
                    // The race drives the camera; a bot drives the kart.
                    if let Some(rc) = g.activity.as_mut().and_then(|a| a.race_mut()) {
                        if !b.piloted {
                            rc.autopilot();
                            b.piloted = true;
                            b.duration = 900.0;
                        }
                        if rc.all_home() {
                            b.duration = b.t;
                        }
                    }
                } else {
                    let (p, yaw, pitch) = b.camera(g);
                    g.set_camera(p, yaw, pitch, true);
                }
                b.t += dt;
                b.times.push(raw * 1000.0);
                b.steps.push(dt * 1000.0);
                let st = &g.streamer.stats;
                if st.queued + st.busy > 0 {
                    b.loading_frames += 1;
                }
                b.max_queue = b.max_queue.max(st.queued + st.busy);
            }
            // Only Playing runs the world, so the bike and glider don't carry on
            // behind a menu. A benchmark flight keeps the world running.
            // The EDIT page keeps the world running, so the animal in the
            // studio goes on grazing while its entry is edited.
            if self.screen == Screen::Playing || matches!(self.screen, Screen::Edit { .. }) || self.bench.is_some() {
                // A held button is put back every frame, whoever took it out
                // of `actions` last frame (see `held`).
                if self.screen == Screen::Playing {
                    let after = lur_base::knob::LUR_PANIC_AFTER.or(-1.0f32);
                    if after >= 0.0 && g.time > after {
                        panic!("LUR_PANIC_AFTER: a test panic {after} s into play");
                    }
                    self.actions.dig |= self.held.0 || self.pad_fire.0;
                    self.actions.place |= self.held.1 || self.pad_fire.1;
                }
                let tr = trace::start();
                g.tick(dt, &input, &mut self.actions);
                trace::end("tick", tr);
                match g.outcome.take() {
                    Some(cup::Outcome::Next(cup)) => next_cup = Some((g.launch.clone(), cup)),
                    // Enter on a finished cup's final table: back to the cups.
                    Some(cup::Outcome::Leave) => leave_cup = Some(g.launch.mode),
                    // A mission's race is over: back to MISSIONS with it.
                    Some(cup::Outcome::Run(r)) => run_done = Some(*r),
                    _ => {}
                }
                // A setting the tick changed (V in a car) is in the prefs
                // before a menu can copy the prefs over the game's.
                if self.prefs.settings != g.settings {
                    self.prefs.settings = g.settings;
                    self.prefs.save(&args.save_dir);
                }
            }
            let tr = trace::start();
            g.stream(&mut self.renderer.terrain, self.pacer.accept_budget(g.streamer.stats.accept_ms, self.config.present_mode == wgpu::PresentMode::Fifo));
            trace::end("stream", tr);
            // The EDIT page rebuilds its subject's models as it is edited.
            let tr = trace::start();
            upload_models(&mut self.renderer, g);
            trace::end("models", tr);
            if g.seats() > 1 {
                // A HUD for each seat, sized to its view; the whole
                // window's is left for the menus.
                let views = g.seat_views(w, h);
                self.seat_huds.resize_with(views.len(), Hud::default);
                for (i, r) in views.iter().enumerate() {
                    g.swap_seat(i);
                    g.build_hud(&mut self.seat_huds[i], r[2] as f32, r[3] as f32);
                    g.swap_seat(i);
                }
                self.hud.clear();
            } else if self.screen == Screen::Playing {
                let tr = trace::start();
                g.build_hud(&mut self.hud, w as f32, h as f32);
                trace::end("hud", tr);
            }
            if let Some(img) = g.take_map_image() {
                self.renderer.upload_map(&img);
                // The track picture shared this image: load it again when asked.
                self.track_pic = None;
            }
        }
        if let Some((chosen, cup)) = next_cup {
            let chosen = chosen.at_cup_stop(cup);
            self.start_load(args, chosen, false);
            return;
        }
        if let Some(r) = run_done {
            self.mission_race_done(args, r);
            return;
        }
        // A challenge's cup goes back to its ladder.
        if leave_cup.is_some() && self.mission_cup_left(args) {
            leave_cup = None;
        }
        if leave_cup.is_some_and(|m| m != crate::launch::Mode::Race) {
            // An arena cup goes back to the arena's cards, where it began.
            self.trophies = race::records::Trophies::load(&args.save_dir);
            let i = playmenu::Way::ALL.iter().position(|w| *w == playmenu::Way::Arena).unwrap_or(0) as u8;
            self.set_screen(Screen::Worlds { back: Back::Paused, way: i });
            self.menu.at = 0;
            self.grid_reveal();
        } else if leave_cup.is_some() {
            self.race_records = race::records::Records::load(&args.save_dir);
            self.trophies = race::records::Trophies::load(&args.save_dir);
            self.kart_event = racemenu::Event::Cup;
            self.race_step(Back::Paused, 0);
        }
        if matches!(self.screen, Screen::Edit { .. }) {
            self.edit_tick(dt);
        }
        let tr = trace::start();
        self.hear(dt, w as f32, h as f32);
        trace::end("sound", tr);
        self.draw_screen(w as f32, h as f32);
        // Waiting here and in `present` is the display, not work: under vsync
        // it is most of a quick frame.
        let acquire = Instant::now();
        let surface = self.surface.get_current_texture();
        let mut wait = acquire.elapsed().as_secs_f32();
        let frame = match surface {
            Ok(f) => f,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.config.width = wsize.width;
                self.config.height = wsize.height;
                self.surface.configure(&self.gpu.device, &self.config);
                self.renderer.resize(wsize.width, wsize.height);
                return;
            }
            Err(e) => {
                eprintln!("surface: {e:?}");
                return;
            }
        };
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(self.config.format.add_srgb_suffix()),
            ..Default::default()
        });
        let tr = trace::start();
        // The GPU's frame time for the stats panel and a benchmark's report,
        // timed only while one of them wants it.
        self.renderer.set_gpu_timer(in_world && (self.bench.is_some() || self.game.as_ref().is_some_and(|g| g.settings.show_stats)));
        match (&mut self.game, in_world) {
            (Some(g), true) if g.seats() > 1 => {
                // Split: each seat's view drawn into its part of the window
                // with its own HUD, then the menus over them all.
                let mut first = None;
                for (i, r) in g.seat_views(w, h).into_iter().enumerate() {
                    g.swap_seat(i);
                    let aspect = r[2] as f32 / r[3].max(1) as f32;
                    g.prepare_frame(aspect);
                    let params = g.frame_params(aspect);
                    let stats = self.renderer.render_view(i, r, &g.streamer, &params, &self.seat_huds[i], &view);
                    first.get_or_insert(stats);
                    g.swap_seat(i);
                }
                self.renderer.render_ui_over(&self.hud, &view);
                g.last_render = first.unwrap_or_default();
                self.writing.append(&mut g.files);
            }
            (Some(g), true) => {
                let aspect = w as f32 / h.max(1) as f32;
                g.prepare_frame(aspect);
                let params = g.frame_params(aspect);
                let stats = self.renderer.render(&g.streamer, &params, &self.hud, &view);
                g.last_render = stats;
                let format = self.config.format.add_srgb_suffix();
                if g.take_screenshot_request() {
                    let path = screenshot::next_path(std::path::Path::new("screenshots"), &worldload::selected());
                    self.writing.push(screenshot::capture(&self.gpu, &mut self.renderer, g, format, w, h, path.clone()));
                    g.screenshot_saved(&path.display().to_string());
                }
                if let Some(plan) = g.take_shot(w, h) {
                    let (px, cw, ch) = screenshot::develop(&self.gpu, &mut self.renderer, g, format, w, h, &plan);
                    g.developed(px, cw, ch);
                }
                self.writing.append(&mut g.files);
            }
            _ => self.renderer.render_ui(&self.hud, &view),
        }
        trace::end("render", tr);
        let mut i = 0;
        while i < self.writing.len() {
            if self.writing[i].is_finished() {
                if let Ok(Err(e)) = self.writing.swap_remove(i).join() {
                    if let Some(g) = &mut self.game {
                        g.note(&format!("NOT SAVED: {e}"));
                    }
                }
            } else {
                i += 1;
            }
        }
        self.window.pre_present_notify();
        let presenting = Instant::now();
        frame.present();
        wait += presenting.elapsed().as_secs_f32();
        let work = now.elapsed().as_secs_f32() - wait;
        self.pacer.work = work;
        if let Some(g) = self.game.as_mut().filter(|_| !loading) {
            g.note_work(work * 1000.0);
            g.gpu_ms = self.renderer.gpu_ms();
        }
        if let Some(b) = self.bench.as_mut().filter(|_| !loading) {
            b.frame(work * 1000.0, wait * 1000.0, trace::peek);
        }
        // A loading frame is slow on purpose.
        if loading {
            trace::take();
        } else if let Some(line) = trace::frame_done(work * 1000.0, wait * 1000.0) {
            if self.trace {
                if let Some(g) = &self.game {
                    let st = &g.streamer.stats;
                    eprintln!(
                        "{line} | stream: accept {:.1} x{} plan {:.1} vis {:.1} unload {:.1} x{} | queued {} busy {}",
                        st.accept_ms, st.accepted, st.plan_ms, st.vis_ms, st.unload_ms, st.unloaded, st.queued, st.busy
                    );
                } else {
                    eprintln!("{line}");
                }
            }
        }
    }
}

impl Running {
    /// This frame's sound: survey the world round the listener and hand the
    /// moment to the device, with the ambience let through in full while
    /// playing, turned down behind a menu, and gone with no world or no
    /// focus. With the readout on (F9), draw what the ambience is made of.
    fn hear(&mut self, dt: f32, w: f32, h: f32) {
        let in_world = self.game.is_some() && self.screen.over_world();
        let duck = if !self.focused || !in_world {
            0.0
        } else if self.screen == Screen::Playing || matches!(self.screen, Screen::Edit { .. }) {
            1.0
        } else {
            0.35
        };
        let (heard, facing) = match (&self.game, in_world) {
            (Some(g), true) => {
                let (eye, fwd) = g.listener();
                // The match and the feet are only watched while the world
                // runs; behind a menu nothing moves to be heard.
                if duck >= 1.0 {
                    self.watch.look(g, dt, eye);
                }
                let noises = sound::take_noises();
                if duck >= 1.0 {
                    self.sound.play(&noises, eye, [fwd.x, fwd.z]);
                    if self.sound.musical() {
                        self.feel.hear(&noises, eye);
                    }
                }
                let mut heard = self.ear.hear(g, dt);
                if let Some(car) = g.ride.car() {
                    let s = &car.spec;
                    heard.motor = if car.stalled { 0.0 } else { 0.45 + 0.55 * car.load };
                    heard.motor_hz = s.idle_hz + (s.top_hz - s.idle_hz) * car.rpm;
                    heard.motor_load = car.load;
                    heard.scrub = car.wheels.iter().filter(|w| w.down).map(|w| (w.slide / 6.0 + w.spin * 0.4).min(1.0)).fold(0.0, f32::max);
                }
                if self.sound.musical() && duck >= 1.0 {
                    self.feel.read(g, &self.ear.why, &heard, dt);
                }
                (heard, [fwd.x, fwd.z])
            }
            _ => {
                self.ear.reset();
                self.feel = sound::mood::Feel::default();
                sound::take_noises();
                (sound::Heard::default(), [0.0, -1.0])
            }
        };
        let loud = self.game.as_ref().map_or(1.0, |g| g.loudness());
        let mirror = self.game.as_ref().is_some_and(|g| g.mirrored());
        // The music goes on under a menu, softer over a world, and stops with
        // everything else when the window is not the one being used.
        let score = match (self.focused, in_world) {
            (false, _) => 0.0,
            (_, false) => 1.0,
            _ => (0.45 + 0.55 * duck) * loud,
        };
        let mood = self.feel.mood;
        self.sound.update(sound::Cue { heard, facing, duck: duck * loud, mirror, mood, score, ..sound::Cue::default() });
        if self.hearing && in_world {
            let s = (h / 1080.0).max(0.6) * 15.0;
            let mut y = h * 0.18;
            let ink = [0.92, 0.95, 1.0, 0.95];
            let head = if self.sound.playing() {
                {
                    let (name, rate) = self.sound.device();
                    format!("SOUND {} AT {rate} HZ", name.to_uppercase())
                }
            } else {
                "SOUND OFF".to_string()
            };
            self.hud.rect(w - s * 34.0, y - s * 1.2, s * 33.0, s * 1.5 * 12.0 + s, [0.0, 0.0, 0.0, 0.55]);
            for line in std::iter::once(head).chain(self.ear.lines(&heard)).chain([self.feel.line(self.sound.musical())]) {
                self.hud.text(w - s * 33.0, y, s, ink, &line);
                y += s * 1.5;
            }
        }
    }
}

/// Hand the renderer the models again after the EDIT page rebuilt one. A
/// frame drawn before this would reach past the end of the renderer's model
/// list for the subject's own model, so it runs before anything is drawn.
pub(crate) fn upload_models(renderer: &mut Renderer, game: &mut Game) {
    if std::mem::take(&mut game.palette_dirty) && !game.models_dirty {
        renderer.set_palette(&game.palette);
    }
    if !game.models_dirty {
        return;
    }
    game.models_dirty = false;
    renderer.set_models(game.models.iter().map(|m| m.meshes()), &game.palette);
}

/// Hand the renderer everything it needs from the loaded world: heightmap,
/// size, sea level, mist, models and their palette.
pub(crate) fn show_world(renderer: &mut Renderer, game: &Game) {
    let gen = game.generator();
    // The maps keep one world's texel size over an atlas (`map_side`).
    let side = |base: u32| render::map_side(base, gen.spec.size_m) as usize;
    let heights = gen.height_grid(side(render::HEIGHTS_N));
    let shore = gen.shore_grid(side(render::HEIGHTS_N));
    renderer.set_world(&heights, &shore, gen.spec.size_m, gen.spec.sea_level_m);
    if let Some(w) = gen.world.as_ref().filter(|w| w.f.tide.on()) {
        renderer.set_tide(w.f.tide.range);
    }
    if let Some(w) = gen.world.as_ref() {
        if let Some(s) = w.def.surf {
            renderer.set_surf(s.uniform(), w.f.shore.uniform());
        }
        renderer.set_moss(world::moss::uniform(w));
    }
    let mist_n = side(render::MIST_N);
    renderer.set_mist(&gen.mist_grid(mist_n), mist_n, gen.water_grid(mist_n));
    let lush = gen.lush_grid(side(render::SITE_N)).filter(|_| world::site::lush_on());
    renderer.set_site(lush.as_deref(), gen.shade_grid(side(render::SITE_N)).as_deref(), side(render::SITE_N));
    renderer.set_underwater(gen.world.as_ref().map(|w| w.def.underwater).unwrap_or_default());
    let (water, sheets, spots) = gen.river_buffers();
    renderer.set_rivers(&water, &sheets, &spots);
    renderer.set_models(game.models.iter().map(|m| m.meshes()), &game.palette);
    let (looks, errors) = library::load_looks(&library::data_root());
    for e in errors {
        eprintln!("looks: {e}");
    }
    let world_look = gen.world.as_ref().and_then(|w| w.look.clone());
    let looks: Vec<(render::Style, library::LookDef)> = looks
        .into_iter()
        .filter_map(|d| match render::Style::parse(&d.name) {
            Some(style) => Some((style, d)),
            None => {
                eprintln!("looks: {} is not a style", d.name);
                None
            }
        })
        .collect();
    for (style, d) in &looks {
        let (look, grade) = lookpage::of_style(d, world_look.as_ref(), *style);
        renderer.set_grade(*style, grade);
        renderer.set_look(*style, look);
    }
    // An atlas: each tile's own light and water, blended across the seams
    // as the camera moves (`Renderer::set_tiles`).
    if gen.tiles.is_empty() {
        return;
    }
    let tiles = gen
        .worlds()
        .into_iter()
        .map(|(w, at)| {
            let looks = render::Style::ALL
                .iter()
                .map(|&style| match looks.iter().find(|(s, _)| *s == style) {
                    Some((_, d)) => lookpage::of_style(d, w.look.as_ref(), style),
                    None => (renderer.look_of(style), renderer.grade_of(style).clone()),
                })
                .collect();
            let (surf, swell) = w.def.surf.map_or(([0.0; 4], [0.0; 4]), |s| (s.uniform(), w.f.shore.uniform()));
            render::TileEnv {
                at,
                size: w.f.size,
                looks,
                under: w.def.underwater,
                tide: if w.f.tide.on() { w.f.tide.range } else { 0.0 },
                surf,
                swell,
            }
        })
        .collect();
    renderer.set_tiles(tiles);
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.run.is_some() {
            return;
        }
        let a = &self.args;
        let mut prefs = Prefs::load(&a.save_dir);
        // Flags on the command line win over the saved settings.
        if let Some(s) = a.style {
            prefs.settings.style = s;
        }
        if !a.shadows {
            prefs.settings.shadows = false;
        }
        if a.blocky {
            prefs.settings.slopes = false;
        }
        if a.voxel_creatures {
            prefs.settings.smooth_creatures = false;
        }
        if a.no_feathers {
            prefs.settings.feathers = false;
        }
        if a.people {
            prefs.settings.townspeople = true;
        }
        if a.vsync {
            prefs.vsync = true;
        }
        // On a TV the frame stats are clutter: each stream starts without
        // them. SETTINGS, PERFORMANCE STATS brings them back for that run.
        if a.stream {
            prefs.settings.show_stats = false;
        }
        if a.view_set {
            prefs.view = a.view;
        }
        // A maximized window, or borderless fullscreen when that is the setting.
        let mut attrs = Window::default_attributes()
            .with_title(menu::TITLE)
            .with_inner_size(winit::dpi::PhysicalSize::new(a.size.0, a.size.1))
            .with_maximized(true)
            .with_visible(false);
        // Sunshine captures the primary monitor unless told otherwise. These
        // two leave the prefs alone, so a stream doesn't change the saved ones.
        if a.stream {
            attrs = attrs.with_fullscreen(Some(Fullscreen::Borderless(el.primary_monitor())));
        } else if prefs.fullscreen {
            attrs = attrs.with_fullscreen(Some(Fullscreen::Borderless(None)));
        }
        let window = Arc::new(el.create_window(attrs).expect("window"));
        let instance = Gpu::instance(a.dx12);
        let surface = instance.create_surface(window.clone()).expect("surface");
        let gpu = Gpu::new(instance, Some(&surface));
        let caps = surface.get_capabilities(&gpu.adapter);
        let format = caps.formats.iter().copied().find(|f| f.is_srgb()).unwrap_or(caps.formats[0]);
        // A stream runs Fast (mailbox): no tearing, and less lag than On.
        let present = if a.stream { present_mode(&caps.present_modes, false, true) } else { present_mode(&caps.present_modes, prefs.vsync, prefs.mailbox) };
        let size = window.inner_size();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: present,
            desired_maximum_frame_latency: frame_latency(present),
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![format.add_srgb_suffix()],
        };
        surface.configure(&gpu.device, &config);
        // The renderer reads the library's materials (colours, texture layers,
        // flags) when it is made, so install them before any world loads. The
        // library is shared by every world and installed once.
        let _ = worldload::library();
        let renderer = Renderer::new(&gpu, config.format.add_srgb_suffix(), config.width, config.height, self.args.msaa.unwrap_or(prefs.msaa));
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        let sound = sound::Sound::new(prefs.sound);
        let refresh = refresh_interval(&window);
        let mut run = Running {
            window,
            surface,
            config,
            present_modes: caps.present_modes.clone(),
            gpu_name: format!("{}  {:?}", gpu.describe(), present),
            gpu,
            renderer,
            game: None,
            hud: Hud::default(),
            seat_huds: Vec::new(),
            input: MoveInput::default(),
            writing: Vec::new(),
            actions: Actions::default(),
            held: (false, false),
            pad: pad::Pad::new(),
            pad_input: MoveInput::default(),
            pad_fire: (false, false),
            stream: a.stream,
            last_panic: None,
            pad_on: false,
            pad_repeat: (0, 0.0),
            last: Instant::now(),
            cap_due: Instant::now(),
            pacer: Pacer::new(refresh, lur_base::knob::VOXEL_PACING.off()),
            trace: lur_base::knob::VOXEL_TRACE.is_set(),
            t0: Instant::now(),
            grabbed: false,
            map_free: false,
            bench: None,
            screen: Screen::Title,
            menu: Menu::default(),
            cursor: (0.0, 0.0),
            prefs,
            slides: Slides::new(menu::picture_paths(None), seed),
            loading: None,
            flash: None,
            held_look: Vec::new(),
            pick_hsv: [0.0; 3],
            look_at: 0,
            drag: None,
            scrolling: false,
            tune_drag: None,
            edit_on_load: false,
            probe: None,
            load_error: None,
            edit: None,
            studio: None,
            edit_at: 0,
            cam_drag: None,
            cam_last: (0.0, 0.0),
            launch_at: 0,
            race_records: race::records::Records::default(),
            trophies: race::records::Trophies::default(),
            trial_bests: racemenu::TrialBests::default(),
            thumbs: thumbs::Thumbs::default(),
            screen_fresh: true,
            heard_at: 0,
            launch_top: 0,
            race_pick: 0,
            kart_event: racemenu::Event::default(),
            cup_pick: 0,
            slides_world: None,
            track_pic: None,
            hidden: false,
            focused: true,
            quit: false,
            sound,
            ear: sound::bed::Ear::default(),
            watch: sound::watch::Watch::default(),
            feel: sound::mood::Feel::default(),
            hearing: false,
            missions: missions::Ui::default(),
        };
        // `--world` (or `--bench`) goes straight into a world; otherwise the title screen.
        if self.args.world.is_some() || self.args.bench {
            let name = worldload::selected();
            // The command line has no launch screen behind it: the world's
            // own defaults, which is the mode it is built for.
            run.start_load(&self.args, launch::Chosen::for_world(&name), true);
        }
        // The window was made hidden so Windows never shows its blank white
        // client area while the GPU starts. Draw the first frame now (a hidden
        // window gets no redraw events) and only then show it.
        run.frame(&self.args);
        run.window.set_visible(true);
        if self.args.stream {
            // Started by a service, it can open behind what is on the desktop.
            run.window.focus_window();
        }
        self.run = Some(run);
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(r) = &mut self.run else { return };
        let args = &self.args;
        match event {
            WindowEvent::CloseRequested => r.quit = true,
            WindowEvent::Resized(s) => {
                if s.width > 0 && s.height > 0 {
                    r.hidden = false;
                    r.config.width = s.width;
                    r.config.height = s.height;
                    r.surface.configure(&r.gpu.device, &r.config);
                    r.renderer.resize(s.width, s.height);
                } else {
                    // Minimized: the swapchain stays as it is until it is back.
                    r.hidden = true;
                }
            }
            WindowEvent::Occluded(o) => r.hidden = o,
            // It may be on another monitor now, at another refresh rate.
            WindowEvent::Moved(_) => r.pacer.refresh = refresh_interval(&r.window),
            WindowEvent::Focused(on) => {
                r.focused = on;
                if !on && r.screen == Screen::Playing {
                    r.set_screen(Screen::Paused);
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    let pressed = event.state == ElementState::Pressed;
                    if pressed {
                        r.pad_on = false;
                    }
                    if !event.repeat || !pressed {
                        r.key(args, code, pressed);
                    } else if r.screen != Screen::Playing
                        && matches!(
                            code,
                            KeyCode::ArrowUp | KeyCode::ArrowDown | KeyCode::ArrowLeft | KeyCode::ArrowRight | KeyCode::KeyW | KeyCode::KeyS | KeyCode::KeyA | KeyCode::KeyD
                        )
                    {
                        // Held arrows keep moving through a menu, and keep
                        // winding a value up or down.
                        r.key(args, code, true);
                    } else if r.screen == Screen::Playing && input::tune_key(code).is_some() && code != KeyCode::KeyP {
                        r.key(args, code, true);
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                r.cursor = (position.x as f32, position.y as f32);
                if r.screen == Screen::Playing && r.map_free {
                    if let Some(g) = r.game.as_mut() {
                        if g.world_map.open {
                            g.map_mouse_move(r.cursor.0, r.cursor.1);
                        } else {
                            g.eco_mouse_move(r.cursor.0, r.cursor.1);
                        }
                    }
                }
                if let Some((i, x0, base)) = &r.tune_drag {
                    // A step for every 8 pixels across.
                    let steps = ((r.cursor.0 - x0) / 8.0).round();
                    let (i, base) = (*i, base.clone());
                    if let Some(g) = r.game.as_mut() {
                        g.ride.tune_apply(i, &base, steps);
                    }
                } else if let Some(orbit) = r.cam_drag {
                    let (dx, dy) = (r.cursor.0 - r.cam_last.0, r.cursor.1 - r.cam_last.1);
                    r.cam_last = r.cursor;
                    let h = r.config.height as f32;
                    if let Some(st) = r.studio.as_mut() {
                        if orbit {
                            st.cam.orbit(dx, dy);
                        } else {
                            st.cam.pan(dx, dy, game::FOV_Y, h);
                        }
                    }
                } else if r.scrolling {
                    let n = r.scroll_len();
                    r.menu.drag_to(n, r.cursor.1);
                } else if let Some(which) = r.drag {
                    r.pick_drag(which);
                } else if r.screen != Screen::Playing {
                    if let Some(i) = r.menu.hit(r.cursor.0, r.cursor.1) {
                        r.menu.at = i;
                    }
                    if matches!(r.screen, Screen::Missions { .. }) {
                        r.mission_mouse();
                    }
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let down = state == ElementState::Pressed;
                if down {
                    r.pad_on = false;
                }
                let map_took = r.screen == Screen::Playing
                    && r.map_free
                    && matches!(button, MouseButton::Left | MouseButton::Right)
                    && r.game.as_mut().is_some_and(|g| g.map_mouse_button(button == MouseButton::Left, down) || g.eco_mouse_button(button == MouseButton::Left, down));
                match r.screen {
                    Screen::Playing if map_took => {}
                    Screen::Playing => match button {
                        MouseButton::Left => {
                            r.held.0 = down;
                            r.actions.dig = down;
                        }
                        MouseButton::Right => {
                            r.held.1 = down;
                            r.actions.place = down;
                        }
                        MouseButton::Back | MouseButton::Forward => r.input.hook = down,
                        MouseButton::Middle if down => r.actions.autofocus = true,
                        _ => {}
                    },
                    Screen::Loading => {}
                    _ => {
                        if !down {
                            r.drag = None;
                            r.scrolling = false;
                            r.cam_drag = None;
                            r.tune_drag = None;
                        } else if r.screen == Screen::Paused && r.tune_press(button) {
                        } else if r.on_studio() && matches!(button, MouseButton::Left | MouseButton::Right | MouseButton::Middle) {
                            // Out over the studio the mouse turns the camera:
                            // left drags it round the subject, the others
                            // slide the view across it.
                            r.cam_drag = Some(button == MouseButton::Left);
                            r.cam_last = r.cursor;
                        } else if r.menu.on_thumb(r.cursor.0, r.cursor.1) || (matches!(r.screen, Screen::Worlds { .. }) && r.on_track()) {
                            // The world grid's track jumps the thumb to the
                            // press as well, as the thumb is small there.
                            r.scrolling = true;
                            let n = r.scroll_len();
                            r.menu.drag_to(n, r.cursor.1);
                        } else if matches!(button, MouseButton::Left | MouseButton::Right) {
                            // In the picker, a press inside the square or the
                            // hue strip starts a drag.
                            match r.pick_region() {
                                Some(which) => {
                                    r.drag = Some(which);
                                    r.pick_drag(which);
                                }
                                None => r.menu_click(args, button == MouseButton::Right),
                            }
                        }
                    }
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let d = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32,
                };
                let tune = if r.screen == Screen::Paused { r.tune_hover() } else { None };
                if let (Some(game::TuneHit::Line(i)), true) = (tune, d != 0.0) {
                    if let Some(g) = r.game.as_mut() {
                        g.ride.tune_step(i, d.signum());
                    }
                } else if d != 0.0 && r.screen == Screen::Playing && r.map_free {
                    if let Some(g) = r.game.as_mut() {
                        if g.world_map.open {
                            g.map_wheel(d);
                        } else {
                            g.eco_wheel(d);
                        }
                    }
                } else if d != 0.0 && r.screen == Screen::Playing {
                    r.actions.brush_delta = if d > 0.0 { 1 } else { -1 };
                } else if d != 0.0 && matches!(r.screen, Screen::Edit { open: None, pick: None, .. }) && !r.on_studio() {
                    if let Some(e) = r.edit.as_mut() {
                        e.scroll(if d > 0.0 { -2 } else { 2 });
                    }
                } else if d != 0.0 && r.on_studio() {
                    if let Some(st) = r.studio.as_mut() {
                        st.cam.dolly(if d > 0.0 { 1.0 } else { -1.0 });
                    }
                } else if d != 0.0 && matches!(r.screen, Screen::Worlds { .. }) {
                    // The world grid rolls a row a notch; the pick stays
                    // where it was until the mouse or a key moves it.
                    let g = worldmenu::grid(r.config.width as f32, r.config.height as f32);
                    let n = r.items().len();
                    worldmenu::scroll(&mut r.menu, n, &g, if d > 0.0 { -1 } else { 1 });
                } else if d != 0.0 && r.menu.shown > 0 {
                    // An open list rolls under the wheel without the choice
                    // moving with it, which is what a list does everywhere
                    // else and what the caret at the bottom could not do.
                    let n = r.items().len();
                    r.menu.scroll(n, if d > 0.0 { -1 } else { 1 });
                }
            }
            WindowEvent::RedrawRequested => {
                // A panic in a frame takes the world down, not the game:
                // crash.log has it (crash_log), and the title comes back.
                if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| r.frame(args))).is_err() {
                    r.recover_from_panic();
                }
                if let Some(b) = &r.bench {
                    if b.t >= b.duration {
                        let mut report = b.report();
                        // The GPU's average over the last 120 frames timed.
                        if let Some(ms) = r.renderer.gpu_ms() {
                            report["gpu_ms_recent"] = ms.into();
                        }
                        println!("{}", serde_json::to_string_pretty(&report).unwrap());
                        r.quit = true;
                    }
                }
            }
            _ => {}
        }
        if r.quit {
            r.prefs_from_game(args);
            if let Some(g) = &mut r.game {
                g.save();
            }
            el.exit();
        }
    }

    fn device_event(&mut self, _el: &ActiveEventLoop, _id: DeviceId, event: DeviceEvent) {
        let Some(r) = &mut self.run else { return };
        if let DeviceEvent::MouseMotion { delta } = event {
            if let (true, Some(g)) = (r.grabbed, &mut r.game) {
                // Slower through the sighting compass, in step with its narrower view.
                let s = 0.0022 * g.fov() / game::FOV_Y;
                // Mirrored, the view turns the way the mouse goes on screen.
                let turn = if g.mirrored() { -1.0 } else { 1.0 };
                g.player.yaw -= turn * delta.0 as f32 * s;
                g.player.pitch = (g.player.pitch - delta.1 as f32 * s).clamp(-1.55, 1.55);
            }
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let Some(r) = &mut self.run else { return };
        // With vsync off nothing paces the loop, so behind a menu or out of
        // focus it submitted frames as fast as the CPU could build them --
        // thousands a second, the GPU falling further behind each one. Idle at
        // 60 instead. Loading and a benchmark still run flat out.
        let idle = (!r.focused || r.screen != Screen::Playing) && r.screen != Screen::Loading && r.bench.is_none();
        if idle {
            let next = r.last + Duration::from_millis(16);
            if Instant::now() < next {
                el.set_control_flow(ControlFlow::WaitUntil(next));
                return;
            }
        }
        // The frame cap: wait out most of what is left of the frame's share,
        // then spin through the last of it, since a wait comes back up to a
        // millisecond late and frames would arrive unevenly.
        // A frame is due one interval after the last was due, not after it
        // started, so the time between the two does not add up; a frame more
        // than an interval late starts the count again.
        if let Some(gap) = r.frame_gap() {
            let now = Instant::now();
            let mut due = r.cap_due + gap;
            if due + gap < now {
                due = now;
            }
            if now + CAP_SPIN < due {
                el.set_control_flow(ControlFlow::WaitUntil(due - CAP_SPIN));
                return;
            }
            while Instant::now() < due {
                std::hint::spin_loop();
            }
            r.cap_due = due;
        }
        el.set_control_flow(ControlFlow::Poll);
        r.window.request_redraw();
    }
}

#[cfg(test)]
mod cap_tests {
    use super::cap_interval;
    use std::time::Duration;

    /// The cap is off at 0 and under vsync, and the switch wins over the
    /// setting, 0 included.
    #[test]
    fn the_frame_cap_holds_only_without_vsync() {
        assert_eq!(cap_interval(0, None, false), None);
        assert_eq!(cap_interval(60, None, true), None);
        assert_eq!(cap_interval(100, None, false), Some(Duration::from_secs_f32(0.01)));
        assert_eq!(cap_interval(100, Some(50.0), false), Some(Duration::from_secs_f32(0.02)));
        assert_eq!(cap_interval(100, Some(0.0), false), None);
        assert_eq!(cap_interval(0, Some(f32::NAN), false), None);
    }
}
