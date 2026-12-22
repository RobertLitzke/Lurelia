//! The output device, and running a synth on its thread.

use crate::{Player, Synth};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// Shots waiting for the callback to start them, at most.
const SHOTS_KEPT: usize = 128;

/// Put the calling thread ahead of everything ordinary on the machine. cpal
/// leaves its output thread at the priority of any other, so a busy machine
/// (the game loading, a build running beside it) made it wait its turn and
/// the sound broke up, heard first in what never stops: wind, grass, music.
/// The callback is a small share of one core, so it holds nothing up.
/// Returns whether it took.
#[cfg(windows)]
fn go_first() -> bool {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentThread() -> isize;
        fn SetThreadPriority(thread: isize, priority: i32) -> i32;
    }
    const TIME_CRITICAL: i32 = 15;
    // SAFETY: both take no pointers, and the handle is the thread's own.
    unsafe { SetThreadPriority(GetCurrentThread(), TIME_CRITICAL) != 0 }
}

#[cfg(not(windows))]
fn go_first() -> bool {
    true
}

/// The name of the system's default output device.
fn default_name() -> Option<String> {
    use cpal::traits::{DeviceTrait, HostTrait};
    cpal::default_host().default_output_device()?.name().ok()
}

/// Set `moved` whenever the default output device changes. A stream stays on
/// the device it was opened on, and Sunshine can make its own device the
/// default after the game has started, which would leave the stream silent.
/// Asking can be slow, so it is done off the frame loop, until the `Device`
/// is gone.
fn watch_default(moved: &Arc<AtomicBool>) {
    let moved = Arc::downgrade(moved);
    let mut last = default_name();
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
        let Some(moved) = moved.upgrade() else { return };
        let now = default_name();
        if now.is_some() && now != last {
            last = now;
            moved.store(true, Ordering::Relaxed);
        }
    });
}

/// A cpal output stream running the synth on the device's own thread, and
/// the slots the game writes the moment and its new shots into.
pub struct Device<S: Synth> {
    stream: Option<cpal::Stream>,
    slot: Arc<Mutex<S::Cue>>,
    shots: Arc<Mutex<Vec<S::Shot>>>,
    broken: Arc<AtomicBool>,
    /// The sound thread could not raise its own priority. It says so here,
    /// since printing can block, and `update` prints it.
    slow: Arc<AtomicBool>,
    /// The system's default output device is another one now (`watch_default`).
    moved: Arc<AtomicBool>,
    retry: Option<Instant>,
    on: bool,
    pub name: String,
    pub rate: u32,
}

impl<S: Synth> Device<S> {
    /// Open the default output device if `on`, or stay silent (with a line on
    /// stderr) when there is none: a missing sound card is not a reason not
    /// to play.
    pub fn new(cue: S::Cue, on: bool) -> Self {
        let mut d = Self {
            stream: None,
            slot: Arc::new(Mutex::new(cue)),
            shots: Arc::new(Mutex::new(Vec::with_capacity(SHOTS_KEPT))),
            broken: Arc::new(AtomicBool::new(false)),
            slow: Arc::new(AtomicBool::new(false)),
            moved: Arc::new(AtomicBool::new(false)),
            retry: None,
            on,
            name: String::new(),
            rate: 0,
        };
        watch_default(&d.moved);
        if on {
            d.open();
        }
        d
    }

    fn open(&mut self) {
        match self.start_stream() {
            Ok(()) => self.broken.store(false, Ordering::Relaxed),
            Err(e) => {
                eprintln!("sound: {e}");
                self.stream = None;
                self.retry = Some(Instant::now());
            }
        }
    }

    fn start_stream(&mut self) -> Result<(), String> {
        use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
        let host = cpal::default_host();
        let dev = host.default_output_device().ok_or("no output device")?;
        let cfg = dev.default_output_config().map_err(|e| e.to_string())?;
        self.name = dev.name().unwrap_or_default();
        self.rate = cfg.sample_rate().0;
        let channels = cfg.channels() as usize;
        let config: cpal::StreamConfig = cfg.config();
        let stream = match cfg.sample_format() {
            cpal::SampleFormat::F32 => self.build::<f32>(&dev, &config, channels),
            cpal::SampleFormat::I16 => self.build::<i16>(&dev, &config, channels),
            cpal::SampleFormat::U16 => self.build::<u16>(&dev, &config, channels),
            f => return Err(format!("the device wants {f:?} samples, which this does not write")),
        }?;
        stream.play().map_err(|e| e.to_string())?;
        self.stream = Some(stream);
        Ok(())
    }

