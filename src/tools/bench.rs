//! The benchmark routes (--bench, --bench-route), windowed or headless.

use crate::game::Game;
use glam::{Vec2, Vec3};

/// Which way the camera goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// From the spawn point inland, a climb, and a pass along the coast: fast,
    /// high and streaming all the way.
    Fly,
    /// Once round a loop 50 m across at eye height and a jog's pace, starting
    /// at the spawn (or `--ground`), looking about as it goes. On Hemlow's
    /// spawn that is the West Field, with sheep, horses and cattle round it:
    /// the creatures, grass and sound that a flight high over them misses.
    Field,
    /// A race on autopilot (`--bench-route race`, windowed): the camera is
    /// the race's own, a bot drives the player's kart, and the run ends when
    /// everyone is home. For the hitches that only show in a race.
    Race,
    /// Five seconds walking (5 m/s, the player's pace) straight on from
    /// `--ground` the way `--look` faces, at eye height, glancing about 17
    /// degrees either side. For measuring a place on foot.
    Walk,
    /// Five seconds of wingsuit flight (20 m/s) straight on from `--ground`
    /// the way `--look` faces, 60 m over the ground at the start, pitched
    /// down 15 degrees. For measuring a place from the air.
    Glide,
    /// (An atlas) a glide 30 m over the ground at 20 m/s round every corner
    /// where four tiles meet, 120 m out, and along the seam from one to the
    /// next: the places that hold the most tiles near at once.
    Corners,
    /// (An atlas) a flight at 80 m/s from the spawn over the middle of every
    /// tile, row by row, 70 m over the highest ground just ahead: tiles
    /// promoted and let go all the way (notes/UBERWORLD_PLAN.md).
    Atlas,
}

/// The walk's and the glide's pace, m/s, and the glide's height over the
/// ground where it starts, m.
const WALK_SPEED: f32 = 5.0;
const GLIDE_SPEED: f32 = 20.0;
const GLIDE_HEIGHT: f32 = 60.0;
/// The corners route's pace, m/s, height over the ground, m, and the radius
/// of its loop round each corner, m; the atlas flight's pace and height.
const CORNER_SPEED: f32 = 20.0;
const CORNER_HEIGHT: f32 = 30.0;
const CORNER_R: f32 = 120.0;
const ATLAS_SPEED: f32 = 80.0;
const ATLAS_HEIGHT: f32 = 70.0;

impl Route {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "fly" => Some(Route::Fly),
            "field" => Some(Route::Field),
            "race" => Some(Route::Race),
            "walk" => Some(Route::Walk),
            "glide" => Some(Route::Glide),
            "corners" => Some(Route::Corners),
            "atlas" => Some(Route::Atlas),
            _ => None,
        }
    }
}

/// A fixed camera route and the frame times along it.
pub struct Bench {
    pub route: Route,
    pub t: f32,
    pub start: Vec3,
    pub times: Vec<f32>,
    /// The step the world moved by each frame, ms (windowed only; headless
    /// moves by a fixed step). Under vsync this is what the motion follows, so
    /// how much it changes frame to frame is how much the motion judders.
    pub steps: Vec<f32>,
    pub duration: f32,
    pub loading_frames: u32,
    pub max_queue: usize,
    /// Whether the race's autopilot has been switched on (`Route::Race`).
    pub piloted: bool,
    /// The heading the walk and the glide keep, radians (the player's yaw
    /// at the start).
    pub yaw: f32,
    /// The corners' and the atlas flight's way, atlas metres, gone along at
    /// an even pace (`prepare`).
    pub path: Vec<Vec2>,
    /// Each windowed frame's work and wait for the display, ms.
    pub work: Vec<(f32, f32)>,
    /// The slowest frames' work, wait and parts (`trace::line`), kept as they
    /// come so a long run doesn't hold a line for every frame.
    pub worst: Vec<(f32, f32, String)>,
}

/// Slow frames kept with their parts.
const WORST: usize = 16;

