//! Hunting together: what a pack does about its quarry and its kill.
//!
//! roam.rs takes a pack across the land to where there is something to
//! hunt. From there on this runs it. Twice a second each pack looks at how
//! things stand (`State`) and plans over the small domain in `HUNT` with the
//! planner the arena's squads use (htn.rs); every step it deals the plan's
//! current step out to its members as parts (`Part`), which walk.rs carries
//! out in place of choosing for itself.
//!
//! | Step | What the members do |
//! |---|---|
//! | Stalk | walk round to places on an arc outside the distance the quarry runs at, the ends of the line out to its flanks |
//! | Rush | small prey: run it down, half of them at it and half at where it is going, and pounce (pounce.rs) |
//! | Bring down | big prey: hold a ring round it, two or three at a time going in to bite and out again, until it has taken enough (`Harried`) |
//! | Strip | a big carcass: some eat, spread along it, while the rest stand and lie about near it, and they change places, until it is bones |
//!
//! Big is an elk or up (`large`): a bison, a horse, the large dinosaurs.
//! Smaller prey is caught, carried off and eaten as before (carry.rs). A
//! hunter on its own is a pack of one: a tyrannosaur stalks and brings down
//! a triceratops by itself, but nothing takes on what it would need more
//! than `STRIKES_EACH` bites of its own to kill.

use super::carry::Hunter;
use super::crowd::Shape;
use super::movers::StepCtx;
use super::near::Nearby;
use super::walk::{hunt_sight, Critter, Mood};
use super::{carcass::Carcass, Creature, Look, Species};
use crate::htn::{Method, Runner, Step, Task};
use crate::models::Model;
use crate::physics::Body;
use crate::util::{wrap_angle, FxHashMap as HashMap};
use crate::variety::Morph;
use glam::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// Seconds between a pack's thoughts. Its members are placed every step.
const THINK_S: f32 = 0.5;
/// An animal this long from snout to rump, and at least this tall, metres,
/// is brought down by a pack and eaten where it falls: an elk, a horse and
/// up, not a deer or a zebra.
const LARGE_LONG_M: f32 = 2.5;
const LARGE_TALL_M: f32 = 1.2;
/// The most bites any one hunter will set out to give.
const STRIKES_EACH: f32 = 6.0;
/// How long a pack stays on one quarry, seconds: small, and big.
const CHASE_S: f32 = 25.0;
const HARRY_S: f32 = 80.0;
/// It leaves a quarry it gave up on alone this long.
const SPURN_S: f32 = 60.0;
/// It waits this long at most for everyone to get round to their places.
const STALK_S: f32 = 16.0;
/// This share of them in place will do.
const PLACED: f32 = 0.65;
/// Seconds without a bite before a harried animal is itself again.
const HEAL_S: f32 = 90.0;
/// A pack further than this from its carcass has left it, metres.
const LEFT_M: f32 = 70.0;
/// Seconds a bout of eating lasts, and a rest beside the carcass.
const BOUT_S: [f32; 2] = [28.0, 55.0];
const LOITER_S: [f32; 2] = [25.0, 65.0];
/// A pack driven off a kill stays away this long.
const DRIVEN_S: f32 = 40.0;

/// How big a body is, near enough: its box as long as it really is.
pub fn bulk(m: &Model, scale: f32) -> f32 {
    long(m) * m.height * m.half_w * 2.0 * scale * scale * scale
}

fn long(m: &Model) -> f32 {
    m.reach[1] - m.reach[0]
}

/// Whether an animal of this model is brought down and stripped where it
/// falls rather than carried off.
pub fn large(m: &Model, scale: f32) -> bool {
    long(m) * scale >= LARGE_LONG_M && m.height * scale >= LARGE_TALL_M
}

/// Bites it takes a hunter of bulk `by` to bring down prey of bulk `prey`:
/// two or three for its own size, eight or so for an elk under wolves.
fn strikes(prey: f32, by: f32) -> f32 {
    (1.0 + 2.2 * (prey / by.max(1e-3)).powf(0.6)).clamp(2.0, 16.0)
}

/// What a member of a pack has been told to do (`Hunter::part`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Job {
    /// Get to `to`, then stand and watch `face`.
    Stalk,
    /// Run down `at`, which will be about `to`.
    Rush,
    /// In to bite `at`, the nearest of which is at `to`.
    Strike,
    /// Stand at `to` and eat what is at `face`.
    Eat,
    /// Stay about `to`, at its ease.
    Loiter,
}

#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub job: Job,
    pub to: Vec3,
    pub face: Vec3,
    /// The quarry or the carcass.
    pub at: Option<hecs::Entity>,
    /// How near `to` its feet have to come to bite.
    pub reach: f32,
    /// How fast it goes there, 0 its walk to 1 its run.
    pub pace: f32,
}

/// Prey being brought down: how much it has taken, and whether it has been
/// brought to bay.
pub struct Harried {
    /// 0 unhurt to 1 down.
    pub wounds: f32,
    /// Standing at bay, turned toward here.
    pub bay: Option<Vec3>,
    /// When it was last bitten.
    pub last: f32,
}

