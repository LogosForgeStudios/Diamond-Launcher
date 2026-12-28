# 06 — Complete Host Function & Callback Reference (v4–v8)

Categorized reference of **447 documented `diamond.*` host imports** (416 v4–v7 + 31 v8/1.0.1.00; 486 total in the interactive portal) and **95 `dmod_*` WASM exports** recognized by DiamondAPI **1.0.1.00** (Minecraft 26.4.1, `CURRENT_API_VERSION_CODE == 100101`).

## Part 1 — `diamond.*` Host Imports

### Core ABI, Events, Hooks, Permissions, NBT & GameTest (32)

| Function | Signature | API |
| :--- | :--- | :---: |
| `add_crash_report_section` | `(title_ptr: i32, tl: i32, body_ptr: i32, bl: i32) -> ()` | v4–v7 |
| `check_permission` | `(_entity_id: i32, _n_p: i32, _n_l: i32, default_op: i32) -> i32` | v4–v7 |
| `gametest_assert_block` | `(x: i32, y: i32, z: i32, expected_ptr: i32, expected_len: i32) -> i32` | v4–v7 |
| `gametest_fail` | `(msg_ptr: i32, msg_len: i32) -> ()` | v4–v7 |
| `gametest_set_block` | `(x: i32, y: i32, z: i32, block_ptr: i32, block_len: i32) -> i32` | v4–v7 |
| `gametest_spawn_entity` | `(type_ptr: i32, type_len: i32, x: f64, y: f64, z: f64) -> i32` | v4–v7 |
| `gametest_succeed` | `() -> ()` | v4–v7 |
| `get_api_capabilities_mask` | `() -> i64` | v4–v7 |
| `get_api_version` | `() -> i32` | v4–v7 |
| `get_environment_side` | `() -> i32` | v4–v7 |
| `get_fps` | `() -> i32` | v4–v7 |
| `get_frame_time_ms` | `() -> f32` | v4–v7 |
| `get_launcher_version` | `(out_ptr: i32, out_cap: i32) -> i32` | v4–v7 |
| `get_minecraft_version` | `(out_ptr: i32, out_cap: i32) -> i32` | v4–v7 |
| `get_tick_count` | `() -> i64` | v4–v7 |
| `get_time_ms` | `() -> i64` | v4–v7 |
| `has_permission` | `(entity_id: i32, node_ptr: i32, node_len: i32, default_level: i32) -> i32` | v4–v7 |
| `hook_claim` | `() -> i32` | v4–v7 |
| `hook_collect_str` | `(ptr: i32, len: i32) -> i32` | v4–v7 |
| `hook_get_f32` | `(idx: i32) -> f32` | v4–v7 |
| `hook_get_i32` | `(idx: i32) -> i32` | v4–v7 |
| `hook_get_tristate` | `() -> i32` | v4–v7 |
| `hook_set_f32` | `(idx: i32, val: f32) -> i32` | v4–v7 |
| `hook_set_i32` | `(idx: i32, val: i32) -> i32` | v4–v7 |
| `hook_set_tristate` | `(state: i32) -> i32` | v4–v7 |
| `is_event_cancelled` | `() -> i32` | v4–v7 |
| `json_to_nbt` | `(json_ptr: i32, len: i32, out_ptr: i32, cap: i32) -> i32` | v4–v7 |
| `log` | `(_level: i32, ptr: i32, len: i32) -> ()` | v4–v7 |
| `log_level` | `(_level: i32, ptr: i32, len: i32) -> ()` | v4–v7 |
| `nbt_to_json` | `(nbt_ptr: i32, len: i32, out_ptr: i32, cap: i32) -> i32` | v4–v7 |
| `set_event_cancelled` | `(cancelled: i32) -> ()` | v4–v7 |
| `set_event_priority` | `(event_ptr: i32, event_len: i32, priority: i32) -> ()` | v4–v7 |

### Mod-to-Mod Interop & Metadata (7)

| Function | Signature | API |
| :--- | :--- | :---: |
| `get_custom_metadata` | `(key_ptr: i32, key_len: i32, out_ptr: i32, out_cap: i32) -> i32` | v4–v7 |
| `get_entrypoint_providers` | `(key_ptr: i32, key_len: i32, out_ptr: i32, out_cap: i32) -> i32` | v8 |
| `get_loaded_mod_count` | `() -> i32` | v4–v7 |
| `get_mod_version` | `(m_ptr: i32, m_len: i32, o_ptr: i32, o_cap: i32) -> i32` | v4–v7 |
| `invoke_mod_entrypoint` | `(mod_id_ptr: i32, mod_id_len: i32, symbol_ptr: i32, symbol_len: i32, payload_ptr: i32, payload_len: i32, out_ptr: i32, out_cap: i32) -> i32` | v8 |
| `is_mod_loaded` | `(id_ptr: i32, id_len: i32) -> i32` | v4–v7 |
| `send_imc_message` | `(t_ptr: i32, t_len: i32, m_ptr: i32, m_len: i32, p_ptr: i32, p_len: i32) -> i32` | v4–v7 |

### Sandboxed VFS & Self-Bundle Archive Reader (v8) (7)

| Function | Signature | API |
| :--- | :--- | :---: |
| `dmod_list_self_assets` | `(out_ptr: i32, out_cap: i32) -> i32` | v8 |
| `dmod_read_self_asset` | `(path_ptr: i32, path_len: i32, out_ptr: i32, out_cap: i32) -> i32` | v8 |
| `vfs_archive_list` | `(handle: i32, out_ptr: i32, out_cap: i32) -> i32` | v8 |
| `vfs_archive_read` | `(handle: i32, entry_ptr: i32, entry_len: i32, out_ptr: i32, out_cap: i32) -> i32` | v8 |
| `vfs_close_archive` | `(handle: i32) -> i32` | v8 |
| `vfs_list_dir` | `(path_ptr: i32, path_len: i32, out_ptr: i32, out_cap: i32) -> i32` | v8 |
| `vfs_open_archive` | `(path_ptr: i32, path_len: i32) -> i32` | v8 |

### Render Pipeline Provider, Offscreen Targets & Shader Packs (v8) (10)

| Function | Signature | API |
| :--- | :--- | :---: |
| `get_active_shader_pack` | `(out_ptr: i32, out_cap: i32) -> i32` | v8 |
| `get_shader_option` | `(pack_ptr: i32, pack_len: i32, key_ptr: i32, key_len: i32, out_ptr: i32, out_cap: i32) -> i32` | v8 |
| `gfx_get_capabilities` | `(out_ptr: i32, out_cap: i32) -> i32` | v8 |
| `gfx_read_frame_uniforms` | `(out_ptr: i32, out_cap: i32) -> i32` | v8 |
| `gfx_register_pass_hook` | `(pass_kind: i32, priority: i32, callback_ptr: i32, callback_len: i32) -> i32` | v8 |
| `gfx_register_pipeline_provider` | `(id_ptr: i32, id_len: i32, config_json_ptr: i32, config_json_len: i32) -> i32` | v8 |
| `hud_draw_render_target` | `(target_id: i32, x: f32, y: f32, w: f32, h: f32, u0: f32, v0: f32, u1: f32, v1: f32, tint_argb: i32) -> i32` | v8 |
| `reload_shader_pack` | `() -> i32` | v8 |
| `set_shader_option` | `(pack_ptr: i32, pack_len: i32, key_ptr: i32, key_len: i32, val_ptr: i32, val_len: i32) -> i32` | v8 |
| `set_shader_pack` | `(name_ptr: i32, name_len: i32) -> i32` | v8 |