impl Bench {
    pub fn new(start: Vec3, route: Route) -> Self {
        Self {
            route,
            t: 0.0,
            start,
            times: Vec::new(),
            steps: Vec::new(),
            duration: if matches!(route, Route::Walk | Route::Glide) { 5.0 } else { 30.0 },
            loading_frames: 0,
            max_queue: 0,
            piloted: false,
            yaw: 0.0,
            path: Vec::new(),
            work: Vec::new(),
            worst: Vec::new(),
        }
    }

    /// Take the player's heading, and lay out the corners' or the atlas
    /// flight's way over the tiles loaded, with the run as long as the way
    /// takes. On a single world, or an atlas with no four-way corner, those
    /// two say so and walk the field loop instead.
    pub fn prepare(&mut self, game: &Game) {
        self.yaw = game.player.yaw;
        if !matches!(self.route, Route::Corners | Route::Atlas) {
            return;
        }
        let tiles: Vec<(Vec2, f32)> = game.generator().worlds().iter().map(|(w, at)| (*at, w.f.size)).collect();
        self.path = if self.route == Route::Corners { corners_path(&tiles) } else { atlas_path(&tiles, Vec2::new(self.start.x, self.start.z)) };
        if self.path.len() < 2 {
            eprintln!("bench: no {:?} route here (it needs an atlas with a four-way corner); walking the field loop", self.route);
            self.route = Route::Field;
            self.path.clear();
            return;
        }
        let speed = if self.route == Route::Corners { CORNER_SPEED } else { ATLAS_SPEED };
        self.duration = path_length(&self.path) / speed;
    }

    /// A windowed frame's work, its wait for the display and its parts.
    pub fn frame(&mut self, work: f32, wait: f32, parts: impl FnOnce() -> String) {
        self.work.push((work, wait));
        let total = work + wait;
        if self.worst.len() < WORST || total > self.worst.last().map_or(0.0, |w| w.0 + w.1) {
            self.worst.push((work, wait, parts()));
            self.worst.sort_by(|a, b| (b.0 + b.1).total_cmp(&(a.0 + a.1)));
            self.worst.truncate(WORST);
        }
    }
    pub fn camera(&self, game: &Game) -> (Vec3, f32, f32) {
        let t = self.t / self.duration;
        if self.route == Route::Field {
            return self.field(game, t);
        }
        if matches!(self.route, Route::Walk | Route::Glide) {
            return self.straight(game);
        }
        if matches!(self.route, Route::Corners | Route::Atlas) {
            return self.along(game, t);
        }
        let w = game.generator().spec.size_m;
        let a = self.start;
        let centre = Vec3::new(w * 0.45, a.y + 25.0, w * 0.5);
        // Out toward the middle of the island, then circle back along the coast.
        let p = if t < 0.4 {
            a.lerp(centre, t / 0.4) + Vec3::Y * 3.0
        } else {
            let u = (t - 0.4) / 0.6;
            let ang = u * std::f32::consts::TAU * 0.6;
            let r = w * 0.32;
            centre + Vec3::new(ang.cos() * r * 0.9, -10.0 + 8.0 * (ang * 2.0).sin(), ang.sin() * r)
        };
        let ahead = if t < 0.4 { centre - a } else { Vec3::new(-(t * 10.0).sin(), -0.2, (t * 10.0).cos()) };
        let yaw = (-ahead.x).atan2(-ahead.z);
        (p, yaw, -0.18)
    }
    /// The field loop at `t` (0 to 1 over the run).
    fn field(&self, game: &Game, t: f32) -> (Vec3, f32, f32) {
        const R: f32 = 25.0;
        let ang = t * std::f32::consts::TAU;
        let a = self.start;
        // Round a centre R east of the start.
        let (x, z) = (a.x + R - R * ang.cos(), a.z - R * ang.sin());
        let y = game.generator().ground_under(x, z) + 1.7;
        let along = Vec3::new(ang.sin(), 0.0, -ang.cos());
        // Look from side to side as it goes, about 35 degrees either way.
        let sway = 0.6 * (ang * 5.0).sin();
        let yaw = (-along.x).atan2(-along.z) + sway;
        (Vec3::new(x, y, z), yaw, -0.06)
    }

