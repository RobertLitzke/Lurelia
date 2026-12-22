//! Shader sources, assembled in one place. Every module that needs them
//! starts with a prelude of constants generated from the Rust values, so the
//! two sides can't drift apart, and `tests` parses and validates every module
//! so a WGSL mistake fails `cargo test` instead of every run of the game.

use super::foliage;
use crate::mesh::quad;
use crate::world::material::PALETTE_BASE;
use crate::world::matlib::flag;
use lur_render::shaders::{CASCADE, SHADOW_MAP};

const COMMON: &str = include_str!("../shaders/common.wgsl");
const SCENE: &str = include_str!("../shaders/scene.wgsl");
const SHADOW: &str = include_str!("../shaders/shadow.wgsl");
const FOLIAGE: &str = include_str!("../shaders/foliage.wgsl");
const PARTICLES: &str = include_str!("../shaders/particles.wgsl");
const SIGNS: &str = include_str!("../shaders/signs.wgsl");
const POST: &str = include_str!("../shaders/post.wgsl");
const ADAPT: &str = include_str!("../shaders/adapt.wgsl");

/// Constants the shaders share with Rust.
/// A comparison switch: on unless its variable is set to "0".
fn env_on(var: &lur_base::knob::Knob) -> bool {
    !var.off()
}

