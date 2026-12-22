use super::*;

const SR: f32 = 48_000.0;

fn mood(scene: Scene, energy: f32) -> Mood {
    Mood {
        scene,
        energy,
        bright: 0.6,
        place: 7,
        ..Mood::default()
    }
}

/// `secs` of a score under `m`, interleaved, and the score after it.
fn play(m: Mood, secs: f32, seed: u32) -> (Vec<f32>, Score) {
    let mut s = Score::new(SR, seed);
    s.set(m);
    let out = go_on(&mut s, secs);
    (out, s)
}

fn go_on(s: &mut Score, secs: f32) -> Vec<f32> {
    let mut out = Vec::new();
    for _ in 0..(secs * SR) as usize / BLOCK {
        let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
        s.block(&mut l, &mut r, [1.0; 2]);
        for i in 0..BLOCK {
            out.extend([l[i], r[i]]);
        }
    }
    out
}

fn rms(x: &[f32]) -> f32 {
    20.0 * (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt().max(1e-9).log10()
}

fn peak(x: &[f32]) -> f32 {
    20.0 * x.iter().fold(0.0f32, |a, x| a.max(x.abs())).max(1e-9).log10()
}

#[test]
fn every_scene_is_heard_and_none_clips() {
    let list = [
        (mood(Scene::Menu, 0.0), -30.0, -15.0),
        (mood(Scene::Explore, 0.1), -30.0, -15.0),
        (mood(Scene::Explore, 0.6), -28.0, -13.0),
        (mood(Scene::Fight, 0.9), -22.0, -11.0),
        (mood(Scene::Race, 0.9), -22.0, -11.0),
        (mood(Scene::Dread, 0.8), -30.0, -12.0),
    ];
    std::thread::scope(|s| {
        for (m, lo, hi) in list {
            for (seed, lead) in [(1, Lead::Piano), (2, Lead::Guitar), (3, Lead::Kalimba), (4, Lead::Glass), (5, Lead::Flute)] {
                s.spawn(move || {
                    let (x, _) = play(Mood { lead, place: seed * 31, ..m }, 40.0, seed);
                    let (r, p) = (rms(&x[(4.0 * SR) as usize * 2..]), peak(&x));
                    println!("{:8} {:8} rms {r:.1} peak {p:.1}", m.scene.name(), lead.name());
                    assert!(x.iter().all(|x| x.is_finite()));
                    assert!(r > lo && r < hi, "{:?} on {lead:?}: rms {r:.1} dBFS", m.scene);
                    assert!(p < -0.5, "{:?} on {lead:?}: peak {p:.1} dBFS", m.scene);
                });
            }
        }
    });
}

/// More going on is more notes, not only louder ones.
#[test]
fn energy_brings_parts_in() {
    let count = |scene, e| play(mood(scene, e), 60.0, 3).1.log.len();
    let (still, brisk) = (count(Scene::Explore, 0.05), count(Scene::Explore, 0.6));
    let (skirmish, melee) = (count(Scene::Fight, 0.3), count(Scene::Fight, 0.95));
    println!("explore {still} -> {brisk}, fight {skirmish} -> {melee}");
    assert!(brisk > still * 2 && skirmish > still && melee * 2 > skirmish * 3);
}

/// Every note belongs to the key and mode it was written in, and the
/// brighter the moment the brighter the mode.
#[test]
fn it_keeps_to_its_scale() {
    std::thread::scope(|t| {
        for place in 0..12 {
            t.spawn(move || {
                for scene in [Scene::Explore, Scene::Fight, Scene::Race, Scene::Dread] {
                    let (_, s) = play(Mood { place, ..mood(scene, 0.7) }, 45.0, place + 1);
                    assert!(s.log.len() > 50);
                    for &(bar, mode, n) in &s.log {
                        assert!(MODES[mode].contains(&n.rem_euclid(12)), "{scene:?} place {place} bar {bar}: {n} in mode {mode}");
                    }
                }
            });
        }
    });
    let mode = |bright| play(Mood { bright, ..mood(Scene::Explore, 0.2) }, 6.0, 1).1.mode;
    assert!(mode(0.9) > mode(0.5) && mode(0.5) > mode(0.1));
}

/// A place has a theme: the same from one visit to the next, and not the
/// next place's.
#[test]
fn a_place_keeps_its_theme() {
    let t = |p| {
        let t = Theme::new(p);
        (t.a.at, t.a.up, t.b.at, t.b.up, t.key)
    };
    assert_eq!(t(7), t(7));
    let mut all: Vec<_> = (0..40).map(t).collect();
    all.sort();
    all.dedup();
    assert!(all.len() >= 38, "{} themes for 40 places", all.len());
}

/// Out walking a piece ends and there is a silence after it, exact once the
/// hall has died away.
#[test]
fn a_piece_ends() {
    let (_, mut s) = play(mood(Scene::Explore, 0.1), 60.0, 9);
    assert!(!s.resting());
    let mut played = 60.0;
    while !s.resting() {
        go_on(&mut s, 5.0);
        played += 5.0;
        assert!(played < 400.0, "a piece that never ends");
    }
    assert!(played > 100.0, "over in {played} s");
    go_on(&mut s, 30.0);
    assert!(s.resting());
    assert!(go_on(&mut s, 2.0).iter().all(|x| *x == 0.0));
}

#[test]
fn a_fight_has_no_end() {
    let (_, s) = play(mood(Scene::Fight, 0.6), 300.0, 9);
    assert!(!s.resting());
}

/// Switched on in the middle of a walk, it starts within a few seconds.
#[test]
fn it_starts_soon_after_it_is_switched_on() {
    let (_, mut s) = play(mood(Scene::Explore, 0.1), FIRST + 0.1, 4);
    assert!(!s.resting());
    s.stop();
    assert!(s.resting());
    go_on(&mut s, FIRST + 0.1);
    assert!(!s.resting());
}

/// A fight breaking out is heard within a beat and a half, from a piece or
/// from silence, and the end of it plays out and stops.
#[test]
fn it_follows_the_scene() {
    let (_, mut s) = play(mood(Scene::Explore, 0.1), 20.0, 2);
    s.set(mood(Scene::Fight, 0.9));
    go_on(&mut s, 1.6);
    assert_eq!(s.scene, Scene::Fight);
    s.set(mood(Scene::Over { won: true }, 0.2));
    go_on(&mut s, 1.0);
    assert!(matches!(s.state, State::Close(_)), "{:?}", s.state);
    go_on(&mut s, 20.0);
    assert!(s.resting());
    // The next match, straight off the board.
    s.set(mood(Scene::Fight, 0.9));
    go_on(&mut s, 0.1);
    assert!(!s.resting() && s.scene == Scene::Fight);
}

/// No step in the output when everything changes at once.
#[test]
fn scene_changes_do_not_click() {
    let (_, mut s) = play(mood(Scene::Explore, 0.1), 12.0, 2);
    let mut worst = 0.0f32;
    for k in 0..12 {
        s.set(if k % 2 == 0 { mood(Scene::Dread, 0.1) } else { mood(Scene::Explore, 0.1) });
        let x = go_on(&mut s, 1.3);
        worst = x.windows(3).step_by(2).map(|w| (w[2] - w[0]).abs()).fold(worst, f32::max);
    }
    assert!(worst < 0.06, "a jump of {worst}");
}

/// The strings and the struck notes are in tune, to a twentieth of a
/// semitone, from the bottom of the plucked part to the top of the tune.
#[test]
fn it_is_in_tune() {
    for midi in [45.0f32, 52.0, 60.0, 67.0, 74.0, 82.0] {
        for (what, string) in [("string", true), ("piano", false)] {
            let n = Note { midi, vel: 0.6, pan: 0.0, wait: 0 };
            let (mut a, mut b) = (Strings::new(SR), Strikes::new());
            if string {
                a.play(n, 5.0, SR);
            } else {
                b.play(&FELT, n, SR);
            }
            let mut x = Vec::new();
            for _ in 0..1500 {
                let mut d = Desk::new();
                a.run(&mut d);
                b.run(&mut d);
                x.extend_from_slice(&d.l);
            }
            let x = &x[9600..];
            // The strength of one frequency, windowed.
            let at = |f: f64| {
                let (mut re, mut im) = (0.0f64, 0.0f64);
                for (i, v) in x.iter().enumerate() {
                    let w = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / x.len() as f64).cos();
                    let p = std::f64::consts::TAU * f * i as f64 / SR as f64;
                    re += *v as f64 * w * p.cos();
                    im += *v as f64 * w * p.sin();
                }
                re * re + im * im
            };
            let f = hz(midi) as f64;
            let best = (-50..=50)
                .map(|c| c as f64)
                .max_by(|a, b| at(f * 2f64.powf(a / 1200.0)).total_cmp(&at(f * 2f64.powf(b / 1200.0))))
                .unwrap();
            println!("{what} {midi}: {best} cents");
            assert!(best.abs() <= 5.0, "{what} at {midi} is {best} cents out");
        }
    }
}

