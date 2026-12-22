//! The vehicles as models: the chassis, and the parts that move on it --
//! wheels, the arms that swing on their pivots, coilovers that telescope,
//! the steering wheel and the driver. Each part is its own instance posed
//! from the physics, so what you see the suspension do is what it does.
//!
//! Colours are the ride models' (ride.rs, palette slots 48..64). The beach
//! buggy's frame and arms are blue: they read from a copy of that block with
//! the frame colour changed (`models`).

use super::{Spec, Vehicle};
use crate::models::{Grid, Instance, Model};
use crate::ride::{BOOT, FRAME, HELMET, JACKET, METAL, PACK, SKIN, SUIT_DARK, TROUSERS, TYRE};
use glam::{Quat, Vec3};

// Vehicle models, appended after the ride models in this order.
pub const RAIL: usize = 0;
pub const BEACH: usize = 1;
pub const WHEEL: usize = 2;
pub const ARM: usize = 3;
pub const COIL: usize = 4;
pub const SHAFT: usize = 5;
pub const STEER: usize = 6;
pub const DRIVER: usize = 7;
pub const STEER_HANDS: usize = 8;
/// The sand rail as seen from its own seat: no A-pillars, roof or dash bar,
/// which at arm's length fill the view.
pub const RAIL_FP: usize = 9;
/// The beach buggy from its own seat, and its blue suspension arms.
pub const BEACH_FP: usize = 10;
pub const BEACH_ARM: usize = 11;
/// Kart bodies, one per design and colour: design `d` in colour `c` is
/// `KART + d * KARTS + c` (`kart_model`). Colour 0 is the player's red, then
/// the rivals' (KART_COLOURS).
pub const KART: usize = 12;
pub use crate::defs::kart::{KARTS, KART_BLOCKS};
/// The kart designs, one to each kart in the library (`design_of`): the
/// classic (a boxy nose behind a tube bumper, cream side pods, roll hoop and
/// rear wing), the heavy (blocky bumpers, gunmetal panels, a bigger engine
/// with stacks) and the sleek (a long low nose, a windscreen and neon trim).
const CLASSIC: usize = 0;
const HEAVY: usize = 1;
const SLEEK: usize = 2;
pub const DESIGNS: usize = 3;

/// The design a kart is drawn in, from its library name: the heavy kart in
/// the heavy design, the quick one in the sleek, the rest in the classic.
/// The vehicle file's `model` stays "kart" for all of them, which older
/// builds read.
pub fn design_of(name: &str) -> usize {
    match name {
        "kart_heavy" => HEAVY,
        "kart_quick" => SLEEK,
        _ => CLASSIC,
    }
}
/// The karts' big wheels, per design and colour like the bodies, since the
/// rims wear the kart's colours; and the drivers, one per colour.
pub const KART_WHEEL: usize = KART + DESIGNS * KARTS;
pub const KART_DRIVER: usize = KART_WHEEL + DESIGNS * KARTS;
/// The ATV: its body, knobbly wheels, swing arms, handlebars (with the
/// gloves on them for first person) and rider, in a colour block of its own.
pub const ATV: usize = KART_DRIVER + KARTS;
pub const ATV_WHEEL: usize = ATV + 1;
pub const ATV_ARM: usize = ATV + 2;
pub const ATV_BARS: usize = ATV + 3;
pub const ATV_BARS_HANDS: usize = ATV + 4;
/// Its rider from the waist down, which stays on the seat, and from the
/// waist up, which leans (`Vehicle::rider_lean`).
pub const ATV_RIDER: usize = ATV + 5;
pub const ATV_RIDER_UP: usize = ATV + 6;
/// The karts' head and tail lamps, shared by every colour, a pair per
/// design (head then tail): drawn with the body and glowing as the lights
/// are on (`lights::head_glow`, `tail_glow`).
pub const KART_LAMPS: usize = ATV_RIDER_UP + 1;
/// Each kart's body as seen from its own seat (first person), per design
/// and colour: a low nose and no stripes, so the road ahead shows over it.
pub const KART_FP: usize = KART_LAMPS + 2 * DESIGNS;
/// Each kart's body battered (`batter`), a set per design and colour for
/// each of the three stages of `Vehicle::wear`.
pub const KART_WORN: usize = KART_FP + DESIGNS * KARTS;
pub const WEAR_STAGES: usize = 3;
/// How many vehicle models there are: the guns come after them
/// (`Game::add_ride_models`), and the bots' bodies after the guns.
pub const COUNT: usize = KART_WORN + WEAR_STAGES * DESIGNS * KARTS;

/// A kart model in design `design` and colour `colour`, from the first of
/// its kind (`KART`, `KART_WHEEL`, `KART_FP`).
fn kart_model(first: usize, design: usize, colour: usize) -> usize {
    first + (design % DESIGNS) * KARTS + colour % KARTS
}

/// Each kart's body colour and its trim colour (stripes, gloves, hubs, wing
/// end plates): the player's red, then the rivals' blue, green, yellow,
/// purple, orange, teal and rose. A little softer than pure primaries, so
/// they sit with the cream panels.
type Rgb = (u8, u8, u8);
const KART_COLOURS: [(Rgb, Rgb); KARTS] = [
    ((204, 78, 56), (246, 190, 60)),
    ((58, 104, 184), (246, 150, 52)),
    ((62, 142, 98), (236, 222, 104)),
    ((226, 180, 66), (46, 46, 56)),
    ((122, 88, 170), (238, 232, 242)),
    ((226, 128, 60), (44, 50, 62)),
    ((54, 156, 164), (246, 244, 234)),
    ((210, 104, 146), (54, 42, 62)),
];
/// The cream of the karts' panels, stripes and helmets, and the heavy
/// kart's gunmetal.
const KART_CREAM: Rgb = (242, 234, 214);
const KART_GUNMETAL: Rgb = (66, 72, 78);
/// Each kart's neon, for the sleek kart's trim, hubs and pipe tips: a bright
/// colour away from its body's, magenta on the blue as in the mock.
const KART_NEON: [Rgb; KARTS] = [(80, 226, 255), (255, 64, 214), (255, 84, 200), (255, 70, 150), (70, 255, 210), (70, 196, 255), (255, 84, 200), (120, 236, 255)];
/// How brightly the neon glows (`srgb`'s fourth value).
const NEON_GLOW: f32 = 2.2;

/// Added to a kart's colours while it flashes after taking damage.
const FLASH: f32 = 0.6;

/// Light up a kart's instances, for its blink after taking damage.
pub fn flash(out: &mut [(usize, crate::models::Instance)]) {
    for (_, inst) in out {
        for c in 0..3 {
            inst.shift[c] += FLASH;
        }
    }
}

/// Turn a kart's instances to chrome, `amount` 0 to 1, for overdrive.
pub fn chrome(out: &mut [(usize, crate::models::Instance)], amount: f32) {
    for (_, inst) in out {
        inst.fade[1] = amount;
    }
}

/// Kart `i`'s body colour for the HUD: 0 the player's, then the rivals'.
pub fn kart_colour(i: usize) -> [f32; 4] {
    let ((r, g, b), _) = KART_COLOURS[i % KARTS];
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0]
}

/// Drift smoke before any boost is charged, sRGB.
const DRIFT_GREY: f32 = 205.0;
/// How far from that grey to the kart's own colour a drift is at each level
/// of boost charged.
const DRIFT_SHARE: [f32; crate::vehicle::DRIFT_TIERS as usize + 1] = [0.0, 0.35, 0.7, 1.0];

/// The colour of kart `i`'s drift with `tier` levels of boost charged, sRGB:
/// grey at none, the kart's own colour at full.
pub fn drift_colour(i: usize, tier: u32) -> [u8; 3] {
    let ((r, g, b), _) = KART_COLOURS[i % KARTS];
    let k = DRIFT_SHARE[(tier as usize).min(DRIFT_SHARE.len() - 1)];
    [r, g, b].map(|c| (DRIFT_GREY + (c as f32 - DRIFT_GREY) * k).round() as u8)
}

/// Palette slots the karts' blocks repaint: cream for stripes and helmets,
/// and the helmet visor.
const CREAM: u8 = 55;
const VISOR: u8 = 60;
const GUNMETAL: u8 = 59;
/// The body colour, cream and gunmetal again, for the sloped parts (`SLOPE`).
const SLOPE_BODY: u8 = 57;
const SLOPE_CREAM: u8 = 58;
const SLOPE_GUNMETAL: u8 = 61;
/// Bright chrome for the engines and lamp housings: slot 62 is free in the
/// kart blocks (it is the head lamp's glass only in the lamps' block).
const CHROME: u8 = 62;
/// The lamps' glass, in the lamp models' own block: warm white and red,
/// glowing (`srgb`'s fourth value) as much as the instance's gain allows.
const HEADLAMP: u8 = 62;
/// The sleek kart's neon trim, glowing, and its smoked windscreen: slots the
/// kart blocks leave free (53 is the ride models' skin, which no kart uses).
const NEON: u8 = SKIN;
const GLASS: u8 = 63;
const TAILLAMP: u8 = 63;
/// The kart tyre's radius, metres. The physics wheel is smaller (spec), so a
/// drawn wheel's hub rides `KART_R - spec.wheel_radius` above the physics
/// hub and its tread still touches the ground.
const KART_R: f32 = 0.22;
/// Karts are drawn this much bigger than their physics, about the ground
/// under them, so they are easier to see and to hit (race/arms.rs makes
/// their hitboxes as much bigger, and kart.json their bump box and eye).
/// Their handling stays that of the smaller kart.
pub const KART_SIZE: f32 = 1.3;
const KART_W: f32 = 0.27;

/// Kart driver voxel, and the body point at the driver grid's origin.
const KDV: f32 = 0.045;
const KD_Y0: f32 = -0.2;
const KD_Z0: f32 = 0.1;

/// The ATV's colours: green plastics (the frame slot), amber trim and
/// helmet, a brown jacket and dark trousers.
const ATV_COLOURS: [(u8, Rgb); 5] = [(FRAME, (62, 112, 50)), (HELMET, (232, 168, 34)), (JACKET, (96, 72, 50)), (TROUSERS, (52, 58, 70)), (VISOR, (18, 26, 52))];
/// The ATV tyre's radius and width, metres. As on the kart, a drawn hub
/// rides `ATV_R - spec.wheel_radius` above the physics hub.
const ATV_R: f32 = 0.3;
const ATV_W: f32 = 0.26;
/// ATV body voxel, metres, and the body height at the bottom of its grid.
const AV: f32 = 0.07;
const A_Y0: f32 = -0.45;
/// ATV rider voxel, and the body point at the rider grid's origin.
const RV: f32 = 0.045;
const R_Y0: f32 = -0.2;
const R_Z0: f32 = -0.1;
/// The handlebars' centre in the body frame; they turn about the body's up.
const ATV_BARS_AT: Vec3 = Vec3::new(0.0, 0.72, -0.48);
/// Half the handlebars' width, and where the hands hold them.
const ATV_BAR_HALF: f32 = 0.36;
const ATV_GRIP: f32 = 0.3;
/// The ATV's swing arms: length, and the pivot inboard on the frame.
const ATV_ARM_LEN: f32 = 0.34;
const ATV_PIVOT: (f32, f32) = (0.16, -0.12);

/// Height of the beach buggy's front shock towers, and so the top of its
/// front coilovers, metres up the body.
const FRONT_TOWER: f32 = 0.64;

/// The beach buggy's frame colour.
const BUGGY_BLUE: (u8, u8, u8) = (30, 84, 200);

/// Chassis voxel, metres, and where the body frame's origin (the centre of
/// mass) sits in the chassis grid.
const CV: f32 = 0.11;
const C_Y0: f32 = -0.2;
const C_Z0: f32 = -0.15;
/// Arm length and the coilover's two halves, metres.
const ARM_LEN: f32 = 0.62;
const COIL_LEN: f32 = 0.34;
const SHAFT_LEN: f32 = 0.34;
/// Driver voxel, and where the driver model's pivot sits in the body frame.
const DV: f32 = 0.05;
const DRIVER_AT: Vec3 = Vec3::new(0.0, 0.15, -0.3);
/// The steering wheel's centre in the body frame, and its tilt back.
pub const WHEEL_AT: Vec3 = Vec3::new(0.0, 0.72, -0.44);
const WHEEL_TILT: f32 = 0.45;

