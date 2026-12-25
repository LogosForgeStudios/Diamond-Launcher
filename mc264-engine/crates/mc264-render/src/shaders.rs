pub const UI_BATCH_WGSL: &str = r#"
struct UiUniforms {
    viewport_size: vec2<f32>,
    _pad: vec2<f32>,
};
@group(0) @binding(0) var<uniform> ui: UiUniforms;

struct UiVertexIn {
    @location(0) pos_px: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color_rgba: vec4<f32>,
};

struct UiVertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
};

@vertex
fn vs_main(v: UiVertexIn) -> UiVertexOut {
    let ndc_x = (v.pos_px.x / ui.viewport_size.x) * 2.0 - 1.0;
    let ndc_y = 1.0 - (v.pos_px.y / ui.viewport_size.y) * 2.0;
    var out: UiVertexOut;
    out.clip_pos = vec4<f32>(ndc_x, ndc_y, 0.999, 1.0);
    out.uv = v.uv;
    out.color = v.color_rgba;
    return out;
}

@fragment
fn fs_main(in: UiVertexOut) -> @location(0) vec4<f32> {
    return in.color;
}
"#;

pub const ENTITY_WGSL: &str = r#"
struct EntityUniforms {
    view_proj: mat4x4<f32>,
    model: mat4x4<f32>,
    overlay_tint: vec4<f32>,
};
@group(0) @binding(0) var<uniform> ent: EntityUniforms;

struct EntVertexIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct EntVertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) shade: f32,
    @location(1) uv: vec2<f32>,
};

@vertex
fn vs_main(v: EntVertexIn) -> EntVertexOut {
    var out: EntVertexOut;
    let world = ent.model * vec4<f32>(v.pos, 1.0);
    out.clip_pos = ent.view_proj * world;
    let light_dir = normalize(vec3<f32>(0.2, 1.0, 0.35));
    out.shade = clamp(dot(normalize(v.normal), light_dir) * 0.4 + 0.6, 0.35, 1.0);
    out.uv = v.uv;
    return out;
}

@fragment
fn fs_main(in: EntVertexOut) -> @location(0) vec4<f32> {
    return vec4<f32>(ent.overlay_tint.rgb * in.shade, ent.overlay_tint.a);
}
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render_graph::CHUNK_OPAQUE_WGSL;
    use crate::sky_occluder::SKY_OCCLUDER_WGSL;

    fn compile_wgsl_to_spirv(name: &str, src: &str) -> Vec<u32> {
        let module = naga::front::wgsl::parse_str(src)
            .unwrap_or_else(|e| panic!("WGSL parse failed for {name}: {}", e.emit_to_string(src)));
        let info = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .unwrap_or_else(|e| panic!("WGSL validation failed for {name}: {e:?}"));
        let spv_opts = naga::back::spv::Options::default();
        naga::back::spv::write_vec(&module, &info, &spv_opts, None)
            .unwrap_or_else(|e| panic!("SPIR-V emit failed for {name}: {e:?}"))
    }

    #[test]
    fn all_four_mc264_wgsl_shaders_compile_to_valid_vulkan_spirv() {
        for (name, src) in [
            ("SKY_OCCLUDER_WGSL", SKY_OCCLUDER_WGSL),
            ("CHUNK_OPAQUE_WGSL", CHUNK_OPAQUE_WGSL),
            ("UI_BATCH_WGSL", UI_BATCH_WGSL),
            ("ENTITY_WGSL", ENTITY_WGSL),
        ] {
            let spv = compile_wgsl_to_spirv(name, src);
            assert_eq!(spv.first().copied(), Some(0x0723_0203), "{name} missing SPIR-V magic");
            assert!(spv.len() > 40, "{name} SPIR-V unexpectedly small");
        }
    }
}