### HUD, Layers & Tooltips (19)

| Function | Signature | API |
| :--- | :--- | :---: |
| `add_debug_line` | `(ptr: i32, len: i32) -> ()` | v4–v7 |
| `hud_circle` | `(cx: f32, cy: f32, radius: f32, argb: i32) -> ()` | v4–v7 |
| `hud_item` | `(x: f32, y: f32, scale: f32, id_ptr: i32, il: i32, count: i32) -> ()` | v4–v7 |
| `hud_line` | `(x1: f32, y1: f32, x2: f32, y2: f32, width: f32, argb: i32) -> ()` | v4–v7 |
| `hud_measure_text` | `(ptr: i32, len: i32, scale: f32) -> f32` | v4–v7 |
| `hud_nine_slice` | `(x: f32, y: f32, w: f32, h: f32, border: f32, path_ptr: i32, pl: i32, argb: i32) -> ()` | v4–v7 |
| `hud_pop_scissor` | `() -> ()` | v4–v7 |
| `hud_push_scissor` | `(x: f32, y: f32, w: f32, h: f32) -> ()` | v4–v7 |
| `hud_rect` | `(x: f32, y: f32, w: f32, h: f32, argb: i32) -> ()` | v4–v7 |
| `hud_rect_gradient` | `(x: f32, y: f32, w: f32, h: f32, top_argb: i32, bottom_argb: i32) -> ()` | v4–v7 |
| `hud_register_layer` | `(id_p: i32, id_l: i32, an_p: i32, an_l: i32, order: i32) -> i32` | v4–v7 |
| `hud_sprite` | `(ptr: i32, len: i32, x: f32, y: f32, w: f32, h: f32, u1: f32, v1: f32, u2: f32, v2: f32, argb: i32) -> ()` | v4–v7 |
| `hud_text` | `(x: f32, y: f32, ptr: i32, len: i32, argb: i32, _shadow: i32) -> ()` | v4–v7 |
| `hud_text_scaled` | `(x: f32, y: f32, ptr: i32, len: i32, argb: i32, scale: f32, _shadow: i32) -> ()` | v4–v7 |
| `hud_texture` | `(ptr: i32, len: i32, x: f32, y: f32, w: f32, h: f32, u1: f32, v1: f32, u2: f32, v2: f32) -> ()` | v4–v7 |
| `hud_texture_uv` | `(x: f32, y: f32, w: f32, h: f32, u0: f32, v0: f32, u1: f32, v1: f32, path_ptr: i32, pl: i32, argb: i32) -> ()` | v4–v7 |
| `register_hud_layer` | `(id_ptr: i32, il: i32, anchor_layer: i32, order: i32) -> i32` | v4–v7 |
| `set_vanilla_hud_visible` | `(layer_id: i32, visible: i32) -> ()` | v4–v7 |
| `tooltip_add_line` | `(ptr: i32, len: i32, argb: i32) -> ()` | v4–v7 |

### 3D Rendering, Camera, Atmosphere & Shaders (54)

| Function | Signature | API |
| :--- | :--- | :---: |
| `add_camera_shake` | `(pitch: f32, yaw: f32, roll: f32) -> ()` | v4–v7 |
| `clear_post_shader` | `() -> ()` | v4–v7 |
| `clear_sky_color` | `() -> ()` | v4–v7 |
| `draw_world_box` | `(min_x: f32, min_y: f32, min_z: f32, max_x: f32, max_y: f32, max_z: f32, argb: i32) -> ()` | v4–v7 |
| `draw_world_cuboid` | `(s_p: i32, s_l: i32, x: f64, y: f64, z: f64, w: f32, h: f32, d: f32, rx: f32, ry: f32, rz: f32, tint: i32) -> i32` | v4–v7 |
| `draw_world_line` | `(x1: f32, y1: f32, z1: f32, x2: f32, y2: f32, z2: f32, argb: i32) -> ()` | v4–v7 |
| `draw_world_model` | `(m_ptr: i32, m_len: i32, x: f64, y: f64, z: f64, rx: f32, ry: f32, rz: f32, sx: f32, sy: f32, sz: f32, tint: i32) -> i32` | v4–v7 |
| `draw_world_quad` | `(verts_ptr: i32, tex_ptr: i32, tl: i32, render_layer: i32, argb: i32) -> ()` | v4–v7 |
| `draw_world_sprite` | `(x: f64, y: f64, z: f64, ox_px: f32, oy_px: f32, w_px: f32, h_px: f32, scale: f32, depth_test: i32, name_ptr: i32, name_len: i32, argb: i32) -> ()` | v4–v7 |
| `draw_world_text` | `(t_p: i32, t_l: i32, x: f64, y: f64, z: f64, yaw: f32, pitch: f32, scale: f32, color: i32, glowing: i32) -> i32` | v4–v7 |
| `get_camera_pos` | `(out_xyz: i32) -> ()` | v4–v7 |
| `get_camera_rot` | `(out_rot: i32) -> ()` | v4–v7 |
| `register_block_color` | `(block_ptr: i32, bl: i32, tint_index: i32, argb: i32) -> i32` | v4–v7 |
| `register_block_color_provider` | `(id_p: i32, id_l: i32) -> i32` | v4–v7 |
| `register_fluid_renderer` | `(fluid_ptr: i32, fl: i32, still_tex: i32, sl: i32, flow_tex: i32, fll: i32, tint_argb: i32) -> i32` | v4–v7 |
| `register_item_color` | `(item_ptr: i32, il: i32, tint_index: i32, argb: i32) -> i32` | v4–v7 |
| `register_item_color_provider` | `(id_p: i32, id_l: i32) -> i32` | v4–v7 |
| `register_model_override` | `(target_ptr: i32, tl: i32, model_json: i32, ml: i32) -> i32` | v4–v7 |
| `register_particle_type` | `(id_p: i32, id_l: i32, _override_lim: i32) -> i32` | v4–v7 |
| `register_post_shader` | `(wgsl_ptr: i32, wgsl_len: i32) -> i32` | v4–v7 |
| `register_post_shader_named` | `(id_ptr: i32, il: i32, wgsl_ptr: i32, wl: i32, priority: i32, flags: i32) -> i32` | v4–v7 |
| `reset_sky_color` | `() -> ()` | v4–v7 |
| `set_builtin_shader` | `(enabled: i32, strength: f32) -> ()` | v4–v7 |
| `set_camera_pos_offset` | `(x: f32, y: f32, z: f32) -> ()` | v4–v7 |
| `set_camera_pose` | `(dx: f32, dy: f32, dz: f32, yaw: f32, pitch: f32, roll: f32) -> ()` | v4–v7 |
| `set_camera_pose_full` | `(dx: f32, dy: f32, dz: f32, yaw: f32, pitch: f32, roll: f32) -> ()` | v4–v7 |
| `set_culling_flags` | `(flags: i32) -> ()` | v4–v7 |
| `set_dynamic_shadows` | `(enabled: i32) -> ()` | v4–v7 |
| `set_entity_post_effect` | `(id_p: i32, id_l: i32, enabled: i32) -> i32` | v4–v7 |
| `set_fog_color` | `(r: f32, g: f32, b: f32, a: f32) -> ()` | v4–v7 |
| `set_fog_density` | `(density: f32) -> ()` | v4–v7 |
| `set_fov_scale` | `(scale: f32) -> ()` | v4–v7 |
| `set_fps_limit` | `(max_fps: i32) -> ()` | v4–v7 |
| `set_fullbright` | `(enabled: i32) -> ()` | v4–v7 |
| `set_gamma` | `(gamma: f32) -> ()` | v4–v7 |
| `set_grayscale` | `(enabled: i32) -> ()` | v4–v7 |
| `set_hand_pose` | `(hand: i32, dx: f32, dy: f32, dz: f32, rx: f32, ry: f32, rz: f32, scale: f32) -> ()` | v4–v7 |
| `set_motion_blur` | `(enabled: i32, strength: f32) -> ()` | v4–v7 |
| `set_particle_density` | `(density: f32) -> ()` | v4–v7 |
| `set_post_affect_ui` | `(enabled: i32) -> ()` | v4–v7 |
| `set_post_shader_enabled` | `(enabled: i32, affect_ui: i32) -> ()` | v4–v7 |
| `set_post_shader_param` | `(index: i32, value: f32) -> ()` | v4–v7 |
| `set_post_shader_strength` | `(strength: f32) -> ()` | v4–v7 |
| `set_render_distance` | `(distance: i32) -> ()` | v4–v7 |
| `set_resolution_scale` | `(scale_percent: i32) -> ()` | v4–v7 |
| `set_saturation` | `(saturation: f32) -> ()` | v4–v7 |
| `set_sky_color` | `(r: f32, g: f32, b: f32) -> ()` | v4–v7 |
| `set_vhs_fisheye` | `(enabled: i32, strength: f32) -> ()` | v4–v7 |
| `set_vignette` | `(r: f32, g: f32, b: f32, strength: f32) -> ()` | v4–v7 |
| `set_vignette_intensity` | `(strength: f32) -> ()` | v4–v7 |
| `set_window_aspect` | `(aspect_milli: i32, stretch: i32) -> ()` | v4–v7 |
| `spawn_particle` | `(n_ptr: i32, n_len: i32, x: f64, y: f64, z: f64, vx: f64, vy: f64, vz: f64) -> i32` | v4–v7 |
| `submit_world_quads` | `(render_layer: i32, verts_ptr: i32, vert_count: i32, tex_p: i32, tex_l: i32) -> i32` | v4–v7 |
| `world_to_screen` | `(x: f64, y: f64, z: f64, out_ptr: i32) -> i32` | v4–v7 |