/// Body metres to chassis grid coordinates.
fn b(x: f32, y: f32, z: f32) -> [f32; 3] {
    [16.0 + x / CV, (y - C_Y0) / CV, 16.0 + (z - C_Z0) / CV]
}

/// Body metres to driver grid coordinates (relative to `DRIVER_AT`).
fn d(x: f32, y: f32, z: f32) -> [f32; 3] {
    [16.0 + (x - DRIVER_AT.x) / DV, (y - DRIVER_AT.y) / DV, 16.0 + (z - DRIVER_AT.z) / DV]
}

fn pair(g: &mut Grid, a: [f32; 3], bb: [f32; 3], r: f32, c: u8) {
    g.rod(b(-a[0], a[1], a[2]), b(-bb[0], bb[1], bb[2]), r, c);
    g.rod(b(a[0], a[1], a[2]), b(bb[0], bb[1], bb[2]), r, c);
}

/// A tube-frame sand rail with a roll cage and the engine out back. `buggy`
/// draws the beach buggy's version: a braced roof, a bumper hoop ahead of
/// the nose, low side bars and a pair of lamps, and no number board.
fn rail(g: &mut Grid, seat: bool, buggy: bool) {
    let t = 0.45; // tube radius in voxels (5 cm)
                  // Lower rails, nose and tail.
    pair(g, [0.42, 0.12, -1.05], [0.45, 0.12, 0.65], t, FRAME);
    pair(g, [0.42, 0.12, -1.05], [0.2, 0.3, -1.8], t, FRAME);
    pair(g, [0.45, 0.12, 0.65], [0.36, 0.2, 1.45], t, FRAME);
    g.rod(b(-0.2, 0.3, -1.8), b(0.2, 0.3, -1.8), t, FRAME);
    g.rod(b(-0.36, 0.2, 1.45), b(0.36, 0.2, 1.45), t, FRAME);
    // Upper nose rails and the front shock towers. The buggy's are lower,
    // so the road shows over its nose from the seat.
    let (nose, tower) = if buggy { (0.48, FRONT_TOWER) } else { (0.62, 0.85) };
    pair(g, [0.2, 0.3, -1.8], [0.3, nose, -1.3], t, FRAME);
    pair(g, [0.3, nose, -1.3], [0.42, 0.62, -0.9], t, FRAME);
    pair(g, [0.42, 0.12, -1.25], [0.42, tower, -1.5], t, FRAME);
    g.rod(b(-0.42, tower, -1.5), b(0.42, tower, -1.5), t, FRAME);
    // The cage: A-pillars, roof, main hoop and its braces. From the seat
    // only the hoop behind the driver is kept.
    if !seat {
        pair(g, [0.42, 0.12, -0.9], [0.5, 1.45, -0.35], t, FRAME);
        pair(g, [0.5, 1.45, -0.35], [0.5, 1.45, 0.55], t, FRAME);
        g.rod(b(-0.5, 1.45, -0.35), b(0.5, 1.45, -0.35), t, FRAME);
    }
    pair(g, [0.55, 0.12, 0.6], [0.5, 1.45, 0.55], t, FRAME);
    g.rod(b(-0.5, 1.45, 0.55), b(0.5, 1.45, 0.55), t, FRAME);
    g.rod(b(-0.5, 1.45, 0.55), b(0.5, 0.75, 0.6), t * 0.8, FRAME);
    // Side bars at the driver's hip, and the dash bar.
    pair(g, [0.45, 0.62, -0.9], [0.55, 0.7, 0.6], if seat { t * 0.6 } else { t }, FRAME);
    if !seat {
        g.rod(b(-0.45, 0.72, -0.82), b(0.45, 0.72, -0.82), t, FRAME);
    }
    // The engine bay: the hoop down to the tail.
    pair(g, [0.5, 0.95, 0.58], [0.36, 0.55, 1.45], t, FRAME);
    g.rod(b(-0.36, 0.55, 1.45), b(0.36, 0.55, 1.45), t, FRAME);
    // Floor pan and seat.
    g.fill(
        [b(-0.4, 0.0, 0.0)[0] as i32, b(0.0, 0.08, 0.0)[1] as i32, b(0.0, 0.0, -0.95)[2] as i32],
        [b(0.4, 0.0, 0.0)[0] as i32 + 1, b(0.0, 0.16, 0.0)[1] as i32 + 1, b(0.0, 0.0, 0.6)[2] as i32],
        SUIT_DARK,
    );
    g.ellipsoid(b(0.0, 0.28, 0.12), [2.6, 1.2, 2.6], SUIT_DARK);
    g.rod(b(0.0, 0.3, 0.35), b(0.0, 1.0, 0.5), 2.2, SUIT_DARK);
    // The engine, its cooling fins and the exhaust.
    g.ellipsoid(b(0.0, 0.5, 1.0), [2.4, 2.2, 2.8], METAL);
    g.ellipsoid(b(0.0, 0.78, 1.02), [1.4, 0.8, 2.0], SUIT_DARK);
    g.rod(b(0.18, 0.45, 1.15), b(0.25, 0.65, 1.6), 0.7, METAL);
    // Steering column.
    g.rod(b(0.0, 0.45, -1.1), b(WHEEL_AT.x, WHEEL_AT.y - 0.04, WHEEL_AT.z - 0.05), 0.35, METAL);
    if buggy {
        // The bumper: a hoop ahead of the nose, braced back to it.
        pair(g, [0.2, 0.3, -1.8], [0.34, 0.28, -2.02], t, FRAME);
        g.rod(b(-0.34, 0.28, -2.02), b(0.34, 0.28, -2.02), t, FRAME);
        pair(g, [0.34, 0.28, -2.02], [0.26, 0.5, -1.98], t, FRAME);
        g.rod(b(-0.26, 0.5, -1.98), b(0.26, 0.5, -1.98), t, FRAME);
        // Side bars low along the cockpit, out from the lower rails.
        pair(g, [0.42, 0.18, -0.95], [0.66, 0.32, -0.75], t, FRAME);
        pair(g, [0.66, 0.32, -0.75], [0.68, 0.32, 0.45], t, FRAME);
        pair(g, [0.68, 0.32, 0.45], [0.47, 0.16, 0.6], t, FRAME);
        if !seat {
            // Lamps on the shock-tower bar, which from the seat sit in the view.
            for side in [-1.0f32, 1.0] {
                g.ellipsoid(b(side * 0.24, FRONT_TOWER + 0.07, -1.55), [0.9, 0.9, 0.7], METAL);
            }
            // The roof crossed both ways, and a bar across the A-pillars.
            g.rod(b(-0.5, 1.45, -0.35), b(0.5, 1.45, 0.55), t * 0.8, FRAME);
            g.rod(b(0.5, 1.45, -0.35), b(-0.5, 1.45, 0.55), t * 0.8, FRAME);
            g.rod(b(-0.46, 0.95, -0.72), b(0.46, 0.95, -0.72), t * 0.8, FRAME);
        }
    }
    // A number board on the nose, which from the seat only blocks the view.
    if !seat && !buggy {
        g.fill(
            [b(-0.18, 0.0, 0.0)[0] as i32, b(0.0, 0.34, 0.0)[1] as i32, b(0.0, 0.0, -1.78)[2] as i32],
            [b(0.18, 0.0, 0.0)[0] as i32, b(0.0, 0.58, 0.0)[1] as i32, b(0.0, 0.0, -1.68)[2] as i32],
            PACK,
        );
    }
}

/// The karts' grid, long for the bumpers out front and behind, so its
/// voxels are 7.5 cm (32 of them span 2.4 m, from 1.3 m ahead of the body
/// origin to 1.1 m behind).
const BV: f32 = 0.075;
const B_Y0: f32 = -0.24;
const B_Z0: f32 = -0.1;

/// Body metres to the karts' grid coordinates.
fn kb(x: f32, y: f32, z: f32) -> [f32; 3] {
    [16.0 + x / BV, (y - B_Y0) / BV, 16.0 + (z - B_Z0) / BV]
}

/// Fill the box between two body points on the karts' grid.
fn kbfill(g: &mut Grid, a: [f32; 3], b: [f32; 3], c: u8) {
    boxfill(g, kb, a, b, c);
}

/// The colours the karts are bevelled in where stepped
/// (`Grid::build_bevelled`): the whole body, so the steps of the nose and the
/// tyres' round become slopes while boxes keep their square edges.
const BEVEL: [u8; 10] = [FRAME, CREAM, GUNMETAL, JACKET, SUIT_DARK, METAL, HELMET, TYRE, CHROME, NEON];
/// The colours of the sloped parts (the noses, the pods, the sleek's
/// windscreen), in slots of their own so they can be bevelled all over:
/// their stairs become ramps.
const SLOPE: [u8; 4] = [SLOPE_BODY, SLOPE_CREAM, SLOPE_GUNMETAL, GLASS];

/// Mesh a kart grid, bevelled.
fn kart_mesh(g: Grid, vox: f32, half_w: f32, height: f32) -> Model {
    g.build_bevelled(vox, half_w, height, &BEVEL, &SLOPE)
}

/// The body grid's voxel size and the grid point at the body origin, where
/// the model's pivot goes.
fn kart_grid() -> (f32, [f32; 3]) {
    (BV, kb(0.0, 0.0, 0.0))
}

/// Fill the box between two body points, mapped to grid coordinates by `to`.
fn boxfill(g: &mut Grid, to: fn(f32, f32, f32) -> [f32; 3], a: [f32; 3], b: [f32; 3], c: u8) {
    let (p, q) = (to(a[0], a[1], a[2]), to(b[0], b[1], b[2]));
    g.fill(
        [p[0].min(q[0]) as i32, p[1].min(q[1]) as i32, p[2].min(q[2]) as i32],
        [p[0].max(q[0]).ceil() as i32, p[1].max(q[1]).ceil() as i32, p[2].max(q[2]).ceil() as i32],
        c,
    );
}

/// Slices of a body along z from `z0` to `z1`, on the grid `to` maps body
/// metres onto with voxels `vox` metres: `f(t)` gives the slice's (x low,
/// x high, y low, y high) at `t` in 0..=1, and `mirror` adds its reflection
/// across the middle.
#[allow(clippy::too_many_arguments)]
fn slab(g: &mut Grid, to: fn(f32, f32, f32) -> [f32; 3], vox: f32, (z0, z1): (f32, f32), mirror: bool, c: u8, f: impl Fn(f32) -> (f32, f32, f32, f32)) {
    let n = (((z1 - z0).abs() / vox) * 1.5).ceil().max(1.0) as i32;
    for i in 0..n {
        let (ta, tb) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        let (x0, x1, y0, y1) = f((ta + tb) * 0.5);
        let (za, zb) = (z0 + (z1 - z0) * ta, z0 + (z1 - z0) * tb);
        boxfill(g, to, [x0, y0, za], [x1, y1, zb], c);
        if mirror {
            boxfill(g, to, [-x0, y0, za], [-x1, y1, zb], c);
        }
    }
}

/// The nose shared by the classic and heavy karts: long, low at the bumper
/// and rising to the cowl (bevelled all over, `SLOPE`, so it ramps), in
/// `base` with a level `edge` band low on each side, and a cowl in `edge`
/// round the steering column. From the seat it stays low and has no cowl,
/// so the road shows over it.
fn boxy_nose(g: &mut Grid, seat: bool, base: u8, edge: u8) {
    let top = if seat { 0.0 } else { 0.18 };
    let width = |t: f32| 0.17 + 0.14 * t;
    let height = move |t: f32| -0.06 + t * (top + 0.06);
    slab(g, kb, BV, (-1.06, -0.3), true, base, move |t| (0.0, width(t), -0.15, height(t)));
    for side in [-1.0f32, 1.0] {
        slab(g, kb, BV, (-1.06, -0.3), false, edge, move |t| (side * (width(t) - 0.02), side * (width(t) + 0.01), -0.12, -0.07));
    }
    if !seat {
        // The cowl round the steering column, in `edge`, with a `base`
        // panel set into its top.
        kbfill(g, [-0.3, -0.12, -0.46], [0.3, 0.24, -0.3], edge);
        kbfill(g, [-0.2, 0.18, -0.42], [0.2, 0.24, -0.33], base);
        // The steering column up from the cowl to the wheel.
        let w = super::seat::WHEEL;
        g.rod(kb(0.0, 0.12, -0.36), kb(w.x, w.y - 0.03, w.z - 0.03), 0.6, METAL);
    }
}

