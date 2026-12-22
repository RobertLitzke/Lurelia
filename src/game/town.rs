//! Things to do in a town, on E (`Action::TiltRight`) while the camera is
//! away: the notice board shows the photo briefs, an innkeeper trades a find
//! for word of where another lies, the shop by the notice board trades finds
//! for film, and a church's bell can be rung. A line under the crosshair says
//! what E does here, and only right beside the thing, so walking down a
//! street puts nothing on the screen.

use super::Game;
use crate::world::city::{bell_floor, door_at, Building};
use crate::world::fields::World as Land;
use crate::world::town::massing::Type;
use glam::{Vec2, Vec3};

/// What a roll of film costs at the shop, and word of a find at the inn.
const FILM: u32 = 2;
const WORD: u32 = 1;
/// How far from a notice board the town's trading shop may be, metres.
const SHOP_M: f32 = 90.0;
/// How long an answer stays up, seconds.
const SAY_S: f32 = 5.0;
/// Between two rings of a bell, seconds.
const RING_S: f32 = 4.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What {
    Board,
    Inn,
    Shop,
    /// In a bell tower, with where its bell hangs.
    Bell(Vec3),
}

/// Somewhere E does something: anywhere within `r` of `at` on the ground,
/// or inside `ring`.
struct Spot {
    what: What,
    at: Vec3,
    r: f32,
    ring: Vec<Vec2>,
}

#[derive(Default)]
pub struct Towns {
    /// The spots of the worlds loaded, by each world's name and corner.
    spots: Vec<Spot>,
    key: Vec<(String, [i32; 2])>,
    pub near: Option<What>,
    /// Seconds until a bell can be rung again.
    rung: f32,
    /// A find the player has been told of: its key, its name and its place.
    pub told: Option<((i32, i32), String, Vec3)>,
    /// The same as a save holds it, its key alone, until the worlds are
    /// there to look it up in.
    saved: Option<(i32, i32)>,
}

impl Towns {
    /// With the find a save says the player was told of.
    pub fn with_told(saved: Option<(i32, i32)>) -> Towns {
        Towns { saved, ..Towns::default() }
    }

    /// The key of the find the player has been told of, for the save.
    pub fn told_key(&self) -> Option<(i32, i32)> {
        self.told.as_ref().map(|t| t.0).or(self.saved)
    }
}

/// A find's name, as an innkeeper says it.
fn find_name(w: &Land, kind: &str) -> String {
    w.lib.collectibles.iter().find(|c| c.name == kind).map_or(kind.replace('_', " "), |c| c.display.clone()).to_uppercase()
}

fn within(ring: &[Vec2], p: Vec2) -> bool {
    let mut odd = false;
    for (i, &a) in ring.iter().enumerate() {
        let b = ring[(i + 1) % ring.len()];
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            odd = !odd;
        }
    }
    odd
}

fn ty(b: &Building) -> Option<Type> {
    b.make.as_ref().and_then(|m| m.ty)
}

/// The spots of one world, moved to its corner.
fn spots_of(w: &Land, corner: Vec2, out: &mut Vec<Spot>) {
    let up = |p: Vec2, y: f32| Vec3::new(p.x + corner.x, y, p.y + corner.y);
    let first = out.len();
    for p in &w.placed {
        if w.lib.structures[p.def].name == "notice_board" {
            let (x0, z0, x1, z1) = p.footprint(&w.shapes);
            let mid = Vec2::new((x0 + x1) as f32, (z0 + z1) as f32) * 0.125;
            out.push(Spot { what: What::Board, at: up(mid, p.origin[1] as f32 * 0.25), r: 2.6, ring: Vec::new() });
        }
    }
    let boards: Vec<Vec2> = out[first..].iter().map(|s| Vec2::new(s.at.x, s.at.z) - corner).collect();
    for at in boards {
        let shop = w
            .city
            .buildings
            .iter()
            .filter(|b| matches!(ty(b), Some(Type::Shop | Type::Merchant)))
            .map(|b| (door_at(b), b))
            .filter(|(d, _)| d.distance(at) < SHOP_M)
            .min_by(|a, b| a.0.distance(at).total_cmp(&b.0.distance(at)));
        if let Some((d, b)) = shop {
            out.push(Spot { what: What::Shop, at: up(d, b.base + b.plinth), r: 2.2, ring: Vec::new() });
        }
    }
    for b in w.city.buildings.iter().filter(|b| ty(b) == Some(Type::Inn)) {
        let ring = b.rings[0].iter().map(|q| *q + corner).collect();
        out.push(Spot { what: What::Inn, at: up(door_at(b), b.base + b.plinth), r: 0.0, ring });
    }
    out.extend(w.city.buildings.iter().filter_map(|b| tower(b, corner)).flatten());
}