### GUI, Screens, Menus & Containers (45)

| Function | Signature | API |
| :--- | :--- | :---: |
| `are_slots_compatible` | `(slot_a: i32, slot_b: i32) -> i32` | v4–v7 |
| `close_current_screen` | `() -> ()` | v4–v7 |
| `close_custom_menu` | `() -> i32` | v4–v7 |
| `container_click` | `(slot: i32, button: i32, action: i32) -> i32` | v4–v7 |
| `container_put_one` | `(slot: i32) -> i32` | v4–v7 |
| `container_quick_move` | `(slot: i32) -> i32` | v4–v7 |
| `container_sort` | `() -> i32` | v4–v7 |
| `get_carried_item_count` | `() -> i32` | v4–v7 |
| `get_carried_item_id` | `() -> i32` | v4–v7 |
| `get_carried_item_name` | `(out_ptr: i32, out_max: i32) -> i32` | v4–v7 |
| `get_carried_max_stack` | `() -> i32` | v4–v7 |
| `get_container_slot_count` | `() -> i32` | v4–v7 |
| `get_custom_menu_slot` | `(slot_idx: i32, out_ptr: i32, out_cap: i32) -> i32` | v4–v7 |
| `get_gui_ticks` | `() -> i32` | v4–v7 |
| `get_hovered_slot` | `() -> i32` | v4–v7 |
| `get_open_container_type` | `() -> i32` | v4–v7 |
| `get_screen_id` | `() -> i32` | v4–v7 |
| `get_selected_slot` | `() -> i32` | v4–v7 |
| `get_slot_component_json` | `(slot: i32, k_ptr: i32, k_len: i32, o_ptr: i32, o_cap: i32) -> i32` | v4–v7 |
| `get_slot_durability` | `(slot: i32) -> i32` | v4–v7 |
| `get_slot_enchantment_count` | `(slot: i32) -> i32` | v4–v7 |
| `get_slot_food_info` | `(slot: i32, out_ptr: i32) -> i32` | v4–v7 |
| `get_slot_id_at_index` | `(idx: i32) -> i32` | v4–v7 |
| `get_slot_item_count` | `(slot: i32) -> i32` | v4–v7 |
| `get_slot_item_id` | `(slot: i32) -> i32` | v4–v7 |
| `get_slot_item_name` | `(slot: i32, out_ptr: i32, out_max: i32) -> i32` | v4–v7 |
| `get_slot_max_durability` | `(slot: i32) -> i32` | v4–v7 |
| `get_slot_max_stack` | `(slot: i32) -> i32` | v4–v7 |
| `get_window_size` | `(out_w: i32, out_h: i32) -> ()` | v4–v7 |
| `is_custom_menu_open` | `() -> i32` | v4–v7 |
| `is_slot_crafting_output` | `(slot: i32) -> i32` | v4–v7 |
| `is_slot_player_inventory` | `(slot: i32) -> i32` | v4–v7 |
| `open_custom_menu` | `(id_ptr: i32, id_len: i32, title_ptr: i32, title_len: i32) -> i32` | v4–v7 |
| `open_custom_screen` | `(screen_id: i32, title_ptr: i32, tl: i32) -> ()` | v4–v7 |
| `open_menu` | `(player_id: i32, menu_id: i32, ml: i32, extra_data: i32, el: i32) -> i32` | v4–v7 |
| `register_menu_type` | `(id_ptr: i32, id_len: i32, slot_count: i32, cols: i32) -> i32` | v4–v7 |
| `screen_add_button` | `(id: i32, x: f32, y: f32, w: f32, h: f32, lbl_p: i32, lbl_l: i32) -> ()` | v4–v7 |
| `screen_register_menu_entry` | `(screen_ptr: i32, screen_len: i32, id_ptr: i32, id_len: i32, label_ptr: i32, label_len: i32, cb_ptr: i32, cb_len: i32) -> i32` | v8 |
| `set_container_input_policy` | `(flags: i32) -> i32` | v4–v7 |
| `set_custom_menu_slot` | `(slot_idx: i32, item_ptr: i32, item_len: i32, count: i32, argb: i32) -> i32` | v4–v7 |
| `set_custom_menu_title` | `(title_ptr: i32, title_len: i32) -> i32` | v4–v7 |
| `set_mouse_tweaks_config` | `(rmb: i32, lmb_item: i32, lmb_shift: i32, wheel: i32) -> ()` | v4–v7 |
| `set_selected_slot` | `(slot: i32) -> ()` | v4–v7 |
| `set_slot_component_json` | `(slot: i32, k_ptr: i32, k_len: i32, v_ptr: i32, v_len: i32) -> i32` | v4–v7 |
| `set_text_input_focus` | `(active: i32) -> ()` | v4–v7 |

### Input, Keybinds & Touch Controls (14)

