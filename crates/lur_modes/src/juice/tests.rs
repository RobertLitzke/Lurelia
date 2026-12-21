use super::*;

const DT: f32 = 1.0 / 60.0;

fn full() -> Mix {
    Settings::default().mix(Context::Race)
}

/// A race's juice with the real recipes.
fn racing() -> Juice {
    let (lib, errs) = crate::library::Library::load(&lur_world::library::data_root());
    assert!(errs.is_empty(), "{errs:?}");
    let mut j = Juice::default();
    j.use_library(&lib);
    j.enter(Context::Race);
    j
}

fn run(j: &mut Juice, feel: Feel, mix: &Mix, secs: f32) {
    for _ in 0..(secs / DT).round() as usize {
        j.step(feel, mix, DT);
    }
}

fn cam() -> Camera {
    Camera::looking(Vec3::ZERO, 0.0, 0.0)
}

const BLUE: Rival = Rival { name: "BLUE", ink: [0.1, 0.4, 0.8] };

/// One of every moment there is, by the game it belongs to. The directors'
/// own matches are what stop a new one being forgotten: each must answer it,
/// and then nothing would play its recipe here.
fn every(c: Context) -> Vec<Moment> {
    let at = Vec3::new(0.0, 0.0, 10.0);
    let hit = |head, armour| FightMoment::Hit { who: 1, at, damage: 30.0, head, armour };
    let fight = || {
        let mut v: Vec<Moment> = vec![Moment::Reset, hit(true, false).into()];
        v.extend([FightMoment::Kill(Kill { name: "BOLT".into(), streak: 1, ..Default::default() }), FightMoment::Hurt { share: 0.2, from: Some(at) }, FightMoment::Died, FightMoment::Blast { at, near: 1.0 }].map(Moment::from));
        v
    };
    match c {
        Context::Explore => Vec::new(),
        Context::Race => {
            use RaceMoment as M;
            let lap = |next, best| M::Lap { next, of: 3, time: "1:02.3".into(), best };
            let place = |from, to| M::Place { from, to, rival: BLUE };
            let mut v = vec![Moment::Reset];
            v.extend(
                [
                    M::Count(3),
                    M::Started(Start::Clean),
                    M::Started(Start::Rocket),
                    M::Started(Start::Bogged),
                    M::DriftTier(1),
                    M::DriftTier(2),
                    M::DriftTier(3),
                    M::DriftBoost(3),
                    M::Slipstream,
                    M::Slingshot,
                    M::Boost(crate::noises::Kick::Pad),
                    M::Boost(crate::noises::Kick::Item),
                    M::Boost(crate::noises::Kick::Landing),
                    place(4, 3),
                    place(3, 4),
                    place(2, 1),
                    M::Hit { rival: BLUE, at },
                    M::HitBy { rival: BLUE, at },
                    M::Slam { rival: BLUE, at, power: 1.0, mine: true },
                    M::Slam { rival: BLUE, at, power: 1.0, mine: false },
                    M::Slam { rival: BLUE, at, power: 0.0, mine: true },
                    M::Bowled { at },
                    M::RocketLock(BLUE),
                    M::ShieldUp,
                    M::ShieldTurned { at },
                    M::Repaired,
                    M::Mended,
                    M::Damaged { who: 1, rival: BLUE, at, vel: Vec3::X, points: 25.0 },
                    M::Crippled { rival: BLUE, at },
                    M::HullLow,
                    M::Wrecked { rival: BLUE, at },
                    M::WreckedBy { rival: Some(BLUE), at },
                    M::WreckedBy { rival: None, at },
                    M::Block,
                    M::BestSector,
                    lap(2, true),
                    lap(3, false),
                    M::Finish { place: 1, ordinal: "1ST".into(), time: "3:01.2".into() },
                    M::PhotoFinish { ordinal: "2ND".into(), rival: BLUE, margin: 0.04, ahead: false },
                    M::Record("COURSE RECORD"),
                    M::BackOnTrack,
                    M::Sky { text: "LAP 2 - RAIN".into(), kind: "rain", dark: false, last: false },
                    M::Sky { text: "FINAL LAP - THUNDER".into(), kind: "thunder", dark: false, last: true },
                    M::Sky { text: "LAP 2 - SNOW".into(), kind: "snow", dark: true, last: false },
                    M::Sky { text: "NIGHT FALLS".into(), kind: "clouds", dark: true, last: false },
                    M::Sky { text: "THE FOG LIFTS".into(), kind: "clouds", dark: false, last: false },
                    M::Danger { step: 0, metres: 240 },
                    M::Danger { step: 2, metres: 40 },
                    M::Saved,
                    M::Out { rival: BLUE, mine: false, ordinal: "8TH".into() },
                    M::Out { rival: BLUE, mine: true, ordinal: "7TH".into() },
                    M::FinalTwo { rival: BLUE, mine: true },
                    M::BountyOn { rival: BLUE, mine: false },
                    M::BountyOn { rival: BLUE, mine: true },
                    M::BountyPaid { rival: BLUE, mine: true },
                    M::BountyPaid { rival: BLUE, mine: false },
                    M::Float { secs: 2.2 },
                    M::Landed { air: 0.6, impact: 2.0, clean: true, trick: None },
                    M::Landed { air: 1.2, impact: 3.0, clean: true, trick: None },
                    M::Landed { air: 2.0, impact: 3.5, clean: true, trick: None },
                    M::Landed { air: 3.0, impact: 4.0, clean: true, trick: None },
                    M::Landed { air: 2.0, impact: 9.0, clean: false, trick: None },
                    M::Landed { air: 1.2, impact: 6.0, clean: false, trick: None },
                    M::Board(Reveal::Winner),
                    M::Board(Reveal::Row { place: 3, mine: true }),
                    M::Board(Reveal::Award { mine: false, n: 1 }),
                ]
                .map(Moment::from),
            );
            v
        }
        Context::Arena => {
            let mut v = fight();
            v.push(FightMoment::Kill(Kill { name: "BOLT".into(), streak: 3, revenge: true, ..Default::default() }).into());
            v.push(FightMoment::Kill(Kill { name: "BOLT".into(), at_once: 2, first_blood: true, range: 50.0, carrier: true, ..Default::default() }).into());
            v.push(FightMoment::Kill(Kill { name: "SLAG".into(), revenge: true, payback: true, ..Default::default() }).into());
            let flag = |captured| ArenaMoment::Flag { text: "CYAN SCORES".into(), ink: [0.5, 0.8, 0.9], captured };
            let over = |how| ArenaMoment::Over { how, struck: true };
            v.extend(
                [
                    ArenaMoment::Lead(true),
                    ArenaMoment::Lead(false),
                    ArenaMoment::MatchPoint("YOU".into()),
                    ArenaMoment::MinuteLeft,
                    flag(false),
                    flag(true),
                    over(Outcome::Won),
                    over(Outcome::Lost),
                    over(Outcome::Draw),
                    ArenaMoment::Intro { title: "PORCH".into(), rules: "DEATHMATCH, FIRST TO 15".into() },
                    ArenaMoment::Fight,
                    ArenaMoment::Run { name: "KILN".into(), run: 5 },
                    ArenaMoment::Relic { text: "KILN HAS THE RELIC".into(), sub: String::new(), ink: [1.0, 0.8, 0.3], worth: false },
                    ArenaMoment::Relic { text: "THE RELIC IS WORTH 2".into(), sub: "A SECOND".into(), ink: [1.0, 0.8, 0.3], worth: true },
                    ArenaMoment::SecondsLeft(30),
                    ArenaMoment::KilledBy { name: "SLAG".into(), sub: "NEMESIS   RAIL   40 HEALTH LEFT   YOU 1 - 3 SLAG".into(), nemesis: true },
                    ArenaMoment::Reveal(Reveal::Winner),
                    ArenaMoment::Reveal(Reveal::Row { place: 3, mine: true }),
                    ArenaMoment::Reveal(Reveal::Award { mine: false, n: 1 }),
                    ArenaMoment::Reveal(Reveal::Rival { turned: false }),
                    ArenaMoment::Reveal(Reveal::Rival { turned: true }),
                    ArenaMoment::Juggernaut { name: "KILN".into(), size: 1.16, grew: false, mine: false, ink: [0.9, 0.3, 0.5] },
                    ArenaMoment::Juggernaut { name: "KILN".into(), size: 1.24, grew: true, mine: true, ink: [0.9, 0.3, 0.5] },
                    ArenaMoment::Ladder { name: "YOU".into(), gun: "MINIGUN".into(), rung: 2, of: 11, mine: true, down: false, ink: [1.0; 3] },
                    ArenaMoment::Ladder { name: "YOU".into(), gun: "DIGGER".into(), rung: 11, of: 11, mine: true, down: false, ink: [1.0; 3] },
                    ArenaMoment::Ladder { name: "KILN".into(), gun: "DIGGER".into(), rung: 11, of: 11, mine: false, down: false, ink: [0.9, 0.3, 0.5] },
                    ArenaMoment::Ladder { name: "YOU".into(), gun: "SIDEARM".into(), rung: 9, of: 11, mine: true, down: true, ink: [1.0; 3] },
                ]
                .map(Moment::from),
            );
            v
        }
        Context::Zombies => {
            use ZombieMoment as M;
            let mut v = fight();
            v.extend(
                [
                    M::Horde { from: at, heard: true },
                    M::Horde { from: at, heard: false },
                    M::HordeBeaten,
                    M::AtOnce(4),
                    M::Saved("ROBIN".into()),
                    M::PartyDown { name: "ROBIN".into(), at },
                    M::Leg { leg: 1, of: 3, to: "HEMMERE".into(), condition: "Night" },
                    M::Refuge,
                    M::Finale(190),
                    M::HoldOut(30),
                    M::WayOut,
                    M::Over(true),
                    M::Over(false),
                ]
                .map(Moment::from),
            );
            v
        }
    }
}