/// How things stand with a pack.
#[derive(Clone, Default, Debug)]
struct State {
    /// A big carcass near with meat on it.
    carcass: bool,
    quarry: bool,
    big: bool,
    /// The quarry is running, or somebody is nearly on it.
    aware: bool,
    /// Enough of them are where they should be round it.
    placed: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Do {
    Stalk,
    Rush,
    BringDown,
    Strip,
}

const STRIP: Task<State, Do> = Task::Do(Step {
    act: Do::Strip,
    when: |s| s.carcass,
    then: |s| s.carcass = false,
    done: |s| !s.carcass,
});

const STALK: Task<State, Do> = Task::Do(Step {
    act: Do::Stalk,
    when: |s| s.quarry,
    then: |s| s.placed = true,
    done: |s| s.placed || s.aware,
});

/// What a pack can be about, best first: eat what is down, bring down
/// something big, run down something small.
static HUNT: Task<State, Do> = Task::Any(&[
    Method { name: "strip", when: |s| s.carcass, tasks: &[STRIP] },
    Method {
        name: "bring down",
        when: |s| s.quarry && s.big,
        tasks: &[
            STALK,
            Task::Do(Step {
                act: Do::BringDown,
                when: |s| s.quarry && s.big,
                then: |s| {
                    s.quarry = false;
                    s.carcass = true;
                },
                done: |s| !s.quarry,
            }),
            STRIP,
        ],
    },
    Method {
        name: "run down",
        when: |s| s.quarry && !s.big,
        tasks: &[
            STALK,
            Task::Do(Step {
                act: Do::Rush,
                when: |s| s.quarry && !s.big,
                then: |s| s.quarry = false,
                done: |s| !s.quarry,
            }),
        ],
    },
]);

/// Whose turn it is at a carcass.
#[derive(Clone, Copy)]
struct Turn {
    eating: bool,
    until: f32,
    /// Where round it: the angle, and how far out for one that waits.
    round: f32,
    out: f32,
}

#[derive(Default)]
struct Pack {
    run: Runner<State, Do>,
    act: Option<Do>,
    /// When the step it is on began.
    since: f32,
    quarry: Option<hecs::Entity>,
    /// When it took that quarry up.
    after: f32,
    carcass: Option<hecs::Entity>,
    spurned: Vec<(hecs::Entity, f32)>,
    /// Kept off a carcass by something bigger until then.
    driven: f32,
    turns: HashMap<hecs::Entity, Turn>,
    /// Who is going in to bite, and since when.
    in_now: Vec<(hecs::Entity, f32)>,
    seen: bool,
    rng: u32,
}

impl Pack {
    fn roll(&mut self, r: [f32; 2]) -> f32 {
        // A plain generator of its own: a pack's rolls don't disturb any
        // animal's.
        self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
        r[0] + (r[1] - r[0]) * ((self.rng >> 8) & 0xffff) as f32 / 65535.0
    }