| Function | Signature | API |
| :--- | :--- | :---: |
| `get_cursor_x` | `() -> f32` | v4–v7 |
| `get_cursor_y` | `() -> f32` | v4–v7 |
| `get_keybind` | `(id_p: i32, id_l: i32) -> i32` | v4–v7 |
| `get_mouse_delta` | `(out_xy: i32) -> ()` | v4–v7 |
| `is_alt_down` | `() -> i32` | v4–v7 |
| `is_ctrl_down` | `() -> i32` | v4–v7 |
| `is_key_down` | `(key: i32) -> i32` | v4–v7 |
| `is_mouse_button_down` | `(btn: i32) -> i32` | v4–v7 |
| `is_shift_down` | `() -> i32` | v4–v7 |
| `register_keybind` | `(id_p: i32, id_l: i32, lbl_p: i32, lbl_l: i32, cat_p: i32, cat_l: i32, key_code: i32) -> i32` | v4–v7 |
| `register_keybind_ex` | `(id_p: i32, id_l: i32, lb_p: i32, lb_l: i32, c_p: i32, c_l: i32, code: i32, _mods: i32, _ctx: i32) -> i32` | v4–v7 |
| `register_keybind_v2` | `(id_ptr: i32, il: i32, name_ptr: i32, nl: i32, cat_ptr: i32, cl: i32, default_sdl_key: i32, context_mask: i32) -> i32` | v4–v7 |
| `register_touch_button` | `(id_ptr: i32, il: i32, label_ptr: i32, ll: i32, icon_ptr: i32, icl: i32) -> i32` | v4–v7 |
| `set_keybind` | `(id_p: i32, id_l: i32, key_code: i32) -> i32` | v4–v7 |

### Config, Material 3 Settings & KV Storage (13)

| Function | Signature | API |
| :--- | :--- | :---: |
| `dmod_register_settings_page` | `(page_id_ptr: i32, page_id_len: i32, title_ptr: i32, title_len: i32, icon_ptr: i32, icon_len: i32) -> i32` | v8 |
| `config_get_str` | `(k_p: i32, k_l: i32, out_p: i32, out_c: i32) -> i32` | v4–v7 |
| `config_set_str` | `(k_p: i32, k_l: i32, v_p: i32, v_l: i32) -> i32` | v4–v7 |
| `kv_get` | `(key_ptr: i32, key_len: i32, out_ptr: i32, out_max: i32) -> i32` | v4–v7 |
| `kv_set` | `(key_ptr: i32, key_len: i32, val_ptr: i32, val_len: i32) -> ()` | v4–v7 |
| `register_config_entry` | `(k_p: i32, k_l: i32, _kind: i32, d_p: i32, d_l: i32, _min: f64, _max: f64, _flags: i32) -> i32` | v4–v7 |
| `register_setting_button` | `(label_ptr: i32, label_len: i32) -> i32` | v4–v7 |
| `register_setting_color` | `(id: i32, label: i32, ll: i32, default_argb: i32) -> ()` | v4–v7 |
| `register_setting_dropdown` | `(id: i32, label: i32, ll: i32, options_json: i32, ol: i32, default_idx: i32) -> ()` | v4–v7 |
| `register_setting_slider` | `(id: i32, label: i32, ll: i32, min: f32, max: f32, step: f32, default_val: f32) -> ()` | v4–v7 |
| `register_setting_text` | `(id: i32, label: i32, ll: i32, default_val: i32, dl: i32) -> ()` | v4–v7 |
| `register_setting_toggle` | `(id: i32, label: i32, ll: i32, default_on: i32) -> ()` | v4–v7 |
| `update_setting_button` | `(btn_id: i32, label_ptr: i32, label_len: i32) -> ()` | v4–v7 |

### World, Blocks, Fluids & Environment (43)

| Function | Signature | API |
| :--- | :--- | :---: |
| `get_biome_name` | `(out_ptr: i32, out_max: i32) -> i32` | v4–v7 |
| `get_block_at` | `(x: i32, y: i32, z: i32, out_p: i32, max_l: i32) -> i32` | v4–v7 |
| `get_block_id` | `(x: i32, y: i32, z: i32) -> i32` | v4–v7 |
| `get_block_light_level` | `() -> i32` | v4–v7 |
| `get_block_property` | `(x: i32, y: i32, z: i32, prop_ptr: i32, pl: i32, out_ptr: i32, cap: i32) -> i32` | v4–v7 |
| `get_block_state_json` | `(x: i32, y: i32, z: i32, out_ptr: i32, out_cap: i32) -> i32` | v4–v7 |
| `get_day_count` | `() -> i32` | v4–v7 |
| `get_difficulty` | `() -> i32` | v4–v7 |
| `get_dimension` | `() -> i32` | v4–v7 |
| `get_highest_block_y` | `(x: i32, z: i32) -> i32` | v4–v7 |
| `get_light_level` | `(_x: i32, _y: i32, _z: i32) -> i32` | v4–v7 |
| `get_moon_phase` | `() -> i32` | v4–v7 |
| `get_sky_light_level` | `() -> i32` | v4–v7 |
| `get_targeted_block_face` | `() -> i32` | v4–v7 |
| `get_targeted_block_id` | `() -> i32` | v4–v7 |
| `get_targeted_block_name` | `(out_ptr: i32, out_max: i32) -> i32` | v4–v7 |
| `get_targeted_block_x` | `() -> i32` | v4–v7 |
| `get_targeted_block_y` | `() -> i32` | v4–v7 |
| `get_targeted_block_state` | `(out_ptr: i32, out_max: i32) -> i32` | v8 |
| `get_targeted_block_z` | `() -> i32` | v4–v7 |
| `get_targeted_fluid_name` | `(out_ptr: i32, out_max: i32) -> i32` | v8 |
| `get_targeted_fluid_state` | `(out_ptr: i32, out_max: i32) -> i32` | v8 |
| `get_targeted_fluid_x` | `() -> i32` | v8 |
| `get_targeted_fluid_y` | `() -> i32` | v8 |
| `get_targeted_fluid_z` | `() -> i32` | v8 |
| `get_world_time` | `() -> i64` | v4–v7 |
| `is_chunk_loaded` | `(cx: i32, cz: i32) -> i32` | v4–v7 |
| `is_hardcore` | `() -> i32` | v4–v7 |
| `is_in_world` | `() -> i32` | v4–v7 |
| `is_raining` | `() -> i32` | v4–v7 |
| `is_thundering` | `() -> i32` | v4–v7 |
| `modify_block_transformer` | `(transformer_ptr: i32, tl: i32, entry_json: i32, el: i32) -> i32` | v4–v7 |
| `raycast_block` | `(_max_dist: f32, out_ptr: i32) -> i32` | v4–v7 |
| `register_block_content_rule` | `(kind: i32, block_ptr: i32, bl: i32, params_json: i32, pl: i32) -> i32` | v4–v7 |
| `register_custom_block` | `(id_ptr: i32, id_len: i32, hardness: f32, light_emission: i32) -> i32` | v4–v7 |
| `register_custom_fluid` | `(id_p: i32, id_l: i32, prop_p: i32, prop_l: i32) -> i32` | v4–v7 |
| `register_fluid_interaction` | `(a_p: i32, a_l: i32, b_p: i32, b_l: i32, r_p: i32, r_l: i32) -> i32` | v4–v7 |
| `set_block_at` | `(x: i32, y: i32, z: i32, id_p: i32, id_l: i32) -> i32` | v4–v7 |
| `set_block_property` | `(x: i32, y: i32, z: i32, prop_ptr: i32, pl: i32, val_ptr: i32, vl: i32) -> i32` | v4–v7 |
| `set_block_state_json` | `(x: i32, y: i32, z: i32, state_ptr: i32, state_len: i32) -> i32` | v4–v7 |
| `set_fire_spread_blocked` | `(blocked: i32) -> ()` | v4–v7 |
| `set_fluid_flow_blocked` | `(blocked: i32) -> ()` | v4–v7 |
| `set_transient_block` | `(x: i32, y: i32, z: i32, s_p: i32, s_l: i32, ttl_ms: i32) -> i32` | v4–v7 |

