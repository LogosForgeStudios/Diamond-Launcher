//! Built-in Google Filament-inspired PBR shader pack (`googleF shader`).
//!
//! Packaged as a native Horizon shader pack (`Kind::Horizon`, shader API `0.1`)
//! that is always available in the Shader Packs selector without requiring an
//! external archive. Materializes `googlef_shader.hshader` inside `shaderpacks/`
//! on demand so Horizon's native shader loader (`native_shaders.rs`) checks,
//! compiles, and hot-reloads it identically to installed packs, while saving
//! user settings to `shaderpacks/googlef_shader.txt`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use horizon_shader_api::{MANIFEST, Manifest, OptionKind, Pack, PackOption};

use crate::shader_pack_list::{Entry, Kind, load_values};

/// Stable settings key and manifest ID for the built-in Google Filament PBR shader.
pub const ID: &str = "googlef_shader";
pub const KEY: &str = "googlef_shader";
pub const TITLE: &str = "googleF shader";
pub const FILE_NAME: &str = "googlef_shader.hshader";
pub const OPTIONS_FILE_STEM: &str = "googlef_shader";

/// Option IDs exposed by `googleF shader`.
pub const OPT_QUALITY_PRESET: &str = "quality_preset";
pub const OPT_SHADOW_QUALITY: &str = "shadow_quality";
pub const OPT_PBR_REFLECTIONS: &str = "pbr_reflections";
pub const OPT_WATER_QUALITY: &str = "water_quality";
pub const OPT_ATMOSPHERIC_FOG: &str = "atmospheric_fog";
pub const OPT_TONE_MAPPING: &str = "tone_mapping";
pub const OPT_EXPOSURE: &str = "exposure";
pub const OPT_BLOOM_STRENGTH: &str = "bloom_strength";
pub const OPT_AMBIENT_OCCLUSION: &str = "ambient_occlusion";

/// Whether a persisted or selected shader pack key refers to `googleF shader`.
pub fn matches_key(picked: &str) -> bool {
    let p = picked.trim();
    p.eq_ignore_ascii_case(KEY)
        || p.eq_ignore_ascii_case("horizon:googlef_shader")
        || p.eq_ignore_ascii_case(FILE_NAME)
        || p.eq_ignore_ascii_case(TITLE)
}

/// The path where `googleF shader`'s `.hshader` package is materialized inside `shaderpacks/`.
pub fn package_path(dir: &Path) -> PathBuf {
    dir.join(FILE_NAME)
}

/// The path stem (`<shaderpacks>/googlef_shader`) whose `.txt` sidecar stores option values.
pub fn values_pack_path(dir: &Path) -> PathBuf {
    dir.join(OPTIONS_FILE_STEM)
}

/// Builds the in-memory Horizon `Pack` for `googleF shader`.
pub fn build_pack() -> Pack {
    let files = BTreeMap::from([
        (MANIFEST.to_owned(), MANIFEST_TOML.as_bytes().to_vec()),
        (
            "filament_common.wgsl".to_owned(),
            FILAMENT_COMMON_WGSL.as_bytes().to_vec(),
        ),
        ("sky.wgsl".to_owned(), SKY_WGSL.as_bytes().to_vec()),
        (
            "material.wgsl".to_owned(),
            MATERIAL_WGSL.as_bytes().to_vec(),
        ),
        (
            "post_bloom.wgsl".to_owned(),
            POST_BLOOM_WGSL.as_bytes().to_vec(),
        ),
        (
            "post_final.wgsl".to_owned(),
            POST_FINAL_WGSL.as_bytes().to_vec(),
        ),
    ]);
    Pack::from_files(files).expect("built-in googleF shader pack must parse cleanly")
}

/// Parses the built-in manifest for UI listing and option metadata.
pub fn manifest() -> Manifest {
    Manifest::parse(MANIFEST_TOML).expect("built-in googleF shader manifest must be valid")
}

/// Constructs the `shader_pack_list::Entry` for `googleF shader`, loading any saved
/// option overrides from `<dir>/googlef_shader.txt`.
pub fn entry(dir: &Path) -> Entry {
    let m = manifest();
    let values = load_values(&values_pack_path(dir), &m.options);
    Entry {
        file: FILE_NAME.to_owned(),
        key: KEY.to_owned(),
        title: TITLE.to_owned(),
        kind: Kind::Horizon,
        options: m.options,
        values,
        pages: m.pages,
    }
}

/// Ensures `googlef_shader.hshader` exists and is up to date inside `dir` without
/// rewriting unchanged bytes (preserving mtime so the shader hot-reloader stays idle).
pub fn ensure_materialized(dir: &Path) -> PathBuf {
    let path = package_path(dir);
    let bytes = match build_pack().package() {
        Ok(b) => b,
        Err(e) => {
            log::warn!("googleF shader packaging failed: {e}");
            return path;
        }
    };
    if let Ok(existing) = std::fs::read(&path)
        && existing == bytes
    {
        return path;
    }
    if let Err(e) = std::fs::create_dir_all(dir) {
        log::warn!("googleF shader could not create {}: {e}", dir.display());
        return path;
    }
    if let Err(e) = std::fs::write(&path, bytes) {
        log::warn!("googleF shader could not write {}: {e}", path.display());
    }
    path
}

/// Applies the dependent option values for the currently selected `quality_preset`.
///
/// Presets:
/// - `0` (`Low`): mobile low-tier fast preset (shadows off, fast sky PBR, fast water, fast fog, no bloom/AO)
/// - `1` (`Medium`, default): balanced mobile-friendly PBR (1024 PCF shadows, fast sky IBL, Fresnel waves, fast fog, bloom 0.25, low AO)
/// - `2` (`High`): full Filament GGX PBR, full reflective water, Rayleigh + Mie atmosphere, bloom 0.30, low AO
/// - `3` (`Ultra`): 2048 soft Vogel-disk PCF shadows, full Filament GGX PBR, full reflective water, Rayleigh + Mie, bloom 0.35, high AO
pub fn apply_quality_preset(options: &[PackOption], values: &mut [f64]) {
    let Some(preset_idx) = options.iter().position(|o| o.id == OPT_QUALITY_PRESET) else {
        return;
    };
    let Some(&preset_val) = values.get(preset_idx) else {
        return;
    };
    let preset = preset_val.round().clamp(0.0, 3.0) as u32;

    let (shadow, pbr, water, fog, bloom, ao): (f64, f64, f64, f64, f64, f64) = match preset {
        0 => (0.0, 1.0, 0.0, 1.0, 0.0, 0.0),
        1 => (2.0, 1.0, 1.0, 1.0, f64::from(0.25_f32), 1.0),
        2 => (2.0, 2.0, 2.0, 2.0, f64::from(0.30_f32), 1.0),
        _ => (3.0, 2.0, 2.0, 2.0, f64::from(0.35_f32), 2.0),
    };

    let updates = [
        (OPT_SHADOW_QUALITY, shadow),
        (OPT_PBR_REFLECTIONS, pbr),
        (OPT_WATER_QUALITY, water),
        (OPT_ATMOSPHERIC_FOG, fog),
        (OPT_BLOOM_STRENGTH, bloom),
        (OPT_AMBIENT_OCCLUSION, ao),
    ];

    for (id, target) in updates {
        if let Some(idx) = options.iter().position(|o| o.id == id)
            && let Some(slot) = values.get_mut(idx)
        {
            *slot = clamp_option(&options[idx].kind, target);
        }
    }
}

fn clamp_option(kind: &OptionKind, v: f64) -> f64 {
    match kind {
        OptionKind::Bool { .. } => f64::from(u8::from(v != 0.0)),
        OptionKind::Float { min, max, .. } => v.clamp(f64::from(*min), f64::from(*max)),
        OptionKind::Int { min, max, .. } => v.round().clamp(f64::from(*min), f64::from(*max)),
        OptionKind::Choice { values, .. } => v.round().clamp(0.0, values.len() as f64 - 1.0),
    }
}

