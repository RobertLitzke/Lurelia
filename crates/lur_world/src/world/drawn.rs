//! What Lurelia's scene is drawn from, as plain data. Game code fills these
//! in and the renderer reads them, so neither needs the other.

/// Side of the heightmap the water and mist read (set_world).
pub const HEIGHTS_N: u32 = 512;

/// The colour of the water round a swimmer, shallow and deep, in a world
/// that sets none (world.json `water`). The shaders have them from the
/// prelude (shaders.rs) as `uw_shallow` and `uw_deep`'s fallbacks.
pub const WATER_SHALLOW: [f32; 3] = [0.10, 0.42, 0.42];
pub const WATER_DEEP: [f32; 3] = [0.02, 0.09, 0.15];

/// How far either side of a seam between atlas tiles their light and water
/// blend, in metres.
pub const SEAM_BAND: f32 = 200.0;

/// Each atlas tile's share of what blends across seams (light, water,
/// weather) at `p`, from the tiles' north-west corners and sides: eased from
/// none `SEAM_BAND` outside a tile's edge to all of it `SEAM_BAND` inside, so
/// at a seam the two sides are half and half. Off every tile the nearest one
/// holds. The shares add up to 1.
pub fn seam_shares(tiles: &[(glam::Vec2, f32)], p: glam::Vec2) -> Vec<f32> {
    let inside: Vec<f32> = tiles.iter().map(|&(at, size)| (p - at).min(at + glam::Vec2::splat(size) - p).min_element()).collect();
    let ease = |d: f32| {
        let x = ((d + SEAM_BAND) / (2.0 * SEAM_BAND)).clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let mut w: Vec<f32> = inside.iter().map(|&d| ease(d)).collect();
    let sum: f32 = w.iter().sum();
    if sum < 1e-4 {
        let near = inside.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map_or(0, |(i, _)| i);
        w.iter_mut().enumerate().for_each(|(i, v)| *v = if i == near { 1.0 } else { 0.0 });
    } else {
        w.iter_mut().for_each(|v| *v /= sum);
    }
    w
}

/// Side of a map over a world `size` metres across that is `base` texels
/// for a single world. An atlas wider than 1536 m gets more texels, so each
/// covers the same ground it does in one world.
pub fn map_side(base: u32, size: f32) -> u32 {
    ((base as f32 * size / 1536.0).ceil() as u32).max(base)
}

/// One metre cell of river surface: its corner (x, z), 1 if it only draws
/// foam over the sea, and the index + 1 of the `Spray` of a waterfall
/// churning it (0 for none), then per corner (x0z0, x1z0, x1z1, x0z1) the
/// water level, the bed under it and the current. Built by
/// `world::rivers::surface`. Waterfall sheets use the same record another
/// way (`world::rivers::fall_quads`).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Debug, Default)]
pub struct RiverQuad {
    pub at: [f32; 4],
    pub level: [f32; 4],
    pub bed: [f32; 4],
    pub flow_x: [f32; 4],
    pub flow_z: [f32; 4],
    /// Per corner, how far the tide may draw the water down (`Wet::ebb`);
    /// unused by a fall's sheet.
    pub ebb: [f32; 4],
}

/// Where a waterfall lands, for its spray (vs_spray) and for the pool it
/// churns white (fs_water): `at` is the splash point and the fall's width,
/// `dir` the way the water leaves the lip (x, z), the drop and how hard it
/// lands (0.3 to 1.5). Built by `world::rivers::spray_spots`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Debug, Default)]
pub struct Spray {
    pub at: [f32; 4],
    pub dir: [f32; 4],
}

/// One drawn copy of a model: the renderer uploads these as they are.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Debug)]
pub struct Instance {
    pub pos_yaw: [f32; 4],
    pub info: [f32; 4],
    pub tint: [f32; 4],
    /// Rotation quaternion (x, y, z, w) applied in model space before the yaw;
    /// all zeros means none.
    pub rot: [f32; 4],
    /// Added to the colour after `tint` multiplies it, so a coat can repaint
    /// and not only darken (variety::Repaint). Zero leaves the model alone.
    /// The fourth value flags the shadow: 1 casts a shadow but is never
    /// drawn, 2 is drawn but casts none (ride.rs `SHADOW_ONLY`/`NO_SHADOW`).
    /// `GLASS` and up is drawn see-through and casts none (`glass`).
    /// Below 0 the shadow is cast thinned, -w of it (a bird high over the
    /// ground, entities.rs `shadow_fade`).
    pub shift: [f32; 4],
    /// A soft body's flesh (anim/flesh.rs `Soft::instance`); all zero on
    /// anything rigid, which the shaders skip.
    pub flesh: [[f32; 4]; 3],
    /// `[0]`: how much brighter than its palette says this copy's glowing
    /// colours burn, as a gain less one, so all zeros draws it as built. A
    /// named coat sets it (variety::Repaint `glow`): the lantern moth is the
    /// glassmoth's model with its wings burning a third brighter. It only
    /// scales a glow the model has; nothing here lights a colour that does
    /// not glow.
    ///
    /// `[1..]`: on a rig's part, the parent bone's rotation as the x, y, z
    /// of a quaternion whose w is kept at or above zero, for the seam of
    /// its smooth mesh, which follows the parent (anim/mod.rs
    /// `push_parts_at`, mesh/decimate.rs). Zero is no rotation.
    pub glow: [f32; 4],
    /// `[0]`: how much of it has dissolved away, 0 drawn whole to 1 gone: a
    /// creature appearing or at the far edge of where it is kept
    /// (entities.rs `instances`). Above 0 it draws in the dissolving
    /// pipeline (scene.wgsl `fs_entity_fade`). `[1]`: chrome, 0 to 1, the
    /// look of a kart in overdrive (scene.wgsl `entity_colour`). `[2]`: how
    /// much of a carcass's part has been eaten, 0 to 1 (entities.rs
    /// `strip_flesh`), which also draws in the dissolving pipeline. The last
    /// is unused.
    pub fade: [f32; 4],
}

/// `Instance::shift[3]` at and above this draws the instance see-through:
/// blended over what is behind it, writing no depth and casting no shadow.
/// What is over `GLASS` is its opacity, 0 to 1.
pub const GLASS: f32 = 3.0;

impl Instance {
    /// Turn it by `turn` about `from`, and put what was at `from` at `to`.
    /// Its own yaw goes into its rotation.
    pub fn carry(&mut self, from: glam::Vec3, turn: glam::Quat, to: glam::Vec3) {
        let [x, y, z, yaw] = self.pos_yaw;
        let own = if self.rot == [0.0; 4] { glam::Quat::IDENTITY } else { glam::Quat::from_array(self.rot) };
        let p = to + turn * (glam::Vec3::new(x, y, z) - from);
        self.pos_yaw = [p.x, p.y, p.z, 0.0];
        self.rot = (turn * glam::Quat::from_rotation_y(yaw) * own).to_array();
    }

    /// Draw this see-through, `alpha` of it opaque (more at grazing angles,
    /// where the edges hold the shape: scene.wgsl `fs_entity_glass`).
    pub fn glass(mut self, alpha: f32) -> Instance {
        self.shift[3] = GLASS + alpha.clamp(0.0, 1.0);
        self
    }
}

/// What the post pass draws (post.wgsl): the speed effects and the edges.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScreenFx {
    /// Radial blur and a darker rim, streaks at the rim, and colour fringes
    /// there, 0 to 1.
    pub blur: f32,
    pub streaks: f32,
    pub fringe: f32,
    /// The edges' colour (as the HUD takes one) and strength, and the way on the screen it
    /// gathers, x right and y down; zero is all round.
    pub tint: [f32; 4],
    pub lean: [f32; 2],
    /// Colour drained from the edges, the edges darkened, and the whole view
    /// warmed, 0 to 1.
    pub drain: f32,
    pub dark: f32,
    pub warmth: f32,
}