    fn drop_quarry(&mut self, now: f32) {
        if let Some(q) = self.quarry.take() {
            self.spurned.push((q, now + SPURN_S));
        }
        self.in_now.clear();
    }
}

/// Every pack's hunt, by its group (herd.rs `Kin`; a hunter with none is a
/// pack of its own).
#[derive(Default)]
pub struct Packs {
    packs: HashMap<(bool, u32), Pack>,
    since: f32,
}

impl Packs {
}

/// One hunter, as its pack counts on it.
#[derive(Clone, Copy)]
struct Member {
    e: hecs::Entity,
    pos: Vec3,
    species: usize,
    hungry: bool,
    /// Free to be given a part: not running for its life, not carrying
    /// something, not in the middle of a small meal of its own.
    free: bool,
    /// Ready to go in again.
    ready: bool,
    height: f32,
    half_w: f32,
    long: f32,
    snout: f32,
    bulk: f32,
}

/// The quarry as it stands this step.
#[derive(Clone, Copy)]
struct Quarry {
    e: hecs::Entity,
    pos: Vec3,
    vel: Vec3,
    yaw: f32,
    long: f32,
    big: bool,
    bulk: f32,
    fleeing: bool,
    shape: Shape,
    /// How far off it runs from this pack.
    wary: f32,
    wounds: f32,
}

fn flat(v: Vec3) -> f32 {
    Vec2::new(v.x, v.z).length()
}

fn dir(a: f32) -> Vec3 {
    Vec3::new(a.sin(), 0.0, a.cos())
}

fn log(clock: f32, who: &str, note: std::fmt::Arguments) {
    if lur_base::knob::VG_ROAM_LOG.is_set() {
        eprintln!("pack {clock:.0} {who}: {note}");
    }
}

fn quarry_of(world: &hecs::World, species: &[Species], models: &[Model], by: usize, e: hecs::Entity) -> Option<Quarry> {
    let ent = world.entity(e).ok()?;
    if ent.has::<Carcass>() || ent.has::<super::carry::Carried>() {
        return None;
    }
    let look = ent.get::<&Look>()?;
    let sp = species.get(ent.get::<&Creature>()?.species)?;
    let m = models.get(look.model)?;
    let scale = ent.get::<&Morph>().map_or(1.0, |m| m.scale);
    let (crit, body) = (ent.get::<&Critter>(), ent.get::<&Body>());
    let vel = body.as_ref().map_or(Vec3::ZERO, |b| b.vel).with_y(0.0);
    let half_w = body.as_ref().map_or(m.half_w, |b| b.half_w);
    let runs = sp.flees.contains(&by);
    Some(Quarry {
        e,
        pos: look.pos,
        vel,
        yaw: look.yaw,
        long: long(m) * scale,
        // Only a walker is brought to bay.
        big: crit.is_some() && body.is_some() && large(m, scale),
        bulk: bulk(m, scale),
        fleeing: crit.as_ref().is_some_and(|c| c.mood == Mood::Flee),
        shape: Shape::of(look.pos, look.yaw, half_w, m.height, m.reach, scale),
        wary: sp.beh.wary * if runs { 1.1 } else { 0.55 },
        wounds: ent.get::<&Harried>().map_or(0.0, |h| h.wounds),
    })
}

/// Run every pack: think, on the clock, and hand out the parts.
pub fn update(packs: &mut Packs, cx: &mut StepCtx) {
    let (species, models, near, now, dt) = (cx.species, cx.models, cx.near, cx.now, cx.dt);
    let world = &mut *cx.world;
    packs.since += dt;
    let think = packs.since >= THINK_S;
    if think {
        packs.since = 0.0;
    }
    let mut groups: std::collections::BTreeMap<(bool, u32), Vec<Member>> = Default::default();
    for (e, kin, crit, look, body, hunter, c, morph) in world
        .query::<(hecs::Entity, Option<&super::herd::Kin>, &Critter, &Look, &Body, &Hunter, &Creature, Option<&Morph>)>()
        .without::<(&super::zoo::Kept, &super::display::Show)>()
        .iter()
    {
        let Some(m) = models.get(look.model) else { continue };
        let scale = morph.map_or(1.0, |m| m.scale);
        let own_meal = matches!(crit.mood, Mood::Feed) || crit.mood == Mood::Eat && hunter.part.is_none();
        groups.entry(kin.map_or((false, e.id()), |k| (true, k.group))).or_default().push(Member {
            e,
            pos: look.pos,
            species: c.species,
            hungry: hunter.fed <= 0.0,
            free: crit.mood != Mood::Flee && !own_meal,
            ready: hunter.rest <= 0.0 && hunter.spring.is_none(),
            height: body.height,
            half_w: body.half_w,
            long: long(m) * scale,
            snout: -m.reach[0] * scale,
            bulk: bulk(m, scale),
        });
    }
    packs.packs.values_mut().for_each(|p| p.seen = false);
    let mut parts: Vec<(hecs::Entity, Option<Part>)> = Vec::new();
    let mut bays: Vec<(hecs::Entity, Option<Vec3>)> = Vec::new();
    let mut found = Vec::new();
    for (key, members) in &groups {
        let p = packs.packs.entry(*key).or_insert_with(|| Pack { rng: key.1.wrapping_mul(0x9e37_79b9) | 1, ..Pack::default() });
        p.seen = true;
        if think {
            let awake = {
                let beh = &species[members[0].species].beh;
                super::diel::drowsy_now(beh.period(), cx.hour, cx.sky.sheltering()) < super::diel::ABOUT
            };
            consider(p, key.1, members, world, species, models, near, &mut found, awake, now);
        }
        let from = parts.len();
        parts.extend(members.iter().map(|m| (m.e, None)));
        let Some(act) = p.act else { continue };
        let free: Vec<Member> = members.iter().filter(|m| m.free).copied().collect();
        if free.is_empty() {
            continue;
        }
        let mut told: Vec<(hecs::Entity, Part)> = Vec::new();
        let quarry = p.quarry.and_then(|q| quarry_of(world, species, models, members[0].species, q));
        match (act, quarry) {
            (Do::Stalk, Some(q)) => stalk(&free, &q, &mut told),
            (Do::Rush, Some(q)) => rush(&free, &q, &mut told),
            (Do::BringDown, Some(q)) => {
                let bay = bring_down(p, &free, &q, now, &mut told);
                bays.push((q.e, bay));
            }
            (Do::Strip, _) => strip(p, &free, world, models, now, &mut told),
            _ => {}
        }
        for (e, part) in told {
            if let Some(slot) = parts[from..].iter_mut().find(|x| x.0 == e) {
                slot.1 = Some(part);
            }
        }
    }
    packs.packs.retain(|_, p| p.seen);
    for (e, part) in parts {
        if let Ok(mut h) = world.get::<&mut Hunter>(e) {
            h.part = part;
        }
    }
    for (e, bay) in bays {
        let known = world.get::<&mut Harried>(e).map(|mut h| h.bay = bay).is_ok();
        if !known && bay.is_some() {
            let _ = world.insert_one(e, Harried { wounds: 0.0, bay, last: now });
        }
    }
    if think {
        let healed: Vec<hecs::Entity> = world.query::<(hecs::Entity, &mut Harried)>().iter().filter_map(|(e, h)| {
            // Nobody has pressed it lately: it stands at bay no longer.
            if now - h.last > 8.0 {
                h.bay = None;
            }
            (now - h.last > HEAL_S).then_some(e)
        }).collect();
        for e in healed {
            let _ = world.remove_one::<Harried>(e);
        }
    }
}

/// Look at how things stand and settle what to do.
#[allow(clippy::too_many_arguments)]
fn consider(p: &mut Pack, id: u32, members: &[Member], world: &hecs::World, species: &[Species], models: &[Model], near: &Nearby, found: &mut Vec<u32>, awake: bool, now: f32) {
    let n = members.len() as f32;
    let by = members[0].species;
    let sp = &species[by];
    let centre = members.iter().map(|m| m.pos).sum::<Vec3>() / n;
    let tall = members.iter().map(|m| m.height).fold(0.0, f32::max);
    // Several pairs of eyes, spread out, see further than one.
    let sight = hunt_sight(tall) * if n > 1.0 { 1.6 } else { 1.0 };
    let hungry = members.iter().filter(|m| m.hungry).count() as f32 * 2.0 > n;
    let who = || format!("{id:x} {}", sp.name);
    p.spurned.retain(|s| s.1 > now);

    // The kill they brought down, once it is a carcass.
    if let Some(q) = p.quarry {
        if world.get::<&Carcass>(q).is_ok_and(|c| c.big) {
            let at = world.get::<&Look>(q).map_or(String::new(), |l| format!(" at {:.1},{:.1},{:.1}", l.pos.x, l.pos.y, l.pos.z));
            log(now, &who(), format_args!("brought it down{at}"));
            p.quarry = None;
            p.in_now.clear();
            p.turns.clear();
            p.carcass = Some(q);
        } else {
            let seen = quarry_of(world, species, models, by, q);
            let long = if seen.is_some_and(|q| q.big) { HARRY_S } else { CHASE_S } + STALK_S;
            let away = seen.is_none_or(|q| members.iter().all(|m| flat(m.pos - q.pos) > sight * 2.0));
            if !hungry || away || now - p.after > long {
                p.drop_quarry(now);
            }
        }
    }
    // A big carcass: the one they are at while it has meat on it, or one
    // they come upon hungry.
    let there = |c: hecs::Entity| world.get::<&Carcass>(c).ok().filter(|c| c.meat > 0.0 && !c.bones).map(|c| c.at);
    if p.carcass.is_some_and(|c| there(c).is_none_or(|at| flat(at - centre) > LEFT_M)) {
        log(now, &who(), format_args!("done with the carcass"));
        p.carcass = None;
        p.turns.clear();
    }
    if p.carcass.is_none() && hungry && p.driven < now {
        let mut best = sight;
        for &(at, (cs, e, held)) in near.carcasses.near(centre, sight, found) {
            let d = flat(at - centre);
            if !held && d < best && sp.hunts.contains(&cs) && world.get::<&Carcass>(e).is_ok_and(|c| c.big) {
                best = d;
                p.carcass = Some(e);
            }
        }
        if p.carcass.is_some() {
            p.turns.clear();
            log(now, &who(), format_args!("found a carcass {best:.0} m off"));
        }
    }
    // Something of another kind as big as the lot of them wants it.
    if let Some(at) = p.carcass.and_then(there) {
        let mine: f32 = members.iter().map(|m| m.bulk).sum();
        let reach = 7.0 + tall;
        let rival = near.movers.near(at, reach, found).any(|&(q, (k, _, _))| {
            k.is_some_and(|k| k != by && flat(q - at) < reach && species[k].hunts.iter().any(|h| sp.hunts.contains(h)) && models.get(species[k].model).is_some_and(|m| bulk(m, 1.0) > mine))
        });
        if rival {
            log(now, &who(), format_args!("driven off the carcass"));
            p.driven = now + DRIVEN_S;
            p.carcass = None;
            p.turns.clear();
        }
    }
    if p.quarry.is_none() && p.carcass.is_none() && hungry && awake && members.iter().any(|m| m.free) {
        if let Some((q, big, need)) = pick(p, members, centre, sight, world, species, models, near, found) {
            p.quarry = Some(q);
            p.after = now;
            log(now, &who(), format_args!("{} of them after {} {}", members.len(), if big { "big" } else { "small" }, if big { format!("prey, {need:.0} bites") } else { "prey".into() }));
        }
    }

    let quarry = p.quarry.and_then(|q| quarry_of(world, species, models, by, q));
    let s = State {
        carcass: p.carcass.is_some(),
        quarry: quarry.is_some(),
        big: quarry.is_some_and(|q| q.big),
        aware: quarry.is_some_and(|q| q.fleeing || q.wounds > 0.0 || members.iter().any(|m| flat(m.pos - q.pos) < stand_off(m, &q) * 0.55)),
        placed: quarry.is_some_and(|q| p.act == Some(Do::Stalk) && (now - p.since > STALK_S || in_place(members, &q) >= PLACED)),
    };
    let was = p.act;
    p.act = p.run.tick(&HUNT, &s).map(|a| a.0);
    if p.act != was {
        p.since = now;
        if let Some(a) = p.act {
            log(now, &who(), format_args!("{a:?} ({})", p.run.names().join(", ")));
        }
    }
}

/// The quarry a pack settles on among what it can see: the nearest, with the
/// young, the old and, for a pack, the big worth going further for. With it
/// whether it is big, and the bites it would take.
#[allow(clippy::too_many_arguments)]
fn pick(p: &Pack, members: &[Member], centre: Vec3, sight: f32, world: &hecs::World, species: &[Species], models: &[Model], near: &Nearby, found: &mut Vec<u32>) -> Option<(hecs::Entity, bool, f32)> {
    use super::age::{Age, Stage};
    let by = members[0].species;
    let mine = members.iter().map(|m| m.bulk).sum::<f32>() / members.len() as f32;
    let mut best: Option<(f32, hecs::Entity, bool, f32)> = None;
    for &(at, (k, _, e)) in near.movers.near(centre, sight, found) {
        let d = flat(at - centre);
        if d > sight || !k.is_some_and(|k| species[by].hunts.contains(&k)) || p.spurned.iter().any(|s| s.0 == e) {
            continue;
        }
        let Some(q) = quarry_of(world, species, models, by, e) else { continue };
        let need = if q.big { strikes(q.bulk, mine) } else { 1.0 };
        if need > STRIKES_EACH * members.len() as f32 {
            continue;
        }
        let weak = world.get::<&Age>(e).map_or(0.0, |a| match a.stage {
            Stage::Juvenile => 6.0,
            Stage::Adult => 0.0,
            _ => 4.0,
        });
        // A big one feeds them all.
        let worth = if q.big && members.len() > 2 { 5.0 } else { 0.0 };
        let v = d - weak - worth - q.wounds * 20.0;
        if best.is_none_or(|b| v < b.0) {
            best = Some((v, e, q.big, need));
        }
    }
    best.map(|b| (b.1, b.2, b.3))
}

/// How far from the quarry a stalker waits: outside where it would run.
fn stand_off(m: &Member, q: &Quarry) -> f32 {
    q.wary.max((q.long + m.long) * 0.5 + 2.0)
}

/// Which way round the quarry each member should be, in order of where they
/// are already so that nobody crosses anybody: (its angle now, its place's).
fn spread(members: &[Member], q: &Quarry) -> Vec<(Member, f32, f32)> {
    let n = members.len();
    let middle = members.iter().map(|m| m.pos).sum::<Vec3>() / n as f32 - q.pos;
    let base = middle.x.atan2(middle.z);
    let mut v: Vec<(Member, f32)> = members
        .iter()
        .map(|m| {
            let d = m.pos - q.pos;
            (*m, wrap_angle(d.x.atan2(d.z) - base))
        })
        .collect();
    v.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.e.id().cmp(&b.0.e.id())));
    // Round most of the way for big prey, an arc across its front for small.
    let wide = if q.big { (n as f32 * 0.7).min(TAU * 0.85) } else { (n as f32 * 0.45).min(PI) };
    v.iter()
        .enumerate()
        .map(|(i, &(m, a))| {
            let k = if n > 1 { i as f32 / (n - 1) as f32 - 0.5 } else { 0.0 };
            (m, base + a, base + wide * k)
        })
        .collect()
}

