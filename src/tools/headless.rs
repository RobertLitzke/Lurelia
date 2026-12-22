//! Rendering without a window (--headless): screenshots, stats, ride demos,
//! scripted digging and the anim sheet.

use crate::cli::Args;
use crate::game::{Actions, Game};
use crate::menu::{self, Menu, Place, Prefs, Slides};
use crate::player::MoveInput;
use crate::render::Renderer;
use crate::tools::bench::Bench;
use crate::{game, new_game, render::Gpu, ride, screenshot, show_world};
use crate::{render, worldload};
use glam::Vec3;
use lur_ui::hud::Hud;
use std::time::{Duration, Instant};

/// Ride for a few seconds before a headless screenshot, printing what happens.
pub fn ride_demo(game: &mut Game, renderer: &mut Renderer, kind: &str, args: &Args) {
    use ride::Mode;
    let wing = kind == "wing" || kind == "launch";
    game.player.fly = false;
    game.spawned = true;
    let mut r = std::mem::take(&mut game.ride);
    if kind == "launch" {
        game.player.body.on_ground = true;
        r.glide_key(&mut game.player);
    } else if wing {
        game.player.body.vel = game.player.forward() * 18.0;
        r.launch_wing(&mut game.player);
    } else if kind == "kayak" || kind == "foil" {
        let level = game.water_at(game.player.pos).0;
        r.toggle_kayak(&mut game.player, &game.store, level);
        if kind == "foil" && r.mode == Mode::Kayak {
            r.toggle_bike(&mut game.player);
        }
    } else if kind == "drive" || kind == "park" {
        game.player.body.on_ground = true;
        if let Some(v) = &args.vehicle {
            match r.vehicles.iter().position(|n| n == v) {
                Some(k) => r.vehicle_pick = k,
                None => eprintln!("--vehicle {v}: this world has {:?}", r.vehicles),
            }
        }
        r.vehicle_key(&mut game.player, &game.store);
    } else if kind == "race" {
        // The race starts itself on the first tick, and drives the player.
    } else if kind == "rope" || kind == "climb" {
        // The rope is thrown on the first ticks, at whatever the view is on;
        // climbing just walks (W) into whatever is ahead.
    } else {
        game.player.body.on_ground = true;
        r.toggle_bike(&mut game.player);
    }
    r.set_chase(args.chase);
    game.settings.drive_chase = args.chase;
    game.ride = r;
    let input = MoveInput {
        forward: !wing && kind != "race",
        sprint: args.boost,
        down: args.tuck,
        ..Default::default()
    };
    let mut actions = Actions::default();
    let secs = if args.ride_secs > 0.0 { args.ride_secs } else { 4.0 };
    let ticks = (secs / game::STEP) as i32;
    // Vertical jolt while on the ground: RMS of the change in vertical speed
    // per tick, m/s per tick (how bumpy the ride is).
    let (mut ys, mut jolts) = (Vec::new(), Vec::new());
    // --ride-realtime: hold each tick to its real 1/60 s, streaming in the
    // spare time, so what is loaded and drawn at the end is what a player
    // at that point would have (a free-running ride outruns the streamer).
    let realtime = args.hooks.ride_realtime;
    let ride_t0 = Instant::now();
    for i in 0..ticks {
        // Z gets the rope out, Z again throws it.
        let mut inp = MoveInput {
            hook: kind == "rope" && (i == 0 || i == 2),
            ..input
        };
        // Park: brake to a stop over the last four seconds, then
        // tap U to get out and stand a moment beside it.
        if kind == "park" && i > ticks - 240 {
            inp.forward = false;
            inp.back = i < ticks - 90;
            if i == ticks - 80 {
                game.ride.vehicle_key(&mut game.player, &game.store);
            }
        }
        // A headless race runs many times faster than the streamer can load
        // the road ahead, and the player's kart stops dead at the edge of the
        // loaded world (`Vehicle::waiting`) while the clock and the rivals
        // run on. Wait for the world here instead, as a real frame rate
        // would, so the autopilot's times mean something.
        if kind == "race" {
            let t0 = Instant::now();
            while game.ride.car().is_some_and(|c| !c.ground_loaded(&game.store)) && t0.elapsed() < Duration::from_secs(20) {
                game.stream(&mut renderer.terrain, Duration::from_millis(20));
                std::thread::sleep(Duration::from_millis(1));
            }
            if let Some(c) = game.ride.car().filter(|c| !c.ground_loaded(&game.store)) {
                let p = c.pos();
                let v = c.b.vel;
                eprintln!("KART_WAIT: ground never loaded at {p:?}, vel {v:?}");
            }
        }
        game.tick(game::STEP, &inp, &mut actions);
        // --kart-orbit S: the camera that circles the car after a race's
        // finish, S seconds round, for a look at the kart from any side.
        if i == ticks - 1 {
            if let Some(t) = args.hooks.kart_orbit {
                game.ride.orbit = Some((t, t));
            }
            // --kart-look DEG,DIST,UP[,AIM]: a fixed camera on the car, aimed
            // AIM metres over it (default 0.25, its middle; a kart driver's
            // head is about 1.0), from DEG round from its front (positive to
            // its left), DIST out and UP over the point aimed at.
            let look: &[f32] = args.hooks.kart_look.as_deref().unwrap_or(&[]);
            match look[..] {
                [deg, dist, up] => game.ride.showcase = Some([deg, dist, up, 0.25]),
                [deg, dist, up, aim] => game.ride.showcase = Some([deg, dist, up, aim]),
                _ => {}
            }
        }
        if kind == "race" {
            if let Some(rc) = game.activity.as_mut().and_then(|a| a.race_mut()) {
                if i == 0 {
                    rc.autopilot();
                    rc.set_flat(args.hooks.kart_flat);
                }
                // --race-until WHAT: stop for a shot when it happens.
                if let Some(what) = args.hooks.race_until.as_deref() {
                    let air = what.strip_prefix("air:").and_then(|s| s.parse::<f32>().ok());
                    let up = game.ride.car().map_or(0.0, |c| if c.grounded == 0 { c.air_time } else { 0.0 });
                    let hit = match air {
                        Some(s) => up >= s,
                        None => rc.stop_for(what),
                    };
                    if hit {
                        println!("race stopped for {what} at {}", rc.status());
                        if let [deg, dist, up, ref rest @ ..] = args.hooks.kart_look.as_deref().unwrap_or(&[])[..] {
                            game.ride.showcase = Some([deg, dist, up, rest.first().copied().unwrap_or(0.25)]);
                        }
                        break;
                    }
                }
                if i % 60 == 0 {
                    println!("race {}", rc.status());
                }
                for line in rc.sky_lines() {
                    println!("{line}");
                }
                // --board-at S: stop S seconds into the results board's
                // reveal, for a shot of it; --board-page 1 its second page.
                if args.hooks.board_page > 0 {
                    rc.show_page(args.hooks.board_page);
                }
                // With --race-cup the cup goes on from course to course, so
                // only its last lingers, and only once it is scored.
                let cup_on = args.hooks.race_cup && !rc.cup_last();
                let board_for = if args.hooks.race_cup { rc.scored_for() } else { rc.results_for() };
                if args.hooks.board_at.is_some_and(|at| board_for.is_some_and(|t| t >= at)) && !cup_on {
                    break;
                }
                if let (Some((lap, at)), Some((now, t))) = (args.hooks.sky_at, rc.sky_since()) {
                    if now >= lap && t >= at {
                        break;
                    }
                }
                // Everyone home: each kart's finish, for a lineup of brains
                // (race/brain.rs), and the run is over; with --race-linger
                // set it runs on to --ride-secs, for a shot of the finish.
                if rc.all_home() && (!args.hooks.race_linger || cup_on) {
                    for line in rc.result_lines() {
                        println!("{line}");
                    }
                    println!("{}", rc.lead_line());
                    for line in rc.stats_lines() {
                        println!("{line}");
                    }
                    for line in rc.lap_lines().into_iter().chain(rc.cup_lines()).chain(rc.run_lines()) {
                        println!("{line}");
                    }
                    break;
                }
            }
        }
        game.stream(&mut renderer.terrain, Duration::from_millis(3));
        if realtime {
            let due = ride_t0 + Duration::from_secs_f32((i + 1) as f32 * game::STEP);
            while Instant::now() < due {
                game.stream(&mut renderer.terrain, Duration::from_millis(2));
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        ys.push(game.player.pos.y);
        if ys.len() >= 3 && game.player.body.on_ground && i > 30 {
            let n = ys.len();
            let j = (ys[n - 1] - 2.0 * ys[n - 2] + ys[n - 3]) / game::STEP;
            jolts.push(j);
            // --ride-jolts M: every jolt over M m/s per tick, with where it was,
            // to find the bumps in a road.
            if let Some(m) = args.hooks.ride_jolts {
                if j.abs() > m {
                    let p = game.player.pos;
                    println!("jolt {j:+.3} at {:6.1} {:5.2} {:6.1}", p.x, p.y, p.z);
                }
            }
        }
        if i % 60 == 0 {
            let p = &game.player;
            let r = &game.ride;
            let mode = match r.mode {
                Mode::Bike => "bike",
                Mode::Wing => "wing",
                Mode::Climb => "climb",
                Mode::Swing => "rope",
                Mode::Foot => "foot",
                Mode::Kayak => "kayak",
                Mode::Drive => "drive",
            };
            let soar = &r.soar;
            let score = match soar.hud(r.mode) {
                Some((line, _)) => format!("   {line}  near {:?}", soar.near.map(|d| (d * 10.0).round() / 10.0)),
                None => String::new(),
            };
            println!(
                "t {:4.1}  {mode}  pos {:6.1} {:5.1} {:6.1}  {}{score}",
                i as f32 * game::STEP,
                p.pos.x,
                p.pos.y,
                p.pos.z,
                r.hud(p).unwrap_or_default()
            );
        }
    }
    if !jolts.is_empty() {
        let rms = (jolts.iter().map(|j| j * j).sum::<f32>() / jolts.len() as f32).sqrt();
        let big = jolts.iter().filter(|j| j.abs() > 0.05).count();
        println!("ride jolt: rms {rms:.4} m/s per tick over {} ground ticks, {big} over 0.05", jolts.len());
    }
}

/// What a headless run was asked for, read from the flags before the world
/// loads, so a misspelt weather or map layer stops the run at once rather
/// than after half a minute of streaming.
struct Plan {
    /// `--weather KIND[:PART]`: the kind, and how far through the change
    /// from sun the sky is held.
    weather: Option<(crate::world::weather::Kind, Option<f32>)>,
    /// `--eco-map LAYER`.
    eco_layer: Option<crate::game::eco::Layer>,
    /// `--edit NAME[:PAGE[:world][:drop]]`.
    edit: Option<EditSpec>,
}

/// The EDIT page a shot is of: the group to show, the heading to open on
/// its own (0 for all), the world's own ground in place of the grey grid,
/// and a list dropped open under the entry row.
struct EditSpec {
    name: Option<String>,
    page: u8,
    ground: bool,
    dropped: bool,
}

impl Plan {
    fn new(args: &Args) -> Result<Plan, String> {
        let weather = match args.weather.as_deref() {
            None => None,
            Some(w) => {
                // `rain:0.3` holds the sky that far through the change from sun.
                let (w, part) = match w.split_once(':') {
                    Some((k, t)) => (k, t.parse::<f32>().ok()),
                    None => (w, None),
                };
                Some((crate::world::weather::Kind::parse(w).ok_or_else(|| format!("--weather: no such weather as {w}"))?, part))
            }
        };
        let eco_layer = match args.eco_map.as_deref() {
            None => None,
            Some(l) => Some(crate::game::eco::Layer::parse(l).ok_or_else(|| format!("--eco-map: no such layer as {l} (there are {})", crate::game::eco::Layer::names()))?),
        };
        let edit = args.edit.as_deref().map(|want| {
            let mut parts = want.split(':');
            let name = parts.next().unwrap_or_default();
            let page: u8 = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
            // The rest is "world" for the world's own ground, or "drop" to
            // leave a list dropped open under the entry row.
            let rest: Vec<&str> = parts.collect();
            EditSpec {
                name: (!name.is_empty()).then(|| name.to_string()),
                page,
                ground: rest.contains(&"world"),
                dropped: rest.contains(&"drop"),
            }
        });
        Ok(Plan { weather, eco_layer, edit })
    }
}

/// How long the run took to get going, for the report.
struct Startup {
    began: Instant,
    init_ms: f32,
    load_s: f32,
    first_walkable: Option<f32>,
}

/// What the frames drew and how long they took, summed over the run.
struct FrameLog {
    times: Vec<f32>,
    last: FrameTiming,
    /// Sums over every frame of what was sent to draw (VOXEL_DRAW_KINDS=1).
    kind_sum: [[u64; crate::stream::KINDS]; render::BANDS.len()],
    sprite_sum: [[u64; 5]; render::BANDS.len()],
    quads_sum: u64,
    sprites_sum: u64,
    /// Frames that drew every chunk in view because the occlusion test had
    /// no depth near enough to the camera to read.
    cull_skipped: u32,
    /// Tick, stream, render submit and GPU wait: summed, and the worst.
    parts: [f32; 4],
    parts_max: [f32; 4],
}

/// The EDIT page as a shot shows it: the page, its studio, and the spec.
type EditShot = (crate::editor::Editor, crate::editor::studio::Studio, EditSpec);

pub fn run_headless(args: Args) {
    let began = Instant::now();
    let mut plan = match Plan::new(&args) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };
    let gpu = Gpu::new(Gpu::instance(args.dx12), None);
    let (w, h) = args.size;
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("offscreen"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = target.create_view(&Default::default());
    // "pause" and the LOOK page are drawn over a world, so they fall through.
    if let Some(m) = args.show_menu.as_deref().filter(|m| *m != "pause" && !m.starts_with("look")) {
        menu_shot(&gpu, &target, &view, format, &args, m);
        return;
    }
    let mut game = start_game(&args);
    game.gpu_name = gpu.describe();
    let t_game = Instant::now();
    let mut renderer = Renderer::new(&gpu, format, w, h, args.msaa.unwrap_or(4));
    show_world(&mut renderer, &game);
    let init_ms = t_game.elapsed().as_secs_f32() * 1000.0;
    let mut bench = if args.bench {
        let mut b = Bench::new(game.player.pos + Vec3::Y * 2.0, args.bench_route);
        b.prepare(&game);
        Some(b)
    } else {
        None
    };
    let (load_s, first_walkable) = load_view(&mut game, &mut renderer, bench.as_ref(), &args);
    let startup = Startup { began, init_ms, load_s, first_walkable };
    if let Some(kind) = &args.ride {
        ride_demo(&mut game, &mut renderer, kind, &args);
        // --race-cup: on through the cup's other courses, each loaded in
        // turn as the game loads the next course of a cup.
        while kind == "race" && args.hooks.race_cup {
            let Some(cup) = game.activity.as_mut().and_then(|a| a.race_mut()).and_then(|rc| rc.cup_next()) else { break };
            let chosen = game.launch.clone().at_cup_stop(cup);
            println!("NEXT {}", chosen.world);
            worldload::select(&chosen.world);
            let mut next = args.clone();
            next.launch = Some(chosen);
            game = start_game(&next);
            show_world(&mut renderer, &game);
            load_view(&mut game, &mut renderer, None, &next);
            ride_demo(&mut game, &mut renderer, kind, &next);
        }
    }
    game.freeze_creatures = args.showcase || args.anim_sheet.is_some() || args.gun_sheet;
    let gun_sheet = hang_sheets(&mut game, &args);
    let mut edit = plan.edit.take().map(|spec| open_edit(&mut game, &mut renderer, &args, spec, w as f32 / h.max(1) as f32));
    set_scene(&mut game, &args, &plan);
    let edits_done = scripted_edits(&mut game, &mut renderer, &args);
    let frames = if let Some(b) = &bench {
        (b.duration * 60.0) as u32
    } else if let Some(t) = args.tour {
        (t * 60.0) as u32
    } else {
        args.frames
    };
    set_maps(&mut game, &args, &plan);
    let log = run_frames(&gpu, (&target, &view), &mut game, &mut renderer, &args, frames, bench.as_mut(), edit.as_mut(), gun_sheet.as_ref());
    save_at_end(&mut game, &args);
    if args.screenshot_mode {
        let path = screenshot::next_path(std::path::Path::new("screenshots"), &worldload::selected());
        match screenshot::capture(&gpu, &mut renderer, &game, format, w, h, path).join() {
            Ok(Ok(p)) => println!("screenshot saved to {}", p.display()),
            Ok(Err(e)) => eprintln!("screenshot failed: {e}"),
            Err(_) => eprintln!("screenshot writer panicked"),
        }
    }
    if let Some(path) = &args.shoot {
        shoot(&gpu, &mut renderer, &mut game, format, w, h, path, args.keep);
    }
    if let Some(path) = &args.screenshot {
        let pixels = render::read_texture(&gpu, &target, w, h);
        crate::util::save_png(path, w, h, &pixels).expect("screenshot file");
    }
    let report = report(&gpu, &renderer, &mut game, &args, &startup, &log, bench.as_ref(), edits_done, frames);
    let text = serde_json::to_string_pretty(&report).unwrap();
    match &args.stats {
        Some(path) => std::fs::write(path, &text).expect("stats file"),
        None => println!("{text}"),
    }
}

/// The world, ready to step: a headless run starts fresh and repeats.
/// `--eco-soak` runs its records here and exits.
fn start_game(args: &Args) -> Game {
    let mut game = match new_game(args) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("world {}: {e}", worldload::selected());
            std::process::exit(1);
        }
    };
    game.persist = false;
    // A headless run starts fresh; --load-herds reads the herds a
    // --save-herds run left in the --save folder (creatures/roster.rs).
    if args.hooks.load_herds {
        eprintln!("herds: {}", if game.load_herds() { "read from the save folder" } else { "none read; seeding" });
    }
    // --eco-soak: the records alone, for days of game time (ANIMAL_SIM C5).
    if let Some(hours) = args.eco_soak {
        if let Some(h) = args.hour {
            game.ents.hour = crate::world::clock::wrap(h);
        }
        let t = Instant::now();
        let game = &mut game;
        game.ents.eco_soak(&game.store, &game.models, hours, 6.0, |line| println!("{line}"));
        eprintln!("eco-soak: {hours} game hours in {:.1} s", t.elapsed().as_secs_f32());
        std::process::exit(0);
    }
    // A headless run is a measurement, so it has to repeat.
    game.repeat = true;
    game
}

