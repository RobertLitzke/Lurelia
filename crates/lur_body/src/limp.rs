//! A body with nothing holding it up (ANIMATION.md "Limp bodies").
//!
//! Every part of the body is a rigid cluster of points: its own joint, the
//! joints of the parts that hang off it, and a few points on its outside.
//! Each step the points fall, hit the ground and slide on their own; then, a
//! few times over, every cluster is put back into its own shape, turned to
//! fit where its points have got to, and no joint is left bent further than
//! it goes. Neighbouring clusters share the joint where they meet, and that
//! is all that holds the body together. Each part comes out as a turn, so
//! the body can be drawn however its game draws a living one.
//!
//! Nothing is faked about the floor. A body is down when its points are on
//! the ground, a leg rests where the ground stopped it, and a body held up
//! by one point hangs below it, because that is where its points fall to.
//!
//! It all happens in a frame of the caller's choosing, in metres, y up. The
//! caller says where the ground is in that frame, and can move the frame
//! (`shift`).

use glam::{Mat3, Quat, Vec3};

/// The step a settle is run at, seconds.
pub const STEP: f32 = 1.0 / 30.0;
const GRAVITY: f32 = 9.8;
/// Of its speed, what a point keeps over a second in the air. Air is not
/// what slows a body down; this is the give in the joints, which keeps a
/// hanging carcass from swinging for ever.
const AIR_KEEP: f32 = 0.35;
/// Of its movement along the ground, what a point touching it keeps each
/// step: fur on grass grips.
const FLOOR_KEEP: f32 = 0.45;
/// A point on the ground that has moved less than this along it in a step
/// (metres, at `STEP`) does not move at all. Without it, a body lying still
/// creeps: lifting a point out of the floor and putting its part back into
/// shape turns the part a hair each time, always the same way, and a dead
/// deer turned slowly round on the grass for as long as anyone watched.
const GRIP_M: f32 = 0.012;
/// Times each step every part is put back into shape. Fewer and a long
/// neck stretches as it is dragged.
const PASSES: usize = 8;
/// How much heavier than any other point a held one is, so the parts
/// round it move to it and not it to them.
const HELD: f32 = 60.0;
/// How much heavier a point on the ground is while the parts are put back
/// into shape: the ground is pushing back on it. Without it, putting a part
/// back into shape pulled its points on the floor back into the floor, and
/// a body pressed on one part by the parts either side settled a few
/// centimetres into the ground.
const ON_GROUND: f32 = 8.0;
/// Below this many metres a step, a point is still.
const STILL: f32 = 0.0012;
/// Steps of everything being still before the body counts as settled.
const QUIET: u32 = 10;
/// Steps a settle may take before it is called done.
pub const MOST_STEPS: u32 = 900;
/// Passes made over a body that has come to rest (`Limp::polish`).
const POLISH: usize = 160;

/// A point of a body: where it is now, and where it sits when the body is at
/// rest. Both in metres; the rest places only matter relative to each other.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub now: Vec3,
    pub rest: Vec3,
}

/// One bone of a body as it goes limp.
#[derive(Clone, Debug)]
pub struct BoneIn {
    /// The bone it hangs from, which must come before it.
    pub parent: Option<usize>,
    /// It never turns on its joint: it moves as part of its parent.
    pub rigid: bool,
    /// How far its joint bends from where it stands at rest, in any
    /// direction, radians.
    pub limit: f32,
    /// The caller's own name for what kind of bone it is (`Limp::nearest`).
    pub tag: u8,
    /// Which way it is turned now.
    pub turn: Quat,
    pub joint: Point,
    /// A few points on its outside: what touches the ground.
    pub hull: Vec<Point>,
    /// A point carried on beyond the joint, used only when the bone's part
    /// would otherwise have no point but its joint and so no way to turn.
    pub tip: Option<Point>,
}

/// A rigid part of the body: the points it moves and where each sits in it.
#[derive(Clone, Debug)]
struct Part {
    /// The part it hangs from, if any.
    parent: Option<usize>,
    tag: u8,
    lim: f32,
    pts: Vec<usize>,
    /// Each point's place in the part at rest, from the part's own centre,
    /// metres.
    rest: Vec<Vec3>,
    /// Which way it is turned from rest.
    rot: Quat,
}

