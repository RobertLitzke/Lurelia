//! The run's map: three legs of three rows and a showdown, two to four nodes
//! a row on four lanes, and roads from each node to some in the next row.
//! Everything is drawn from the run's seed, and each node keeps a seed of
//! its own for its rewards, so resuming a run can't reroll them.
//!
//! The rules (notes/MISSIONS.md "Generating the map"):
//!
//! - Roads never cross, and every node has a road in and a road out.
//! - The run's first row is races, and no leg opens on a garage or dealer;
//!   the row before each showdown is garages, with a dealer in the middle
//!   where there are three or more.
//! - No two dealers or two roadsides in a row on one road; no grudge race in
//!   the run's first row.
//! - No course twice on a road where the leg's courses allow it; past that,
//!   a course comes back mirrored.
//! - Conditions are piled on by cost (mission `by_cost`), the target rising
//!   with the row; most races carry a bounty.

use crate::mission::{by_cost, Objective};
use serde::{Deserialize, Serialize};

pub const LEGS: usize = 3;
/// Rows of a leg before its showdown: 12 rows in all.
pub const LEG_ROWS: usize = 3;
pub const ROWS: usize = LEGS * (LEG_ROWS + 1);
pub const LANES: u8 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Race,
    Grudge,
    Trial,
    Garage,
    Dealer,
    Roadside,
    Showdown,
}

impl Kind {
    pub fn title(self) -> &'static str {
        match self {
            Kind::Race => "RACE",
            Kind::Grudge => "GRUDGE RACE",
            Kind::Trial => "TIME TRIAL",
            Kind::Garage => "GARAGE",
            Kind::Dealer => "PARTS DEALER",
            Kind::Roadside => "ROADSIDE",
            Kind::Showdown => "SHOWDOWN",
        }
    }

    /// What a node of this kind is, for the map's tip.
    pub fn hint(self) -> &'static str {
        match self {
            Kind::Race => "A race. Finish at the cut or better or lose chassis; your place pays purse, and a card is offered after.",
            Kind::Grudge => "A race against a rival with a grudge. Make the cut and they give up a part, sometimes a kart.",
            Kind::Trial => "Alone against the clock. Bronze, silver and gold laps pay purse; gold upgrades a card.",
            Kind::Garage => "A stop: repair, upgrade a card, or scrap a card or a faulty part. One of the three.",
            Kind::Dealer => "A stop: spend purse on cards and parts, pay to have a card taken away, or buy a little repair.",
            Kind::Roadside => "A stop: something by the road, and a choice that may help or cost you.",
            Kind::Showdown => "The leg's last race, against its boss. Beat it for chassis and a part; lose the last one and the run is lost.",
        }
    }

    /// The letter its node is drawn with on the map.
    pub fn mark(self) -> &'static str {
        match self {
            Kind::Race => "R",
            Kind::Grudge => "G",
            Kind::Trial => "T",
            Kind::Garage => "+",
            Kind::Dealer => "$",
            Kind::Roadside => "?",
            Kind::Showdown => "!",
        }
    }

    /// Raced, rather than a stop.
    pub fn races(self) -> bool {
        matches!(self, Kind::Race | Kind::Grudge | Kind::Trial | Kind::Showdown)
    }
}

/// One node of the map.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Node {
    pub kind: Kind,
    pub lane: u8,
    /// Roads on: nodes of the next row, by index.
    pub to: Vec<usize>,
    /// A raced node's course (a world folder), drawn mirrored or not.
    pub course: Option<String>,
    pub mirror: bool,
    /// Its hour (a clock preset's name), weather and season, where it
    /// holds them.
    pub hour: Option<String>,
    pub sky: Option<String>,
    pub season: Option<String>,
    /// Laps over the course's own.
    pub extra_laps: u32,
    /// The rivals pushed a little harder here.
    pub hot: bool,
    /// The place to finish at or better (none for a trial).
    pub cut: usize,
    pub bounty: Option<Objective>,
    /// A grudge race's rival or a showdown, by name in the catalogue.
    pub rival: Option<String>,
    /// A roadside's scene, by name.
    pub event: Option<String>,
    pub seed: u32,
}