fn in_place(members: &[Member], q: &Quarry) -> f32 {
    let ok = spread(members, q).iter().filter(|(m, now, want)| wrap_angle(want - now).abs() < 0.35 && flat(m.pos - q.pos) < stand_off(m, q) * 1.35).count();
    ok as f32 / members.len().max(1) as f32
}

/// Round to their places, keeping out of the distance it runs at.
fn stalk(free: &[Member], q: &Quarry, out: &mut Vec<(hecs::Entity, Part)>) {
    for (m, a, want) in spread(free, q) {
        let r = stand_off(&m, q) * 1.1;
        let left = wrap_angle(want - a);
        // Along the arc a little at a time, so the way round never cuts
        // across in front of it.
        let to = q.pos + dir(a + left.clamp(-0.6, 0.6)) * r;
        let far = left.abs() * r;
        out.push((m.e, Part { job: Job::Stalk, to, face: q.pos, at: Some(q.e), reach: 0.0, pace: (far / 30.0).clamp(0.08, 0.5) }));
    }
}

/// How many go after one small animal: more only get in each other's way.
const CHASERS: usize = 5;

/// Run it down: every other one heads it off.
fn rush(free: &[Member], q: &Quarry, out: &mut Vec<(hecs::Entity, Part)>) {
    let mut near: Vec<&Member> = free.iter().collect();
    near.sort_by(|a, b| flat(a.pos - q.pos).total_cmp(&flat(b.pos - q.pos)));
    for (i, m) in near.into_iter().take(CHASERS).enumerate() {
        let d = flat(m.pos - q.pos);
        let ahead = (d / 9.0).min(1.6) * if i % 2 == 1 { 1.8 } else { 0.7 };
        out.push((m.e, Part { job: Job::Rush, to: q.pos + q.vel * ahead, face: q.pos, at: Some(q.e), reach: 0.0, pace: 1.0 }));
    }
}