/// Load until the streamer has nothing left to do for this view. The
/// benchmark loads its starting view the same way, then flies with
/// streaming live. Returns how long that took and when the ground was first
/// walkable.
fn load_view(game: &mut Game, renderer: &mut Renderer, bench: Option<&Bench>, args: &Args) -> (f32, Option<f32>) {
    let input = MoveInput::default();
    let mut actions = Actions::default();
    if let Some(b) = bench {
        let (p, yaw, pitch) = b.camera(game);
        game.set_camera(p, yaw, pitch, true);
    }
    let t_load = Instant::now();
    let mut first_walkable = None;
    {
        loop {
            game.stream(&mut renderer.terrain, Duration::from_millis(50));
            game.tick(0.0, &input, &mut actions);
            if first_walkable.is_none() && game.spawned {
                first_walkable = Some(t_load.elapsed().as_secs_f32());
            }
            if game.streamer.idle() && !game.rings_reading() && t_load.elapsed().as_millis() > 100 {
                break;
            }
            if t_load.elapsed().as_secs_f32() > args.wait {
                // Whatever has not arrived is drawn as sky, which from inside
                // a cave looks like walls the renderer dropped.
                eprintln!("gave up waiting for the view to load after {:.0} s: {} columns are still missing and show as sky (--wait SECONDS waits longer)", args.wait, game.streamer.waiting());
                break;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    (t_load.elapsed().as_secs_f32(), first_walkable)
}

/// The sheets of models hung in front of the camera (`--gun-sheet`,
/// `--bot-sheet`, `--zombie-sheet`, `--anim-sheet`). Returns the gun sheet,
/// which labels its own rows on every frame.
fn hang_sheets(game: &mut Game, args: &Args) -> Option<crate::tools::gun_sheet::Sheet> {
    let mut gun_sheet = None;
    if args.gun_sheet {
        // The camera is moved back against a wall and pinned level and
        // flying before the sheet is hung: the grid is then square to the
        // lens with nothing but wall behind it, and the body under it
        // cannot settle, duck or fall during the frames that follow.
        let yaw = game.player.yaw;
        let rows = crate::tools::gun_sheet::rows(game.library(), args.kit.as_deref(), &args.sheet_guns);
        let eye = crate::tools::gun_sheet::place(&game.store, game.eye(1.0), yaw, &rows);
        game.set_camera(eye, yaw, 0.0, true);
        let eye = game.eye(1.0);
        let base = game.weapon_models;
        let sheet = crate::tools::gun_sheet::spawn(&mut game.ents, &rows, base, eye, yaw);
        sheet.lines().iter().for_each(|l| println!("{l}"));
        gun_sheet = Some(sheet);
    }
    if args.bot_sheet || args.zombie_sheet {
        let eye = game.eye(1.0);
        let yaw = game.player.yaw;
        let mut palette = crate::models::palette();
        let av = crate::brain::avatar::build_drawn(game.library(), &mut palette);
        let guns: Vec<usize> = args
            .sheet_guns
            .iter()
            .filter_map(|n| {
                game.library()
                    .and_then(|l| l.weapons.iter().find(|w| w.name == *n))
                    .and_then(|w| crate::combat::viewmodel::shape_of(&w.view))
            })
            .collect();
        let sheet = if args.zombie_sheet {
            crate::tools::bot_sheet::spawn_zombies(&av, eye, yaw)
        } else {
            // Under the juggernaut, every other figure at its largest.
            let grown = args
                .mutators
                .iter()
                .filter_map(|n| crate::mutators::get(n))
                .find_map(|m| m.hooks.get(crate::shooter::juggernaut::NAME))
                .and_then(|p| serde_json::from_value::<crate::shooter::juggernaut::Params>(p.clone()).ok())
                .map_or(1.0, |p| p.size(p.most_steps()));
            crate::tools::bot_sheet::spawn(&av, eye, yaw, &guns, grown)
        };
        sheet.lines().iter().for_each(|l| println!("{l}"));
        let mut out = Vec::new();
        sheet.instances(&av, game.weapon_models, &game.models, &mut out);
        game.extra_inst = out;
    }
    if let Some(name) = &args.anim_sheet {
        let eye = game.eye(1.0);
        let yaw = game.player.yaw;
        match crate::anim::sheet::spawn(&mut game.ents, &game.models, name, eye, yaw) {
            Ok(lines) => lines.iter().for_each(|l| println!("{l}")),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
    }
    gun_sheet
}

/// `--edit NAME[:page]`: the EDIT page over a studio, for a screenshot of
/// the same page the window draws (src/editor), with the `--edit-*` flags
/// worked through it first.
fn open_edit(game: &mut Game, renderer: &mut Renderer, args: &Args, es: EditSpec, aspect: f32) -> EditShot {
    let input = MoveInput::default();
    let mut actions = Actions::default();
    let hooks = &args.hooks;
    let (mut p, mut st) = match crate::editor::open(game, es.name.as_deref(), aspect) {
        Ok(pair) => pair,
        Err(e) => {
            eprintln!("--edit: {e}");
            std::process::exit(1);
        }
    };
    if es.ground {
        p.grid = false;
        crate::editor::floor(&p, &mut st, game);
    }
    // The platform and the animal both wait on ground that has
    // only just streamed in, and the platform's remesh takes a
    // few frames to come back.
    if es.page > 0 {
        // `--edit NAME:3` opens that heading on its own.
        p.only_section(es.page as usize);
    }
    let mut pair = (p, st);
    // Dev hooks for the studio's camera and the subject's pose,
    // so a screenshot can show the page from another side or the
    // animal doing something: --edit-pose names a pose
    // (editor/pose.rs) and --edit-orbit turns the camera that
    // many degrees, with an optional pitch and distance after it.
    if let Some(want) = hooks.edit_pose.as_deref() {
        if let Some(found) = pair.0.poses().into_iter().find(|p| p.name() == want) {
            pair.0.pose = found;
            crate::editor::apply(&mut pair.0, &mut pair.1, game, aspect);
        } else {
            println!("EDIT: no pose called {want}");
        }
    }
    // --edit-roll N shows the nth roll of the subject instead of
    // the first: another tree of the same plant, as ROLL does.
    if let Some(n) = hooks.edit_roll {
        for _ in 0..n {
            pair.0.regen();
        }
        crate::editor::apply(&mut pair.0, &mut pair.1, game, aspect);
    }
    if let Some(v) = hooks.edit_orbit.as_ref() {
        let d2r = std::f32::consts::PI / 180.0;
        pair.1.cam.turn(v.first().copied().unwrap_or(0.0) * d2r, v.get(1).copied().unwrap_or(0.0) * d2r);
        if let Some(k) = v.get(2) {
            pair.1.cam.dist *= k;
        }
    }
    // Four seconds of game time before the shot, or as long as
    // --edit-secs asks: long enough to see whether a tethered
    // animal is still where the page put it.
    let secs = hooks.edit_secs;
    for _ in 0..(secs.clamp(0.1, 600.0) * 60.0) as u32 {
        crate::editor::tick(&mut pair.0, &mut pair.1, game, aspect, game::STEP);
        crate::upload_models(renderer, game);
        game.tick(game::STEP, &input, &mut actions);
        game.stream(&mut renderer.terrain, Duration::from_millis(4));
    }
    crate::upload_models(renderer, game);
    // The studio's own camera already frames the subject
    // (editor/cam.rs); the page is drawn from wherever it has
    // been turned to.
    for _ in 0..60 {
        crate::editor::tick(&mut pair.0, &mut pair.1, game, aspect, game::STEP);
        crate::upload_models(renderer, game);
        game.tick(game::STEP, &input, &mut actions);
        game.stream(&mut renderer.terrain, Duration::from_millis(4));
    }
    // --edit-step KNOB,DIR,TIMES steps one of the
    // entry's fields before the shot, so a screenshot can show an
    // edit rather than only the entry as it is on disk.
    // --edit-repose switches pose once the subject is
    // standing, which is the path a click on the POSE row takes.
    if let Some(want) = hooks.edit_repose.as_deref() {
        let was = pair.1.subject_entity(game);
        match pair.0.poses().into_iter().find(|p| p.name() == want) {
            Some(found) => {
                pair.0.pose = found;
                pair.0.wants(crate::editor::Impact::Row);
                crate::editor::settle(&mut pair.0, &mut pair.1, game, aspect);
                let now = pair.1.subject_entity(game);
                println!(
                    "EDIT: posing as {want} is Row; the individual {}",
                    match (was, now) {
                        (Some(a), Some(b)) if a == b => "stayed",
                        (_, Some(_)) => "was spawned again",
                        (_, None) => "is not there",
                    }
                );
                for _ in 0..60 {
                    crate::editor::tick(&mut pair.0, &mut pair.1, game, aspect, game::STEP);
                    crate::upload_models(renderer, game);
                    game.tick(game::STEP, &input, &mut actions);
                    game.stream(&mut renderer.terrain, Duration::from_millis(4));
                }
            }
            None => println!("EDIT: no pose called {want}"),
        }
    }
    // --edit-paint SECTION,INDEX,R,G,B paints one of
    // the entry's colours (0..255), which is what the picker does
    // as it is dragged, and says what it cost.
    if let Some(v) = hooks.edit_paint.as_ref() {
        if v.len() >= 5 {
            let was = pair.1.subject_entity(game);
            pair.0.set_colour(v[0] as u8, v[1] as usize, [v[2] / 255.0, v[3] / 255.0, v[4] / 255.0]);
            let how = pair.0.pending;
            crate::editor::settle(&mut pair.0, &mut pair.1, game, aspect);
            let now = pair.1.subject_entity(game);
            println!(
                "EDIT: painting is {how:?}; the individual {}",
                match (was, now) {
                    (Some(a), Some(b)) if a == b => "stayed",
                    (_, Some(_)) => "was spawned again",
                    (_, None) => "is not there",
                }
            );
            for _ in 0..30 {
                crate::editor::tick(&mut pair.0, &mut pair.1, game, aspect, game::STEP);
                crate::upload_models(renderer, game);
                game.tick(game::STEP, &input, &mut actions);
                game.stream(&mut renderer.terrain, Duration::from_millis(4));
            }
        }
    }
    if let Some(v) = hooks.edit_step.as_ref() {
        if let (Some(&k), Some(&dir)) = (v.first(), v.get(1)) {
            let lib = game.materials_only();
            let was = pair.1.subject_entity(game);
            for _ in 0..v.get(2).copied().unwrap_or(1) {
                pair.0.step(k as usize, dir, &lib);
            }
            let how = pair.0.pending;
            // Through the same door the window uses, so what is
            // measured here is what a keypress really costs.
            crate::editor::settle(&mut pair.0, &mut pair.1, game, aspect);
            let now = pair.1.subject_entity(game);
            println!(
                "EDIT: knob {k} is {how:?}; the individual {}",
                match (was, now) {
                    (Some(a), Some(b)) if a == b => "stayed",
                    (_, Some(_)) => "was spawned again",
                    (_, None) => "is not there",
                }
            );
            for _ in 0..90 {
                crate::editor::tick(&mut pair.0, &mut pair.1, game, aspect, game::STEP);
                crate::upload_models(renderer, game);
                game.tick(game::STEP, &input, &mut actions);
                game.stream(&mut renderer.terrain, Duration::from_millis(4));
            }
            println!("EDIT: stepped knob {k} by {dir}: {}", pair.0.shown(k as usize));
        }
    }
    println!(
        "EDIT: {} ({}) {}",
        pair.0.name(),
        pair.0.kind.label(),
        match (pair.0.kind, pair.1.species.is_some()) {
            (crate::editor::Kind::Material, _) => "as a block on the platform",
            (crate::editor::Kind::Plant, _) => "grown on the platform",
            (_, true) => "in the studio",
            (_, false) if pair.1.prop.is_some() => "standing on the platform",
            (_, false) => "nothing standing",
        }
    );
    if let Some(m) = &pair.0.msg {
        println!("EDIT: {m}");
    }
    (pair.0, pair.1, es)
}

/// The time, the weather, the camera and the gun, as the flags ask.
fn set_scene(game: &mut Game, args: &Args, plan: &Plan) {
    let input = MoveInput::default();
    if let Some(h) = args.hour {
        game.hour = crate::world::clock::wrap(h);
        // --clock-run starts the clock at that hour and lets it run, for
        // watching dusk or dawn go by.
        game.clock_running = args.hooks.clock_run;
    }
    // A headless shot has no time to crossfade, so the kind is arrived at
    // rather than set and drifted into.
    if let Some((k, part)) = plan.weather {
        game.weather = match part {
            Some(t) => crate::world::weather::Weather::partway(crate::world::weather::Kind::Sun, k, t),
            None => crate::world::weather::Weather::new(k, Default::default(), 0, false),
        };
    }
    if args.screenshot_mode {
        // Into screenshot mode, so --screenshot shows its overlay and the saved image doesn't.
        let mut a = Actions {
            screenshot_toggle: true,
            ..Default::default()
        };
        game.tick(0.0, &input, &mut a);
    }
    // Runs that mustn't write keep no scrapbook, unless --save names a test folder.
    if args.save_dir == std::path::Path::new("saves") {
        game.camera.scrapbook.dir = None;
    }
    if args.camera || args.camera_out || args.shoot.is_some() {
        let mut a = Actions {
            photography: true,
            ..Default::default()
        };
        game.tick(0.0, &input, &mut a);
        let mut a = Actions {
            dig: !args.camera_out || args.shoot.is_some(),
            ..Default::default()
        };
        game.tick(0.0, &input, &mut a);
        if let Some(l) = &args.lens {
            set_lens(&mut game.camera, l);
        }
    }
    if let Some(page) = args.book {
        game.camera.book = Some(page.min(game.camera.scrapbook.pages()));
        game.camera.page_dirty = true;
    }
    if args.showcase {
        let eye = game.eye(1.0);
        let yaw = game.player.yaw;
        game.ents.showcase(&game.store, eye, yaw);
    }
    // Out of the match: without this, a headless run measures two bots
    // against the body standing at the spawn rather than against each other,
    // and the statue is both a free kill and a reason to stop walking the
    // map (`Shooter::bench_player`).
    if args.no_player {
        match game.activity.as_mut().and_then(|a| a.shooter_mut()) {
            Some(sh) => sh.bench_player(),
            None => eprintln!("--no-player: this world is not running a match"),
        }
    }
    if let Some(n) = args.hooks.watch {
        match game.activity.as_mut().and_then(|a| a.shooter_mut()) {
            Some(sh) => sh.watch = Some(n as usize),
            None => eprintln!("--watch: this world is not running a match"),
        }
    }
    // A match's record against the bots is kept only where --save names a
    // test folder, so a headless run never writes the player's own.
    if args.save_dir == std::path::Path::new("saves") {
        if let Some(sh) = game.activity.as_mut().and_then(|a| a.shooter_mut()) {
            sh.keep_records = false;
        }
    }
    // The gun in hand, for --fire and --alt.
    if let Some(n) = args.weapon {
        let mut a = Actions {
            select: Some(n.saturating_sub(1)),
            ..Default::default()
        };
        game.tick(game::STEP, &input, &mut a);
    }
}

/// `--dig` and `--place`: edits at the crosshair, each followed by a few
/// frames so remeshes land. Returns how many were made.
fn scripted_edits(game: &mut Game, renderer: &mut Renderer, args: &Args) -> u32 {
    let input = MoveInput::default();
    let mut edits_done = 0;
    for k in 0..(args.dig + args.place) {
        let mut a = Actions {
            dig: k < args.dig,
            place: k >= args.dig,
            ..Default::default()
        };
        game.tick(0.3, &input, &mut a);
        for _ in 0..20 {
            game.stream(&mut renderer.terrain, Duration::from_millis(5));
            std::thread::sleep(Duration::from_millis(2));
        }
        edits_done += 1;
    }
    edits_done
}

/// The overhead map and the animal debug view, when the shot has them.
fn set_maps(game: &mut Game, args: &Args, plan: &Plan) {
    if args.tour.is_some() {
        game.ents.met = Some(Default::default());
    }
    // The overhead map (game/map.rs) in the shot; --map-view x,z,zoom puts
    // its view's middle at atlas metres x, z, that far in.
    if args.world_map {
        game.map_toggle();
        if let Some(v) = args.hooks.map_view {
            game.world_map.centre = Some(glam::Vec2::new(v[0], v[1]));
            game.world_map.zoom = v[2];
        }
    }
    // The animal debug view (game/eco.rs): the map in the shot, a pinned
    // animal, and a JSON line of every animal now and then.
    if let Some(layer) = plan.eco_layer {
        game.eco.layer = layer;
        game.eco.on = true;
        game.eco.map = true;
        // --eco-view x,z,zoom: the map's view; --eco-cursor sx,sy: a mouse
        // over the map, for the hover box.
        if let Some(v) = args.hooks.eco_view {
            game.eco.centre = Some((v[0], v[1]));
            game.eco.zoom = v[2];
        }
        if let Some(v) = args.hooks.eco_cursor {
            game.eco.cursor = Some((v[0], v[1]));
        }
    }
    game.eco.pin_wanted = args.eco_pin.clone();
    game.eco.on |= args.eco_pin.is_some() || args.hooks.eco_freeze.is_some();
}

/// Step and draw the frames, steering the camera and the player as the
/// flags ask, and time each one.
#[allow(clippy::too_many_arguments)]
fn run_frames(
    gpu: &Gpu,
    (target, view): (&wgpu::Texture, &wgpu::TextureView),
    game: &mut Game,
    renderer: &mut Renderer,
    args: &Args,
    frames: u32,
    mut bench: Option<&mut Bench>,
    mut edit: Option<&mut EditShot>,
    gun_sheet: Option<&crate::tools::gun_sheet::Sheet>,
) -> FrameLog {
    let (w, h) = args.size;
    let hooks = &args.hooks;
    let mut hud = Hud::default();
    let mut input = MoveInput::default();
    let mut actions = Actions::default();
    let mut tour_t = 0.0f32;
    let eco_walk = hooks.eco_walk;
    let eco_run = hooks.eco_run;
    // --eco-freeze S: freeze the animals (O) S seconds in.
    let eco_freeze: Option<u32> = hooks.eco_freeze.map(|s| (s / game::STEP) as u32);
    let mut eco_dump = args.eco_dump.as_ref().map(|p| {
        let f = std::fs::File::create(p).unwrap_or_else(|e| {
            eprintln!("--eco-dump {}: {e}", p.display());
            std::process::exit(1);
        });
        (std::io::BufWriter::new(f), 0.0f32)
    });
    let away: Option<(f32, f32, f32, f32)> = hooks.away.map(|n| (n[0], n[1], n[2], n[3]));
    let mut home: Option<(Vec3, f32, f32)> = None;
    let mut frame_times = Vec::new();
    let mut last = FrameTiming::default();
    // Sums over every frame of what was sent to draw (VOXEL_DRAW_KINDS=1).
    let mut kind_sum = [[0u64; crate::stream::KINDS]; render::BANDS.len()];
    let mut sprite_sum = [[0u64; 5]; render::BANDS.len()];
    let (mut quads_sum, mut sprites_sum) = (0u64, 0u64);
    // Frames that drew every chunk in view because the occlusion test had
    // no depth near enough to the camera to read.
    let mut cull_skipped = 0u32;
    let mut parts = [0.0f32; 4];
    let mut parts_max = [0.0f32; 4];
    for frame in 0..frames {
        let ft = Instant::now();
        // The trigger goes down for the last `--fire` steps, so the shot
        // catches tracers in the air rather than an empty room.
        actions.dig = args.fire > 0 && frame + args.fire >= frames;
        actions.place = args.alt > 0 && frame + args.alt >= frames;
        // --kill-me, --end-match and --tab: a match's kill camera, final
        // board and stats sheet, on cue.
        let at = |s: Option<f32>| s.is_some_and(|s| frame == (s / game::STEP).round() as u32);
        actions.frame = at(hooks.tab);
        if at(hooks.kill_me) || at(hooks.end_match) {
            let (activity, player) = (&mut game.activity, &game.player);
            match activity.as_mut().and_then(|a| a.shooter_mut()) {
                Some(sh) if at(hooks.kill_me) => sh.kill_me(player),
                Some(sh) => sh.end_match(),
                None => eprintln!("--kill-me, --end-match: this world is not running a match"),
            }
        }
        if let Some(b) = bench.as_deref_mut() {
            let (p, yaw, pitch) = b.camera(game);
            game.set_camera(p, yaw, pitch, true);
            b.t += game::STEP;
        }
        // --away x,z,from,to puts the camera at (x, z), facing
        // away from where it was, between `from` and `to` seconds into the
        // run and back where it was after,
        // to check that a large animal's herd is still there on the return
        // (creatures/tracked.rs).
        if let Some(&(x, z, from, to)) = away.as_ref() {
            let t = frame as f32 * game::STEP;
            if frame == 0 {
                home = Some((game.player.pos, game.player.yaw, game.player.pitch));
            }
            if (t - from).abs() < game::STEP * 0.5 {
                let y = game.generator().height(x, z).max(game.generator().spec.sea_level_m) + 30.0;
                // Facing away from where it was, as someone walking off would.
                let back = home.map_or(Vec3::ZERO, |h| h.0) - Vec3::new(x, 0.0, z);
                game.set_camera(Vec3::new(x, y, z), back.x.atan2(back.z), game.player.pitch, true);
            } else if (t - to).abs() < game::STEP * 0.5 {
                if let Some((p, yaw, pitch)) = home {
                    game.set_camera(p, yaw, pitch, true);
                }
            }
        }
        if args.tour.is_some() {
            // A circle 30% of the world's width out from its middle, at 5 m/s.
            let w = game.generator().spec.size_m;
            let r = w * 0.3;
            let a = tour_t * 5.0 / r;
            let (x, z) = (w * 0.5 + a.cos() * r, w * 0.5 + a.sin() * r);
            let y = game.generator().height(x, z).max(game.generator().spec.sea_level_m) + 2.0;
            game.set_camera(Vec3::new(x, y, z), (-(-a.sin())).atan2(-a.cos()), -0.1, true);
            tour_t += game::STEP;
        }
        if let Some((name, at)) = &args.juice_demo {
            // Early enough to be that far in by the last frame, or on the
            // first if there are too few.
            if frame == frames.saturating_sub((at / game::STEP).round() as u32 + 1) && !game.juice_demo(name) {
                eprintln!("--juice-demo: no recipe called {name} in library/juice");
                std::process::exit(1);
            }
        }
        if eco_freeze == Some(frame) {
            game.eco_freeze();
        }
        // --eco-walk S: from S seconds in, walk at the pinned animal.
        if let (Some(from), Some(at)) = (eco_walk, game.eco_pinned_pos()) {
            let go = frame as f32 * game::STEP >= from;
            let d = at - game.player.pos;
            if go && Vec3::new(d.x, 0.0, d.z).length() > 1.5 {
                game.player.yaw = (-d.x).atan2(-d.z);
                input.forward = true;
                input.sprint = eco_run;
            } else {
                input.forward = false;
                input.sprint = false;
            }
        }
        game.tick(game::STEP, &input, &mut actions);
        // --spawn-shot: the camera on a spawn ring, and this frame the last.
        let mut last_frame = false;
        if let Some((after, s)) = hooks.spawn_shot {
            if let Some(at) = game.activity.as_ref().and_then(|a| a.shooter()).and_then(|sh| sh.ring_at(after, s)) {
                let eye = at + Vec3::new(3.2, 2.6, 3.2);
                let d = at - eye;
                game.set_camera(eye, (-d.x).atan2(-d.z), (d.y / d.length()).asin(), true);
                last_frame = true;
            }
        }
        if let Some((out, next)) = eco_dump.as_mut() {
            let t = frame as f32 * game::STEP;
            if t >= *next {
                use std::io::Write;
                let _ = writeln!(out, "{}", game.eco_snapshot());
                *next += args.eco_every;
            }
        }
        let t1 = ft.elapsed().as_secs_f32();
        game.stream(&mut renderer.terrain, Duration::from_millis(4));
        let t2 = ft.elapsed().as_secs_f32();
        if args.hud {
            draw_hud(game, renderer, &mut hud, args, edit.as_deref_mut());
        } else {
            hud.clear();
        }
        // The sheet names its own rows whether or not the game's HUD is on.
        if let Some(sheet) = gun_sheet {
            sheet.label(&mut hud, w as f32, h as f32, game.fov());
        }
        if let Some(img) = game.take_map_image() {
            renderer.upload_map(&img);
        }
        let stats = if game.seats() > 1 {
            // --seats: each seat's view in its part of the frame, with its
            // own HUD when there is one.
            let mut first = None;
            for (i, r) in game.seat_views(w, h).into_iter().enumerate() {
                game.swap_seat(i);
                let mut seat_hud = lur_ui::hud::Hud::default();
                if args.hud {
                    game.build_hud(&mut seat_hud, r[2] as f32, r[3] as f32);
                }
                let aspect = r[2] as f32 / r[3].max(1) as f32;
                game.prepare_frame(aspect);
                let params = game.frame_params(aspect);
                first.get_or_insert(renderer.render_view(i, r, &game.streamer, &params, &seat_hud, view));
                game.swap_seat(i);
            }
            first.unwrap_or_default()
        } else {
            let aspect = w as f32 / h as f32;
            game.prepare_frame(aspect);
            let params = game.frame_params(aspect);
            renderer.render(&game.streamer, &params, &hud, view)
        };
        game.last_render = stats.clone();
        let t3 = ft.elapsed().as_secs_f32();
        gpu.device.poll(wgpu::PollType::Wait).expect("poll");
        let ms = ft.elapsed().as_secs_f32() * 1000.0;
        let split = [t1 * 1000.0, (t2 - t1) * 1000.0, (t3 - t2) * 1000.0, ms - t3 * 1000.0];
        // The tick's own parts (`trace`), drained every frame.
        let tick_parts = crate::trace::take();
        if ms > 16.0 && lur_base::knob::VOXEL_TRACE.is_set() {
            let st = &game.streamer.stats;
            eprintln!(
                "slow frame {:.1} ms: tick {:.1} [{}] stream {:.1} (accept {:.1} x{} plan {:.1} vis {:.1} unload {:.1} x{}) submit {:.1} gpu {:.1} | shadow quads {} main quads {} | queued {} busy {}",
                ms,
                split[0],
                crate::trace::line(&tick_parts),
                split[1],
                st.accept_ms,
                st.accepted,
                st.plan_ms,
                st.vis_ms,
                st.unload_ms,
                st.unloaded,
                split[2],
                split[3],
                game.last_render.shadow_quads,
                game.last_render.quads,
                st.queued,
                st.busy
            );
        }
        for k in 0..4 {
            parts[k] += split[k];
            parts_max[k] = parts_max[k].max(split[k]);
        }
        frame_times.push(ms);
        if let Some(path) = &args.screenshot {
            let film = lur_base::knob::LUR_FILM.or(0u32);
            if frame + film >= frames {
                let name = format!("{}_{:02}.png", path.file_stem().unwrap_or_default().to_string_lossy(), frame + film - frames);
                let pixels = render::read_texture(gpu, target, w, h);
                if let Err(e) = crate::util::save_png(&path.with_file_name(&name), w, h, &pixels) {
                    eprintln!("{name}: {e}");
                }
            }
        }
        // --frame-trace: each frame's time with the sky as it stands, and
        // a race's sky switches as they come, for a trace through one.
        if args.hooks.frame_trace {
            let w = &game.weather;
            println!("FRAME {frame} {ms:.2} ms  hour {:.2}  sky {}", game.hour, w.name());
            if let Some(rc) = game.activity.as_mut().and_then(|a| a.race_mut()) {
                for line in rc.sky_lines() {
                    println!("{line}");
                }
            }
            // In a match, where every bot is and how big: what to point a
            // --watch at for a shot of one moment.
            if let Some(sh) = game.activity.as_ref().and_then(|a| a.shooter()) {
                for line in sh.trace_lines() {
                    println!("{line}");
                }
            }
        }
        if let Some(b) = bench.as_deref_mut() {
            b.times.push(ms);
            let st = &game.streamer.stats;
            if st.queued + st.busy > 0 {
                b.loading_frames += 1;
            }
            b.max_queue = b.max_queue.max(st.queued + st.busy);
        }
        for b in 0..render::BANDS.len() {
            for k in 0..crate::stream::KINDS {
                kind_sum[b][k] += stats.kind_quads[b][k];
            }
            for k in 0..5 {
                sprite_sum[b][k] += stats.band_sprites[b][k];
            }
        }
        quads_sum += stats.quads;
        cull_skipped += stats.cull_skipped as u32;
        sprites_sum += stats.sprites;
        last = FrameTiming { stats };
        if last_frame {
            println!("spawn-shot at frame {frame}");
            break;
        }
    }
    FrameLog {
        times: frame_times,
        last,
        kind_sum,
        sprite_sum,
        quads_sum,
        sprites_sum,
        cull_skipped,
        parts,
        parts_max,
    }
}

/// Draw the HUD and whatever page is over the world for this frame.
fn draw_hud(game: &mut Game, renderer: &Renderer, hud: &mut Hud, args: &Args, edit: Option<&mut EditShot>) {
    let (w, h) = args.size;
        game.show_help = args.show_help;
        // A --hud shot is a debug shot, so the minimap comes with it.
        game.settings.minimap = true;
        game.build_hud(hud, w as f32, h as f32);
        if args.show_worlds {
            let here = worldload::selected();
            let mut l = crate::launch::Launch::default();
            l.world = here.clone();
            l.game = crate::launch::default_game(&here).name.clone();
            let items = menu::launch_items(&l, Some(&here));
            menu::draw_menu(
                hud,
                &mut Menu::default(),
                "PLAY",
                &items,
                "LEFT AND RIGHT TO CHANGE, ENTER TO GO",
                Place::Centre,
                w as f32,
                h as f32,
            );
        }
        if let Some((page, _, es)) = edit {
            hud.clear();
            let rows = page.rows();
            let title = page.title();
            let foot = page.foot();
            let mut m = Menu::default();
            crate::editor::panel::draw(hud, &mut m, page, &rows, &title, &foot, w as f32, h as f32);
            // The entry list dropped open under its row, as a click on it
            // leaves the page in the window.
            if es.dropped {
                if let Some(lib) = game.library() {
                    let which = crate::editor::DROP_ENTRY;
                    let list = page.drop_items(which, lib);
                    let in_force = page.drop_at(which, lib);
                    let anchor = m.drops.get(1).copied().unwrap_or([0.0; 4]);
                    let mut open = Menu {
                        at: in_force,
                        top: in_force.saturating_sub(2),
                        ..Menu::default()
                    };
                    menu::draw_dropdown(hud, &mut open, &list, anchor, in_force, w as f32, h as f32);
                }
            }
        }
        if args.show_menu.as_deref() == Some("pause") {
            hud.clear();
            menu::draw_menu(hud, &mut Menu::default(), "PAUSED", &menu::pause_items(menu::Paused::Other), "ESC TO RESUME", Place::Centre, w as f32, h as f32);
        }
        // The LOOK page over the world: "look", or a group by name, or
        // "look-pick" with the picker open on the first ramp stop.
        if let Some(rest) = args.show_menu.as_deref().and_then(|m| m.strip_prefix("look")) {
            hud.clear();
            let style = game.settings.style;
            let look = renderer.look_of(style);
            let page = match rest {
                "-light" => 1,
                "-tint" => 3,
                "-map" => 4,
                "-grade" => 5,
                "" => 0,
                _ => 2,
            };
            let items = if rest == "-pick" {
                crate::lookpage::pick_items([38.0, 0.43, 0.99], crate::lookpage::stop_distance(renderer.grade_of(style), crate::lookpage::SW_RAMP))
            } else {
                crate::lookpage::items(page, &look, renderer.grade_of(style))
            };
            let title = if rest == "-pick" {
                "RAMP STOP 1".to_string()
            } else {
                crate::lookpage::page_title(page).to_string()
            };
            let foot = if rest == "-pick" {
                "Drag in the square, the hue bar or the distance bar; Esc when it is right"
            } else {
                crate::lookpage::page_foot(page)
            };
            crate::lookpage::draw(hud, &mut Menu::default(), &title, &items, foot, w as f32, h as f32);
            if rest == "-pick" {
                let g = renderer.grade_of(style);
                let cursor = (w as f32 * 0.66, h as f32 * 0.52);
                let probe = crate::lookpage::probe(game, cursor, w as f32, h as f32);
                let bar = crate::lookpage::stop_distance(g, crate::lookpage::SW_RAMP).map(|at| crate::lookpage::DistBar::new(g, at, probe));
                crate::lookpage::draw_picker(hud, [38.0, 0.43, 0.99], &title, bar, w as f32, h as f32);
            }
            // The cursor's range, as the page shows it; headless has no
            // mouse, so put it two thirds across the frame.
            let cursor = (w as f32 * 0.66, h as f32 * 0.52);
            if let Some(d) = crate::lookpage::probe(game, cursor, w as f32, h as f32) {
                crate::lookpage::draw_probe(hud, renderer.grade_of(style), d, cursor, w as f32, h as f32);
            }
        }
}

/// `--save-herds` and `--save-game`: write to the save folder at the end,
/// as a save would. Use them with --save naming a test folder.
fn save_at_end(game: &mut Game, args: &Args) {
    // --save-herds: write the world's herds (creatures/roster.rs) to the
    // save folder at the end, as a save would, so a second run can read
    // them back. Use it with --save naming a test folder.
    if args.hooks.save_herds {
        match game.save_herds() {
            Ok(n) => eprintln!("herds: {n} written"),
            Err(e) => eprintln!("herds: could not write: {e}"),
        }
    }
    // --save-game: save the whole game (edits, progress, herds) to the save
    // folder at the end, as quitting would, to test saves. Use it with
    // --save naming a test folder, never the player's own.
    if args.hooks.save_game {
        game.persist = true;
        game.save();
        eprintln!("saved to the save folder");
    }
}

/// The stats report: what was loaded, drawn and simulated, and how long it
/// all took.
#[allow(clippy::too_many_arguments)]
fn report(gpu: &Gpu, renderer: &Renderer, game: &mut Game, args: &Args, startup: &Startup, log: &FrameLog, bench: Option<&Bench>, edits_done: u32, frames: u32) -> serde_json::Value {
    let (w, h) = args.size;
    let mut sorted = log.times.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    game.streamer.count_drawn();
    let st = &game.streamer.stats;
    let p = game.player.pos;
    let memory = {
        let (data, uniform) = game.store.census();
        let worlds = game.generator().worlds();
        let fields: usize = worlds.iter().map(|(w, _)| w.f.bytes()).sum();
        let trees: usize = worlds.iter().map(|(w, _)| w.tree_bytes()).sum();
        serde_json::json!({ "voxel_chunks_full": data, "voxel_chunks_uniform": uniform, "voxel_mb": (data * 32768 * std::mem::size_of::<crate::world::material::Mat>()) as f64 / 1048576.0, "fields_mb": fields as f64 / 1048576.0, "trees_mb": trees as f64 / 1048576.0 })
    };
    let mut report = serde_json::json!({
        "gpu": gpu.describe(),
        "msaa": renderer.msaa(),
        "size": [w, h],
        "camera": [p.x, p.y, p.z, game.player.yaw.to_degrees(), game.player.pitch.to_degrees()],
        "startup_ms": startup.init_ms,
        "load_s": startup.load_s,
        "walkable_after_s": startup.first_walkable,
        "total_s": startup.began.elapsed().as_secs_f32(),
        "frames": log.times.len(),
        "frame_ms_avg": log.times.iter().sum::<f32>() / log.times.len().max(1) as f32,
        "frame_ms_p50": sorted.get(sorted.len() / 2).copied().unwrap_or(0.0),
        "frame_ms_max": sorted.last().copied().unwrap_or(0.0),
        "render_cpu_ms": log.last.stats.cpu_ms,
        "draws": log.last.stats.draws,
        "shadow_draws": log.last.stats.shadow_draws,
        "quads_drawn": log.last.stats.quads,
        "shadow_quads": log.last.stats.shadow_quads,
        "chunks_visible": log.last.stats.chunks_visible,
        "columns": st.columns,
        "chunks": st.chunks,
        "quads_resident": st.quads,
        "per_lod": st.per_lod,
        "gen_jobs": st.gen_jobs,
        "gen_ms_per_column": if st.gen_jobs > 0 { st.gen_micros as f64 / st.gen_jobs as f64 / 1000.0 } else { 0.0 },
        "chunks_generated": st.chunks_generated,
        "gpu_quads_used": renderer.terrain.used_quads(),
        "gpu_chunk_slots": renderer.terrain.slots_used(),
        "gpu_free_ranges": renderer.terrain.free_ranges(),
        "creatures": game.ents.critter_count(),
        "creature_activities": game.ents.activities(),
        "creature_pathing": game.ents.pathing,
        "swimmers": game.ents.swim,
        "creature_census": game.ents.census(),
        "scripted_edits": edits_done,
        "bench": bench.map(|b| b.report()),
        "split_avg_ms": { "tick": log.parts[0] / frames.max(1) as f32, "stream": log.parts[1] / frames.max(1) as f32, "render_submit": log.parts[2] / frames.max(1) as f32, "gpu_wait": log.parts[3] / frames.max(1) as f32 },
        "split_max_ms": { "tick": log.parts_max[0], "stream": log.parts_max[1], "render_submit": log.parts_max[2], "gpu_wait": log.parts_max[3] },
    });
    // How often the streamer planned its queue again and what that took,
    // and the most quads one frame's accepts uploaded.
    report["stream_plan"] = serde_json::json!({ "count": st.plans, "avg_ms": st.plan_sum_ms / st.plans.max(1) as f32, "max_ms": st.plan_max_ms });
    report["accept_quads_max"] = serde_json::json!(st.accepted_quads_max);
    // What finding room in the quad buffer cost each upload, on average.
    report["gpu_alloc"] = serde_json::json!({ "count": renderer.terrain.allocs, "avg_us": renderer.terrain.alloc_ns as f64 / 1000.0 / renderer.terrain.allocs.max(1) as f64, "total_ms": renderer.terrain.alloc_ns as f64 / 1e6 });
    report["quads_per_lod"] = serde_json::json!(st.quads_lod);
    report["memory"] = memory;
    {
        use std::sync::atomic::Ordering::Relaxed;
        let per = |n: &std::sync::atomic::AtomicU64| if st.gen_jobs > 0 { n.load(Relaxed) as f64 / 1e6 / st.gen_jobs as f64 } else { 0.0 };
        let (g, w, m) = (&crate::world::gen::GEN_NANOS, &crate::stream::WORK_NANOS, &crate::mesh::MESH_NANOS);
        report["gen_stage_ms"] = serde_json::json!({
            "samples": per(&g[0]), "tree_lookup": per(&g[1]), "fill": per(&g[2]), "fill_towers": per(&g[4]), "tree_drawing": per(&g[3]),
            "tubes": per(&w[0]), "mesh": per(&w[1]), "scatter": per(&w[2]), "copy": per(&w[3]), "threads": per(&w[4]),
            "mesh_parts": {
                "lean": per(&m[0]), "corners": per(&m[1]), "faces": per(&m[2]), "leaf_blocks": per(&m[3]), "regroup": per(&m[4]), "prep": per(&m[5]),
            },
        });
    }
    // Outside json!: one more key there passes its recursion limit.
    report["drawlist_ms"] = serde_json::json!(log.last.stats.drawlist_ms);
    report["sprites_drawn"] = log.last.stats.sprites.into();
    {
        // Averages a frame over the run, which on a bench route moves.
        let f = log.times.len().max(1) as f64;
        report["quads_drawn_avg"] = (log.quads_sum as f64 / f).round().into();
        report["cull_skipped_frames"] = log.cull_skipped.into();
        report["sprites_drawn_avg"] = (log.sprites_sum as f64 / f).round().into();
        if render::draw_kinds() {
            let mut bands = serde_json::Map::new();
            for (b, &end) in render::BANDS.iter().enumerate() {
                let name = if end.is_finite() { format!("to_{end:.0}m") } else { "beyond".to_string() };
                let q = log.kind_sum[b].map(|n| (n as f64 / f).round());
                let s = log.sprite_sum[b].map(|n| (n as f64 / f).round());
                bands.insert(
                    name,
                    serde_json::json!({
                        "quads": { "crown": q[crate::stream::KIND_CROWN], "stem": q[crate::stream::KIND_STEM], "ground": q[crate::stream::KIND_GROUND] },
                        "sprites": { "fill": s[0], "grass": s[1], "leaves_and_rest": s[2], "stalks": s[3], "far_cover": s[4] },
                    }),
                );
            }
            report["drawn_by_band"] = bands.into();
            report["stem_materials_uploaded"] = serde_json::json!(render::kind_materials(crate::stream::KIND_STEM, 12));
            report["ground_materials_uploaded"] = serde_json::json!(render::kind_materials(crate::stream::KIND_GROUND, 12));
        }
        report["exp"] = crate::render::exp::summary().into();
        let times = renderer.gpu_run_times();
        if !times.is_empty() {
            let mut m = serde_json::Map::new();
            for (n, ms) in &times {
                m.insert(n.to_string(), ((ms * 1000.0).round() / 1000.0).into());
            }
            m.insert("total".into(), ((times.iter().map(|t| t.1).sum::<f64>() * 1000.0).round() / 1000.0).into());
            report["gpu_ms_avg"] = m.into();
        }
        let px = (w as f64) * (h as f64);
        let mut c = serde_json::Map::new();
        for (n, v) in renderer.gpu_run_counts() {
            c.insert(
                n.to_string(),
                serde_json::json!({ "vertex_runs": v[0].round(), "triangles_in": v[1].round(), "triangles_drawn": v[2].round(), "pixel_runs": v[3].round(), "pixel_runs_per_screen_pixel": (v[3] / px * 100.0).round() / 100.0 }),
            );
        }
        if !c.is_empty() {
            report["gpu_counts_avg"] = c.into();
        }
    }
    report["entities_drawn"] = log.last.stats.entities.into();
    report["entity_quads"] = log.last.stats.entity_quads.into();
    // How the match went, when one was being played: the one way to see
    // from outside whether the bots actually fought (shooter/).
    if let Some(sh) = game.activity.as_ref().and_then(|a| a.shooter()) {
        report["shooter"] = serde_json::json!({
            "nav_nodes": sh.nav().len(),
            "match_s": sh.elapsed(),
            "pads_standing": sh.pads_standing(),
            "scores": sh.scores().iter().map(|(n, c)| serde_json::json!({ "who": n, "kills": c.kills, "deaths": c.deaths, "shots": c.shots, "hits": c.hits, "dealt": c.dealt, "scalded": c.scalded, "scald_deaths": c.scald_deaths, "relic": c.relic })).collect::<Vec<_>>(),
            "winner": sh.winner(),
            "relic": sh.relic_report(),
            "ladder": sh.ladder_report(),
            "bots": sh.bot_report(),
            "nav_audit": sh.nav_audit(),
            "zombies": sh.zombie_report(),
        });
    }
    // Where every platform ended up, how far it travelled and how often it
    // was called: whether a lift worked (platforms.rs).
    if !game.parts.platforms.is_empty() {
        report["platforms"] = game.parts.platforms.report();
    }
    // And every teleporter and jump pad, with how often it was used: one
    // nobody can reach looks exactly like one that works (portals.rs).
    if !game.parts.portals.is_empty() {
        report["portals"] = game.parts.portals.report();
    }
    let cr = renderer.cascade_redraws();
    report["cascade_redraws"] = serde_json::json!([cr[0], cr[1]]);
    let (level, current) = game.water_at(p);
    if let (Some(t), Some(met)) = (args.tour, game.ents.met.as_ref()) {
        let counts: std::collections::BTreeMap<&String, usize> = met.iter().map(|(k, v)| (k, v.len())).collect();
        report["tour"] = serde_json::json!({ "seconds": t, "met": counts });
    }
    report["player"] = serde_json::json!({ "pos": [p.x, p.y, p.z], "swimming": game.player.swimming, "water_level": level, "current": [current.x, current.y] });
    report["camera_tasks"] = game
        .camera
        .board
        .offered
        .iter()
        .map(|t| serde_json::json!({ "title": t.title, "needs": t.needs.iter().map(|n| n.line()).collect::<Vec<_>>(), "reward": t.reward, "pinned": game.camera.board.pinned.contains(&t.id) }))
        .collect::<Vec<_>>()
        .into();
    report
}

#[derive(Default)]
pub struct FrameTiming {
    stats: render::FrameStats,
}

/// "portrait,12,2.8,85": frame, focus (m), f-number, focal length (mm); any
/// part may be left out.
fn set_lens(cam: &mut crate::camera::Camera, spec: &str) {
    use crate::camera::lens::{Orient, APERTURES};
    let parts: Vec<&str> = spec.split(',').map(str::trim).collect();
    if let Some(o) = parts.first() {
        cam.orient = match *o {
            "portrait" => Orient::Portrait,
            "square" => Orient::Square,
            _ => Orient::Landscape,
        };
    }
    if let Some(f) = parts.get(1).and_then(|x| x.parse::<f32>().ok()) {
        cam.lens.focus_m = f;
    }
    if let Some(n) = parts.get(2).and_then(|x| x.parse::<f32>().ok()) {
        cam.lens.stop = APERTURES.iter().enumerate().min_by(|a, b| (a.1 - n).abs().total_cmp(&(b.1 - n).abs())).map_or(3, |(i, _)| i);
    }
    if let Some(mm) = parts.get(3).and_then(|x| x.parse::<f32>().ok()) {
        cam.lens.focal_mm = mm;
    }
}

/// Fire the camera at the current view, develop the photo, write it to
/// `path` and print what it saw and how it did against each task.
#[allow(clippy::too_many_arguments)]
fn shoot(gpu: &Gpu, renderer: &mut Renderer, game: &mut Game, format: wgpu::TextureFormat, w: u32, h: u32, path: &std::path::Path, keep: bool) {
    let tasks = game.camera.board.offered.clone();
    game.camera.film = game.camera.film.max(1);
    let mut a = Actions { dig: true, ..Default::default() };
    game.tick(0.0, &MoveInput::default(), &mut a);
    game.prepare_frame(w as f32 / h.max(1) as f32);
    let Some(plan) = game.take_shot(w, h) else {
        eprintln!("the shutter didn't fire");
        return;
    };
    if let Some((shot, _, _)) = &game.camera.judged {
        println!(
            "photo at {:.1} h, {:?}, {:.0} mm f/{} focus {:.1} m, water {}",
            shot.hour,
            shot.orient,
            shot.lens.focal_mm,
            shot.lens.f_number(),
            shot.lens.focus_m,
            shot.water
        );
        // Everything in the frame, and animals near it.
        for s in shot.seen.iter().filter(|s| s.in_frame() || s.doing.is_some()) {
            println!(
                "  {}{:<20} {:>5.1} m  at ({:.2}, {:.2})  size {:.2}  elev {:+.0}  {}{}{}  {:?}  bg blur {:.1}",
                if s.in_frame() { "" } else { "(out) " },
                s.name,
                s.dist,
                s.u,
                s.v,
                s.size,
                s.elev,
                if s.visible { "seen" } else { "hidden" },
                if s.sharp { " sharp" } else { " soft" },
                if s.sky_behind { " sky" } else { "" },
                s.doing,
                s.bg_blur
            );
        }
        for t in &tasks {
            match t.check(shot) {
                Ok(()) => println!("  task {:<36} DONE", t.title),
                Err(m) => println!("  task {:<36} missing: {}", t.title, m.join("; ")),
            }
        }
    }
    let (px, cw, ch) = crate::screenshot::develop(gpu, renderer, game, format, w, h, &plan);
    if let Err(e) = crate::screenshot::write_png(px.clone(), cw, ch, false, path.to_path_buf()).join().unwrap() {
        eprintln!("photo not written: {e}");
    }
    game.developed(px, cw, ch);
    if keep {
        let mut a = Actions {
            screenshot_take: true,
            ..Default::default()
        };
        game.tick(0.0, &MoveInput::default(), &mut a);
    }
    for f in game.files.drain(..) {
        match f.join() {
            Ok(Ok(p)) => println!("scrapbook: {}", p.display()),
            Ok(Err(e)) => eprintln!("scrapbook: {e}"),
            Err(_) => eprintln!("scrapbook writer panicked"),
        }
    }
}

/// A menu screen with no world behind it (--show-menu title, settings,
/// worlds or loading), written to --screenshot.
fn menu_shot(gpu: &Gpu, target: &wgpu::Texture, view: &wgpu::TextureView, format: wgpu::TextureFormat, args: &Args, which: &str) {
    let (w, h) = args.size;
    let (wf, hf) = (w as f32, h as f32);
    let _ = worldload::library();
    let mut renderer = Renderer::new(gpu, format, w, h, 4);
    let world = worldload::selected();
    // The loading and launch screens show the world on the line; the rest
    // show every world's pictures (src/main.rs `show_pictures`).
    let one = matches!(which, "loading" | "launch" | "launch-open" | "world-page" | "arena-page" | "mutators" | "launch-mutators" | "race-mutators");
    let pics = if one { menu::picture_paths(Some(&world)) } else { menu::picture_paths(None) };
    println!("{} pictures", pics.len());
    let mut slides = Slides::new(pics, 1);
    slides.wait_first(&renderer);
    let mut hud = Hud::default();
    slides.draw(&mut hud, wf, hf, 0.0);
    let prefs = Prefs::default();
    let mut m = Menu::default();
    match which {
        "loading" => menu::draw_loading(&mut hud, &world, "GROWING THE VIEW", Some(0.4), wf, hf, 0.0),
        "settings" => {
            m.at = 4;
            menu::draw_menu(
                &mut hud,
                &mut m,
                "SETTINGS",
                &menu::settings_items(&prefs, false, renderer.msaa()),
                "Left and right, or a click, to change",
                Place::Left,
                wf,
                hf,
            );
        }
        "juice" => menu::draw_menu(&mut hud, &mut m, "JUICE", &menu::juice_items(&prefs.settings.juice), menu::JUICE_FOOT, Place::Left, wf, hf),
        // The mutators checklist with the relic, vampire and one gun ticked
        // (no pickups faint beside one gun), and the launch screen they leave
        // behind: the relic's MINUTES line in place of the target.
        "mutators" | "launch-mutators" => {
            let mut l = crate::launch::Launch::default();
            l.world = world.clone();
            l.game = crate::launch::default_game(&world).name.clone();
            for n in ["relic", "vampire", "one_gun"] {
                l.toggle_mutator(n);
            }
            if which == "mutators" {
                let items = menu::mutator_items(&l);
                m.at = items.iter().position(|i| i.label == "THE RELIC").unwrap_or(0);
                let foot = items.get(m.at).map(|i| i.help).unwrap_or("");
                menu::draw_menu(&mut hud, &mut m, "MUTATORS", &items, foot, Place::Left, wf, hf);
            } else {
                let items = menu::launch_items(&l, None);
                m.at = items.iter().position(|i| i.choice == crate::menu::Choice::LaunchMutators).unwrap_or(0);
                let foot = items.get(m.at).map(|i| i.help).unwrap_or("");
                menu::draw_menu(&mut hud, &mut m, "PLAY", &items, foot, Place::Left, wf, hf);
            }
        }
        // The race's mutators checklist, from the last step before a single
        // race: elimination and the bounty ticked, the reverse grid faint
        // (it needs a cup), and low gravity faint on a course it is barred.
        "race-mutators" => {
            let mut l = crate::launch::Launch::default();
            crate::racemenu::set_course(&mut l, &world, crate::racemenu::Event::Race);
            for n in ["elimination", "bounty"] {
                l.toggle_mutator(n);
            }
            let items = crate::racemenu::mutator_items(&l, crate::racemenu::Event::Race);
            m.at = items.iter().position(|i| i.label == "REVERSE GRID").unwrap_or(0);
            let foot = items.get(m.at).map(|i| i.help).unwrap_or("");
            menu::draw_menu(&mut hud, &mut m, "MUTATORS", &items, foot, Place::Left, wf, hf);
        }
        // "launch-open" shows the world list standing open on it.
        "worlds" | "launch" | "launch-open" => {
            let mut l = crate::launch::Launch::default();
            l.world = world.clone();
            l.game = crate::launch::default_game(&world).name.clone();
            let items = menu::launch_items(&l, None);
            let foot = items.get(1).map(|i| i.help).unwrap_or("");
            m.at = 1;
            menu::draw_menu(&mut hud, &mut m, "PLAY", &items, foot, Place::Left, wf, hf);
            if which == "launch-open" {
                // The world list: the second row, under the game.
                let anchor = m.drops.get(1).copied().unwrap_or([0.0; 4]);
                let at = menu::drop_at(&l, 1);
                let list = menu::drop_items(&l, 1);
                let mut dm = Menu { at, ..Menu::default() };
                menu::dim(&mut hud, wf, hf);
                menu::draw_dropdown(&mut hud, &mut dm, &list, anchor, at, wf, hf);
            }
        }
        // The end-of-match scoreboard over the pictures, with a made-up
        // board: what `--show-menu` is for everywhere else in this match.
        "scoreboard" => {
            use crate::brain::Score;
            // With enough of a match behind each row for the awards.
            let board: Vec<(String, Score)> = [
                ("DROSSEL", 15, 9, 1840.0, 140, 61, 6, 2),
                ("YOU", 12, 11, 1610.0, 90, 52, 4, 5),
                ("KILN", 7, 14, 980.0, 120, 38, 3, 1),
                ("TUYERE", 4, 16, 620.0, 70, 22, 2, 0),
            ]
            .iter()
            .map(|(n, k, d, dealt, shots, hits, run, heads)| {
                (
                    n.to_string(),
                    Score {
                        kills: *k,
                        deaths: *d,
                        dealt: *dealt,
                        shots: *shots,
                        hits: *hits,
                        best_run: *run,
                        heads: *heads,
                        ..Default::default()
                    },
                )
            })
            .collect();
            let mut round = crate::shooter::round::Round::new(15);
            round.after_kill(1, 0, &board);
            round.draw(&mut hud, &Default::default(), wf, hf, menu::scale(hf));
        }
        // A made-up arena cup after its second round, and finished.
        "cup-table" | "cup-final" => {
            use crate::cup::{Cup, Stop};
            let stops = ["porch", "transmission", "slagdeck"].map(|w| Stop::at(w, &crate::menu::world_title(w))).to_vec();
            let mut c = Cup::of("foundry", "FOUNDRY CUP", stops);
            let names = |v: [&str; 4]| v.map(String::from).to_vec();
            c.score_names(&names(["KILN", "YOU", "DROSSEL", "TUYERE"]));
            let before = c.points.clone();
            c = c.next();
            c.score_names(&names(["YOU", "DROSSEL", "KILN", "TUYERE"]));
            let s = menu::scale(hf);
            if which == "cup-final" {
                c = c.next();
                c.score_names(&names(["YOU", "KILN", "TUYERE", "DROSSEL"]));
                crate::shooter::series::draw_final(&mut hud, &c, true, wf, hf, s);
            } else {
                crate::shooter::series::draw_standings(&mut hud, &c, &before, wf, hf, s);
            }
        }
        // PLAY's cards, the explore grid and a world's page.
        "play" => crate::playmenu::draw(&mut hud, &mut m, wf, hf),
        // `explore-bare`: the grid as it first opens, before any picture has
        // come in.
        "explore" | "explore-bare" | "world-page" | "arena" | "arena-page" => {
            let arena = which.starts_with("arena");
            let way = if arena { crate::playmenu::Way::Arena } else { crate::playmenu::Way::Explore };
            let mut thumbs = crate::thumbs::Thumbs::default();
            if which != "explore-bare" {
                thumbs.want(&crate::worldmenu::worlds(way));
                thumbs.wait(&renderer);
            }
            let mut l = crate::launch::Launch::default();
            l.set_world(&world);
            l.set_game(&crate::worldmenu::game_for(way, &world, ""));
            if which == "explore" || which == "explore-bare" || which == "arena" {
                m.at = crate::worldmenu::card_of(way, &world);
                let n = crate::worldmenu::items(way).len();
                crate::worldmenu::reveal(&mut m, n, &crate::worldmenu::grid(wf, hf));
                let trophies = crate::cup::Trophies::load(&args.save_dir);
                crate::worldmenu::draw_grid(&mut hud, &mut m, way, &thumbs, &trophies, wf, hf)
            } else {
                m.at = crate::worldmenu::page_items(&l).iter().position(|i| i.choice == menu::Choice::Start).unwrap_or(0);
                crate::worldmenu::draw_page(&mut hud, &mut m, &l, way, &thumbs, wf, hf)
            }
        }
        "kart" => {
            let recs = crate::race::records::Records::load(&args.save_dir);
            let trophies = crate::race::records::Trophies::load(&args.save_dir);
            let trials = crate::racemenu::TrialBests::load(&args.save_dir);
            crate::racemenu::draw_events(&mut hud, &mut m, &trophies, &recs, &trials, wf, hf)
        }
        // The race's screens (racemenu.rs), on the world on the line: a
        // single race's, a trial's ("trial-courses", "trial") and a cup's
        // ("cups", "cup-class", on the first cup, or the kart cup --cup
        // names).
        "race-courses" | "race-drivers" | "race-karts" | "race" | "trial-courses" | "trial" | "cups" | "cup-class" => {
            use crate::racemenu::Event;
            let event = match which {
                "trial-courses" | "trial" => Event::Trial,
                "cups" | "cup-class" => Event::Cup,
                _ => Event::Race,
            };
            let all = crate::racemenu::cups();
            let at = args.cup.as_deref().and_then(|n| all.iter().position(|c| c.name == n)).unwrap_or(0);
            let cup = all.get(at);
            let mut l = crate::launch::Launch::default();
            let course = match (event, cup) {
                (Event::Cup, Some(c)) => c.built().first().map(|c| c.world.clone()).unwrap_or(world.clone()),
                _ => world.clone(),
            };
            crate::racemenu::set_course(&mut l, &course, event);
            let recs = crate::race::records::Records::load(&args.save_dir);
            let trophies = crate::race::records::Trophies::load(&args.save_dir);
            let trials = crate::racemenu::TrialBests::load(&args.save_dir);
            m.at = match event {
                Event::Cup => at,
                _ => crate::racemenu::courses().iter().position(|c| c.world == l.world).unwrap_or(0),
            };
            match which {
                "race-courses" | "trial-courses" | "cups" => {
                    let pick = m.at;
                    let summary = match (event, cup) {
                        (Event::Cup, Some(c)) => crate::racemenu::cup_summary(&l, c),
                        _ => crate::racemenu::summary(&l),
                    };
                    crate::racemenu::draw_first(&mut hud, &mut m, event, &recs, &trophies, &trials, None, pick, &summary, wf, hf)
                }
                "race-drivers" | "race-karts" => {
                    let mut thumbs = crate::thumbs::Thumbs::default();
                    thumbs.want_files(&crate::racemenu::step_pictures(
                        if which == "race-drivers" { crate::racemenu::STEP_DRIVER } else { crate::racemenu::STEP_KART },
                        crate::racemenu::driver_build(&l),
                    ));
                    thumbs.wait(&renderer);
                    m.at = 1;
                    if which == "race-drivers" {
                        crate::racemenu::draw_drivers(&mut hud, &mut m, event, &thumbs, wf, hf)
                    } else {
                        crate::racemenu::draw_karts(&mut hud, &mut m, event, &l, &thumbs, wf, hf)
                    }
                }
                _ => {
                    m.at = crate::racemenu::race_items(&l, event).iter().position(|i| i.choice == menu::Choice::Start).unwrap_or(0);
                    let img = (event != Event::Cup)
                        .then(|| crate::racemenu::track_picture(&world))
                        .flatten()
                        .and_then(|p| menu::load_picture_at(&p, lur_ui::hud::IMAGE_PX, lur_ui::hud::IMAGE_PX));
                    if let Some(img) = &img {
                        renderer.upload_map(img);
                    }
                    crate::racemenu::draw_race(&mut hud, &mut m, &l, event, cup, &recs, &trophies, &trials, img.is_some(), wf, hf)
                }
            }
        }
        "controls" => {
            crate::game::draw_help(&mut hud, crate::modes::Allowed::all(), None, wf, hf, menu::scale(hf), "H, Esc or a click to go back", args.stream);
        }
        // MISSIONS and its pages, on a made-up run (src/missions `shot`).
        page if page.starts_with("missions") => crate::missions::shot(&mut hud, &mut m, page, wf, hf),
        _ => {
            menu::draw_menu(&mut hud, &mut m, "", &menu::title_items(&prefs), "", Place::Left, wf, hf);
            menu::draw_logo(&mut hud, wf, hf);
        }
    }
    renderer.render_ui(&hud, view);
    if let Some(path) = &args.screenshot {
        let pixels = render::read_texture(gpu, target, w, h);
        crate::util::save_png(path, w, h, &pixels).expect("screenshot file");
    }
}
