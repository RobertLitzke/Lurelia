//! Plan 2: what each building is, and the masses it is made of.
//!
//! The plots come from `lots` as one outline each. Here every plot gets a
//! type (`Type`) from where it stands: an inn on the road in or the market,
//! merchants round the square, warehouses on the quay, a smithy out by a
//! gate, cottages in the villages. Then its outline is split into straight
//! four-sided masses that meet wall to wall: a front range no deeper than one
//! roof can span, and behind it a wing, a lean-to or a yard. How each type is
//! drawn (windows, storeys, chimneys) is `dwelling.rs`.

use super::metrics::{min_width, THIN};
use super::{rank, Building, Kind, Plan, Roof, Spec, Style};
use crate::world::noise::{hash32, unit};
use crate::world::town::graph::seg_foot;
use glam::Vec2;

/// What a building is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Type {
    Cottage,
    /// One of a terrace.
    RowHouse,
    Shop,
    /// A tall house with a level front, near the market.
    Merchant,
    /// Wide, with an arch through to its yard.
    Inn,
    Smithy,
    Warehouse,
    /// A house in its own garden.
    House,
    Barn,
    /// A garage or a shed.
    Shed,
    Church,
    /// The church's tower.
    Belfry,
    /// A tower on the town wall.
    WallTower,
}