/// The share of bars in `m`'s first ten minutes that are, note for note, a
/// bar already heard, and the same for four bars at a time.
fn heard_before(m: Mood) -> (f32, f32) {
    let (_, s) = play(m, 600.0, 11);
    let bars = s.log.last().map_or(0, |n| n.0 as usize);
    let mut all: Vec<Vec<(u32, i32)>> = vec![Vec::new(); bars + 1];
    for &(at, _, n) in &s.log {
        all[at as usize].push(((at.fract() * 16.0) as u32, n));
    }
    let share = |k: usize| {
        let of: Vec<_> = all[..bars].chunks_exact(k).collect();
        (0..of.len()).filter(|&i| of[..i].contains(&of[i])).count() as f32 / of.len() as f32
    };
    (share(1), share(4))
}

/// Ten minutes of a match is not one loop.
#[test]
fn a_long_match_does_not_go_round_and_round() {
    std::thread::scope(|t| {
        for (scene, e) in [(Scene::Fight, 0.6), (Scene::Fight, 0.9), (Scene::Race, 0.8), (Scene::Dread, 0.6)] {
            t.spawn(move || {
                let (one, four) = heard_before(mood(scene, e));
                println!("{scene:?} at {e}: {:.0}% of bars and {:.0}% of phrases heard before", one * 100.0, four * 100.0);
                assert!(one < 0.6 && four < 0.2, "{scene:?} at {e}: {one} of bars, {four} of phrases");
            });
        }
    });
}

