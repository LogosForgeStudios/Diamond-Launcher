// Improved transparency's terrain stages and its screen passes (oit.wgsl
// has the shared maths), appended to terrain.wgsl after oit.wgsl.
// The terrain's translucent layer, once per stage.
fn oit_terrain_color(in: TerrainOut) -> vec4<f32> {
    var color = sprite(in.uv, in.layer & 0x7fffu) * in.color;
    color = mix(globals.fog_color * vec4(1.0, 1.0, 1.0, color.a), color, in.visibility);
    if color.a < OIT_ALPHA_CUTOUT { discard; }
    return color;
}
// Stage 1: (-nearest, furthest, nearest device depth, nearest opaque device
// depth), combined by max blending.
@fragment fn fs_oit_bounds(wire: TerrainWire) -> @location(0) vec4<f32> {
    let in = from_wire(wire);
    let color = oit_terrain_color(in);
    let linear = oit_linear_depth(in.clip.z);
    let opaque = select(0.0, in.clip.z, color.a > OIT_FULLY_OPAQUE_ALPHA);
    return vec4(-linear, linear, in.clip.z, opaque);
}
// Stage 2.
@fragment fn fs_oit_transmittance(wire: TerrainWire) -> OitCoefficients {
    let in = from_wire(wire);
    let color = oit_terrain_color(in);
    return oit_add_transmittance(1.0 - color.a, in.clip.z, in.clip.xy);
}
// Stage 3: premultiplied colour, weighted by the transmittance in front.
fn oit_filament_pbr(base_rgb: vec3<f32>, in: TerrainOut, raw_n: vec3<f32>) -> vec3<f32> {
    let mask = u32(globals.filtering.w + 0.5);
    if (mask & 1u) == 0u {
        return base_rgb;
    }
    let base_mask = mask & 16383u;
    let is_custom = base_mask >= 8u;
    let shadow_str = select(0.78, f32((base_mask >> 1u) & 15u) / 15.0, is_custom);
    let vibrance_str = select(0.72, f32((base_mask >> 9u) & 15u) / 15.0, is_custom);

    let local_len = length(in.local);
    let cam_ray = select(vec3(0.0, 0.0, -1.0), in.local / local_len, local_len > 1e-4);
    let view_dir = -cam_ray;

    let n_len = length(raw_n);
    var n = select(vec3(0.0, 1.0, 0.0), raw_n / n_len, n_len > 1e-5);
    if abs(n.y) < 0.35 && dot(n, view_dir) < 0.0 {
        n = -n;
    }

    let raw_sun = globals.sun.xyz;
    let sun_len = length(raw_sun);
    let celestial = select(normalize(vec3(0.56, 0.70, 0.44)), raw_sun / sun_len, sun_len > 1e-4);
    let light_src = select(-celestial, celestial, celestial.y >= -0.05);
    let sun_dir = normalize(vec3(light_src.x, max(abs(light_src.y), 0.36), light_src.z + 0.22));

    let daylight = clamp(globals.hdr_light.x, 0.14, 1.0);
    let night_factor = 1.0 - smoothstep(0.18, 0.56, daylight);
    let sunset_factor = clamp(globals.sunrise.a * 1.65, 0.0, 1.0);
    let sky_level = clamp(in.scene.y, 0.0, 15.0);
    let sky_open = smoothstep(11.8, 14.75, sky_level);

    let albedo = srgb_to_linear(base_rgb);
    let sky_lin = srgb_to_linear(globals.sky_color.rgb);
    let fog_lin = srgb_to_linear(globals.fog_color.rgb);
    let sunrise_lin = srgb_to_linear(globals.sunrise.rgb);

    let nov = max(dot(n, view_dir), 1e-4);
    let nol = max(dot(n, sun_dir), 0.0);
    let h = normalize(view_dir + sun_dir);
    let noh = max(dot(n, h), 0.0);
    let voh = max(dot(view_dir, h), 0.0);

    let pr = 0.14;
    let rough = pr * pr;
    let f0 = vec3(0.02);
    let d = d_ggx_mobile(rough, noh, n, h);
    let v = v_smith_ggx_fast(nov, max(nol, 1e-4), rough);
    let f_sun = f_schlick(f0, voh);
    let sun_col = mix(
        mix(vec3(1.55, 1.32, 1.02), vec3(1.85, 0.88, 0.40), sunset_factor),
        vec3(0.46, 0.62, 0.96),
        night_factor * 0.82
    ) * mix(0.42, 1.32, daylight);

    let zenith_col = mix(
        mix(sky_lin * vec3(0.82, 0.92, 1.18), mix(sky_lin, sunrise_lin, 0.38), sunset_factor),
        vec3(0.03, 0.05, 0.12),
        night_factor * 0.82
    );
    let horizon_col = mix(
        mix(mix(sky_lin, fog_lin, 0.55), mix(fog_lin, sunrise_lin, 0.58), sunset_factor),
        vec3(0.05, 0.08, 0.16),
        night_factor * 0.75
    );
    let ground_col = mix(vec3(0.14, 0.12, 0.10), vec3(0.02, 0.03, 0.05), night_factor) * mix(0.45, 1.0, daylight);
    let cool_shade = mix(vec3(0.28, 0.42, 0.68), vec3(0.10, 0.16, 0.32), night_factor) * mix(0.45, 1.0, daylight);
    let sun_face = smoothstep(0.06, 0.34, nol);
    let shadow_vis = 1.0 - clamp((1.0 - sky_open * sun_face) * shadow_str * 1.05, 0.0, 0.84);
    let shade_mix = clamp((1.0 - shadow_vis) * 0.80, 0.0, 0.80);

    let refl_dir = reflect(-view_dir, n);
    let refl_env = mix(ground_col, mix(horizon_col, zenith_col, clamp(refl_dir.y, 0.0, 1.0)), clamp(refl_dir.y * 0.5 + 0.5, 0.0, 1.0));
    let fresnel = f_schlick(f0, nov);
    let hemi = clamp(n.y * 0.5 + 0.5, 0.0, 1.0);
    let ibl_diff = mix(mix(ground_col, cool_shade * 0.48, shade_mix), mix(mix(horizon_col, zenith_col, 0.5), cool_shade, shade_mix), hemi);
    let base_amb = mix(vec3(0.18), vec3(0.12, 0.17, 0.27), shade_mix);
    let base_lit = albedo * (base_amb + ibl_diff * 0.68 + sun_col * nol * shadow_vis * 0.92);
    let lin = mix(base_lit, refl_env, clamp(fresnel, vec3(0.0), vec3(0.85))) + (d * v) * f_sun * sun_col * nol * shadow_vis * 1.8;
    return tonemap_agx(lin, vibrance_str);
}
@fragment fn fs_oit_accumulate(wire: TerrainWire) -> @location(0) vec4<f32> {
    let in = from_wire(wire);
    let raw_c = cross(dpdy(in.local), dpdx(in.local));
    let raw_l = length(raw_c);
    let face_n = select(vec3<f32>(0.0, 1.0, 0.0), raw_c / raw_l, raw_l > 1e-6);
    if HDR_WRITE_LIGHT && globals.hdr_light.w != 0.0 {
        hdr_normal = face_n;
    }
    var color = oit_terrain_color(in);
    if globals.filtering.w >= 0.5 {
        color = vec4(oit_filament_pbr(color.rgb, in, face_n), color.a);
    }
    let seen = oit_sample_transmittance(vec2<i32>(in.clip.xy),
        oit_normalize_depth(in.clip.z, in.clip.xy), 1.0 - color.a);
    let weighted = vec4(color.rgb * color.a, color.a) * seen;
    let f = max(linear_fog(in.spherical, globals.fog.x, globals.fog.y),
                linear_fog(in.cylindrical, globals.fog.z, globals.fog.w));
    // The fog colour is premultiplied by the same weight.
    let rgb = mix(weighted.rgb, globals.fog_color.rgb * weighted.a, f * globals.fog_color.a);
    if HDR_WRITE_LIGHT && globals.hdr_light.w != 0.0 {
        let mark = hdr_scene_alpha(mix(hdr_scene(in.scene.x, in.scene.y, hdr_facing()),
            globals.hdr_light.y, f * globals.fog_color.a));
        // Convert the surface before weighting; its mark never belongs to the light behind it.
        let fogged = mix(color.rgb, globals.fog_color.rgb, f * globals.fog_color.a);
        return vec4(hdr_written(fogged, mark, globals.hdr_settings, globals.hdr_gains) * weighted.a, weighted.a);
    }
    return vec4(rgb, weighted.a);
}

