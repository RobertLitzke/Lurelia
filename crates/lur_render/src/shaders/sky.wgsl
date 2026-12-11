struct SkyOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_sky(@builtin(vertex_index) vi: u32) -> SkyOut {
    let p = vec2<f32>(f32((vi << 1u) & 2u), f32(vi & 2u)) * 2.0 - 1.0;
    // Depth 0 is the far end, so this only shows where nothing is drawn.
    return SkyOut(vec4<f32>(p, 0.0, 1.0), p);
}

@fragment
fn fs_sky(in: SkyOut) -> @location(0) vec4<f32> {
    // A map camera sees the edge of its map, not a sky.
    if (g.focus.w > 0.5) {
        return vec4<f32>(g.sky_horizon.rgb, 1.0);
    }
    // The ray from the view-projection's rotation and lens alone: unprojecting
    // a point and taking the camera off it rounds badly far from the origin.
    let m = g.view_proj;
    let rx = vec3<f32>(m[0][0], m[1][0], m[2][0]);
    let ry = vec3<f32>(m[0][1], m[1][1], m[2][1]);
    let rw = vec3<f32>(m[0][3], m[1][3], m[2][3]);
    let d = normalize(cross(rx - in.ndc.x * rw, ry - in.ndc.y * rw));
    return vec4<f32>(sky_color(select(-d, d, dot(g.cam_fwd.xyz, d) > 0.0)), 1.0);
}
