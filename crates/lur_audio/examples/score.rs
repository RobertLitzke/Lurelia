//! Write the score to WAV files, one a scene, to listen to:
//!
//! ```text
//! cargo run --release -p lur_audio --example score -- OUT_DIR [SECS] [NAME]
//! ```
//!
//! With NAME, only the ones whose names have it in them. The long builds
//! (`build_`) take about 215 seconds to come to their end.

use lur_audio::score::{Lead, Mood, Scene, Score};
use lur_audio::{limit, BLOCK};
use std::io::Write;

const RATE: u32 = 48_000;

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = std::path::PathBuf::from(args.next().unwrap_or_else(|| "score".into()));
    let secs: f32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(60.0);
    let only = args.next().unwrap_or_default();
    std::fs::create_dir_all(&dir).expect("the folder");
    let day = Mood {
        scene: Scene::Explore,
        energy: 0.15,
        bright: 0.75,
        place: 7,
        ..Mood::default()
    };
    let fight = Mood {
        scene: Scene::Fight,
        energy: 0.8,
        tension: 0.4,
        bright: 0.5,
        place: 7,
        ..day
    };
    // Each a name and how the moment goes, by how far through it is.
    type Go = Box<dyn Fn(f32) -> Mood>;
    let list: Vec<(&str, Go)> = vec![
        ("menu", Box::new(|_| Mood { place: 1, ..Mood::default() })),
        ("meadow_noon", Box::new(move |_| day)),
        ("woods_night", Box::new(move |_| Mood { bright: 0.3, energy: 0.08, ..day })),
        (
            "desert_dusk",
            Box::new(move |_| Mood {
                bright: 0.55,
                lead: Lead::Guitar,
                place: 21,
                ground: 2,
                ..day
            }),
        ),
        (
            "rainforest",
            Box::new(move |_| Mood {
                bright: 0.62,
                energy: 0.3,
                lead: Lead::Kalimba,
                place: 33,
                ground: 1,
                ..day
            }),
        ),
        (
            "glacier",
            Box::new(move |_| Mood {
                bright: 0.5,
                energy: 0.05,
                lead: Lead::Glass,
                place: 40,
                ..day
            }),
        ),
        (
            "marsh_flute",
            Box::new(move |_| Mood {
                bright: 0.45,
                lead: Lead::Flute,
                place: 52,
                ..day
            }),
        ),
        ("glider", Box::new(move |_| Mood { bright: 0.85, energy: 0.55, ..day })),
        (
            "build_on_a_fell",
            Box::new(move |_| Mood {
                bright: 0.55,
                wide: 1.0,
                place: 40,
                lead: Lead::Glass,
                ..day
            }),
        ),
        (
            "build_on_a_glide",
            Box::new(move |_| Mood {
                bright: 0.42,
                energy: 0.55,
                wide: 1.0,
                place: 52,
                ..day
            }),
        ),
        (
            "cave",
            Box::new(move |_| Mood {
                bright: 0.15,
                energy: 0.05,
                hollow: 1.0,
                tension: 0.3,
                lead: Lead::Glass,
                ..day
            }),
        ),
        (
            "fight_building",
            Box::new(move |t| Mood {
                energy: 0.35 + 0.65 * t,
                tension: t,
                ..fight
            }),
        ),
        (
            "race_last_lap",
            Box::new(move |t| Mood {
                scene: Scene::Race,
                energy: if t < 0.1 { 0.3 } else { 0.75 + 0.25 * t },
                bright: 0.8,
                lift: if t > 0.6 { 2 } else { 0 },
                ..day
            }),
        ),
        (
            "zombies",
            Box::new(move |t| Mood {
                scene: Scene::Dread,
                energy: t,
                tension: t,
                bright: 0.2,
                ..day
            }),
        ),
        (
            "walk_ambush_win",
            Box::new(move |t| match t {
                t if t < 0.35 => day,
                t if t < 0.75 => fight,
                _ => Mood {
                    scene: Scene::Over { won: true },
                    ..day
                },
            }),
        ),
    ];
    std::thread::scope(|s| {
        for (name, go) in list.into_iter().filter(|(n, _)| n.contains(&only)) {
            let dir = &dir;
            // Boxed closures of plain numbers: moved to the thread whole.
            let moods: Vec<Mood> = (0..=1000).map(|i| go(i as f32 / 1000.0)).collect();
            s.spawn(move || {
                let mut score = Score::new(RATE as f32, 5);
                let blocks = (secs * RATE as f32) as usize / BLOCK;
                let mut out = Vec::with_capacity(blocks * BLOCK * 2);
                let began = std::time::Instant::now();
                for b in 0..blocks {
                    score.set(moods[b * 1000 / blocks]);
                    let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
                    score.block(&mut l, &mut r, [1.0; 2]);
                    for i in 0..BLOCK {
                        out.extend([limit(l[i]), limit(r[i])]);
                    }
                }
                let took = began.elapsed().as_secs_f32();
                let (mut peak, mut sum) = (0.0f32, 0.0f32);
                for x in &out {
                    peak = peak.max(x.abs());
                    sum += x * x;
                }
                let db = |x: f32| 20.0 * x.max(1e-9).log10();
                println!(
                    "{name:16} rms {:6.1}  peak {:6.1} dBFS  {:.2}% of a core",
                    db((sum / out.len() as f32).sqrt()),
                    db(peak),
                    100.0 * took / secs
                );
                write(&dir.join(format!("{name}.wav")), &out);
            });
        }
    });
}

fn write(path: &std::path::Path, x: &[f32]) {
    let n = (x.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + n as usize);
    b.extend(b"RIFF");
    b.extend((36 + n).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(2u16.to_le_bytes());
    b.extend(RATE.to_le_bytes());
    b.extend((RATE * 4).to_le_bytes());
    b.extend(4u16.to_le_bytes());
    b.extend(16u16.to_le_bytes());
    b.extend(b"data");
    b.extend(n.to_le_bytes());
    for s in x {
        b.extend(((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    std::fs::File::create(path).and_then(|mut f| f.write_all(&b)).expect("the WAV");
}
