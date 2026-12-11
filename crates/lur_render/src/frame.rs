//! The numbers every scene shader can read, in group 0.

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};

/// The shader's side of this is `FIELDS`. A game can add its own numbers by
/// starting its own struct with this one, on both sides. The engine's shaders
/// only read the start of the buffer, so they don't need to know.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Frame {
    pub view_proj: [f32; 16],
    pub inv_view_proj: [f32; 16],
    /// Cascade 0, then the older and newer map of cascades 1 and 2.
    pub shadow_mats: [[f32; 16]; 5],
    pub cam_pos: [f32; 4],
    pub cam_fwd: [f32; 4],
    pub focus: [f32; 4],
    pub sun_dir: [f32; 4],
    pub sun_color: [f32; 4],
    pub sky_zenith: [f32; 4],
    pub sky_horizon: [f32; 4],
    pub sky_ambient: [f32; 4],
    pub ground_color: [f32; 4],
    pub fog: [f32; 4],
    pub screen: [f32; 4],
    pub splits: [f32; 4],
    pub shadow_texel: [f32; 4],
    /// Texture layers of the older and newer maps of cascades 1 and 2.
    pub shadow_layers: [f32; 4],
    /// How far each of cascades 1 and 2 has blended from its older map to its newer.
    pub shadow_blend: [f32; 4],
    pub style: [f32; 4],
}

/// `Frame`'s fields, for the start of a shader's `Globals`.
pub const FIELDS: &str = "    view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
    shadow_mats: array<mat4x4<f32>, 5>, // cascade 0, then older/newer of cascades 1 and 2
    cam_pos: vec4<f32>,      // xyz, time in seconds
    cam_fwd: vec4<f32>,
    focus: vec4<f32>,        // what shadow detail and fog are measured from; w = 1 with no perspective
    sun_dir: vec4<f32>,      // xyz toward the sun, w = shadows on
    sun_color: vec4<f32>,    // rgb, intensity
    sky_zenith: vec4<f32>,   // w = how much of the sky is cloud
    sky_horizon: vec4<f32>,  // w = the haze's height in metres (0 = plain fog)
    sky_ambient: vec4<f32>,  // sky fill colour
    ground_color: vec4<f32>, // w = how many lamps (light.wgsl)
    fog: vec4<f32>,          // density; yzw are the game's
    screen: vec4<f32>,       // width, height, 1/width, 1/height
    splits: vec4<f32>,       // far edge of each shadow cascade, metres from the focus
    shadow_texel: vec4<f32>, // world size of one shadow texel, per cascade; w = filter spread (1 = as built)
    shadow_layers: vec4<f32>, // layers of the older/newer maps of cascades 1 and 2
    shadow_blend: vec4<f32>, // x, y: how far cascades 1 and 2 have blended to their newer map
    style: vec4<f32>,        // x = 1 for softer shadow edges; yzw are the game's
";

impl Frame {
    /// Set the camera. `focus` is what shadow detail is measured from.
    pub fn set_camera(&mut self, view_proj: Mat4, eye: Vec3, fwd: Vec3, focus: Vec3, orthographic: bool, time: f32) {
        self.view_proj = view_proj.to_cols_array();
        self.inv_view_proj = view_proj.inverse().to_cols_array();
        self.cam_pos = [eye.x, eye.y, eye.z, time];
        self.cam_fwd = [fwd.x, fwd.y, fwd.z, 0.0];
        self.focus = [focus.x, focus.y, focus.z, if orthographic { 1.0 } else { 0.0 }];
    }

    pub fn set_screen(&mut self, w: u32, h: u32) {
        self.screen = [w as f32, h as f32, 1.0 / w as f32, 1.0 / h as f32];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shader's fields are the same size as `Frame`, field by field.
    #[test]
    fn both_sides_have_the_same_layout() {
        let module = naga::front::wgsl::parse_str(&format!("struct Globals {{\n{FIELDS}}};\n@group(0) @binding(0) var<uniform> g: Globals;")).unwrap();
        let (_, ty) = module.types.iter().find(|(_, t)| t.name.as_deref() == Some("Globals")).unwrap();
        let naga::TypeInner::Struct { members, span } = &ty.inner else { panic!("not a struct") };
        assert_eq!(*span as usize, std::mem::size_of::<Frame>());
        let at = |name: &str| members.iter().find(|m| m.name.as_deref() == Some(name)).unwrap().offset as usize;
        assert_eq!(at("cam_pos"), std::mem::offset_of!(Frame, cam_pos));
        assert_eq!(at("focus"), std::mem::offset_of!(Frame, focus));
        assert_eq!(at("sun_dir"), std::mem::offset_of!(Frame, sun_dir));
        assert_eq!(at("sky_ambient"), std::mem::offset_of!(Frame, sky_ambient));
        assert_eq!(at("fog"), std::mem::offset_of!(Frame, fog));
        assert_eq!(at("screen"), std::mem::offset_of!(Frame, screen));
        assert_eq!(at("splits"), std::mem::offset_of!(Frame, splits));
        assert_eq!(at("shadow_texel"), std::mem::offset_of!(Frame, shadow_texel));
        assert_eq!(at("shadow_layers"), std::mem::offset_of!(Frame, shadow_layers));
        assert_eq!(at("style"), std::mem::offset_of!(Frame, style));
    }
}