struct OitFragment {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}
// After the bounds stage: a fully opaque fragment hides what is behind it, so
// the far bound stops there and its depth goes into the depth buffer.
@fragment fn fs_oit_cull(@builtin(position) pos: vec4<f32>) -> OitFragment {
    let b = textureLoad(oit_bounds, vec2<i32>(pos.xy), 0);
    let opaque = oit_linear_depth(b.a);
    // The later stages test GreaterEqual against this depth, so the opaque fragment itself must still
    // pass: Metal's `position.z` can differ from the rasterizer's depth by an ulp, which dropped
    // random pixels of an opaque body. A few ulps farther (a positive float's bits minus one is
    // the next smaller value) keeps it, and culls anything behind it by a visible distance.
    let culled_depth = select(0.0, bitcast<f32>(bitcast<u32>(b.a) - 4u), b.a > 0.0);
    return OitFragment(vec4(b.r, min(b.g, opaque), b.b, b.a), culled_depth);
}
// The sum over the world, renormalized to the coverage the transform gives.
@fragment fn fs_oit_composite(@builtin(position) pos: vec4<f32>) -> OitFragment {
    let p = vec2<i32>(pos.xy);
    let accumulated = textureLoad(oit_accumulated, p, 0);
    let seen = oit_sample_transmittance(p, 100000.0, 1.0);
    let coverage = 1.0 - select(seen, 0.0, seen < OIT_FULLY_OPAQUE_TRANSMITTANCE);
    // Additive surfaces add light but no coverage.
    if coverage < 0.00001 && dot(accumulated.rgb, vec3(1.0)) < 0.00001 { discard; }
    let scale = select(1.0, coverage / accumulated.a, accumulated.a > 0.00001);
    return OitFragment(vec4(accumulated.rgb * scale, coverage), textureLoad(oit_bounds, p, 0).b);
}