### Block Entities (13)

| Function | Signature | API |
| :--- | :--- | :---: |
| `be_exists` | `(x: i32, y: i32, z: i32) -> i32` | v4–v7 |
| `be_get_data` | `(x: i32, y: i32, z: i32, key_ptr: i32, kl: i32, out_ptr: i32, cap: i32) -> i32` | v4–v7 |
| `be_get_render_data` | `(x: i32, y: i32, z: i32, out_ptr: i32, cap: i32) -> i32` | v4–v7 |
| `be_get_type` | `(x: i32, y: i32, z: i32, out_ptr: i32, cap: i32) -> i32` | v4–v7 |
| `be_mark_dirty` | `(x: i32, y: i32, z: i32, sync_to_clients: i32) -> ()` | v4–v7 |
| `be_set_data` | `(x: i32, y: i32, z: i32, key_ptr: i32, kl: i32, val_ptr: i32, vl: i32) -> i32` | v4–v7 |
| `get_block_entity_data` | `(x: i32, y: i32, z: i32, out_ptr: i32, out_cap: i32) -> i32` | v4–v7 |
| `list_block_entities_in_chunk` | `(cx: i32, cz: i32, out_ptr: i32, out_cap: i32) -> i32` | v4–v7 |
| `register_block_entity` | `(id_ptr: i32, il: i32, blocks_json: i32, bl: i32, flags: i32) -> i32` | v4–v7 |
| `register_block_entity_type` | `(id_ptr: i32, id_len: i32, blk_ptr: i32, blk_len: i32) -> i32` | v4–v7 |
| `remove_block_entity_data` | `(x: i32, y: i32, z: i32) -> i32` | v4–v7 |
| `save_block_entities_to_disk` | `() -> i32` | v4–v7 |
| `set_block_entity_data` | `(x: i32, y: i32, z: i32, ty_ptr: i32, ty_len: i32, data_ptr: i32, data_len: i32) -> i32` | v4–v7 |

### Sub-Voxels & Custom Collision (12)

| Function | Signature | API |
| :--- | :--- | :---: |
| `clear_block_collision_boxes` | `(bx: i32, by: i32, bz: i32) -> i32` | v4–v7 |
| `clear_subvoxel_grid` | `(bx: i32, by: i32, bz: i32) -> i32` | v4–v7 |
| `get_block_collision_box_count` | `(bx: i32, by: i32, bz: i32) -> i32` | v4–v7 |
| `get_subvoxel_bit` | `(bx: i32, by: i32, bz: i32, sx: i32, sy: i32, sz: i32) -> i32` | v4–v7 |
| `get_subvoxel_grid` | `(bx: i32, by: i32, bz: i32, out_ptr: i32, out_cap: i32) -> i32` | v4–v7 |
| `get_subvoxel_hit_info` | `(out_ptr: i32) -> i32` | v4–v7 |
| `get_subvoxel_mesh_quad_count` | `(bx: i32, by: i32, bz: i32) -> i32` | v4–v7 |
| `raycast_subvoxel_at_cursor` | `(max_dist: f32) -> i32` | v4–v7 |
| `rebuild_subvoxel_mesh` | `(bx: i32, by: i32, bz: i32) -> i32` | v4–v7 |
| `set_block_collision_boxes` | `(bx: i32, by: i32, bz: i32, ptr: i32, box_count: i32) -> i32` | v4–v7 |
| `set_subvoxel_bit` | `(bx: i32, by: i32, bz: i32, sx: i32, sy: i32, sz: i32, state_id: i32, argb: i32) -> i32` | v4–v7 |
| `set_subvoxel_grid` | `(bx: i32, by: i32, bz: i32, grid_ptr: i32, grid_len: i32) -> i32` | v4–v7 |

### Capabilities & Transactional Transfer API (14)

| Function | Signature | API |
| :--- | :--- | :---: |
| `has_block_capability` | `(x: i32, y: i32, z: i32, face: i32, cap_kind: i32) -> i32` | v4–v7 |
| `register_block_capability` | `(block_ptr: i32, bl: i32, cap_kind: i32) -> i32` | v4–v7 |
| `register_capability_provider` | `(cap_kind: i32, t_p: i32, t_l: i32) -> i32` | v4–v7 |
| `transfer_abort_tx` | `(tx_id: i32) -> ()` | v4–v7 |
| `transfer_begin_tx` | `() -> i32` | v4–v7 |
| `transfer_commit_tx` | `(tx_id: i32) -> i32` | v4–v7 |
| `transfer_extract_energy` | `(tx_id: i32, x: i32, y: i32, z: i32, face: i32, fe: i64, simulate: i32) -> i64` | v4–v7 |
| `transfer_extract_fluid` | `(tx_id: i32, x: i32, y: i32, z: i32, face: i32, max_mb: i64, simulate: i32, out_ptr: i32, cap: i32) -> i64` | v4–v7 |
| `transfer_extract_item` | `(tx_id: i32, x: i32, y: i32, z: i32, face: i32, max_count: i32, simulate: i32, out_ptr: i32, cap: i32) -> i32` | v4–v7 |
| `transfer_insert_energy` | `(tx_id: i32, x: i32, y: i32, z: i32, face: i32, fe: i64, simulate: i32) -> i64` | v4–v7 |
| `transfer_insert_fluid` | `(tx_id: i32, x: i32, y: i32, z: i32, face: i32, fluid_ptr: i32, fl: i32, mb: i64, simulate: i32) -> i64` | v4–v7 |
| `transfer_insert_item` | `(tx_id: i32, x: i32, y: i32, z: i32, face: i32, item_json: i32, jl: i32, simulate: i32) -> i32` | v4–v7 |
| `transfer_move_resource` | `(tx_id: i32, _kind: i32, src: i64, dst: i64, rp: i32, rl: i32, max_amt: i64) -> i64` | v4–v7 |
| `transfer_set_pool` | `(pool_id: i64, capacity: i64, rp: i32, rl: i32, amount: i64) -> i32` | v4–v7 |

### Players & Entities (71)