/// The spots of a bell tower: its ground floor and its bell chamber.
fn tower(b: &Building, corner: Vec2) -> Option<[Spot; 2]> {
    let up = bell_floor(b)?;
    let ring: Vec<Vec2> = b.rings[0].iter().map(|q| *q + corner).collect();
    let mid = ring.iter().copied().sum::<Vec2>() / ring.len() as f32;
    let bell = Vec3::new(mid.x, b.wall_top - 1.0, mid.y);
    let floor = b.base + b.plinth;
    Some([floor, floor + up].map(|y| Spot { what: What::Bell(bell), at: Vec3::new(mid.x, y, mid.y), r: 0.0, ring: ring.clone() }))
}

/// `at` as someone would say it from `from`: how far, and which way.
fn whereabouts(from: Vec3, at: Vec3) -> String {
    let d = Vec2::new(at.x - from.x, at.z - from.z);
    const WAYS: [&str; 8] = ["NORTH", "NORTH-EAST", "EAST", "SOUTH-EAST", "SOUTH", "SOUTH-WEST", "WEST", "NORTH-WEST"];
    let k = (d.x.atan2(-d.y) / std::f32::consts::FRAC_PI_4).round() as i32;
    let m = d.length();
    let m = if m > 100.0 { (m / 10.0).round() * 10.0 } else { m.round() };
    format!("{m:.0} M {}", WAYS[k.rem_euclid(8) as usize])
}

impl Game {
    /// Finds not yet traded away.
    fn to_trade(&self) -> u32 {
        (self.ents.gems_collected.len() as u32).saturating_sub(self.camera.traded)
    }

