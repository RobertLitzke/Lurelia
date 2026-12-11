//! Runs with no window: scripted input, a screenshot, and a line of timings.

use crate::meter::Meter;
use crate::{Clock, FrameIn, Game, Input, Opts};
use glam::Vec2;
use lur_render::gpu::read_texture;
use lur_render::{Gpu, SceneRenderer, SceneView};
use lur_ui::hud::Hud;
use std::collections::VecDeque;
use std::time::Instant;

fn median(v: &mut [f32]) -> f32 {
    v.sort_by(f32::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

fn picture(gpu: &Gpu, (w, h): (u32, u32)) -> wgpu::Texture {
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("shot"),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    })
}

/// Run in real time, as a window would: slow frames have more steps to run,
/// and the CPU may be two frames ahead of the GPU.
pub fn time<G: Game>(opts: &Opts) {
    let (w, h) = opts.size;
    let gpu = Gpu::new(Gpu::instance(false), None);
    let view = picture(&gpu, opts.size).create_view(&Default::default());
    let mut r = SceneRenderer::new(&gpu, FORMAT, w, h, opts.samples);
    let mut game = G::new(&mut r, opts);
    let (mut clock, mut hud, mut meter) = (Clock::new(G::STEP), Hud::default(), Meter::default());
    let input = Input { size: Vec2::new(w as f32, h as f32), mouse: Vec2::new(-1.0, -1.0), ..Default::default() };
    let mut ahead = VecDeque::new();
    let (start, mut last) = (Instant::now(), Instant::now());
    let secs = opts.time.unwrap_or(30.0);
    let mut before: Option<f32> = None;
    loop {
        let now = Instant::now();
        let raw = (now - last).as_secs_f32();
        last = now;
        // The frame that just ended, and the game time run in it.
        if before.is_some() && meter.frame(raw, clock.due, clock.ran) >= secs {
            break;
        }
        // As the window's pacer does.
        let dt = raw.min(lur_base::pacing::MAX_STEP);
        before = Some(dt);
        let alpha = clock.run(&mut game, dt);
        // What was due is what really passed, even past the pacer's limit.
        clock.due = raw * game.speed();
        let time = start.elapsed().as_secs_f32();
        hud.clear();
        let p = game.frame(&mut r, &FrameIn { input: &input, dt, time, alpha }, &mut hud);
        let scene = SceneView { camera: &p.camera, sun: &p.sun, air: &p.air, time, shadows: p.shadows, changes: p.changes };
        r.render(&scene, &[], &hud, &view);
        ahead.push_back(gpu.queue.submit([]));
        if ahead.len() > 2 {
            if let Some(frame) = ahead.pop_front() {
                let _ = gpu.device.poll(wgpu::PollType::WaitForSubmissionIndex(frame));
            }
        }
    }
    report::<G>(&game, &meter, "headless");
}

/// Print a timed run's report as a line of JSON.
pub fn report<G: Game>(game: &G, meter: &Meter, how: &str) {
    let mut out = meter.read().json();
    out["how"] = how.into();
    for (name, value) in game.report() {
        out[name] = value.into();
    }
    println!("{out}");
}

pub fn run<G: Game>(opts: &Opts, frames: u32) {
    let (w, h) = opts.size;
    let gpu = Gpu::new(Gpu::instance(false), None);
    let tex = picture(&gpu, opts.size);
    let view = tex.create_view(&Default::default());
    let t = Instant::now();
    let mut r = SceneRenderer::new(&gpu, FORMAT, w, h, opts.samples);
    let mut game = G::new(&mut r, opts);
    let load_ms = t.elapsed().as_secs_f32() * 1000.0;
    let mut clock = Clock::new(G::STEP);
    let mut hud = Hud::default();
    let mut input = Input { size: Vec2::new(w as f32, h as f32), mouse: Vec2::new(-1.0, -1.0), ..Default::default() };
    // Each frame is a sixtieth of a second of the game, however long it takes.
    let dt = 1.0 / 60.0;
    let (mut tick, mut frame, mut draw, mut prepare, mut total) = (vec![], vec![], vec![], vec![], vec![]);
    let mut stats = Default::default();
    for n in 0..frames {
        let t0 = Instant::now();
        game.script(n, &mut input);
        let alpha = clock.run(&mut game, dt);
        let t1 = Instant::now();
        hud.clear();
        let p = game.frame(&mut r, &FrameIn { input: &input, dt, time: n as f32 * dt, alpha }, &mut hud);
        let t2 = Instant::now();
        let scene = SceneView { camera: &p.camera, sun: &p.sun, air: &p.air, time: n as f32 * dt, shadows: p.shadows, changes: p.changes };
        stats = r.render(&scene, &[], &hud, &view);
        // Wait for the GPU, so that a frame's time is the whole of it.
        let _ = gpu.device.poll(wgpu::PollType::Wait);
        input.next_frame();
        // The first frames make pipelines and fill buffers.
        if n >= frames.min(100) / 2 {
            let ms = |a: Instant, b: Instant| (b - a).as_secs_f32() * 1000.0;
            tick.push(ms(t0, t1));
            frame.push(ms(t1, t2));
            draw.push(stats.cpu_ms);
            prepare.push(stats.prepare_ms);
            total.push(ms(t0, Instant::now()));
        }
    }
    let mut sorted = total.clone();
    let total_ms = median(&mut sorted);
    let mut out = serde_json::json!({
        "gpu": gpu.describe(), "size": [w, h], "samples": r.samples(), "load_ms": load_ms,
        "frame_ms": total_ms, "frame_p95_ms": sorted.get(sorted.len() * 95 / 100),
        "frame_p99_ms": sorted.get(sorted.len() * 99 / 100), "frame_max_ms": sorted.last(),
        "step_ms": tick.iter().sum::<f32>() / tick.len().max(1) as f32,
        "step_max_ms": tick.iter().copied().fold(0.0, f32::max),
        "game_frame_ms": median(&mut frame), "render_cpu_ms": median(&mut draw), "prepare_ms": median(&mut prepare),
        "visible": stats.meshes.visible, "draws": stats.meshes.draws, "triangles": stats.meshes.triangles,
        "shadow_draws": stats.meshes.shadow_draws, "shadow_triangles": stats.meshes.shadow_triangles,
        "shadow_redraws": r.shadows.redraws(),
    });
    for (name, value) in game.report() {
        out[name] = value.into();
    }
    println!("{out}");
    if let Some(path) = &opts.shot {
        let px = read_texture(&gpu, &tex, w, h);
        if let Err(e) = lur_base::util::save_png(path, w, h, &px) {
            eprintln!("{path}: {e}");
        }
    }
}