| Function | Signature | API |
| :--- | :--- | :---: |
| `add_player_velocity` | `(vx: f32, vy: f32, vz: f32) -> ()` | v4–v7 |
| `entity_has_armor` | `(entity_id: i32) -> i32` | v4–v7 |
| `entity_sync_get` | `(entity_id: i32, key_ptr: i32, kl: i32, out_ptr: i32, cap: i32) -> i32` | v4–v7 |
| `entity_sync_set` | `(entity_id: i32, key_ptr: i32, kl: i32, val_ptr: i32, vl: i32) -> i32` | v4–v7 |
| `entity_teleport_dimension` | `(entity_id: i32, dim_ptr: i32, dl: i32, x: f64, y: f64, z: f64, yaw: f32, pitch: f32) -> i32` | v4–v7 |
| `get_entity_absorption` | `(entity_id: i32) -> f32` | v4–v7 |
| `get_entity_armor` | `(entity_id: i32) -> i32` | v4–v7 |
| `get_entity_attribute` | `(entity_id: i32, attr_ptr: i32, al: i32) -> f64` | v4–v7 |
| `get_entity_dimensions` | `(entity_id: i32, out_ptr: i32) -> i32` | v4–v7 |
| `get_entity_effects_json` | `(entity_id: i32, out_ptr: i32, out_cap: i32) -> i32` | v4–v7 |
| `get_entity_equipment` | `(entity_id: i32, slot: i32, out_ptr: i32, out_cap: i32) -> i32` | v4–v7 |
| `get_entity_equipment_component_json` | `(entity_id: i32, slot: i32, key_ptr: i32, kl: i32, out_ptr: i32, cap: i32) -> i32` | v4–v7 |
| `get_entity_flags` | `(entity_id: i32) -> i32` | v4–v7 |
| `get_entity_health` | `(entity_id: i32) -> f32` | v4–v7 |
| `get_entity_max_health` | `(entity_id: i32) -> f32` | v4–v7 |
| `get_entity_name` | `(entity_id: i32, out_ptr: i32, out_cap: i32) -> i32` | v4–v7 |
| `get_entity_pos` | `(entity_id: i32, partial_tick: f32, out_ptr: i32) -> i32` | v4–v7 |
| `get_entity_rot` | `(entity_id: i32, partial_tick: f32, out_ptr: i32) -> i32` | v4–v7 |
| `get_entity_team_color` | `(entity_id: i32) -> i32` | v4–v7 |
| `get_entity_team_name` | `(entity_id: i32, out_ptr: i32, cap: i32) -> i32` | v4–v7 |
| `get_entity_type` | `(entity_id: i32, out_ptr: i32, out_cap: i32) -> i32` | v4–v7 |
| `get_entity_uuid` | `(entity_id: i32, out_ptr: i32) -> i32` | v4–v7 |
| `get_entity_vel` | `(entity_id: i32, out_ptr: i32) -> i32` | v4–v7 |
| `get_held_food_info` | `(hand: i32, out_ptr: i32) -> i32` | v4–v7 |
| `get_held_item_count` | `() -> i32` | v8 |
| `get_held_item_name` | `(out_ptr: i32, out_max: i32) -> i32` | v8 |
| `get_nearby_entity_count` | `() -> i32` | v4–v7 |
| `get_nearby_entity_ids` | `(radius: f32, filter_mask: i32, out_ptr: i32, max_count: i32) -> i32` | v4–v7 |
| `get_nearby_player_ids` | `(radius: f32, out_ptr: i32, max_count: i32) -> i32` | v4–v7 |
| `get_nearest_entity` | `(out_p: i32) -> i32` | v4–v7 |
| `get_player_absorption` | `() -> f32` | v4–v7 |
| `get_player_air` | `() -> i32` | v4–v7 |
| `get_player_armor` | `() -> i32` | v4–v7 |
| `get_player_exhaustion` | `() -> f32` | v4–v7 |
| `get_player_flags` | `() -> i32` | v4–v7 |
| `get_player_gamemode` | `() -> i32` | v4–v7 |
| `get_player_health` | `(out_hp: i32, out_max: i32) -> ()` | v4–v7 |
| `get_player_health_f32` | `() -> f32` | v4–v7 |
| `get_player_hunger` | `() -> i32` | v4–v7 |
| `get_player_max_health` | `() -> f32` | v4–v7 |
| `get_player_pos` | `(out_xyz: i32) -> ()` | v4–v7 |
| `get_player_rot` | `(out_rot: i32) -> ()` | v4–v7 |
| `get_player_saturation` | `() -> f32` | v4–v7 |
| `get_player_status_mask` | `() -> i32` | v4–v7 |
| `get_player_vel` | `(out_xyz: i32) -> ()` | v4–v7 |
| `get_player_xp_level` | `() -> i32` | v4–v7 |
| `get_player_xp_progress` | `() -> f32` | v4–v7 |
| `get_targeted_entity_health` | `() -> f32` | v4–v7 |
| `get_targeted_entity_id` | `() -> i32` | v4–v7 |
| `get_targeted_entity_custom_name` | `(out_ptr: i32, out_max: i32) -> i32` | v8 |
| `get_targeted_entity_max_health` | `() -> f32` | v8 |
| `get_targeted_entity_name` | `(out_ptr: i32, out_max: i32) -> i32` | v4–v7 |
| `has_entity_nametag` | `(entity_id: i32) -> i32` | v4–v7 |
| `is_burning` | `() -> i32` | v4–v7 |
| `is_entity_player` | `(entity_id: i32) -> i32` | v4–v7 |
| `is_gliding` | `() -> i32` | v4–v7 |
| `is_local_player` | `(entity_id: i32) -> i32` | v4–v7 |
| `is_mounted_with_health` | `() -> i32` | v4–v7 |
| `is_player_in_water` | `() -> i32` | v4–v7 |
| `is_player_on_ground` | `() -> i32` | v4–v7 |
| `is_player_sneaking` | `() -> i32` | v4–v7 |
| `is_player_sprinting` | `() -> i32` | v4–v7 |
| `is_sneaking` | `() -> i32` | v4–v7 |
| `is_sprinting` | `() -> i32` | v4–v7 |
| `is_swimming` | `() -> i32` | v4–v7 |
| `register_custom_entity` | `(id_p: i32, id_l: i32, prop_p: i32, prop_l: i32) -> i32` | v4–v7 |
| `register_status_effect` | `(id_p: i32, id_l: i32, category: i32, color_rgb: i32) -> i32` | v4–v7 |
| `set_entity_attribute` | `(entity_id: i32, attr_ptr: i32, al: i32, value: f64) -> i32` | v4–v7 |
| `set_player_angles` | `(yaw: f32, pitch: f32) -> ()` | v4–v7 |
| `spawn_entity` | `(t_p: i32, t_l: i32, x: f64, y: f64, z: f64) -> i32` | v4–v7 |
| `swing_arm` | `() -> ()` | v4–v7 |

### Registries, Items, Recipes, Loot, Worldgen & Tags (51)

