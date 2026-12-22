//! Snakes: the `slither`, `climb` and `swim` movements, one mover for the
//! three habits (`Habit` in locomotion.rs).
//!
//! A snake has no legs to swing and no physics body. What it has is a track
//! (`anim/spine.rs`): the mover leads the head and the body lies exactly where
//! the head has been. The head is led along a meander, so the curves of the
//! crawl stand still on the ground and the body slides through them.
//!
//! - ground: crawls, lies where it stopped with its curves still in it, or
//!   winds itself inward into a coil and later pours out over its own loops.
//!   A species that `warns` winds up fast, raises its neck in an S, buzzes
//!   its tail held upright, and strikes short if you come within reach.
//! - tree: crawls to a trunk, winds up round it, slides out along a branch
//!   until the front of it hangs off the end and sways, and lets go and
//!   falls, limp, when someone comes right underneath.
//! - water: swims at the surface with its head out, ducks under when
//!   startled, and hauls out on the bank to lie in the sun.
//!
//! How much a body meanders comes from how long it is for its girth, so a
//! slug and a millipede on this mover go straight.

use super::age::{Age, Stage};
use super::locomotion::Habit;
use super::plants::Flora;
use super::startle::{self, Nerve};
use super::terrain::{voxel_ground, water_voxel, Terrain};
use super::{Creature, Look, Species};
use crate::anim::spine::{self, Chain, Raise, Track};
use crate::anim::Anim;
use crate::models::Model;
use crate::world::noise::{hash32, Rng};
use glam::Vec3;
use std::f32::consts::{PI, TAU};

/// How far under the surface a swimming snake carries its backbone, in body
/// radii: the top of its back shows.
const AWASH: f32 = 0.35;
/// How far the crawl's heading swings either side of the way it is going,
/// radians, for a long thin body. A crawl drawn by turning the heading in a
/// sine is the curve a river's meanders and a snake's tracks both make.
const SWING: f32 = 0.95;
/// How steeply the backbone climbs or drops as it crosses a step: metres up
/// for each metre along.
const SLOPE: f32 = 1.4;
/// How far apart the kept places of a track are, in body radii.
const STEP: f32 = 0.5;
/// Seconds a strike takes to land, and to draw back.
const STRIKE: [f32; 2] = [0.10, 0.55];

/// A tree a snake can climb: trunk and crown.
#[derive(Clone, Copy, Debug)]
pub struct Tree {
    pub base: Vec3,
    pub trunk: f32,
    pub top: f32,
    pub crown: f32,
}

#[derive(Clone, Copy, Debug)]
pub enum Mode {
    /// Still on the ground: coiled, or stretched out if `coiled` is false.
    Rest { coiled: bool },
    /// Crawling over the ground on its heading.
    Crawl,
    /// On a trunk, `h` metres up on the side facing `angle`, bound for `to`
    /// metres where it will lie along a branch.
    Climb { tree: Tree, h: f32, angle: f32, to: f32, up: bool },
    /// Out along a branch of `tree` at height `h` facing `angle`, with the
    /// front of it hanging off the end.
    Drape { tree: Tree, h: f32, angle: f32 },
    /// Let go of the branch: falling, limp.
    Fall { vy: f32 },
    /// At the surface of a river, lake or the sea. `dive` counts down while
    /// it keeps its head under.
    Swim { dive: f32 },
}

pub struct Serpent {
    pub habit: Habit,
    pub chain: Chain,
    /// Where the head has been.
    pub track: Track,
    /// The joints as they lie, head first: on the track, loops stacked and
    /// the neck raised.
    pub pts: Vec<Vec3>,
    pub mode: Mode,
    /// The heading it wants.
    pub heading: f32,
    /// The way it is going, which swings round to `heading`.
    pub face: f32,
    /// The way the head points along the track this instant.
    dir: f32,
    pub timer: f32,
    /// How far through its meander it is, radians.
    swing: f32,
    /// The speed it has got up to, metres a second.
    speed: f32,
    /// How far out along a branch the head is, metres.
    out: f32,
    /// 0 stretched out, 1 wound up in a coil.
    pub coiled: f32,
    /// 0 quiet, 1 the tail buzzing hard.
    pub rattle: f32,
    /// Alarm built up from the player pressing on it (creatures/startle.rs).
    pub alarm: f32,
    /// 0 not bothered, 1 head up and watching the player.
    pub watch: f32,
    /// Seconds since it last struck.
    struck: f32,
    /// The neck as it is held now, on its way to how it is wanted.
    neck: Raise,
    /// How far the face is kept to the way it is going, 0 to 1.
    keen: f32,
    /// Seconds in this skin, for sways and buzzes.
    pub t: f32,
    pub rng: Rng,
    /// Which way it last turned aside, so it follows a wall rather than
    /// dithering at it; also the way round it coils and climbs.
    pub side: f32,
    /// Which place on the track is next to be let down onto the ground.
    check: usize,
}

impl Serpent {
    fn new(habit: Habit, chain: Chain, track: Track, mode: Mode, heading: f32, seed: u32) -> Self {
        let mut rng = Rng::walker(seed | 1);
        let side = if seed & 1 == 0 { 1.0 } else { -1.0 };
        let coiled = matches!(mode, Mode::Rest { coiled: true }) as u32 as f32;
        Serpent {
            habit,
            chain,
            track,
            pts: Vec::new(),
            mode,
            heading,
            face: heading,
            dir: heading,
            timer: 1.0 + rng.unit() * 4.0,
            swing: rng.unit() * TAU,
            speed: 0.0,
            out: 0.0,
            coiled,
            rattle: 0.0,
            alarm: 0.0,
            watch: 0.0,
            struck: 100.0,
            neck: Raise { heading, ..Raise::default() },
            keen: 0.0,
            t: rng.unit() * 10.0,
            rng,
            side,
            check: 0,
        }
    }

    /// Lying still, coiled or stretched out: free for a display.
    pub fn resting(&self) -> bool {
        matches!(self.mode, Mode::Rest { .. })
    }

    pub fn in_tree(&self) -> bool {
        matches!(self.mode, Mode::Climb { .. } | Mode::Drape { .. })
    }

