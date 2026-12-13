//! A cup's weather and hour by the lap (`library/cup_plans/<cup>.json`).
//!
//! A plan gives each of a cup's courses a sky for every lap: its weather,
//! and as it likes the hour, the season (the first lap's only, set as the
//! course loads, since a season turned mid-race would rebuild the world), a
//! line to announce it and how many seconds it blends over. When the median
//! kart still running crosses the line to start lap n, the weather blends
//! from lap n-1's to lap n's, and the grip with it. The hour moves with the
//! field's progress, through each lap's hour at the middle of that lap, and
//! never goes back. A single race or a trial has no plan.
//!
//! The plans are a folder of their own, keyed by cup name, so no cup file
//! gets a key an older build would refuse (`CupDef` is
//! `deny_unknown_fields`), and older builds never read it. The plan's own
//! structs ignore keys they don't know, so a newer plan still reads here.

use crate::world::weather::Kind;
use serde::Deserialize;
use std::path::Path;

/// Seconds a switch blends over unless the lap says.
pub const BLEND_S: f32 = 4.0;

/// One cup's plan.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct CupPlan {
    /// The cup's name, as its file in `library/cups/`.
    pub name: String,
    pub courses: Vec<CoursePlan>,
}

/// One course's laps.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct CoursePlan {
    pub world: String,
    pub laps: Vec<LapSky>,
}

/// One lap's sky. Only `weather` is needed.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct LapSky {
    /// A weather kind by name (world/weather.rs).
    pub weather: String,
    /// The hour at the middle of the lap, on the reference clock the launch
    /// screen's TIME uses (sunset at 17.75). An hour earlier than the lap
    /// before's is the next day's: the clock never goes back.
    pub hour: Option<f32>,
    pub season: Option<String>,
    /// What the switch to this lap says; else "LAP n - WEATHER".
    pub say: Option<String>,
    pub blend_s: Option<f32>,
}

impl CupPlan {
    /// The plan for cup `name` under `root`, if it has one. A file that does
    /// not read is reported, and the cup is raced without a plan.
    pub fn load(root: &Path, name: &str) -> Option<CupPlan> {
        let p = root.join("library").join("cup_plans").join(format!("{name}.json"));
        let text = std::fs::read_to_string(&p).ok()?;
        match serde_json::from_str::<CupPlan>(&text) {
            Ok(plan) => {
                for c in &plan.courses {
                    if let Err(e) = c.check() {
                        eprintln!("{}: {}: {e}", p.display(), c.world);
                        return None;
                    }
                }
                Some(plan)
            }
            Err(e) => {
                eprintln!("{}: {e}", p.display());
                None
            }
        }
    }

    pub fn course(&self, world: &str) -> Option<&CoursePlan> {
        self.courses.iter().find(|c| c.world == world && !c.laps.is_empty())
    }
}

impl CoursePlan {
    /// Every weather a kind, every hour on the clock, every blend positive.
    pub fn check(&self) -> Result<(), String> {
        if self.laps.is_empty() {
            return Err("no laps".into());
        }
        for (i, l) in self.laps.iter().enumerate() {
            if Kind::parse(&l.weather).is_none() {
                return Err(format!("lap {}: no such weather as {}", i + 1, l.weather));
            }
            if l.hour.is_some_and(|h| !(0.0..24.0).contains(&h)) {
                return Err(format!("lap {}: hour {:?} is off the clock", i + 1, l.hour));
            }
            if l.blend_s.is_some_and(|b| b <= 0.0) {
                return Err(format!("lap {}: blend_s must be over 0", i + 1));
            }
        }
        Ok(())
    }

    /// The season the course is raced in: the first lap's.
    pub fn season(&self) -> Option<&str> {
        self.laps.first().and_then(|l| l.season.as_deref())
    }

    /// Which of the plan's laps race lap `n` (from 1) of `of` uses: its own,
    /// the last for any past the plan's end, and the plan's last for the
    /// race's last, so the closing lap is always the one written for it.
    pub fn index(&self, n: u32, of: u32) -> usize {
        let last = self.laps.len().saturating_sub(1);
        if n >= of {
            last
        } else {
            (n.max(1) as usize - 1).min(last)
        }
    }
}