| Function | Signature | API |
| :--- | :--- | :---: |
| `add_biome_feature` | `(selector_json: i32, sl: i32, deco_step: i32, feature_id: i32, fl: i32) -> i32` | v4–v7 |
| `add_biome_spawn` | `(selector_json: i32, sl: i32, spawn_json: i32, spl: i32) -> i32` | v4–v7 |
| `add_item_to_creative_tab` | `(tab_ptr: i32, tab_len: i32, item_ptr: i32, item_len: i32) -> i32` | v4–v7 |
| `add_item_to_creative_tab_relative` | `(tab_ptr: i32, tl: i32, anchor_item: i32, al: i32, position: i32, item_ptr: i32, il: i32) -> i32` | v4–v7 |
| `fire_advancement_trigger` | `(player_id: i32, id_ptr: i32, il: i32, payload_json: i32, pl: i32) -> i32` | v4–v7 |
| `get_custom_block_count` | `() -> i32` | v4–v7 |
| `get_custom_item_count` | `() -> i32` | v4–v7 |
| `get_data_map_json` | `(reg_ptr: i32, rl: i32, map_id: i32, ml: i32, entry_id: i32, el: i32, out_ptr: i32, cap: i32) -> i32` | v4–v7 |
| `get_gamerule_int` | `(id_ptr: i32, il: i32) -> i32` | v4–v7 |
| `get_registry_entry_json` | `(reg_ptr: i32, rl: i32, id_ptr: i32, il: i32, out_ptr: i32, cap: i32) -> i32` | v4–v7 |
| `get_registry_id_at` | `(reg_ptr: i32, rl: i32, index: i32, out_ptr: i32, cap: i32) -> i32` | v4–v7 |
| `get_registry_size` | `(reg_ptr: i32, rl: i32) -> i32` | v4–v7 |
| `is_in_tag` | `(reg_ptr: i32, rl: i32, tag_ptr: i32, tl: i32, entry_id: i32, el: i32) -> i32` | v4–v7 |
| `loot_add_drop` | `(item_json_ptr: i32, jl: i32) -> i32` | v4–v7 |
| `modify_dimension_attributes` | `(dim_ptr: i32, dl: i32, attrs_json: i32, al: i32) -> i32` | v4–v7 |
| `query_tag_contains` | `(r_p: i32, r_l: i32, t_p: i32, t_l: i32, e_p: i32, e_l: i32) -> i32` | v4–v7 |
| `read_resource_asset` | `(p_ptr: i32, p_len: i32, o_ptr: i32, o_cap: i32) -> i32` | v4–v7 |
| `register_advancement_trigger` | `(id_ptr: i32, il: i32) -> i32` | v4–v7 |
| `register_armor_material` | `(id_ptr: i32, il: i32, spec_json: i32, sl: i32) -> i32` | v4–v7 |
| `register_biome_modifier` | `(id_p: i32, id_l: i32, j_p: i32, j_l: i32) -> i32` | v4–v7 |
| `register_creative_tab` | `(id_ptr: i32, id_len: i32, t_ptr: i32, t_len: i32, ic_ptr: i32, ic_len: i32) -> i32` | v4–v7 |
| `register_custom_dimension` | `(id_ptr: i32, il: i32, dim_json_ptr: i32, jl: i32) -> i32` | v4–v7 |
| `register_custom_ingredient` | `(id_ptr: i32, il: i32) -> i32` | v4–v7 |
| `register_custom_item` | `(id_ptr: i32, id_len: i32, max_stack: i32) -> i32` | v4–v7 |
| `register_custom_registry` | `(id_p: i32, id_l: i32, _sync: i32) -> i32` | v4–v7 |
| `register_data_component_type` | `(id_ptr: i32, id_len: i32, def_ptr: i32, def_len: i32) -> i32` | v4–v7 |
| `register_data_map` | `(reg_ptr: i32, rl: i32, map_id: i32, ml: i32, json_ptr: i32, jl: i32) -> i32` | v4–v7 |
| `register_data_map_json` | `(r_p: i32, r_l: i32, m_p: i32, m_l: i32, j_p: i32, j_l: i32) -> i32` | v4–v7 |
| `register_data_pack_json` | `(p_ptr: i32, p_len: i32, j_ptr: i32, j_len: i32) -> i32` | v4–v7 |
| `register_dynamic_registry` | `(id_ptr: i32, il: i32, schema_json: i32, sl: i32) -> i32` | v4–v7 |
| `register_enchantment_effect_component` | `(id_ptr: i32, il: i32, context_set: i32) -> i32` | v4–v7 |
| `register_event_handler` | `(event_id: i32, priority: i32, _p_ptr: i32, _p_len: i32) -> i32` | v4–v7 |
| `register_event_handler_ex` | `(event_id: i32, priority: i32, receive_cancelled: i32, p_ptr: i32, p_len: i32) -> i32` | v4–v7 |
| `register_event_listener` | `(event_mask: i32) -> ()` | v4–v7 |
| `register_gamerule` | `(id_ptr: i32, il: i32, kind: i32, default_val: i32) -> i32` | v4–v7 |
| `register_loot_modifier` | `(id_p: i32, id_l: i32, pat_p: i32, pat_l: i32, j_p: i32, j_l: i32) -> i32` | v4–v7 |
| `register_loot_table_json` | `(id_ptr: i32, id_len: i32, j_ptr: i32, j_len: i32) -> i32` | v4–v7 |
| `register_poi_type` | `(id_ptr: i32, il: i32, spec_json: i32, sl: i32) -> i32` | v4–v7 |
| `register_recipe_json` | `(id_ptr: i32, id_len: i32, j_ptr: i32, j_len: i32) -> i32` | v4–v7 |
| `register_recipe_type` | `(id_ptr: i32, il: i32) -> i32` | v4–v7 |
| `register_resource_asset` | `(p_ptr: i32, p_len: i32, b_ptr: i32, b_len: i32) -> i32` | v4–v7 |
| `register_resource_condition` | `(id_ptr: i32, il: i32) -> i32` | v4–v7 |
| `register_tag_json` | `(r_ptr: i32, r_len: i32, id_ptr: i32, id_len: i32, j_ptr: i32, j_len: i32) -> i32` | v4–v7 |
| `register_tool_tier` | `(id_ptr: i32, il: i32, spec_json: i32, sl: i32) -> i32` | v4–v7 |
| `register_villager_profession` | `(id_ptr: i32, il: i32, spec_json: i32, sl: i32) -> i32` | v4–v7 |
| `register_villager_trade` | `(prof_ptr: i32, pl: i32, level: i32, trade_json: i32, tl: i32) -> i32` | v4–v7 |
| `registry_get` | `(r_p: i32, r_l: i32, e_p: i32, e_l: i32, out_p: i32, out_c: i32) -> i32` | v4–v7 |
| `registry_put` | `(r_p: i32, r_l: i32, e_p: i32, e_l: i32, j_p: i32, j_l: i32) -> i32` | v4–v7 |
| `reload_dynamic_registries` | `() -> i32` | v4–v7 |
| `remove_biome_feature` | `(selector_json: i32, sl: i32, deco_step: i32, feature_id: i32, fl: i32) -> i32` | v4–v7 |
| `set_gamerule_int` | `(id_ptr: i32, il: i32, val: i32) -> i32` | v4–v7 |

### Attachments & Saved Data (11)

| Function | Signature | API |
| :--- | :--- | :---: |
| `attachment_get` | `(k_p: i32, k_l: i32, out_p: i32, max_l: i32) -> i32` | v4–v7 |
| `attachment_set` | `(k_p: i32, k_l: i32, v_p: i32, v_l: i32) -> ()` | v4–v7 |
| `chunk_attachment_get` | `(cx: i32, cz: i32, key: i32, kl: i32, out: i32, cap: i32) -> i32` | v4–v7 |
| `chunk_attachment_set` | `(cx: i32, cz: i32, key: i32, kl: i32, val: i32, vl: i32) -> i32` | v4–v7 |
| `entity_attachment_get` | `(entity_id: i32, key: i32, kl: i32, out: i32, cap: i32) -> i32` | v4–v7 |
| `entity_attachment_set` | `(entity_id: i32, key: i32, kl: i32, val: i32, vl: i32, flags: i32) -> i32` | v4–v7 |
| `register_attachment_type` | `(id_p: i32, id_l: i32, _target: i32, _flags: i32) -> i32` | v4–v7 |
| `saved_data_get` | `(scope: i32, id: i32, il: i32, out: i32, cap: i32) -> i32` | v4–v7 |
| `saved_data_set` | `(scope: i32, id: i32, il: i32, val: i32, vl: i32) -> i32` | v4–v7 |
| `scoped_attachment_get` | `(kind: i32, target_id: i64, k_p: i32, k_l: i32, out_p: i32, out_c: i32) -> i32` | v4–v7 |
| `scoped_attachment_set` | `(kind: i32, target_id: i64, k_p: i32, k_l: i32, v_p: i32, v_l: i32) -> i32` | v4–v7 |

### Networking & Custom Payloads (9)