/// Every recipe a director asks for is in the library, every one in the
/// library is asked for, and the parts are ones that can be played.
#[test]
fn the_directors_and_the_library_agree() {
    let j = racing();
    let mut out = Vec::new();
    for c in Context::ALL {
        for m in every(c) {
            j_director(c, |d| d.moment(&m, &mut out));
        }
    }
    let hit = |head, armour| Moment::from(FightMoment::Hit { who: 1, at: Vec3::Z, damage: 30.0, head, armour });
    j_director(Context::Arena, |d| d.moment(&hit(false, true), &mut out));
    j_director(Context::Arena, |d| d.moment(&hit(false, false), &mut out));
    j_director(Context::Arena, |d| {
        d.moment(&FightMoment::Hurt { share: 0.2, from: None }.into(), &mut out);
        d.feel(&Feel::default(), DT, &mut out);
    });
    j_director(Context::Race, |d| d.feel(&Feel { threat: Some((Vec3::Z, 0.5)), ..Feel::default() }, DT, &mut out));
    j_director(Context::Zombies, |d| {
        for _ in 0..120 {
            d.feel(&Feel { danger: 1.0, held: 2, ..Feel::default() }, DT, &mut out);
        }
        d.feel(&Feel::default(), DT, &mut out);
    });
    for p in &out {
        let d = j.defs.iter().find(|d| d.name == p.recipe).unwrap_or_else(|| panic!("no recipe called {}", p.recipe));
        assert_eq!(p.say.is_some(), d.say.is_some(), "{}: its words and how they are set must come together", p.recipe);
    }
    for d in j.defs.iter().filter_map(|d| d.say.as_ref().map(|s| (&d.name, &s.style))) {
        assert!(j.style(d.1).is_some(), "{}: no lettering called {:?}", d.0, d.1);
    }
    for s in &j.styles {
        assert!(j.defs.iter().any(|d| d.say.as_ref().is_some_and(|x| x.style == s.name)), "nothing is lettered in {}", s.name);
        let shade = |c: [u8; 3]| c.iter().map(|&v| v as u32).sum::<u32>();
        assert!(s.look.fill.iter().all(|&f| shade(f) > shade(s.look.outline) + 100), "{}: its letters don't stand out from their outline", s.name);
    }
    for d in &j.defs {
        assert!(out.iter().any(|p| p.recipe == d.name), "nothing plays {}", d.name);
        for s in [d.pop.as_ref().map(|x| x.secs), d.tint.as_ref().map(|x| x.secs), d.view.as_ref().map(|x| x.secs), d.rush.as_ref().map(|x| x.secs), d.mark.as_ref().map(|x| x.secs)]
            .into_iter()
            .flatten()
        {
            assert!(s > 0.05, "{}: a part too short to see", d.name);
        }
    }
}