/// A lap's sky as raced.
#[derive(Clone, Debug, PartialEq)]
pub struct Lap {
    pub kind: Kind,
    pub say: Option<String>,
    pub blend_s: f32,
}

/// A switch from one lap's sky to the next.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Blend {
    from: Kind,
    to: Kind,
    start: f32,
    secs: f32,
}

/// A switch begun, for the race to announce.
#[derive(Clone, Debug, PartialEq)]
pub struct Switch {
    pub lap: u32,
    pub from: Kind,
    pub to: Kind,
    pub text: String,
    /// The new lap's hour, where the plan gives hours.
    pub hour: Option<f32>,
}

/// A course's plan as one race runs it.
#[derive(Clone, Debug, PartialEq)]
pub struct SkyPlan {
    /// One per race lap.
    pub laps: Vec<Lap>,
    /// Each lap's hour at its middle, unwrapped so they never go down; None
    /// where the plan gives no hours.
    hours: Option<Vec<f32>>,
    /// The lap the field is on (the median kart's, never going back), and
    /// how far round the field has got, metres, never going back.
    field_lap: u32,
    front: f32,
    blend: Option<Blend>,
}

impl SkyPlan {
    /// `course`'s plan for a race of `laps` laps.
    pub fn new(course: &CoursePlan, laps: u32) -> Option<SkyPlan> {
        course.check().ok()?;
        let laps = laps.max(1);
        let picked: Vec<&LapSky> = (1..=laps).map(|n| &course.laps[course.index(n, laps)]).collect();
        let out: Vec<Lap> = picked
            .iter()
            .map(|l| Lap {
                kind: Kind::parse(&l.weather).unwrap_or_default(),
                say: l.say.clone(),
                blend_s: l.blend_s.unwrap_or(BLEND_S),
            })
            .collect();
        let hours = picked.iter().any(|l| l.hour.is_some()).then(|| {
            let first = picked.iter().find_map(|l| l.hour).unwrap_or(12.0);
            let mut last = first;
            let raw: Vec<f32> = picked
                .iter()
                .map(|l| {
                    last = l.hour.unwrap_or(last);
                    last
                })
                .collect();
            unwrap_hours(&raw)
        });
        Some(SkyPlan {
            laps: out,
            hours,
            field_lap: 1,
            front: 0.0,
            blend: None,
        })
    }

    /// The sky a lap opens in, and its hour: what the course loads with.
    pub fn first(&self) -> (Kind, Option<f32>) {
        (self.laps[0].kind, self.hours.as_ref().map(|h| crate::world::clock::wrap(h[0])))
    }

    /// The field's lap (1 to the race's laps).
    pub fn field_lap(&self) -> u32 {
        self.field_lap
    }

    /// One step: `karts` is each kart's progress, metres, and whether it is
    /// home; `length` the lap. A switch begun this step comes back.
    pub fn step(&mut self, karts: &[(f32, bool)], length: f32, clock: f32) -> Option<Switch> {
        if let Some(m) = median_running(karts) {
            self.front = self.front.max(m);
        }
        let n = self.laps.len() as u32;
        let lap = ((self.front / length.max(1.0)).floor().max(0.0) as u32 + 1).min(n);
        if lap <= self.field_lap {
            return None;
        }
        // Past more than one line in a step (never, but say): straight to
        // the latest lap, from the last one's sky.
        let from = self.laps[lap as usize - 2].kind;
        let to = &self.laps[lap as usize - 1];
        self.field_lap = lap;
        self.blend = Some(Blend {
            from,
            to: to.kind,
            start: clock,
            secs: to.blend_s,
        });
        let text = to.say.clone().unwrap_or_else(|| {
            let name = to.kind.name().to_uppercase();
            if lap == n {
                format!("FINAL LAP - {name}")
            } else {
                format!("LAP {lap} - {name}")
            }
        });
        Some(Switch {
            lap,
            from,
            to: to.kind,
            text,
            hour: self.hours.as_ref().map(|h| crate::world::clock::wrap(h[lap as usize - 1])),
        })
    }

