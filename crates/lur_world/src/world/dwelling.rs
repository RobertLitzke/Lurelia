//! How a typed building of a plan 2 town is drawn: its storeys, windows,
//! doors, roof pitch and what is built onto it (`Make`), from its type
//! (`town::massing::Type`) and the kit's `look`. `city.rs` draws it.

use super::town::massing::{Form, Role, Type};
use super::town::Roof;
use crate::world::noise::{hash32, unit};
use serde::{Deserialize, Serialize};

/// What a town's own builders favour, in its city kit's `look`.
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Look {
    /// The share of houses with their gable to the street.
    pub gables: f32,
    /// Roof pitch, rise over run, least and most.
    pub pitch: [f32; 2],
    /// Materials for window shutters; none, no shutters.
    pub shutters: Vec<String>,
    /// The share of houses that have them.
    pub shuttered: f32,
    /// The share of steep-roofed houses with dormer windows.
    pub dormers: f32,
    /// The share of row houses and shops whose upper floors stand out over
    /// the street.
    pub jetties: f32,
    /// The share of gabled houses whose end walls stand up past the roof.
    pub parapets: f32,
    /// The share of houses with a chimney.
    pub chimneys: f32,
}

impl Default for Look {
    fn default() -> Self {
        Look { gables: 0.2, pitch: [0.6, 0.95], shutters: Vec::new(), shuttered: 0.5, dormers: 0.2, jetties: 0.0, parapets: 0.0, chimneys: 0.75 }
    }
}

/// A row of windows: metres.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Win {
    /// From one window to the next, about.
    pub bay: f32,
    pub width: f32,
    /// Sill and head over the floor.
    pub y0: f32,
    pub y1: f32,
    /// 0 none, 1 a window, 2 a shopfront.
    pub kind: u8,
}

/// How a typed building is put together, over what `city::Building` holds.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Make {
    /// What it is, for a house's front range; none for its wings.
    pub ty: Option<Type>,
    /// Height of the ground floor; the rest are `Building::floor`.
    pub ground: f32,
    /// The ground floor's windows, and the upper floors'.
    pub win: [Win; 2],
    /// It has a street door.
    pub door: bool,
    /// Half the width, and the height, of a barn's or a warehouse's doors.
    pub wide: Option<(f32, f32)>,
    /// An arch through to the yard: its middle along the front as a share
    /// of it, half its width, its height.
    pub arch: Option<(f32, f32, f32)>,
    /// Loading doors one over another under a hoist beam.
    pub hoist: bool,
    /// How far the upper floors stand out over the street, metres.
    pub jetty: f32,
    pub dormers: bool,
    /// How far the gable walls stand up past the roof, metres.
    pub parapet: f32,
    pub shutter: crate::world::material::Mat,
    /// Window frames in the trim.
    pub frames: bool,
    /// A line of trim at each floor.
    pub band: bool,
    pub chimneys: u8,
    /// A single slope, high along its front edge.
    pub lean: bool,
    /// Per wall: the height another building stands against it to, which has
    /// no windows. Filled in by `city::build`.
    pub blind: Vec<f32>,
    /// Its ground floor is one real room with a door that stands open: an
    /// inn, a smithy, a church and its bell tower.
    pub hall: bool,
    /// Masses of one house share a number.
    pub house: u32,
    /// A second chimney: its middle and its top.
    pub stack: Option<(glam::Vec2, f32)>,
}

/// What `city::BuildingDef` needs of a type.
pub struct Drawn {
    pub make: Make,
    pub style: &'static str,
    pub floor: f32,
    pub height: f32,
    pub pitch: f32,
    pub shutters: Option<String>,
}