    /// Every tick on foot: what is beside the player, and E pressed.
    pub(super) fn town_tick(&mut self, pressed: bool, dt: f32) {
        self.towns.rung = (self.towns.rung - dt).max(0.0);
        if !self.ents.has_world() || self.camera.active || self.activity.is_some() || self.ride.mode != crate::ride::Mode::Foot {
            self.towns.near = None;
            return;
        }
        let worlds: Vec<_> = self.generator().worlds().into_iter().map(|(w, at)| (w.clone(), at)).collect();
        let key: Vec<_> = worlds.iter().map(|(w, at)| (w.def.name.clone(), [at.x as i32, at.y as i32])).collect();
        if key != self.towns.key {
            let mut spots = Vec::new();
            for (w, at) in &worlds {
                spots_of(w, *at, &mut spots);
            }
            self.towns.spots = spots;
            self.towns.key = key;
            if let Some(id) = self.towns.saved {
                self.towns.told = worlds.iter().find_map(|(w, at)| {
                    let k = (0..w.items.len()).find(|&k| lur_play::items::item_key(w, k) == id)?;
                    let it = &w.items[k];
                    Some((id, find_name(w, &it.kind), it.pos + Vec3::new(at.x, 0.0, at.y)))
                });
                if self.towns.told.is_some() {
                    self.towns.saved = None;
                }
            }
        }
        if self.towns.told.as_ref().is_some_and(|t| self.ents.gems_collected.contains(&t.0)) {
            self.towns.told = None;
        }
        let p = self.player.pos;
        let flat = Vec2::new(p.x, p.z);
        let here = |s: &&Spot| (p.y - s.at.y).abs() < 2.2 && if s.ring.is_empty() { flat.distance(Vec2::new(s.at.x, s.at.z)) < s.r } else { within(&s.ring, flat) };
        self.towns.near = self.towns.spots.iter().find(here).map(|s| s.what);
        if !pressed {
            return;
        }
        let have = self.to_trade();
        let line = match self.towns.near {
            None => return,
            Some(What::Bell(at)) => {
                if self.towns.rung <= 0.0 {
                    self.towns.rung = RING_S;
                    crate::noises::emit(crate::noises::Noise::at(crate::noises::Kind::Bell, at, 0.8));
                }
                return;
            }
            Some(What::Board) => {
                self.camera.toggle_book();
                return;
            }
            Some(What::Shop) if have < FILM => format!("A ROLL OF FILM IS {FILM} FINDS: YOU HAVE {have}"),
            Some(What::Shop) => {
                self.camera.traded += FILM;
                self.camera.rolls += 1;
                format!("{FILM} FINDS FOR A ROLL OF FILM: {} ROLLS NOW", self.camera.rolls)
            }
            Some(What::Inn) if self.towns.told.is_some() => {
                let (_, what, at) = self.towns.told.as_ref().unwrap();
                format!("\"THE {what}? IT'LL BE THERE YET: {}\"", whereabouts(p, *at))
            }
            Some(What::Inn) if have < WORD => "\"BRING ME SOMETHING YOU'VE FOUND, AND I'LL TELL YOU WHERE THERE'S MORE\"".into(),
            Some(What::Inn) => {
                let mut best: Option<((i32, i32), String, Vec3, bool)> = None;
                for (w, at) in &worlds {
                    for (k, it) in w.items.iter().enumerate() {
                        let id = lur_play::items::item_key(w, k);
                        let q = it.pos + Vec3::new(at.x, 0.0, at.y);
                        let nearer = best.as_ref().is_none_or(|b| q.distance(p) < b.2.distance(p));
                        if nearer && !self.ents.gems_collected.contains(&id) {
                            best = Some((id, find_name(w, &it.kind), q, it.surface));
                        }
                    }
                }
                match best {
                    None => "\"YOU'VE HAD THE LOT, AS FAR AS I KNOW\"".into(),
                    Some((id, name, at, surface)) => {
                        self.camera.traded += WORD;
                        let line = format!("\"A {name}, {}{}\"", whereabouts(p, at), if surface { "" } else { ", BURIED OR UNDER A ROOF" });
                        self.towns.told = Some((id, name, at));
                        line
                    }
                }
            }
        };
        self.message = Some((line, SAY_S));
    }

    /// What E does here, for under the crosshair.
    pub(super) fn town_prompt(&self) -> Option<String> {
        let have = self.to_trade();
        Some(match self.towns.near? {
            What::Bell(_) if self.towns.rung > 0.0 => return None,
            What::Bell(_) => "E   RING THE BELL".into(),
            What::Board => "E   READ THE NOTICE BOARD".into(),
            What::Shop => format!("E   TRADE {FILM} FINDS FOR FILM   (YOU HAVE {have})"),
            What::Inn if self.towns.told.is_some() => "E   ASK AGAIN".into(),
            What::Inn => format!("E   TRADE A FIND FOR WORD OF ANOTHER   (YOU HAVE {have})"),
        })
    }

    /// The find the player is on the way to, for under the count of finds.
    pub(super) fn town_told(&self) -> Option<String> {
        self.towns.told.as_ref().map(|(_, what, at)| format!("{what}  {}", whereabouts(self.player.pos, *at)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directions_are_the_right_way_round() {
        let o = Vec3::ZERO;
        assert_eq!(whereabouts(o, Vec3::new(0.0, 0.0, -50.0)), "50 M NORTH");
        assert_eq!(whereabouts(o, Vec3::new(203.0, 9.0, 0.0)), "200 M EAST");
        assert_eq!(whereabouts(o, Vec3::new(-30.0, 0.0, 30.0)), "42 M SOUTH-WEST");
    }

    /// A find paid for is still owed when the game is saved before the
    /// worlds have been looked through for it.
    #[test]
    fn a_find_told_of_is_saved_again() {
        assert_eq!(Towns::with_told(Some((4, 5))).told_key(), Some((4, 5)));
        assert_eq!(Towns::default().told_key(), None);
    }

    #[test]
    fn inside_is_inside() {
        let r = [Vec2::ZERO, Vec2::new(4.0, 0.0), Vec2::new(4.0, 4.0), Vec2::new(0.0, 4.0)];
        assert!(within(&r, Vec2::new(1.0, 3.0)) && !within(&r, Vec2::new(5.0, 3.0)));
    }
}