fn prelude() -> String {
    let v2 = |v: [f32; 2]| format!("vec2<f32>({:?}, {:?})", v[0], v[1]);
    let v3 = |v: [f32; 3]| format!("vec3<f32>({:?}, {:?}, {:?})", v[0], v[1], v[2]);
    let w = crate::world::WIND;
    [
        "// Generated in render/shaders.rs from the Rust constants.".to_string(),
        format!("const PALETTE_BASE: u32 = {PALETTE_BASE}u;"),
        // Rows of `mats` a material table holds (render/mod.rs `material_rows`).
        format!("const MAT_IDS: u32 = {}u;", crate::world::material::IDS),
        format!("const GRASS_FADE: vec2<f32> = {};", v2(foliage::GRASS_FADE)),
        format!("const LEAF_FADE: vec2<f32> = {};", v2(foliage::LEAF_FADE)),
        format!("const STALK_FADE: vec2<f32> = {};", v2(foliage::STALK_FADE)),
        format!("const REACH_FADE: vec2<f32> = {};", v2(foliage::REACH_FADE)),
        format!("const FILL_FADE: vec2<f32> = {};", v2(foliage::FILL_FADE)),
        format!("const PATCH_FADE: vec2<f32> = {};", v2(foliage::PATCH_FADE)),
        format!("const WIND: vec2<f32> = {};", v2([w.x, w.y])),
        // The trampled-grass map round the camera (render/foliage.rs).
        format!("const TRAMPLE_N: f32 = {:?};", super::foliage::TRAMPLE_N as f32),
        format!("const TRAMPLE_CELL: f32 = {:?};", super::foliage::TRAMPLE_CELL),
        format!("const TRAMPLE_STEP: f32 = {:?};", super::foliage::TRAMPLE_STEP),
        // How a card's growing-in is spread over its fade (foliage.wgsl
        // grow). Below 1 it rises fast while the card is far off and eases
        // as you walk up; VOXEL_GROW_CURVE=1 is the old straight ramp.
        format!("const GROW_CURVE: f32 = {:?};", lur_base::knob::VOXEL_GROW_CURVE.or(0.4f32)),
        // The baked skyline map (render/horizon.rs): its shadow and its sky
        // occlusion, and the shadow the clouds throw (scene.wgsl). All three
        // are what the distance is lit by, so each has a switch for
        // comparisons: VOXEL_HORIZON=0, VOXEL_SKY_OCCLUSION=0, VOXEL_CLOUD_SHADOW=0.
        format!("const HORIZON_AZIMUTHS: i32 = {};", super::horizon::AZIMUTHS),
        format!("const HORIZON_ON: bool = {};", env_on(&lur_base::knob::VOXEL_HORIZON)),
        format!("const SKY_OCCLUSION_ON: bool = {};", env_on(&lur_base::knob::VOXEL_SKY_OCCLUSION)),
        format!("const CLOUD_SHADOW_ON: bool = {};", env_on(&lur_base::knob::VOXEL_CLOUD_SHADOW)),
        // The sun stopped at the land's surface, so it does not reach through
        // rock into a cave or a buried room (scene.wgsl under_land);
        // VOXEL_SUNK_SHADOW=0 for comparisons.
        format!("const SUNK_ON: bool = {};", env_on(&lur_base::knob::VOXEL_SUNK_SHADOW)),
        // Parts of fs_terrain, each with a switch for timing what it costs:
        // the haze and mist (VOXEL_TERRAIN_FOG=0), the land's normal under
        // stepped ground (VOXEL_LAND_NORMAL=0), the texture read
        // (VOXEL_TERRAIN_TEXTURE=0) and the per-voxel jitter and leaf turns
        // (VOXEL_TERRAIN_JITTER=0).
        format!("const T_FOG_ON: bool = {};", env_on(&lur_base::knob::VOXEL_TERRAIN_FOG)),
        format!("const T_LAND_N_ON: bool = {};", env_on(&lur_base::knob::VOXEL_LAND_NORMAL)),
        format!("const T_TEX_ON: bool = {};", env_on(&lur_base::knob::VOXEL_TERRAIN_TEXTURE)),
        format!("const T_JITTER_ON: bool = {};", env_on(&lur_base::knob::VOXEL_TERRAIN_JITTER)),
        // More parts with a switch for timing: the broad colour fields of
        // calm_tint and classic_patch (LUR_TERRAIN_NOISE=0) and the blur of
        // the distance (LUR_SOFTEN_DISTANCE=0, post.wgsl).
        format!("const T_NOISE_ON: bool = {};", env_on(&lur_base::knob::LUR_TERRAIN_NOISE)),
        // The sky's colour by direction, baked each frame for the haze
        // (common.wgsl haze_sky); LUR_SKY_LOOKUP=0 works it out per pixel.
        format!("const SKY_MAP_ON: bool = {};", env_on(&lur_base::knob::LUR_SKY_LOOKUP)),
        format!("const SKY_MAP_SIZE: vec2<f32> = {};", v2([super::SKY_MAP_W as f32, super::SKY_MAP_H as f32])),
        format!("const SOFTEN_ON: bool = {};", env_on(&lur_base::knob::LUR_SOFTEN_DISTANCE)),
        // VOXEL_FLAT_TERRAIN=1: the terrain's pixels skip all their work and
        // come out one flat colour (scene.wgsl fs_terrain), with the vertex
        // shader untouched, to tell the cost of the pixels from the corners.
        format!("const FLAT_TERRAIN: bool = {};", lur_base::knob::VOXEL_FLAT_TERRAIN.on()),
        // How much of the sky fill a closed-in hollow loses.
        format!("const SKY_OPENNESS: f32 = {:?};", 0.55f32),
        // The grass understory (scene.wgsl); VOXEL_UNDERSTORY=0 for comparisons.
        format!("const UNDER_ON: bool = {};", !lur_base::knob::VOXEL_UNDERSTORY.off()),
        format!("const M_FOLIAGE_FW: u32 = {}u;", flag::FOLIAGE),
        format!("const M_GROWS: u32 = {}u;", flag::GROWS),
        // Distant canopies broken into clumps of sun and shade (scene.wgsl);
        // VOXEL_DAPPLE=0 for comparisons.
        format!("const DAPPLE_ON: bool = {};", !lur_base::knob::VOXEL_DAPPLE.off()),
        // VOXEL_CROWN_TINT=0 for comparisons.
        format!("const CROWN_TINT_ON: bool = {};", !lur_base::knob::VOXEL_CROWN_TINT.off()),
        // Per-voxel jitter for the classic style's texture set (render/texsets.rs).
        format!("const TEX_JITTER: f32 = {:?};", super::texsets::JITTER),
        // Material flags in mats[m].w (world/matlib.rs flag).
        format!("const M_GLINTS: u32 = {}u;", flag::GLINTS),
        format!("const M_GLINTS_SOFT: u32 = {}u;", flag::GLINTS_SOFT),
        format!("const M_CALM_MEADOW: u32 = {}u;", flag::CALM_MEADOW),
        format!("const M_CALM_LEAF: u32 = {}u;", flag::CALM_LEAF),
        format!("const M_CLASSIC_PATCH: u32 = {}u;", flag::CLASSIC_PATCH),
        format!("const M_UNDERSTORY: u32 = {}u;", flag::UNDERSTORY),
        format!("const M_GRAIN_X: u32 = {}u;", flag::GRAIN_X),
        format!("const M_GRAIN_Z: u32 = {}u;", flag::GRAIN_Z),
        format!("const M_FACET: u32 = {}u;", flag::FACET),
        format!("const M_GLOW_SPECKS: u32 = {}u;", flag::GLOW_SPECKS),
        format!("const M_NIGHT_GLOW: u32 = {}u;", flag::NIGHT_GLOW),
        format!("const M_FLOODS: u32 = {}u;", flag::FLOODS),
        format!("const L_GLOW_THREADS: u32 = {}u;", crate::mesh::sprites::layer::GLOW_THREADS),
        format!("const L_GLOW_STRANDS: u32 = {}u;", crate::mesh::sprites::layer::GLOW_STRANDS),
        format!("const L_GLOW_MOSS: u32 = {}u;", crate::mesh::sprites::layer::GLOW_MOSS),
        format!("const M_GLOW_SHIFT: u32 = {}u;", flag::GLOW_SHIFT),
        format!("const M_LAMP_SHIFT: u32 = {}u;", flag::HURT_SHIFT),
        // The packed quad's fields (mesh/quad.rs).
        format!("const Q_Y_SHIFT: u32 = {}u;", quad::Y_SHIFT),
        format!("const Q_Z_SHIFT: u32 = {}u;", quad::Z_SHIFT),
        format!("const Q_W_SHIFT: u32 = {}u;", quad::W_SHIFT),
        format!("const Q_H_SHIFT: u32 = {}u;", quad::H_SHIFT),
        format!("const Q_DIR_SHIFT: u32 = {}u;", quad::DIR_SHIFT),
        format!("const Q_ROUND_BIT: u32 = {}u;", quad::ROUND_BIT),
        format!("const Q_NORMAL_BIT: u32 = {}u;", quad::NORMAL_BIT),
        format!("const Q_BLOCK_BIT: u32 = {}u;", quad::BLOCK_BIT),
        format!("const Q_TUBE_BIT: u32 = {}u;", quad::TUBE_BIT),
        format!("const Q_AO_SHIFT: u32 = {}u;", quad::AO_SHIFT),
        format!("const Q_BLEND_SHIFT: u32 = {}u;", quad::BLEND_SHIFT),
        format!("const WATER_SHALLOW: vec3<f32> = {};", v3(super::WATER_SHALLOW)),
        format!("const WATER_DEEP: vec3<f32> = {};", v3(super::WATER_DEEP)),
        super::exp::wgsl(),
        format!("const CLOUD_MAP_N: u32 = {}u;", super::CLOUD_MAP_N),
    ]
    .join("\n")
}