impl Default for Node {
    fn default() -> Node {
        Node {
            kind: Kind::Race,
            lane: 0,
            to: Vec::new(),
            course: None,
            mirror: false,
            hour: None,
            sky: None,
            season: None,
            extra_laps: 0,
            hot: false,
            cut: 3,
            bounty: None,
            rival: None,
            event: None,
            seed: 0,
        }
    }
}

impl Node {
    /// What it is raced under, as words: "NIGHT, RAIN, MIRRORED".
    pub fn conditions(&self) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(h) = &self.hour {
            out.push(h.to_uppercase());
        }
        if let Some(s) = &self.sky {
            out.push(s.to_uppercase());
        }
        if let Some(s) = &self.season {
            out.push(s.to_uppercase());
        }
        if self.extra_laps > 0 {
            out.push(format!("+{} LAP", self.extra_laps));
        }
        if self.hot {
            out.push("RIVALS PUSHED".to_string());
        }
        if self.mirror {
            out.push("MIRRORED".to_string());
        }
        out
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Map {
    pub rows: Vec<Vec<Node>>,
}

/// What the generator draws courses and rivals from.
pub struct Pools {
    /// Each leg's courses (world folders), in order of difficulty.
    pub legs: [Vec<String>; LEGS],
    /// Each leg's showdowns, by name, and their courses.
    pub showdowns: [Vec<(String, Vec<String>)>; LEGS],
    /// Grudge rivals by name.
    pub grudges: Vec<String>,
    /// Roadside scenes by name.
    pub events: Vec<String>,
}

/// A small seeded generator (splitmix64).
#[derive(Clone, Copy, Debug)]
pub struct Rng(pub u64);

impl Rng {
    pub fn new(seed: u32, salt: u32) -> Rng {
        Rng(((seed as u64) << 32) ^ (salt as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x2545_f491_4f6c_dd1d)
    }

    pub fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 32) as u32
    }

    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            self.next() as usize % n
        }
    }

    pub fn chance(&mut self, p: f32) -> bool {
        (self.next() as f32 / u32::MAX as f32) < p
    }

    pub fn pick<'a, T>(&mut self, v: &'a [T]) -> Option<&'a T> {
        if v.is_empty() {
            None
        } else {
            v.get(self.below(v.len()))
        }
    }
}

/// Which leg row `r` is in, and its place in the leg (the showdown is
/// `LEG_ROWS`).
pub fn leg_of(r: usize) -> (usize, usize) {
    (r / (LEG_ROWS + 1), r % (LEG_ROWS + 1))
}

/// The place to finish at or better in a leg's races.
pub fn cut_of(leg: usize) -> usize {
    [4, 3, 2].get(leg).copied().unwrap_or(2)
}

/// The cost of the conditions piled on a node in row `r`.
fn target_cost(r: usize) -> i32 {
    (r as i32 + 1) / 2
}

#[derive(Clone, Copy, PartialEq)]
enum Cond {
    Night,
    Dusk,
    Rain,
    Fog,
    Snow,
    Lap,
    Hot,
}

const CONDS: [(Cond, i32); 7] = [(Cond::Night, 1), (Cond::Dusk, 0), (Cond::Rain, 1), (Cond::Fog, 1), (Cond::Snow, 2), (Cond::Lap, 1), (Cond::Hot, 1)];

/// The bounties a race can carry.
fn bounties() -> Vec<(Objective, i32)> {
    vec![
        (Objective::Hits { item: Some("rocket".into()), count: 1 }, 1),
        (Objective::Hits { item: Some("gun".into()), count: 6 }, 2),
        (Objective::Hits { item: Some("goo".into()), count: 1 }, 1),
        (Objective::Hits { item: Some("disc".into()), count: 2 }, 2),
        (Objective::Hits { item: None, count: 4 }, 2),
        (Objective::Rams { count: 2 }, 2),
        (Objective::Drifts { count: 6 }, 1),
        (Objective::Pickups { count: 8 }, 1),
        (Objective::NoWrecks, 1),
        (Objective::Clean { secs: 15.0 }, 1),
        (Objective::Margin { secs: 3.0 }, 3),
        (Objective::NoItems, 2),
    ]
}