/// A long build starts quiet, comes up a long way without clipping, higher
/// the more is going on, falls away again and ends. In key all through, and
/// on one progression.
#[test]
fn a_build_builds() {
    let peaks: Vec<f32> = std::thread::scope(|t| {
        let runs: Vec<_> = [(0.12, 40), (0.6, 40), (0.12, 7), (0.6, 21)]
            .map(|(e, place)| {
                t.spawn(move || {
                    let m = Mood {
                        wide: 1.0,
                        place,
                        bright: 0.45,
                        ..mood(Scene::Explore, e)
                    };
                    let (x, s) = play(m, 230.0, place + 3);
                    assert!(s.resting(), "still going after 230 s");
                    let bar = s.log.iter().map(|n| n.0 as u32).max().unwrap();
                    // The last pair of bars is one held chord.
                    assert_eq!(bar, swell::BARS - 2);
                    for &(at, mode, n) in &s.log {
                        assert!(mode > 0 && MODES[mode].contains(&n.rem_euclid(12)), "bar {at}: {n} in mode {mode}");
                    }
                    let secs: Vec<f32> = x.chunks(SR as usize * 2 * 5).map(rms).collect();
                    let line: Vec<String> = secs.iter().map(|v| format!("{v:.0}")).collect();
                    println!("energy {e} place {place}: peak {:.1}, every 5 s {}", peak(&x), line.join(" "));
                    let top = secs.iter().copied().fold(-99.0, f32::max);
                    assert!(top > secs[2] + 7.0, "it starts at {} and gets to {top}", secs[2]);
                    assert!(peak(&x) < -0.3, "peak {}", peak(&x));
                    top
                })
            })
            .into_iter()
            .map(|h| h.join().unwrap())
            .collect();
        runs
    });
    assert!(peaks[1] > peaks[0] + 1.0, "{peaks:?}");
}

/// The great hall dies away, octave and all, rather than feeding itself.
#[test]
fn the_great_hall_dies_away() {
    let mut v = Vast::new(SR);
    let mut rng = Rng::new(3);
    let mut go = |on: bool, secs: f32| {
        let mut all = Vec::new();
        for _ in 0..(secs * SR) as usize / BLOCK {
            let x = std::array::from_fn(|_| if on { rng.bi() * 0.3 } else { 0.0 });
            let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
            v.run(&x, &mut l, &mut r);
            all.extend(l);
            all.extend(r);
        }
        rms(&all)
    };
    let (up, full) = (go(true, 10.0), go(true, 5.0));
    go(false, 5.5);
    let (after, late) = (go(false, 1.0), {
        go(false, 8.0);
        go(false, 1.0)
    });
    println!("fills to {up:.1}, {full:.1}; {after:.1} six seconds on, {late:.1} at fifteen");
    assert!((full - up).abs() < 1.5 && after < full - 30.0 && after > full - 75.0 && late < full - 70.0);
}