/// The heavy kart's side pods between the wheels: squat boxes in `frame`
/// with a panel of `inset` set into the top and the outer face, the outer
/// one split by a `frame` band. Lower from the seat, where they sit at the
/// bottom of the view.
fn boxy_pods(g: &mut Grid, seat: bool, frame: u8, inset: u8) {
    let pod = if seat { -0.04 } else { 0.08 };
    for side in [-1.0f32, 1.0] {
        kbfill(g, [side * 0.32, -0.16, -0.3], [side * 0.6, pod, 0.16], frame);
        kbfill(g, [side * 0.38, pod - 0.02, -0.24], [side * 0.54, pod, 0.1], inset);
        kbfill(g, [side * 0.57, -0.1, -0.24], [side * 0.6, pod - 0.05, 0.1], inset);
        kbfill(g, [side * 0.56, -0.12, -0.1], [side * 0.61, pod, -0.04], frame);
    }
}

/// The classic kart's side pods: wedges between the wheels, low at the
/// front and the outer edge and rising toward the seat, in `frame` with a
/// panel of `inset` let into the top and the outer face. Drawn column by
/// column in the slots bevelled all over (`SLOPE`), so the slant is smooth.
/// Lower from the seat.
fn slant_pods(g: &mut Grid, seat: bool, frame: u8, inset: u8) {
    slant_pods_in(g, seat, (frame, inset), 0.3, 0.6, 0.02);
}

/// Slanted pods from `x0` out to `x1` either side, `lift` metres high at
/// the front of their outer edge before the slant (`slant_pods`).
fn slant_pods_in(g: &mut Grid, seat: bool, (frame, inset): (u8, u8), x0: f32, x1: f32, lift: f32) {
    let drop = if seat { 0.12 } else { 0.0 };
    // On the grid's voxel lines (B_Z0 is a whole number of voxels off -0.4),
    // a column each.
    let (z0, z1) = (-0.4f32, 0.2f32);
    let (nx, nz) = (((x1 - x0) / BV).ceil() as i32, ((z1 - z0) / BV).ceil() as i32);
    for side in [-1.0f32, 1.0] {
        for i in 0..nx {
            for j in 0..nz {
                let (tx, tz) = ((i as f32 + 0.5) / nx as f32, (j as f32 + 0.5) / nz as f32);
                // A millimetre in, so rounding can't spill a column into
                // its neighbour's voxel.
                let (xa, za) = (x0 + i as f32 * BV + 0.001, z0 + j as f32 * BV + 0.001);
                let (xb, zb) = (xa + BV * 0.97, za + BV * 0.97);
                let top = lift + 0.12 * tz - 0.05 * tx - drop;
                kbfill(g, [side * xa, -0.16, za], [side * xb, top, zb], frame);
                // The panels, a voxel in from every edge of the face.
                let panel = j > 0 && j < nz - 1;
                if panel && i > 0 && i < nx - 1 {
                    kbfill(g, [side * xa, top - 0.04, za], [side * xb, top, zb], inset);
                }
                if panel && i == nx - 1 {
                    kbfill(g, [side * xa, -0.08, za], [side * xb, top - BV, zb], inset);
                }
            }
        }
    }
}

/// The bucket seat, its tall back and side bolsters, in `c`, and the roll
/// hoop behind it, `hoop` metres up, of tube `tube` voxels thick.
fn boxy_seat(g: &mut Grid, c: u8, hoop: f32, tube: f32) {
    g.ellipsoid(kb(0.0, -0.06, 0.34), [4.2, 1.4, 4.6], c);
    g.rod(kb(0.0, -0.04, 0.5), kb(0.0, 0.5, 0.62), 3.6, c);
    for side in [-1.0f32, 1.0] {
        g.rod(kb(side * 0.17, -0.04, 0.3), kb(side * 0.18, 0.3, 0.52), 1.4, c);
    }
    for side in [-1.0f32, 1.0] {
        g.rod(kb(side * 0.22, -0.12, 0.6), kb(side * 0.22, hoop, 0.7), tube, METAL);
    }
    g.rod(kb(-0.22, hoop, 0.7), kb(0.22, hoop, 0.7), tube, METAL);
}

/// The engine behind the seat, tall and wide enough to show past the
/// driver, as high as the shoulders: a block, a head with three fins across
/// it, and `pipes` exhausts out to the left and back, `r` voxels thick
/// with dark ends.
fn boxy_engine(g: &mut Grid, head: u8, pipes: usize, r: f32) {
    kbfill(g, [-0.28, -0.12, 0.6], [0.28, 0.3, 0.92], CHROME);
    kbfill(g, [-0.3, 0.3, 0.64], [0.22, 0.44, 0.9], head);
    for z in [0.68f32, 0.77, 0.86] {
        g.rod(kb(-0.32, 0.47, z), kb(0.24, 0.47, z), 0.5, METAL);
    }
    for p in 0..pipes {
        let y = 0.12 + 0.12 * p as f32;
        let end = kb(-0.56, y + 0.1, 1.04);
        g.rod(kb(-0.28, y, 0.72), end, r, METAL);
        g.ellipsoid(end, [r, r, r], SUIT_DARK);
    }
}

/// The classic kart's engine, chrome: a crankcase on a dark sump, two
/// banks of two round cylinders leaning out in a V with dark heads and a
/// dark valve cover along each, an intake and its filter in the V, and a
/// pipe from each cylinder of the left bank out to the back.
fn v_engine(g: &mut Grid) {
    kbfill(g, [-0.18, -0.12, 0.6], [0.18, 0.12, 0.9], CHROME);
    kbfill(g, [-0.16, -0.15, 0.62], [0.16, -0.1, 0.88], SUIT_DARK);
    for side in [-1.0f32, 1.0] {
        for z in [0.68f32, 0.82] {
            let head = kb(side * 0.25, 0.34, z);
            g.rod(kb(side * 0.06, 0.08, z), head, 1.1, CHROME);
            g.rod(head, kb(side * 0.29, 0.4, z), 1.3, SUIT_DARK);
        }
        g.rod(kb(side * 0.28, 0.42, 0.6), kb(side * 0.28, 0.42, 0.9), 0.8, SUIT_DARK);
    }
    kbfill(g, [-0.06, 0.12, 0.66], [0.06, 0.24, 0.84], METAL);
    g.ellipsoid(kb(0.0, 0.28, 0.75), [1.4, 0.7, 1.8], SUIT_DARK);
    for z in [0.68f32, 0.82] {
        let end = kb(-0.5, 0.18 + (z - 0.68), 1.06);
        g.rod(kb(-0.22, 0.26, z), end, 0.8, CHROME);
        g.ellipsoid(end, [0.8, 0.8, 0.8], SUIT_DARK);
    }
}

/// The classic kart, original: a long stepped nose with cream bands behind
/// a wide tube bumper, slanted cream side pods with body-colour panels, a tall
/// bucket seat in the dark shade, a roll hoop carrying a thin, wide rear
/// wing, and the engine with two pipes out the left. Tubes are rods; the
/// rest is the kart's 6 cm voxels. On the same footprint, seat, wheel and
/// pedals as the others (seat.rs), so a driver sits each the same.
fn classic(g: &mut Grid, seat: bool) {
    let tube = 0.8;
    kbfill(g, [-0.32, -0.17, -1.0], [0.32, -0.12, 0.9], SUIT_DARK);
    boxy_nose(g, seat, SLOPE_BODY, SLOPE_CREAM);
    // The front bumper: a wide tube hoop ahead of the nose, its ends bent
    // back toward the front tyres, on two arms from the tray.
    let (x0, x1, z) = (0.4f32, 0.56f32, -1.14f32);
    for (y, half) in [(-0.07f32, x1), (0.1, x0)] {
        g.rod(kb(-half, y, z), kb(half, y, z), tube, METAL);
    }
    for side in [-1.0f32, 1.0] {
        g.rod(kb(side * x1, -0.07, z), kb(side * 0.62, -0.07, -0.98), tube, METAL);
        g.rod(kb(side * x0, 0.1, z), kb(side * x1, -0.07, z), tube, METAL);
        g.rod(kb(side * 0.16, -0.12, -1.0), kb(side * 0.2, -0.07, z), tube, METAL);
    }
    // The head lamps' chrome cups, on posts up from the nose, high enough
    // to show over the bumper (the glass is `kart_lamps`).
    for side in [-1.0f32, 1.0] {
        g.rod(kb(side * 0.15, -0.04, -0.94), kb(side * 0.2, 0.1, -0.98), 0.6, CHROME);
        g.ellipsoid(kb(side * 0.2, 0.13, -0.98), [1.3, 1.3, 1.0], CHROME);
    }
    slant_pods(g, seat, SLOPE_CREAM, SLOPE_BODY);
    boxy_seat(g, JACKET, 0.72, 0.8);
    v_engine(g);
    // The rear wing on two struts: a thin, wide plate with body-colour end
    // plates.
    for side in [-1.0f32, 1.0] {
        g.rod(kb(side * 0.22, 0.6, 0.7), kb(side * 0.26, 0.8, 0.84), 0.7, METAL);
        kbfill(g, [side * 0.48, 0.736, 0.76], [side * 0.52, 0.884, 0.94], FRAME);
    }
    // A voxel thick (y 0.81 to 0.885 on the grid's lines).
    kbfill(g, [-0.5, 0.811, 0.76], [0.5, 0.884, 0.94], FRAME);
    // The rear bumper: a tube across behind the engine, braced to the tray.
    g.rod(kb(-0.5, -0.08, 1.0), kb(0.5, -0.08, 1.0), tube, METAL);
    for side in [-1.0f32, 1.0] {
        g.rod(kb(side * 0.28, -0.12, 0.86), kb(side * 0.4, -0.08, 1.0), 0.8, METAL);
    }
}

/// Where design `name`'s right head and tail lights are on its body
/// (metres, before it is drawn bigger): just ahead of the head lamps' glass
/// and just behind the tail lamps (`kart_lamps`), so neither lights the
/// bodywork from within. The left ones mirror them.
pub fn lamp_points(name: &str) -> (Vec3, Vec3) {
    if design_of(name) == SLEEK {
        (Vec3::new(0.22, 0.0, -0.86), Vec3::new(0.2, 0.0, 1.06))
    } else {
        (Vec3::new(0.2, 0.13, -1.11), Vec3::new(0.26, -0.01, 1.04))
    }
}

/// A kart's lamps on the body's grid, for its design: the two nose lamps
/// (`head`) or the two tail lamps. lights.rs puts the light itself just
/// ahead of them (`lamp_points`).
fn kart_lamps(g: &mut Grid, design: usize, head: bool) {
    for side in [-1.0f32, 1.0] {
        match (design == SLEEK, head) {
            (false, true) => g.ellipsoid(kb(side * 0.2, 0.13, -1.04), [1.5, 1.5, 0.6], HEADLAMP),
            (false, false) => kbfill(g, [side * 0.2, -0.05, 0.96], [side * 0.32, 0.03, 1.0], TAILLAMP),
            // Slits in the nose's flanks, ahead of the front tyres.
            (true, true) => g.ellipsoid(kb(side * 0.15, 0.0, -0.84), [0.9, 0.7, 1.4], HEADLAMP),
            (true, false) => kbfill(g, [side * 0.14, -0.02, 0.99], [side * 0.22, 0.03, 1.03], TAILLAMP),
        }
    }
}

/// A kart's body in its design, whole or as seen from its own seat.
fn kart_body(g: &mut Grid, design: usize, seat: bool) {
    match design {
        CLASSIC => classic(g, seat),
        HEAVY => heavy(g, seat),
        _ => sleek(g, seat),
    }
}