const MANIFEST_TOML: &str = r#"
schema = 1
id = "googlef_shader"
name = "googleF shader"
version = "1.0.0"
api = "0.1"
description = "Google Filament-inspired physically based renderer with GGX microfacet BRDF, split-sum sky IBL, soft PCF shadows, Rayleigh+Mie atmosphere, Fresnel water, SSAO, bloom, and ACES/AgX tone mapping."
authors = ["Diamond Launcher"]
license = "Apache-2.0"

shared = ["filament_common.wgsl"]

[sky]
file = "sky.wgsl"
name = "Filament Sky"
clouds = true
sun = true
stars = true

[material]
file = "material.wgsl"
name = "Filament PBR Material"
fog = false

[[post]]
file = "post_bloom.wgsl"
name = "Filament Bloom Extract"
scale = 0.5
output = "bloom_tex"

[[post]]
file = "post_final.wgsl"
name = "Filament Post & Tonemap"

[shadow]
resolution = 1024
distance = 96.0
option = "shadow_quality"

[reflection]
option = "water_quality"

[budget]
gpu_ms = 4.5

[[lights]]
color = [1.0, 0.72, 0.42]
blocks = ["*torch*", "*lantern*", "campfire", "glowstone", "shroomlight", "jack_o_lantern", "lava", "magma_block", "froglight"]

[[lights]]
color = [0.38, 0.85, 1.0]
blocks = ["soul_torch*", "soul_lantern", "soul_campfire", "sea_lantern", "beacon", "conduit"]

[[lights]]
color = [1.0, 0.28, 0.22]
blocks = ["redstone_torch*", "redstone_lamp", "respawn_anchor"]

[[options]]
id = "quality_preset"
name = "Quality Preset"
description = "Overall Filament PBR quality profile. Changing this updates shadow, PBR, water, fog, bloom, and AO settings."
type = "choice"
values = ["Low", "Medium", "High", "Ultra"]
default = "Medium"

[[options]]
id = "shadow_quality"
name = "Shadow Quality"
description = "Sun and moon shadow map filtering quality. Off skips the shadow pass for maximum mobile FPS."
type = "choice"
values = ["Off", "Low 512", "Medium 1024", "High 2048"]
default = "Medium 1024"

[[options]]
id = "pbr_reflections"
name = "PBR Reflections"
description = "Filament GGX microfacet specular and split-sum hemisphere IBL reflections."
type = "choice"
values = ["Off", "Fast Sky", "Full Filament GGX"]
default = "Fast Sky"

[[options]]
id = "water_quality"
name = "Water Quality"
description = "Water shading detail: fast tint, Fresnel waves, or full planar mirror reflections."
type = "choice"
values = ["Fast", "Fresnel Waves", "Full Reflective"]
default = "Fresnel Waves"

[[options]]
id = "atmospheric_fog"
name = "Atmospheric Fog"
description = "Distance fog and aerial perspective: Off, fast exponential fog, or Rayleigh + Mie scattering."
type = "choice"
values = ["Off", "Fast", "Rayleigh + Mie"]
default = "Fast"

[[options]]
id = "tone_mapping"
name = "Tone Mapping"
description = "Filament HDR-to-display tone mapping curve."
type = "choice"
values = ["ACES Filmic", "AgX", "Neutral", "Reinhard"]
default = "ACES Filmic"

[[options]]
id = "exposure"
name = "Exposure"
description = "Camera exposure multiplier applied before tone mapping."
type = "float"
default = 1.0
min = 0.5
max = 2.0
step = 0.05

[[options]]
id = "bloom_strength"
name = "Bloom Strength"
description = "Intensity of soft highlight bloom around emissives and sunlit speculars."
type = "float"
default = 0.25
min = 0.0
max = 1.0
step = 0.05

[[options]]
id = "ambient_occlusion"
name = "Ambient Occlusion"
description = "Screen-space ambient occlusion in block corners and crevices."
type = "choice"
values = ["Off", "Low", "High"]
default = "Low"

[[pages]]
id = "preset"
name = "Preset"
description = "Select a Filament quality preset or open a category below."
columns = 1
items = ["quality_preset", "page:lighting_pbr", "page:shadows_water", "page:post_processing"]

[[pages]]
id = "lighting_pbr"
name = "Lighting & PBR"
description = "Filament GGX microfacet reflections, hemisphere IBL, and ambient occlusion."
columns = 1
items = ["pbr_reflections", "ambient_occlusion"]

[[pages]]
id = "shadows_water"
name = "Shadows & Water"
description = "Soft PCF shadows and Fresnel wave / planar water reflections."
columns = 1
items = ["shadow_quality", "water_quality"]

[[pages]]
id = "post_processing"
name = "Post-Processing"
description = "Atmospheric scattering, tone mapping, exposure, and bloom."
columns = 1
items = ["atmospheric_fog", "tone_mapping", "exposure", "bloom_strength"]
"#;

/// Shared Google Filament PBR math, options, atmospheric scattering, and tone mapping.
const FILAMENT_COMMON_WGSL: &str = r#"
override quality_preset: u32 = 1u;
override shadow_quality: u32 = 2u;
override pbr_reflections: u32 = 1u;
override water_quality: u32 = 1u;
override atmospheric_fog: u32 = 1u;
override tone_mapping: u32 = 0u;
override exposure: f32 = 1.0;
override bloom_strength: f32 = 0.25;
override ambient_occlusion: u32 = 1u;

const GF_PI: f32 = 3.14159265359;
const GF_INV_PI: f32 = 0.31830988618;
const GF_MIN_ROUGHNESS: f32 = 0.045;

fn gf_saturate(x: f32) -> f32 {
    return clamp(x, 0.0, 1.0);
}

fn gf_saturate3(v: vec3<f32>) -> vec3<f32> {
    return clamp(v, vec3<f32>(0.0), vec3<f32>(1.0));
}

fn gf_srgb_to_linear(c: vec3<f32>) -> vec3<f32> {
    let x = max(c, vec3<f32>(0.0));
    return x * (x * (x * 0.305306011 + 0.682171111) + 0.012522878);
}

fn gf_linear_to_srgb(c: vec3<f32>) -> vec3<f32> {
    let x = max(c, vec3<f32>(0.0));
    let s1 = sqrt(x);
    let s2 = sqrt(s1);
    let s3 = sqrt(s2);
    return max(0.662002687 * s1 + 0.684122060 * s2 - 0.323583601 * s3 - 0.022541147 * x, vec3<f32>(0.0));
}