    /// The two kinds the sky is between and how far through, 0 to 1.
    pub fn weather(&self, clock: f32) -> (Kind, Kind, f32) {
        match self.blend {
            Some(b) => (b.from, b.to, ((clock - b.start) / b.secs).clamp(0.0, 1.0)),
            None => (self.laps[0].kind, self.laps[0].kind, 1.0),
        }
    }

    /// The share of the dry road's grip now, blended as the sky is.
    pub fn grip(&self, clock: f32) -> f32 {
        let (a, b, t) = self.weather(clock);
        blend_grip(a, b, t)
    }

    /// The hour now, on the reference clock and unwrapped (it may pass 24).
    pub fn hour(&self, length: f32) -> Option<f32> {
        let h = self.hours.as_ref()?;
        Some(hour_at(h, self.front / length.max(1.0)))
    }

    /// The lap of the last switch and seconds since it began.
    pub fn since(&self, clock: f32) -> Option<(u32, f32)> {
        self.blend.map(|b| (self.field_lap, clock - b.start))
    }

    /// The sky lap `n` (from 1) is raced in.
    pub fn lap(&self, n: u32) -> Option<&Lap> {
        self.laps.get((n.max(1) - 1) as usize)
    }
}

/// The grip each kind of weather leaves the road, a share of the dry: wet
/// in rain and a thunderstorm (which rains as hard), slipperier in snow.
pub fn road_grip(k: Kind) -> f32 {
    match k {
        Kind::Rain | Kind::Thunder => 0.85,
        Kind::Snow => 0.72,
        _ => 1.0,
    }
}

/// The grip `t` of the way from `a`'s weather to `b`'s, eased as the sky
/// is (`Weather::sky`), so the road dries as the cloud clears.
pub fn blend_grip(a: Kind, b: Kind, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let e = t * t * (3.0 - 2.0 * t);
    road_grip(a) + (road_grip(b) - road_grip(a)) * e
}

/// The progress of the median kart of those still running, by place: the
/// middle one, or the one just ahead of the middle with an even count.
/// None once every kart is home.
pub fn median_running(karts: &[(f32, bool)]) -> Option<f32> {
    let mut run: Vec<f32> = karts.iter().filter(|k| !k.1).map(|k| k.0).collect();
    if run.is_empty() {
        return None;
    }
    run.sort_by(|a, b| b.total_cmp(a));
    Some(run[(run.len() - 1) / 2])
}

/// Hours made to never go down: one earlier than the last is the next day's.
pub fn unwrap_hours(raw: &[f32]) -> Vec<f32> {
    let mut out = Vec::with_capacity(raw.len());
    let mut day = 0.0;
    for (i, &h) in raw.iter().enumerate() {
        if i > 0 && h + day < out[i - 1] {
            day += 24.0;
        }
        out.push(h + day);
    }
    out
}

/// The hour `x` laps into the race: each lap's hour at its middle
/// (x = n - 0.5), straight between them, held before the first and after
/// the last.
pub fn hour_at(hours: &[f32], x: f32) -> f32 {
    let Some(&first) = hours.first() else { return 12.0 };
    let k = x - 0.5;
    if k <= 0.0 {
        return first;
    }
    let i = k.floor() as usize;
    if i + 1 >= hours.len() {
        return *hours.last().unwrap();
    }
    let f = k - i as f32;
    hours[i] + (hours[i + 1] - hours[i]) * f
}

#[cfg(test)]
mod tests {
    use super::*;

    fn course(text: &str) -> CoursePlan {
        serde_json::from_str(text).unwrap()
    }