impl Map {
    pub fn generate(seed: u32, pools: &Pools) -> Map {
        let mut rng = Rng::new(seed, 1);
        let mut rows: Vec<Vec<Node>> = Vec::with_capacity(ROWS);
        for r in 0..ROWS {
            let (leg, at) = leg_of(r);
            let n = if at == LEG_ROWS { 1 } else { 2 + rng.below(3) };
            let mut lanes: Vec<u8> = (0..LANES).collect();
            // `n` lanes of the four, kept in order.
            while lanes.len() > n {
                let i = rng.below(lanes.len());
                lanes.remove(i);
            }
            if at == LEG_ROWS {
                lanes = vec![1 + rng.below(2) as u8];
            }
            let row: Vec<Node> = lanes
                .iter()
                .enumerate()
                .map(|(k, &lane)| {
                    let kind = if at == LEG_ROWS {
                        Kind::Showdown
                    } else if at == 0 && leg == 0 {
                        Kind::Race
                    } else if at == LEG_ROWS - 1 {
                        if n >= 3 && k == n / 2 {
                            Kind::Dealer
                        } else {
                            Kind::Garage
                        }
                    } else if at == 0 {
                        // A later leg opens on the road out of a showdown:
                        // anything but a stop to buy or mend at.
                        match rng.below(100) {
                            0..=49 => Kind::Race,
                            50..=64 => Kind::Grudge,
                            65..=79 => Kind::Trial,
                            _ => Kind::Roadside,
                        }
                    } else {
                        match rng.below(100) {
                            0..=44 => Kind::Race,
                            45..=56 if r > 1 => Kind::Grudge,
                            45..=56 => Kind::Race,
                            57..=66 => Kind::Trial,
                            67..=74 => Kind::Garage,
                            75..=84 => Kind::Dealer,
                            _ => Kind::Roadside,
                        }
                    };
                    Node {
                        kind,
                        lane,
                        cut: cut_of(leg),
                        seed: rng.next(),
                        ..Node::default()
                    }
                })
                .collect();
            rows.push(row);
        }
        // The roads: a staircase down each pair of rows, which never crosses
        // and leaves no node without a road in and out, and a few more
        // beside it where they cross nothing.
        for r in 0..ROWS - 1 {
            let (a, b) = (rows[r].len(), rows[r + 1].len());
            let lanes_b: Vec<u8> = rows[r + 1].iter().map(|n| n.lane).collect();
            let lanes_a: Vec<u8> = rows[r].iter().map(|n| n.lane).collect();
            let mut edges: Vec<(usize, usize)> = vec![(0, 0)];
            let (mut i, mut j) = (0, 0);
            while i + 1 < a || j + 1 < b {
                if i + 1 >= a {
                    j += 1;
                } else if j + 1 >= b || lanes_a[i + 1] <= lanes_b[j + 1] {
                    i += 1;
                } else {
                    j += 1;
                }
                edges.push((i, j));
            }
            for i in 0..a {
                for j in 0..b {
                    if edges.contains(&(i, j)) || (lanes_a[i] as i32 - lanes_b[j] as i32).abs() > 1 || !rng.chance(0.5) {
                        continue;
                    }
                    if !edges.iter().any(|&(x, y)| (x < i && y > j) || (x > i && y < j)) {
                        edges.push((i, j));
                    }
                }
            }
            for (i, j) in edges {
                rows[r][i].to.push(j);
            }
            for n in &mut rows[r] {
                n.to.sort_unstable();
                n.to.dedup();
            }
        }
        let mut map = Map { rows };
        map.settle_kinds();
        map.fill(seed, pools);
        map
    }

    /// The nodes of row `r - 1` with a road to node `j` of row `r`.
    pub fn parents(&self, r: usize, j: usize) -> Vec<usize> {
        if r == 0 {
            return Vec::new();
        }
        self.rows[r - 1].iter().enumerate().filter(|(_, n)| n.to.contains(&j)).map(|(i, _)| i).collect()
    }