#[derive(Clone, Debug)]
pub struct Limp {
    pts: Vec<Vec3>,
    prev: Vec<Vec3>,
    /// How heavy each point is, 1 unless something has hold of it.
    weight: Vec<f32>,
    /// The ground under each point this step, plus its skin.
    floor: Vec<f32>,
    parts: Vec<Part>,
    /// The part that turns each bone: its own, or for a rigid bone the part
    /// of what it hangs from.
    part_of: Vec<usize>,
    /// Each bone's joint as a point.
    joint_pt: Vec<usize>,
    /// How far a point's surface is from it: a point is the middle of
    /// something with some width round it.
    skin: f32,
    /// A point something has hold of and where it is held, in the frame.
    held: Option<(usize, Vec3)>,
    /// Passes made, for which way round the next one goes.
    pass_no: u32,
    quiet: u32,
    /// Steps since it was last let go, woken or shoved.
    steps: u32,
    /// Steps left in which its feet slide rather than grip: a body going
    /// over where it stood.
    slip: u32,
    settled: bool,
}

impl Limp {
    /// Limp from this moment, as its bones are now. `skin` is how far the
    /// surface is from each point.
    pub fn new(bones: &[BoneIn], skin: f32) -> Limp {
        let n = bones.len();
        let parent = |b: usize| bones[b].parent.filter(|&p| p < b);
        let mut pts = Vec::new();
        let mut rest_at = Vec::new();
        // Each bone's joint.
        let joint_pt: Vec<usize> = (0..n)
            .map(|b| {
                pts.push(bones[b].joint.now);
                rest_at.push(bones[b].joint.rest);
                pts.len() - 1
            })
            .collect();
        // Which part moves each bone.
        let mut part_of = vec![0usize; n];
        let mut owns = Vec::new();
        for b in 0..n {
            match parent(b) {
                Some(p) if bones[b].rigid => part_of[b] = part_of[p],
                _ => {
                    part_of[b] = owns.len();
                    owns.push(b);
                }
            }
        }
        let mut members: Vec<Vec<usize>> = vec![Vec::new(); owns.len()];
        for b in 0..n {
            let k = part_of[b];
            // Its joint is in its own part, and in its parent's: that is the
            // hinge.
            members[k].push(joint_pt[b]);
            if let Some(p) = parent(b) {
                if part_of[p] != k {
                    members[part_of[p]].push(joint_pt[b]);
                }
            }
            for h in &bones[b].hull {
                pts.push(h.now);
                rest_at.push(h.rest);
                members[k].push(pts.len() - 1);
            }
        }
        // A part with nothing but its joint is given its tip, so it has a
        // direction to turn.
        for (k, &b) in owns.iter().enumerate() {
            if members[k].len() > 1 {
                continue;
            }
            if let Some(t) = bones[b].tip {
                pts.push(t.now);
                rest_at.push(t.rest);
                members[k].push(pts.len() - 1);
            }
        }
        let parts = owns
            .iter()
            .zip(members)
            .map(|(&b, mut pts_k)| {
                pts_k.sort_unstable();
                pts_k.dedup();
                let c0 = pts_k.iter().map(|&i| rest_at[i]).sum::<Vec3>() / pts_k.len() as f32;
                Part {
                    parent: parent(b).map(|p| part_of[p]),
                    tag: bones[b].tag,
                    lim: bones[b].limit,
                    rest: pts_k.iter().map(|&i| rest_at[i] - c0).collect(),
                    pts: pts_k,
                    rot: bones[b].turn,
                }
            })
            .collect();
        let m = pts.len();
        Limp {
            prev: pts.clone(),
            pts,
            weight: vec![1.0; m],
            floor: vec![f32::MIN; m],
            parts,
            part_of,
            joint_pt,
            skin,
            held: None,
            pass_no: 0,
            quiet: 0,
            steps: 0,
            slip: 0,
            settled: false,
        }
    }

