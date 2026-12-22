//! The team-deathmatch bench: two sides of the same bots, one with its squad
//! brain (`brain::squad`) and one without, on any arena, with no window or
//! GPU.
//!
//! Each seed is played twice with the sides swapped, and the margin is given
//! with its standard error over seeds, since a side a kill or two ahead is
//! within what the draw of the spawns does.
//!
//!     lurelia --headless --world slagdeck --tdm 10 --ctf-seconds 180
//!
//! The first row is the twin check, nobody with a squad, and must come out
//! level. CTF_SEED0 starts the seeds elsewhere, so parts can run side by side.

use crate::cli::Args;
use crate::tools::tourney;
use crate::world::fields::BotDef;
use crate::world::store::Store;
use crate::{worldload, Vec3};

fn play(f: &tourney::Field, store: &mut Store, squad: [bool; 2], skill: &str, size: usize, seconds: f32, seed: u32, jobs: &mut [std::collections::BTreeMap<&'static str, f32>; 2]) -> [f32; 2] {
    let mut rules = f.rules.clone();
    rules.bots = (0..size * 2)
        .map(|i| BotDef {
            name: format!("b{i}"),
            skill: skill.to_string(),
            colour: None,
            bold: 0.0,
            steady: 0.0,
            without: Vec::new(),
            with: Vec::new(),
            tune: Default::default(),
            team: Some((i % 2) as u8),
        })
        .collect();
    rules.teams = true;
    rules.ctf = None;
    // Played to the clock.
    rules.target_score = 0;
    let away = f.home.0 + Vec3::new(200.0, 0.0, 200.0);
    let mut m = tourney::Match::new(f, store, &rules, seed, Some(away));
    m.sh.bench_player();
    for t in (0..2u8).filter(|&t| !squad[t as usize]) {
        m.sh.no_squad(t);
    }
    let step = crate::game::STEP;
    for _ in 0..(seconds / step) as usize {
        m.step();
        for (team, what) in m.sh.doings() {
            if let Some(t) = team {
                *jobs[t as usize].entry(what).or_default() += step;
            }
        }
    }
    let sides = m.sh.sides();
    let scores = m.sh.scores();
    [0u8, 1].map(|t| scores.iter().zip(&sides).filter(|(_, s)| **s == Some(t)).map(|((_, s), _)| s.kills as f32).sum())
}

pub fn run(args: &Args) {
    let mut field = match tourney::open(args) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("tdm: {e}");
            std::process::exit(1);
        }
    };
    let mut store = std::mem::take(&mut field.store);
    let seconds = args.ctf_seconds.unwrap_or(180.0);
    let seeds = args.tdm.unwrap_or(4).max(1);
    let size = args.ctf_size.unwrap_or(3).clamp(1, 6) as usize;
    let skill = args.ctf_skill.clone().unwrap_or_else(|| "average".to_string());
    if crate::brain::person::level(&skill).is_none() {
        eprintln!("tdm: no difficulty called {skill}");
        std::process::exit(1);
    }
    let first: u32 = lur_base::knob::CTF_SEED0.or(0);
    println!("{}: {size} a side, {skill}, seeds {first}..{} x both sides, {seconds:.0} s a match", worldload::selected(), first + seeds);
    println!("{:<28}{:>9}{:>9}{:>18}{:>12}   jobs", "squad v none", "kills/m", "theirs", "margin/m", "ahead");
    for (name, squad) in [("none (twin)", false), ("squad", true)] {
        let mut jobs: std::collections::BTreeMap<&'static str, f32> = Default::default();
        let (mut ours, mut theirs, mut each) = (0.0, 0.0, Vec::new());
        for r in first..first + seeds {
            let seed = field.seed ^ (r + 1).wrapping_mul(0x9e37_79b9);
            let mut by = [Default::default(), Default::default()];
            let a = play(&field, &mut store, [squad, false], &skill, size, seconds, seed, &mut by);
            by[1] = Default::default();
            let mut back = [Default::default(), std::mem::take(&mut by[0])];
            let b = play(&field, &mut store, [false, squad], &skill, size, seconds, seed, &mut back);
            for (k, v) in &back[1] {
                *jobs.entry(k).or_default() += v;
            }
            let mins = 2.0 * seconds / 60.0;
            ours += (a[0] + b[1]) / mins;
            theirs += (a[1] + b[0]) / mins;
            each.push((a[0] + b[1] - a[1] - b[0]) / mins);
        }
        let n = seeds as f32;
        let mean = each.iter().sum::<f32>() / n;
        let se = (each.iter().map(|x| (x - mean).powi(2)).sum::<f32>() / (n - 1.0).max(1.0) / n).sqrt();
        let total: f32 = jobs.values().sum::<f32>().max(1e-3);
        let jobs: Vec<String> = jobs.iter().map(|(k, v)| format!("{k} {:.0}%", v * 100.0 / total)).collect();
        let ahead = each.iter().filter(|x| **x > 0.0).count();
        println!("{name:<28}{:>9.2}{:>9.2}{:>+10.2} +-{se:>5.2}{:>9}/{seeds}   {}", ours / n, theirs / n, mean, ahead, jobs.join(", "));
        // For adding up parts run side by side.
        println!("  each: {}", each.iter().map(|x| format!("{x:.2}")).collect::<Vec<_>>().join(" "));
    }
}