    fn build<T: cpal::SizedSample + cpal::FromSample<f32>>(&self, dev: &cpal::Device, config: &cpal::StreamConfig, channels: usize) -> Result<cpal::Stream, String> {
        use cpal::traits::DeviceTrait;
        let mut player = Player::<S>::new(config.sample_rate.0 as f32);
        let slot = self.slot.clone();
        let shots = self.shots.clone();
        let broken = self.broken.clone();
        let slow = self.slow.clone();
        // The synth writes f32; a device that wants something else gets it
        // converted from a scratch buffer sized once, here.
        let mut scratch = vec![0.0f32; 1 << 15];
        let mut first = true;
        dev.build_output_stream(
            config,
            move |out: &mut [T], _: &cpal::OutputCallbackInfo| {
                if std::mem::take(&mut first) && !go_first() {
                    slow.store(true, Ordering::Relaxed);
                }
                if let Ok(c) = slot.try_lock() {
                    player.set(*c);
                }
                if let Ok(mut q) = shots.try_lock() {
                    for s in q.drain(..) {
                        player.start(s);
                    }
                }
                for chunk in out.chunks_mut(scratch.len()) {
                    let buf = &mut scratch[..chunk.len()];
                    player.fill(buf, channels);
                    for (o, s) in chunk.iter_mut().zip(buf.iter()) {
                        *o = T::from_sample(*s);
                    }
                }
            },
            move |e| {
                eprintln!("sound: {e}");
                broken.store(true, Ordering::Relaxed);
            },
            None,
        )
        .map_err(|e| e.to_string())
    }

    /// Queue sounds for the callback to start. Any past the most it keeps
    /// are dropped.
    pub fn play(&mut self, shots: impl IntoIterator<Item = S::Shot>) {
        if self.stream.is_none() {
            return;
        }
        if let Ok(mut q) = self.shots.lock() {
            let room = SHOTS_KEPT.saturating_sub(q.len());
            q.extend(shots.into_iter().take(room));
        }
    }

    /// Hand over this frame's moment. Also where a device that went away
    /// (headphones pulled out) is opened again, at most every two seconds.
    pub fn update(&mut self, cue: S::Cue) {
        self.set_cue(|c| *c = cue);
        if !self.on {
            return;
        }
        if self.slow.swap(false, Ordering::Relaxed) {
            eprintln!("sound: could not raise the sound thread's priority");
        }
        if self.broken.load(Ordering::Relaxed) && self.stream.is_some() {
            self.stream = None;
            self.retry = Some(Instant::now());
        }
        if self.moved.swap(false, Ordering::Relaxed) && self.stream.is_some() {
            self.stream = None;
            self.open();
        }
        if self.stream.is_none() && self.retry.is_some_and(|t| t.elapsed().as_secs_f32() > 2.0) {
            self.open();
        }
    }

    /// Change part of the moment without waiting for the next `update`.
    pub fn set_cue(&mut self, change: impl FnOnce(&mut S::Cue)) {
        if let Ok(mut c) = self.slot.lock() {
            change(&mut c);
        }
    }

    /// Off lets go of the device; on takes it back.
    pub fn set_on(&mut self, on: bool) {
        self.on = on;
        if !on {
            self.stream = None;
            self.retry = None;
        } else if self.stream.is_none() {
            self.open();
        }
    }

    pub fn playing(&self) -> bool {
        self.stream.is_some()
    }
}

#[cfg(all(test, windows))]
mod tests {
    /// Windows takes the priority the sound thread asks for.
    #[test]
    fn the_sound_thread_goes_first() {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetCurrentThread() -> isize;
            fn GetThreadPriority(thread: isize) -> i32;
        }
        let got = std::thread::spawn(|| {
            assert!(super::go_first());
            // SAFETY: no pointers, and the thread's own handle.
            unsafe { GetThreadPriority(GetCurrentThread()) }
        });
        assert_eq!(got.join().unwrap(), 15);
    }
}
