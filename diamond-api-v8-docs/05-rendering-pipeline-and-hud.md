# 05 — Rendering Pipeline, HUD & Mobile Vulkan TBDR Best Practices

DiamondAPI v8 introduces a generic **Render Pipeline Provider** (`gfx_*`) alongside full HUD layering, world overlays, and multi-pass WGSL post-processing shaders.

## 1. Generic Render Pipeline Provider (`gfx_*`, New in v8)

Rather than hardcoding a single shader-pack format into the engine, v8 allows mods (such as custom shader loaders, atmospheric engines, or debug visualizers) to query GPU capabilities, register a pipeline provider, hook specific scene passes, read per-frame camera/environment uniforms, and composite offscreen render targets onto the HUD.

### Host Functions

| Function | Signature | Description |
| :--- | :--- | :--- |
| `gfx_get_capabilities` | `(out_ptr: i32, out_cap: i32) -> i32` | Writes a UTF-8 JSON capability descriptor (`backend`, `is_tbdr`, `max_color_attachments`, `max_texture_dimension_2d`, `supports_fp16`, `supports_compute`, `resolution_scale`, `tile_budget_bytes`) into `out_ptr`. |
| `gfx_register_pipeline_provider` | `(id_ptr: i32, id_len: i32, config_json_ptr: i32, config_json_len: i32) -> i32` | Registers a named render pipeline provider with declared render targets, pass graph, and WGSL/SPIR-V shader modules. Returns a provider handle (`> 0`) or `< 0` on error. |
| `gfx_register_pass_hook` | `(pass_kind: i32, priority: i32, callback_ptr: i32, callback_len: i32) -> i32` | Registers a WASM callback symbol to run at a specific `ScenePassKind` stage with priority ordering. Returns a hook handle (`> 0`). |
| `gfx_read_frame_uniforms` | `(out_ptr: i32, out_cap: i32) -> i32` | Copies the current frame's binary uniform block (view/projection/inverse-view-projection matrices, `camera_pos`, `sun_dir`, `world_time`, `rain_strength`, `viewport_size`, `near`/`far` planes, `frame_index`) into `out_ptr`. |
| `hud_draw_render_target` | `(target_id: i32, x: f32, y: f32, w: f32, h: f32, u0: f32, v0: f32, u1: f32, v1: f32, tint_argb: i32) -> i32` | Draws a registered offscreen render target (e.g. minimap, rear-view camera, shadow map debug view, or portal buffer) directly onto the 2D HUD in logical pixels. |

### `ScenePassKind` Stage Constants

| Value | `ScenePassKind` | Typical Usage |
| :---: | :--- | :--- |
| `0` | `SHADOW` | Shadow map / cascade depth pass |
| `1` | `SKY` | Sky dome, sun/moon, atmospheric scattering |
| `2` | `TERRAIN_OPAQUE` | Opaque & cutout chunk geometry |
| `3` | `ENTITIES` | Entities, mobs, and block entities |
| `4` | `TERRAIN_TRANSLUCENT` | Water, stained glass, translucent terrain |
| `5` | `PARTICLES` | World particles and weather |
| `6` | `COMPOSITE` | Fullscreen lighting, fog, SSR, volumetric passes |
| `7` | `POST_PROCESS` | Bloom, tonemapping, FXAA, retro/VHS filters |
| `8` | `HUD` | 2D HUD layers and `hud_draw_render_target` overlays |

## 2. HUD Layering, World Overlays & Post-Shaders

- **HUD Layering:** `register_hud_layer`, `hud_register_layer`, `set_vanilla_hud_visible`, `dmod_pre_hud`, `dmod_hud`, `dmod_hud_layer`.
- **2D Primitives (logical pixels, top-left origin):** `hud_rect`, `hud_rect_gradient`, `hud_line`, `hud_circle`, `hud_text`, `hud_text_scaled`, `hud_measure_text`, `hud_item`, `hud_sprite`, `hud_texture`, `hud_texture_uv`, `hud_nine_slice`, `hud_push_scissor`, `hud_pop_scissor`, `hud_draw_render_target`.
- **3D World Overlays (`dmod_world_render`):** `draw_world_line`, `draw_world_box`, `draw_world_cuboid`, `draw_world_quad`, `submit_world_quads`, `draw_world_sprite`, `draw_world_text`, `draw_world_model`, `world_to_screen`.
- **Camera & Atmosphere:** `dmod_camera`, `dmod_modify_fov`, `set_camera_pose`, `set_camera_pose_full`, `set_camera_pos_offset`, `add_camera_shake`, `set_fov_scale`, `set_hand_pose`, `set_fog_color`, `set_fog_density`, `set_sky_color`, `clear_sky_color`, `reset_sky_color`, `set_gamma`, `set_fullbright`.
- **Multi-Pass WGSL Post-Shaders:** `register_post_shader`, `register_post_shader_named` (with `depth_tex`, `inv_view_proj`, `camera_pos`, `sun_dir`), `set_post_shader_enabled`, `set_post_shader_strength`, `set_post_shader_param`, `set_post_affect_ui`, `clear_post_shader`.

## 3. Mobile Vulkan TBDR Best Practices (Mali-G52 / Adreno)

Diamond Launcher targets mobile Tile-Based Deferred Rendering (TBDR) GPUs (such as Arm Mali-G52 MC2 and Qualcomm Adreno) alongside desktop GPUs. Follow these guidelines when writing `gfx_*` providers or WGSL shaders:

1. **Respect the 32-Byte On-Chip Tile Budget (Mali):** Keep active G-buffer / MRT attachments compact (`RGBA8` / `R11G11B10F` / `RGBA16F` only when required). Exceeding 32 bytes/pixel per tile forces expensive DRAM tile spills on Mali Bifrost/Valhall.
2. **Use `gfx_get_capabilities` to Branch Quality Tiers:** Check `is_tbdr` and `supports_fp16` at init time. Use `f16` / `RelaxedPrecision` math for color grading, fog, and lighting on mobile GPUs to double ALU throughput and cut register pressure.
3. **Minimize Render Pass Splits & Load/Store Traffic:** Merge fullscreen composite passes where possible instead of chaining 6+ separate ping-pong render passes. Use `LoadOp::DontCare` / `StoreOp::DontCare` on transient depth/color targets whenever their contents do not need to survive the pass.
4. **Avoid Full-Resolution Heavy Raymarches:** Scale volumetric/SSR/bloom targets to half or quarter resolution relative to `resolution_scale` (Diamond defaults to **80% resolution scale** across tiers for consistent 60 FPS even with heavy shaders).
5. **Zero Per-Frame Allocations in Pass Hooks:** Reuse static scratch buffers in guest WASM memory for `gfx_read_frame_uniforms` and `submit_world_quads` so pass hooks stay well under 0.1 ms per frame.
