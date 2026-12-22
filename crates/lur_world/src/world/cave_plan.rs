//! The layout of a whole cave (event `cave_system`, docs/CAVES.md): halls on
//! one or more levels, the passages that join them, the ways in and the
//! rooms worth the walk. Only the plan is made here, as floors and radii;
//! the event turns it into tubes and world/cave.rs carves them.
//!
//! The plan is drawn at random from the seed and then measured: no two ways
//! may break into each other at different heights, every roof keeps rock
//! over it and every floor but a shaft's can be walked. A draw that fails is
//! thrown away and the next one tried, so a system either comes out sound or
//! the event says why it could not.

use crate::world::fields::Tube;
use crate::world::material::Mat;
use crate::world::noise::{hash32, perlin2, smoothstep};
use glam::{Vec2, Vec3};

/// The steepest a floor climbs, metres up for each metre along.
pub const MAX_SLOPE: f32 = 0.42;

/// Rock kept over a roof everywhere but in the last stretch to a mouth.
pub const COVER: f32 = 2.5;

/// How long that last stretch may be, metres.
pub const MOUTH_RUN: f32 = 18.0;

/// Rock kept between one way's roof and the floor of another over it.
const BETWEEN: f32 = 1.2;

/// How far a passage stays pinched before a room, metres.
const PINCH_M: f32 = 6.0;

/// A pinch as a share of the passage's radius.
const PINCH: f32 = 0.72;

const TRIES: u32 = 400;

/// What an event asks for, with its cave kind's section.
#[derive(Clone, Copy, Debug)]
pub struct Ask {
    pub at: Vec2,
    /// How far from `at` a hall may lie, metres.
    pub reach: f32,
    /// The upper level's floor, metres (world height, not above the sea).
    pub floor: f32,
    pub levels: u32,
    /// From one level's floor down to the next, metres, at least.
    pub drop: f32,
    /// Halls on the upper level; each lower one has one fewer, two at least.
    pub halls: u32,
    pub ends: u32,
    pub entrances: u32,
    pub balcony: bool,
    /// A passage's radius and a hall's.
    pub radius: f32,
    pub hall: f32,
    /// The cave kind's section at its roughest, per metre of radius: half
    /// its width, the roof over the floor.
    pub wide: f32,
    pub tall: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Room {
    Hall,
    /// A room at the end of a way, the reason for going there.
    End,
    /// The head of a shaft.
    Brink,
    /// Where the way to a balcony leaves the way down.
    Fork,
    /// The lip of a balcony, in a hall's wall.
    Ledge,
    /// In the open.
    Mouth,
}

#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub room: Room,
    /// The middle of its floor.
    pub at: Vec3,
    pub r: f32,
    pub level: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Passage,
    /// From one level down to the next.
    Ramp,
    /// Out to the day.
    Entrance,
    Balcony,
    /// Straight down: climbed or fallen, not walked.
    Shaft,
}

/// A way from node `a` to node `b`: its floor every metre or two and the
/// radius there. A shaft's two points are its foot and its head.
#[derive(Clone, Debug)]
pub struct Link {
    pub way: Way,
    pub a: usize,
    pub b: usize,
    pub line: Vec<Vec3>,
    pub r: Vec<f32>,
}

#[derive(Clone, Debug, Default)]
pub struct Plan {
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
}

impl Plan {
    /// The tubes that carve it: a kind whose floor lies `floor` radii under
    /// the centre line, with `linings` over the halls and the end rooms.
    pub fn tubes(&self, floor: f32, cave: u16, linings: [Mat; 2], seed: u32) -> Vec<Tube> {
        let tube = |a: Vec3, b: Vec3, r: f32, lining| {
            let up = Vec3::Y * floor * r;
            Tube { a: a + up, b: b + up, r, lining, wall: 0, cave, laid: true, along: 0.0 }
        };
        let mut out = Vec::new();
        for (i, n) in self.nodes.iter().enumerate() {
            // Rooms are a little longer than wide, turned any way.
            let long = match n.room {
                Room::Hall | Room::End => n.r * 0.3,
                Room::Brink | Room::Fork => 0.5,
                Room::Ledge | Room::Mouth => continue,
            };
            let d = Vec2::from_angle(Rng(hash32(seed ^ i as u32)).unit() * std::f32::consts::TAU) * long;
            out.push(tube(n.at - on(d, 0.0), n.at + on(d, 0.0), n.r, if n.room == Room::End { linings[1] } else if n.room == Room::Hall { linings[0] } else { 0 }));
        }
        for l in &self.links {
            if l.way == Way::Shaft {
                // From just over the lower floor up to the brink's.
                out.push(Tube { a: l.line[0] + Vec3::Y, b: l.line[1], r: l.r[0], lining: 0, wall: 0, cave, laid: true, along: 0.0 });
                continue;
            }
            for k in 0..l.line.len() - 1 {
                out.push(tube(l.line[k], l.line[k + 1], (l.r[k] + l.r[k + 1]) * 0.5, 0));
            }
        }
        out
    }
}