fn j_director(c: Context, f: impl FnOnce(&mut dyn Director)) {
    f(director(c).as_mut());
}

/// With juice off nothing moves, colours or sounds, whatever is played.
#[test]
fn off_is_off() {
    let mut j = racing();
    let feel = Feel { speed: 40.0, boost: 1.0, shake: 1.0, draft: 1.0, hurt: 1.0, danger: 1.0, held: 3, safe: true, ..Feel::default() };
    // Even with the two extras asked for, a game's own switch wins.
    let off = Settings::off().with_extras();
    for i in 0..240 {
        let c = Context::ALL[i / 60];
        let mix = off.mix(c);
        if i % 60 == 0 {
            j.enter(c);
            j.take(every(c), &mix);
            assert!(j.numbers.is_empty() && !j.slowing() && j.pass(DT) == DT && j.loudness(&mix) == 1.0);
        }
        j.step(feel, &mix, DT);
        let mut c = cam();
        j.camera(&mut c, &mix, 0.5, DT * 0.5);
        assert_eq!((c.eye, c.fwd, c.up, c.fov_scale), (Vec3::ZERO, cam().fwd, Vec3::Y, 1.0));
        assert_eq!(j.screen(&c, &mix, 0.0), ScreenFx::default());
        let p = j.pops(&mix, 0.0);
        assert!(!p.reveal && (p.at(Slot::Place).scale, p.at(Slot::Place).slide, p.at(Slot::Place).ink[3]) == (1.0, 0.0, 0.0));
        assert_eq!(j.take_rumble(), 0.0);
    }
}