/// The sleek kart, original, for the quick kart: smaller and longer than the
/// classic and smoother. A long, low, narrow nose with neon lines along it,
/// a thin front wing with end plates and tubes running forward to it, a
/// cream cowl with a smoked windscreen, slim slanted pods with cream flanks
/// outlined in neon, a thin roll hoop, a compact finned engine with two long
/// pipes glowing at the tips, and a small low wing edged in neon.
fn sleek(g: &mut Grid, seat: bool) {
    kbfill(g, [-0.27, -0.17, -1.05], [0.27, -0.12, 0.92], SUIT_DARK);
    // The nose: from a point just behind the wing to the cowl, rising and
    // widening, bevelled all over so it ramps, with a neon line along each
    // side of its top. From the seat it stays low and unlit.
    let (n0, n1) = (-1.2f32, -0.36f32);
    let top = if seat { 0.0 } else { 0.12 };
    let width = |t: f32| 0.07 + 0.17 * t;
    let height = move |t: f32| -0.1 + t * (top + 0.1);
    slab(g, kb, BV, (n0, n1), true, SLOPE_BODY, move |t| (0.0, width(t), -0.15, height(t)));
    if !seat {
        for side in [-1.0f32, 1.0] {
            let at = |t: f32| kb(side * width(t) * 0.6, height(t) + 0.05, n0 + (n1 - n0) * t);
            g.rod(at(0.15), at(1.0), 0.35, NEON);
        }
    }
    // The front wing: a dark plate a voxel thick and deep across the nose's
    // tip, low over the road, with end plates in the body colour a voxel
    // wide, and two tubes from beside the nose forward to each end plate.
    kbfill(g, [-0.59, -0.164, -1.224], [0.59, -0.091, -1.151], SUIT_DARK);
    for side in [-1.0f32, 1.0] {
        kbfill(g, [side * 0.53, -0.164, -1.299], [side * 0.59, -0.016, -1.151], FRAME);
        for y in [-0.13f32, -0.06] {
            g.rod(kb(side * 0.14, y, -0.78), kb(side * 0.55, y, -1.17), 0.5, METAL);
        }
    }
    if !seat {
        // The cowl round the steering column, cream and ramped, with a small
        // smoked windscreen leaning back on it.
        slab(g, kb, BV, (-0.5, -0.26), true, SLOPE_CREAM, |t| (0.0, 0.25 + 0.03 * t, -0.12, 0.1 + 0.06 * t));
        slab(g, kb, BV, (-0.48, -0.36), true, GLASS, |t| (0.0, 0.12, 0.12, 0.16 + 0.1 * t));
        let w = super::seat::WHEEL;
        g.rod(kb(0.0, 0.14, -0.3), kb(w.x, w.y - 0.03, w.z - 0.03), 0.6, METAL);
    }
    // Slim pods: the classic's slant, narrower and lower, in the body colour
    // with cream flanks, outlined along the top and bottom in neon.
    slant_pods_in(g, seat, (SLOPE_BODY, SLOPE_CREAM), 0.28, 0.5, 0.04);
    if !seat {
        for side in [-1.0f32, 1.0] {
            let x = side * 0.515;
            g.rod(kb(x, -0.01, -0.36), kb(x, 0.09, 0.17), 0.35, NEON);
            g.rod(kb(x, -0.1, -0.36), kb(x, -0.1, 0.17), 0.35, NEON);
        }
    }
    boxy_seat(g, SUIT_DARK, 0.74, 0.5);
    // The engine, compact: a gunmetal block with a chrome head, fins across
    // it, and two long chrome pipes out the left and back, glowing at the
    // tips.
    kbfill(g, [-0.2, -0.12, 0.6], [0.2, 0.2, 0.88], GUNMETAL);
    kbfill(g, [-0.17, 0.2, 0.62], [0.17, 0.28, 0.86], CHROME);
    for z in [0.66f32, 0.74, 0.82] {
        g.rod(kb(-0.2, 0.34, z), kb(0.2, 0.34, z), 0.45, METAL);
    }
    for y in [0.02f32, 0.12] {
        let end = kb(-0.3, y, 1.1);
        g.rod(kb(-0.18, y, 0.72), end, 0.6, CHROME);
        g.ellipsoid(kb(-0.3, y, 1.12), [0.8, 0.8, 0.6], NEON);
    }
    // The small rear wing on two struts behind the engine, low: a voxel
    // thick, in the body colour, with a neon trailing edge.
    for side in [-1.0f32, 1.0] {
        g.rod(kb(side * 0.12, 0.28, 0.8), kb(side * 0.14, 0.52, 0.95), 0.5, METAL);
        kbfill(g, [side * 0.3, 0.436, 0.9], [side * 0.36, 0.584, 1.04], FRAME);
    }
    kbfill(g, [-0.34, 0.511, 0.9], [0.34, 0.584, 1.04], FRAME);
    g.rod(kb(-0.3, 0.55, 1.06), kb(0.3, 0.55, 1.06), 0.35, NEON);
    // The rear bumper: a tube across behind the engine, braced to the tray.
    g.rod(kb(-0.42, -0.09, 1.04), kb(0.42, -0.09, 1.04), 0.6, METAL);
    for side in [-1.0f32, 1.0] {
        g.rod(kb(side * 0.24, -0.12, 0.88), kb(side * 0.34, -0.09, 1.04), 0.6, METAL);
    }
}

/// The heavy kart, original: the classic's shape built heavier, in the
/// body colour and gunmetal. A gunmetal nose with body-colour bands behind
/// a blocky bumper with body-colour ends, side pods in the body colour with
/// gunmetal panels, a dark seat, the roll hoop, and a bigger engine with two
/// stacks up behind the driver and two pipes out the left. No wing.
fn heavy(g: &mut Grid, seat: bool) {
    kbfill(g, [-0.34, -0.17, -1.0], [0.34, -0.12, 0.9], SUIT_DARK);
    boxy_nose(g, seat, SLOPE_GUNMETAL, SLOPE_BODY);
    // The front bumper: a gunmetal beam on two posts, a bar over it, and
    // body-colour blocks on its ends, out past the nose and the tyres.
    // A voxel each way, on the grid's lines: the beam from y -0.165 to
    // -0.09 and z -1.15 to -1.075, the bar over it from 0.06 to 0.135.
    let (z0, z1) = (-1.149f32, -1.076f32);
    kbfill(g, [-0.52, -0.164, z0], [0.52, -0.091, z1], GUNMETAL);
    kbfill(g, [-0.4, 0.061, z0], [0.4, 0.134, z1], GUNMETAL);
    for side in [-1.0f32, 1.0] {
        kbfill(g, [side * 0.14, -0.09, z0], [side * 0.22, 0.06, -1.0], GUNMETAL);
        kbfill(g, [side * 0.5, -0.164, z0 - 0.075], [side * 0.6, -0.016, z1], FRAME);
    }
    // The head lamps' housings: gunmetal boxes on the nose's corners (the
    // glass is `kart_lamps`).
    for side in [-1.0f32, 1.0] {
        kbfill(g, [side * 0.12, -0.06, -1.02], [side * 0.29, 0.2, -0.92], GUNMETAL);
    }
    boxy_pods(g, seat, FRAME, GUNMETAL);
    boxy_seat(g, SUIT_DARK, 0.72, 0.8);
    boxy_engine(g, GUNMETAL, 2, 1.0);
    // Two stacks up out of the engine's left side, leaning out.
    for x in [-0.16f32, -0.3] {
        let top = kb(x - 0.06, 0.8, 0.86);
        g.rod(kb(x, 0.3, 0.8), top, 0.9, METAL);
        g.ellipsoid(top, [0.9, 0.6, 0.9], SUIT_DARK);
    }
    // The rear bumper: a gunmetal beam with body-colour ends.
    kbfill(g, [-0.5, -0.15, 0.96], [0.5, -0.05, 1.04], GUNMETAL);
    for side in [-1.0f32, 1.0] {
        kbfill(g, [side * 0.46, -0.17, 0.92], [side * 0.58, 0.02, 1.08], FRAME);
    }
}

/// Body metres to kart driver grid coordinates.
fn kd(x: f32, y: f32, z: f32) -> [f32; 3] {
    [16.0 + x / KDV, (y - KD_Y0) / KDV, 16.0 + (z - KD_Z0) / KDV]
}

/// The kart's driver, leaning back in the bucket seat with both hands on the
/// wheel: a cream full-face helmet with a stripe, ears and a dark visor, a
/// suit in the kart's dark shade and trim-coloured gloves.
fn kart_driver(g: &mut Grid) {
    for side in [-1.0f32, 1.0] {
        // Thighs forward from the seat, shins down to boots on the pedals.
        g.rod(kd(side * 0.1, 0.04, 0.32), kd(side * 0.13, 0.16, 0.0), 2.0, TROUSERS);
        g.rod(kd(side * 0.13, 0.16, 0.0), kd(side * 0.12, -0.03, -0.38), 1.7, TROUSERS);
        g.ellipsoid(kd(side * 0.12, -0.06, -0.42), [1.7, 1.5, 2.6], TYRE);
        // Arms: out to an elbow, then in to the gloves at ten to two.
        let hand = [side * 0.09, 0.4, -0.12];
        g.rod(kd(side * 0.2, 0.44, 0.2), kd(side * 0.26, 0.33, 0.04), 1.6, JACKET);
        g.rod(kd(side * 0.26, 0.33, 0.04), kd(hand[0], hand[1], hand[2]), 1.4, JACKET);
        g.ellipsoid(kd(hand[0], hand[1], hand[2]), [1.5, 1.5, 1.5], HELMET);
    }
    // Torso, reclined, with a cream band across the chest.
    g.rod(kd(0.0, 0.1, 0.32), kd(0.0, 0.4, 0.24), 3.5, JACKET);
    g.ellipsoid(kd(0.0, 0.45, 0.22), [4.6, 2.0, 2.6], JACKET);
    g.rod(kd(-0.17, 0.34, 0.08), kd(0.17, 0.34, 0.08), 0.8, CREAM);
    // Helmet: cream shell, team stripe over the top, ears, visor, chin.
    g.ellipsoid(kd(0.0, 0.64, 0.26), [3.3, 3.3, 3.5], CREAM);
    g.rod(kd(0.0, 0.76, 0.14), kd(0.0, 0.74, 0.4), 0.9, FRAME);
    g.rod(kd(0.0, 0.66, 0.4), kd(0.0, 0.54, 0.4), 0.9, FRAME);
    for side in [-1.0f32, 1.0] {
        g.ellipsoid(kd(side * 0.148, 0.64, 0.26), [0.6, 1.7, 1.7], HELMET);
    }
    g.ellipsoid(kd(0.0, 0.66, 0.135), [2.4, 1.1, 1.0], VISOR);
    g.ellipsoid(kd(0.0, 0.56, 0.15), [1.5, 0.9, 1.0], CREAM);
}

/// A fat slick on a deep dish rim, axle along X, hub at the grid's centre,
/// radius `r` and width `w`, metres: smooth shoulders, a six-spoke rim and a
/// trim-coloured hub cap, on a dark rim; the sleek's rim is cream and its
/// hub cap neon.
fn kart_wheel(g: &mut Grid, r: f32, w: f32, design: usize) {
    let (rim, cap) = if design == SLEEK { (CREAM, NEON) } else { (SUIT_DARK, HELMET) };
    let v = r * 1.06 / 16.0;
    for y in 0..32 {
        for z in 0..32 {
            let (py, pz) = ((y as f32 + 0.5 - 16.0) * v, (z as f32 + 0.5 - 16.0) * v);
            let rho = (py * py + pz * pz).sqrt();
            let ang = pz.atan2(py);
            for x in 0..32 {
                let px = (x as f32 + 0.5 - 16.0) * v;
                let u = px.abs() / (w * 0.5);
                if u > 1.0 {
                    continue;
                }
                // Round shoulders: the tread curls in toward the sidewalls.
                let edge = r - 0.045 * u.powi(5) - 0.02 * u.powi(2);
                if rho <= edge && rho >= r * 0.6 {
                    g.set(x, y, z, TYRE);
                } else if rho < r * 0.6 && u < 0.9 {
                    // The rim: a face near the sidewall with six cut-outs.
                    let spoke = ((ang / (std::f32::consts::TAU / 6.0)).fract() - 0.5).abs() < 0.2 && (0.3 * r..0.52 * r).contains(&rho);
                    if rho < 0.2 * r && u > 0.55 {
                        g.set(x, y, z, cap);
                    } else if !spoke && (u > 0.7 || rho < 0.2 * r || rho > 0.5 * r) {
                        g.set(x, y, z, rim);
                    }
                }
            }
        }
    }
}