    /// What it is doing, for the headless stats.
    pub fn doing(&self) -> &'static str {
        match self.mode {
            Mode::Rest { coiled: true } if self.coiled < 1.0 => "coiling",
            Mode::Rest { coiled: true } => "coiled",
            Mode::Rest { .. } => "basking",
            Mode::Crawl => "crawling",
            Mode::Climb { .. } => "climbing",
            Mode::Drape { .. } => "draped",
            Mode::Fall { .. } => "falling",
            Mode::Swim { .. } => "swimming",
        }
    }

    /// Turn the head toward `want` no tighter than the body bends in `ds`
    /// metres, and take it that far on. Returns where it is over the ground.
    fn steer(&mut self, want: f32, ds: f32, r: f32) -> Vec3 {
        let most = ds / (1.6 * r);
        self.dir += crate::util::wrap_angle(want - self.dir).clamp(-most, most);
        self.track.head() + Vec3::new(self.dir.sin(), 0.0, self.dir.cos()) * ds
    }

    /// How far a strike is thrown, 0 to 1.
    fn thrown(&self) -> f32 {
        let [out, back] = STRIKE;
        if self.struck < out {
            self.struck / out
        } else {
            (1.0 - (self.struck - out) / back).clamp(0.0, 1.0).powi(2)
        }
    }
}

/// The radius of a serpent's body in metres at its middle: its backbone lies
/// that far over the ground.
pub fn radius(rig: &crate::anim::Rig, vox: f32) -> f32 {
    (rig.bones[rig.bones.len() / 2].joint.y * vox).max(0.004)
}

/// How far a body meanders, 0 to 1: long thin ones do, a slug does not.
fn meander(len: f32, r: f32) -> f32 {
    ((len / r - 16.0) / 12.0).clamp(0.0, 1.0)
}

/// A tree worth climbing within `rmax` of `at`: tall enough to hold a snake
/// and with a crown to lie in.
fn pick_tree(flora: &Flora, at: Vec3, rmin: f32, rmax: f32, away: Option<Vec3>, rng: &mut Rng) -> Option<Tree> {
    let mut best: Option<(f32, Tree)> = None;
    for p in flora.near(at.x, at.z, rmax, None) {
        if p.trunk < 0.1 || p.height < 3.0 || p.crown < 0.6 {
            continue;
        }
        let d = Vec3::new(p.pos.x - at.x, 0.0, p.pos.z - at.z);
        if d.length() < rmin {
            continue;
        }
        let lean = away.map_or(0.0, |w| d.normalize_or_zero().dot(w) * 2.0);
        let score = lean + rng.unit();
        if best.is_none_or(|b| score > b.0) {
            best = Some((
                score,
                Tree {
                    base: p.pos,
                    trunk: p.trunk,
                    top: p.height,
                    crown: p.crown,
                },
            ));
        }
    }
    best.map(|b| b.1)
}

/// Where the head sits on a trunk `h` metres up, on the side facing `angle`.
fn on_trunk(tree: &Tree, h: f32, angle: f32, body: f32) -> Vec3 {
    let r = tree.trunk * (1.0 - 0.3 * (h / tree.top.max(1.0)).min(1.0)) + 0.02 + body;
    tree.base + Vec3::new(angle.sin() * r, h, angle.cos() * r)
}

/// How far out along the branch a draped snake's body lies before it hangs.
fn reach(tree: &Tree) -> f32 {
    (tree.crown * 0.3).clamp(tree.trunk + 0.1, tree.crown.max(0.3))
}

/// Where the head is `s` metres out along the branch from the trunk: along it
/// to where it ends, then over the end in a hook until it hangs `fall` more.
fn on_branch(tree: &Tree, h: f32, angle: f32, r: f32, s: f32, fall: f32) -> Vec3 {
    let out = Vec3::new(angle.sin(), 0.0, angle.cos());
    let from = on_trunk(tree, h, angle, r);
    let along = (reach(tree) - Vec3::new(from.x - tree.base.x, 0.0, from.z - tree.base.z).length()).max(0.1);
    let at = from + out * s.min(along);
    if s <= along {
        return at;
    }
    // The heading turns from level to near straight down over the first half
    // of the hanging part: the arc of a circle, then its tangent.
    let (over, bend, most) = (s - along, fall * 0.5, 1.3f32);
    let rad = bend / most;
    let a = (over / rad).min(most);
    let rest = (over - bend).max(0.0);
    at + out * (rad * a.sin() + rest * a.cos()) - Vec3::Y * (rad * (1.0 - a.cos()) + rest * a.sin())
}

/// How far out the head of a snake that has settled on its branch is.
fn hung(tree: &Tree, h: f32, angle: f32, r: f32, fall: f32) -> f32 {
    let from = on_trunk(tree, h, angle, r);
    (reach(tree) - Vec3::new(from.x - tree.base.x, 0.0, from.z - tree.base.z).length()).max(0.1) + fall
}

/// The track of a snake that has been on its branch a while: hanging, back
/// along the branch, and wound down the trunk.
pub fn draped(tree: &Tree, h: f32, angle: f32, r: f32, len: f32, side: f32) -> Track {
    let step = r * STEP;
    let (mut pts, mut s) = (Vec::new(), hung(tree, h, angle, r, len * HANG));
    while s > 0.0 {
        pts.push(on_branch(tree, h, angle, r, s, len * HANG));
        s -= step;
    }
    let (mut h, mut a) = (h, angle);
    while h > 0.0 && (pts.len() as f32) * step < len * 1.2 {
        pts.push(on_trunk(tree, h, a, r));
        h -= step * WIND.sin();
        a -= side * step * WIND.cos() / (tree.trunk + r);
    }
    Track::along(pts)
}

/// How much of a draped snake hangs, as a share of its length.
const HANG: f32 = 0.3;
/// How steeply a snake winds up a trunk, radians over level.
const WIND: f32 = 0.9;

/// How high up a snake lies in a tree, for a roll of 0 to 1.
fn drape_height(tree: &Tree, roll: f32) -> f32 {
    tree.top * (0.55 + roll * 0.2)
}

/// The surface of the water at (x, z), if a snake can swim there: a river,
/// lake or the sea with half a metre in it.
fn water_level(terrain: &Terrain, x: f32, z: f32) -> Option<f32> {
    if let Some((level, depth)) = terrain.inland_water(x, z) {
        if depth > 0.4 {
            return Some(level);
        }
    }
    (terrain.sea - terrain.bed(x, z) > 0.4).then_some(terrain.sea)
}