/// A model's meshes, for the renderer to keep (`Renderer::set_models`):
/// quads for the square ones, and packed vertices for the smooth ones
/// (mesh/decimate.rs). The last three are empty for a model that has no
/// levels of detail.
pub struct ModelMeshes<'a> {
    /// Where its colours start in the palette.
    pub block: u32,
    pub square: &'a [[u32; 4]],
    pub coarse: &'a [[u32; 4]],
    pub near: &'a [[u32; 4]],
    pub far: &'a [[u32; 4]],
    /// A faceted animal's part: `near` and `far` are drawn in either
    /// creature mode.
    pub faceted: bool,
    /// Feather cards (models.rs `Lods::cards`): `near` drawn alpha-cut and
    /// two-sided, up close, when `FrameParams::feathers` is on.
    pub cards: bool,
}

/// The palette's first block, shared by every model whose `block` is 0:
/// 0..17 are the built-in models' colours, 18..38 the guns
/// (combat/viewmodel.rs), 38..48 the bots (brain/avatar.rs), 48..64 the
/// ride (ride.rs) and 64..80 the arena guns' paint (combat/real). Each
/// library creature, collectible and platform model gets a block of its own
/// after this one, so a world has no limit on its colours, only each model
/// (PALETTE_SLOTS).
pub const FIXED_SLOTS: usize = 80;