impl Type {
    /// Its name in a kit's `dress.clutter`.
    pub fn key(self) -> &'static str {
        match self {
            Type::Cottage => "cottage",
            Type::RowHouse => "row_house",
            Type::Shop => "shop",
            Type::Merchant => "merchant",
            Type::Inn => "inn",
            Type::Smithy => "smithy",
            Type::Warehouse => "warehouse",
            Type::House => "house",
            Type::Barn => "barn",
            Type::Shed => "shed",
            Type::Church | Type::Belfry => "church",
            Type::WallTower => "tower",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The front range, with the door.
    Main,
    /// A lower range behind or beside it.
    Wing,
    /// One storey under a single slope against the back wall.
    LeanTo,
}

/// A building's type, and which of its house's masses this is.
#[derive(Clone, Copy, Debug)]
pub struct Form {
    pub ty: Type,
    pub role: Role,
    /// Masses of one house share a number.
    pub house: u32,
}

/// The deepest range one roof covers, metres.
const SPAN: f32 = 9.5;

/// Four corners from the front's start, round by the front's end, to the back.
struct Frame([Vec2; 4]);

impl Frame {
    fn of(b: &Building) -> Option<Frame> {
        if b.poly.len() != 4 {
            return None;
        }
        Some(Frame(std::array::from_fn(|k| b.poly[(b.front + k) % 4])))
    }
    /// `u` 0 to 1 along the front, `v` 0 at the front to 1 at the back.
    fn at(&self, u: f32, v: f32) -> Vec2 {
        let q = &self.0;
        q[0].lerp(q[1], u).lerp(q[3].lerp(q[2], u), v)
    }
    fn part(&self, u0: f32, u1: f32, v0: f32, v1: f32) -> Vec<Vec2> {
        vec![self.at(u0, v0), self.at(u1, v0), self.at(u1, v1), self.at(u0, v1)]
    }
    fn width(&self) -> f32 {
        self.0[0].distance(self.0[1])
    }
    fn depth(&self) -> f32 {
        self.0[0].distance(self.0[3]).min(self.0[1].distance(self.0[2]))
    }
    /// Along the street, and back from it.
    fn along(&self) -> Vec2 {
        (self.0[1] - self.0[0]).normalize_or_zero()
    }
    fn back(&self) -> Vec2 {
        (self.at(0.5, 1.0) - self.at(0.5, 0.0)).normalize_or_zero()
    }
}

/// Give every building its type and split it into masses. `gables` is how
/// often a house stands with its gable to the street.
pub fn compose(plan: &mut Plan, spec: &Spec, gables: f32) {
    let mid = |b: &Building| b.poly.iter().copied().sum::<Vec2>() / b.poly.len().max(1) as f32;
    let market = plan.plazas.first().map_or(spec.centre, |s| s.c);
    let near_square = |p: Vec2| plan.plazas.iter().any(|s| s.contains(p, 16.0));
    let on_main = |p: Vec2| plan.ways.iter().any(|w| w.rank <= rank::RING && w.pts.windows(2).any(|s| seg_foot(s[0], s[1], p).0 < w.half + w.walk + 9.0));
    let mut types: Vec<Type> = plan
        .buildings
        .iter()
        .map(|b| {
            let c = mid(b);
            if let Some(f) = b.form {
                return f.ty;
            }
            match b.kind {
                Kind::Church => Type::Church,
                Kind::Tower => Type::WallTower,
                Kind::Barn => Type::Barn,
                Kind::Hall => Type::Warehouse,
                Kind::Shop => Type::Shop,
                Kind::Row if near_square(c) => Type::Merchant,
                Kind::Row if on_main(c) && unit(hash32(b.seed ^ 0x3e7)) < 0.3 => Type::Merchant,
                Kind::Row => Type::RowHouse,
                Kind::House if b.style == Style::Suburb && b.floors == 1 && b.poly[0].distance(b.poly[1]) < 6.1 => Type::Shed,
                Kind::House if b.style == Style::Suburb => Type::House,
                Kind::House => Type::Cottage,
            }
        })
        .collect();
    // Inns: one by the market, and one for each hundred metres or so of
    // radius on the roads in, each the widest front near its gate.
    let front_w = |b: &Building| b.poly[b.front].distance(b.poly[(b.front + 1) % b.poly.len()]);
    let mut spots = vec![market];
    spots.extend(spec.gates.iter().take((spec.radius / 90.0) as usize).map(|&g| spec.centre + (g - spec.centre).clamp_length_max(spec.radius * 0.8)));
    let mut inns: Vec<Vec2> = Vec::new();
    for at in spots {
        let best = plan
            .buildings
            .iter()
            .enumerate()
            .filter(|(k, b)| b.poly.len() == 4 && front_w(b) >= 7.5 && matches!(types[*k], Type::Shop | Type::Merchant | Type::RowHouse | Type::Cottage) && on_main(mid(b)))
            .filter(|(_, b)| mid(b).distance(at) < 60.0 && inns.iter().all(|q| q.distance(mid(b)) > 45.0))
            .max_by(|a, b| (front_w(a.1) - a.1.poly[0].distance(at) * 0.05).total_cmp(&(front_w(b.1) - b.1.poly[0].distance(at) * 0.05)));
        if let Some((k, b)) = best {
            inns.push(mid(b));
            types[k] = Type::Inn;
        }
    }
    // A smithy where the road comes in, furthest from the market.
    let smithy = plan
        .buildings
        .iter()
        .enumerate()
        .filter(|(k, b)| b.poly.len() == 4 && matches!(types[*k], Type::RowHouse | Type::Cottage | Type::Shop) && on_main(mid(b)))
        .max_by(|a, b| mid(a.1).distance(market).total_cmp(&mid(b.1).distance(market)))
        .map(|(k, _)| k);
    if let Some(k) = smithy.filter(|_| plan.buildings.len() >= 25) {
        types[k] = Type::Smithy;
    }

    // Where to stand to see one of each: a few metres out from its front.
    let mut views = Vec::new();
    for ty in [Type::Inn, Type::Smithy, Type::Merchant, Type::Shop, Type::RowHouse, Type::Warehouse, Type::Cottage, Type::House, Type::Church, Type::Barn] {
        let Some(b) = plan.buildings.iter().zip(&types).find(|(_, t)| **t == ty).map(|(b, _)| b) else { continue };
        let f = (b.poly[b.front] + b.poly[(b.front + 1) % b.poly.len()]) * 0.5;
        let into = (mid(b) - f).normalize_or_zero();
        let at = f - into * 7.0;
        views.push(format!("{ty:?} {:.0},{:.0},{:.0}", at.x, at.y, (-into.x).atan2(-into.y).to_degrees()).to_lowercase());
    }
    plan.notes_quiet.push(format!("seen from (x,z,yaw): {}", views.join("; ")));
    let old = std::mem::take(&mut plan.buildings);
    for (k, (mut b, ty)) in old.into_iter().zip(types).enumerate() {
        let u = |n: u32| unit(hash32(b.seed ^ n.wrapping_mul(0x9e37_79b9)));
        let form = |ty: Type, role: Role| Some(Form { ty, role, house: k as u32 });
        b.form = form(ty, Role::Main);
        b.floors = match ty {
            Type::Merchant => b.floors.max(3),
            Type::Inn => b.floors.clamp(2, 3),
            Type::Smithy | Type::Shed | Type::Barn => 1,
            Type::Cottage => b.floors.min(2),
            _ => b.floors,
        };
        let Some(q) = Frame::of(&b).filter(|_| ty != Type::WallTower) else {
            // A corner building of five walls or so: one mass, hipped.
            if b.poly.len() > 4 && b.roof == Roof::Gable && ty != Type::Barn {
                b.roof = Roof::Hip;
            }
            plan.buildings.push(b);
            continue;
        };
        let (w, d) = (q.width(), q.depth());
        let (along, back) = (q.along(), q.back());
        let piece = |b: &Building, poly: Vec<Vec2>, ty: Type, role: Role, floors: u8, roof: Roof, ridge: Vec2, salt: u32| Building {
            poly,
            front: 0,
            roof,
            floors,
            seed: hash32(b.seed ^ salt),
            ridge: Some(ridge),
            form: form(ty, role),
            ..b.clone()
        };
        if ty == Type::Church {
            // A tower at the west end, the nave, and a lower chancel.
            let tw = (w * 0.46).clamp(3.2, 6.0);
            let (tu, tv) = (tw / w * 0.5, tw / d);
            let chancel = if d > 16.0 { 0.78 } else { 1.0 };
            if w < THIN || (chancel - tv) * d < THIN {
                plan.buildings.push(b);
                continue;
            }
            let nave = piece(&b, q.part(0.0, 1.0, tv, chancel), Type::Church, Role::Main, 3, Roof::Gable, back, 1);
            // The nave's door is in its long side; the tower has its own.
            let nave = Building { front: 1, ..nave };
            let tower = piece(&b, q.part(0.5 - tu, 0.5 + tu, 0.0, tv), Type::Belfry, Role::Main, if d > 18.0 { 5 } else { 4 }, Roof::Hip, back, 2);
            plan.buildings.push(tower);
            plan.buildings.push(nave);
            if chancel < 1.0 {
                plan.buildings.push(piece(&b, q.part(0.18, 0.82, chancel, 1.0), Type::Church, Role::Wing, 2, Roof::Gable, back, 3));
            }
            continue;
        }
        let terrace = matches!(ty, Type::RowHouse | Type::Shop | Type::Merchant | Type::Inn) && b.kind != Kind::House;
        // Roofs in a row meet at their gables; a hip belongs to a house that
        // stands alone.
        if b.roof == Roof::Hip && (terrace || u(20) < 0.7) {
            b.roof = Roof::Gable;
        }
        // Gable to the street: often in some kits, always on a warehouse.
        let gable = ty == Type::Warehouse || (w <= SPAN && u(21) < gables && matches!(ty, Type::RowHouse | Type::Shop | Type::Cottage | Type::House));
        if gable {
            b.roof = Roof::Gable;
        }
        if matches!(ty, Type::Shed | Type::Barn | Type::Smithy) {
            b.roof = Roof::Gable;
            plan.buildings.push(b);
            continue;
        }
        // A cross-wing beside the hall range: the L-shaped farmhouse.
        if !terrace && w >= 10.0 && d >= 7.0 && u(22) < 0.5 {
            let cu = (0.36 + 0.08 * u(23)).max(3.6 / w).min(0.5);
            let left = u(24) < 0.5;
            let set = (1.4 / d).min(0.2);
            let end = ((6.8 + 1.0 * u(25)) / d).min(1.0);
            let (a, m) = if left { (q.part(0.0, cu, 0.0, 1.0), q.part(cu, 1.0, set, end)) } else { (q.part(1.0 - cu, 1.0, 0.0, 1.0), q.part(0.0, 1.0 - cu, set, end)) };
            let mut main = piece(&b, m, ty, Role::Main, b.floors, Roof::Gable, along, 0);
            main.seed = b.seed;
            if min_width(&main.poly) < THIN {
                plan.buildings.push(b);
                continue;
            }
            plan.buildings.push(main);
            plan.buildings.push(piece(&b, a, ty, Role::Wing, b.floors, Roof::Gable, back, 1));
            continue;
        }
        let want = if gable { d.min(14.0) } else { (6.8 + 2.2 * u(26)).min(SPAN) };
        let ridge = if gable { back } else { along };
        let rest = d - want;
        if rest < 2.6 {
            // One roof over the lot, or a strip of yard behind.
            let v = if gable || d <= SPAN { 1.0 } else { SPAN / d };
            let mut m = piece(&b, q.part(0.0, 1.0, 0.0, v), ty, Role::Main, b.floors, b.roof, ridge, 0);
            m.seed = b.seed;
            if min_width(&m.poly) < THIN {
                m.poly = b.poly.clone();
            }
            plan.buildings.push(m);
            continue;
        }
        let v = want / d;
        let mut m = piece(&b, q.part(0.0, 1.0, 0.0, v), ty, Role::Main, b.floors, b.roof, ridge, 0);
        m.seed = b.seed;
        if min_width(&m.poly) < THIN {
            plan.buildings.push(b);
            continue;
        }
        plan.buildings.push(m);
        let x = u(27);
        if x < 0.62 && rest >= 3.0 {
            // A wing down one side of the yard. Neighbours in pairs put
            // theirs back to back.
            let wu = (0.44 + 0.14 * u(28)).max(3.2 / w).min(0.8);
            let left = k % 2 == 0;
            let e = v + (rest.min(8.0) / d) * (0.75 + 0.25 * u(29));
            let poly = if left { q.part(0.0, wu, v, e) } else { q.part(1.0 - wu, 1.0, v, e) };
            plan.buildings.push(piece(&b, poly, ty, Role::Wing, b.floors.saturating_sub(1).max(1), if b.roof == Roof::Flat { Roof::Flat } else { Roof::Gable }, back, 1));
        } else if x < 0.85 {
            let e = v + 2.8 / d;
            plan.buildings.push(piece(&b, q.part(0.04, if x < 0.73 { 0.96 } else { 0.55 }, v, e), ty, Role::LeanTo, 1, Roof::Gable, along, 1));
        }
    }
}