    /// Every point, in the frame.
    pub fn points(&self) -> &[Vec3] {
        &self.pts
    }

    /// Point `i` moving at `v` metres a second from now on.
    pub fn set_velocity(&mut self, i: usize, v: Vec3) {
        self.prev[i] = self.pts[i] - v * STEP;
    }

    /// `dv` metres a second added to point `i`.
    pub fn add_velocity(&mut self, i: usize, dv: Vec3) {
        self.prev[i] -= dv * STEP;
    }

    /// For the next `secs` its feet slide out rather than grip: a body going
    /// over where it stood would otherwise be propped up on its legs.
    pub fn slip_for(&mut self, secs: f32) {
        self.slip = (secs / STEP) as u32;
    }

    /// Bone `b`'s joint as a point.
    pub fn joint_point(&self, b: usize) -> usize {
        self.joint_pt[b.min(self.joint_pt.len() - 1)]
    }

    /// Where bone `b`'s joint is now, in the frame.
    pub fn joint(&self, b: usize) -> Vec3 {
        self.pts[self.joint_point(b)]
    }

    /// Which way bone `b` is turned from rest, in the frame.
    pub fn turn(&self, b: usize) -> Quat {
        self.parts[self.part_of[b]].rot
    }

    /// How far each part that hangs from another is bent from it, and how
    /// far it may bend, radians.
    pub fn bends(&self) -> Vec<(f32, f32)> {
        let parts = &self.parts;
        parts
            .iter()
            .filter_map(|part| {
                let p = part.parent?;
                let rel = parts[p].rot.inverse() * part.rot;
                Some((2.0 * rel.w.abs().clamp(0.0, 1.0).acos(), part.lim))
            })
            .collect()
    }

    /// Hold point `i` at `at`, or let go of what is held.
    pub fn hold_point(&mut self, i: Option<usize>, at: Vec3) {
        if let Some((j, _)) = self.held.take() {
            self.weight[j] = 1.0;
        }
        if let Some(i) = i {
            self.weight[i] = HELD;
            self.held = Some((i, at));
        }
        self.wake();
    }

    /// The point nearest `at` on a part whose bone's tag passes `want`, or
    /// on any part if none does.
    pub fn nearest(&self, at: Vec3, want: &dyn Fn(u8) -> bool) -> usize {
        let pick = |only: bool| {
            self.parts
                .iter()
                .filter(|p| !only || want(p.tag))
                .flat_map(|p| p.pts.iter().copied())
                .min_by(|&a, &b| self.pts[a].distance_squared(at).total_cmp(&self.pts[b].distance_squared(at)))
        };
        pick(true).or_else(|| pick(false)).unwrap_or(0)
    }

    /// Move the frame by `by`: the body stays where it is in the world, so
    /// every point is that much less in the new frame.
    pub fn shift(&mut self, by: Vec3) {
        for p in self.pts.iter_mut().chain(self.prev.iter_mut()) {
            *p -= by;
        }
        if let Some((_, at)) = self.held.as_mut() {
            *at -= by;
        }
    }

    pub fn wake(&mut self) {
        self.settled = false;
        self.quiet = 0;
        self.steps = 0;
    }

    pub fn settled(&self) -> bool {
        self.settled
    }

    /// The middle of the body, in the frame.
    pub fn middle(&self) -> Vec3 {
        self.pts.iter().copied().sum::<Vec3>() / self.pts.len().max(1) as f32
    }