    /// No two dealers or roadsides in a row on a road: the second becomes
    /// a race.
    fn settle_kinds(&mut self) {
        for r in 1..self.rows.len() {
            for j in 0..self.rows[r].len() {
                let k = self.rows[r][j].kind;
                if matches!(k, Kind::Dealer | Kind::Roadside) && self.parents(r, j).iter().any(|&i| self.rows[r - 1][i].kind == k) {
                    let (_, at) = leg_of(r);
                    // The row before a showdown keeps a garage.
                    self.rows[r][j].kind = if at == LEG_ROWS - 1 { Kind::Garage } else { Kind::Race };
                }
            }
        }
    }

    /// Courses, conditions, bounties, rivals and scenes.
    fn fill(&mut self, seed: u32, pools: &Pools) {
        let mut rng = Rng::new(seed, 2);
        // The courses run on any road into each node, so a course already
        // on one is drawn again only when the leg has no other.
        let mut behind: Vec<Vec<Vec<String>>> = Vec::new();
        for r in 0..self.rows.len() {
            let (leg, _) = leg_of(r);
            let mut row_behind: Vec<Vec<String>> = Vec::new();
            for j in 0..self.rows[r].len() {
                let mut seen: Vec<String> = Vec::new();
                for p in self.parents(r, j) {
                    for c in &behind[r - 1][p] {
                        if !seen.contains(c) {
                            seen.push(c.clone());
                        }
                    }
                }
                let kind = self.rows[r][j].kind;
                let node = &mut self.rows[r][j];
                match kind {
                    Kind::Showdown => {
                        if let Some((name, courses)) = rng.pick(&pools.showdowns[leg]).cloned() {
                            node.rival = Some(name);
                            let fresh: Vec<&String> = courses.iter().filter(|c| !seen.contains(c)).collect();
                            node.course = rng.pick(&fresh).map(|c| (*c).clone()).or_else(|| rng.pick(&courses).cloned());
                        }
                    }
                    k if k.races() => {
                        let pool = &pools.legs[leg];
                        let fresh: Vec<&String> = pool.iter().filter(|c| !seen.contains(c)).collect();
                        match rng.pick(&fresh) {
                            Some(c) => node.course = Some((*c).clone()),
                            None => {
                                node.course = rng.pick(pool).cloned();
                                node.mirror = true;
                            }
                        }
                        if k == Kind::Grudge {
                            node.rival = rng.pick(&pools.grudges).cloned();
                        }
                    }
                    Kind::Roadside => node.event = rng.pick(&pools.events).cloned(),
                    _ => {}
                }
                if node.kind.races() && node.kind != Kind::Showdown {
                    let conds = by_cost(target_cost(r), &CONDS, || rng.next());
                    let mut sky = false;
                    for c in conds {
                        match c {
                            Cond::Night if node.hour.is_none() => node.hour = Some("NIGHT".into()),
                            Cond::Dusk if node.hour.is_none() => node.hour = Some("DUSK".into()),
                            Cond::Rain if !sky => {
                                node.sky = Some("rain".into());
                                sky = true;
                            }
                            Cond::Fog if !sky => {
                                node.sky = Some("fog".into());
                                sky = true;
                            }
                            Cond::Snow if !sky => {
                                node.sky = Some("snow".into());
                                node.season = Some("winter".into());
                                sky = true;
                            }
                            Cond::Lap if node.kind != Kind::Trial => node.extra_laps = 1,
                            Cond::Hot if node.kind != Kind::Trial => node.hot = true,
                            _ => {}
                        }
                    }
                    if !node.mirror && rng.chance(0.2) {
                        node.mirror = true;
                    }
                    if node.kind == Kind::Race && rng.chance(0.65) {
                        let all = bounties();
                        node.bounty = by_cost(1 + (r as i32) / 5, &all, || rng.next()).into_iter().next();
                    }
                }
                let mut mine = seen;
                if let Some(c) = &node.course {
                    if !mine.contains(c) {
                        mine.push(c.clone());
                    }
                }
                row_behind.push(mine);
            }
            behind.push(row_behind);
        }
    }