/// Hold a ring round it and send two or three in at a time. Returns where it
/// is turned toward if they have it at bay.
fn bring_down(p: &mut Pack, free: &[Member], q: &Quarry, now: f32, out: &mut Vec<(hecs::Entity, Part)>) -> Option<Vec3> {
    let n = free.len();
    let ahead = q.vel * 0.9;
    let ring = |m: &Member| (q.long + m.long) * 0.5 + 1.2;
    let nose = Vec3::new(-q.yaw.sin(), 0.0, -q.yaw.cos());
    p.in_now.retain(|(e, since)| now - since < 6.0 && free.iter().any(|m| m.e == *e && m.ready));
    let most = (n / 3 + 1).min(3).min(n);
    while p.in_now.len() < most {
        // The one with the shortest way in, from behind if it can.
        let next = free
            .iter()
            .filter(|m| m.ready && !p.in_now.iter().any(|i| i.0 == m.e))
            .min_by(|a, b| {
                let cost = |m: &Member| {
                    let d = m.pos - q.pos;
                    flat(d) + nose.dot(d.with_y(0.0).normalize_or_zero()).max(0.0) * q.long
                };
                cost(a).total_cmp(&cost(b))
            })
            .map(|m| m.e);
        let Some(e) = next else { break };
        p.in_now.push((e, now));
    }
    let striking = |e: hecs::Entity| p.in_now.iter().any(|i| i.0 == e);
    let turn = now * 0.12;
    let waiting: Vec<Member> = free.iter().filter(|m| !striking(m.e)).copied().collect();
    for (k, (m, a, _)) in spread_all(&waiting, q).into_iter().enumerate() {
        let want = turn + TAU * k as f32 / waiting.len().max(1) as f32;
        let r = ring(&m);
        let to = q.pos + ahead + dir(a + wrap_angle(want - a).clamp(-0.8, 0.8)) * r;
        // Running, they keep up with it; round one at bay they prowl.
        let pace = if q.vel.length() > 1.5 { 1.0 } else { (flat(to - m.pos) / 12.0).clamp(0.05, 0.6) };
        out.push((m.e, Part { job: Job::Stalk, to, face: q.pos, at: Some(q.e), reach: 0.0, pace }));
    }
    for m in free.iter().filter(|m| striking(m.e)) {
        let me = Vec2::new(m.pos.x, m.pos.z);
        let (s, _) = q.shape.nearest(&Shape { a: me, b: me, r: 0.0, y0: 0.0, y1: 1.0 });
        let to = Vec3::new(s.x, q.pos.y, s.y) + q.vel * (flat(m.pos - q.pos) / 14.0).min(0.8);
        out.push((m.e, Part { job: Job::Strike, to, face: to, at: Some(q.e), reach: q.shape.r + m.snout.max(m.half_w) + 0.35, pace: 1.0 }));
    }
    // At bay once they are round it, or once it is too hurt to run.
    let close = free.iter().filter(|m| flat(m.pos - q.pos) < ring(m) * 1.6).count();
    let held = close >= 3 && widest_gap(free, q) < PI * 1.2 || q.wounds > if n > 1 { 0.4 } else { 0.6 };
    let nearest = free.iter().filter(|m| striking(m.e)).chain(free.iter()).min_by(|a, b| flat(a.pos - q.pos).total_cmp(&flat(b.pos - q.pos)));
    nearest.filter(|_| held && close > 0).map(|m| m.pos)
}