    /// The lowest and highest any point of it is, in the frame.
    pub fn span_y(&self) -> (f32, f32) {
        self.pts.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p.y), hi.max(p.y)))
    }

    /// One step of `dt` seconds. `ground` is the height of the ground under
    /// a point, in the frame; `push` is any acceleration besides gravity on
    /// every point, metres a second squared (the frame's own, turned round,
    /// when the frame is a moving thing).
    pub fn step(&mut self, dt: f32, ground: &dyn Fn(Vec3) -> f32, push: Vec3) {
        if self.settled && self.held.is_none() && push.length_squared() < 0.01 {
            return;
        }
        let keep = AIR_KEEP.powf(dt);
        let acc = Vec3::new(0.0, -GRAVITY, 0.0) + push;
        for (i, w) in self.weight.iter_mut().enumerate() {
            if self.held.is_none_or(|(h, _)| h != i) {
                *w = 1.0;
            }
        }
        for i in 0..self.pts.len() {
            let p = self.pts[i];
            let v = (p - self.prev[i]) * keep;
            self.prev[i] = p;
            self.pts[i] = p + v + acc * dt * dt;
            self.floor[i] = ground(self.pts[i]) + self.skin;
        }
        for pass in 0..PASSES {
            self.pin();
            // The ground holds up what is on it, and holds it where it is
            // unless it is pulled hard enough to slide.
            let grip = if self.slip > 0 { 0.0 } else { GRIP_M * (dt / STEP) };
            for i in 0..self.pts.len() {
                let f = self.floor[i];
                let p = &mut self.pts[i];
                if p.y > f {
                    continue;
                }
                p.y = f;
                self.weight[i] = self.weight[i].max(ON_GROUND);
                let was = self.prev[i];
                let along = Vec3::new(p.x - was.x, 0.0, p.z - was.z);
                // Sliding drags once a step, not once a pass.
                let keep = match along.length() < grip {
                    true => 0.0,
                    false if pass + 1 == PASSES && self.slip == 0 => FLOOR_KEEP,
                    false => 1.0,
                };
                p.x = was.x + along.x * keep;
                p.z = was.z + along.z * keep;
            }
            // Then every part into shape and every joint within its reach,
            // last, so the turns the body is drawn with are the turns its
            // points are in.
            self.shape();
            self.pin();
        }
        // What is on the ground does not bounce.
        let mut most = 0.0f32;
        for i in 0..self.pts.len() {
            let p = self.pts[i];
            if p.y <= self.floor[i] + 1e-3 && p.y < self.prev[i].y {
                self.prev[i].y = p.y;
            }
            most = most.max((p - self.prev[i]).length());
        }
        let still = most < STILL * (dt / STEP).max(0.25);
        self.quiet = if still && self.held.is_none() { self.quiet + 1 } else { 0 };
        self.steps = if self.held.is_none() { self.steps + 1 } else { 0 };
        // A body left to itself long enough is done, whatever is still
        // trembling in it: a small bird's parts can shiver against each other
        // by a millimetre for ever.
        self.slip = self.slip.saturating_sub(1);
        let done = self.quiet >= QUIET || self.steps >= MOST_STEPS;
        if done && !self.settled {
            self.polish();
        }
        self.settled = done;
    }

    /// Step it where it lies until it is still.
    pub fn run_out(&mut self, ground: &dyn Fn(Vec3) -> f32) {
        for _ in 0..MOST_STEPS {
            if self.settled {
                break;
            }
            self.step(STEP, ground, Vec3::ZERO);
        }
    }

    /// Put a body that has come to rest exactly together: passes with
    /// nothing falling, until each hinge is where both parts sharing it
    /// have it. The passes of a step leave a hinge a little between the
    /// two, and the body is drawn from the turns of its parts, so a wing
    /// was drawn a few centimetres into the ground its points lay on.
    fn polish(&mut self) {
        for _ in 0..POLISH {
            for i in 0..self.pts.len() {
                let f = self.floor[i];
                if self.pts[i].y < f {
                    self.pts[i].y = f;
                    self.weight[i] = self.weight[i].max(ON_GROUND);
                }
            }
            self.shape();
            self.pin();
        }
        self.prev.clone_from(&self.pts);
    }

    /// The held point back where it is held.
    fn pin(&mut self) {
        if let Some((i, at)) = self.held {
            self.pts[i] = at;
        }
    }

    /// Every part back into its own shape, turned to fit its points best
    /// (shape matching): parents first, so a hinge is left where the
    /// part further out wants it.
    fn shape(&mut self) {
        let mut turns: Vec<Quat> = self.parts.iter().map(|p| p.rot).collect();
        // From the root out on one pass and from the tips in on the next, so
        // a hinge is not always left where the part further out wants it.
        let n_parts = self.parts.len();
        let back = self.pass_no % 2 == 1;
        self.pass_no += 1;
        for step in 0..n_parts {
            let n = if back { n_parts - 1 - step } else { step };
            let part = &mut self.parts[n];
            // The centre of its points as they are and as they sit at rest,
            // both weighted alike.
            let mut total = 0.0;
            let mut c = Vec3::ZERO;
            let mut r0 = Vec3::ZERO;
            for (k, &i) in part.pts.iter().enumerate() {
                let w = self.weight[i];
                c += self.pts[i] * w;
                r0 += part.rest[k] * w;
                total += w;
            }
            c /= total;
            r0 /= total;
            let mut a = Mat3::ZERO;
            for (k, &i) in part.pts.iter().enumerate() {
                let d = (self.pts[i] - c) * self.weight[i];
                let r = part.rest[k] - r0;
                a.x_axis += d * r.x;
                a.y_axis += d * r.y;
                a.z_axis += d * r.z;
            }
            part.rot = turn_of(a, part.rot);
            // No further than the joint bends from where it stands at rest,
            // measured from the part it hangs off, which has already been
            // put into shape this pass.
            if let Some(p) = part.parent {
                part.rot = within(turns[p], part.rot, part.lim);
            }
            turns[n] = part.rot;
            for (k, &i) in part.pts.iter().enumerate() {
                self.pts[i] = c + part.rot * (part.rest[k] - r0);
            }
        }
    }
}