/// What the race used to say is still said with juice off, and a place
/// change, which it never said, is not.
#[test]
fn off_keeps_every_line_the_player_needs() {
    let off = Settings::off().mix(Context::Race);
    let needed = |m: RaceMoment| {
        let mut j = racing();
        j.take(vec![m.into()], &off);
        j.step(Feel::default(), &off, DT);
        let said = j.words.showing(off.announce).into_iter().flatten().next().map(String::from);
        said
    };
    assert_eq!(needed(RaceMoment::RocketLock(BLUE)).as_deref(), Some("BLUE ROCKET LOCKED ON YOU"));
    assert_eq!(needed(RaceMoment::Started(Start::Rocket)).as_deref(), Some("GO"));
    assert_eq!(needed(RaceMoment::Lap { next: 3, of: 3, time: "1:00.0".into(), best: false }).as_deref(), Some("FINAL LAP"));
    assert_eq!(needed(RaceMoment::HitBy { rival: BLUE, at: Vec3::ZERO }).as_deref(), Some("HIT BY BLUE"));
    assert_eq!(needed(RaceMoment::BackOnTrack).as_deref(), Some("BACK ON THE TRACK"));
    assert_eq!(needed(RaceMoment::Place { from: 3, to: 2, rival: BLUE }), None);
    // And with no recipes at all (a world with no library).
    let mut j = Juice::default();
    j.enter(Context::Race);
    j.take([RaceMoment::ShieldUp].map(Moment::from).to_vec(), &off);
    assert_eq!(j.words.showing(0.0)[1], Some("SHIELD UP"));
}