/// A paddle-and-knob sand tyre on a dished rim, axle along X, hub at the
/// grid's centre. `r` is the tyre's radius, `w` its width, metres.
fn wheel(g: &mut Grid, r: f32, w: f32) {
    let v = r * 1.06 / 16.0;
    for y in 0..32 {
        for z in 0..32 {
            let (py, pz) = ((y as f32 + 0.5 - 16.0) * v, (z as f32 + 0.5 - 16.0) * v);
            let rho = (py * py + pz * pz).sqrt();
            let ang = pz.atan2(py);
            for x in 0..32 {
                let px = (x as f32 + 0.5 - 16.0) * v;
                if px.abs() > w * 0.5 {
                    continue;
                }
                // Rounded shoulders: the outer edge falls away near the sides.
                let edge = r - 0.05 * ((px.abs() / (w * 0.5)).powi(4));
                // Knobs every 22.5 degrees stand proud of the carcass.
                let knob = ((ang / (std::f32::consts::TAU / 16.0)).fract() - 0.5).abs() < 0.22;
                let outer = if knob { edge } else { edge - 0.03 };
                if rho <= outer && rho >= r * 0.6 {
                    g.set(x, y, z, TYRE);
                } else if rho < r * 0.6 && px.abs() < w * 0.42 {
                    // The rim: a dish with five holes, its face near the
                    // tyre's sidewall so it catches the light.
                    let hole = ((ang / (std::f32::consts::TAU / 5.0)).fract() - 0.5).abs() < 0.18 && (0.25 * r..0.47 * r).contains(&rho);
                    if !hole && (px.abs() > w * 0.32 || rho < 0.15 * r || rho > 0.52 * r) {
                        g.set(x, y, z, METAL);
                    }
                }
            }
        }
    }
}

/// A rod along +X from the pivot, `len` metres in a grid of `vox` voxels.
fn bar(g: &mut Grid, len: f32, vox: f32, r: f32, c: u8) {
    g.rod([4.0, 16.0, 16.0], [4.0 + len / vox, 16.0, 16.0], r, c);
}

/// The steering wheel, round in the XY plane about the pivot, and in first
/// person the gloves on its rim at ten to two.
fn steering(g: &mut Grid, hands: bool) {
    let n = 20;
    for k in 0..n {
        let (a0, a1) = (k as f32 / n as f32 * std::f32::consts::TAU, (k + 1) as f32 / n as f32 * std::f32::consts::TAU);
        g.rod([16.0 + 5.5 * a0.cos(), 16.0 + 5.5 * a0.sin(), 16.0], [16.0 + 5.5 * a1.cos(), 16.0 + 5.5 * a1.sin(), 16.0], 0.55, TYRE);
    }
    for a in [0.0f32, std::f32::consts::PI, -std::f32::consts::FRAC_PI_2] {
        g.rod([16.0, 16.0, 16.0], [16.0 + 5.0 * a.cos(), 16.0 + 5.0 * a.sin(), 16.0], 0.4, METAL);
    }
    g.ellipsoid([16.0, 16.0, 16.5], [1.0, 1.0, 0.8], METAL);
    if hands {
        for side in [-1.0f32, 1.0] {
            let a = std::f32::consts::FRAC_PI_2 - side * 1.0;
            let (x, y) = (16.0 + 5.5 * a.cos(), 16.0 + 5.5 * a.sin());
            g.ellipsoid([x, y, 16.5], [1.2, 1.4, 1.3], BOOT);
            // The cuff, back toward the driver and down out of the view.
            g.rod([x, y - 0.5, 17.5], [x + side * 2.0, y - 6.0, 31.0], 0.9, JACKET);
        }
    }
}

/// The driver sitting in, hands on the wheel. Drawn in the chase camera only.
fn driver(g: &mut Grid) {
    for side in [-1.0f32, 1.0] {
        // Thighs forward from the seat, shins down to the pedals.
        g.rod(d(side * 0.12, 0.36, 0.15), d(side * 0.14, 0.55, -0.45), 2.2, TROUSERS);
        g.rod(d(side * 0.14, 0.55, -0.45), d(side * 0.14, 0.25, -0.95), 1.9, TROUSERS);
        g.ellipsoid(d(side * 0.14, 0.22, -1.02), [1.6, 1.6, 2.4], BOOT);
        // Arms from the shoulders to the wheel.
        let hand = Vec3::new(side * 0.13, WHEEL_AT.y + 0.04, WHEEL_AT.z + 0.04);
        g.rod(d(side * 0.2, 1.02, 0.28), d(side * 0.2, 0.8, 0.0), 1.6, JACKET);
        g.rod(d(side * 0.2, 0.8, 0.0), d(hand.x, hand.y, hand.z), 1.4, JACKET);
        g.ellipsoid(d(hand.x, hand.y, hand.z), [1.4, 1.4, 1.4], BOOT);
    }
    g.rod(d(0.0, 0.38, 0.28), d(0.0, 1.0, 0.32), 4.2, JACKET);
    g.ellipsoid(d(0.0, 1.17, 0.27), [2.4, 2.7, 2.6], SKIN);
    g.ellipsoid(d(0.0, 1.22, 0.29), [2.9, 2.9, 3.0], HELMET);
    g.fill(
        [d(0.0, 0.0, 0.0)[0] as i32 - 2, d(0.0, 1.15, 0.0)[1] as i32, d(0.0, 0.0, 0.17)[2] as i32 - 2],
        [d(0.0, 0.0, 0.0)[0] as i32 + 3, d(0.0, 1.24, 0.0)[1] as i32, d(0.0, 0.0, 0.17)[2] as i32],
        SUIT_DARK,
    );
}

/// Body metres to ATV grid coordinates.
fn a(x: f32, y: f32, z: f32) -> [f32; 3] {
    [16.0 + x / AV, (y - A_Y0) / AV, 16.0 + z / AV]
}

/// Body metres to ATV rider grid coordinates.
fn ar(x: f32, y: f32, z: f32) -> [f32; 3] {
    [16.0 + x / RV, (y - R_Y0) / RV, 16.0 + (z - R_Z0) / RV]
}

/// A utility ATV, original: a tube frame and skid plate under a single-
/// cylinder engine, green plastics with a hood and arched fenders over all
/// four wheels, steel racks front and back, a long seat, footboards, a front
/// bumper with twin lamps, and the exhaust up the right side to a muffler
/// under the rear rack. The ground is 0.42 m under the body origin; the
/// front axle is 0.69 m ahead of it and the rear 0.56 m behind.
fn atv(g: &mut Grid) {
    let (front, rear) = (-0.69f32, 0.56f32);
    // Frame rails, the skid plate under them and the engine between.
    for side in [-1.0f32, 1.0] {
        g.rod(a(side * 0.2, -0.17, -0.98), a(side * 0.2, -0.17, 0.9), 0.6, METAL);
        g.rod(a(side * 0.2, -0.17, -0.98), a(side * 0.2, 0.12, -0.98), 0.6, METAL);
    }
    boxfill(g, a, [-0.2, -0.24, -0.62], [0.2, -0.18, 0.5], SUIT_DARK);
    g.ellipsoid(a(0.0, -0.04, 0.0), [0.2 / AV, 0.16 / AV, 0.3 / AV], METAL);
    g.ellipsoid(a(0.0, 0.1, -0.12), [0.13 / AV, 0.09 / AV, 0.13 / AV], SUIT_DARK);
    // Footboards, with a raised lip at the back.
    for side in [-1.0f32, 1.0] {
        boxfill(g, a, [side * 0.2, -0.17, -0.34], [side * 0.5, -0.11, 0.24], SUIT_DARK);
        boxfill(g, a, [side * 0.42, -0.11, 0.16], [side * 0.5, 0.0, 0.24], SUIT_DARK);
    }
    // Fenders: shells arched over each wheel, a little wider than the tyre,
    // and an inner skirt down to the frame.
    let arch = |t: f32| 0.2 + 0.12 * (std::f32::consts::PI * t).sin();
    for (z0, z1) in [(front - 0.38, front + 0.38), (rear - 0.38, rear + 0.4)] {
        slab(g, a, AV, (z0, z1), true, FRAME, move |t| (0.26, 0.68, arch(t) - 0.06, arch(t)));
        slab(g, a, AV, (z0 + 0.06, z1 - 0.06), true, FRAME, move |t| (0.26, 0.31, -0.02, arch(t)));
    }
    // The hood, rising from the bumper to the tank, and the rear body
    // under the seat.
    slab(g, a, AV, (-1.0, -0.3), true, FRAME, |t| (0.0, 0.27, 0.0, 0.16 + 0.12 * t));
    slab(g, a, AV, (0.0, 0.94), true, FRAME, |t| (0.0, 0.27, 0.02, 0.26 - 0.06 * t));
    // Tank and its cap, the seat along the top.
    g.ellipsoid(a(0.0, 0.3, -0.26), [0.17 / AV, 0.1 / AV, 0.2 / AV], FRAME);
    g.ellipsoid(a(0.0, 0.38, -0.3), [0.05 / AV, 0.03 / AV, 0.05 / AV], METAL);
    g.ellipsoid(a(0.0, 0.31, 0.24), [0.17 / AV, 0.075 / AV, 0.38 / AV], SUIT_DARK);
    // Steering column up to the bars.
    g.rod(a(0.0, 0.26, -0.36), a(0.0, ATV_BARS_AT.y - 0.03, ATV_BARS_AT.z), 0.7, METAL);
    // Racks: a rail each side over a grid of cross bars, on posts.
    for (z0, z1, y) in [(-1.0f32, -0.48f32, 0.36f32), (0.44, 0.98, 0.38)] {
        for side in [-1.0f32, 1.0] {
            g.rod(a(side * 0.44, y, z0), a(side * 0.44, y, z1), 0.55, SUIT_DARK);
            g.rod(a(side * 0.3, y - 0.12, (z0 + z1) * 0.5), a(side * 0.3, y, (z0 + z1) * 0.5), 0.5, SUIT_DARK);
        }
        for k in 0..4 {
            let z = z0 + (z1 - z0) * k as f32 / 3.0;
            g.rod(a(-0.44, y, z), a(0.44, y, z), 0.5, SUIT_DARK);
        }
    }
    // Front bumper and its lamps, and an amber tail lamp.
    for side in [-1.0f32, 1.0] {
        g.rod(a(side * 0.26, -0.08, -1.06), a(side * 0.26, 0.22, -1.06), 0.7, SUIT_DARK);
        g.rod(a(side * 0.26, -0.08, -1.06), a(side * 0.2, -0.17, -0.98), 0.7, SUIT_DARK);
        g.ellipsoid(a(side * 0.15, 0.2, -0.99), [0.065 / AV, 0.05 / AV, 0.035 / AV], CREAM);
    }
    for y in [-0.08f32, 0.08, 0.22] {
        g.rod(a(-0.26, y, -1.06), a(0.26, y, -1.06), 0.6, SUIT_DARK);
    }
    boxfill(g, a, [-0.1, 0.12, 0.94], [0.1, 0.18, 0.98], HELMET);
    // Exhaust up the right side to a muffler under the rear rack.
    g.rod(a(0.12, 0.02, -0.1), a(0.22, 0.06, 0.3), 0.75, METAL);
    g.rod(a(0.22, 0.06, 0.3), a(0.24, 0.16, 0.7), 0.75, METAL);
    g.ellipsoid(a(0.24, 0.17, 0.8), [0.06 / AV, 0.06 / AV, 0.12 / AV], SUIT_DARK);
    // Amber trim along each fender's outer edge.
    for z in [front, rear] {
        for side in [-1.0f32, 1.0] {
            g.rod(a(side * 0.68, 0.24, z - 0.3), a(side * 0.68, 0.24, z + 0.3), 0.5, HELMET);
        }
    }
}