/// Put `n` snakes of species `s` at or near (x, z). False if the spot won't
/// do: no tree for a climber, no water for a swimmer, no open ground.
#[allow(clippy::too_many_arguments)]
pub fn spawn(world: &mut hecs::World, s: usize, sp: &Species, habit: Habit, models: &[Model], terrain: &Terrain, flora: &Flora, at: Vec3, n: u32, seed: u32) -> bool {
    let m = &models[sp.model];
    let Some(rig) = m.rig.as_ref() else { return false };
    let ch = spine::chain(rig);
    if !spine::is_chain(rig) || ch.n() < 4 {
        return false;
    }
    let mut rng = Rng::new(seed | 1);
    let mut placed = 0;
    for k in 0..n.max(1) {
        let a = rng.unit() * TAU;
        let r = if k == 0 { 0.0 } else { 1.5 + rng.unit() * 6.0 };
        let (x, z) = (at.x + a.sin() * r, at.z + a.cos() * r);
        let vox = m.voxel;
        let len = ch.length(vox);
        let r_body = radius(rig, vox);
        let heading = rng.unit() * TAU;
        let seed = hash32(rng.state ^ 0x5ba4e ^ k.wrapping_mul(0x9e37));
        let spot = match habit {
            Habit::Water => water_level(terrain, x, z).map(|level| (Vec3::new(x, level - AWASH * r_body, z), Mode::Swim { dive: 0.0 })),
            // Climbers are mostly already up a tree when you meet them.
            Habit::Tree if rng.unit() < 0.65 => pick_tree(flora, Vec3::new(x, 0.0, z), 0.0, 18.0, None, &mut rng).map(|tree| {
                let h = drape_height(&tree, rng.unit());
                let angle = rng.unit() * TAU;
                (on_trunk(&tree, h, angle, r_body), Mode::Drape { tree, h, angle })
            }),
            _ => match voxel_ground(terrain.store, x, z, terrain.store.top_m()) {
                Some((gy, mat)) if gy > terrain.sea + 0.3 && !water_voxel(mat) => Some((Vec3::new(x, gy + r_body, z), Mode::Rest { coiled: rng.unit() < 0.5 })),
                _ => None,
            },
        };
        let Some((head, mode)) = spot else { continue };
        let stage = super::age::roll(&sp.ages, rng.unit());
        if stage == Stage::Dead {
            continue;
        }
        let side = if seed & 1 == 0 { 1.0 } else { -1.0 };
        let track = match mode {
            Mode::Drape { tree, h, angle } => draped(&tree, h, angle, r_body, len, side),
            Mode::Rest { coiled: true } => spine::coiled(len, r_body, head, heading, side),
            _ => crawled(head, heading, len, r_body, side, 0.0),
        };
        let mut serp = Serpent::new(habit, ch.clone(), track, mode, heading, seed);
        if let Mode::Drape { tree, h, angle } = mode {
            serp.out = hung(&tree, h, angle, r_body, len * HANG);
            serp.timer = 20.0 + serp.rng.unit() * 60.0;
        }
        serp.track.body(&serp.chain, vox, &mut serp.pts);
        let pos = serp.pts[0];
        world.spawn((
            serp,
            Creature::of(s),
            Look::new(sp.model, pos, 0.0),
            Age::new(stage),
            Anim::hold(crate::anim::Pose::rest(rig.bones.len())),
        ));
        placed += 1;
    }
    placed > 0
}

/// The track of a snake that crawled to `head`, going `heading`, `phase`
/// radians through its meander.
pub fn crawled(head: Vec3, heading: f32, len: f32, r: f32, side: f32, phase: f32) -> Track {
    let (step, swing) = (r * STEP, SWING * meander(len, r));
    let (mut p, mut s) = (head, 0.0);
    let mut pts = vec![p];
    while s < len * 1.1 {
        let a = heading + swing * (phase - side * TAU * s / (len * 0.5)).sin();
        p -= Vec3::new(a.sin(), 0.0, a.cos()) * step;
        pts.push(p);
        s += step;
    }
    Track::along(pts)
}