    pub fn node(&self, r: usize, j: usize) -> Option<&Node> {
        self.rows.get(r).and_then(|row| row.get(j))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pools() -> Pools {
        let c = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        Pools {
            legs: [c(&["a", "b", "c", "d", "e", "f", "g", "h"]), c(&["e", "f", "g", "h", "i", "j"]), c(&["i", "j", "k", "l", "m"])],
            showdowns: [vec![("wall".into(), c(&["b", "c"]))], vec![("pack".into(), c(&["g"]))], vec![("last".into(), c(&["m", "l"]))]],
            grudges: c(&["kiln", "drossel"]),
            events: c(&["mechanic", "bet"]),
        }
    }

    #[test]
    fn every_map_is_whole_and_its_roads_never_cross() {
        for seed in 0..300 {
            let m = Map::generate(seed, &pools());
            assert_eq!(m.rows.len(), ROWS);
            for r in 0..ROWS {
                let row = &m.rows[r];
                assert!((1..=4).contains(&row.len()));
                for (j, n) in row.iter().enumerate() {
                    if r + 1 < ROWS {
                        assert!(!n.to.is_empty(), "seed {seed}: row {r} node {j} has no road out");
                    }
                    if r > 0 {
                        assert!(!m.parents(r, j).is_empty(), "seed {seed}: row {r} node {j} has no road in");
                    }
                }
                if r + 1 < ROWS {
                    let edges: Vec<(usize, usize)> = row.iter().enumerate().flat_map(|(i, n)| n.to.iter().map(move |&j| (i, j))).collect();
                    for &(a, b) in &edges {
                        assert!(!edges.iter().any(|&(c, d)| (c < a && d > b) || (c > a && d < b)), "seed {seed}: roads cross after row {r}");
                    }
                }
            }
        }
    }

    #[test]
    fn legs_open_without_stops_and_close_on_a_garage_and_a_showdown() {
        assert_eq!(ROWS, 12);
        for seed in 0..100 {
            let m = Map::generate(seed, &pools());
            assert!(m.rows[0].iter().all(|n| n.kind == Kind::Race));
            for leg in 0..LEGS {
                let first = leg * (LEG_ROWS + 1);
                assert!(m.rows[first].iter().all(|n| !matches!(n.kind, Kind::Garage | Kind::Dealer | Kind::Showdown)));
                assert!(m.rows[first + LEG_ROWS - 1].iter().all(|n| matches!(n.kind, Kind::Garage | Kind::Dealer)));
                assert!(m.rows[first + LEG_ROWS - 1].iter().any(|n| n.kind == Kind::Garage));
                assert_eq!(m.rows[first + LEG_ROWS][0].kind, Kind::Showdown);
                assert!(m.rows[first + LEG_ROWS][0].course.is_some());
            }
            assert!(m.rows[0].iter().all(|n| n.kind != Kind::Grudge));
        }
    }

    #[test]
    fn no_dealer_or_roadside_follows_its_own_kind() {
        for seed in 0..200 {
            let m = Map::generate(seed, &pools());
            for r in 1..ROWS {
                for (j, n) in m.rows[r].iter().enumerate() {
                    if matches!(n.kind, Kind::Dealer | Kind::Roadside) {
                        assert!(m.parents(r, j).iter().all(|&i| m.rows[r - 1][i].kind != n.kind), "seed {seed} row {r}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_seed_always_makes_the_same_map() {
        assert_eq!(Map::generate(42, &pools()), Map::generate(42, &pools()));
        assert_ne!(Map::generate(42, &pools()), Map::generate(43, &pools()));
    }

    #[test]
    fn courses_dont_repeat_on_a_road_while_the_leg_has_others() {
        for seed in 0..100 {
            let m = Map::generate(seed, &pools());
            // Walk every road from the first row, depth first.
            fn walk(m: &Map, r: usize, j: usize, seen: &mut Vec<(String, bool)>, seed: u32) {
                let n = &m.rows[r][j];
                let mut pushed = false;
                if let Some(c) = &n.course {
                    if n.kind != Kind::Showdown && !n.mirror {
                        assert!(!seen.iter().any(|(s, m)| s == c && !m), "seed {seed}: {c} twice on a road");
                    }
                    seen.push((c.clone(), n.mirror));
                    pushed = true;
                }
                if r + 1 < m.rows.len() {
                    for &k in &n.to {
                        walk(m, r + 1, k, seen, seed);
                    }
                }
                if pushed {
                    seen.pop();
                }
            }
            for j in 0..m.rows[0].len() {
                walk(&m, 0, j, &mut Vec::new(), seed);
            }
        }
    }
}