/// The ATV's handlebars, across X about the pivot at the grid's centre:
/// a riser, a bar swept back to rubber grips, brake levers and a lamp pod.
/// With `hands` the gloves are on the grips, cuffs back toward the rider.
fn atv_bars(g: &mut Grid, hands: bool) {
    let v = 0.03;
    let p = |x: f32, y: f32, z: f32| [16.0 + x / v, 16.0 + y / v, 16.0 + z / v];
    g.rod(p(0.0, -0.03, 0.0), p(0.0, 0.03, 0.02), 1.2, METAL);
    for side in [-1.0f32, 1.0] {
        g.rod(p(0.0, 0.03, 0.02), p(side * 0.2, 0.04, 0.04), 0.7, METAL);
        g.rod(p(side * 0.2, 0.04, 0.04), p(side * (ATV_BAR_HALF - 0.1), 0.06, 0.07), 0.7, METAL);
        g.rod(p(side * (ATV_BAR_HALF - 0.1), 0.06, 0.07), p(side * ATV_BAR_HALF, 0.06, 0.08), 1.2, TYRE);
        g.rod(p(side * 0.2, 0.05, 0.02), p(side * 0.3, 0.05, -0.02), 0.4, SUIT_DARK);
        if hands {
            g.ellipsoid(p(side * ATV_GRIP, 0.07, 0.07), [1.6, 1.6, 1.8], BOOT);
            g.rod(p(side * ATV_GRIP, 0.05, 0.1), p(side * (ATV_GRIP + 0.04), -0.12, 0.42), 1.1, JACKET);
        }
    }
    g.ellipsoid(p(0.0, 0.04, -0.05), [2.4, 1.4, 1.4], FRAME);
}

/// The ATV's rider, astride the seat, knees out, boots on the footboards,
/// hands on the grips: amber helmet with a dark visor, jacket and trousers
/// in the ATV's block, dark boots and gloves.
fn atv_rider_legs(g: &mut Grid) {
    for side in [-1.0f32, 1.0] {
        g.rod(ar(side * 0.11, 0.42, 0.2), ar(side * 0.26, 0.46, -0.14), 2.3, TROUSERS);
        g.rod(ar(side * 0.26, 0.46, -0.14), ar(side * 0.32, -0.02, -0.04), 1.9, TROUSERS);
        g.ellipsoid(ar(side * 0.32, -0.06, -0.08), [1.7, 1.6, 2.8], BOOT);
    }
    // Hips on the seat.
    g.ellipsoid(ar(0.0, 0.44, 0.22), [3.6, 2.2, 3.0], TROUSERS);
}

/// The rider's waist, which the upper half turns about.
const ATV_WAIST: Vec3 = Vec3::new(0.0, 0.46, 0.22);

fn atv_rider_torso(g: &mut Grid) {
    let bars = ATV_BARS_AT;
    for side in [-1.0f32, 1.0] {
        let hand = [side * ATV_GRIP, bars.y + 0.07, bars.z + 0.07];
        g.rod(ar(side * 0.19, 0.86, 0.1), ar(side * 0.3, 0.7, -0.1), 1.6, JACKET);
        g.rod(ar(side * 0.3, 0.7, -0.1), ar(hand[0], hand[1], hand[2]), 1.4, JACKET);
        g.ellipsoid(ar(hand[0], hand[1], hand[2]), [1.4, 1.4, 1.5], BOOT);
    }
    // The torso leaning a little forward.
    g.rod(ar(0.0, 0.46, 0.22), ar(0.0, 0.84, 0.1), 3.6, JACKET);
    g.ellipsoid(ar(0.0, 0.82, 0.1), [4.4, 2.6, 2.8], JACKET);
    // Helmet, visor and chin bar.
    g.ellipsoid(ar(0.0, 1.06, 0.06), [3.2, 3.3, 3.5], HELMET);
    g.ellipsoid(ar(0.0, 1.07, -0.075), [2.4, 1.1, 1.0], VISOR);
    g.ellipsoid(ar(0.0, 0.97, -0.07), [1.6, 1.0, 1.0], HELMET);
}

/// The vehicle models, in the order of the constants above. `spec` sizes
/// the wheel.
/// `palette` gains the beach buggy's colour block: the shared block with
/// the frame colour made blue.
pub fn models(spec: &Spec, palette: &mut Vec<[f32; 4]>) -> Vec<Model> {
    let at = |m: &mut Model, p: [f32; 3]| m.pivot = Vec3::from(p);
    let blue = palette.len() as u32;
    let shared: Vec<[f32; 4]> = palette.iter().take(crate::models::FIXED_SLOTS).copied().collect();
    palette.extend(shared);
    if let Some(c) = palette.get_mut(blue as usize + FRAME as usize) {
        *c = crate::models::srgb(BUGGY_BLUE.0, BUGGY_BLUE.1, BUGGY_BLUE.2, 0.0);
    }
    let mut out = Vec::new();
    let mut g = Grid::new();
    rail(&mut g, false, false);
    let mut m = g.build(CV, 1.0, 1.7);
    at(&mut m, b(0.0, 0.0, 0.0));
    out.push(m);
    let mut g = Grid::new();
    rail(&mut g, false, true);
    let mut m = g.build(CV, 1.0, 1.7);
    at(&mut m, b(0.0, 0.0, 0.0));
    m.block = blue;
    out.push(m);
    let mut g = Grid::new();
    wheel(&mut g, spec.wheel_radius, spec.tyre_width);
    let wv = spec.wheel_radius * 1.06 / 16.0;
    let mut m = g.build(wv, 0.4, 0.8);
    at(&mut m, [16.0, 16.0, 16.0]);
    out.push(m);
    for (len, vox, r, c) in [(ARM_LEN, 0.025, 0.9, FRAME), (COIL_LEN, 0.016, 2.6, PACK), (SHAFT_LEN, 0.016, 1.0, METAL)] {
        let mut g = Grid::new();
        bar(&mut g, len, vox, r, c);
        if c == PACK {
            // Coils round the body of the damper.
            let turns = 7;
            for k in 0..turns * 8 {
                let (a0, a1) = (k as f32 / 8.0 * std::f32::consts::TAU, (k + 1) as f32 / 8.0 * std::f32::consts::TAU);
                let x0 = 4.0 + (k as f32 / (turns * 8) as f32) * len / vox;
                let x1 = 4.0 + ((k + 1) as f32 / (turns * 8) as f32) * len / vox;
                g.rod([x0, 16.0 + 4.2 * a0.cos(), 16.0 + 4.2 * a0.sin()], [x1, 16.0 + 4.2 * a1.cos(), 16.0 + 4.2 * a1.sin()], 0.8, HELMET);
            }
        }
        let mut m = g.build(vox, 0.1, 0.1);
        at(&mut m, [4.0, 16.0, 16.0]);
        out.push(m);
    }
    let mut g = Grid::new();
    steering(&mut g, false);
    let mut m = g.build(0.02, 0.2, 0.3);
    at(&mut m, [16.0, 16.0, 16.0]);
    out.push(m);
    let mut g = Grid::new();
    driver(&mut g);
    let mut m = g.build(DV, 0.4, 1.3);
    at(&mut m, [16.0, 0.0, 16.0]);
    out.push(m);
    let mut g = Grid::new();
    steering(&mut g, true);
    let mut m = g.build(0.02, 0.2, 0.3);
    at(&mut m, [16.0, 16.0, 16.0]);
    out.push(m);
    let mut g = Grid::new();
    rail(&mut g, true, false);
    let mut m = g.build(CV, 1.0, 1.7);
    at(&mut m, b(0.0, 0.0, 0.0));
    out.push(m);
    let mut g = Grid::new();
    rail(&mut g, true, true);
    let mut m = g.build(CV, 1.0, 1.7);
    at(&mut m, b(0.0, 0.0, 0.0));
    m.block = blue;
    out.push(m);
    let mut g = Grid::new();
    bar(&mut g, ARM_LEN, 0.025, 0.9, FRAME);
    let mut m = g.build(0.025, 0.1, 0.1);
    at(&mut m, [4.0, 16.0, 16.0]);
    m.block = blue;
    out.push(m);
    // The karts, each with a block of its own: the frame colour is the
    // body, with the trim, cream, suit and visor colours beside it.
    let mut blocks = [0u32; KARTS];
    for (i, block) in blocks.iter_mut().enumerate() {
        let start = palette.len() as u32;
        let shared: Vec<[f32; 4]> = palette.iter().take(crate::models::FIXED_SLOTS).copied().collect();
        palette.extend(shared);
        let ((r, g, b), (tr, tg, tb)) = KART_COLOURS[i];
        let dark = |c: u8| (c as f32 * 0.62) as u8;
        for (slot, (r, g, b)) in [
            (FRAME, (r, g, b)),
            (HELMET, (tr, tg, tb)),
            (CREAM, KART_CREAM),
            (GUNMETAL, KART_GUNMETAL),
            (SLOPE_BODY, (r, g, b)),
            (SLOPE_CREAM, KART_CREAM),
            (SLOPE_GUNMETAL, KART_GUNMETAL),
            (CHROME, (166, 174, 186)),
            (JACKET, (dark(r), dark(g), dark(b))),
            (TROUSERS, (34, 34, 42)),
            (VISOR, (18, 26, 52)),
            (GLASS, (84, 104, 128)),
        ] {
            if let Some(c) = palette.get_mut(start as usize + slot as usize) {
                *c = crate::models::srgb(r, g, b, 0.0);
            }
        }
        let (nr, ng, nb) = KART_NEON[i];
        if let Some(c) = palette.get_mut(start as usize + NEON as usize) {
            *c = crate::models::srgb(nr, ng, nb, NEON_GLOW);
        }
        *block = start;
    }
    for design in 0..DESIGNS {
        for &block in &blocks {
            let mut g = Grid::new();
            kart_body(&mut g, design, false);
            let (vox, pivot) = kart_grid();
            let mut m = kart_mesh(g, vox, 0.7, 1.0);
            at(&mut m, pivot);
            m.block = block;
            out.push(m);
        }
    }
    for design in 0..DESIGNS {
        for &block in &blocks {
            let mut g = Grid::new();
            kart_wheel(&mut g, KART_R, KART_W, design);
            let mut m = kart_mesh(g, KART_R * 1.06 / 16.0, 0.4, 0.8);
            at(&mut m, [16.0, 16.0, 16.0]);
            m.block = block;
            out.push(m);
        }
    }
    for &block in &blocks {
        let mut g = Grid::new();
        kart_driver(&mut g);
        let mut m = g.build(KDV, 0.4, 1.3);
        at(&mut m, kd(0.0, 0.0, 0.0));
        m.block = block;
        out.push(m);
    }
    // The ATV, in a block of its own colours.
    let block = palette.len() as u32;
    let shared: Vec<[f32; 4]> = palette.iter().take(crate::models::FIXED_SLOTS).copied().collect();
    palette.extend(shared);
    for (slot, (r, g, b)) in ATV_COLOURS {
        if let Some(c) = palette.get_mut(block as usize + slot as usize) {
            *c = crate::models::srgb(r, g, b, 0.0);
        }
    }
    let mut g = Grid::new();
    atv(&mut g);
    let mut m = g.build(AV, 0.75, 1.3);
    at(&mut m, a(0.0, 0.0, 0.0));
    m.block = block;
    out.push(m);
    let mut g = Grid::new();
    wheel(&mut g, ATV_R, ATV_W);
    let mut m = g.build(ATV_R * 1.06 / 16.0, 0.4, 0.8);
    at(&mut m, [16.0, 16.0, 16.0]);
    m.block = block;
    out.push(m);
    let mut g = Grid::new();
    bar(&mut g, ATV_ARM_LEN, 0.02, 1.2, SUIT_DARK);
    let mut m = g.build(0.02, 0.1, 0.1);
    at(&mut m, [4.0, 16.0, 16.0]);
    m.block = block;
    out.push(m);
    for hands in [false, true] {
        let mut g = Grid::new();
        atv_bars(&mut g, hands);
        let mut m = g.build(0.03, 0.4, 0.3);
        at(&mut m, [16.0, 16.0, 16.0]);
        m.block = block;
        out.push(m);
    }
    let mut g = Grid::new();
    atv_rider_legs(&mut g);
    let mut m = g.build(RV, 0.4, 1.3);
    at(&mut m, ar(0.0, 0.0, 0.0));
    m.block = block;
    out.push(m);
    let mut g = Grid::new();
    atv_rider_torso(&mut g);
    let mut m = g.build(RV, 0.4, 1.3);
    at(&mut m, ar(ATV_WAIST.x, ATV_WAIST.y, ATV_WAIST.z));
    m.block = block;
    out.push(m);
    // The karts' lamps, in a block with the lamp glass in it.
    let block = palette.len() as u32;
    let shared: Vec<[f32; 4]> = palette.iter().take(crate::models::FIXED_SLOTS).copied().collect();
    palette.extend(shared);
    for (slot, (r, g, b), e) in [(HEADLAMP, (240, 234, 214), 2.6), (TAILLAMP, (230, 34, 24), 3.2)] {
        if let Some(c) = palette.get_mut(block as usize + slot as usize) {
            *c = crate::models::srgb(r, g, b, e);
        }
    }
    for design in 0..DESIGNS {
        for head in [true, false] {
            let mut g = Grid::new();
            kart_lamps(&mut g, design, head);
            let (vox, pivot) = kart_grid();
            // The glass bevelled round.
            let mut m = g.build_bevelled(vox, 0.7, 1.0, &[], &[HEADLAMP, TAILLAMP]);
            at(&mut m, pivot);
            m.block = block;
            out.push(m);
        }
    }
    for design in 0..DESIGNS {
        for &block in &blocks {
            let mut g = Grid::new();
            kart_body(&mut g, design, true);
            let (vox, pivot) = kart_grid();
            let mut m = kart_mesh(g, vox, 0.7, 1.0);
            at(&mut m, pivot);
            m.block = block;
            out.push(m);
        }
    }
    for stage in 1..=WEAR_STAGES {
        for design in 0..DESIGNS {
            for (colour, &block) in blocks.iter().enumerate() {
                let mut g = Grid::new();
                kart_body(&mut g, design, false);
                batter(&mut g, stage, (design * KARTS + colour) as u32);
                let (vox, pivot) = kart_grid();
                let mut m = kart_mesh(g, vox, 0.7, 1.0);
                at(&mut m, pivot);
                m.block = block;
                out.push(m);
            }
        }
    }
    debug_assert_eq!(out.len(), COUNT);
    out
}

