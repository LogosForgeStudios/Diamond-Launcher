//! What real packs write that GL drivers accept, reduced to asset-free fragments: each test is
//! one construct a pack on Modrinth needed (`tests/real_packs.rs` finds them).

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use horizon_shaders::{GameInputs, GbuffersInputs, Macros, Pack, Post, load_post};

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn load(fragment: &str) -> Post {
    load_program(
        "#version 120\nvarying vec2 texcoord;\nvoid main() {\n\
         gl_Position = ftransform();\ntexcoord = gl_MultiTexCoord0.xy;\n}\n",
        fragment,
    )
}

/// `gbuffers_terrain` with both its stages, as the game's terrain loads it.
fn load_program(vertex: &str, fragment: &str) -> Post {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let fixture = Fixture(std::env::temp_dir().join(format!(
        "horizon-pack-compat-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )));
    let shaders = fixture.0.join("shaders");
    std::fs::create_dir_all(&shaders).unwrap();
    std::fs::write(shaders.join("gbuffers_terrain.vsh"), vertex).unwrap();
    std::fs::write(shaders.join("gbuffers_terrain.fsh"), fragment).unwrap();
    let pack = Pack::open(&fixture.0).unwrap();
    let mut macros = Macros::standard();
    macros.define_renderer(4);
    let (properties, notes) = horizon_shaders::read_properties(&pack, &mut macros);
    assert!(notes.is_empty(), "{notes:?}");
    load_post(
        &pack,
        "",
        &properties,
        &macros,
        &GameInputs {
            terrain: Some(GbuffersInputs::default()),
            ..Default::default()
        },
    )
}

fn assert_terrain_translates(fragment: &str) -> naga::Module {
    let mut post = load(fragment);
    let terrain = post
        .terrain
        .take()
        .unwrap_or_else(|| panic!("terrain was skipped: {:?}", post.notes));
    let program = terrain.program.expect("draw program");
    for module in [&program.vertex, &program.fragment] {
        let info = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(module)
        .unwrap();
        let entry = &module.entry_points[0];
        let pipeline = naga::back::spv::PipelineOptions {
            shader_stage: entry.stage,
            entry_point: entry.name.clone(),
        };
        let words = naga::back::spv::write_vec(
            module,
            &info,
            &naga::back::spv::Options::default(),
            Some(&pipeline),
        )
        .unwrap();
        assert!(words.len() > 5);
    }
    program.fragment
}

#[test]
fn global_constant_reads_a_member_of_an_array_element() {
    // Ebin: `cvec4 stretch = vec4(scale[0].x, ...)` over a constant array of vectors.
    assert_terrain_translates(
        "#version 330\nconst vec2[2] scale = vec2[2](vec2(0.5, 1.0), vec2(2.0, 3.0));\n\
         const vec4 stretch = vec4(scale[0].x, scale[1].y, scale[1].x * -1.7, 1.0);\n\
         void main() { gl_FragData[0] = stretch; }\n",
    );
}

#[test]
fn an_empty_declaration_after_a_function_is_skipped() {
    // DrDestens: a macro writes a function, and the call site ends with `;`.
    assert_terrain_translates(
        "#version 150\n#define DECLARE(name) float name(float x) { return x * 2.0; }\n\
         DECLARE(twice);\nDECLARE(doubled);;\n\
         void main() { gl_FragData[0] = vec4(twice(0.25), doubled(0.5), 0.0, 1.0); }\n",
    );
}

#[test]
fn a_parameter_may_have_a_precision_qualifier() {
    // TrailerShaders: `float rand(highp vec2 coord)`.
    assert_terrain_translates(
        "#version 120\nfloat rand(highp vec2 coord) { return fract(sin(dot(coord, vec2(12.9898, 78.233)))); }\n\
         float scale(in mediump float x, lowp out float y) { y = x; return x; }\n\
         void main() { float y; gl_FragData[0] = vec4(rand(vec2(0.5)), scale(0.5, y), y, 1.0); }\n",
    );
}

#[test]
fn a_local_constant_that_divides_by_a_zero_constant_runs_at_run_time() {
    // Epoch's tonemap at its defaults: `const float tm = toeY * pow(1.0 / toeX, toePower)` with
    // `toeX` 0. GL drivers give the infinity and NaN; a literal can hold neither.
    assert_terrain_translates(
        "#version 330\nfloat curve(float x) {\n\
         const float toeX = 0.0 * 0.0 / 2.0;\nconst float toeY = 0.0;\n\
         const float tm = toeY * pow(1.0 / toeX, 1.0);\n\
         return x > toeX ? x : tm;\n}\n\
         void main() { gl_FragData[0] = vec4(curve(0.5)); }\n",
    );
}

#[test]
fn an_integer_vertex_output_without_flat_travels_flat() {
    // Alpha Piscium: `out uint frag_worldTN;` in the vertex stage, `flat in uint` in the
    // fragment stage. Only the fragment stage's qualifier counts (GLSL 4.30 on).
    let mut post = load_program(
        "#version 330\nin vec2 mc_Entity;\nout uint id;\nout ivec2 cell;\n\
         void main() { gl_Position = ftransform(); id = uint(mc_Entity.x); cell = ivec2(1); }\n",
        "#version 330\nflat in uint id;\nflat in ivec2 cell;\n\
         layout(location = 0) out vec4 color;\n\
         void main() { color = vec4(float(id), vec2(cell), 1.0); }\n",
    );
    let terrain = post
        .terrain
        .take()
        .unwrap_or_else(|| panic!("terrain was skipped: {:?}", post.notes));
    let program = terrain.program.expect("draw program");
    for module in [&program.vertex, &program.fragment] {
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(module)
        .unwrap();
    }
}

#[test]
fn a_matrix_built_from_one_vector_takes_its_components_column_by_column() {
    // Bloop: `mat2(fract(sin(...vec4...)))` in its water noise.
    assert_terrain_translates(
        "#version 330\nfloat n2d(vec2 p) {\n vec2 i = floor(p);\n p -= i;\n\
         return dot(mat2(fract(sin(mod(vec4(0, 1, 113, 114) + dot(i, vec2(1, 113)), 6.2831853)) * 43758.5453)) \
         * vec2(1. - p.y, p.y), vec2(1. - p.x, p.x));\n}\n\
         layout(location = 0) out vec4 color;\nvoid main() { color = vec4(n2d(vec2(0.5))); }\n",
    );
}

#[test]
fn a_texel_offset_a_function_gets_as_a_parameter_moves_the_coordinate() {
    // Arc's FXAA: `textureLodOffset(tex, uv, 0.0, offset)` with `const in ivec2 offset`.
    let module = assert_terrain_translates(
        "#version 330\nuniform sampler2D colortex4;\n\
         float lumaAt(const in vec2 uv, const in ivec2 offset) {\n\
         return textureLodOffset(colortex4, uv, 0.0, offset).r + textureOffset(colortex4, uv, offset).g;\n}\n\
         layout(location = 0) out vec4 color;\n\
         void main() { color = vec4(lumaAt(vec2(0.5), ivec2(0, -1)), textureOffset(colortex4, vec2(0.5), ivec2(1, 0)).r, 0.0, 1.0); }\n",
    );
    // The constant offset in `main` stays an offset.
    let offsets = module
        .functions
        .iter()
        .map(|(_, f)| &f.expressions)
        .chain(module.entry_points.iter().map(|e| &e.function.expressions))
        .flat_map(|e| e.iter())
        .filter(|(_, e)| {
            matches!(
                e,
                naga::Expression::ImageSample {
                    offset: Some(_),
                    ..
                }
            )
        })
        .count();
    assert_eq!(offsets, 1);
}

#[test]
fn integer_samplers_read_through_the_float_sampling_functions() {
    // Mello, Voyager, Exposa, Reverie: `uint mask = texture(colortex3, uv).r` on a usampler2D.
    let module = assert_terrain_translates(
        "#version 330\nuniform usampler2D colortex3;\nuniform isampler2D colortex4;\n\
         uint read(usampler2D s, vec2 p) { return texture(s, p).r; }\n\
         in vec2 texcoord;\nlayout(location = 0) out vec4 color;\n\
         void main() {\n\
         uint mask = texture(colortex3, texcoord).r + read(colortex3, texcoord);\n\
         int lod = textureLod(colortex4, texcoord, 1.0).g + texture(colortex4, texcoord, 0.5).b;\n\
         color = vec4(float(mask), float(lod), 0.0, 1.0);\n}\n",
    );
    assert!(
        module
            .functions
            .iter()
            .any(|(_, f)| f.name.as_deref() == Some("hz_integerTexture"))
    );
}

#[test]
fn preprocessor_scientific_ternary_defined_macro_and_continuations() {
    let mut macros = Macros::standard();
    macros.define("HIGH", "1");
    macros.define("WAVES", "");
    macros.define("EPS", "1e-4");
    macros.define("QUALITY", "(HIGH ? 2 : 1)");
    macros.define("HAS_WATER", "defined(WAVES) || defined(REFLECT)");
    assert_eq!(horizon_shaders::eval_condition("EPS > 0.0 && 1.5e2 == 150.0", &macros), Ok(1));
    assert_eq!(horizon_shaders::eval_condition("2E+3 > 1000 && 1.0e-5f > 0", &macros), Ok(1));
    assert_eq!(horizon_shaders::eval_condition("QUALITY == 2", &macros), Ok(1));
    assert_eq!(horizon_shaders::eval_condition("HIGH ? 10 : (1 / 0)", &macros), Ok(10));
    assert_eq!(horizon_shaders::eval_condition("0 ? (1 / 0) : 7", &macros), Ok(7));
    assert_eq!(horizon_shaders::eval_condition("HAS_WATER", &macros), Ok(1));

    assert_terrain_translates(
        "#version 120\n\
         #define EPS 1e-4\n\
         #define HIGH 1\n\
         #define QUALITY (HIGH ? 2 : 1)\n\
         #define WAVES\n\
         #define HAS_WATER defined(WAVES) || defined(REFLECT)\n\
         #define MULTILINE(a, b) \\   \r\n  ((a) + (b))\n\
         void main() {\n\
         #if EPS > 0 && QUALITY == 2 && HAS_WATER\n\
             gl_FragData[0] = vec4(MULTILINE(0.25, 0.5), 0.0, 0.0, 1.0);\n\
         #else\n\
             #error branch should not be taken\n\
         #endif\n\
         }\n",
    );
}

#[test]
fn rendertargets_precedence_multiline_and_trailing_comma() {
    let fixture_src = "#version 330\n\
        /*\n * RENDERTARGETS: 0, 2, 10,\n */\n\
        /* DRAWBUFFERS:012 */\n\
        layout(location = 0) out vec4 c0;\n\
        layout(location = 1) out vec4 c1;\n\
        layout(location = 2) out vec4 c2;\n\
        void main() { c0 = vec4(1.0); c1 = vec4(0.5); c2 = vec4(0.25); }\n";
    let mut post = load(fixture_src);
    let terrain = post
        .terrain
        .take()
        .unwrap_or_else(|| panic!("terrain was skipped: {:?}", post.notes));
    assert_eq!(terrain.buffers, vec![0, 2, 10]);
}

#[test]
fn mixed_explicit_and_implicit_fragment_outputs_do_not_collide() {
    assert_terrain_translates(
        "#version 330\n\
         layout(location = 1) out vec4 normalOut;\n\
         out vec4 colorOut;\n\
         layout(location = 2) out vec4 extra0, extra1;\n\
         void main() {\n\
             colorOut = vec4(1.0);\n\
             normalOut = vec4(0.5);\n\
             extra0 = vec4(0.25);\n\
             extra1 = vec4(0.75);\n\
         }\n",
    );
}

#[test]
fn multi_declarator_vertex_inputs_and_derived_compat_matrices() {
    let mut post = load_program(
        "#version 330 compatibility\n\
         in vec3 vaPosition, vaNormal;\n\
         out vec3 vNorm;\n\
         void main() {\n\
             vec4 clip = gl_ModelViewProjectionMatrix * vec4(vaPosition, 1.0);\n\
             vec4 back = gl_ModelViewProjectionMatrixInverse * clip;\n\
             vec4 tr = gl_ModelViewMatrixTranspose * gl_ModelViewMatrixInverseTranspose * back;\n\
             vec4 pr = gl_ProjectionMatrixTranspose * gl_ProjectionMatrixInverseTranspose * tr;\n\
             vec4 tc = gl_TextureMatrixInverse[1] * gl_TextureMatrixTranspose[1] * gl_MultiTexCoord1;\n\
             vNorm = vaNormal + tc.xyz;\n\
             gl_Position = pr;\n\
         }\n",
        "#version 330 compatibility\n\
         in vec3 vNorm;\n\
         layout(location = 0) out vec4 color;\n\
         void main() { color = vec4(vNorm, 1.0); }\n",
    );
    let terrain = post
        .terrain
        .take()
        .unwrap_or_else(|| panic!("terrain was skipped: {:?}", post.notes));
    let program = terrain.program.expect("draw program");
    for module in [&program.vertex, &program.fragment] {
        let info = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(module)
        .unwrap();
        let entry = &module.entry_points[0];
        let pipeline = naga::back::spv::PipelineOptions {
            shader_stage: entry.stage,
            entry_point: entry.name.clone(),
        };
        let words = naga::back::spv::write_vec(
            module,
            &info,
            &naga::back::spv::Options::default(),
            Some(&pipeline),
        )
        .unwrap();
        assert!(words.len() > 5);
    }
}

#[test]
fn vertex_implicit_lod_texture_and_legacy_texture_builtins_validate() {
    let mut post = load_program(
        "#version 120\n\
         uniform sampler2D noisetex;\n\
         varying vec2 texcoord;\n\
         varying float wave;\n\
         void main() {\n\
             texcoord = gl_MultiTexCoord0.xy;\n\
             wave = texture2D(noisetex, texcoord).r;\n\
             gl_Position = ftransform();\n\
         }\n",
        "#version 120\n\
         uniform sampler2D gtexture;\n\
         uniform sampler2DShadow shadowtex0;\n\
         uniform sampler2D colortex0;\n\
         varying vec2 texcoord;\n\
         varying float wave;\n\
         void main() {\n\
             vec4 a = texture2D(gtexture, texcoord);\n\
             vec4 b = texture2DLodARB(colortex0, texcoord, 0.0);\n\
             vec4 c = texture2DGradARB(colortex0, texcoord, vec2(0.01, 0.0), vec2(0.0, 0.01));\n\
             float s = shadow2D(shadowtex0, vec3(texcoord, 0.5)).r;\n\
             gl_FragData[0] = (a + b + c) * (0.5 + 0.5 * wave) * s;\n\
         }\n",
    );
    let terrain = post
        .terrain
        .take()
        .unwrap_or_else(|| panic!("terrain was skipped: {:?}", post.notes));
    let program = terrain.program.expect("draw program");
    for module in [&program.vertex, &program.fragment] {
        let info = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(module)
        .unwrap();
        let entry = &module.entry_points[0];
        let pipeline = naga::back::spv::PipelineOptions {
            shader_stage: entry.stage,
            entry_point: entry.name.clone(),
        };
        let words = naga::back::spv::write_vec(
            module,
            &info,
            &naga::back::spv::Options::default(),
            Some(&pipeline),
        )
        .unwrap();
        assert!(words.len() > 5);
    }
}

#[test]
fn standard_optifine_uniforms_and_sampler_aliases_compile_to_spirv() {
    assert_terrain_translates(
        "#version 330 compatibility\n\
         uniform float viewWidth, viewHeight, aspectRatio, frameTimeCounter, frameTime;\n\
         uniform int frameCounter, worldTime, isEyeInWater, heldItemId, heldBlockLightValue;\n\
         uniform int entityId, blockEntityId, renderStage, biome_category;\n\
         uniform float sunAngle, shadowAngle, rainStrength, wetness, nightVision, blindness, darknessFactor;\n\
         uniform float far, near, centerDepthSmooth;\n\
         uniform vec3 sunPosition, moonPosition, shadowLightPosition, upPosition, cameraPosition, previousCameraPosition;\n\
         uniform ivec2 eyeBrightness, eyeBrightnessSmooth;\n\
         uniform mat4 gbufferModelView, gbufferModelViewInverse, gbufferProjection, gbufferProjectionInverse;\n\
         uniform mat4 shadowModelView, shadowProjection;\n\
         uniform sampler2D texture, lightmap, normals, specular, depthtex0, depthtex1, depthtex2;\n\
         uniform sampler2D shadowtex0, shadowtex1, shadowcolor0, shadowcolor1, noisetex;\n\
         uniform sampler2D colortex0, gcolor, gdepth, gnormal, composite, gaux1, gaux2, gaux3, gaux4;\n\
         varying vec2 texcoord;\n\
         void main() {\n\
             float s = viewWidth + viewHeight + aspectRatio + frameTimeCounter + frameTime\n\
                 + float(frameCounter + worldTime + isEyeInWater + heldItemId + heldBlockLightValue\n\
                 + entityId + blockEntityId + renderStage + biome_category)\n\
                 + sunAngle + shadowAngle + rainStrength + wetness + nightVision + blindness + darknessFactor\n\
                 + far + near + centerDepthSmooth + float(eyeBrightness.x + eyeBrightnessSmooth.y);\n\
             vec3 v = sunPosition + moonPosition + shadowLightPosition + upPosition + cameraPosition + previousCameraPosition;\n\
             vec4 m = (gbufferModelView * gbufferModelViewInverse * gbufferProjection * gbufferProjectionInverse\n\
                 * shadowModelView * shadowProjection) * vec4(v, 1.0);\n\
             vec4 t = texture2D(texture, texcoord) + texture2D(lightmap, texcoord)\n\
                 + texture2D(normals, texcoord) + texture2D(specular, texcoord)\n\
                 + texture2D(depthtex0, texcoord) + texture2D(depthtex1, texcoord) + texture2D(depthtex2, texcoord)\n\
                 + texture2D(shadowtex0, texcoord) + texture2D(shadowtex1, texcoord)\n\
                 + texture2D(shadowcolor0, texcoord) + texture2D(shadowcolor1, texcoord)\n\
                 + texture2D(noisetex, texcoord) + texture2D(colortex0, texcoord)\n\
                 + texture2D(gcolor, texcoord) + texture2D(gdepth, texcoord) + texture2D(gnormal, texcoord)\n\
                 + texture2D(composite, texcoord) + texture2D(gaux1, texcoord) + texture2D(gaux2, texcoord)\n\
                 + texture2D(gaux3, texcoord) + texture2D(gaux4, texcoord);\n\
             gl_FragData[0] = t + m * 0.0001 + vec4(s * 0.0001);\n\
         }\n",
    );
}
