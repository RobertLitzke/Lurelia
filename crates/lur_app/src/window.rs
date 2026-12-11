//! The window, its input and the frame loop.

use crate::meter::Meter;
use crate::{Clock, FrameIn, Game, Input, Opts};
use glam::Vec2;
use lur_base::pacing::Pacer;
use lur_render::{Gpu, SceneRenderer, SceneView};
use lur_ui::hud::Hud;
use std::sync::Arc;
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::window::{Window, WindowId};

struct Running<G> {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    gpu: Gpu,
    renderer: SceneRenderer,
    game: G,
    clock: Clock,
    pacer: Pacer,
    input: Input,
    hud: Hud,
    start: Instant,
    last: Instant,
    /// Only for a timed run, with how long it lasts.
    meter: Option<(Meter, f32)>,
}

struct App<G> {
    opts: Opts,
    running: Option<Running<G>>,
}

pub fn run<G: Game + 'static>(opts: Opts) {
    let events = EventLoop::new().expect("an event loop");
    events.run_app(&mut App::<G> { opts, running: None }).expect("the event loop failed");
}

impl<G: Game> Running<G> {
    fn new(events: &ActiveEventLoop, opts: &Opts) -> Self {
        let attrs = Window::default_attributes().with_title(G::TITLE).with_inner_size(PhysicalSize::new(opts.size.0, opts.size.1));
        let window = Arc::new(events.create_window(attrs).expect("a window"));
        let instance = Gpu::instance(false);
        let surface = instance.create_surface(window.clone()).expect("a surface");
        let gpu = Gpu::new(instance, Some(&surface));
        let caps = surface.get_capabilities(&gpu.adapter);
        let format = caps.formats.iter().copied().find(|f| f.is_srgb()).unwrap_or(caps.formats[0]);
        let size = window.inner_size();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: if opts.time.is_some() { wgpu::PresentMode::AutoNoVsync } else { wgpu::PresentMode::Fifo },
            desired_maximum_frame_latency: 2,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
        };
        surface.configure(&gpu.device, &config);
        let mut renderer = SceneRenderer::new(&gpu, format, config.width, config.height, opts.samples);
        let game = G::new(&mut renderer, opts);
        let refresh = window.current_monitor().and_then(|m| m.refresh_rate_millihertz()).map(|mhz| mhz as f32 / 1000.0);
        let now = Instant::now();
        Self {
            window,
            surface,
            config,
            gpu,
            renderer,
            game,
            clock: Clock::new(G::STEP),
            pacer: Pacer::new(refresh, false),
            input: Input::default(),
            hud: Hud::default(),
            start: now,
            last: now,
            meter: opts.time.map(|secs| (Meter::default(), secs)),
        }
    }

    /// Draw a frame. Says whether a timed run is over.
    fn frame(&mut self) -> bool {
        let now = Instant::now();
        let raw = (now - self.last).as_secs_f32();
        let dt = self.pacer.step(raw, self.meter.is_none());
        self.last = now;
        // The frame that just ended, and the game time run in it.
        if let Some((meter, secs)) = &mut self.meter {
            if meter.frame(raw, self.clock.due, self.clock.ran) >= *secs {
                let (w, h) = (self.config.width, self.config.height);
                crate::headless::report(&self.game, meter, &format!("window {w}x{h} {:?}", self.config.present_mode));
                return true;
            }
        }
        self.input.size = Vec2::new(self.config.width as f32, self.config.height as f32);
        let alpha = self.clock.run(&mut self.game, dt);
        // What was due is what really passed, even past the pacer's limit.
        self.clock.due = raw * self.game.speed();
        let time = self.start.elapsed().as_secs_f32();
        self.hud.clear();
        let p = self.game.frame(&mut self.renderer, &FrameIn { input: &self.input, dt, time, alpha }, &mut self.hud);
        self.input.next_frame();
        match self.surface.get_current_texture() {
            Ok(frame) => {
                let view = frame.texture.create_view(&Default::default());
                let scene = SceneView { camera: &p.camera, sun: &p.sun, air: &p.air, time, shadows: p.shadows, changes: p.changes };
                self.renderer.render(&scene, &[], &self.hud, &view);
                frame.present();
            }
            Err(_) => self.surface.configure(&self.gpu.device, &self.config),
        }
        self.window.request_redraw();
        false
    }
}

impl<G: Game> ApplicationHandler for App<G> {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.running.is_none() {
            let running = Running::new(events, &self.opts);
            running.window.request_redraw();
            self.running = Some(running);
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(r) = &mut self.running else { return };
        let input = &mut r.input;
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                (r.config.width, r.config.height) = (size.width, size.height);
                r.surface.configure(&r.gpu.device, &r.config);
                r.renderer.resize(size.width, size.height);
            }
            // A key or button let go elsewhere would otherwise stay down.
            WindowEvent::Focused(false) => {
                input.keys.clear();
                input.down = [false; 3];
            }
            WindowEvent::CursorMoved { position, .. } => {
                let at = Vec2::new(position.x as f32, position.y as f32);
                input.drag += at - input.mouse;
                input.mouse = at;
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let i = match button {
                    MouseButton::Left => 0,
                    MouseButton::Right => 1,
                    MouseButton::Middle => 2,
                    _ => return,
                };
                let down = state == ElementState::Pressed;
                input.down[i] = down;
                input.pressed[i] |= down;
                input.released[i] |= !down;
            }
            WindowEvent::MouseWheel { delta, .. } => {
                input.wheel += match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 60.0,
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(key) = event.physical_key else { return };
                if event.state == ElementState::Released {
                    input.keys.remove(&key);
                } else if !event.repeat {
                    input.keys.insert(key);
                    input.keys_pressed.insert(key);
                }
            }
            WindowEvent::RedrawRequested => {
                if r.frame() {
                    events.exit();
                }
            }
            _ => {}
        }
    }
}