/// Members in order round the quarry: (who, its angle, its place in turn).
fn spread_all(members: &[Member], q: &Quarry) -> Vec<(Member, f32, usize)> {
    let mut v: Vec<(Member, f32)> = members
        .iter()
        .map(|m| {
            let d = m.pos - q.pos;
            (*m, d.x.atan2(d.z).rem_euclid(TAU))
        })
        .collect();
    v.sort_by(|a, b| a.1.total_cmp(&b.1));
    v.into_iter().enumerate().map(|(i, (m, a))| (m, a, i)).collect()
}

/// The widest way out between them, radians.
fn widest_gap(members: &[Member], q: &Quarry) -> f32 {
    let v = spread_all(members, q);
    (0..v.len()).map(|i| (v[(i + 1) % v.len()].1 - v[i].1).rem_euclid(TAU)).fold(0.0, f32::max).max(if v.len() < 2 { TAU } else { 0.0 })
}

/// A big carcass: some of them along it eating, the rest about it waiting
/// their turn.
fn strip(p: &mut Pack, free: &[Member], world: &hecs::World, models: &[Model], now: f32, out: &mut Vec<(hecs::Entity, Part)>) {
    let Some(e) = p.carcass else { return };
    let Some((at, yaw, len, wide)) = lies(world, models, e) else { return };
    let (side, along) = (dir(yaw + PI * 0.5), dir(yaw));
    // A place on its edge at angle `a` round it, and the way out from there.
    let edge = |a: f32| {
        let v = along * (a.cos() * len) + side * (a.sin() * wide);
        let n = (along * (a.cos() / len.max(0.1)) + side * (a.sin() / wide.max(0.1))).normalize_or(side);
        (at + v, n)
    };
    let m0 = free.iter().map(|m| m.half_w).fold(0.0, f32::max);
    let round = PI * (len + wide);
    let places = ((round / (m0 * 2.6).max(0.35)) as usize).clamp(1, 24);
    let seats = places.min(free.len().div_ceil(2)).max(1);
    p.turns.retain(|k, _| free.iter().any(|m| m.e == *k));
    // Those whose bout is over leave it; those who have waited come in.
    for m in free {
        if p.turns.get(&m.e).is_some_and(|t| t.eating && t.until < now) {
            p.turns.remove(&m.e);
            let t = waits(p, m, at, len, now);
            p.turns.insert(m.e, t);
        }
    }
    let mut eating = p.turns.values().filter(|t| t.eating).count();
    // The biggest eat first.
    let mut order: Vec<&Member> = free.iter().collect();
    order.sort_by(|a, b| b.bulk.total_cmp(&a.bulk).then(a.e.id().cmp(&b.e.id())));
    for m in &order {
        let due = p.turns.get(&m.e).is_none_or(|t| !t.eating && t.until < now);
        if !due {
            continue;
        }
        if eating < seats {
            let taken: Vec<f32> = p.turns.values().filter(|t| t.eating).map(|t| t.round).collect();
            let spot = (0..places)
                .map(|k| TAU * (k as f32 + 0.5) / places as f32)
                .filter(|a| taken.iter().all(|t| wrap_angle(a - t).abs() > PI / places as f32))
                .min_by(|a, b| flat(edge(*a).0 - m.pos).total_cmp(&flat(edge(*b).0 - m.pos)));
            if let Some(round) = spot {
                let until = now + p.roll(BOUT_S);
                p.turns.insert(m.e, Turn { eating: true, until, round, out: 0.0 });
                eating += 1;
                continue;
            }
        }
        if !p.turns.contains_key(&m.e) {
            let t = waits(p, m, at, len, now);
            p.turns.insert(m.e, t);
        }
    }
    for m in free {
        let Some(t) = p.turns.get(&m.e) else { continue };
        let (q, n) = edge(t.round);
        let part = if t.eating {
            Part { job: Job::Eat, to: q + n * (m.snout * 0.8), face: q - n * 0.2, at: Some(e), reach: 0.0, pace: 0.15 }
        } else {
            Part { job: Job::Loiter, to: at + dir(t.round) * t.out, face: at, at: Some(e), reach: 0.0, pace: 0.0 }
        };
        out.push((m.e, part));
    }
}