/// Step every snake.
#[allow(clippy::too_many_arguments)]
pub fn update(cx: &mut super::movers::StepCtx) {
    let (species, flora, models, dt, threat, terrain) = (cx.species, cx.flora, cx.models, cx.dt, cx.threat, cx.terrain);
    let (world, stats) = (&mut *cx.world, &mut *cx.stats);
    for (serp, look, me, morph, anim, age, show) in world.query_mut::<(&mut Serpent, &mut Look, &Creature, Option<&crate::variety::Morph>, &mut Anim, Option<&Age>, Option<&super::display::Show>)>() {
        look.begin_step();
        // A display (creatures/display: two males rising and twining, a
        // millipede curling up) holds it where it is, coiled if the display
        // tucks it, and lays its overlay on the pose made below.
        if let Some(s) = show {
            if !matches!(serp.mode, Mode::Fall { .. }) {
                serp.mode = Mode::Rest { coiled: s.out.pose.tuck > 0.5 };
                serp.timer = serp.timer.max(0.5);
            }
        }
        let sp = &species[me.species];
        let m = &models[sp.model];
        let Some(rig) = m.rig.as_ref() else { continue };
        let scale = morph.map_or(1.0, |x| x.scale);
        let pace = morph.map_or(1.0, |x| x.speed);
        let vox = m.voxel * scale;
        let len = serp.chain.length(vox);
        let r = radius(rig, vox);
        let step = r * STEP;
        if serp.pts.len() != serp.chain.n() {
            serp.track.body(&serp.chain, vox, &mut serp.pts);
        }
        serp.t += dt;
        serp.struck += dt;
        serp.timer -= dt;
        stats.snake_steps += 1;
        stats.snakes_in_trees += serp.in_tree() as u32;

        // How hard the player presses on it, and whether that is now enough.
        let nerve = Nerve::of(sp, morph, age.map_or(Stage::Adult, |a| a.stage));
        let facing = Vec3::new(-serp.heading.sin(), 0.0, -serp.heading.cos());
        let press = startle::pressure(&nerve, look.pos, facing, threat, || false);
        let bolts = startle::bolts(&mut serp.alarm, press, dt);
        let k = |rate: f32| (dt * rate).min(1.0);
        // A snake that warns rather than runs: head up and tail buzzing while
        // anything is pressing on it.
        let warns = sp.beh.warns;
        let seen = if press > 0.0 { 1.0 } else { 0.0 };
        serp.watch += (seen - serp.watch) * k(3.0);
        let want_rattle = if warns { seen } else { 0.0 };
        serp.rattle += (want_rattle - serp.rattle) * k(if want_rattle > 0.0 { 6.0 } else { 1.5 });

        let (slow, fast) = (sp.beh.walk_speed * pace, sp.beh.flee_speed * pace);
        let to_player = Vec3::new(threat.pos.x - look.pos.x, 0.0, threat.pos.z - look.pos.z);
        let away = (-to_player).normalize_or_zero();

        let mut want = 0.0;
        // Matched on a copy of the mode, so an arm can set the next one.
        match serp.mode {
            Mode::Rest { .. } => {
                if bolts && !warns {
                    serp.mode = Mode::Crawl;
                    serp.heading = away.x.atan2(away.z) + serp.rng.signed() * 0.4;
                    serp.timer = 2.0 + serp.rng.unit() * 2.0;
                } else if serp.timer <= 0.0 {
                    if serp.rng.unit() < 0.55 {
                        serp.mode = Mode::Crawl;
                        serp.heading += serp.rng.signed() * 1.6;
                        serp.timer = 3.0 + serp.rng.unit() * 6.0;
                    } else {
                        serp.mode = Mode::Rest { coiled: serp.rng.unit() < 0.55 };
                        serp.timer = 4.0 + serp.rng.unit() * 14.0;
                    }
                }
                // Anything it warns, it warns from a coil.
                if let (Mode::Rest { coiled }, true) = (&mut serp.mode, serp.rattle > 0.3) {
                    *coiled = true;
                }
            }
            Mode::Crawl => {
                want = if serp.alarm > 0.0 || bolts { fast } else { slow };
                if bolts {
                    serp.heading = away.x.atan2(away.z) + serp.rng.signed() * 0.4;
                    serp.timer = serp.timer.max(2.5);
                }
                if serp.timer <= 0.0 {
                    let tree = if serp.habit == Habit::Tree {
                        pick_tree(flora, look.pos, 0.0, 16.0, None, &mut serp.rng)
                    } else {
                        None
                    };
                    match (tree, serp.habit) {
                        // A climber makes for the foot of a trunk and goes up.
                        (Some(tree), _) => {
                            let foot = Vec3::new(tree.base.x - look.pos.x, 0.0, tree.base.z - look.pos.z);
                            if foot.length() < tree.trunk + 0.8 {
                                let angle = (-foot.x).atan2(-foot.z);
                                let to = drape_height(&tree, serp.rng.unit());
                                serp.mode = Mode::Climb { tree, h: 0.0, angle, to, up: true };
                                serp.timer = 40.0;
                            } else {
                                serp.heading = foot.x.atan2(foot.z);
                                serp.timer = 2.0 + serp.rng.unit() * 3.0;
                            }
                        }
                        // A swimmer out on the bank goes back in.
                        (None, Habit::Water) => {
                            serp.timer = 4.0 + serp.rng.unit() * 4.0;
                            match water_level(terrain, look.pos.x, look.pos.z) {
                                Some(_) => serp.mode = Mode::Swim { dive: 0.0 },
                                None => serp.heading = toward_water(terrain, look.pos, serp.heading),
                            }
                        }
                        (None, _) => {
                            serp.mode = Mode::Rest { coiled: serp.rng.unit() < 0.6 };
                            serp.timer = 4.0 + serp.rng.unit() * 20.0;
                        }
                    }
                }
            }
            Mode::Climb { tree, mut h, mut angle, to, up } => {
                let ds = slow * 0.7 * dt * if up { 1.0 } else { 1.4 };
                // Onto the trunk first, from the ground or back off a branch.
                let from = if up { 0.0 } else { serp.out };
                if from > 0.0 {
                    serp.out -= ds;
                    let at = on_branch(&tree, h, angle, r, serp.out.max(0.0), len * HANG) + Vec3::Y * 2.2 * r;
                    chase(&mut serp.track, at, ds * 1.5, step);
                } else {
                    let at = on_trunk(&tree, h.max(0.0), angle, r);
                    if chase(&mut serp.track, at, ds * 1.5, step) {
                        h += ds * WIND.sin() * if up { 1.0 } else { -1.0 };
                        angle += serp.side * ds * WIND.cos() / (tree.trunk + r);
                    }
                    if up && h >= to {
                        serp.mode = Mode::Drape { tree, h, angle };
                        serp.out = 0.0;
                        serp.timer = 20.0 + serp.rng.unit() * 60.0;
                    } else if !up && h <= 0.05 {
                        serp.mode = Mode::Crawl;
                        serp.dir = angle;
                        serp.face = angle;
                        serp.heading = angle;
                        serp.timer = 4.0 + serp.rng.unit() * 6.0;
                    } else {
                        serp.mode = Mode::Climb { tree, h, angle, to, up };
                    }
                }
            }
            Mode::Drape { tree, h, angle } => {
                // Out along the branch until the front of it hangs off.
                let far = hung(&tree, h, angle, r, len * HANG);
                if serp.out < far {
                    serp.out = (serp.out + slow * 0.6 * dt).min(far);
                    serp.track.lead(on_branch(&tree, h, angle, r, serp.out, len * HANG), step);
                }
                // Someone right underneath: it lets go and drops.
                let close = startle::reach(&nerve, threat, look.pos, 2.5);
                if (bolts || to_player.length() < close * 0.4) && h > 0.8 {
                    serp.mode = Mode::Fall { vy: 0.0 };
                    serp.heading = away.x.atan2(away.z);
                    // Limp, held by the head where the fall has got to:
                    // the frame is the head (`look.pos`), so it is held
                    // at the frame's origin all the way down.
                    let limp = anim.go_limp(rig, vox, m.pivot);
                    limp.hold_bone(serp.chain.bones[0], Vec3::ZERO);
                    serp.timer = 4.0;
                } else if serp.timer <= 0.0 {
                    serp.mode = Mode::Climb { tree, h, angle, to: h, up: false };
                    serp.timer = 40.0;
                }
            }
            Mode::Fall { vy } => {
                let vy = vy - 24.0 * dt;
                let mut head = look.pos + Vec3::Y * vy * dt;
                match voxel_ground(terrain.store, head.x, head.z, head.y + 1.0) {
                    Some((g, _)) if head.y <= g + r => {
                        head.y = g + r;
                        // It lies as it landed: the body where the fall had
                        // thrown it, let down onto the ground.
                        let mut lay = spine::joints(rig, &anim.pose, vox, m.pivot, head, 0.0);
                        for p in &mut lay {
                            p.y = voxel_ground(terrain.store, p.x, p.z, head.y + 1.0).map_or(head.y, |g| g.0 + r);
                        }
                        let ahead = lay[0] - lay[1];
                        serp.dir = ahead.x.atan2(ahead.z);
                        serp.face = serp.dir;
                        serp.track = Track::along(lay);
                        serp.mode = Mode::Crawl;
                        serp.speed = 0.0;
                        serp.timer = 3.0 + serp.rng.unit() * 4.0;
                        anim.limp = None;
                    }
                    _ => {
                        serp.mode = Mode::Fall { vy };
                        // The head falls faster than anything let go
                        // would, so in its frame the body is pushed up
                        // and trails above it, with a little sideways.
                        anim.step_limp(rig, dt, &|_| -1.0e4, Vec3::new(serp.side * 2.0, 24.0, 0.0));
                    }
                }
                look.pos = head;
            }
            Mode::Swim { dive } => {
                want = if serp.alarm > 0.0 || bolts { fast } else { slow } * 0.9;
                let mut dive = (dive - dt).max(0.0);
                if bolts {
                    serp.heading = away.x.atan2(away.z) + serp.rng.signed() * 0.3;
                    dive = 1.5 + serp.rng.unit() * 2.0;
                    serp.timer = serp.timer.max(3.0);
                }
                if serp.timer <= 0.0 {
                    serp.timer = 6.0 + serp.rng.unit() * 10.0;
                    serp.heading += serp.rng.signed() * 1.2;
                    // Now and then out onto the bank to lie in the sun.
                    if serp.rng.unit() < 0.2 {
                        serp.mode = Mode::Crawl;
                        serp.heading = away_from_water(terrain, look.pos, serp.heading);
                        serp.timer = 5.0 + serp.rng.unit() * 5.0;
                    }
                }
                if let Mode::Swim { .. } = serp.mode {
                    serp.mode = Mode::Swim { dive };
                }
            }
        }

        // Crawling and swimming: lead the head along its meander. It gets up
        // to speed and slows down, since a body that long cannot start at once.
        let in_water = matches!(serp.mode, Mode::Swim { .. });
        serp.speed += (want - serp.speed) * k(if want > serp.speed { 4.0 } else { 6.0 });
        let coiling = matches!(serp.mode, Mode::Rest { coiled: true });
        if !coiling {
            serp.coiled = 0.0;
        }
        let ahead = |p: Vec3, a: f32| Vec3::new(p.x + a.sin() * 4.0 * r, p.y, p.z + a.cos() * 4.0 * r);
        if want > 0.0 {
            let bend = SWING * meander(len, r) * if in_water { 0.8 } else { 1.0 };
            // The way round is longer than the way along.
            let ds = serp.speed * dt / (1.0 - 0.25 * bend * bend);
            serp.swing = (serp.swing + TAU * ds / (len * 0.5)) % TAU;
            if !in_water {
                serp.heading = clear_heading(terrain, look.pos, serp.heading, serp.speed, &mut serp.side);
            }
            // The way it is going swings round over about a body length.
            let turn = 2.5 * ds / len.min(2.0) + 0.4 * dt;
            serp.face += crate::util::wrap_angle(serp.heading - serp.face).clamp(-turn, turn);
            let mut head = serp.steer(serp.face + bend * serp.swing.sin(), ds, r);
            match (in_water, water_level(terrain, head.x, head.z)) {
                (true, Some(level)) => {
                    let under = matches!(serp.mode, Mode::Swim { dive } if dive > 0.0);
                    let y = level - AWASH * r - if under { len * 0.12 } else { 0.0 };
                    head.y += (y - head.y).clamp(-SLOPE * ds, SLOPE * ds);
                    serp.track.lead(head, step);
                    let current = terrain.current(head.x, head.z);
                    serp.track.shift(Vec3::new(current.x, 0.0, current.y) * dt);
                }
                // Out of water: turn back toward it and stay put this step.
                (true, None) => {
                    serp.heading = toward_water(terrain, look.pos, serp.heading + PI);
                    serp.face = serp.heading;
                }
                _ => {
                    head.y = over(terrain, head, ahead(head, serp.dir), r, ds);
                    serp.track.lead(head, step);
                }
            }
            stats.moving += 1;
        } else if coiling && serp.coiled < 1.0 {
            // Winding up: the head leads round and in, and the body follows
            // it onto the coil, all of it by the time the head is in the
            // middle.
            let pace = if warns && serp.watch > 0.2 { fast } else { slow * 0.8 };
            let ds = pace * dt;
            let left = len * (1.0 - serp.coiled);
            let turn = serp.side * ds / spine::coil_radius(left, r);
            let mut head = serp.steer(serp.dir + turn, ds, r);
            let y = over(terrain, head, ahead(head, serp.dir), r, ds);
            // No room to coil here: a wall, a drop or the water's edge.
            let level = voxel_ground(terrain.store, head.x, head.z, head.y + 0.6).is_some_and(|(g, mat)| (g + r - head.y).abs() < 0.3 && !water_voxel(mat));
            if level {
                head.y = y;
                serp.track.lead(head, step);
                serp.coiled = (serp.coiled + ds / len).min(1.0);
            } else if warns && serp.watch > 0.2 {
                serp.coiled = 1.0;
            } else {
                serp.mode = Mode::Rest { coiled: false };
            }
        }
        serp.track.trim(len * 1.15);

        // Let down onto the ground as it changes under it, a place at a time:
        // someone digs, or the tide of a river drops.
        if !serp.in_tree() && !matches!(serp.mode, Mode::Fall { .. }) && !serp.track.is_empty() {
            serp.check = (serp.check + 1) % serp.track.len();
            let i = serp.check;
            if let Some(p) = serp.track.point_mut(i) {
                let y = if in_water {
                    water_level(terrain, p.x, p.z).map(|l| l - AWASH * r)
                } else {
                    voxel_ground(terrain.store, p.x, p.z, p.y + 0.6).map(|g| g.0 + r)
                };
                if let Some(y) = y.filter(|y| in_water && i > 0 || (y - p.y).abs() > 0.4) {
                    p.y += (y - p.y) * 0.5;
                }
            }
        }

        if !matches!(serp.mode, Mode::Fall { .. }) {
            serp.lay(vox, r, len, to_player, warns, show, dt);
            look.yaw = 0.0;
            look.pos = serp.pts[0];
            // The face keeps to the way it is going while the neck swings.
            let going = Vec3::new(serp.face.sin(), 0.0, serp.face.cos());
            serp.keen += (if want > 0.0 { 0.55 } else { 0.0 } - serp.keen) * k(4.0);
            let mut pose = spine::pose_serpent(rig, &serp.chain, vox, m.pivot, look.pos, &serp.pts, going, serp.keen, Some((&anim.pose, 14.0 * dt)));
            spine::continue_from(&mut pose, &anim.pose);
            anim.prev = std::mem::replace(&mut anim.pose, pose);
            if anim.prev.bones.len() != anim.pose.bones.len() {
                anim.prev = anim.pose.clone();
            }
            if let Some(s) = show {
                // The coil and the raised head are in the body already.
                let o = super::display::Overlay {
                    tuck: 0.0,
                    head: s.out.pose.head.min(0.0),
                    turn: 0.0,
                    ..s.out.pose
                };
                super::display::apply(rig, &mut anim.pose, &o, vox);
            }
        }
    }
}

