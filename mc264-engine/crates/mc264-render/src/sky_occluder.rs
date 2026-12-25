pub const SKY_OCCLUDER_WGSL: &str = r#"
struct SkyOccluderUniforms {
    inv_proj_view: mat4x4<f32>,
    horizon_color: vec4<f32>,
    elevation_bounds: vec2<f32>,
    enabled: u32,
    _pad: u32,
};

@group(0) @binding(0)
var<uniform> u_sky: SkyOccluderUniforms;

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) ndc_xy: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VsOut {
    let x = f32((vid << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(vid & 2u) * 2.0 - 1.0;
    var out: VsOut;
    out.clip_pos = vec4<f32>(x, y, 0.0, 1.0);
    out.ndc_xy = vec2<f32>(x, y);
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    if (u_sky.enabled == 0u) {
        discard;
    }
    let world_far = u_sky.inv_proj_view * vec4<f32>(in.ndc_xy, 0.0, 1.0);
    let dir = normalize(world_far.xyz / world_far.w);
    let factor = smoothstep(u_sky.elevation_bounds.x, u_sky.elevation_bounds.y, dir.y);
    return vec4<f32>(u_sky.horizon_color.rgb, u_sky.horizon_color.a * (1.0 - factor));
}
"#;