/// However much plays at once, the view stays within its limits.
#[test]
fn effects_do_not_add_up_without_end() {
    let mut j = racing();
    let mix = full();
    let hit = RaceMoment::HitBy { rival: BLUE, at: Vec3::Z };
    let mut plays: Vec<Moment> = (0..60).map(|_| hit.clone().into()).collect();
    plays.extend((0..60).map(|_| RaceMoment::DriftBoost(3).into()));
    j.take(plays.clone(), &mix);
    assert!(j.live.len() <= LIVE);
    for _ in 0..40 {
        j.step(Feel { shake: 5.0, ..Feel::default() }, &mix, DT);
        let mut c = cam();
        j.camera(&mut c, &mix, 1.0, 0.0);
        let turned = c.fwd.angle_between(cam().fwd).to_degrees();
        assert!(turned < 2.5, "the view turned {turned} degrees");
        assert!(c.fov_scale <= 1.0 + FOV_MOST[1] + 1e-4 && c.fov_scale >= 1.0 + FOV_MOST[0] - 1e-4, "fov {}", c.fov_scale);
        let s = j.screen(&c, &mix, 0.0);
        assert!(s.blur <= 1.0 && s.streaks <= 1.0 && s.fringe <= FRINGE_MOST && s.tint[3] <= TINT_MOST);
    }
}

/// The edges flash at most three times in any second, and what is held back
/// still comes.
#[test]
fn flashes_are_rationed() {
    let mut j = racing();
    let mix = full();
    let (mut starts, mut was) = (0, f32::MAX);
    for i in 0..60 {
        if i % 4 == 0 {
            j.take([RaceMoment::DriftTier(1)].map(Moment::from).to_vec(), &mix);
        }
        j.step(Feel::default(), &mix, DT);
        let age = j.flash.map_or(f32::MAX, |f| f.age);
        starts += u32::from(age < was);
        was = age;
    }
    assert!((2..=3).contains(&starts), "{starts} flashes in a second");
    let mut j = racing();
    j.take([RaceMoment::DriftTier(1)].map(Moment::from).to_vec(), &mix);
    j.step(Feel::default(), &mix, DT);
    j.take([RaceMoment::HitBy { rival: BLUE, at: Vec3::Z }].map(Moment::from).to_vec(), &mix);
    run(&mut j, Feel::default(), &mix, FLASH_GAP + DT * 2.0);
    assert!(j.flash.is_some_and(|f| f.alpha > 0.4), "the hit's flash was lost behind the drift's");
}

/// On foot the view is never turned: shots go where the player looks, so
/// the crosshair must stay on them.
#[test]
fn on_foot_the_aim_stays_true() {
    let mut j = racing();
    let mix = full();
    j.take([RaceMoment::HitBy { rival: BLUE, at: Vec3::Z }, RaceMoment::DriftBoost(3)].map(Moment::from).to_vec(), &mix);
    for _ in 0..30 {
        j.step(Feel { on_foot: true, speed: 9.0, shake: 1.0, ..Feel::default() }, &mix, DT);
        let mut c = cam();
        j.camera(&mut c, &mix, 1.0, 0.0);
        assert_eq!(c.fwd, cam().fwd);
        assert!((c.up - Vec3::Y).length() > 0.0, "the roll went too");
    }
}

/// A restart, and going to another way of playing, leave nothing up.
#[test]
fn a_new_go_starts_clean() {
    let mix = full();
    let clean = |j: &Juice| j.live.is_empty() && j.flash.is_none() && j.held.is_none() && j.words.showing(1.0) == [None, None] && j.rumble == 0.0;
    let mut j = racing();
    j.take([RaceMoment::Started(Start::Rocket), RaceMoment::RocketLock(BLUE)].map(Moment::from).to_vec(), &mix);
    j.step(Feel::default(), &mix, DT);
    assert!(!clean(&j));
    j.take(vec![Moment::Reset], &mix);
    assert!(clean(&j));
    j.take([RaceMoment::Started(Start::Rocket)].map(Moment::from).to_vec(), &mix);
    j.enter(Context::Explore);
    assert!(clean(&j));
}

/// A list nobody takes stays short, and never loses its reset.
#[test]
fn waiting_moments_keep_the_reset_and_the_latest() {
    let mut m = Moments::fresh();
    for i in 0..500 {
        m.push(RaceMoment::Count(i));
    }
    let got = m.take();
    assert!(got.len() <= 64 && got[0] == Moment::Reset && got.last() == Some(&RaceMoment::Count(499).into()));
    assert!(m.take().is_empty());
}