impl Serpent {
    /// Lay the body: on its track, over its own loops, and with the front of
    /// it raised or hanging and the tail buzzing as its mood has it.
    #[allow(clippy::too_many_arguments)]
    fn lay(&mut self, vox: f32, r: f32, len: f32, to_player: Vec3, warns: bool, show: Option<&super::display::Show>, dt: f32) {
        let n = self.chain.n();
        let mut pts = std::mem::take(&mut self.pts);
        self.track.body(&self.chain, vox, &mut pts);
        match self.mode {
            Mode::Drape { .. } => {
                // The hanging part swings, more toward the head.
                let hang = (n as f32 * HANG) as usize;
                let side = (pts[0] - pts[hang.min(n - 1)]).cross(Vec3::Y).normalize_or_zero();
                let sway = 0.16 * (self.t * 0.9).sin() + 0.06 * (self.t * 2.1).sin();
                bend(&mut pts, &self.chain, vox, 0..hang, |t, d| d + side * sway * t);
            }
            Mode::Climb { .. } => {}
            _ => spine::stack(&mut pts, &self.chain, vox, r),
        }
        let danced = show.map_or(0.0, |s| s.out.pose.head.clamp(0.0, 1.0));
        let (up, heading, bend) = if !self.resting() {
            (0.0, self.dir, 0.0)
        } else if danced > 0.0 {
            (danced, self.dir + show.map_or(0.0, |s| s.out.pose.turn) * 1.6, 0.35)
        } else if self.watch > 0.05 {
            (self.watch * if warns { 1.0 } else { 0.35 }, to_player.x.atan2(to_player.z), if warns { 1.15 } else { 0.2 })
        } else {
            // Now and then a look round.
            let look = (self.t * 0.23).sin();
            (0.35 * ((look - 0.55) / 0.45).clamp(0.0, 1.0), self.dir + 0.6 * (self.t * 0.5).sin(), 0.0)
        };
        // A strike: short, and only from a coil at something in reach.
        if warns && self.resting() && self.coiled >= 1.0 && self.rattle > 0.6 && self.neck.up > 0.7 && to_player.length() < len * 0.9 && self.struck > 3.5 {
            self.struck = 0.0;
        }
        // The neck takes a moment to come up, go down and turn.
        let k = 1.0 - (-dt * 5.0).exp();
        self.neck.up += (up - self.neck.up) * k;
        self.neck.bend += (bend - self.neck.bend) * k;
        self.neck.heading += crate::util::wrap_angle(heading - self.neck.heading).clamp(-4.0 * dt, 4.0 * dt);
        self.neck.strike = self.thrown();
        self.neck.joints = (n as f32 * 0.34) as usize;
        if !self.in_tree() {
            spine::raise(&mut pts, &self.chain, vox, &self.neck);
        }
        // The tail buzz: held up off the coil and shaken fast and small.
        if self.rattle > 0.02 {
            let tail = pts[n - 1] - pts[n - 2];
            let across = Vec3::new(tail.z, 0.0, -tail.x).normalize_or_zero();
            let shake = (self.t * 70.0).sin() * 0.35;
            for i in n.saturating_sub(4)..n {
                let t = (i + 4 - n + 1) as f32 / 4.0;
                let d = (pts[i] - pts[i - 1]).normalize_or(Vec3::Z);
                let d = (d + (Vec3::Y * 1.6 + across * shake) * t * self.rattle).normalize_or(d);
                // The joint and all behind it swing with it.
                let was = pts[i];
                pts[i] = pts[i - 1] + d * self.chain.seg(i - 1, vox);
                let by = pts[i] - was;
                for p in &mut pts[i + 1..] {
                    *p += by;
                }
            }
        }
        self.pts = pts;
    }
}