/// Dents a battered kart has at each stage of wear (`KART_WORN`): each
/// stage keeps the last one's and adds more, the later ones bigger.
const DENTS: [usize; WEAR_STAGES] = [5, 11, 18];
/// The surface voxels of a body the dents are sized for: the classic and
/// heavy karts have about this many, the sleek one 414.
const BATTER_SURFACE: f32 = 550.0;

/// Knock dents and chunks out of a kart body, as many as `stage` (1 to 3)
/// of wear has, where `seed` puts them: each takes the voxels within a
/// voxel or two of a point on the body's surface and leaves bare gunmetal
/// round the hole.
fn batter(g: &mut Grid, stage: usize, seed: u32) {
    let mut surface = Vec::new();
    for y in 0..32 {
        for z in 0..32 {
            for x in 0..32 {
                if g.get(x, y, z).is_none() {
                    continue;
                }
                let open = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)].iter().any(|&(dx, dy, dz)| g.get(x + dx, y + dy, z + dz).is_none());
                // Not the underside, which nobody sees.
                if open && y > 2 {
                    surface.push([x, y, z]);
                }
            }
        }
    }
    if surface.is_empty() {
        return;
    }
    let mut state = seed.wrapping_mul(2654435761).wrapping_add(0x9e37_79b9) | 1;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };
    let dents = DENTS[(stage.clamp(1, WEAR_STAGES)) - 1];
    // Dents as big against the body on a small kart as on a large one.
    let size = (surface.len() as f32 / BATTER_SURFACE).sqrt().clamp(0.7, 1.2);
    for i in 0..dents {
        let at = surface[next() as usize % surface.len()];
        let big = if i >= DENTS[1] { 1.0 } else if i >= DENTS[0] { 0.5 } else { 0.0 };
        let r = (1.1 + big * 1.0 + (next() % 100) as f32 / 100.0 * 0.7) * size;
        let rim = r + 1.3;
        let reach = rim.ceil() as i32;
        for dy in -reach..=reach {
            for dz in -reach..=reach {
                for dx in -reach..=reach {
                    let d = ((dx * dx + dy * dy + dz * dz) as f32).sqrt();
                    let (x, y, z) = (at[0] + dx, at[1] + dy, at[2] + dz);
                    let Some(c) = g.get(x, y, z) else { continue };
                    if d <= r {
                        g.clear(x, y, z);
                    } else if d <= rim && c != GLASS && c != HEADLAMP {
                        g.set(x, y, z, GUNMETAL);
                    }
                }
            }
        }
    }
}

