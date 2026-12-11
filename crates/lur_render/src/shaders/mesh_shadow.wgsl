@vertex
fn vs_mesh_shadow(v: MeshIn) -> @builtin(position) vec4<f32> {
    return cascade.light_view_proj * vec4<f32>(mesh_world(v), 1.0);
}