    /// The corners' or the atlas flight's camera at `t` (0 to 1 over the run):
    /// along the way, looking where it goes, high enough over the ground at
    /// the camera and ahead of it.
    fn along(&self, game: &Game, t: f32) -> (Vec3, f32, f32) {
        let (p, dir) = point_along(&self.path, t * path_length(&self.path));
        let corners = self.route == Route::Corners;
        let (look, over, pitch) = if corners { (40.0, CORNER_HEIGHT, -0.25) } else { (200.0, ATLAS_HEIGHT, -0.18) };
        let g = game.generator();
        let ground = [0.0, 0.5, 1.0].iter().map(|k| { let q = p + dir * look * k; g.ground_under(q.x, q.y) }).fold(f32::MIN, f32::max);
        let yaw = (-dir.x).atan2(-dir.y);
        (Vec3::new(p.x, ground + over, p.y), yaw, pitch)
    }

    /// The walk or the glide at `self.t` seconds.
    fn straight(&self, game: &Game) -> (Vec3, f32, f32) {
        let walk = self.route == Route::Walk;
        let dir = Vec3::new(-self.yaw.sin(), 0.0, -self.yaw.cos());
        let speed = if walk { WALK_SPEED } else { GLIDE_SPEED };
        let p = self.start + dir * speed * self.t;
        let g = game.generator();
        let y = if walk {
            g.ground_under(p.x, p.z) + 1.7
        } else {
            // Level at 60 m over the start's ground, but never under 20 m
            // over the ground below.
            (g.ground_under(self.start.x, self.start.z) + GLIDE_HEIGHT).max(g.ground_under(p.x, p.z) + 20.0)
        };
        let sway = if walk { 0.3 * (self.t * 1.3).sin() } else { 0.0 };
        let pitch = if walk { -0.06 } else { -15f32.to_radians() };
        (Vec3::new(p.x, y, p.z), self.yaw + sway, pitch)
    }

    pub fn report(&self) -> serde_json::Value {
        let mut v = self.times.clone();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let n = v.len().max(1);
        let pct = |p: f32| v.get(((n as f32 * p) as usize).min(n.saturating_sub(1))).copied().unwrap_or(0.0);
        let avg = v.iter().sum::<f32>() / n as f32;
        let mut out = serde_json::json!({
            "frames": v.len(),
            "avg_ms": avg,
            "p50_ms": pct(0.5),
            "p95_ms": pct(0.95),
            "p99_ms": pct(0.99),
            "max_ms": v.last().copied().unwrap_or(0.0),
            "over_16ms": v.iter().filter(|&&t| t > 16.0).count(),
            "frames_still_loading": self.loading_frames,
            "max_queue": self.max_queue,
        });
        if !self.work.is_empty() {
            let mut w: Vec<f32> = self.work.iter().map(|f| f.0).collect();
            w.sort_by(|a, b| a.total_cmp(b));
            let m = w.len();
            let med = w[m / 2];
            out["work_p50_ms"] = med.into();
            out["work_p99_ms"] = w[(m * 99 / 100).min(m - 1)].into();
            // A frame with twice the usual work shows as a hitch at any frame
            // rate, though at 140 fps it never reaches the 16 ms of `trace`.
            out["work_over_2x_median"] = w.iter().filter(|&&x| x > 2.0 * med).count().into();
            // Frames held up by the display or the GPU rather than by work.
            out["wait_over_8ms"] = self.work.iter().filter(|f| f.1 > 8.0).count().into();
            out["frames_over_12ms"] = self.work.iter().filter(|f| f.0 + f.1 > 12.0).count().into();
            out["worst"] = self.worst.iter().map(|(work, wait, l)| format!("{work:.1} work {wait:.1} wait: {l}")).collect::<Vec<_>>().into();
        }
        if self.steps.len() > 1 {
            // The mean change in step from one frame to the next: 0 is
            // perfectly even motion.
            let jumps: Vec<f32> = self.steps.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
            let mut s = self.steps.clone();
            s.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let m = s.len();
            out["step_p05_ms"] = s[m / 20].into();
            out["step_p95_ms"] = s[(m * 19 / 20).min(m - 1)].into();
            out["step_jump_ms"] = (jumps.iter().sum::<f32>() / jumps.len() as f32).into();
        }
        out
    }
}