/// Re-lay joints `at` from the back forward, each step's direction passed
/// through `f` with how near the head it is (0 to 1).
fn bend(pts: &mut [Vec3], ch: &Chain, vox: f32, at: std::ops::Range<usize>, f: impl Fn(f32, Vec3) -> Vec3) {
    let n = at.len().max(1) as f32;
    let was: Vec<Vec3> = at.clone().map(|i| (pts[i] - pts[i + 1]).normalize_or(Vec3::Z)).collect();
    for i in at.clone().rev() {
        let t = (at.end - i) as f32 / n;
        let d = f(t, was[i - at.start]).normalize_or(Vec3::Z);
        pts[i] = pts[i + 1] + d * ch.seg(i, vox);
    }
}

/// Take the head toward `at`, no further than `most`. True once it is there.
fn chase(track: &mut Track, at: Vec3, most: f32, step: f32) -> bool {
    let to = at - track.head();
    let there = to.length() <= most;
    let head = if there { at } else { track.head() + to.normalize() * most };
    track.lead(head, step);
    there
}

/// How high the backbone is as the head crosses the ground at `head`: it
/// starts up a step a little before it gets there and slopes off one.
fn over(terrain: &Terrain, head: Vec3, ahead: Vec3, r: f32, ds: f32) -> f32 {
    let g = |p: Vec3| voxel_ground(terrain.store, p.x, p.z, head.y + 0.6).map(|g| g.0);
    let top = match (g(head), g(ahead)) {
        (Some(a), Some(b)) if (b - a).abs() < 0.6 => a.max(b),
        (Some(a), _) => a,
        _ => return head.y,
    };
    head.y + (top + r - head.y).clamp(-SLOPE * ds, SLOPE * ds)
}

/// A heading that doesn't take the snake into a wall, a drop or water: the
/// one it has if that is clear, else the nearest clear one, trying the side
/// it last turned first.
fn clear_heading(terrain: &Terrain, at: Vec3, heading: f32, speed: f32, side: &mut f32) -> f32 {
    let reach = (0.6 + speed * 0.6).clamp(0.8, 2.0);
    let clear = |a: f32| {
        let p = at + Vec3::new(a.sin(), 0.0, a.cos()) * reach;
        if !terrain.inside(p.x, p.z, 4.0) {
            return false;
        }
        match voxel_ground(terrain.store, p.x, p.z, at.y + 1.0) {
            // A snake goes over a kerb but not up a wall or off a ledge.
            Some((g, mat)) => !water_voxel(mat) && (g - at.y).abs() < 0.6 && g > terrain.sea + 0.1,
            None => false,
        }
    };
    if clear(heading) {
        return heading;
    }
    for step in 1..=7 {
        for s in [*side, -*side] {
            let a = heading + s * step as f32 * 0.45;
            if clear(a) {
                *side = s;
                return a;
            }
        }
    }
    heading + PI
}