/// How far a room's level floor can reach from its middle: its half-width,
/// the length `Plan::tubes` gives it, and what a rough wall adds. A way
/// begins to climb only past this, or its floor meets the room's at a lip.
fn floor_to(n: &Node, ask: &Ask) -> f32 {
    let long = if matches!(n.room, Room::Hall | Room::End) { n.r * 0.3 } else { 0.5 };
    n.r * ask.wide * 1.2 + long
}

struct Rng(u32);

impl Rng {
    fn unit(&mut self) -> f32 {
        self.0 = hash32(self.0.wrapping_add(0x9e37_79b9));
        (self.0 & 0xff_ffff) as f32 / 0xff_ffff as f32
    }
    fn within(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
    fn dir(&mut self) -> Vec2 {
        Vec2::from_angle(self.unit() * std::f32::consts::TAU)
    }
}

fn xz(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}

fn on(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

/// Lay a system out. `ground` is the land's height and `wet` whether water
/// stands or runs there, where no mouth may open.
pub fn plan(ask: &Ask, seed: u32, ground: &dyn Fn(Vec2) -> f32, wet: &dyn Fn(Vec2) -> bool) -> Result<Plan, String> {
    let mut why = std::collections::BTreeMap::<&'static str, u32>::new();
    for k in 0..TRIES {
        let mut d = Draw { ask, ground, wet, rng: Rng(hash32(seed ^ k.wrapping_mul(0x85eb_ca6b))), plan: Plan::default() };
        match d.draw() {
            Ok(()) => return Ok(d.plan),
            Err(e) => *why.entry(e).or_default() += 1,
        }
    }
    let mut why: Vec<_> = why.into_iter().collect();
    why.sort_by_key(|w| std::cmp::Reverse(w.1));
    Err(format!("no layout fits here ({}): give it more reach, fewer halls or more rock", why.iter().take(3).map(|(e, n)| format!("{e} in {n} of {TRIES} draws")).collect::<Vec<_>>().join(", ")))
}

struct Draw<'a> {
    ask: &'a Ask,
    ground: &'a dyn Fn(Vec2) -> f32,
    wet: &'a dyn Fn(Vec2) -> bool,
    rng: Rng,
    plan: Plan,
}

impl Draw<'_> {
    fn draw(&mut self) -> Result<(), &'static str> {
        let ask = self.ask;
        let mut floor = ask.floor;
        let mut first = 0;
        for level in 0..ask.levels.max(1) {
            let n = if level == 0 { ask.halls.max(1) } else { (ask.halls.max(1) - 1).max(2) };
            let from = self.plan.nodes.len();
            if level == 0 {
                let r = self.hall_r();
                self.room(Room::Hall, on(ask.at, floor), r, level)?;
            } else {
                floor = self.step_down(level, floor)?;
            }
            // `step_down` leaves its landing last.
            let landing = self.plan.nodes.len() - 1;
            let mut here = vec![landing];
            for _ in 1..n {
                here.push(self.scatter(Room::Hall, floor, level)?);
            }
            self.join(&here)?;
            if level > 0 {
                self.ramp(first, from, &here)?;
            }
            first = from;
        }
        for k in 0..ask.ends {
            self.end(k)?;
        }
        let mut mouths = 0;
        if ask.balcony && ask.entrances > 0 {
            self.balcony()?;
            mouths += 1;
        }
        while mouths < ask.entrances {
            // From any hall of the upper level that has a way out.
            let halls = self.halls_on(0);
            let k = (self.rng.unit() * halls.len() as f32) as usize;
            let h = (0..halls.len()).map(|i| halls[(i + k) % halls.len()]).find(|&h| self.entrance(h).is_ok());
            h.ok_or("no way out to the day")?;
            mouths += 1;
        }
        self.sound()
    }

    fn halls_on(&self, level: u32) -> Vec<usize> {
        (0..self.plan.nodes.len()).filter(|&i| self.plan.nodes[i].room == Room::Hall && self.plan.nodes[i].level == level).collect()
    }

    fn hall_r(&mut self) -> f32 {
        self.ask.hall * self.rng.within(0.85, 1.2)
    }

    /// Whether a floor at `p` with a section of radius `r` over it keeps
    /// `cover` metres of rock over its roof, out to its walls.
    fn covered(&self, p: Vec3, r: f32, cover: f32) -> bool {
        let top = p.y + self.ask.tall * r + cover;
        let w = self.ask.wide * r;
        (self.ground)(xz(p)) >= top && (0..8).all(|k| (self.ground)(xz(p) + Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4) * w) >= top)
    }

    fn room(&mut self, room: Room, at: Vec3, r: f32, level: u32) -> Result<usize, &'static str> {
        if room != Room::Mouth && !self.covered(at, r, COVER) {
            return Err("too little rock over a room");
        }
        self.plan.nodes.push(Node { room, at, r, level });
        Ok(self.plan.nodes.len() - 1)
    }

    /// Whether a room of radius `r` at `p` stands clear of the level's
    /// others, with room for a passage and its pinch between them.
    fn apart(&self, p: Vec3, r: f32) -> bool {
        self.plan.nodes.iter().filter(|n| (n.at.y - p.y).abs() < self.ask.tall * n.r.max(r)).all(|n| xz(n.at).distance(xz(p)) > (n.r + r) * self.ask.wide + 2.0 * PINCH_M + 2.0)
    }

    /// Another room somewhere in reach on the level at `floor`.
    fn scatter(&mut self, room: Room, floor: f32, level: u32) -> Result<usize, &'static str> {
        for _ in 0..40 {
            let p = on(self.ask.at + self.rng.dir() * self.ask.reach * self.rng.unit().sqrt(), floor);
            let r = self.hall_r();
            if self.apart(p, r) && self.covered(p, r, COVER) {
                return self.room(room, p, r, level);
            }
        }
        Err("no place for a hall")
    }

    /// The next level down: a shaft from a brink off one of the halls above
    /// into the first hall of the level under it. Returns that level's floor.
    fn step_down(&mut self, level: u32, floor: f32) -> Result<f32, &'static str> {
        let ask = self.ask;
        let r = self.hall_r();
        let low = floor - ask.drop.max(ask.tall * r + 3.5);
        let above = self.halls_on(level - 1);
        for _ in 0..24 {
            let h = above[(self.rng.unit() * above.len() as f32) as usize % above.len()];
            let up = self.plan.nodes[h];
            let d = self.rng.dir();
            let brink_r = ask.radius * 1.1;
            let head = on(xz(up.at) + d * (up.r * ask.wide + brink_r * ask.wide + self.rng.within(4.0, 7.0)), floor);
            let foot = on(xz(head) + d * r * 0.3, low);
            // A brink is a stub off its hall, so only the other rooms count.
            let clear = self.plan.nodes.iter().enumerate().all(|(i, n)| i == h || (n.at.y - floor).abs() > 6.0 || xz(n.at).distance(xz(head)) > (n.r + brink_r) * ask.wide + 6.0);
            if !clear || !self.covered(head, brink_r, COVER) || !self.covered(foot, r, COVER) {
                continue;
            }
            let brink = self.room(Room::Brink, head, brink_r, level - 1)?;
            let line = self.line(xz(up.at), xz(head), 0.0, 0.0);
            self.link(Way::Passage, h, brink, line)?;
            let landing = self.room(Room::Hall, foot, r, level)?;
            self.plan.links.push(Link { way: Way::Shaft, a: brink, b: landing, line: vec![on(xz(head), low), on(xz(head), floor)], r: vec![ask.radius * 0.7; 2] });
            return Ok(low);
        }
        Err("no place for a shaft")
    }

    /// Join one level's halls: every one to the nearest already joined, and
    /// then round into a loop, so there is more than one way through.
    fn join(&mut self, halls: &[usize]) -> Result<(), &'static str> {
        let gap = |d: &Self, a: usize, b: usize| xz(d.plan.nodes[a].at).distance(xz(d.plan.nodes[b].at));
        let mut joined = vec![halls[0]];
        let mut pairs: Vec<(usize, usize)> = Vec::new();
        while joined.len() < halls.len() {
            let mut best: Option<(f32, usize, usize)> = None;
            for &a in &joined {
                for &b in halls.iter().filter(|h| !joined.contains(h)) {
                    let g = gap(self, a, b);
                    if best.is_none_or(|x| g < x.0) {
                        best = Some((g, a, b));
                    }
                }
            }
            let (_, a, b) = best.unwrap();
            joined.push(b);
            pairs.push((a, b));
        }
        if halls.len() >= 3 {
            // The shortest way not taken yet that keeps clear of the other
            // halls; one more where there are plenty.
            let mut more: Vec<(f32, usize, usize)> = Vec::new();
            for (i, &a) in halls.iter().enumerate() {
                for &b in &halls[i + 1..] {
                    let taken = pairs.iter().any(|&(x, y)| (x, y) == (a, b) || (y, x) == (a, b));
                    let (pa, pb) = (xz(self.plan.nodes[a].at), xz(self.plan.nodes[b].at));
                    let clear = halls.iter().filter(|&&h| h != a && h != b).all(|&h| {
                        let n = self.plan.nodes[h];
                        crate::util::seg_near3(on(pa, 0.0), on(pb, 0.0), on(xz(n.at), 0.0)).0.distance(on(xz(n.at), 0.0)) > n.r * self.ask.wide + 6.0
                    });
                    if !taken && clear {
                        more.push((gap(self, a, b), a, b));
                    }
                }
            }
            if more.is_empty() {
                return Err("no loop between the halls");
            }
            more.sort_by(|a, b| a.0.total_cmp(&b.0));
            pairs.extend(more.iter().take(1 + halls.len() / 5).map(|m| (m.1, m.2)));
        }
        for (a, b) in pairs {
            let (pa, pb) = (xz(self.plan.nodes[a].at), xz(self.plan.nodes[b].at));
            let wander = self.rng.within(3.0, 6.0);
            let line = self.line(pa, pb, wander, 0.0);
            self.link(Way::Passage, a, b, line)?;
        }
        Ok(())
    }

    /// The walking way between two levels: from a hall above to one below,
    /// the pair whose distance best suits the slope, bowed out to the side
    /// where the straight way would be too steep.
    fn ramp(&mut self, above: usize, from: usize, here: &[usize]) -> Result<(), &'static str> {
        let tops: Vec<usize> = (above..from).filter(|&i| self.plan.nodes[i].room == Room::Hall).collect();
        let mut pairs: Vec<(f32, usize, usize)> = Vec::new();
        for &a in &tops {
            for &b in here {
                let (na, nb) = (self.plan.nodes[a], self.plan.nodes[b]);
                let run = xz(na.at).distance(xz(nb.at)) - floor_to(&na, self.ask) - floor_to(&nb, self.ask);
                let want = (na.at.y - nb.at.y) / (MAX_SLOPE * 0.85);
                pairs.push(((run - want).abs() + self.rng.within(0.0, 15.0), a, b));
            }
        }
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, a, b) in pairs.into_iter().take(6) {
            if self.climb(Way::Ramp, a, b) {
                return Ok(());
            }
        }
        Err("no walkable way between levels")
    }

    /// Join two rooms at different heights with a way that can be walked,
    /// trying it straight and then bowed further and further to each side.
    fn climb(&mut self, way: Way, a: usize, b: usize) -> bool {
        let (pa, pb) = (xz(self.plan.nodes[a].at), xz(self.plan.nodes[b].at));
        let gap = pa.distance(pb);
        let side = if self.rng.unit() < 0.5 { 1.0 } else { -1.0 };
        for bow in [0.0, 0.2, -0.2, 0.4, -0.4, 0.65, -0.65, 0.9, -0.9] {
            let line = self.line(pa, pb, 2.0, gap * bow * side);
            if self.link(way, a, b, line).is_ok() {
                if self.clear(self.plan.links.len() - 1) {
                    return true;
                }
                self.plan.links.pop();
            }
        }
        false
    }

    /// A room at the end of a pinched way off one of the halls, the last of
    /// them on the lowest level.
    fn end(&mut self, k: u32) -> Result<(), &'static str> {
        let ask = self.ask;
        let level = (ask.levels.max(1) - 1).saturating_sub(k % ask.levels.max(1));
        let halls = self.halls_on(level);
        for _ in 0..60 {
            let h = halls[(self.rng.unit() * halls.len() as f32) as usize % halls.len()];
            let n = self.plan.nodes[h];
            let r = ask.hall * self.rng.within(1.0, 1.25);
            let p = on(xz(n.at) + self.rng.dir() * ((n.r + r) * ask.wide + 2.0 * PINCH_M + self.rng.within(4.0, 16.0)), n.at.y);
            if !self.apart(p, r) || !self.covered(p, r, COVER) {
                continue;
            }
            let e = self.room(Room::End, p, r, level)?;
            let line = self.line(xz(n.at), xz(p), 3.0, 0.0);
            if self.link(Way::Passage, h, e, line).is_ok() {
                if self.clear(self.plan.links.len() - 1) && self.free(e) {
                    return Ok(());
                }
                self.plan.links.pop();
            }
            self.plan.nodes.pop();
        }
        Err("no place for an end room")
    }

    /// A way in that comes out high in a hall's wall: from a mouth to a fork
    /// level with the balcony, and from the fork down to another hall.
    fn balcony(&mut self) -> Result<(), &'static str> {
        let ask = self.ask;
        let mut halls = self.halls_on(0);
        if halls.len() < 2 {
            return Err("a balcony needs two halls");
        }
        halls.sort_by(|&a, &b| self.plan.nodes[b].r.total_cmp(&self.plan.nodes[a].r));
        for t in 0..36 {
            // The biggest halls first.
            let h = halls[(t / 12).min(halls.len() - 1)];
            let n = self.plan.nodes[h];
            let up = n.at.y + ask.tall * n.r * 0.42;
            let d = self.rng.dir();
            let r = ask.radius * 1.25;
            let fork = on(xz(n.at) + d * (n.r * ask.wide + r * ask.wide + self.rng.within(8.0, 14.0)), up);
            let clear = self.plan.nodes.iter().enumerate().all(|(i, o)| i == h || xz(o.at).distance(xz(fork)) > (o.r + r) * ask.wide + 4.0);
            if !clear || !self.covered(fork, r, COVER) {
                continue;
            }
            let (nodes, links) = (self.plan.nodes.len(), self.plan.links.len());
            let f = self.room(Room::Fork, fork, r, 0)?;
            let ledge = on(xz(n.at) + d * n.r * ask.wide * 0.9, up);
            self.plan.nodes.push(Node { room: Room::Ledge, at: ledge, r: ask.radius, level: 0 });
            let line = self.line(xz(fork), xz(ledge), 0.0, 0.0);
            let mut ok = self.link(Way::Balcony, f, f + 1, line).is_ok() && self.clear(links);
            if ok {
                let mut down: Vec<usize> = halls.iter().copied().filter(|&o| o != h).collect();
                down.sort_by(|&a, &b| xz(self.plan.nodes[a].at).distance(xz(fork)).total_cmp(&xz(self.plan.nodes[b].at).distance(xz(fork))));
                ok = down.into_iter().any(|o| self.climb(Way::Ramp, f, o)) && self.entrance(f).is_ok();
            }
            if ok {
                return Ok(());
            }
            self.plan.nodes.truncate(nodes);
            self.plan.links.truncate(links);
        }
        Err("no place for a balcony")
    }

    /// A way out to the day from room `h`: the shortest that climbs no
    /// steeper than it can be walked, stays under rock until its last few
    /// metres, comes out dry and well away from the other mouths.
    fn entrance(&mut self, h: usize) -> Result<(), &'static str> {
        let (ask, n) = (self.ask, self.plan.nodes[h]);
        let r = ask.radius * 1.1;
        let from = floor_to(&n, ask);
        let turn = self.rng.unit() * std::f32::consts::TAU;
        let mut found: Vec<(f32, Vec2, f32, f32)> = Vec::new();
        for k in 0..48 {
            let d = Vec2::from_angle(turn + k as f32 / 48.0 * std::f32::consts::TAU);
            for slope in [-0.16f32, -0.08, 0.0, 0.08, 0.16, 0.24, 0.31, 0.37] {
                let mut roofed = from;
                let mut s = from;
                while s < ask.reach * 2.5 {
                    let p = xz(n.at) + d * s;
                    let y = n.at.y + slope * (s - from);
                    let g = (self.ground)(p);
                    if g <= y + r * 0.35 {
                        // Level with the ground outside, a cliff's foot or a
                        // hillside, rather than over it or under it.
                        let out = (1..=3).map(|k| (self.ground)(p + d * k as f32)).fold(g, f32::min);
                        let level = (out - n.at.y) / (s + 1.5 - from);
                        let fits = s - roofed <= MOUTH_RUN && s - from > 2.0 * PINCH_M && !(self.wet)(p) && (level - slope).abs() < 0.1 && level.abs() < MAX_SLOPE;
                        let slope = level;
                        let far = self.plan.nodes.iter().filter(|m| m.room == Room::Mouth).all(|m| xz(m.at).distance(p) > ask.reach * 0.6);
                        if fits && far {
                            found.push((s * (1.0 + 0.3 * self.rng.unit()), d, s, slope));
                        }
                        break;
                    }
                    if g >= y + ask.tall * r + COVER {
                        roofed = s;
                    } else if s - roofed > MOUTH_RUN {
                        break;
                    }
                    s += 1.0;
                }
            }
        }
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        for &(_, d, s, slope) in found.iter().take(24) {
            // A little past the last of the rock, so it opens clean.
            let end = s + 1.5;
            let at = on(xz(n.at) + d * end, n.at.y + slope * (end - from));
            self.plan.nodes.push(Node { room: Room::Mouth, at, r, level: n.level });
            let line = self.line(xz(n.at), xz(at), 0.0, 0.0);
            let m = self.plan.nodes.len() - 1;
            if self.link(Way::Entrance, h, m, line).is_ok() {
                if self.clear(self.plan.links.len() - 1) {
                    return Ok(());
                }
                self.plan.links.pop();
            }
            self.plan.nodes.pop();
        }
        Err("no way out to the day")
    }

    /// A line across the land from `a` to `b`, a point every metre and a
    /// half, wandering up to `wander` metres off it and bowed `bow` metres
    /// to the side in the middle.
    fn line(&mut self, a: Vec2, b: Vec2, wander: f32, bow: f32) -> Vec<Vec2> {
        let len = a.distance(b).max(0.1);
        let dir = (b - a) / len;
        let side = Vec2::new(-dir.y, dir.x);
        let salt = hash32(self.rng.0 ^ 0x51ed);
        self.rng.unit();
        let steps = ((len + bow.abs() * 1.5) / 1.5).ceil().max(2.0) as usize;
        (0..=steps)
            .map(|k| {
                let t = k as f32 / steps as f32;
                let arch = (t * std::f32::consts::PI).sin();
                let off = perlin2(t * len * 0.035, 2.3, salt) * 1.7 * wander.min(len * 0.12);
                a + dir * (len * t) + side * (off * arch + bow * arch)
            })
            .collect()
    }

    /// Lay a way along `line` between two rooms: level inside each room,
    /// climbing evenly between them, pinched before each hall and opening
    /// out and closing in between.
    fn link(&mut self, way: Way, a: usize, b: usize, line: Vec<Vec2>) -> Result<(), &'static str> {
        let (ask, na, nb) = (self.ask, self.plan.nodes[a], self.plan.nodes[b]);
        let mut along = vec![0.0];
        for w in line.windows(2) {
            along.push(along.last().unwrap() + w[0].distance(w[1]));
        }
        let total = *along.last().unwrap();
        let inside = |n: &Node| if matches!(n.room, Room::Mouth | Room::Ledge) { 0.0 } else { floor_to(n, ask) };
        let (s0, s1) = (inside(&na), total - inside(&nb));
        let rise = nb.at.y - na.at.y;
        if rise.abs() > 0.01 && (s1 - s0 < 3.0 || rise.abs() / (s1 - s0) > MAX_SLOPE) {
            return Err("too steep");
        }
        let salt = hash32(self.rng.0 ^ 0x77);
        let big = |n: &Node| matches!(n.room, Room::Hall | Room::End);
        let r = along
            .iter()
            .map(|&s| {
                let mut open = 1.0f32;
                if big(&na) {
                    open = open.min(smoothstep(PINCH_M, PINCH_M * 1.9, s - s0));
                }
                if big(&nb) {
                    open = open.min(smoothstep(PINCH_M, PINCH_M * 1.9, s1 - s));
                }
                let swing = 1.0 + 0.3 * perlin2(s * 0.06, 7.7, salt).clamp(-0.6, 1.0);
                ask.radius * (PINCH + (swing - PINCH) * open)
            })
            .collect();
        let line = line.iter().zip(&along).map(|(p, &s)| on(*p, na.at.y + rise * if s1 > s0 { ((s - s0) / (s1 - s0)).clamp(0.0, 1.0) } else { 0.5 })).collect();
        self.plan.links.push(Link { way, a, b, line, r });
        Ok(())
    }

    /// Whether two pieces of the cave, each a floor and a radius, keep rock
    /// between them, or meet on one floor.
    fn agree(&self, p: Vec3, pr: f32, q: Vec3, qr: f32) -> bool {
        let ask = self.ask;
        if xz(p).distance_squared(xz(q)) > ((pr + qr) * ask.wide + 1.0).powi(2) {
            return true;
        }
        p.y > q.y + ask.tall * qr + BETWEEN || q.y > p.y + ask.tall * pr + BETWEEN || (p.y - q.y).abs() < 0.3
    }

    /// Whether link `k` keeps clear of every way and room it doesn't join.
    fn clear(&self, k: usize) -> bool {
        let (ask, nodes) = (self.ask, &self.plan.nodes);
        let l = &self.plan.links[k];
        if l.way == Way::Shaft {
            return true;
        }
        // Beside a room both ways lead to, they are in it or next to it.
        let near = |n: usize, p: Vec3| {
            let n = nodes[n];
            (n.at.y - p.y).abs() < ask.tall * n.r && xz(n.at).distance(xz(p)) < n.r * ask.wide + PINCH_M
        };
        for (i, n) in nodes.iter().enumerate() {
            // A ledge stands in the wall of its hall on purpose.
            if i == l.a || i == l.b || matches!(n.room, Room::Ledge | Room::Mouth) {
                continue;
            }
            let hall = l.way == Way::Balcony;
            if !hall && !l.line.iter().zip(&l.r).all(|(p, r)| self.agree(*p, *r, n.at, n.r)) {
                return false;
            }
        }
        for (j, o) in self.plan.links.iter().enumerate() {
            if j == k {
                continue;
            }
            let shared: Vec<usize> = [l.a, l.b].into_iter().filter(|n| *n == o.a || *n == o.b).collect();
            if o.way == Way::Shaft {
                let (foot, head) = (o.line[0], o.line[1]);
                let hit = l.line.iter().zip(&l.r).any(|(p, r)| p.y < head.y - 0.5 && p.y + ask.tall * r > foot.y && xz(*p).distance(xz(foot)) < r * ask.wide + o.r[0] + 1.0);
                if hit && shared.is_empty() {
                    return false;
                }
                continue;
            }
            for (p, pr) in l.line.iter().zip(&l.r) {
                if shared.iter().any(|&n| near(n, *p)) {
                    continue;
                }
                for (q, qr) in o.line.iter().zip(&o.r) {
                    if !shared.iter().any(|&n| near(n, *q)) && !self.agree(*p, *pr, *q, *qr) {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// Whether room `n` keeps clear of every way that doesn't lead to it.
    fn free(&self, n: usize) -> bool {
        let r = self.plan.nodes[n];
        self.plan.links.iter().filter(|l| l.a != n && l.b != n && l.way != Way::Shaft).all(|l| l.line.iter().zip(&l.r).all(|(p, pr)| self.agree(*p, *pr, r.at, r.r)))
    }

    /// The whole plan measured once more.
    fn sound(&self) -> Result<(), &'static str> {
        for (k, l) in self.plan.links.iter().enumerate() {
            if !self.clear(k) {
                return Err("two ways break into each other");
            }
            let mouth = xz(self.plan.nodes[l.b].at);
            for (p, r) in l.line.iter().zip(&l.r) {
                let out = l.way == Way::Entrance && xz(*p).distance(mouth) < MOUTH_RUN + 3.0;
                if l.way != Way::Shaft && !out && !self.covered(*p, *r, ROOF_LEAST) {
                    return Err("too little rock over a passage");
                }
            }
        }
        Ok(())
    }
}

/// Rock over a passage out to its walls, metres, a little less than over the
/// middle of a room (`COVER`), since the land may slope across it.
pub const ROOF_LEAST: f32 = 1.5;

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(levels: u32) -> Ask {
        Ask { at: Vec2::new(300.0, 300.0), reach: 80.0, floor: 40.0, levels, drop: 14.0, halls: 4, ends: 2, entrances: 2, balcony: true, radius: 2.2, hall: 6.5, wide: 1.25, tall: 2.1 }
    }

    /// A broad hill standing out of a plain, with folds in it.
    fn hill(p: Vec2) -> f32 {
        let d = p.distance(Vec2::new(300.0, 300.0));
        38.0 + 42.0 * smoothstep(220.0, 60.0, d) + 4.0 * perlin2(p.x * 0.015, p.y * 0.015, 5)
    }

    fn each(levels: u32, f: impl Fn(&Ask, &Plan, u32)) {
        for seed in 0..24 {
            let a = ask(levels);
            let p = plan(&a, seed * 7919 + 1, &hill, &|_| false).unwrap_or_else(|e| panic!("seed {seed}, {levels} levels: {e}"));
            f(&a, &p, seed);
        }
    }

    #[test]
    fn the_same_seed_lays_the_same_cave() {
        let p = |s| format!("{:?}", plan(&ask(2), s, &hill, &|_| false).unwrap());
        assert_eq!(p(3), p(3));
        assert_ne!(p(3), p(4));
    }

    /// Every room can be walked to from every mouth, without the shafts.
    #[test]
    fn every_room_is_walked_to_from_the_day() {
        for levels in 1..=3 {
            each(levels, |_, p, seed| {
                let mut seen = vec![false; p.nodes.len()];
                let mut todo = vec![p.nodes.iter().position(|n| n.room == Room::Mouth).unwrap()];
                while let Some(n) = todo.pop() {
                    if std::mem::replace(&mut seen[n], true) {
                        continue;
                    }
                    todo.extend(p.links.iter().filter(|l| l.way != Way::Shaft).filter_map(|l| if l.a == n { Some(l.b) } else if l.b == n { Some(l.a) } else { None }));
                }
                assert!(seen.iter().all(|s| *s), "seed {seed}, {levels} levels: {:?}", p.nodes.iter().zip(&seen).filter(|(_, s)| !**s).collect::<Vec<_>>());
            });
        }
    }

    #[test]
    fn floors_can_be_walked_and_shafts_are_straight() {
        each(2, |_, p, seed| {
            for l in &p.links {
                for w in l.line.windows(2) {
                    let run = xz(w[0]).distance(xz(w[1]));
                    if l.way == Way::Shaft {
                        assert_eq!(run, 0.0);
                    } else {
                        assert!((w[1].y - w[0].y).abs() <= MAX_SLOPE * run + 1e-3, "seed {seed}: {l:?}");
                    }
                }
                // A way begins and ends on the floors of its rooms.
                if l.way != Way::Shaft {
                    assert!(l.line[0].distance(p.nodes[l.a].at) < 0.1 && l.line.last().unwrap().distance(p.nodes[l.b].at) < 0.1);
                }
            }
        });
    }

    #[test]
    fn roofs_keep_rock_over_them() {
        each(2, |a, p, seed| {
            for n in p.nodes.iter().filter(|n| !matches!(n.room, Room::Mouth | Room::Ledge)) {
                assert!(hill(xz(n.at)) >= n.at.y + a.tall * n.r + COVER, "seed {seed}: {n:?}");
            }
            for l in p.links.iter().filter(|l| l.way != Way::Shaft) {
                let mouth = p.nodes[l.b];
                for (q, r) in l.line.iter().zip(&l.r) {
                    if mouth.room == Room::Mouth && xz(*q).distance(xz(mouth.at)) < MOUTH_RUN + 3.0 {
                        continue;
                    }
                    assert!(hill(xz(*q)) >= q.y + a.tall * r + ROOF_LEAST, "seed {seed}: {:?} at {q}", l.way);
                }
            }
        });
    }

    #[test]
    fn it_has_what_was_asked_for() {
        each(2, |a, p, seed| {
            let count = |r: Room| p.nodes.iter().filter(|n| n.room == r).count();
            assert_eq!((count(Room::Hall), count(Room::End), count(Room::Mouth), count(Room::Ledge)), (7, 2, 2, 1), "seed {seed}");
            assert_eq!(p.links.iter().filter(|l| l.way == Way::Shaft).count(), 1);
            // More ways than it takes to join the rooms: there are loops.
            assert!(p.links.len() > p.nodes.len(), "seed {seed}: {} ways, {} rooms", p.links.len(), p.nodes.len());
            // A mouth is where the land comes down to the floor.
            for m in p.nodes.iter().filter(|n| n.room == Room::Mouth) {
                assert!((hill(xz(m.at)) - m.at.y).abs() < 1.2, "seed {seed}: {m:?} under {}", hill(xz(m.at)));
            }
            // The way into each hall is tighter than the passage behind it.
            for l in p.links.iter().filter(|l| l.way == Way::Passage && p.nodes[l.b].room != Room::Brink) {
                let wall = p.nodes[l.a].r * a.wide;
                let k = l.line.iter().position(|q| xz(*q).distance(xz(l.line[0])) > wall + 1.0).unwrap();
                assert!(l.r[k] < a.radius * 0.8, "seed {seed}: {}", l.r[k]);
            }
        });
    }

    /// The carved hollow itself, walked over on foot from one mouth: a body
    /// 1.75 m tall and half a metre wide, stepping up half a metre at most,
    /// reaches the middle of every room, and the other mouth.
    #[test]
    fn the_carved_cave_is_walked_from_end_to_end() {
        use crate::world::cave::{at, Cave, CavePacingRt, CaveShapeRt};
        let shape = CaveShapeRt { wide: 1.0, tall: 1.25, floor: 0.55, tilt: 0.22, rough: 0.26, grain: 0.3, bench: 0.0, bench_at: 0.0, vault: false };
        let kind = Cave { name: "t".into(), shape, pacing: CavePacingRt { squeeze: 0.8, swell: 1.9, every: 34.0, rooms: 0.6 }, wall: 0, floor: 0, lining: 0, grows: Vec::new(), bays: None };
        for seed in 1..=10 {
            let p = plan(&ask(2), seed, &hill, &|_| false).unwrap();
            let tubes = p.tubes(shape.floor, 1, [0; 2], seed);
            // The tubes over each 8 m square.
            let mut near: std::collections::HashMap<(i32, i32), Vec<&Tube>> = Default::default();
            for t in &tubes {
                let r = kind.reach(t);
                let c = |v: f32| (v / 8.0).floor() as i32;
                for x in c(t.a.x.min(t.b.x) - r)..=c(t.a.x.max(t.b.x) + r) {
                    for z in c(t.a.z.min(t.b.z) - r)..=c(t.a.z.max(t.b.z) + r) {
                        near.entry((x, z)).or_default().push(t);
                    }
                }
            }
            let open = |q: Vec3| q.y > hill(xz(q)) || near.get(&((q.x / 8.0).floor() as i32, (q.z / 8.0).floor() as i32)).is_some_and(|l| l.iter().any(|t| at(t, &kind, q, seed).is_some_and(|a| a.e < 1.0)));
            // Cells a quarter metre tall and half a metre across, walked
            // from a few metres in, where there is a floor on both sides.
            let way = p.links.iter().find(|l| l.way == Way::Entrance).unwrap();
            let start = way.line[way.line.len() - 5];
            let mut seen = std::collections::HashSet::new();
            let mut todo = vec![((start.x * 2.0) as i32, (start.y * 4.0).round() as i32, (start.z * 2.0) as i32)];
            while let Some((x, y, z)) = todo.pop() {
                if !seen.insert((x, y, z)) || seen.len() > 400_000 {
                    continue;
                }
                for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, nz) = (x + dx, z + dz);
                    let cell = |k: i32| open(Vec3::new(nx as f32 * 0.5, (k as f32 + 0.5) * 0.25, nz as f32 * 0.5));
                    // The ground it would stand on, in a step up or down.
                    let Some(foot) = (y - 2..=y + 2).rev().find(|&k| cell(k) && !cell(k - 1)) else { continue };
                    let on = Vec3::new(nx as f32 * 0.5, foot as f32 * 0.25, nz as f32 * 0.5);
                    // Not off over the hill once out of the mouth.
                    let outside = on.y > hill(xz(on)) - 0.5 && p.nodes.iter().filter(|n| n.room == Room::Mouth).all(|n| n.at.distance(on) > 8.0);
                    if !outside && (foot..foot + 7).all(cell) {
                        todo.push((nx, foot, nz));
                    }
                }
            }
            for n in p.nodes.iter().filter(|n| n.room != Room::Brink) {
                // A balcony's lip is wherever the hall's rough wall is.
                let by = if n.room == Room::Ledge { 3.5 } else { 1.6 };
                let there = seen.iter().any(|&(x, y, z)| {
                    let q = Vec3::new(x as f32 * 0.5, y as f32 * 0.25, z as f32 * 0.5);
                    q.distance(n.at) < by && (q.y - n.at.y).abs() < 1.0
                });
                assert!(there, "seed {seed}: never reached {n:?} ({} places walked)", seen.len());
            }
        }
    }

    #[test]
    fn flat_thin_ground_says_why() {
        let e = plan(&ask(2), 1, &|_| 45.0, &|_| false).unwrap_err();
        assert!(e.contains("too little rock over a room"), "{e}");
    }
}