fn wrap(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

fn put(out: &mut Vec<(usize, Instance)>, models: &[Model], i: usize, pos: Vec3, q: Quat, shadow: f32) {
    let Some(md) = models.get(i) else { return };
    out.push((
        i,
        Instance {
            pos_yaw: [pos.x, pos.y, pos.z, 0.0],
            info: [md.voxel, md.pivot.x, md.pivot.y, md.pivot.z],
            tint: [1.0, 1.0, 1.0, 0.0],
            rot: [q.x, q.y, q.z, q.w],
            shift: [0.0, 0.0, 0.0, shadow],
            flesh: [[0.0; 4]; 3],
            glow: [0.0; 4],
            fade: [0.0; 4],
        },
    ));
}

/// The car's instances, `alpha` of the way through the step. `driver` draws
/// the driver (the chase camera, or a parked car's empty seat when false);
/// `hands` draws the first-person gloves on the wheel.
pub fn instances(v: &Vehicle, alpha: f32, base: usize, models: &[Model], driver: bool, hands: bool, out: &mut Vec<(usize, Instance)>) {
    instances_in(v, alpha, base, models, driver, hands, 0, out);
}

/// `instances`, for a kart in colour `colour` (0 the player's red, then
/// KART_COLOURS) and the first design; other vehicles ignore it.
#[allow(clippy::too_many_arguments)]
pub fn instances_in(v: &Vehicle, alpha: f32, base: usize, models: &[Model], driver: bool, hands: bool, colour: usize, out: &mut Vec<(usize, Instance)>) {
    instances_ridden(v, alpha, base, models, driver, hands, colour, None, out);
}

/// `instances_in`, a kart driven by `rider` (a bot build sat in it, seat.rs)
/// rather than the kart's own driver. The bot's models come after the guns,
/// which come after the vehicles'.
#[allow(clippy::too_many_arguments)]
pub fn instances_ridden(v: &Vehicle, alpha: f32, base: usize, models: &[Model], driver: bool, hands: bool, colour: usize, rider: Option<&super::seat::Rider>, out: &mut Vec<(usize, Instance)>) {
    let (pos, rot) = v.pose(alpha);
    let (vr, vp) = v.visual_lean(alpha);
    let shown = rot * Quat::from_rotation_z(vr) * Quat::from_rotation_x(vp);
    if v.spec.model == "kart" {
        // Slammed, it hops, but not seen from its own seat, which stays
        // where the kart is.
        let pos = if hands { pos } else { pos + Vec3::Y * v.bounce.at(alpha) };
        let design = design_of(&v.spec.name);
        kart_instances(v, alpha, base, models, (driver, hands), (design, colour), rider, (pos, rot, shown), out);
        return;
    }
    if v.spec.model == "atv" {
        atv_instances(v, alpha, base, models, (driver, hands), (pos, rot, shown), out);
        return;
    }
    let buggy = v.spec.model == "beach_buggy";
    let (body, seat, arm) = if buggy { (BEACH, BEACH_FP, BEACH_ARM) } else { (RAIL, RAIL_FP, ARM) };
    if hands {
        // From the seat: the open frame in view, the whole one in the shadow.
        put(out, models, base + seat, pos, shown, crate::ride::NO_SHADOW);
        put(out, models, base + body, pos, shown, crate::ride::SHADOW_ONLY);
    } else {
        put(out, models, base + body, pos, shown, 0.0);
    }
    let up = rot * Vec3::Y;
    let steer = v.prev_steer + (v.steer - v.prev_steer) * alpha;
    let s = &v.spec;
    for w in &v.wheels {
        let t = w.prev_t + (w.t - w.prev_t) * alpha;
        let mount = pos + rot * w.mount;
        let hub = mount - up * t;
        let side = if w.left { -1.0 } else { 1.0 };
        let turn = if w.rear { 0.0 } else { steer };
        let roll = w.prev_roll + wrap(w.roll - w.prev_roll) * alpha;
        let q = rot * Quat::from_rotation_y(turn) * Quat::from_rotation_x(-roll);
        put(out, models, base + WHEEL, hub, q, 0.0);
        // The arm from its pivot on the frame out to the hub, and the
        // coilover from its top mount down onto the arm.
        let (pivot, top) = if w.rear {
            (Vec3::new(side * 0.5, 0.25, w.mount.z - ARM_LEN + 0.05), Vec3::new(side * 0.5, 0.9, w.mount.z - 0.25))
        } else {
            let top_y = if buggy { FRONT_TOWER - 0.08 } else { 0.75 };
            (Vec3::new(side * 0.28, w.mount.y - s.travel * 0.55, w.mount.z), Vec3::new(side * 0.42, top_y, w.mount.z))
        };
        let pivot = pos + shown * pivot;
        let to_hub = (hub - pivot).normalize_or(rot * Vec3::X * side);
        let arm_q = Quat::from_rotation_arc(Vec3::X, to_hub);
        put(out, models, base + arm, pivot, arm_q, 0.0);
        let low = pivot + to_hub * (ARM_LEN * 0.8);
        let top = pos + shown * top;
        let axis = low - top;
        let q = Quat::from_rotation_arc(Vec3::X, axis.normalize_or(-up));
        put(out, models, base + COIL, top, q, 0.0);
        let q = Quat::from_rotation_arc(Vec3::X, (-axis).normalize_or(up));
        put(out, models, base + SHAFT, low, q, 0.0);
    }
    // The steering wheel turns several times the road wheels' angle.
    let wheel_q = shown * Quat::from_rotation_x(WHEEL_TILT) * Quat::from_rotation_z(steer * 5.0);
    let at = pos + shown * WHEEL_AT;
    if hands {
        put(out, models, base + STEER_HANDS, at, wheel_q, crate::ride::NO_SHADOW);
    } else {
        put(out, models, base + STEER, at, wheel_q, 0.0);
    }
    if driver {
        put(out, models, base + DRIVER, pos + shown * DRIVER_AT, shown, if hands { crate::ride::SHADOW_ONLY } else { 0.0 });
    }
}

/// Where a point on the car (world, this step's pose) is drawn. Karts are
/// drawn `KART_SIZE` bigger about the ground under their middle, so a
/// kart's tyre track has to be laid where its drawn tyres are, not its
/// physics wheels; other vehicles are drawn at their physics.
pub fn drawn_at(v: &Vehicle, p: Vec3) -> Vec3 {
    if v.spec.model != "kart" {
        return p;
    }
    let n = v.wheels.len().max(1) as f32;
    let ground = v.wheels.iter().map(|w| w.mount.y - w.t).sum::<f32>() / n - v.spec.wheel_radius;
    let anchor = v.pos() + v.up() * ground;
    anchor + (p - anchor) * KART_SIZE
}

/// Where a point on the car's body (its own frame, metres) is drawn
/// `alpha` of the way through the step: as `drawn_at`, between steps.
pub fn drawn_point(v: &Vehicle, alpha: f32, body: Vec3) -> Vec3 {
    let (pos, rot) = v.pose(alpha);
    let p = pos + rot * body;
    if v.spec.model != "kart" {
        return p;
    }
    let n = v.wheels.len().max(1) as f32;
    let ground = v.wheels.iter().map(|w| w.mount.y - (w.prev_t + (w.t - w.prev_t) * alpha)).sum::<f32>() / n - v.spec.wheel_radius;
    let anchor = pos + rot * (Vec3::Y * ground);
    anchor + (p - anchor) * KART_SIZE
}

/// How far a boost throws the driver back, radians at its strongest (a
/// boost of `THROWN_FULL` seconds or more), how soon it peaks and how fast
/// it settles back, seconds.
const THROWN: f32 = 0.24;
const THROWN_FULL: f32 = 1.2;
const THROWN_PEAK_S: f32 = 0.07;
const THROWN_SETTLE_S: f32 = 0.16;

/// The driver's lean back `since` seconds after a boost of `secs` began.
pub fn thrown_back(since: f32, secs: f32) -> f32 {
    if since >= super::SURGE_DONE || secs <= 0.0 {
        return 0.0;
    }
    let k = (secs / THROWN_FULL).clamp(0.35, 1.0);
    let env = if since < THROWN_PEAK_S { since / THROWN_PEAK_S } else { (-(since - THROWN_PEAK_S) / THROWN_SETTLE_S).exp() };
    THROWN * k * env
}

/// Where a kart's exhaust pipes end, its body frame (metres, before
/// `KART_SIZE`), by design: the classic's V engine, the sleek one's low
/// pipes and the heavy one's boxy engine.
pub fn exhaust_points(design: usize) -> [Vec3; 2] {
    match design % DESIGNS {
        SLEEK => [Vec3::new(-0.3, 0.02, 1.12), Vec3::new(-0.3, 0.12, 1.12)],
        HEAVY => [Vec3::new(-0.56, 0.22, 1.04), Vec3::new(-0.56, 0.34, 1.04)],
        _ => [Vec3::new(-0.5, 0.18, 1.06), Vec3::new(-0.5, 0.32, 1.06)],
    }
}

/// A kart's instances: body, wheels on their hubs (no arms or coilovers to
/// show), steering wheel and driver in the kart's lower seat.
#[allow(clippy::too_many_arguments)]
fn kart_instances(
    v: &Vehicle,
    alpha: f32,
    base: usize,
    models: &[Model],
    (driver, hands): (bool, bool),
    (design, colour): (usize, usize),
    rider: Option<&super::seat::Rider>,
    (pos, rot, shown): (Vec3, Quat, Quat),
    out: &mut Vec<(usize, Instance)>,
) {
    let first = out.len();
    let (design, colour) = (design % DESIGNS, colour % KARTS);
    // A landing sinks the body on its springs a moment (`Vehicle::squash`);
    // the wheels stay on the ground. Not from its own seat.
    let wheels_at = pos;
    let pos = if hands { pos } else { pos - (rot * Vec3::Y) * (v.prev_squash + (v.squash - v.prev_squash) * alpha) };
    // The body as battered as the kart is.
    let body = match v.wear.min(WEAR_STAGES as u8) {
        0 => KART,
        w => KART_WORN + (w as usize - 1) * DESIGNS * KARTS,
    };
    if hands {
        // From the seat: the low-nosed body in view, the whole one in the
        // shadow.
        put(out, models, base + kart_model(KART_FP, design, colour), pos, shown, crate::ride::NO_SHADOW);
        put(out, models, base + kart_model(body, design, colour), pos, shown, crate::ride::SHADOW_ONLY);
    } else {
        put(out, models, base + kart_model(body, design, colour), pos, shown, 0.0);
    }
    let up = rot * Vec3::Y;
    let steer = v.prev_steer + (v.steer - v.prev_steer) * alpha;
    for w in &v.wheels {
        let t = w.prev_t + (w.t - w.prev_t) * alpha;
        let hub = wheels_at + rot * w.mount - up * t;
        let turn = if w.rear { 0.0 } else { steer };
        let roll = w.prev_roll + wrap(w.roll - w.prev_roll) * alpha;
        // The drawn tyre is bigger than the physics wheel: raise it so its
        // tread still meets the ground, and turn it slower to match.
        let hub = hub + up * (KART_R - v.spec.wheel_radius);
        let roll = roll * v.spec.wheel_radius / KART_R;
        put(out, models, base + kart_model(KART_WHEEL, design, colour), hub, rot * Quat::from_rotation_y(turn) * Quat::from_rotation_x(-roll), 0.0);
    }
    let wheel = steer * super::seat::WHEEL_TURNS;
    let wheel_q = shown * Quat::from_rotation_x(super::seat::WHEEL_TILT) * Quat::from_rotation_z(wheel);
    let at = pos + shown * super::seat::WHEEL;
    if hands {
        put(out, models, base + STEER_HANDS, at, wheel_q, crate::ride::NO_SHADOW);
    } else {
        put(out, models, base + STEER, at, wheel_q, 0.0);
    }
    let shadow = if hands { crate::ride::SHADOW_ONLY } else { 0.0 };
    // A boost beginning throws the driver back in the seat for a moment,
    // turned about the pelvis.
    let back = thrown_back(v.surge + alpha / 60.0, v.surge_k);
    let (dpos, dshown) = if back > 0.0 {
        let r = Quat::from_rotation_x(back);
        (pos + shown * (super::seat::SEAT - r * super::seat::SEAT), shown * r)
    } else {
        (pos, shown)
    };
    match (driver, rider) {
        (false, _) => {}
        // A bot's parts are smooth meshes, which draw whatever their shadow
        // flag says: from its own seat it is left out, shadow and all.
        (true, Some(_)) if hands => {}
        (true, Some(r)) => r.instances(wheel, dpos, dshown, base + COUNT + crate::combat::viewmodel::COUNT, models, shadow, out),
        (true, None) => put(out, models, base + KART_DRIVER + colour, dpos, dshown, shadow),
    }
    // The lamps, lit as the lights are (lights.rs): the glow's gain is
    // carried less one.
    let lit = super::lights::lit();
    let lamps = KART_LAMPS + 2 * design;
    for (model, gain) in [(lamps, super::lights::head_glow(lit)), (lamps + 1, super::lights::tail_glow(lit, v.braking))] {
        put(out, models, base + model, pos, shown, crate::ride::NO_SHADOW);
        if let Some((_, inst)) = out.last_mut() {
            inst.glow[0] = gain - 1.0;
        }
    }
    // All of it bigger, about the ground under the kart's middle (its
    // wheels' contact on average), so the tyres still meet the road.
    let n = v.wheels.len().max(1) as f32;
    let ground = v.wheels.iter().map(|w| w.mount.y - (w.prev_t + (w.t - w.prev_t) * alpha)).sum::<f32>() / n - v.spec.wheel_radius;
    let anchor = wheels_at + up * ground;
    for (_, inst) in &mut out[first..] {
        let p = anchor + (Vec3::new(inst.pos_yaw[0], inst.pos_yaw[1], inst.pos_yaw[2]) - anchor) * KART_SIZE;
        inst.pos_yaw[0] = p.x;
        inst.pos_yaw[1] = p.y;
        inst.pos_yaw[2] = p.z;
        inst.info[0] *= KART_SIZE;
    }
}

/// The ATV's instances: body, wheels on their hubs, a swing arm and a
/// coilover to each, the handlebars turning with the front wheels, and the
/// rider.
fn atv_instances(v: &Vehicle, alpha: f32, base: usize, models: &[Model], (driver, hands): (bool, bool), (pos, rot, shown): (Vec3, Quat, Quat), out: &mut Vec<(usize, Instance)>) {
    put(out, models, base + ATV, pos, shown, 0.0);
    let up = rot * Vec3::Y;
    let steer = v.prev_steer + (v.steer - v.prev_steer) * alpha;
    for w in &v.wheels {
        let t = w.prev_t + (w.t - w.prev_t) * alpha;
        let hub = pos + rot * w.mount - up * t;
        let side = if w.left { -1.0 } else { 1.0 };
        let turn = if w.rear { 0.0 } else { steer };
        let roll = w.prev_roll + wrap(w.roll - w.prev_roll) * alpha;
        let hub = hub + up * (ATV_R - v.spec.wheel_radius);
        let roll = roll * v.spec.wheel_radius / ATV_R;
        put(out, models, base + ATV_WHEEL, hub, rot * Quat::from_rotation_y(turn) * Quat::from_rotation_x(-roll), 0.0);
        // The arm from its pivot on the frame out to the hub, and the
        // coilover from under the fender down onto it.
        let pivot = pos + shown * Vec3::new(side * ATV_PIVOT.0, ATV_PIVOT.1, w.mount.z);
        let to_hub = (hub - pivot).normalize_or(rot * Vec3::X * side);
        put(out, models, base + ATV_ARM, pivot, Quat::from_rotation_arc(Vec3::X, to_hub), 0.0);
        let low = pivot + to_hub * (ATV_ARM_LEN * 0.75);
        let top = pos + shown * Vec3::new(side * 0.3, 0.12, w.mount.z + 0.04);
        let axis = low - top;
        put(out, models, base + COIL, top, Quat::from_rotation_arc(Vec3::X, axis.normalize_or(-up)), 0.0);
        put(out, models, base + SHAFT, low, Quat::from_rotation_arc(Vec3::X, (-axis).normalize_or(up)), 0.0);
    }
    let bars_q = shown * Quat::from_rotation_y(steer);
    let at = pos + shown * ATV_BARS_AT;
    if hands {
        put(out, models, base + ATV_BARS_HANDS, at, bars_q, crate::ride::NO_SHADOW);
    } else {
        put(out, models, base + ATV_BARS, at, bars_q, 0.0);
    }
    if driver {
        let cast = if hands { crate::ride::SHADOW_ONLY } else { 0.0 };
        put(out, models, base + ATV_RIDER, pos, shown, cast);
        // The upper body into the turn, back under power and in the air,
        // forward under the brakes, with the hips sliding a little to match.
        let (roll, pitch) = v.rider_lean(alpha);
        let at = pos + shown * (ATV_WAIST + Vec3::new(-roll * 0.2, 0.0, 0.0));
        put(out, models, base + ATV_RIDER_UP, at, shown * Quat::from_rotation_z(roll) * Quat::from_rotation_x(pitch), cast);
    }
}

#[cfg(test)]
mod tests {
    /// Each stage of wear takes more of a kart's body away than the last,
    /// but never so much that it stops looking like the kart: at worst a
    /// quarter of it.
    #[test]
    fn battered_karts_lose_more_at_each_stage() {
        use crate::models::Grid;
        let count = |g: &Grid| (0..32).flat_map(|y| (0..32).flat_map(move |z| (0..32).map(move |x| (x, y, z)))).filter(|&(x, y, z)| g.get(x, y, z).is_some()).count();
        for design in 0..super::DESIGNS {
            let mut whole = Grid::new();
            super::kart_body(&mut whole, design, false);
            let n = count(&whole);
            let mut last = n;
            for stage in 1..=super::WEAR_STAGES {
                let mut g = Grid::new();
                super::kart_body(&mut g, design, false);
                super::batter(&mut g, stage, design as u32 * 8);
                let left = count(&g);
                assert!(left < last, "design {design} stage {stage}: {left} of {n}, {last} before");
                assert!(left * 4 > n * 3, "design {design} stage {stage}: only {left} of {n} left");
                last = left;
            }
        }
    }

    /// Every kart's drift starts grey, only grows more saturated as it
    /// charges, and ends as the kart's own colour.
    #[test]
    fn drifts_grow_into_the_karts_colour() {
        for (i, &((r, g, b), _)) in super::KART_COLOURS.iter().enumerate() {
            let spread = |c: [u8; 3]| c.iter().max().unwrap() - c.iter().min().unwrap();
            let ramp: Vec<_> = (0..=crate::vehicle::DRIFT_TIERS).map(|t| spread(super::drift_colour(i, t))).collect();
            assert_eq!(ramp[0], 0, "kart {i} starts coloured");
            assert!(ramp.windows(2).all(|w| w[0] < w[1]), "kart {i}: {ramp:?}");
            assert_eq!(super::drift_colour(i, crate::vehicle::DRIFT_TIERS), [r, g, b]);
        }
    }

    #[test]
    fn vehicle_models_mesh() {
        let mut palette = vec![[0.0; 4]; crate::models::FIXED_SLOTS];
        for (i, m) in super::models(&super::Spec::default(), &mut palette).iter().enumerate() {
            assert!(!m.mesh.quads.is_empty(), "model {i} is empty");
        }
    }
}