/// The drawing of a mass `floors` storeys high and `w` m along its front.
/// `house` is the same for all of a house's masses.
pub fn make(form: Form, look: &Look, floors: u8, w: f32, roof: Roof, seed: u32, house: u32) -> Drawn {
    let u = |n: u32| unit(hash32(seed ^ n.wrapping_mul(0x9e37_79b9)));
    // Storeys to the quarter metre, so eaves step along a street.
    let q = |lo: f32, n: u32, key: u32| lo + 0.25 * (u(key) * n as f32).floor();
    let win = |bay: f32, width: f32, y0: f32, y1: f32| Win { bay, width, y0, y1, kind: 1 };
    let none = Win { bay: 3.0, ..Win::default() };
    let main = form.role == Role::Main;
    let mut m = Make { door: main, frames: true, chimneys: 0, ..Make::default() };
    let mut pitch = look.pitch[0] + (look.pitch[1] - look.pitch[0]) * unit(hash32(house ^ 41));
    let (mut style, mut floor) = ("block", 2.75);
    let mut n = floors.max(1) as f32;
    let fire = main && u(42) < look.chimneys;
    match form.ty {
        Type::Cottage => {
            style = "house";
            m.ground = q(2.5, 2, 43);
            floor = 2.5;
            m.win = [win(2.9, 0.95, 0.85, 1.95), win(2.9, 0.95, 0.8, 1.85)];
            m.chimneys = fire as u8 + (fire && w > 9.0 && u(44) < 0.5) as u8;
        }
        Type::RowHouse => {
            m.ground = q(2.75, 2, 43);
            floor = q(2.5, 3, 45);
            m.win = [win(2.3, 1.0, 0.85, 2.2), win(2.3, 1.0, 0.75, 2.1)];
            m.chimneys = fire as u8;
        }
        Type::Shop => {
            style = if main { "shop" } else { "block" };
            m.ground = if main { 4.2 } else { 3.0 };
            floor = q(2.75, 2, 45);
            m.win = [Win { bay: 3.6, width: 3.0, y0: 0.35, y1: 3.1, kind: 2 }, win(2.3, 1.05, 0.75, 2.2)];
            if !main {
                m.win[0] = win(2.9, 1.0, 0.9, 2.0);
            }
            m.chimneys = fire as u8;
        }
        Type::Merchant => {
            m.ground = 3.5;
            floor = q(3.0, 2, 45);
            m.win = [win(2.2, 1.1, 1.0, 2.75), win(2.2, 1.1, 0.6, 2.4)];
            m.band = true;
            m.chimneys = 2 * main as u8;
        }
        Type::Inn => {
            m.ground = 3.25;
            floor = 2.75;
            m.win = [win(2.5, 1.25, 0.9, 2.25), win(2.5, 1.0, 0.8, 2.1)];
            m.chimneys = 2 * main as u8;
            if main && w >= 8.0 {
                m.arch = Some((if u(46) < 0.5 { 1.9 / w } else { 1.0 - 1.9 / w }, 1.25, 2.75));
            }
        }
        Type::Smithy => {
            m.ground = 3.5;
            m.win = [win(4.0, 1.0, 1.2, 2.2), none];
            m.wide = Some((1.5, 2.75));
            m.chimneys = 1;
            m.frames = false;
        }
        Type::Warehouse => {
            m.ground = 3.5;
            floor = 3.0;
            n = n.max(2.0);
            m.win = [Win { kind: main as u8, ..win(3.6, 0.9, 1.9, 2.75) }, win(3.0, 0.95, 0.9, 1.9)];
            m.frames = false;
            if main {
                m.wide = Some((1.5, 2.75));
                m.hoist = true;
            }
            pitch = pitch.max(0.75);
        }
        Type::House => {
            style = "house";
            m.ground = 2.75;
            floor = 2.75;
            m.win = [win(3.0, 1.4, 0.8, 2.2), win(3.0, 1.2, 0.85, 2.1)];
            m.chimneys = fire as u8;
        }
        Type::Barn => {
            m.ground = 4.0;
            m.win = [win(5.0, 0.75, 1.75, 2.5), none];
            m.wide = Some((1.75, 3.25));
            m.frames = false;
            pitch = pitch.max(0.8);
        }
        Type::Shed => {
            m.ground = 2.5;
            m.win = [Win { kind: 0, ..none }, none];
            m.wide = Some((1.25f32.min(w * 0.35), 2.1));
            m.frames = false;
        }
        Type::Church => {
            style = "church";
            m.ground = if main { 9.0 } else { 6.5 };
            n = 1.0;
            let tall = if main { 6.5 } else { 4.5 };
            m.win = [win(3.6, 1.2, 1.75, tall), none];
            pitch = 1.1;
        }
        Type::Belfry => {
            style = "church";
            m.ground = 5.0;
            floor = 4.0;
            m.win = [none, Win { width: 1.1, ..win(3.0, 1.1, 1.2, 3.2) }];
            m.band = true;
            pitch = 2.0;
        }
        Type::WallTower => {
            m.ground = 4.0;
            floor = 3.0;
            m.win = [none, win(3.0, 0.5, 0.9, 1.9)];
            m.frames = false;
        }
    }
    match form.role {
        Role::LeanTo => {
            m = Make { ground: 2.25, win: [win(2.9, 0.8, 0.9, 1.7), none], frames: false, lean: true, ..Make::default() };
            style = "block";
            n = 1.0;
            pitch = 0.4;
        }
        Role::Wing => {
            m.band = false;
            m.chimneys = (n > 1.0 && u(47) < 0.3) as u8;
        }
        Role::Main => {}
    }
    let homely = main && matches!(form.ty, Type::Cottage | Type::RowHouse | Type::Shop | Type::Merchant | Type::Inn | Type::House);
    let mut shutters = None;
    if homely {
        if !look.shutters.is_empty() && u(48) < look.shuttered {
            shutters = Some(look.shutters[(u(49) * look.shutters.len() as f32) as usize % look.shutters.len()].clone());
        }
        m.dormers = roof == Roof::Gable && pitch > 0.65 && u(50) < look.dormers;
        if roof == Roof::Gable && matches!(form.ty, Type::RowHouse | Type::Shop | Type::Inn) && n > 1.0 && u(51) < look.jetties {
            m.jetty = 0.5;
        }
        if roof == Roof::Gable && u(52) < look.parapets {
            m.parapet = 0.6;
        }
    }
    m.ty = main.then_some(form.ty);
    m.house = form.house;
    m.hall = main && matches!(form.ty, Type::Inn | Type::Smithy | Type::Church | Type::Belfry);
    let height = m.ground + (n - 1.0) * floor + if m.lean { 0.0 } else { 0.25 };
    Drawn { make: m, style, floor, height, pitch, shutters }
}