| Function | Signature | API |
| :--- | :--- | :---: |
| `is_payload_channel_registered` | `(c_ptr: i32, c_len: i32) -> i32` | v4–v7 |
| `register_config_channel` | `(ch_ptr: i32, cl: i32, required: i32, min_ver: i32) -> i32` | v4–v7 |
| `register_payload_channel` | `(c_ptr: i32, c_len: i32, dir: i32) -> i32` | v4–v7 |
| `send_custom_payload` | `(ch_ptr: i32, ch_len: i32, data_ptr: i32, data_len: i32) -> i32` | v4–v7 |
| `send_payload_near` | `(_x: f64, _y: f64, _z: f64, _r: f64, c_p: i32, c_l: i32, d_p: i32, d_l: i32) -> i32` | v4–v7 |
| `send_payload_to_all` | `(c_p: i32, c_l: i32, d_p: i32, d_l: i32) -> i32` | v4–v7 |
| `send_payload_to_player` | `(_pid: i32, c_p: i32, c_l: i32, d_p: i32, d_l: i32) -> i32` | v4–v7 |
| `send_payload_to_tracking` | `(entity_id: i32, ch_ptr: i32, cl: i32, data: i32, dl: i32) -> i32` | v4–v7 |
| `send_payload_tracking_chunk` | `(_cx: i32, _cz: i32, c_p: i32, c_l: i32, d_p: i32, d_l: i32) -> i32` | v4–v7 |

### Multiplayer, Scoreboards, Chat & Commands (15)

| Function | Signature | API |
| :--- | :--- | :---: |
| `chat_local` | `(ptr: i32, len: i32) -> ()` | v4–v7 |
| `command_add_suggestion` | `(ptr: i32, len: i32) -> ()` | v4–v7 |
| `get_scoreboard_objective_name` | `(slot: i32, out_ptr: i32, cap: i32) -> i32` | v4–v7 |
| `get_scoreboard_score` | `(entity_id: i32, slot: i32, out_score: i32) -> i32` | v4–v7 |
| `get_server_address` | `(out_ptr: i32, max_len: i32) -> i32` | v4–v7 |
| `get_tab_player_count` | `() -> i32` | v4–v7 |
| `get_tab_player_info_json` | `(index: i32, out_ptr: i32, cap: i32) -> i32` | v4–v7 |
| `has_scoreboard_slot` | `(slot: i32) -> i32` | v4–v7 |
| `is_multiplayer` | `() -> i32` | v4–v7 |
| `register_client_command` | `(ptr: i32, len: i32) -> i32` | v4–v7 |
| `register_command_schema` | `(side: i32, j_p: i32, j_l: i32) -> i32` | v4–v7 |
| `register_command_tree` | `(side: i32, tree_json: i32, jl: i32) -> i32` | v4–v7 |
| `send_chat` | `(ptr: i32, len: i32) -> ()` | v4–v7 |
| `show_actionbar` | `(ptr: i32, len: i32) -> ()` | v4–v7 |
| `show_title` | `(title_ptr: i32, tl: i32, sub_ptr: i32, sl: i32, fade_in: i32, stay: i32, fade_out: i32) -> ()` | v4–v7 |

### Audio & Sound (7)

| Function | Signature | API |
| :--- | :--- | :---: |
| `play_sound` | `(ptr: i32, len: i32, vol: f32, pitch: f32) -> ()` | v4–v7 |
| `play_sound_instance` | `(spec_json: i32, sl: i32) -> i32` | v4–v7 |
| `play_sound_local` | `(ptr: i32, len: i32, vol: f32, pitch: f32) -> ()` | v4–v7 |
| `play_world_sound` | `(n_p: i32, n_l: i32, x: f64, y: f64, z: f64, vol: f32, pitch: f32) -> i32` | v4–v7 |
| `register_sound_event` | `(id_p: i32, id_l: i32) -> i32` | v4–v7 |
| `stop_all_sounds` | `() -> ()` | v4–v7 |
| `stop_sound_instance` | `(handle: i32) -> ()` | v4–v7 |

## Part 2 — `dmod_*` Guest Exports (Callbacks)

Export any of the following functions from your WebAssembly module (`#[no_mangle] pub extern "C" fn ...`), or declare custom exported symbols under `entrypoints` in `dmod.json`:

- `dmod_alloc`
- `dmod_be_interact`
- `dmod_be_tick`
- `dmod_camera`
- `dmod_client_init`
- `dmod_container_drag`
- `dmod_container_scroll`
- `dmod_container_tick`
- `dmod_custom_entity_tick`
- `dmod_free`
- `dmod_gametest_run`
- `dmod_get_block_redstone_power`
- `dmod_hud`
- `dmod_hud_layer`
- `dmod_init`
- `dmod_input`
- `dmod_match_custom_ingredient`
- `dmod_modify_fov`
- `dmod_on_advancement_grant`
- `dmod_on_allow_elytra_flight`
- `dmod_on_allow_sleep`
- `dmod_on_anvil_update`
- `dmod_on_attack_block`
- `dmod_on_attack_entity`
- `dmod_on_be_render`
- `dmod_on_block_break`
- `dmod_on_block_changed`
- `dmod_on_block_entity_tick`
- `dmod_on_block_neighbor_changed`
- `dmod_on_block_place`
- `dmod_on_block_random_tick`
- `dmod_on_char_typed`
- `dmod_on_chat_receive`
- `dmod_on_chat_send`
- `dmod_on_chunk_load`
- `dmod_on_chunk_unload`
- `dmod_on_client_command`
- `dmod_on_command_suggest`
- `dmod_on_config_changed`
- `dmod_on_custom_menu_click`
- `dmod_on_custom_payload`
- `dmod_on_datapack_reload`
- `dmod_on_debug_lines`
- `dmod_on_dimension_change`
- `dmod_on_entity_damage`
- `dmod_on_entity_death`
- `dmod_on_entity_despawn`
- `dmod_on_entity_heal`
- `dmod_on_entity_render`
- `dmod_on_entity_spawn`
- `dmod_on_fluid_changed`
- `dmod_on_imc_message`
- `dmod_on_interact_entity`
- `dmod_on_item_damage`
- `dmod_on_item_finish_use`
- `dmod_on_item_inventory_tick`
- `dmod_on_item_tooltip`
- `dmod_on_item_tooltip_v2`
- `dmod_on_keybind`
- `dmod_on_load_complete`
- `dmod_on_loot_table_roll`
- `dmod_on_pick_block`
- `dmod_on_player_respawn`
- `dmod_on_resource_reload`
- `dmod_on_screen_button`
- `dmod_on_screen_click`
- `dmod_on_screen_init`
- `dmod_on_screen_render`
- `dmod_on_screen_scroll`
- `dmod_on_server_start`
- `dmod_on_server_started`
- `dmod_on_server_starting`
- `dmod_on_server_stop`
- `dmod_on_server_stopping`
- `dmod_on_setting_button`
- `dmod_on_setting_change_f32`
- `dmod_on_setting_change_i32`
- `dmod_on_setting_change_str`
- `dmod_on_setting_click`
- `dmod_on_settings_reload`
- `dmod_on_shutdown`
- `dmod_on_tags_loaded`
- `dmod_on_title_receive`
- `dmod_on_tooltip_draw`
- `dmod_on_tooltip_size`
- `dmod_on_use_block_empty`
- `dmod_on_use_item`
- `dmod_on_world_join`
- `dmod_on_world_leave`
- `dmod_pre_hud`
- `dmod_pre_launch`
- `dmod_server_tick`
- `dmod_settings_click`
- `dmod_tick`
- `dmod_world_render`