/// One variant number (0 = off) per palette study, from VOXEL_GRADE, e.g.
/// "pal2". Only "pal" is read here now (render/daylight.rs); the rest became
/// live knobs on the LOOK page, and `Grade::apply_env` maps the old tokens
/// onto them. The saturated style's default is a pushed golden hour (pal3); VOXEL_GRADE=legacy
/// turns the lot off for comparison.
pub fn grade_variant(key: &str) -> u32 {
    let v = lur_base::knob::VOXEL_GRADE.get().unwrap_or_default();
    if v.split(',').any(|t| t.trim() == "legacy") {
        return 0;
    }
    let default = match key {
        "fog" | "sun" | "shade" => 1,
        "pal" => 3,
        _ => 0,
    };
    v.split(',').find_map(|t| t.trim().strip_prefix(key).and_then(|n| n.parse().ok())).unwrap_or(default)
}

fn join(parts: &[&str]) -> String {
    let mut s = lur_render::shaders::prelude() + "\n" + &prelude();
    for p in parts {
        s.push('\n');
        s.push_str(&p.replace("    FRAME_FIELDS\n", lur_render::frame::FIELDS));
    }
    s
}

pub fn scene() -> String {
    join(&[COMMON, SHADOW_MAP, SCENE])
}

pub fn shadow() -> String {
    join(&[COMMON, CASCADE, SHADOW])
}

/// The sprite pass builds on the scene's lighting functions.
pub fn foliage() -> String {
    join(&[COMMON, SHADOW_MAP, SCENE, FOLIAGE])
}

/// Particles (fx/) are lit and fogged by the scene's functions.
pub fn particles() -> String {
    join(&[COMMON, SHADOW_MAP, SCENE, PARTICLES])
}

/// Prints on the ground (creatures/sign.rs): the common prelude alone.
pub fn signs() -> String {
    join(&[COMMON, SIGNS])
}

/// The depth texture type follows the MSAA setting.
pub fn post(msaa: bool) -> String {
    join(&[&POST.replace("DEPTH_TEXTURE", if msaa { "texture_depth_multisampled_2d" } else { "texture_depth_2d" })])
}

/// The eye's adaptation pass (render/adapt.rs), which stands alone.
pub fn adapt() -> String {
    ADAPT.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every shader module parses and validates, as the game will build it.
    #[test]
    fn shaders_validate() {
        let modules = [
            ("scene", scene()),
            ("shadow", shadow()),
            ("foliage", foliage()),
            ("particles", particles()),
            ("signs", signs()),
            ("post msaa", post(true)),
            ("post", post(false)),
            ("adapt", adapt()),
        ];
        for (name, src) in modules {
            let module = naga::front::wgsl::parse_str(&src).unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(&src)));
            naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
                .validate(&module)
                .unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(&src)));
        }
    }
}