/// A place to wait near a carcass at `at`, out from where the animal is now.
fn waits(p: &mut Pack, m: &Member, at: Vec3, len: f32, now: f32) -> Turn {
    let d = m.pos - at;
    let round = d.x.atan2(d.z) + p.roll([-0.9, 0.9]);
    let out = len + m.long * 0.6 + p.roll([1.0, 4.5]);
    Turn { eating: false, until: now + p.roll(LOITER_S), round, out }
}

/// How a big body lies: its middle, the way its length runs, and half its
/// length and breadth on the ground, metres. On its side it is as broad as
/// its trunk was deep.
pub fn lies(world: &hecs::World, models: &[Model], e: hecs::Entity) -> Option<(Vec3, f32, f32, f32)> {
    let c = world.get::<&Carcass>(e).ok()?;
    let look = world.get::<&Look>(e).ok()?;
    let m = models.get(look.model)?;
    let scale = world.get::<&Morph>(e).map_or(1.0, |m| m.scale);
    Some((c.at, look.yaw, long(m) * scale * 0.36, (m.half_w.max(m.height * 0.24)) * scale))
}

/// The bites given this step, (hunter, quarry): each hurts it and sets it
/// running, and the last one brings it down where it stands.
pub fn bitten(world: &mut hecs::World, species: &[Species], models: &[Model], bites: &[(hecs::Entity, hecs::Entity)], now: f32) {
    let size = |world: &hecs::World, e: hecs::Entity| {
        let look = world.get::<&Look>(e).ok()?;
        let m = models.get(look.model)?;
        Some((bulk(m, world.get::<&Morph>(e).map_or(1.0, |m| m.scale)), look.pos))
    };
    for &(hunter, prey) in bites {
        let (Some((by, from)), Some((its, at))) = (size(world, hunter), size(world, prey)) else { continue };
        if world.get::<&Critter>(prey).is_err() {
            continue;
        }
        if world.get::<&Harried>(prey).is_err() {
            let _ = world.insert_one(prey, Harried { wounds: 0.0, bay: None, last: now });
        }
        let down = {
            let Ok(mut h) = world.get::<&mut Harried>(prey) else { continue };
            h.wounds += 1.0 / strikes(its, by);
            h.last = now;
            log(now, "bite", format_args!("{:.2} of the way down", h.wounds));
            if h.bay.is_none() {
                if let Ok(mut c) = world.get::<&mut Critter>(prey) {
                    let away = at - from;
                    c.mood = Mood::Flee;
                    c.herded = false;
                    c.heading = away.x.atan2(away.z);
                    c.timer = 2.0;
                }
            }
            h.wounds > 0.999
        };
        if down {
            fell(world, species, models, prey, now);
        }
    }
}