/// Flight is smooth: skimming the ground on a sprint, slowing down again and
/// pulling away set nothing off, and no effect jumps from one step to the next.
#[test]
fn flying_sets_nothing_off() {
    let mut j = fighting(Context::Explore);
    let mix = Settings::default().mix(Context::Explore);
    let (mut feel, mut was) = (Feel { speed: 14.0, ..Feel::default() }, None::<(f32, ScreenFx)>);
    for i in 0..900 {
        let sprint = (120..420).contains(&i);
        feel.speed += (if sprint { 32.0 } else { 14.0 } - feel.speed) * 0.02;
        feel.boost = f32::from(u8::from(sprint));
        feel.close = if i < 700 { smoothstep(12.0, 28.0, feel.speed) } else { 0.0 };
        j.step(feel, &mix, DT);
        assert!(j.live.is_empty() && j.flash.is_none() && j.held.is_none() && j.take_rumble() == 0.0 && j.words.showing(1.0) == [None, None]);
        let mut c = cam();
        j.camera(&mut c, &mix, 1.0, 0.0);
        let s = j.screen(&c, &mix, 0.0);
        assert!(c.fwd == cam().fwd && c.up == cam().up);
        if let Some((fov, old)) = was {
            assert!((c.fov_scale - fov).abs() < 0.02 && (s.blur - old.blur).abs() < 0.07 && (s.streaks - old.streaks).abs() < 0.05, "a jump at step {i}: {fov} to {}, {old:?} to {s:?}", c.fov_scale);
        }
        was = Some((c.fov_scale, s));
    }
}

/// A rocket's beats come faster as it closes, toward the side it is on.
#[test]
fn a_rocket_beats_faster_as_it_nears() {
    let beats = |near: f32| {
        let mut d = race::Race::default();
        let mut out = Vec::new();
        for _ in 0..240 {
            d.feel(&Feel { threat: Some((Vec3::Z, near)), ..Feel::default() }, DT, &mut out);
        }
        out.len()
    };
    assert!(beats(1.0) > beats(0.0) * 2 - 1, "{} against {}", beats(1.0), beats(0.0));
    // Looking north (-z): behind is down the screen, east to the right.
    assert!(lean(&cam(), Vec3::Z * 9.0)[1] > 0.99);
    assert!(lean(&cam(), Vec3::X * 9.0)[0] > 0.99);
}

/// A director in the arena or the zombie round, with the real recipes.
fn fighting(c: Context) -> Juice {
    let mut j = racing();
    j.enter(c);
    j
}

/// What a match used to say, and what the party must know, is still said
/// with juice off; medals and the rest of the praise are not.
#[test]
fn off_keeps_a_fights_needed_lines() {
    let said = |c: Context, m: Moment| {
        let off = Settings::off().mix(c);
        let mut j = fighting(c);
        j.take(vec![m], &off);
        j.step(Feel::default(), &off, DT);
        let said = j.words.showing(0.0).into_iter().flatten().next().map(String::from);
        said
    };
    let kill = || Moment::from(FightMoment::Kill(Kill { name: "BOLT".into(), streak: 1, ..Default::default() }));
    assert_eq!(said(Context::Arena, kill()).as_deref(), Some("KILLED BOLT"));
    assert_eq!(said(Context::Zombies, kill()), None, "an ordinary zombie was announced");
    assert_eq!(said(Context::Arena, ArenaMoment::Lead(true).into()), None);
    let z = |m: ZombieMoment| said(Context::Zombies, m.into());
    assert_eq!(z(ZombieMoment::Horde { from: Vec3::Z, heard: true }).as_deref(), Some("THEY HEARD YOU"));
    assert_eq!(z(ZombieMoment::PartyDown { name: "ROBIN".into(), at: Vec3::Z }).as_deref(), Some("ROBIN IS DOWN"));
    assert_eq!(z(ZombieMoment::WayOut).as_deref(), Some("THE WAY OUT IS OPEN"));
    assert_eq!(z(ZombieMoment::HordeBeaten), None);
}