    /// Only the weather is needed; the rest takes its default, and a key
    /// this build doesn't know is passed over.
    #[test]
    fn a_plan_reads_with_defaults() {
        let c = course(r#"{"world": "w", "laps": [{"weather": "fog", "hour": 6.0, "season": "autumn"}, {"weather": "rain", "later": 1}]}"#);
        assert!(c.check().is_ok());
        assert_eq!(c.season(), Some("autumn"));
        let p = SkyPlan::new(&c, 3).unwrap();
        assert_eq!(p.laps.len(), 3);
        assert_eq!(p.laps[0].kind, Kind::Fog);
        // The race's last lap is the plan's last.
        assert_eq!(p.laps[2].kind, Kind::Rain);
        assert_eq!(p.laps[1].blend_s, BLEND_S);
        // An hour missing carries the last one on.
        assert_eq!(p.hours.as_deref(), Some(&[6.0, 6.0, 6.0][..]));
        assert!(course(r#"{"world": "w", "laps": [{"weather": "drizzle"}]}"#).check().is_err());
        assert!(course(r#"{"world": "w", "laps": [{"weather": "sun", "hour": 25}]}"#).check().is_err());
        assert!(course(r#"{"world": "w", "laps": []}"#).check().is_err());
        let plan: CupPlan = serde_json::from_str(r#"{"name": "opal", "courses": [{"world": "a", "laps": [{"weather": "sun"}]}]}"#).unwrap();
        assert!(plan.course("a").is_some() && plan.course("b").is_none());
    }

    /// A plan shorter than the race holds its last lap's sky for the rest,
    /// and a longer one keeps its last for the race's last lap.
    #[test]
    fn plan_laps_fit_the_race() {
        let c = course(r#"{"world": "w", "laps": [{"weather": "sun"}, {"weather": "clouds"}, {"weather": "rain"}, {"weather": "thunder"}]}"#);
        let kinds = |n| SkyPlan::new(&c, n).unwrap().laps.iter().map(|l| l.kind).collect::<Vec<_>>();
        assert_eq!(kinds(2), vec![Kind::Sun, Kind::Thunder]);
        assert_eq!(kinds(3), vec![Kind::Sun, Kind::Clouds, Kind::Thunder]);
        assert_eq!(kinds(5), vec![Kind::Sun, Kind::Clouds, Kind::Rain, Kind::Thunder, Kind::Thunder]);
    }

    /// The median is of the karts still running: a wrecked kart is still
    /// running, a kart home is not, and with all home there is none.
    #[test]
    fn the_median_is_of_the_karts_running() {
        // Five running: the third.
        assert_eq!(median_running(&[(50.0, false), (10.0, false), (40.0, false), (20.0, false), (30.0, false)]), Some(30.0));
        // Four: the second, ahead of the middle.
        assert_eq!(median_running(&[(10.0, false), (20.0, false), (30.0, false), (40.0, false)]), Some(30.0));
        // The two home drop out.
        assert_eq!(median_running(&[(300.0, true), (300.0, true), (40.0, false), (20.0, false), (10.0, false)]), Some(20.0));
        assert_eq!(median_running(&[(300.0, true)]), None);
    }

    /// The switch comes when the median kart crosses the line, once a lap,
    /// and never again for the field falling back (the leaders home, or a
    /// wrecked kart put back).
    #[test]
    fn the_switch_follows_the_median_kart() {
        let c = course(r#"{"world": "w", "laps": [{"weather": "sun"}, {"weather": "rain", "say": "LAP 2 - RAIN"}, {"weather": "thunder"}]}"#);
        let mut p = SkyPlan::new(&c, 3).unwrap();
        let len = 100.0;
        // Two of five over the line: no switch.
        assert!(p.step(&[(105.0, false), (101.0, false), (99.0, false), (98.0, false), (97.0, false)], len, 10.0).is_none());
        // The third over: lap 2.
        let s = p.step(&[(110.0, false), (106.0, false), (100.5, false), (99.0, false), (98.0, false)], len, 11.0).unwrap();
        assert_eq!((s.lap, s.from, s.to, s.text.as_str()), (2, Kind::Sun, Kind::Rain, "LAP 2 - RAIN"));
        // The leaders home and the rest well back: the median drops, but
        // the field stays on lap 2 and nothing switches.
        assert!(p.step(&[(300.0, true), (300.0, true), (150.0, false), (120.0, false), (90.0, false)], len, 40.0).is_none());
        assert_eq!(p.field_lap(), 2);
        // A wrecked kart still counts: it is running.
        let s = p.step(&[(300.0, true), (300.0, true), (205.0, false), (201.0, false), (150.0, false)], len, 60.0).unwrap();
        assert_eq!((s.lap, s.text.as_str()), (3, "FINAL LAP - THUNDER"));
        assert!(p.step(&[(300.0, true); 5], len, 90.0).is_none());
    }

    /// Through a switch the grip and the sky move a little each step, with
    /// no jump at either end.
    #[test]
    fn the_blend_is_continuous() {
        let c = course(r#"{"world": "w", "laps": [{"weather": "sun"}, {"weather": "snow", "blend_s": 4}]}"#);
        let mut p = SkyPlan::new(&c, 2).unwrap();
        let mut last = p.grip(0.0);
        assert_eq!(last, 1.0);
        let mut switched = false;
        for i in 0..600 {
            let clock = i as f32 / 60.0;
            if i == 60 {
                switched = p.step(&[(150.0, false)], 100.0, clock).is_some();
            }
            let g = p.grip(clock);
            assert!((g - last).abs() < 0.01, "grip jumped {last} -> {g} at {clock}");
            last = g;
        }
        assert!(switched);
        assert!((last - road_grip(Kind::Snow)).abs() < 1e-6);
        // The ease is the sky's own: halfway through, halfway between.
        assert!((blend_grip(Kind::Sun, Kind::Snow, 0.5) - 0.86).abs() < 1e-5);
    }

    /// Every shipped plan reads, belongs to a cup, and names only courses
    /// of that cup and weather their worlds get.
    #[test]
    fn the_shipped_plans_fit_their_worlds() {
        let root = crate::library::data_root();
        let cups = crate::cup::load_all(&root);
        let dir = root.join("library").join("cup_plans");
        let mut seen = 0;
        for e in std::fs::read_dir(&dir).expect("library/cup_plans").flatten() {
            let name = e.path().file_stem().unwrap().to_string_lossy().to_string();
            let plan = CupPlan::load(&root, &name).unwrap_or_else(|| panic!("{name}: does not read"));
            assert_eq!(plan.name, name);
            let cup = cups.iter().find(|c| c.name == name).unwrap_or_else(|| panic!("{name}: no such cup"));
            for c in &plan.courses {
                assert!(cup.courses.contains(&c.world), "{name}: {} is not one of its courses", c.world);
                let text = std::fs::read_to_string(root.join("worlds").join(&c.world).join("world.json")).unwrap();
                let w: serde_json::Value = serde_json::from_str(&text).unwrap();
                for l in &c.laps {
                    assert!(w["weather"].get(&l.weather).is_some(), "{name}: {} never gets {}", c.world, l.weather);
                    if let Some(s) = &l.season {
                        let seasons = w["seasons"].as_array().map(|a| a.iter().any(|x| x == s.as_str())).unwrap_or(true);
                        assert!(seasons, "{name}: {} has no {s}", c.world);
                    }
                }
                seen += 1;
            }
        }
        assert!(seen > 0, "no plans found");
    }

    /// The hour moves with the field, never back and never in a jump, and
    /// runs on past midnight.
    #[test]
    fn the_hour_never_goes_back_or_jumps() {
        assert_eq!(unwrap_hours(&[22.0, 23.5, 1.0]), vec![22.0, 23.5, 25.0]);
        let c = course(r#"{"world": "w", "laps": [{"weather": "sun", "hour": 16.5}, {"weather": "clouds", "hour": 17.75}, {"weather": "rain", "hour": 21.0}]}"#);
        let mut p = SkyPlan::new(&c, 3).unwrap();
        let len = 100.0;
        assert_eq!(p.first().1, Some(16.5));
        let mut last = p.hour(len).unwrap();
        // The field going forward, then the leaders home and the median
        // falling back: the hour holds.
        let mut ahead = 0.0;
        for i in 0..400 {
            ahead += 1.0;
            let back = if i > 300 { 50.0 } else { 0.0 };
            p.step(&[(ahead + 5.0, i > 300), (ahead - back, false), (ahead - back - 5.0, false)], len, i as f32 * 0.1);
            let h = p.hour(len).unwrap();
            assert!(h >= last, "the hour went back: {last} -> {h}");
            assert!(h - last < 0.1, "the hour jumped: {last} -> {h}");
            last = h;
        }
        assert!((last - 21.0).abs() < 1e-4);
        assert_eq!(hour_at(&[16.5, 17.75, 21.0], 1.0), 16.5 + (17.75 - 16.5) * 0.5);
    }
}