/// The way to the nearest water, by sampling round the snake.
fn toward_water(terrain: &Terrain, at: Vec3, heading: f32) -> f32 {
    let mut best = (terrain.shore_dist(at.x, at.z).unwrap_or(f32::MAX), heading);
    for k in 0..8 {
        let a = k as f32 * TAU / 8.0;
        let p = at + Vec3::new(a.sin(), 0.0, a.cos()) * 3.0;
        let d = terrain.shore_dist(p.x, p.z).unwrap_or(f32::MAX);
        if d < best.0 {
            best = (d, a);
        }
    }
    best.1
}

/// The way out of the water onto the nearest dry bank it can get up.
fn away_from_water(terrain: &Terrain, at: Vec3, heading: f32) -> f32 {
    let mut best: Option<(f32, f32)> = None;
    for k in 0..8 {
        let a = k as f32 * TAU / 8.0;
        let p = at + Vec3::new(a.sin(), 0.0, a.cos()) * 4.0;
        let Some((g, mat)) = voxel_ground(terrain.store, p.x, p.z, at.y + 2.0) else {
            continue;
        };
        let rise = g - at.y;
        if water_voxel(mat) || g < terrain.sea + 0.1 || rise > 1.2 {
            continue;
        }
        if best.is_none_or(|b| rise < b.0) {
            best = Some((rise, a));
        }
    }
    best.map_or(heading, |b| b.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creatures::locomotion;
    use crate::creatures::startle::Threat;
    use crate::world::store::Store;

    /// Flat solid ground with its surface at `GROUND`, a hundred metres
    /// across. `Store::set` only writes into a chunk that is already there,
    /// so the ground is whole uniform chunks (as the streamer inserts them).
    const GROUND: f32 = 8.0;

    fn flat() -> Store {
        let mut store = Store::default();
        for cx in -1..13 {
            for cz in -1..13 {
                store.insert_column(cx, cz, 3, 1, Vec::new());
            }
        }
        store
    }

    fn species(name: &str, movement: &str, warns: bool) -> Species {
        let beh: crate::library::Behaviour =
            serde_json::from_value(serde_json::json!({ "movement": movement, "walk_speed": 0.6, "flee_speed": 2.0, "wary": 4.0, "flightiness": 1.0, "warns": warns, "flees_from": ["player"] }))
                .unwrap();
        Species {
            name: name.into(),
            model: 0,
            beh,
            flees: vec![],
            hunts: vec![],
            flees_player: true,
            like: None,
            quota: 0,
            water: None,
            is_water_form: false,
            vary: Default::default(),
            coats: vec![],
            morphs: vec![],
            ages: Default::default(),
            aged_tint: [1.0; 3],
            forms: Default::default(),
        }
    }

    /// A library snake, sliced the way worldload does it.
    fn snake_model(name: &str) -> Model {
        let (lib, errors) = crate::library::Library::load(&crate::library::data_root());
        assert!(errors.is_empty(), "{errors:?}");
        let c = lib.creatures.iter().find(|c| c.name == name).unwrap_or_else(|| panic!("no {name} in the library"));
        let names: Vec<&String> = c.colors.keys().collect();
        let resolve = |n: &str| {
            if n == "air" {
                Some(0u8)
            } else {
                names.iter().position(|x| x.as_str() == n).map(|k| k as u8 + 1)
            }
        };
        let whole = crate::world::shape::compile_slots(&c.ops, c.grid, &resolve).1;
        let s = crate::anim::slice::slice(c.rig.as_ref().expect("rig"), &c.ops, &whole, crate::anim::slice::Dims(c.grid), &|n| resolve(n).is_some(), c.voxel, c.half_w, c.height);
        let mut m = crate::models::from_cells(&whole, c.voxel, c.half_w, c.height);
        let mut rig = s.rig;
        // Its joints are its mesh's, as in the game.
        let mesh = crate::anim::facets::load(name).expect("mesh loads").expect("a mesh");
        let mut problems = Vec::new();
        crate::anim::facets::bind(&mesh, &mut rig, c.voxel, m.pivot, &mut problems);
        assert!(problems.is_empty(), "{problems:?}");
        m.rig = Some(rig);
        m
    }

    fn put(world: &mut hecs::World, model: &Model, mode: Mode, head: Vec3, seed: u32) -> (hecs::Entity, Chain) {
        let rig = model.rig.as_ref().unwrap();
        let ch = spine::chain(rig);
        let head = if matches!(mode, Mode::Drape { .. }) { head } else { head + Vec3::Y * radius(rig, model.voxel) };
        let track = crawled(head, 0.0, ch.length(model.voxel), radius(rig, model.voxel), 1.0, 0.0);
        let e = world.spawn((
            Serpent::new(Habit::Ground, ch.clone(), track, mode, 0.0, seed),
            Creature::of(0),
            Look::new(0, head, 0.0),
            Anim::hold(crate::anim::Pose::rest(rig.bones.len())),
        ));
        (e, ch)
    }

    /// Five minutes of a rattlesnake on flat ground: it crawls and it rests,
    /// its body stays in one piece and on the ground, and no joint jumps.
    #[test]
    fn a_rattlesnake_crawls_and_rests_without_coming_apart() {
        let store = flat();
        let models = vec![snake_model("rattlesnake")];
        let sp = species("rattlesnake", "slither", true);
        let terrain = Terrain {
            store: &store,
            land: None,
            sea: -100.0,
        };
        let mut world = hecs::World::new();
        let (e, ch) = put(&mut world, &models[0], Mode::Crawl, Vec3::new(50.0, GROUND, 50.0), 7);
        let threat = Threat::new(Vec3::new(200.0, GROUND, 200.0), Vec3::ZERO, crate::ride::Mode::Foot);
        let dt = 1.0 / 30.0;
        let mut bench = crate::creatures::movers::Bench::new();
        let (mut moved, mut worst) = (0u32, 0.0f32);
        let mut where_worst = String::new();
        let mut prev: Option<crate::anim::Pose> = None;
        let steps = 300 * 30;
        for step in 0..steps {
            update(&mut bench.cx(&mut world, std::slice::from_ref(&sp), &models, &terrain, &threat, dt, 0.0));
            let serp = world.get::<&Serpent>(e).unwrap();
            for i in 1..serp.pts.len() {
                let d = (serp.pts[i] - serp.pts[i - 1]).length();
                assert!((d - ch.seg(i - 1, models[0].voxel)).abs() < 1e-3, "the body came apart: segment {i} is {d} m");
            }
            // On the ground: every point within a head height of the
            // surface under it (a raised head and a coil are the only lift).
            for (i, p) in serp.pts.iter().enumerate() {
                let (g, _) = voxel_ground(&store, p.x, p.z, p.y + 1.0).unwrap_or_else(|| panic!("point {i} left the test ground at {p:?}"));
                assert!((p.y - g).abs() < 0.35, "point {i} is {:.2} m off the ground at step {step}", p.y - g);
            }
            moved += !matches!(serp.mode, Mode::Rest { .. }) as u32;
            let anim = world.get::<&Anim>(e).unwrap();
            if let Some(prev) = prev.as_ref() {
                for (i, (a, b)) in anim.pose.bones.iter().zip(&prev.bones).enumerate() {
                    let d = (*a - *b).abs().max_element();
                    if d > worst {
                        worst = d;
                        where_worst = format!("bone {i} at step {step}, {}", serp.doing());
                    }
                }
            }
            prev = Some(anim.pose.clone());
        }
        assert!(moved > steps / 20, "it hardly moved: {moved} of {steps} steps");
        assert!(moved < steps * 9 / 10, "it never rested: {moved} of {steps} steps");
        // The angles are Euler and may be large on a raised neck, but no
        // joint may flick over between two steps.
        assert!(worst < 0.6, "a joint jumped {worst:.3} rad in one step: {where_worst}");
    }

    /// Standing over a rattlesnake makes it coil and buzz rather than leave.
    #[test]
    fn a_rattlesnake_stands_its_ground_and_buzzes() {
        let store = flat();
        let models = vec![snake_model("rattlesnake")];
        let sp = species("rattlesnake", "slither", true);
        let terrain = Terrain {
            store: &store,
            land: None,
            sea: -100.0,
        };
        let mut world = hecs::World::new();
        let head = Vec3::new(20.0, GROUND, 20.0);
        let (e, _) = put(&mut world, &models[0], Mode::Rest { coiled: false }, head, 3);
        let threat = Threat::new(head + Vec3::new(1.2, 0.0, 0.0), Vec3::new(-0.5, 0.0, 0.0), crate::ride::Mode::Foot);
        let dt = 1.0 / 30.0;
        let mut bench = crate::creatures::movers::Bench::new();
        for _ in 0..120 {
            update(&mut bench.cx(&mut world, std::slice::from_ref(&sp), &models, &terrain, &threat, dt, 0.0));
        }
        let serp = world.get::<&Serpent>(e).unwrap();
        assert!(serp.rattle > 0.5, "it is not buzzing: {}", serp.rattle);
        assert!(serp.coiled > 0.5, "it did not coil: {}", serp.coiled);
        assert!(matches!(serp.mode, Mode::Rest { .. }), "it left instead of warning");
    }

    /// A snake that does not warn leaves instead.
    #[test]
    fn a_quiet_snake_crawls_away_from_you() {
        let store = flat();
        let models = vec![snake_model("rattlesnake")];
        let sp = species("gopher_snake", "slither", false);
        let terrain = Terrain {
            store: &store,
            land: None,
            sea: -100.0,
        };
        let mut world = hecs::World::new();
        let head = Vec3::new(20.0, GROUND, 20.0);
        let (e, _) = put(&mut world, &models[0], Mode::Rest { coiled: true }, head, 11);
        let threat = Threat::new(head + Vec3::new(1.5, 0.0, 0.0), Vec3::new(-1.0, 0.0, 0.0), crate::ride::Mode::Foot);
        let dt = 1.0 / 30.0;
        let mut bench = crate::creatures::movers::Bench::new();
        let mut left = false;
        for _ in 0..300 {
            update(&mut bench.cx(&mut world, std::slice::from_ref(&sp), &models, &terrain, &threat, dt, 0.0));
            left |= !matches!(world.get::<&Serpent>(e).unwrap().mode, Mode::Rest { .. });
        }
        assert!(left, "it sat there with someone standing over it");
        assert!(world.get::<&Serpent>(e).unwrap().rattle < 0.05, "it buzzed without a rattle");
    }

    /// A snake up a tree with someone right underneath lets go, falls limp
    /// (anim/limp.rs), lands on the ground and crawls off.
    #[test]
    fn a_tree_snake_drops_when_you_stand_under_it() {
        let store = flat();
        let models = vec![snake_model("rattlesnake")];
        let sp = species("gopher_snake", "climb", false);
        let terrain = Terrain {
            store: &store,
            land: None,
            sea: -100.0,
        };
        let mut world = hecs::World::new();
        let tree = Tree {
            base: Vec3::new(50.0, GROUND, 50.0),
            trunk: 0.2,
            top: 6.0,
            crown: 1.6,
        };
        let anchor = on_branch(&tree, 3.5, 0.0, 0.03, 0.9, 0.4);
        let (e, _) = put(&mut world, &models[0], Mode::Drape { tree, h: 3.5, angle: 0.0 }, anchor, 5);
        let threat = Threat::new(anchor.with_y(GROUND), Vec3::new(0.0, 0.0, -0.4), crate::ride::Mode::Foot);
        let dt = 1.0 / 30.0;
        let mut bench = crate::creatures::movers::Bench::new();
        let (mut fell, mut limp) = (false, false);
        for _ in 0..600 {
            update(&mut bench.cx(&mut world, std::slice::from_ref(&sp), &models, &terrain, &threat, dt, 0.0));
            let serp = world.get::<&Serpent>(e).unwrap();
            if matches!(serp.mode, Mode::Fall { .. }) {
                fell = true;
                limp |= world.get::<&Anim>(e).unwrap().limp.is_some();
            }
        }
        assert!(fell, "it stayed on the branch with someone underneath");
        assert!(limp, "it fell without going limp");
        let serp = world.get::<&Serpent>(e).unwrap();
        assert!(matches!(serp.mode, Mode::Crawl | Mode::Rest { .. }), "it never landed: {:?}", serp.mode);
        assert!((serp.track.head().y - GROUND).abs() < 0.3, "it landed {:.2} m off the ground", serp.track.head().y - GROUND);
        assert!(world.get::<&Anim>(e).unwrap().limp.is_none(), "it is still limp after landing");
    }

    #[test]
    fn the_verbs_name_this_mover() {
        use crate::library::Movement;
        for (name, habit) in [(Movement::Slither, Habit::Ground), (Movement::Climb, Habit::Tree), (Movement::Swim, Habit::Water)] {
            assert_eq!(locomotion::verb(name).mover, locomotion::Mover::Slither { habit }, "{name}");
        }
    }
}