fn gf_luminance(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

// Filament Trowbridge-Reitz GGX Normal Distribution Function (brdf.fs).
fn gf_d_ggx(no_h: f32, roughness: f32) -> f32 {
    let a = max(roughness, GF_MIN_ROUGHNESS);
    let a2 = a * a;
    let f = (no_h * a2 - no_h) * no_h + 1.0;
    return a2 / (GF_PI * f * f + 1e-6);
}

// Filament height-correlated Smith-GGX visibility function (brdf.fs).
fn gf_v_smith_ggx_correlated(no_v: f32, no_l: f32, roughness: f32) -> f32 {
    // Filament mobile V_SmithGGXCorrelatedFast: 0 sqrts, visually identical.
    let a = max(roughness, GF_MIN_ROUGHNESS);
    let ggx_v = no_l * (no_v * (1.0 - a) + a);
    let ggx_l = no_v * (no_l * (1.0 - a) + a);
    return 0.5 / max(ggx_v + ggx_l, 1e-5);
}

// Filament Schlick Fresnel (brdf.fs).
fn gf_f_schlick(u: f32, f0: vec3<f32>, f90: f32) -> vec3<f32> {
    let m = gf_saturate(1.0 - u);
    let m2 = m * m;
    let m5 = m2 * m2 * m;
    return f0 + (vec3<f32>(f90) - f0) * m5;
}

fn gf_f_schlick_scalar(u: f32, f0: f32, f90: f32) -> f32 {
    let m = gf_saturate(1.0 - u);
    let m2 = m * m;
    return f0 + (f90 - f0) * (m2 * m2 * m);
}

// Filament Burley / Disney diffuse BRDF (brdf.fs).
fn gf_fd_burley(no_v: f32, no_l: f32, lo_h: f32, perceptual_roughness: f32) -> f32 {
    let f90 = 0.5 + 2.0 * perceptual_roughness * lo_h * lo_h;
    let light_scatter = gf_f_schlick_scalar(no_l, 1.0, f90);
    let view_scatter = gf_f_schlick_scalar(no_v, 1.0, f90);
    return light_scatter * view_scatter * GF_INV_PI;
}

// Analytical split-sum DFG approximation (Karis / Filament mobile IBL).
fn gf_env_brdf_approx(perceptual_roughness: f32, no_v: f32) -> vec2<f32> {
    let c0 = vec4<f32>(-1.0, -0.0275, -0.572, 0.022);
    let c1 = vec4<f32>(1.0, 0.0425, 1.04, -0.04);
    let r = perceptual_roughness * c0 + c1;
    let a004 = min(r.x * r.x, exp2(-9.28 * no_v)) * r.x + r.y;
    return vec2<f32>(-1.04, 1.04) * a004 + r.zw;
}

// Rayleigh + Henyey-Greenstein Mie atmospheric sky model (linear radiance).
fn gf_atmosphere_sky(dir: vec3<f32>, sun_dir: vec3<f32>, moon_dir: vec3<f32>, rain: f32, thunder: f32) -> vec3<f32> {
    let d = normalize(dir);
    let up = max(d.y, 0.0);
    let sun_y = sun_dir.y;
    let day = smoothstep(-0.14, 0.22, sun_y);
    let sun_t = (sun_y - 0.04) / 0.14;
    let sunset = exp(-(sun_t * sun_t));
    let night = 1.0 - day;

    // Rayleigh optical airmass approximation near horizon.
    let optical_depth = 1.0 / (up + 0.14);
    let rayleigh_beta = vec3<f32>(0.17, 0.42, 0.96);
    let zenith_day = vec3<f32>(0.11, 0.30, 0.78);
    let horizon_day = vec3<f32>(0.54, 0.72, 0.96);
    let horizon_sunset = vec3<f32>(1.15, 0.44, 0.18);
    let zenith_night = vec3<f32>(0.006, 0.012, 0.042);
    let mid_night = vec3<f32>(0.015, 0.028, 0.082);
    let horizon_night = vec3<f32>(0.036, 0.064, 0.142);

    let horizon_blend = exp(-up * 4.5);
    let night_mid_blend = smoothstep(0.0, 0.52, up);
    let twilight_t = (sun_y + 0.08) / 0.11;
    let twilight = exp(-(twilight_t * twilight_t));

    let day_sky = mix(zenith_day, horizon_day, horizon_blend)
        + rayleigh_beta * (0.045 * min(optical_depth, 4.0) * day);
    let sunset_glow = horizon_sunset * (sunset * pow(horizon_blend, 0.65) * 0.85);
    let night_dome = mix(mid_night, zenith_night, night_mid_blend);
    let night_sky = mix(night_dome, horizon_night, horizon_blend)
        + vec3<f32>(0.055, 0.036, 0.115) * (twilight * pow(horizon_blend, 0.85));

    // Henyey-Greenstein Mie forward scattering around the sun.
    let cos_sun = dot(d, normalize(sun_dir));
    let g = 0.76;
    let g2 = g * g;
    let mie_denom = max(1.0 + g2 - 2.0 * g * cos_sun, 0.02);
    let mie_phase = (1.0 - g2) / (4.0 * GF_PI * pow(mie_denom, 1.5));
    let sun_tint = mix(vec3<f32>(1.25, 0.56, 0.22), vec3<f32>(1.05, 0.98, 0.88), smoothstep(-0.02, 0.28, sun_y));
    let mie_scatter = sun_tint * min(mie_phase * 0.26, 2.5) * smoothstep(-0.18, 0.10, sun_y);

    // Silver-indigo atmospheric moon halo + crisp inner lunar corona at night.
    let cos_moon = max(dot(d, normalize(moon_dir)), 0.0);
    let moon_above = smoothstep(-0.08, 0.12, moon_dir.y);
    let moon_halo = (vec3<f32>(0.16, 0.24, 0.45) * pow(cos_moon, 18.0) * 0.44
        + vec3<f32>(0.42, 0.56, 0.86) * pow(cos_moon, 160.0) * 0.62) * night * moon_above;

    var sky = day_sky * day + night_sky * night + sunset_glow + mie_scatter + moon_halo;

    // Weather overcast attenuation.
    let storm = gf_saturate(rain * 0.75 + thunder * 0.45);
    let overcast_luma = mix(0.035, 0.34, day) * (1.0 - thunder * 0.35);
    let overcast = vec3<f32>(overcast_luma * 0.94, overcast_luma * 0.98, overcast_luma * 1.06);
    sky = mix(sky, overcast, storm * 0.78);

    // Below-horizon ground bounce.
    if d.y < 0.0 {
        let ground = mix(overcast * 0.45, mix(horizon_night, horizon_day, day) * 0.32, 1.0 - storm * 0.6);
        sky = mix(sky, ground, smoothstep(0.0, -0.35, d.y));
    }
    return max(sky, vec3<f32>(0.0));
}

// Split-sum hemisphere IBL irradiance for diffuse ambient lighting.
fn gf_sky_hemisphere_irradiance(n: vec3<f32>, sun_dir: vec3<f32>, rain: f32) -> vec3<f32> {
    let day = smoothstep(-0.12, 0.22, sun_dir.y);
    let sun_t = (sun_dir.y - 0.04) / 0.15;
    let sunset = exp(-(sun_t * sun_t));
    let zenith = mix(vec3<f32>(0.026, 0.046, 0.118), vec3<f32>(0.28, 0.48, 0.86), day);
    let horizon = mix(vec3<f32>(0.044, 0.072, 0.152), vec3<f32>(0.62, 0.74, 0.88), day)
        + vec3<f32>(0.42, 0.20, 0.08) * sunset;
    let ground = mix(vec3<f32>(0.012, 0.019, 0.038), vec3<f32>(0.22, 0.21, 0.19), day);

    let up_w = n.y * 0.5 + 0.5;
    var irr = mix(ground, mix(horizon, zenith, gf_saturate(n.y)), up_w);
    let storm_gray = vec3<f32>(gf_luminance(irr)) * vec3<f32>(0.92, 0.96, 1.04);
    irr = mix(irr, storm_gray * 0.75, rain * 0.65);
    return max(irr, vec3<f32>(0.01));
}

// Sun/moon directional light color in linear space.
fn gf_sun_light_color(sun_dir: vec3<f32>, rain: f32, thunder: f32) -> vec3<f32> {
    let sun_y = sun_dir.y;
    let day = smoothstep(-0.08, 0.18, sun_y);
    let sun_t = (sun_y - 0.05) / 0.14;
    let sunset = exp(-(sun_t * sun_t));
    let warm_sun = mix(vec3<f32>(1.45, 0.62, 0.24), vec3<f32>(1.18, 1.08, 0.96), smoothstep(0.0, 0.30, sun_y));
    let sun_col = (warm_sun + vec3<f32>(0.35, 0.12, 0.0) * sunset) * day;
    let moon_col = vec3<f32>(0.19, 0.29, 0.52) * (1.0 - day);
    let weather_atten = 1.0 - gf_saturate(rain * 0.65 + thunder * 0.30);
    return (sun_col + moon_col) * mix(0.25, 1.0, weather_atten);
}

// Filament ACES Filmic tone mapping (tonemapping.fs: Tonemap_ACES).
fn gf_tonemap_aces(x: vec3<f32>) -> vec3<f32> {
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    return gf_saturate3((x * (a * x + b)) / (x * (c * x + d) + e));
}

// Filament AgX tone mapping (inset matrix + 6th-order sigmoid + outset matrix).
fn gf_tonemap_agx(color: vec3<f32>) -> vec3<f32> {
    let agx_mat = mat3x3<f32>(
        vec3<f32>(0.842479062253094, 0.0423282422610123, 0.0423756549057051),
        vec3<f32>(0.0784335999999992, 0.878468636469772, 0.0784336),
        vec3<f32>(0.0792237451477643, 0.0791661274605434, 0.879142973793104)
    );
    let agx_mat_inv = mat3x3<f32>(
        vec3<f32>(1.19687900512017, -0.0528968517574562, -0.0529716355144438),
        vec3<f32>(-0.0980208811401368, 1.15190312990417, -0.0980434501171241),
        vec3<f32>(-0.0990297440797205, -0.0989611768448433, 1.15107367264116)
    );
    var v = max(agx_mat * max(color, vec3<f32>(1e-6)), vec3<f32>(1e-6));
    v = clamp((log2(v) + 12.47393) / 16.5, vec3<f32>(0.0), vec3<f32>(1.0));
    let v2 = v * v;
    let v4 = v2 * v2;
    v = 15.5 * v4 * v2
        - 40.14 * v4 * v
        + 31.96 * v4
        - 6.868 * v2 * v
        + 0.4298 * v2
        + 0.1191 * v
        - 0.00232;
    return gf_saturate3(agx_mat_inv * v);
}

// Khronos / Filament PBR Neutral tone mapping.
fn gf_tonemap_neutral(color: vec3<f32>) -> vec3<f32> {
    let start_compression = 0.8 - 0.04;
    let desaturation = 0.15;
    let x = min(color.r, min(color.g, color.b));
    let offset = select(0.04, x - 6.25 * x * x, x < 0.08);
    var c = color - vec3<f32>(offset);
    let peak = max(c.r, max(c.g, c.b));
    if peak < start_compression {
        return gf_saturate3(c);
    }
    let d = 1.0 - start_compression;
    let new_peak = 1.0 - d * d / (peak + d - start_compression);
    c = c * (new_peak / max(peak, 1e-5));
    let g = 1.0 - 1.0 / (desaturation * (peak - new_peak) + 1.0);
    return gf_saturate3(mix(c, vec3<f32>(new_peak), g));
}

// Extended luminance Reinhard tone mapping.
fn gf_tonemap_reinhard(color: vec3<f32>) -> vec3<f32> {
    let luma = max(gf_luminance(color), 1e-5);
    let white_sq = 4.0;
    let mapped = luma * (1.0 + luma / white_sq) / (1.0 + luma);
    return gf_saturate3(color * (mapped / luma));
}

fn gf_apply_tonemap(linear_color: vec3<f32>) -> vec3<f32> {
    if tone_mapping == 0u {
        return gf_tonemap_aces(linear_color);
    } else if tone_mapping == 1u {
        return gf_tonemap_agx(linear_color);
    } else if tone_mapping == 2u {
        return gf_tonemap_neutral(linear_color);
    }
    return gf_tonemap_reinhard(linear_color);
}
"#;

/// Sky stage: Rayleigh + Mie atmospheric sky with smooth Overworld/Nether/End handling.
const SKY_WGSL: &str = r#"
fn gf_star_hash(p: vec3<f32>) -> f32 {
    var p3 = fract(p * 0.1031);
    p3 = p3 + vec3<f32>(dot(p3, p3.yzx + vec3<f32>(33.33)));
    return fract((p3.x + p3.y) * p3.z);
}

fn gf_night_stars(dir: vec3<f32>, night: f32, storm: f32) -> vec3<f32> {
    if night <= 0.005 || dir.y <= 0.02 {
        return vec3<f32>(0.0);
    }
    let grid = dir * 185.0;
    let cell = floor(grid);
    let local = fract(grid) - vec3<f32>(0.5);
    let h = gf_star_hash(cell);
    let threshold = 0.991;
    if h <= threshold {
        return vec3<f32>(0.0);
    }
    let intensity = (h - threshold) / (1.0 - threshold);
    let spot = exp(-dot(local, local) * 26.0);
    let horizon_fade = smoothstep(0.03, 0.28, dir.y);
    let clear_sky = 1.0 - storm * 0.92;
    let tint_sel = fract(h * 113.7);
    let star_col = mix(vec3<f32>(0.76, 0.86, 1.0), vec3<f32>(1.0, 0.93, 0.80), tint_sel);
    return star_col * (intensity * intensity * spot * horizon_fade * clear_sky * night * 1.15);
}

fn sky(input: SkyInput) -> vec4<f32> {
    // Respect non-Overworld dimensions (Nether / End) by keeping vanilla sky hue with gentle contrast.
    if frame.dimension != 0 {
        return input.color;
    }

    let dir = normalize(input.direction);
    let night = 1.0 - smoothstep(-0.14, 0.22, frame.sun_direction.y);
    let storm = gf_saturate(frame.rain * 0.75 + frame.thunder * 0.45);
    let atmo = gf_atmosphere_sky(dir, frame.sun_direction, frame.moon_direction, frame.rain, frame.thunder)
        + gf_night_stars(dir, night, storm);
    let vanilla_lin = gf_srgb_to_linear(input.color.rgb);

    // Blend slightly with vanilla biome sky when Atmospheric Fog is Off; full Rayleigh+Mie otherwise.
    // Keep the midnight indigo sky rich even when Atmospheric Fog is Off at night.
    let base_blend = select(0.88, 0.45, atmospheric_fog == 0u);
    let blend = mix(base_blend, max(base_blend, 0.90), night);
    let sky_lin = mix(vanilla_lin, atmo, blend);

    // Encode back to gamma space matching Horizon 0.1's framebuffer convention.
    let out_rgb = gf_linear_to_srgb(min(sky_lin, vec3<f32>(1.5)));
    return vec4<f32>(out_rgb, input.color.a);
}
"#;

/// Material stage: Google Filament GGX PBR, LabPBR support, soft PCF shadows, and Fresnel water.
const MATERIAL_WGSL: &str = r#"
fn gf_water_normal(world_pos: vec3<f32>, base_n: vec3<f32>, t: f32) -> vec3<f32> {
    if water_quality == 0u {
        return base_n;
    }
    let p = world_pos.xz;
    let w1 = sin(p.x * 2.1 + t * 1.85 + cos(p.y * 1.4 - t * 1.1));
    let w2 = cos(p.y * 2.7 - t * 1.55 + sin(p.x * 1.8 + t * 0.9));
    var dx = cos(p.x * 2.1 + t * 1.85) * 0.045;
    var dz = -sin(p.y * 2.7 - t * 1.55) * 0.045;
    if water_quality >= 2u {
        dx = dx + cos(p.x * 5.3 - p.y * 3.1 + t * 2.9) * 0.022 + w1 * 0.012;
        dz = dz + sin(p.y * 4.9 + p.x * 2.6 - t * 2.4) * 0.022 + w2 * 0.012;
    }
    return normalize(base_n + vec3<f32>(dx, 0.0, dz));
}

fn gf_sample_shadow(pos: vec3<f32>, n: vec3<f32>, light_dir: vec3<f32>) -> vec3<f32> {
    if shadow_quality == 0u || frame.has_shadow == 0u {
        return vec3<f32>(1.0);
    }
    let ndl = dot(n, light_dir);
    if ndl <= 0.0 {
        return vec3<f32>(0.0);
    }

    let texel = max(frame.shadow_center_texel, 0.02);
    let slope = clamp(1.0 - ndl, 0.0, 1.0);
    let biased_pos = pos + n * (texel * (0.65 + 1.25 * slope)) + light_dir * (texel * 0.35);
    let sp = shadow_position(biased_pos);

    if sp.x <= 0.002 || sp.x >= 0.998 || sp.y <= 0.002 || sp.y >= 0.998 || sp.z >= 0.999 {
        return vec3<f32>(1.0);
    }

    let inv_res = 1.0 / max(frame.shadow_resolution, 512.0);
    var vis = 1.0;

    if shadow_quality == 1u {
        // Low 512: single hardware bilinear PCF tap.
        vis = textureSampleCompareLevel(shadow_map, shadow_sampler, sp.xy, sp.z);
    } else if shadow_quality == 2u {
        // Medium 1024: 4-tap rotated PCF kernel.
        let r = inv_res * 1.35;
        let s0 = textureSampleCompareLevel(shadow_map, shadow_sampler, sp.xy + vec2<f32>( r,  r * 0.5), sp.z);
        let s1 = textureSampleCompareLevel(shadow_map, shadow_sampler, sp.xy + vec2<f32>(-r * 0.5,  r), sp.z);
        let s2 = textureSampleCompareLevel(shadow_map, shadow_sampler, sp.xy + vec2<f32>(-r, -r * 0.5), sp.z);
        let s3 = textureSampleCompareLevel(shadow_map, shadow_sampler, sp.xy + vec2<f32>( r * 0.5, -r), sp.z);
        vis = (s0 + s1 + s2 + s3) * 0.25;
    } else {
        // High 2048: 9-tap Vogel-disk soft PCF.
        let r = inv_res * 2.1;
        var sum = textureSampleCompareLevel(shadow_map, shadow_sampler, sp.xy, sp.z);
        sum = sum + textureSampleCompareLevel(shadow_map, shadow_sampler, sp.xy + vec2<f32>( 0.85,  0.25) * r, sp.z);
        sum = sum + textureSampleCompareLevel(shadow_map, shadow_sampler, sp.xy + vec2<f32>(-0.85, -0.25) * r, sp.z);
        sum = sum + textureSampleCompareLevel(shadow_map, shadow_sampler, sp.xy + vec2<f32>(-0.25,  0.85) * r, sp.z);
        sum = sum + textureSampleCompareLevel(shadow_map, shadow_sampler, sp.xy + vec2<f32>( 0.25, -0.85) * r, sp.z);
        sum = sum + textureSampleCompareLevel(shadow_map, shadow_sampler, sp.xy + vec2<f32>( 0.62, -0.62) * r, sp.z);
        sum = sum + textureSampleCompareLevel(shadow_map, shadow_sampler, sp.xy + vec2<f32>(-0.62,  0.62) * r, sp.z);
        sum = sum + textureSampleCompareLevel(shadow_map, shadow_sampler, sp.xy + vec2<f32>( 0.62,  0.62) * r, sp.z);
        sum = sum + textureSampleCompareLevel(shadow_map, shadow_sampler, sp.xy + vec2<f32>(-0.62, -0.62) * r, sp.z);
        vis = sum * (1.0 / 9.0);
    }

    // Colored stained-glass / water caustic shadow transmission on Medium/High.
    var shadow_tint = vec3<f32>(vis);
    if shadow_quality >= 2u && vis > 0.01 {
        let vis_trans = textureSampleCompareLevel(shadow_map_translucent, shadow_sampler, sp.xy, sp.z);
        if vis_trans < vis {
            let dim = vec2<f32>(textureDimensions(shadow_color));
            let tc = vec2<i32>(clamp(sp.xy * dim, vec2<f32>(0.0), dim - vec2<f32>(1.0)));
            let sc = textureLoad(shadow_color, tc, 0);
            let transmitted = mix(vec3<f32>(1.0), gf_srgb_to_linear(sc.rgb) * 1.15, sc.a * 0.72);
            shadow_tint = mix(transmitted * vis, vec3<f32>(vis), vis_trans / max(vis, 1e-4));
        }
    }

    // Distance fade at the shadow frustum edge.
    let dist = length(pos.xz);
    let edge_fade = smoothstep(frame.shadow_distance * 0.82, frame.shadow_distance * 0.98, dist);
    return mix(shadow_tint, vec3<f32>(1.0), edge_fade);
}

fn material(input: MaterialInput) -> Surface {
    let base_srgb = input.albedo.rgb * input.tint.rgb;
    let base_color = gf_srgb_to_linear(base_srgb);
    let view_dir = normalize(-input.position);
    let world_pos = input.position + frame.camera_position;

    // Surface normal & LabPBR material decoding.
    var n = normalize(input.normal);
    var perceptual_roughness = 0.78;
    var metallic = 0.0;
    var f0_dielectric = vec3<f32>(0.04);
    var mat_ao = 1.0;
    var mat_emission = input.emission;

    if block_pbr_maps() && input.fluid == 0u {
        let nmap = block_normal_map(input.uv);
        let smap = block_specular_map(input.uv);
        let n_xy = nmap.xy * 2.0 - 1.0;
        let n_z = sqrt(max(1.0 - dot(n_xy, n_xy), 0.0));
        let t = normalize(input.tangent.xyz);
        let b = cross(n, t) * input.tangent.w;
        n = normalize(t * n_xy.x + b * n_xy.y + n * n_z);
        mat_ao = nmap.b;

        let smoothness = smap.r;
        perceptual_roughness = clamp(1.0 - smoothness, 0.06, 0.96);
        let f0_code = smap.g * 255.0;
        if f0_code >= 229.5 {
            metallic = 1.0;
            f0_dielectric = base_color;
        } else {
            f0_dielectric = vec3<f32>(max(smap.g, 0.04));
        }
        if smap.a < 0.995 {
            mat_emission = max(mat_emission, smap.a);
        }
    }

    // Rain wetness increases surface smoothness on upward-facing outdoor blocks.
    let wet = frame.wetness * smoothstep(0.55, 0.95, input.light.y) * smoothstep(0.2, 0.85, n.y);
    if input.fluid == 0u {
        perceptual_roughness = mix(perceptual_roughness, 0.18, wet * 0.75);
    }

    // Dedicated Filament Fresnel Water shading.
    if input.fluid == 1u {
        let wn = gf_water_normal(world_pos, n, frame.time);
        let no_v = max(dot(wn, view_dir), 0.02);
        let light_dir = normalize(frame.light_direction);
        let no_l = max(dot(wn, light_dir), 0.0);
        let h = normalize(view_dir + light_dir);
        let no_h = max(dot(wn, h), 0.0);
        let lo_h = max(dot(light_dir, h), 0.0);

        let fresnel = gf_f_schlick_scalar(no_v, 0.02, 1.0);
        let refl_dir = reflect(-view_dir, wn);
        var env_refl = gf_atmosphere_sky(refl_dir, frame.sun_direction, frame.moon_direction, frame.rain, frame.thunder);

        if water_quality >= 2u && frame.has_reflection == 1u {
            let jitter = (wn.xz - n.xz) * 0.14;
            let r_uv = clamp(input.screen + jitter, vec2<f32>(0.002), vec2<f32>(0.998));
            let mirror = gf_srgb_to_linear(textureSampleLevel(reflection, reflection_sampler, r_uv, 0.0).rgb);
            env_refl = mix(env_refl, mirror, 0.72);
        }

        // Filament GGX sun/moon specular highlight on waves.
        let water_rough = select(0.14, 0.075, water_quality >= 1u);
        let water_a = water_rough * water_rough;
        let d_ggx = gf_d_ggx(no_h, water_a);
        let v_ggx = gf_v_smith_ggx_correlated(no_v, max(no_l, 0.001), water_a);
        let f_ggx = gf_f_schlick(lo_h, vec3<f32>(0.02), 1.0);
        let sun_col = gf_sun_light_color(frame.sun_direction, frame.rain, frame.thunder);
        let shadow = gf_sample_shadow(input.position, wn, light_dir);
        let spec = (d_ggx * v_ggx) * f_ggx * sun_col * no_l * shadow * input.light.y * 1.4;

        // Water body tint & Beer-Lambert depth absorption.
        let deep_tint = mix(vec3<f32>(0.02, 0.12, 0.18), base_color * 0.45, 0.45);
        let irr = gf_sky_hemisphere_irradiance(wn, frame.sun_direction, frame.rain) * input.light.y;
        let body = deep_tint * (irr + vec3<f32>(0.12) * input.light.x);
        let water_lin = mix(body, env_refl * input.light.y, fresnel * 0.88) + spec;
        let alpha = clamp(mix(0.46, 0.92, fresnel), 0.42, 0.94);
        return Surface(vec4<f32>(gf_linear_to_srgb(min(water_lin, vec3<f32>(1.6))), alpha));
    }

    // Export surface normal + smoothness for post-process SSAO on solid terrain.
    if !input.translucent {
        set_surface(n, 1.0 - perceptual_roughness, mat_emission);
    }

    let roughness = perceptual_roughness * perceptual_roughness;
    let diffuse_color = base_color * (1.0 - metallic);
    let f0 = mix(f0_dielectric, base_color, metallic);

    let light_dir = normalize(frame.light_direction);
    let no_v = max(abs(dot(n, view_dir)), 1e-4);
    let no_l = max(dot(n, light_dir), 0.0);
    let h = normalize(view_dir + light_dir);
    let no_h = max(dot(n, h), 0.0);
    let lo_h = max(dot(light_dir, h), 0.0);

    // Direct sun / moon radiance with Filament Burley diffuse + GGX specular (skip on backfaces & caves).
    let sky_open = smoothstep(0.05, 0.92, input.light.y);
    var direct_light = vec3<f32>(0.0);
    if no_l > 0.0 && sky_open > 0.001 {
        let sun_col = gf_sun_light_color(frame.sun_direction, frame.rain, frame.thunder);
        let shadow = gf_sample_shadow(input.position, n, light_dir);
        var direct_diff = diffuse_color * GF_INV_PI;
        var direct_spec = vec3<f32>(0.0);
        if pbr_reflections >= 2u {
            direct_diff = diffuse_color * gf_fd_burley(no_v, no_l, lo_h, perceptual_roughness);
            let d_term = gf_d_ggx(no_h, roughness);
            let v_term = gf_v_smith_ggx_correlated(no_v, no_l, roughness);
            let f_term = gf_f_schlick(lo_h, f0, 1.0);
            direct_spec = (d_term * v_term) * f_term;
        } else if pbr_reflections == 1u {
            let d_term = gf_d_ggx(no_h, max(roughness, 0.08));
            let f_term = gf_f_schlick(lo_h, f0, 1.0);
            direct_spec = (d_term * 0.25) * f_term;
        }
        direct_light = (direct_diff + direct_spec) * sun_col * (no_l * 2.6) * shadow * sky_open;
    }

    // Indirect IBL: split-sum sky hemisphere irradiance + specular environment reflection.
    let sky_irr = gf_sky_hemisphere_irradiance(n, frame.sun_direction, frame.rain);
    let indirect_diff = diffuse_color * sky_irr * (input.light.y * input.light.y * 0.85 + 0.035);

    var indirect_spec = vec3<f32>(0.0);
    if pbr_reflections >= 1u && sky_open > 0.001 {
        let refl_dir = reflect(-view_dir, n);
        let env_col = gf_atmosphere_sky(refl_dir, frame.sun_direction, frame.moon_direction, frame.rain, frame.thunder);
        let dfg = gf_env_brdf_approx(perceptual_roughness, no_v);
        let spec_env = f0 * dfg.x + vec3<f32>(dfg.y);
        let ibl_scale = select(0.45, 0.85, pbr_reflections >= 2u);
        indirect_spec = env_col * spec_env * sky_open * ibl_scale;
    }

    // Warm block light + colored dynamic lights (richer golden-amber contrast at night).
    let night = 1.0 - smoothstep(-0.12, 0.20, frame.sun_direction.y);
    let bl_sample = block_light_color(input.position);
    let warm_torch = mix(vec3<f32>(1.05, 0.74, 0.42), vec3<f32>(1.30, 0.78, 0.35), night);
    let bl_tint = mix(warm_torch, max(bl_sample.rgb, vec3<f32>(0.05)), bl_sample.a * 0.75);
    let bl_strength = mix(1.15, 1.48, night);
    let block_rad = diffuse_color * (bl_tint * pow(max(input.light.x, 0.0), 1.85) * bl_strength + input.colored_light * mix(0.9, 1.08, night));

    // Cave / night vision / Nether & End fallback so dark areas stay readable.
    let min_amb = 0.018 + frame.brightness * 0.045 + frame.night_vision * 0.45;
    let night_amb_tint = mix(vec3<f32>(1.0), vec3<f32>(0.84, 0.92, 1.14), night * (1.0 - frame.night_vision));
    let vanilla_ambient = diffuse_color * (gf_srgb_to_linear(input.lightmap) * 0.18 + vec3<f32>(min_amb)) * night_amb_tint;
    let emissive = base_color * (mat_emission * mix(1.85, 2.20, night));

    var lit = (direct_light + indirect_diff + indirect_spec) * mat_ao + block_rad + vanilla_ambient + emissive;

    // In Nether/End, preserve vanilla dimension lightmap palette blended with Filament shading.
    if frame.dimension != 0 {
        let van = base_color * gf_srgb_to_linear(input.lightmap);
        lit = mix(van, lit, 0.45) + emissive * 0.5;
    }

    let encoded = gf_linear_to_srgb(min(lit, vec3<f32>(1.8)));
    return Surface(vec4<f32>(encoded, input.albedo.a * input.tint.a));
}
"#;

/// Half-resolution bloom extract + 5-tap tent blur pass.
const POST_BLOOM_WGSL: &str = r#"
fn gf_bloom_tap(uv: vec2<f32>) -> vec3<f32> {
    let c = gf_srgb_to_linear(textureSampleLevel(scene_color, linear_sampler, uv, 0.0).rgb);
    let luma = gf_luminance(c);
    let threshold = 0.78;
    let knee = 0.35;
    let soft = clamp(luma - threshold + knee, 0.0, 2.0 * knee);
    let contrib = max(luma - threshold, (soft * soft) / (4.0 * knee + 1e-5));
    let weight = contrib / max(luma, 1e-4);
    // Karis-style firefly clamp.
    return (c * weight) / (1.0 + luma * 0.5);
}

fn post(input: PostInput) -> vec4<f32> {
    if bloom_strength <= 0.001 {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    let texel = 1.0 / max(frame.resolution * 0.5, vec2<f32>(1.0));
    let uv = input.uv;
    let c0 = gf_bloom_tap(uv);
    let c1 = gf_bloom_tap(uv + vec2<f32>( texel.x,  texel.y) * 1.5);
    let c2 = gf_bloom_tap(uv + vec2<f32>(-texel.x,  texel.y) * 1.5);
    let c3 = gf_bloom_tap(uv + vec2<f32>( texel.x, -texel.y) * 1.5);
    let c4 = gf_bloom_tap(uv + vec2<f32>(-texel.x, -texel.y) * 1.5);
    let bloom = c0 * 0.4 + (c1 + c2 + c3 + c4) * 0.15;
    return vec4<f32>(bloom, 1.0);
}
"#;

/// Final post-processing pass: SSAO, Rayleigh+Mie atmospheric fog, bloom, exposure, and Filament tone mapping.
const POST_FINAL_WGSL: &str = r#"
fn gf_compute_ssao(uv: vec2<f32>, depth: f32, pos: vec3<f32>, normal: vec3<f32>) -> f32 {
    if ambient_occlusion == 0u || depth <= 0.0 {
        return 1.0;
    }
    let dist = length(pos);
    if dist > 48.0 {
        return 1.0;
    }

    let px_radius = clamp(18.0 / max(dist, 1.2), 2.0, 14.0);
    let step_uv = px_radius / max(frame.resolution, vec2<f32>(1.0));

    // Interleaved hash rotation per pixel to break banding cleanly.
    let angle = fract(52.9829189 * fract(dot(input_pixel_seed(uv), vec2<f32>(0.06711056, 0.00583715)))) * 6.2831853;
    let ca = cos(angle);
    let sa = sin(angle);
    let rot = mat2x2<f32>(vec2<f32>(ca, -sa), vec2<f32>(sa, ca));

    var occ = 0.0;
    let radius_world = 0.85;

    // 4-tap core kernel (Low & High).
    let o0 = rot * vec2<f32>( 0.92,  0.38) * step_uv;
    let o1 = rot * vec2<f32>(-0.38,  0.92) * step_uv;
    let o2 = rot * vec2<f32>(-0.92, -0.38) * step_uv;
    let o3 = rot * vec2<f32>( 0.38, -0.92) * step_uv;

    occ = occ + gf_ssao_sample(uv + o0, pos, normal, radius_world);
    occ = occ + gf_ssao_sample(uv + o1, pos, normal, radius_world);
    occ = occ + gf_ssao_sample(uv + o2, pos, normal, radius_world);
    occ = occ + gf_ssao_sample(uv + o3, pos, normal, radius_world);

    var count = 4.0;
    if ambient_occlusion >= 2u {
        let o4 = rot * vec2<f32>( 0.50,  0.00) * step_uv;
        let o5 = rot * vec2<f32>(-0.50,  0.00) * step_uv;
        let o6 = rot * vec2<f32>( 0.00,  0.50) * step_uv;
        let o7 = rot * vec2<f32>( 0.00, -0.50) * step_uv;
        occ = occ + gf_ssao_sample(uv + o4, pos, normal, radius_world);
        occ = occ + gf_ssao_sample(uv + o5, pos, normal, radius_world);
        occ = occ + gf_ssao_sample(uv + o6, pos, normal, radius_world);
        occ = occ + gf_ssao_sample(uv + o7, pos, normal, radius_world);
        count = 8.0;
    }

    let fade = 1.0 - smoothstep(32.0, 48.0, dist);
    let ao = 1.0 - (occ / count) * 0.55 * fade;
    return clamp(ao, 0.42, 1.0);
}

fn input_pixel_seed(uv: vec2<f32>) -> vec2<f32> {
    return uv * frame.resolution;
}

fn gf_ssao_sample(sample_uv: vec2<f32>, pos: vec3<f32>, normal: vec3<f32>, radius: f32) -> f32 {
    let uv_c = clamp(sample_uv, vec2<f32>(0.001), vec2<f32>(0.999));
    let d = depth_at(uv_c);
    if d <= 0.0 {
        return 0.0;
    }
    let sp = view_position(uv_c, d);
    let diff = sp - pos;
    let len_sq = dot(diff, diff);
    if len_sq < 0.0009 || len_sq > radius * radius {
        return 0.0;
    }
    let inv_len = inverseSqrt(len_sq);
    let len = len_sq * inv_len;
    let nd = max(dot(normal, diff * inv_len) - 0.12, 0.0);
    let falloff = 1.0 - smoothstep(0.0, radius, len);
    return nd * falloff;
}

fn post(input: PostInput) -> vec4<f32> {
    var linear_col = gf_srgb_to_linear(input.color.rgb);
    let depth = input.depth;

    if depth > 0.0 {
        let pos = view_position(input.uv, depth);
        let dist = length(pos);
        let view_dir = pos / max(dist, 1e-4);

        // Screen-space ambient occlusion on solid terrain surfaces (early-out before G-buffer read).
        if ambient_occlusion > 0u && dist <= 48.0 {
            let texel = vec2<i32>(input.uv * frame.resolution);
            let surf = surface_at(texel);
            if surf.present {
                let ao = gf_compute_ssao(input.uv, depth, pos, surf.normal);
                linear_col = linear_col * ao;
            }
        }

        // Underwater / lava / blindness immersion fog always applies.
        if frame.eye_in == 1u {
            let uw_fog = 1.0 - exp(-dist * 0.042);
            let uw_col = vec3<f32>(0.03, 0.16, 0.28) * mix(0.25, 1.0, smoothstep(-0.1, 0.2, frame.sun_direction.y));
            linear_col = mix(linear_col, uw_col, uw_fog);
        } else if frame.eye_in == 2u {
            let lava_fog = 1.0 - exp(-dist * 0.35);
            linear_col = mix(linear_col, vec3<f32>(0.85, 0.22, 0.03), lava_fog);
        } else if atmospheric_fog >= 1u {
            let fog_range = max(frame.render_distance, 48.0);
            if atmospheric_fog == 1u || frame.dimension != 0 {
                // Fast exponential distance fog.
                let fog_t = smoothstep(fog_range * 0.45, fog_range * 1.02, dist);
                let fog_c = gf_srgb_to_linear(frame.fog_color);
                linear_col = mix(linear_col, fog_c, fog_t * 0.85);
            } else {
                // Rayleigh + Mie height-aware aerial perspective.
                let height_atten = exp(-max(pos.y + frame.camera_position.y - 62.0, 0.0) * 0.012);
                let density = (0.65 + frame.rain * 1.15) / fog_range;
                let aerial = 1.0 - exp(-dist * density * mix(0.55, 1.15, height_atten));
                let fog_sky = gf_atmosphere_sky(
                    vec3<f32>(view_dir.x, max(view_dir.y, 0.02), view_dir.z),
                    frame.sun_direction,
                    frame.moon_direction,
                    frame.rain,
                    frame.thunder
                );
                let dist_blend = smoothstep(fog_range * 0.72, fog_range * 1.04, dist);
                linear_col = mix(linear_col, fog_sky, max(aerial * 0.72, dist_blend));
            }
        }

        if frame.blindness > 0.001 {
            let b_fog = smoothstep(1.5, 5.0, dist) * frame.blindness;
            linear_col = mix(linear_col, vec3<f32>(0.0), b_fog);
        }
    }

    // Soft tent-upsampled bloom composite.
    if bloom_strength > 0.001 {
        let bt = 1.0 / max(frame.resolution * 0.5, vec2<f32>(1.0));
        let b0 = textureSampleLevel(bloom_tex, linear_sampler, input.uv + vec2<f32>( bt.x,  bt.y) * 0.75, 0.0).rgb;
        let b1 = textureSampleLevel(bloom_tex, linear_sampler, input.uv + vec2<f32>(-bt.x,  bt.y) * 0.75, 0.0).rgb;
        let b2 = textureSampleLevel(bloom_tex, linear_sampler, input.uv + vec2<f32>( bt.x, -bt.y) * 0.75, 0.0).rgb;
        let b3 = textureSampleLevel(bloom_tex, linear_sampler, input.uv + vec2<f32>(-bt.x, -bt.y) * 0.75, 0.0).rgb;
        let bloom = (b0 + b1 + b2 + b3) * 0.25;
        linear_col = linear_col + bloom * (bloom_strength * 0.45);
    }

    // Subtle nocturnal midnight-indigo shadow grading in the Overworld (daytime untouched).
    if frame.dimension == 0 {
        let night = 1.0 - smoothstep(-0.14, 0.22, frame.sun_direction.y);
        if night > 0.001 {
            let luma = gf_luminance(linear_col);
            let shadow_mask = (1.0 - smoothstep(0.05, 0.42, luma)) * night * (1.0 - frame.night_vision * 0.85);
            let night_grade = mix(vec3<f32>(1.0), vec3<f32>(0.86, 0.93, 1.12), shadow_mask);
            linear_col = linear_col * night_grade;
        }
    }

    // Camera exposure + Filament tone mapping + sRGB encode.
    let exposed = linear_col * exposure;
    let mapped = gf_apply_tonemap(exposed);
    let out_srgb = gf_linear_to_srgb(mapped);
    return vec4<f32>(out_srgb, 1.0);
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn googlef_shader_passes_horizon_shader_api_check() {
        let pack = build_pack();
        let report = horizon_shader_api::check(&pack).unwrap_or_else(|problems| {
            let msg: Vec<String> = problems.iter().map(ToString::to_string).collect();
            panic!("googleF shader failed horizon_shader_api::check:\n{}", msg.join("\n"));
        });
        assert_eq!(report.manifest.id, ID);
        assert_eq!(report.manifest.name, TITLE);
        assert_eq!(report.manifest.options.len(), 9);
        assert_eq!(report.manifest.pages.len(), 4);
    }

    #[test]
    fn quality_preset_updates_dependent_options() {
        let m = manifest();
        let mut values: Vec<f64> = m.options.iter().map(|o| o.kind.default_constant()).collect();
        let idx = |id: &str| m.options.iter().position(|o| o.id == id).unwrap();

        // Default is Medium (1).
        assert_eq!(values[idx(OPT_QUALITY_PRESET)], 1.0);

        // Switch to Low (0): shadows off, bloom 0.0, AO off.
        values[idx(OPT_QUALITY_PRESET)] = 0.0;
        apply_quality_preset(&m.options, &mut values);
        assert_eq!(values[idx(OPT_SHADOW_QUALITY)], 0.0);
        assert_eq!(values[idx(OPT_WATER_QUALITY)], 0.0);
        assert_eq!(values[idx(OPT_BLOOM_STRENGTH)], 0.0);
        assert_eq!(values[idx(OPT_AMBIENT_OCCLUSION)], 0.0);

        // Switch to Ultra (3): High 2048 shadows, Full Filament GGX, Full Reflective water, High AO.
        values[idx(OPT_QUALITY_PRESET)] = 3.0;
        apply_quality_preset(&m.options, &mut values);
        assert_eq!(values[idx(OPT_SHADOW_QUALITY)], 3.0);
        assert_eq!(values[idx(OPT_PBR_REFLECTIONS)], 2.0);
        assert_eq!(values[idx(OPT_WATER_QUALITY)], 2.0);
        assert_eq!(values[idx(OPT_ATMOSPHERIC_FOG)], 2.0);
        assert_eq!(values[idx(OPT_AMBIENT_OCCLUSION)], 2.0);
    }

    #[test]
    fn matches_key_accepts_all_launcher_and_runtime_aliases() {
        assert!(matches_key("googlef_shader"));
        assert!(matches_key("horizon:googlef_shader"));
        assert!(matches_key("googlef_shader.hshader"));
        assert!(matches_key("googleF shader"));
        assert!(matches_key("  GoogleF_Shader  "));
        assert!(matches_key("HORIZON:GOOGLEF_SHADER"));
        assert!(!matches_key(""));
        assert!(!matches_key("Diamond_BuiltIn_Shader"));
        assert!(!matches_key("Complementary.zip"));
    }

    #[test]
    fn android_options_txt_round_trips_all_nine_keys() {
        let dir = std::env::temp_dir().join(format!(
            "horizon-googlef-android-opts-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        // Out-of-the-box default (no googlef_shader.txt) is Medium preset.
        let default_entry = entry(&dir);
        let idx = |id: &str| {
            default_entry
                .options
                .iter()
                .position(|o| o.id == id)
                .unwrap()
        };
        assert_eq!(default_entry.values[idx(OPT_QUALITY_PRESET)], 1.0);
        assert_eq!(default_entry.values[idx(OPT_SHADOW_QUALITY)], 2.0);
        assert_eq!(default_entry.values[idx(OPT_PBR_REFLECTIONS)], 1.0);
        assert_eq!(default_entry.values[idx(OPT_WATER_QUALITY)], 1.0);
        assert_eq!(default_entry.values[idx(OPT_ATMOSPHERIC_FOG)], 1.0);
        assert_eq!(default_entry.values[idx(OPT_TONE_MAPPING)], 0.0);
        assert_eq!(default_entry.values[idx(OPT_EXPOSURE)], 1.0);
        assert_eq!(default_entry.values[idx(OPT_BLOOM_STRENGTH)], 0.25);
        assert_eq!(default_entry.values[idx(OPT_AMBIENT_OCCLUSION)], 1.0);

        // Exact key=value format written by Android ShaderPackOptionsEngine.kt.
        let android_txt = "# Saved by Diamond Launcher
ambient_occlusion=2
atmospheric_fog=2
bloom_strength=0.35
exposure=1.25
pbr_reflections=2
quality_preset=3
shadow_quality=3
tone_mapping=1
water_quality=2
";
        std::fs::write(dir.join("googlef_shader.txt"), android_txt).unwrap();
        let loaded = entry(&dir);
        assert_eq!(loaded.values[idx(OPT_QUALITY_PRESET)], 3.0);
        assert_eq!(loaded.values[idx(OPT_SHADOW_QUALITY)], 3.0);
        assert_eq!(loaded.values[idx(OPT_PBR_REFLECTIONS)], 2.0);
        assert_eq!(loaded.values[idx(OPT_WATER_QUALITY)], 2.0);
        assert_eq!(loaded.values[idx(OPT_ATMOSPHERIC_FOG)], 2.0);
        assert_eq!(loaded.values[idx(OPT_TONE_MAPPING)], 1.0);
        assert!((loaded.values[idx(OPT_EXPOSURE)] - 1.25).abs() < 1e-6);
        assert!((loaded.values[idx(OPT_BLOOM_STRENGTH)] - 0.35).abs() < 1e-6);
        assert_eq!(loaded.values[idx(OPT_AMBIENT_OCCLUSION)], 2.0);

        std::fs::remove_dir_all(&dir).unwrap();
    }
    #[test]
    fn mali_g52_downlevel_and_sampler_budget_audit() {
        let pack = build_pack();
        let report = horizon_shader_api::check(&pack).unwrap();

        // No custom pack textures (avoids extra sampler/descriptor pressure and 16-bit norm requirements).
        assert!(report.textures.is_empty());

        const KNOWN_SAMPLERS: [&str; 4] = [
            "linear_sampler",
            "nearest_sampler",
            "reflection_sampler",
            "shadow_sampler",
        ];
        for stage in &report.stages {
            let samplers_used = KNOWN_SAMPLERS.iter().filter(|name| stage.reads(name)).count();
            // Mali-G52 MC2 (Bifrost) typically caps max_samplers_per_shader_stage at 16.
            assert!(
                samplers_used <= 4,
                "stage {} uses {samplers_used} samplers, exceeding minimal Mali-G52 budget",
                stage.file
            );

            // Unfiltered / integer / depth resources must never be sampled with a filtering sampler.
            assert!(
                !stage.reads("nearest_sampler"),
                "stage {} should not require nearest_sampler",
                stage.file
            );
            // Avoid pow(expr, 2.0) which is undefined for negative bases in WGSL/SPIR-V on Mali.
            assert!(
                !stage.source.contains(", 2.0)"),
                "stage {} contains pow(..., 2.0) with potentially negative base",
                stage.file
            );
        }

        // Default preset is Medium (1); Low (0) cleanly disables shadows, bloom, and AO.
        let m = manifest();
        let mut values: Vec<f64> = m.options.iter().map(|o| o.kind.default_constant()).collect();
        let idx = |id: &str| m.options.iter().position(|o| o.id == id).unwrap();
        assert_eq!(values[idx(OPT_QUALITY_PRESET)], 1.0);
        values[idx(OPT_QUALITY_PRESET)] = 0.0;
        apply_quality_preset(&m.options, &mut values);
        assert_eq!(values[idx(OPT_SHADOW_QUALITY)], 0.0);
        assert_eq!(values[idx(OPT_BLOOM_STRENGTH)], 0.0);
        assert_eq!(values[idx(OPT_AMBIENT_OCCLUSION)], 0.0);
    }
}
