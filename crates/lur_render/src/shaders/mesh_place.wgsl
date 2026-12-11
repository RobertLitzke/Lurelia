struct MeshIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    // A limb's swing (x) and the height it swings about (y). With no swing,
    // y is how much grain the surface has (mesh.wgsl).
    @location(2) uv: vec2<f32>,
    @location(3) color: vec4<f32>,
    // The copy: where it is and its yaw, its scale and alpha, its tint and
    // how far its limbs swing.
    @location(4) pos_yaw: vec4<f32>,
    @location(5) scale_alpha: vec4<f32>,
    @location(6) tint_swing: vec4<f32>,
    // Any turn besides the yaw, as a quaternion, applied before it.
    @location(7) turn: vec4<f32>,
};

fn qturn(q: vec4<f32>, v: vec3<f32>) -> vec3<f32> {
    let t = 2.0 * cross(q.xyz, v);
    return v + q.w * t + cross(q.xyz, t);
}

// v turned about the upright axis. Yaw 0 faces +Z, and 90 degrees +X.
fn turn(v: vec3<f32>, yaw: f32) -> vec3<f32> {
    let s = sin(yaw);
    let c = cos(yaw);
    return vec3<f32>(v.x * c + v.z * s, v.y, v.z * c - v.x * s);
}

// v swung forward and back, as a leg is.
fn swing(v: vec3<f32>, a: f32) -> vec3<f32> {
    let s = sin(a);
    let c = cos(a);
    return vec3<f32>(v.x, v.y * c - v.z * s, v.y * s + v.z * c);
}

fn mesh_world(v: MeshIn) -> vec3<f32> {
    var p = v.pos;
    if (v.uv.x != 0.0) {
        let hip = vec3<f32>(0.0, v.uv.y, 0.0);
        p = hip + swing(p - hip, v.uv.x * v.tint_swing.w);
    }
    return v.pos_yaw.xyz + turn(qturn(v.turn, p * v.scale_alpha.xyz), v.pos_yaw.w);
}

fn mesh_normal(v: MeshIn) -> vec3<f32> {
    var n = v.normal;
    if (v.uv.x != 0.0) {
        n = swing(n, v.uv.x * v.tint_swing.w);
    }
    return turn(qturn(v.turn, normalize(n / v.scale_alpha.xyz)), v.pos_yaw.w);
}