/// Every point where four tiles meet, north to south and then west to east.
pub fn four_way_corners(tiles: &[(Vec2, f32)]) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = Vec::new();
    for (at, size) in tiles {
        for c in [*at, *at + Vec2::new(*size, 0.0), *at + Vec2::new(0.0, *size), *at + Vec2::splat(*size)] {
            let meet = tiles.iter().filter(|(a, s)| [*a, *a + Vec2::new(*s, 0.0), *a + Vec2::new(0.0, *s), *a + Vec2::splat(*s)].iter().any(|k| k.distance(c) < 1.0)).count();
            if meet == 4 && !out.iter().any(|o| o.distance(c) < 1.0) {
                out.push(c);
            }
        }
    }
    out.sort_by(|a, b| (a.y, a.x).partial_cmp(&(b.y, b.x)).unwrap());
    out
}

/// Once round each four-way corner, `CORNER_R` out and starting east of it,
/// then straight on to the next.
fn corners_path(tiles: &[(Vec2, f32)]) -> Vec<Vec2> {
    let mut out = Vec::new();
    for c in four_way_corners(tiles) {
        for k in 0..=48 {
            let a = k as f32 / 48.0 * std::f32::consts::TAU;
            out.push(c + Vec2::new(a.cos(), -a.sin()) * CORNER_R);
        }
    }
    out
}

/// From `start` over the middle of every tile, row by row from the north,
/// west to east on the first row, east to west on the next, and so on, then
/// back to where it began. Empty for a single world.
fn atlas_path(tiles: &[(Vec2, f32)], start: Vec2) -> Vec<Vec2> {
    if tiles.len() < 2 {
        return Vec::new();
    }
    let mut mids: Vec<Vec2> = tiles.iter().map(|(at, s)| *at + Vec2::splat(s * 0.5)).collect();
    mids.sort_by(|a, b| (a.y, a.x).partial_cmp(&(b.y, b.x)).unwrap());
    let mut rows: Vec<Vec<Vec2>> = Vec::new();
    for m in mids {
        match rows.last_mut() {
            Some(r) if (r[0].y - m.y).abs() < 1.0 => r.push(m),
            _ => rows.push(vec![m]),
        }
    }
    let mut out = vec![start];
    for (i, mut r) in rows.into_iter().enumerate() {
        if i % 2 == 1 {
            r.reverse();
        }
        out.extend(r);
    }
    out.push(start);
    out
}

fn path_length(path: &[Vec2]) -> f32 {
    path.windows(2).map(|w| w[0].distance(w[1])).sum()
}

/// The point `d` metres along `path`, and the way it is heading there.
fn point_along(path: &[Vec2], mut d: f32) -> (Vec2, Vec2) {
    for w in path.windows(2) {
        let len = w[0].distance(w[1]);
        if len < 1e-3 {
            continue;
        }
        let dir = (w[1] - w[0]) / len;
        if d <= len {
            return (w[0] + dir * d, dir);
        }
        d -= len;
    }
    let n = path.len();
    let dir = (path[n - 1] - path[n - 2]).normalize_or_zero();
    (path[n - 1], dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The seven-tile atlas's layout: a 3x3 grid with the north-east and
    /// south-east slots empty.
    fn seven() -> Vec<(Vec2, f32)> {
        let s = 1536.0;
        [(0, 0), (1, 0), (0, 1), (1, 1), (2, 1), (0, 2), (1, 2)].iter().map(|&(x, z)| (Vec2::new(x as f32 * s, z as f32 * s), s)).collect()
    }

    #[test]
    fn corners_are_where_four_tiles_meet() {
        assert_eq!(four_way_corners(&seven()), vec![Vec2::new(1536.0, 1536.0), Vec2::new(1536.0, 3072.0)]);
        assert!(four_way_corners(&seven()[..1]).is_empty());
    }

    #[test]
    fn the_atlas_flight_passes_over_every_tile() {
        let path = atlas_path(&seven(), Vec2::new(768.0, 2304.0));
        assert_eq!(path.len(), 9);
        for (at, s) in seven() {
            assert!(path.contains(&(at + Vec2::splat(s * 0.5))));
        }
        let (p, dir) = point_along(&path, 100.0);
        assert!(p.distance(Vec2::new(768.0, 2204.0)) < 1e-3 && dir.y < 0.0);
    }
}
