//! The shared shader text. A module is put together from these pieces and
//! any of the game's own, with `prelude` first.

use crate::frame::FIELDS;
use crate::shadow::SHADOW_SIZE;
use lur_ui::{font, hud};

/// Reads the shadow maps (group 1 of the main pass). Needs `globals`.
pub const SHADOW_MAP: &str = include_str!("shaders/shadow_map.wgsl");
/// The matrix a shadow map is drawn with (group 1 of the shadow passes).
pub const CASCADE: &str = "struct Cascade {
    light_view_proj: mat4x4<f32>,
};
@group(1) @binding(0) var<uniform> cascade: Cascade;
";
/// Plain sun, sky and fog: `Surface`, `shade` and `sky_color`. A game that
/// lights things its own way has its own of these (`mesh::Lighting`).
pub const LIGHT: &str = include_str!("shaders/light.wgsl");
const SKY: &str = include_str!("shaders/sky.wgsl");
const TONEMAP: &str = include_str!("shaders/tonemap.wgsl");
const PARTICLES: &str = include_str!("shaders/particles.wgsl");
const BLOOM: &str = include_str!("shaders/bloom.wgsl");
const MESH_PLACE: &str = include_str!("shaders/mesh_place.wgsl");
const MESH: &str = include_str!("shaders/mesh.wgsl");
const MESH_SHADOW: &str = include_str!("shaders/mesh_shadow.wgsl");
const HUD: &str = include_str!("shaders/hud.wgsl");
const OCCLUSION: &str = include_str!("shaders/occlusion.wgsl");

/// The constants the shared shaders have from Rust, so the two sides can't
/// drift apart.
pub fn prelude() -> String {
    let v2 = |v: [f32; 2]| format!("vec2<f32>({:?}, {:?})", v[0], v[1]);
    [
        "// Generated in lur_render/src/shaders.rs from the Rust constants.".to_string(),
        format!("const SHADOW_SIZE: f32 = {:?};", SHADOW_SIZE as f32),
        // The shadow maps' depth bias (shadow_map.wgsl cascade_shadow):
        // VOXEL_SHADOW_BIAS=legacy brings back the fixed 0.24 m (0.54 m
        // soft) bias it replaced, for comparisons.
        format!("const SHADOW_BIAS_LEGACY: bool = {};", std::env::var("VOXEL_SHADOW_BIAS").is_ok_and(|v| v == "legacy")),
        format!("const MAP_GLYPH: u32 = {}u;", hud::MAP),
        format!("const BACKDROP_GLYPH: u32 = {}u;", hud::BACKDROP),
        format!("const LOGO_GLYPH: u32 = {}u;", hud::LOGO),
        format!("const THUMB_GLYPH: u32 = {}u;", hud::THUMB),
        format!("const THUMB_CELL: vec2<f32> = {};", v2([hud::THUMB_W as f32, hud::THUMB_H as f32])),
        format!("const THUMB_COLS: u32 = {}u;", hud::THUMB_COLS),
        format!("const THUMB_SHEET: f32 = {:?};", hud::THUMB_SHEET as f32),
        format!("const TEXT_GLYPH: u32 = {}u;", hud::TEXT),
        format!("const FANCY_GLYPH: u32 = {}u;", hud::FANCY),
        format!("const GRAD_H_GLYPH: u32 = {}u;", hud::GRAD_H),
        format!("const ATLAS_SIZE: vec2<f32> = {};", v2([font::font().width as f32, font::font().height as f32])),
        format!("const ATLAS_SPREAD: f32 = {:?};", font::font().spread),
        format!("const LOGO_SIZE: vec2<f32> = {};", v2([font::logo_size().0 as f32, font::logo_size().1 as f32])),
    ]
    .join("\n")
}

/// The frame's numbers as `g`, with nothing of a game's own after them.
pub fn globals() -> String {
    format!("struct Globals {{\n{FIELDS}}};\n@group(0) @binding(0) var<uniform> g: Globals;\n")
}

pub fn join(parts: &[&str]) -> String {
    let mut s = prelude();
    for p in parts {
        s.push('\n');
        s.push_str(p);
    }
    s
}

pub fn hud() -> String {
    join(&[HUD])
}

/// A mesh lit by `lighting`, which is everything it needs but the prelude:
/// its globals, a `Surface` and a `shade`.
pub fn mesh(lighting: &str) -> String {
    join(&[lighting, MESH_PLACE, MESH])
}

pub fn mesh_shadow() -> String {
    join(&[CASCADE, MESH_PLACE, MESH_SHADOW])
}

/// The plain lighting, for `mesh`.
pub fn plain_lighting() -> String {
    [&globals(), SHADOW_MAP, LIGHT].join("\n")
}

pub fn sky() -> String {
    join(&[&globals(), SHADOW_MAP, LIGHT, SKY])
}

pub fn tonemap() -> String {
    join(&[TONEMAP])
}

/// Particles under the plain light.
pub fn particles() -> String {
    join(&[&globals(), SHADOW_MAP, LIGHT, PARTICLES])
}

pub fn bloom() -> String {
    join(&[BLOOM])
}

/// The occlusion pyramid and test; the depth texture follows MSAA as in post.
pub fn occlusion(msaa: bool) -> String {
    let (ty, samples, load) = if msaa {
        ("texture_depth_multisampled_2d", "4u", "textureLoad(src_depth, p, i32(s))")
    } else {
        ("texture_depth_2d", "1u", "textureLoad(src_depth, p, 0)")
    };
    join(&[&OCCLUSION.replace("DEPTH_TEXTURE", ty).replace("DEPTH_SAMPLES", samples).replace("DEPTH_LOAD", load)])
}

/// Parse and validate a module as wgpu will, for tests.
#[cfg(test)]
pub(crate) fn check(name: &str, code: &str) {
    let module = naga::front::wgsl::parse_str(code).unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(code)));
    naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
        .validate(&module)
        .unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(code)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shaders_validate() {
        check("hud", &hud());
        check("mesh", &mesh(&plain_lighting()));
        check("mesh shadow", &mesh_shadow());
        check("sky", &sky());
        check("tonemap", &tonemap());
        check("bloom", &bloom());
        check("particles", &particles());
        check("occlusion", &occlusion(false));
        check("occlusion msaa", &occlusion(true));
    }
}