/// A big animal goes down where it stands: a carcass that nothing carries.
fn fell(world: &mut hecs::World, species: &[Species], models: &[Model], e: hecs::Entity, now: f32) {
    let Ok((model, at)) = world.get::<&Look>(e).map(|l| (l.model, l.pos)) else { return };
    let Some(m) = models.get(model).filter(|m| m.rig.is_some()) else { return };
    super::movers::strip(world, e);
    let _ = world.remove_one::<Harried>(e);
    let _ = world.remove_one::<Hunter>(e);
    if !super::carcass::go_limp(world, e, models) {
        return;
    }
    // Over where it stands.
    if let (Some(rig), Ok(mut a)) = (m.rig.as_ref(), world.get::<&mut crate::anim::Anim>(e)) {
        if let Some(l) = a.limp.as_mut() {
            l.topple(rig, e.id() ^ 0x5add);
        }
    }
    let scale = world.get::<&Morph>(e).map_or(1.0, |m| m.scale);
    let bones = world.get::<&Creature>(e).is_ok_and(|c| species[c.species].ages.bones);
    let mut age = super::age::Age::fresh_kill(now);
    if !bones {
        age.bones_at = f32::MAX;
        age.until = now + super::age::CARCASS_S;
    }
    let _ = world.insert(e, (age, Carcass::of(m, scale, at)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::htn::plan;

    fn acts(s: &State) -> Vec<Do> {
        plan(&HUNT, s).map_or(vec![], |p| p.steps.iter().map(|d| d.act).collect())
    }

    #[test]
    fn a_pack_plans_the_hunt_through_to_the_meal() {
        let s = State { quarry: true, big: true, ..State::default() };
        assert_eq!(acts(&s), [Do::Stalk, Do::BringDown, Do::Strip]);
        assert_eq!(acts(&State { big: false, ..s.clone() }), [Do::Stalk, Do::Rush]);
        // It is running already: no stalking it now.
        assert_eq!(acts(&State { aware: true, big: false, ..s.clone() }), [Do::Rush]);
        // Meat on the ground comes before meat on the hoof.
        assert_eq!(acts(&State { carcass: true, ..s }), [Do::Strip]);
        assert!(acts(&State::default()).is_empty());
    }

    fn member(world: &mut hecs::World, at: Vec3) -> Member {
        Member { e: world.spawn(()), pos: at, species: 0, hungry: true, free: true, ready: true, height: 0.85, half_w: 0.25, long: 1.8, snout: 0.9, bulk: 0.7 }
    }

    fn elk(world: &mut hecs::World, vel: Vec3) -> Quarry {
        let (pos, long) = (Vec3::ZERO, 3.3);
        Quarry { e: world.spawn(()), pos, vel, yaw: 0.0, long, big: true, bulk: 3.7, fleeing: false, shape: Shape::of(pos, 0.0, 0.4, 1.4, [-long * 0.5, long * 0.5], 1.0), wary: 8.0, wounds: 0.0 }
    }

    #[test]
    fn stalkers_go_round_and_never_inside_where_it_would_run() {
        let mut w = hecs::World::new();
        let q = elk(&mut w, Vec3::ZERO);
        let mut pack: Vec<Member> = (0..5).map(|k| member(&mut w, Vec3::new(k as f32 - 2.0, 0.0, 14.0))).collect();
        for _ in 0..400 {
            let mut told = Vec::new();
            stalk(&pack, &q, &mut told);
            for (e, part) in told {
                let m = pack.iter_mut().find(|m| m.e == e).unwrap();
                let d = (part.to - m.pos).with_y(0.0);
                m.pos += d.clamp_length_max(0.15);
                assert!(flat(m.pos) > 7.0, "walked in to {:.1} m", flat(m.pos));
            }
        }
        assert_eq!(in_place(&pack, &q), 1.0);
        assert!(widest_gap(&pack, &q) < PI, "it could walk out through {:.1} rad", widest_gap(&pack, &q));
    }

    #[test]
    fn a_few_go_in_at_a_time_and_a_ringed_animal_stands_at_bay() {
        let mut w = hecs::World::new();
        let q = elk(&mut w, Vec3::ZERO);
        let pack: Vec<Member> = (0..6).map(|k| member(&mut w, dir(TAU * k as f32 / 6.0) * 4.0)).collect();
        let mut p = Pack::default();
        let mut told = Vec::new();
        let bay = bring_down(&mut p, &pack, &q, 0.0, &mut told);
        assert!(bay.is_some());
        assert_eq!(told.iter().filter(|t| t.1.job == Job::Strike).count(), 3);
        assert_eq!(told.len(), 6);
        // One wolf alone doesn't hold it.
        let mut told = Vec::new();
        assert!(bring_down(&mut Pack::default(), &pack[..1], &q, 0.0, &mut told).is_none());
    }

    #[test]
    fn an_elk_takes_a_pack_and_a_triceratops_a_tyrannosaur() {
        // Bulks of the four, from their models.
        let (wolf, elk, rex, trike) = (0.7, 3.7, 90.0, 50.0);
        assert!(strikes(elk, wolf) > STRIKES_EACH, "a lone wolf would take on an elk");
        assert!(strikes(elk, wolf) <= STRIKES_EACH * 2.0);
        assert!(strikes(trike, rex) <= STRIKES_EACH);
    }
}