/// Slow motion is only for a decided arena match or zombie round, only when
/// asked for, and lets go by itself.
#[test]
fn slow_motion_is_asked_for_and_ends() {
    let over = || vec![Moment::from(ArenaMoment::Over { how: Outcome::Won, struck: true })];
    let mut j = fighting(Context::Arena);
    j.take(over(), &Settings::default().mix(Context::Arena));
    assert!(!j.slowing(), "slow motion came on without being asked for");
    let asked = Settings::default().with_extras().mix(Context::Arena);
    // The clock ending it strikes no blow to slow down for.
    j.take(vec![ArenaMoment::Over { how: Outcome::Won, struck: false }.into()], &asked);
    assert!(!j.slowing());
    j.take(over(), &asked);
    assert!(j.slowing() && j.pops(&asked, 0.0).running_on);
    let (mut real, mut world) = (0.0f32, 0.0f32);
    while j.slowing() {
        world += j.pass(DT);
        real += DT;
        assert!(real < 5.0, "it never let go");
    }
    assert!(world < real * 0.5, "{world} s of the world in {real} s");
    assert_eq!(j.pass(DT), DT);
    let mut j = racing();
    let slow = j.defs.iter().position(|d| d.slow.is_some());
    j.start(slow, Play::of("arena_last_blow"), &Settings::default().with_extras().mix(Context::Race));
    assert!(!j.slowing(), "a race was slowed");
}

/// A fast gun's damage adds up in one number a target.
#[test]
fn damage_adds_up_by_target() {
    let mut j = fighting(Context::Arena);
    let mix = Settings::default().with_extras().mix(Context::Arena);
    for _ in 0..10 {
        let hit = |who| Moment::from(FightMoment::Hit { who, at: Vec3::Z, damage: 5.0, head: false, armour: false });
        j.take(vec![hit(1), hit(2)], &mix);
        j.step(Feel::default(), &mix, DT);
    }
    assert_eq!(j.numbers.iter().map(|n| (n.who, n.total)).collect::<Vec<_>>(), [(1, 50.0), (2, 50.0)]);
    run(&mut j, Feel::default(), &mix, NUMBER_S + 0.1);
    assert!(j.numbers.is_empty());
}

/// A race's hull numbers show without the extras, add up by kart, and ride
/// along with the kart that was hit.
#[test]
fn race_numbers_follow_the_kart() {
    let mut j = fighting(Context::Race);
    let mix = Settings::default().mix(Context::Race);
    assert!(mix.numbers);
    assert!(!Settings::default().mix(Context::Arena).numbers);
    let hit = |points| Moment::from(RaceMoment::Damaged { who: 2, rival: BLUE, at: Vec3::Z, vel: Vec3::new(0.0, 0.0, -30.0), points });
    j.take(vec![hit(1.0), hit(1.0), hit(25.0)], &mix);
    assert_eq!(j.numbers.iter().map(|n| (n.who, n.total, n.head)).collect::<Vec<_>>(), [(2, 27.0, true)]);
    assert_eq!(j.numbers[0].vel, Vec3::new(0.0, 0.0, -30.0));
}

/// Danger darkens the view quickly and lets go slowly; a hold closes in and
/// lets go at once.
#[test]
fn dread_comes_fast_and_goes_slowly() {
    let mix = full();
    let dark = |j: &Juice| j.screen(&cam(), &mix, 0.0).dark;
    let mut j = fighting(Context::Zombies);
    run(&mut j, Feel { danger: 1.0, ..Feel::default() }, &mix, 2.0);
    let up = dark(&j);
    assert!(up > 0.35, "only {up}");
    run(&mut j, Feel::default(), &mix, 1.0);
    assert!(dark(&j) > up * 0.5, "the dread was gone in a second");
    let mut j = fighting(Context::Zombies);
    run(&mut j, Feel { held: 3, on_foot: true, ..Feel::default() }, &mix, 1.0);
    let mut c = cam();
    j.camera(&mut c, &mix, 1.0, 0.0);
    assert!(dark(&j) > 0.4 && c.fwd == cam().fwd);
    run(&mut j, Feel { on_foot: true, ..Feel::default() }, &mix, 0.4);
    assert!(dark(&j) < 0.02);
}