/// `turn` brought within `lim` radians of `parent`'s turn.
fn within(parent: Quat, turn: Quat, lim: f32) -> Quat {
    let mut rel = parent.inverse() * turn;
    if rel.w < 0.0 {
        rel = -rel;
    }
    let angle = 2.0 * rel.w.clamp(-1.0, 1.0).acos();
    if angle <= lim {
        return turn;
    }
    (parent * Quat::IDENTITY.slerp(rel, lim / angle)).normalize()
}

/// The rotation nearest to the linear map `a`, starting from `q`: Müller et
/// al., "A Robust Method to Extract the Rotational Part of Deformations"
/// (2016). Started from last step's answer it needs only a few rounds.
fn turn_of(a: Mat3, mut q: Quat) -> Quat {
    for _ in 0..4 {
        let r = Mat3::from_quat(q);
        let top = r.x_axis.cross(a.x_axis) + r.y_axis.cross(a.y_axis) + r.z_axis.cross(a.z_axis);
        let bottom = (r.x_axis.dot(a.x_axis) + r.y_axis.dot(a.y_axis) + r.z_axis.dot(a.z_axis)).abs() + 1e-9;
        let w = top / bottom;
        let angle = w.length();
        if angle < 1e-7 {
            break;
        }
        q = (Quat::from_axis_angle(w / angle, angle) * q).normalize();
    }
    q
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two sticks hinged end to end, standing up: they fall and lie still on
    /// the ground, each in one piece.
    #[test]
    fn two_sticks_fall_and_lie_down() {
        let stick = |parent: Option<usize>, y: f32| BoneIn {
            parent,
            rigid: false,
            limit: 1.5,
            tag: 0,
            turn: Quat::IDENTITY,
            joint: Point { now: Vec3::Y * y, rest: Vec3::Y * y },
            hull: vec![Point { now: Vec3::new(0.05, y + 0.5, 0.0), rest: Vec3::new(0.05, y + 0.5, 0.0) }],
            tip: None,
        };
        let mut l = Limp::new(&[stick(None, 0.0), stick(Some(0), 1.0)], 0.05);
        l.set_velocity(2, Vec3::X * 2.0);
        l.run_out(&|_| 0.0);
        assert!(l.settled());
        let (lo, hi) = l.span_y();
        assert!(lo > 0.0 && hi < 0.6, "lies flat: {lo} to {hi}");
        let gap = l.joint(1).distance(l.points()[3]);
        assert!((gap - 0.5025).abs() < 0.03, "the top stick keeps its length: {gap}");
    }
}