/// What is in the player's hands stays where it was on the screen when the
/// view rolls and drops.
#[test]
fn a_held_gun_goes_with_the_view() {
    let plain = Camera::looking(Vec3::new(4.0, 2.0, 7.0), 0.7, -0.4);
    let mut moved = Camera::looking(plain.eye - Vec3::Y * 0.05, 0.7, -0.4);
    moved.up = Quat::from_axis_angle(moved.fwd, 0.04) * moved.up;
    let turned = moved.orientation() * plain.orientation().inverse();
    let held = plain.eye + plain.fwd * 0.5 + Vec3::new(0.2, -0.2, 0.1);
    let mut i = crate::models::Instance {
        pos_yaw: [held.x, held.y, held.z, 0.9],
        info: [0.0; 4],
        tint: [0.0; 4],
        rot: Quat::from_rotation_x(0.3).to_array(),
        shift: [0.0; 4],
        flesh: [[0.0; 4]; 3],
        glow: [0.0; 4],
        fade: [0.0; 4],
    };
    let seen = |c: &Camera, i: &crate::models::Instance, v: Vec3| {
        let r = Quat::from_rotation_y(i.pos_yaw[3]) * Quat::from_array(i.rot) * v;
        Mat4::look_to_rh(c.eye, c.fwd, c.up).transform_point3(Vec3::new(i.pos_yaw[0], i.pos_yaw[1], i.pos_yaw[2]) + r)
    };
    let parts = [Vec3::ZERO, Vec3::X * 0.3, Vec3::new(0.0, 0.1, -0.4)];
    let before = parts.map(|v| seen(&plain, &i, v));
    i.carry(plain.eye, turned, moved.eye);
    for (v, was) in parts.into_iter().zip(before) {
        assert!((seen(&moved, &i, v) - was).length() < 1e-4, "{v} moved on the screen");
    }
}

#[test]
fn every_context_has_a_row() {
    for c in Context::ALL {
        assert_eq!(super::way(c).context, c, "{c:?} has no row in WAYS");
    }
}

/// Which landings are lettered, and how: a hop is only felt, a clean one
/// celebrated bigger the longer it flew, a bad one small and plain or HARD
/// LANDING; and HANG TIME keeps quiet just after a lettered landing, so one
/// landing shows one line.
#[test]
fn which_landings_letter() {
    let said = |air: f32, impact: f32, clean: bool| {
        let p = race::landed(air, impact, clean, None);
        (p.recipe, p.say.map(|s| s.text))
    };
    assert_eq!(said(0.6, 2.0, true), ("race_touchdown", None));
    assert_eq!(said(0.8, 12.0, false), ("race_touchdown", None));
    assert_eq!(said(1.2, 2.0, true), ("race_landed", Some("1.2 S AIR".into())));
    assert_eq!(said(2.0, 3.0, true), ("race_landed_big", Some("BIG AIR".into())));
    assert_eq!(said(3.1, 3.0, true), ("race_landed_huge", Some("HUGE AIR".into())));
    assert_eq!(said(1.2, 6.0, false), ("race_landed_flat", Some("1.2 S AIR".into())));
    assert_eq!(said(2.0, 10.0, false), ("race_landed_hard", Some("HARD LANDING".into())));
    // Every landing thumps, the harder the bigger.
    assert!(race::landed(0.6, 2.0, true, None).noise.is_some());
    // An air trick is named a tier up, even off a short hop; never on a
    // landing that wasn't clean.
    let trick = |air: f32, clean: bool| {
        let p = race::landed(air, 2.0, clean, Some("BARREL ROLL"));
        (p.recipe, p.say.map(|s| s.text))
    };
    assert_eq!(trick(0.7, true), ("race_landed_big", Some("BARREL ROLL".into())));
    assert_eq!(trick(2.0, true), ("race_landed_huge", Some("BARREL ROLL".into())));
    assert_eq!(trick(1.2, false).1, Some("1.2 S AIR".into()));

    let mut j = racing();
    let mix = full();
    j.take(vec![Moment::Race(RaceMoment::Landed { air: 2.0, impact: 3.0, clean: true, trick: None }), Moment::Race(RaceMoment::Float { secs: 2.0 })], &mix);
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..240 {
        j.step(Feel::default(), &mix, DT);
        seen.extend(j.words.showing(1.0).into_iter().flatten().map(String::from));
    }
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), vec!["BIG AIR".to_string()], "one landing, one line");
}
