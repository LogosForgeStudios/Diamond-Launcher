pub const API_VERSION_STR: &str = "1.0.1.00";
pub const CURRENT_API_VERSION_STR: &str = "1.0.1.00";
pub const CURRENT_API_VERSION_CODE: u32 = 100101;

#[allow(dead_code)]
#[link(wasm_import_module = "diamond")]
extern "C" {
    fn log(ptr: *const u8, len: i32);
    fn get_api_version() -> i32;
    fn get_fps() -> i32;
    fn get_time_ms() -> i64;
    fn get_window_size(out_w: *mut i32, out_h: *mut i32);
    fn is_in_world() -> i32;
    fn get_screen_id() -> i32;
    fn get_world_time() -> i64;
    fn get_player_flags() -> i32;
    fn get_player_health(out_hp: *mut f32, out_max: *mut f32);
    fn get_player_pos(out_xyz: *mut f64);
    fn get_player_vel(out_xyz: *mut f64);
    fn get_player_rot(out_rot: *mut f32);
    fn get_mouse_delta(out_xy: *mut f32);
    fn is_key_down(key: i32) -> i32;
    fn set_camera_pose(yaw: f32, pitch: f32, roll: f32);
    fn set_fov_scale(scale: f32);
    fn hud_rect(x: f32, y: f32, w: f32, h: f32, argb: i32);
    fn hud_text(x: f32, y: f32, ptr: *const u8, len: i32, argb: i32, scale: f32);
    fn chat_local(ptr: *const u8, len: i32);
    fn register_setting_button(id_ptr: *const u8, id_len: i32, label_ptr: *const u8, label_len: i32) -> i32;
    fn update_setting_button(btn_id: i32, label_ptr: *const u8, label_len: i32);
    fn set_motion_blur(enabled: i32, strength: f32);

    fn set_fog_density(density: f32);
    fn set_fog_color(r: f32, g: f32, b: f32, a: f32);
    fn set_sky_color(r: f32, g: f32, b: f32);
    fn clear_sky_color();
    fn set_vignette(r: f32, g: f32, b: f32, strength: f32);
    fn set_gamma(gamma: f32);
    fn set_saturation(saturation: f32);
    fn set_grayscale(enabled: i32);
    fn set_fullbright(enabled: i32);
    fn get_camera_pos(out_xyz: *mut f64);
    fn get_camera_rot(out_rot: *mut f32);
    fn set_camera_pos_offset(x: f32, y: f32, z: f32);
    fn get_player_hunger() -> i32;
    fn get_player_air() -> i32;
    fn get_player_gamemode() -> i32;
    fn get_selected_slot() -> i32;
    fn get_dimension() -> i32;
    fn get_light_level(x: i32, y: i32, z: i32) -> i32;
    fn is_sneaking() -> i32;
    fn is_sprinting() -> i32;
    fn is_swimming() -> i32;
    fn is_gliding() -> i32;
    fn is_burning() -> i32;
    fn is_mouse_button_down(button: i32) -> i32;
    fn hud_line(x1: f32, y1: f32, x2: f32, y2: f32, width: f32, argb: i32);
    fn hud_circle(cx: f32, cy: f32, radius: f32, argb: i32);
    fn hud_texture(id_ptr: *const u8, id_len: i32, x: f32, y: f32, w: f32, h: f32, u1: f32, v1: f32, u2: f32, v2: f32);
    fn hud_sprite(id_ptr: *const u8, id_len: i32, x: f32, y: f32, w: f32, h: f32, u1: f32, v1: f32, u2: f32, v2: f32, argb: i32);
    fn get_player_saturation() -> f32;
    fn get_player_exhaustion() -> f32;
    fn get_player_absorption() -> f32;
    fn get_tick_count() -> i64;
    fn is_hardcore() -> i32;
    fn get_player_status_mask() -> i32;
    fn get_player_armor() -> i32;
    fn get_player_xp_level() -> i32;
    fn get_player_xp_progress() -> f32;
    fn is_mounted_with_health() -> i32;
    fn get_held_food_info(hand: i32, out_ptr: *mut i32) -> i32;
    fn get_slot_food_info(slot: i32, out_ptr: *mut i32) -> i32;
    fn add_debug_line(ptr: *const u8, len: i32);
    fn draw_world_line(x1: f32, y1: f32, z1: f32, x2: f32, y2: f32, z2: f32, argb: i32);
    fn draw_world_box(min_x: f32, min_y: f32, min_z: f32, max_x: f32, max_y: f32, max_z: f32, argb: i32);
    fn play_sound(id_ptr: *const u8, id_len: i32, volume: f32, pitch: f32);
    fn stop_all_sounds();
    fn kv_get(key_ptr: *const u8, key_len: i32, out_ptr: *mut u8, out_max: i32) -> i32;
    fn kv_set(key_ptr: *const u8, key_len: i32, val_ptr: *const u8, val_len: i32);
    fn set_particle_density(density: f32);
    fn set_render_distance(distance: i32);
    fn set_culling_flags(flags: i32);
    fn set_fps_limit(limit: i32);
    fn set_post_shader_enabled(enabled: i32);
    fn set_post_shader_strength(strength: f32);
    fn set_dynamic_shadows(enabled: i32);
    fn set_vhs_fisheye(enabled: i32, strength: f32);
    fn set_post_affect_ui(enabled: i32);
    fn set_window_aspect(aspect_milli: i32, stretch: i32);
    fn is_multiplayer() -> i32;

    // DiamondAPI v4 Container & Inventory Functions (Forge AbstractContainerScreen / MouseTweaks parity)
    fn get_open_container_type() -> i32;
    fn get_container_slot_count() -> i32;
    fn get_hovered_slot() -> i32;
    fn get_cursor_x() -> f32;
    fn get_cursor_y() -> f32;
    fn is_shift_down() -> i32;
    fn is_ctrl_down() -> i32;
    fn is_alt_down() -> i32;
    fn get_slot_id_at_index(idx: i32) -> i32;
    fn get_slot_item_id(slot: i32) -> i32;
    fn get_slot_item_count(slot: i32) -> i32;
    fn get_slot_max_stack(slot: i32) -> i32;
    fn get_slot_item_name(slot: i32, out_ptr: *mut u8, out_max: i32) -> i32;
    fn is_slot_crafting_output(slot: i32) -> i32;
    fn is_slot_player_inventory(slot: i32) -> i32;
    fn get_carried_item_id() -> i32;
    fn get_carried_item_count() -> i32;
    fn get_carried_max_stack() -> i32;
    fn get_carried_item_name(out_ptr: *mut u8, out_max: i32) -> i32;
    fn are_slots_compatible(slot_a: i32, slot_b: i32) -> i32;
    fn container_click(slot: i32, button: i32, action_type: i32) -> i32;
    fn container_put_one(slot: i32) -> i32;
    fn container_quick_move(slot: i32) -> i32;
    fn container_sort() -> i32;
    fn set_mouse_tweaks_config(rmb: i32, lmb_item: i32, lmb_shift: i32, wheel: i32);

    // DiamondAPI v4 World, Block Raycast, Entity & Player Control Functions
    fn raycast_block(max_dist: f32, out_ptr: *mut i32) -> i32;
    fn get_targeted_block_x() -> i32;
    fn get_targeted_block_y() -> i32;
    fn get_targeted_block_z() -> i32;
    fn get_targeted_block_id() -> i32;
    fn get_targeted_block_face() -> i32;
    fn get_targeted_block_name(out_ptr: *mut u8, out_max: i32) -> i32;
    fn get_targeted_entity_id() -> i32;
    fn get_targeted_entity_health() -> f32;
    fn get_targeted_entity_name(out_ptr: *mut u8, out_max: i32) -> i32;
    fn get_targeted_block_state(out_ptr: *mut u8, out_max: i32) -> i32;
    fn get_targeted_entity_max_health() -> f32;
    fn get_targeted_entity_custom_name(out_ptr: *mut u8, out_max: i32) -> i32;
    fn get_targeted_fluid_x() -> i32;
    fn get_targeted_fluid_y() -> i32;
    fn get_targeted_fluid_z() -> i32;
    fn get_targeted_fluid_name(out_ptr: *mut u8, out_max: i32) -> i32;
    fn get_targeted_fluid_state(out_ptr: *mut u8, out_max: i32) -> i32;
    fn get_held_item_name(out_ptr: *mut u8, out_max: i32) -> i32;
    fn get_held_item_count() -> i32;
    fn get_offhand_item_name(out_ptr: *mut u8, out_max: i32) -> i32;
    fn get_offhand_item_count() -> i32;
    fn is_attack_held() -> i32;
    fn is_use_held() -> i32;
    fn is_using_item() -> i32;
    fn get_use_item_ticks() -> i32;
    fn get_use_item_remaining_ticks() -> i32;
    fn get_used_hand() -> i32;
    fn is_blocking() -> i32;
    fn get_swing_progress(hand: i32) -> f32;
    fn get_attack_strength() -> f32;
    fn is_crossbow_charged(hand: i32) -> i32;
    fn is_fishing_rod_cast() -> i32;
    fn is_main_hand_left() -> i32;
    fn set_hand_pose(hand: i32, dx: f32, dy: f32, dz: f32, rx: f32, ry: f32, rz: f32, scale: f32);
    fn set_arm_pose(hand: i32, dx: f32, dy: f32, dz: f32, rx: f32, ry: f32, rz: f32, scale: f32);
    fn set_item_pose(hand: i32, dx: f32, dy: f32, dz: f32, rx: f32, ry: f32, rz: f32, scale: f32);
    fn set_hand_override(hand: i32, flags: i32);
    fn reset_hand_pose(hand: i32);
    fn hud_item(x: f32, y: f32, scale: f32, id_ptr: *const u8, id_len: i32, count: i32);
    fn screen_register_menu_entry(
        screen_ptr: *const u8,
        screen_len: i32,
        id_ptr: *const u8,
        id_len: i32,
        label_ptr: *const u8,
        label_len: i32,
        cb_ptr: *const u8,
        cb_len: i32,
    ) -> i32;
    fn get_sky_light_level() -> i32;
    fn get_block_light_level() -> i32;
    fn get_biome_name(out_ptr: *mut u8, out_max: i32) -> i32;
    fn set_player_angles(yaw: f32, pitch: f32);
    fn add_player_velocity(vx: f32, vy: f32, vz: f32);
    fn set_selected_slot(slot: i32);
    fn swing_arm();
    fn send_chat(ptr: *const u8, len: i32);
    fn register_event_listener(event_mask: i32);
    fn register_custom_block(id_ptr: *const u8, id_len: i32, hardness: f32, light_emission: i32) -> i32;
    fn register_custom_item(id_ptr: *const u8, id_len: i32, max_stack: i32) -> i32;
    fn send_custom_payload(channel_ptr: *const u8, channel_len: i32, data_ptr: *const u8, data_len: i32) -> i32;
    fn get_loaded_mod_count() -> i32;
    fn is_mod_loaded(id_ptr: *const u8, id_len: i32) -> i32;

    // DiamondAPI 1.0.1.00 Runtime, Instance, Deep Freeze & Config Extensions
    fn get_api_version_str(out_ptr: *mut u8, out_cap: i32) -> i32;
    fn get_minecraft_version(out_ptr: *mut u8, out_cap: i32) -> i32;
    fn get_launcher_version(out_ptr: *mut u8, out_cap: i32) -> i32;
    fn get_active_instance_name(out_ptr: *mut u8, out_cap: i32) -> i32;
    fn get_device_ram_mb() -> i32;
    fn get_api_capabilities_mask() -> i64;
    fn get_player_freeze_ticks() -> i32;
    fn set_player_freeze_ticks(ticks: i32);
    fn is_player_frozen() -> i32;
    fn get_player_fire_ticks() -> i32;
    fn get_player_fall_distance() -> f32;
    fn is_player_on_ground() -> i32;
    fn is_player_sneaking() -> i32;
    fn is_player_sprinting() -> i32;
    fn is_player_in_water() -> i32;
    fn get_biome_temperature() -> f32;
    fn get_dimension_min_y() -> i32;
    fn get_dimension_height() -> i32;
    fn get_render_distance() -> i32;
    fn get_simulation_distance() -> i32;
    fn config_get_str(key_ptr: *const u8, key_len: i32, out_ptr: *mut u8, out_cap: i32) -> i32;
    fn config_set_str(key_ptr: *const u8, key_len: i32, val_ptr: *const u8, val_len: i32) -> i32;
    fn show_actionbar(ptr: *const u8, len: i32);
    fn show_title(title_ptr: *const u8, title_len: i32, sub_ptr: *const u8, sub_len: i32, fade_in: i32, stay: i32, fade_out: i32);
    fn dmod_read_self_asset(path_ptr: *const u8, path_len: i32, out_ptr: *mut u8, out_cap: i32) -> i32;
    fn dmod_list_self_assets(out_ptr: *mut u8, out_cap: i32) -> i32;
}

#[derive(Clone, Copy, Debug)]
pub struct PlayerFlags {
    pub on_ground: bool,
    pub sprinting: bool,
    pub sneaking: bool,
    pub swimming: bool,
    pub flying: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct BlockHit {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub face: i32,
    pub state_id: i32,
}

pub struct Diamond;

impl Diamond {
    pub fn log(msg: &str) {
        unsafe { log(msg.as_ptr(), msg.len() as i32) }
    }
    pub fn api_version() -> i32 {
        unsafe { get_api_version() }
    }
    pub fn fps() -> i32 {
        unsafe { get_fps() }
    }
    pub fn time_ms() -> i64 {
        unsafe { get_time_ms() }
    }
    pub fn window_size() -> (i32, i32) {
        let (mut w, mut h) = (0, 0);
        unsafe { get_window_size(&mut w, &mut h) };
        (w, h)
    }
    pub fn is_in_world() -> bool {
        unsafe { is_in_world() != 0 }
    }
    pub fn screen_id() -> i32 {
        unsafe { get_screen_id() }
    }
    pub fn world_time() -> i64 {
        unsafe { get_world_time() }
    }
    pub fn light_level(x: i32, y: i32, z: i32) -> i32 {
        unsafe { get_light_level(x, y, z) }
    }
    pub fn sky_light_level() -> i32 {
        unsafe { get_sky_light_level() }
    }
    pub fn block_light_level() -> i32 {
        unsafe { get_block_light_level() }
    }
    pub fn player_flags() -> PlayerFlags {
        let raw = unsafe { get_player_flags() };
        PlayerFlags {
            on_ground: (raw & 1) != 0,
            sprinting: (raw & 2) != 0,
            sneaking: (raw & 4) != 0,
            swimming: (raw & 8) != 0,
            flying: (raw & 16) != 0,
        }
    }
    pub fn player_health() -> (f32, f32) {
        let (mut hp, mut max) = (0.0, 0.0);
        unsafe { get_player_health(&mut hp, &mut max) };
        (hp, max)
    }
    pub fn player_pos() -> [f64; 3] {
        let mut pos = [0.0f64; 3];
        unsafe { get_player_pos(pos.as_mut_ptr()) };
        pos
    }
    pub fn player_vel() -> [f64; 3] {
        let mut vel = [0.0f64; 3];
        unsafe { get_player_vel(vel.as_mut_ptr()) };
        vel
    }
    pub fn player_rot() -> [f32; 2] {
        let mut rot = [0.0f32; 2];
        unsafe { get_player_rot(rot.as_mut_ptr()) };
        rot
    }
    pub fn mouse_delta() -> [f32; 2] {
        let mut d = [0.0f32; 2];
        unsafe { get_mouse_delta(d.as_mut_ptr()) };
        d
    }
    pub fn is_key_down(key: i32) -> bool {
        unsafe { is_key_down(key) != 0 }
    }
    pub fn set_camera_pose(yaw: f32, pitch: f32, roll: f32) {
        unsafe { set_camera_pose(yaw, pitch, roll) }
    }
    pub fn set_camera_pos_offset(x: f32, y: f32, z: f32) {
        unsafe { set_camera_pos_offset(x, y, z) }
    }
    pub fn set_fov_scale(scale: f32) {
        unsafe { set_fov_scale(scale) }
    }
    pub fn hud_rect(x: f32, y: f32, w: f32, h: f32, argb: u32) {
        unsafe { hud_rect(x, y, w, h, argb as i32) }
    }
    pub fn hud_text(x: f32, y: f32, text: &str, argb: u32, scale: f32) {
        unsafe { hud_text(x, y, text.as_ptr(), text.len() as i32, argb as i32, scale) }
    }
    pub fn hud_line(x1: f32, y1: f32, x2: f32, y2: f32, width: f32, argb: u32) {
        unsafe { hud_line(x1, y1, x2, y2, width, argb as i32) }
    }
    pub fn hud_circle(cx: f32, cy: f32, radius: f32, argb: u32) {
        unsafe { hud_circle(cx, cy, radius, argb as i32) }
    }
    pub fn hud_sprite(name: &str, x: f32, y: f32, w: f32, h: f32, u1: f32, v1: f32, u2: f32, v2: f32, argb: u32) {
        unsafe { hud_sprite(name.as_ptr(), name.len() as i32, x, y, w, h, u1, v1, u2, v2, argb as i32) }
    }
    pub fn player_saturation() -> f32 {
        unsafe { get_player_saturation() }
    }
    pub fn player_exhaustion() -> f32 {
        unsafe { get_player_exhaustion() }
    }
    pub fn player_absorption() -> f32 {
        unsafe { get_player_absorption() }
    }
    pub fn tick_count() -> i64 {
        unsafe { get_tick_count() }
    }
    pub fn is_hardcore() -> bool {
        unsafe { is_hardcore() != 0 }
    }
    pub fn player_status_mask() -> i32 {
        unsafe { get_player_status_mask() }
    }
    pub fn player_armor() -> i32 {
        unsafe { get_player_armor() }
    }
    pub fn player_xp_level() -> i32 {
        unsafe { get_player_xp_level() }
    }
    pub fn player_xp_progress() -> f32 {
        unsafe { get_player_xp_progress() }
    }
    pub fn is_mounted_with_health() -> bool {
        unsafe { is_mounted_with_health() != 0 }
    }
    pub fn held_food_info(hand: i32) -> Option<(u32, f32, bool, bool, f32)> {
        let mut out = [0i32; 6];
        let ok = unsafe { get_held_food_info(hand, out.as_mut_ptr()) };
        if ok != 0 {
            Some((
                out[1] as u32,
                f32::from_bits(out[2] as u32),
                out[3] != 0,
                out[4] != 0,
                f32::from_bits(out[5] as u32),
            ))
        } else {
            None
        }
    }
    pub fn slot_food_info(slot: i32) -> Option<(u32, f32, bool, bool, f32)> {
        let mut out = [0i32; 6];
        let ok = unsafe { get_slot_food_info(slot, out.as_mut_ptr()) };
        if ok != 0 {
            Some((
                out[1] as u32,
                f32::from_bits(out[2] as u32),
                out[3] != 0,
                out[4] != 0,
                f32::from_bits(out[5] as u32),
            ))
        } else {
            None
        }
    }
    pub fn add_debug_line(line: &str) {
        unsafe { add_debug_line(line.as_ptr(), line.len() as i32) }
    }
    pub fn draw_world_line(a: [f32; 3], b: [f32; 3], argb: u32) {
        unsafe { draw_world_line(a[0], a[1], a[2], b[0], b[1], b[2], argb as i32) }
    }
    pub fn draw_world_box(min: [f32; 3], max: [f32; 3], argb: u32) {
        unsafe { draw_world_box(min[0], min[1], min[2], max[0], max[1], max[2], argb as i32) }
    }
    pub fn chat(msg: &str) {
        unsafe { chat_local(msg.as_ptr(), msg.len() as i32) }
    }
    pub fn send_chat_or_command(msg: &str) {
        unsafe { send_chat(msg.as_ptr(), msg.len() as i32) }
    }
    pub fn register_setting_button(id: &str, label: &str) -> i32 {
        unsafe { register_setting_button(id.as_ptr(), id.len() as i32, label.as_ptr(), label.len() as i32) }
    }
    pub fn update_setting_button(btn_id: i32, label: &str) {
        unsafe { update_setting_button(btn_id, label.as_ptr(), label.len() as i32) }
    }
    pub fn set_motion_blur(enabled: bool, strength: f32) {
        unsafe { set_motion_blur(i32::from(enabled), strength) }
    }
    pub fn set_fog_density(density: f32) {
        unsafe { set_fog_density(density) }
    }
    pub fn set_fog_color(r: f32, g: f32, b: f32, a: f32) {
        unsafe { set_fog_color(r, g, b, a) }
    }
    pub fn set_sky_color(r: f32, g: f32, b: f32) {
        unsafe { set_sky_color(r, g, b) }
    }
    pub fn clear_sky_color() {
        unsafe { clear_sky_color() }
    }
    pub fn set_vignette(r: f32, g: f32, b: f32, strength: f32) {
        unsafe { set_vignette(r, g, b, strength) }
    }
    pub fn set_gamma(gamma: f32) {
        unsafe { set_gamma(gamma) }
    }
    pub fn set_saturation(saturation: f32) {
        unsafe { set_saturation(saturation) }
    }
    pub fn set_grayscale(enabled: bool) {
        unsafe { set_grayscale(i32::from(enabled)) }
    }
    pub fn set_fullbright(enabled: bool) {
        unsafe { set_fullbright(i32::from(enabled)) }
    }
    pub fn set_particle_density(density: f32) {
        unsafe { set_particle_density(density) }
    }
    pub fn set_render_distance(distance: i32) {
        unsafe { set_render_distance(distance) }
    }
    pub fn set_culling_flags(flags: i32) {
        unsafe { set_culling_flags(flags) }
    }
    pub fn set_fps_limit(limit: i32) {
        unsafe { set_fps_limit(limit) }
    }
    pub fn set_builtin_shader(enabled: bool, strength: f32) {
        unsafe {
            set_post_shader_enabled(i32::from(enabled));
            set_post_shader_strength(strength);
        }
    }
    pub fn set_dynamic_shadows(enabled: bool) {
        unsafe { set_dynamic_shadows(i32::from(enabled)) }
    }
    pub fn set_vhs_fisheye(enabled: bool, strength: f32) {
        unsafe { set_vhs_fisheye(i32::from(enabled), strength) }
    }
    pub fn set_post_affect_ui(enabled: bool) {
        unsafe { set_post_affect_ui(i32::from(enabled)) }
    }
    pub fn set_window_aspect(aspect_milli: i32, stretch_to_fullscreen: bool) {
        unsafe { set_window_aspect(aspect_milli, i32::from(stretch_to_fullscreen)) }
    }
    pub fn open_container_type() -> i32 {
        unsafe { get_open_container_type() }
    }
    pub fn container_slot_count() -> i32 {
        unsafe { get_container_slot_count() }
    }
    pub fn hovered_slot() -> i32 {
        unsafe { get_hovered_slot() }
    }
    pub fn is_shift_down() -> bool {
        unsafe { is_shift_down() != 0 }
    }
    pub fn is_ctrl_down() -> bool {
        unsafe { is_ctrl_down() != 0 }
    }
    pub fn slot_item_id(slot: i32) -> i32 {
        unsafe { get_slot_item_id(slot) }
    }
    pub fn slot_item_count(slot: i32) -> i32 {
        unsafe { get_slot_item_count(slot) }
    }
    pub fn slot_max_stack(slot: i32) -> i32 {
        unsafe { get_slot_max_stack(slot) }
    }
    pub fn slot_item_name(slot: i32) -> String {
        let mut buf = [0u8; 128];
        let n = unsafe { get_slot_item_name(slot, buf.as_mut_ptr(), buf.len() as i32) };
        if n > 0 {
            String::from_utf8_lossy(&buf[..n as usize]).into_owned()
        } else {
            String::new()
        }
    }
    pub fn is_slot_crafting_output(slot: i32) -> bool {
        unsafe { is_slot_crafting_output(slot) != 0 }
    }
    pub fn is_slot_player_inventory(slot: i32) -> bool {
        unsafe { is_slot_player_inventory(slot) != 0 }
    }
    pub fn carried_item_id() -> i32 {
        unsafe { get_carried_item_id() }
    }
    pub fn carried_item_count() -> i32 {
        unsafe { get_carried_item_count() }
    }
    pub fn carried_max_stack() -> i32 {
        unsafe { get_carried_max_stack() }
    }
    pub fn are_slots_compatible(slot_a: i32, slot_b: i32) -> bool {
        unsafe { are_slots_compatible(slot_a, slot_b) != 0 }
    }
    pub fn container_click(slot: i32, button: i32, action_type: i32) -> bool {
        unsafe { container_click(slot, button, action_type) != 0 }
    }
    pub fn container_put_one(slot: i32) -> bool {
        unsafe { container_put_one(slot) != 0 }
    }
    pub fn container_quick_move(slot: i32) -> bool {
        unsafe { container_quick_move(slot) != 0 }
    }
    pub fn container_sort() -> bool {
        unsafe { container_sort() != 0 }
    }
    pub fn set_mouse_tweaks_config(rmb: bool, lmb_item: bool, lmb_shift: bool, wheel: bool) {
        unsafe {
            set_mouse_tweaks_config(
                i32::from(rmb),
                i32::from(lmb_item),
                i32::from(lmb_shift),
                i32::from(wheel),
            )
        }
    }
    pub fn raycast_block(max_dist: f32) -> Option<BlockHit> {
        let mut out = [0i32; 5];
        let hit = unsafe { raycast_block(max_dist, out.as_mut_ptr()) };
        if hit != 0 {
            Some(BlockHit {
                x: out[0],
                y: out[1],
                z: out[2],
                face: out[3],
                state_id: out[4],
            })
        } else {
            None
        }
    }
    pub fn set_player_angles(yaw: f32, pitch: f32) {
        unsafe { set_player_angles(yaw, pitch) }
    }
    pub fn add_player_velocity(vx: f32, vy: f32, vz: f32) {
        unsafe { add_player_velocity(vx, vy, vz) }
    }
    pub fn set_selected_slot(slot: i32) {
        unsafe { set_selected_slot(slot) }
    }
    pub fn swing_arm() {
        unsafe { swing_arm() }
    }
    pub fn kv_get(key: &str) -> Option<String> {
        let mut buf = [0u8; 1024];
        let len = unsafe { kv_get(key.as_ptr(), key.len() as i32, buf.as_mut_ptr(), buf.len() as i32) };
        if len >= 0 {
            String::from_utf8(buf[..len as usize].to_vec()).ok()
        } else {
            None
        }
    }
    pub fn kv_set(key: &str, val: &str) {
        unsafe { kv_set(key.as_ptr(), key.len() as i32, val.as_ptr(), val.len() as i32) }
    }
    pub fn register_event_listener(event_mask: u32) {
        unsafe { register_event_listener(event_mask as i32) }
    }
    pub fn register_custom_block(id: &str, hardness: f32, light_emission: u8) -> i32 {
        unsafe { register_custom_block(id.as_ptr(), id.len() as i32, hardness, i32::from(light_emission)) }
    }
    pub fn register_custom_item(id: &str, max_stack: i32) -> i32 {
        unsafe { register_custom_item(id.as_ptr(), id.len() as i32, max_stack) }
    }
    pub fn send_custom_payload(channel: &str, payload: &[u8]) -> bool {
        unsafe {
            send_custom_payload(
                channel.as_ptr(),
                channel.len() as i32,
                payload.as_ptr(),
                payload.len() as i32,
            ) != 0
        }
    }
    pub fn loaded_mod_count() -> i32 {
        unsafe { get_loaded_mod_count() }
    }
    pub fn is_mod_loaded(mod_id: &str) -> bool {
        unsafe { is_mod_loaded(mod_id.as_ptr(), mod_id.len() as i32) != 0 }
    }
    pub fn api_version_str() -> String {
        let mut buf = [0u8; 32];
        let n = unsafe { get_api_version_str(buf.as_mut_ptr(), buf.len() as i32) };
        if n > 0 { String::from_utf8_lossy(&buf[..n as usize]).into_owned() } else { CURRENT_API_VERSION_STR.to_string() }
    }
    pub fn minecraft_version() -> String {
        let mut buf = [0u8; 32];
        let n = unsafe { get_minecraft_version(buf.as_mut_ptr(), buf.len() as i32) };
        if n > 0 { String::from_utf8_lossy(&buf[..n as usize]).into_owned() } else { String::new() }
    }
    pub fn launcher_version() -> String {
        let mut buf = [0u8; 32];
        let n = unsafe { get_launcher_version(buf.as_mut_ptr(), buf.len() as i32) };
        if n > 0 { String::from_utf8_lossy(&buf[..n as usize]).into_owned() } else { String::new() }
    }
    pub fn active_instance_name() -> String {
        let mut buf = [0u8; 128];
        let n = unsafe { get_active_instance_name(buf.as_mut_ptr(), buf.len() as i32) };
        if n > 0 { String::from_utf8_lossy(&buf[..n as usize]).into_owned() } else { String::new() }
    }
    pub fn device_ram_mb() -> i32 {
        unsafe { get_device_ram_mb() }
    }
    pub fn api_capabilities_mask() -> i64 {
        unsafe { get_api_capabilities_mask() }
    }
    pub fn player_freeze_ticks() -> i32 {
        unsafe { get_player_freeze_ticks() }
    }
    pub fn set_player_freeze_ticks(ticks: i32) {
        unsafe { set_player_freeze_ticks(ticks) }
    }
    pub fn is_player_frozen() -> bool {
        unsafe { is_player_frozen() != 0 }
    }
    pub fn player_fire_ticks() -> i32 {
        unsafe { get_player_fire_ticks() }
    }
    pub fn player_fall_distance() -> f32 {
        unsafe { get_player_fall_distance() }
    }
    pub fn is_player_on_ground() -> bool {
        unsafe { is_player_on_ground() != 0 }
    }
    pub fn is_player_sneaking() -> bool {
        unsafe { is_player_sneaking() != 0 }
    }
    pub fn is_player_sprinting() -> bool {
        unsafe { is_player_sprinting() != 0 }
    }
    pub fn is_player_in_water() -> bool {
        unsafe { is_player_in_water() != 0 }
    }
    pub fn biome_name() -> String {
        let mut buf = [0u8; 128];
        let n = unsafe { get_biome_name(buf.as_mut_ptr(), buf.len() as i32) };
        if n > 0 { String::from_utf8_lossy(&buf[..n as usize]).into_owned() } else { String::new() }
    }
    pub fn biome_temperature() -> f32 {
        unsafe { get_biome_temperature() }
    }
    pub fn dimension_min_y() -> i32 {
        unsafe { get_dimension_min_y() }
    }
    pub fn dimension_height() -> i32 {
        unsafe { get_dimension_height() }
    }
    pub fn render_distance() -> i32 {
        unsafe { get_render_distance() }
    }
    pub fn simulation_distance() -> i32 {
        unsafe { get_simulation_distance() }
    }
    pub fn config_get(key: &str) -> Option<String> {
        let mut buf = [0u8; 1024];
        let n = unsafe { config_get_str(key.as_ptr(), key.len() as i32, buf.as_mut_ptr(), buf.len() as i32) };
        if n >= 0 { String::from_utf8(buf[..n as usize].to_vec()).ok() } else { None }
    }
    pub fn config_set(key: &str, val: &str) -> bool {
        unsafe { config_set_str(key.as_ptr(), key.len() as i32, val.as_ptr(), val.len() as i32) != 0 }
    }
    pub fn show_actionbar(msg: &str) {
        unsafe { show_actionbar(msg.as_ptr(), msg.len() as i32) }
    }
    pub fn show_title(title: &str, subtitle: &str, fade_in: i32, stay: i32, fade_out: i32) {
        unsafe { show_title(title.as_ptr(), title.len() as i32, subtitle.as_ptr(), subtitle.len() as i32, fade_in, stay, fade_out) }
    }
    pub fn play_sound(sound_id: &str, volume: f32, pitch: f32) {
        unsafe { play_sound(sound_id.as_ptr(), sound_id.len() as i32, volume, pitch) }
    }
    pub fn stop_all_sounds() {
        unsafe { stop_all_sounds() }
    }
    pub fn read_self_asset(path: &str, buf: &mut [u8]) -> usize {
        let n = unsafe { dmod_read_self_asset(path.as_ptr(), path.len() as i32, buf.as_mut_ptr(), buf.len() as i32) };
        if n > 0 { n as usize } else { 0 }
    }
    pub fn list_self_assets() -> String {
        let mut buf = [0u8; 4096];
        let n = unsafe { dmod_list_self_assets(buf.as_mut_ptr(), buf.len() as i32) };
        if n > 0 { String::from_utf8_lossy(&buf[..n as usize]).into_owned() } else { String::new() }
    }
    // Jade / Block-Info, Entity, Fluid & Held-Item Extensions (MC 26.4.1)
    pub fn targeted_block_name() -> String {
        let mut buf = [0u8; 256];
        let len = unsafe { get_targeted_block_name(buf.as_mut_ptr(), buf.len() as i32) };
        if len > 0 {
            String::from_utf8_lossy(&buf[..len as usize]).into_owned()
        } else {
            String::new()
        }
    }
    pub fn targeted_block_state() -> String {
        let mut buf = [0u8; 256];
        let len = unsafe { get_targeted_block_state(buf.as_mut_ptr(), buf.len() as i32) };
        if len > 0 {
            String::from_utf8_lossy(&buf[..len as usize]).into_owned()
        } else {
            String::new()
        }
    }
    pub fn targeted_entity_id() -> i32 {
        unsafe { get_targeted_entity_id() }
    }
    pub fn targeted_entity_health() -> f32 {
        unsafe { get_targeted_entity_health() }
    }
    pub fn targeted_entity_max_health() -> f32 {
        unsafe { get_targeted_entity_max_health() }
    }
    pub fn targeted_entity_name() -> String {
        let mut buf = [0u8; 256];
        let len = unsafe { get_targeted_entity_name(buf.as_mut_ptr(), buf.len() as i32) };
        if len > 0 {
            String::from_utf8_lossy(&buf[..len as usize]).into_owned()
        } else {
            String::new()
        }
    }
    pub fn targeted_entity_custom_name() -> String {
        let mut buf = [0u8; 256];
        let len = unsafe { get_targeted_entity_custom_name(buf.as_mut_ptr(), buf.len() as i32) };
        if len > 0 {
            String::from_utf8_lossy(&buf[..len as usize]).into_owned()
        } else {
            String::new()
        }
    }
    pub fn targeted_fluid_pos() -> (i32, i32, i32) {
        unsafe { (get_targeted_fluid_x(), get_targeted_fluid_y(), get_targeted_fluid_z()) }
    }
    pub fn targeted_fluid_name() -> String {
        let mut buf = [0u8; 256];
        let len = unsafe { get_targeted_fluid_name(buf.as_mut_ptr(), buf.len() as i32) };
        if len > 0 {
            String::from_utf8_lossy(&buf[..len as usize]).into_owned()
        } else {
            String::new()
        }
    }
    pub fn targeted_fluid_state() -> String {
        let mut buf = [0u8; 256];
        let len = unsafe { get_targeted_fluid_state(buf.as_mut_ptr(), buf.len() as i32) };
        if len > 0 {
            String::from_utf8_lossy(&buf[..len as usize]).into_owned()
        } else {
            String::new()
        }
    }
    pub fn held_item_name() -> String {
        let mut buf = [0u8; 256];
        let len = unsafe { get_held_item_name(buf.as_mut_ptr(), buf.len() as i32) };
        if len > 0 {
            String::from_utf8_lossy(&buf[..len as usize]).into_owned()
        } else {
            String::new()
        }
    }
    pub fn held_item_count() -> i32 {
        unsafe { get_held_item_count() }
    }
    pub fn offhand_item_name() -> String {
        let mut buf = [0u8; 256];
        let len = unsafe { get_offhand_item_name(buf.as_mut_ptr(), buf.len() as i32) };
        if len > 0 {
            String::from_utf8_lossy(&buf[..len as usize]).into_owned()
        } else {
            String::new()
        }
    }
    pub fn offhand_item_count() -> i32 {
        unsafe { get_offhand_item_count() }
    }
    /// Returns true while the player is holding attack (desktop LMB/keybind or Android touch attack).
    pub fn is_attack_held() -> bool {
        unsafe { is_attack_held() != 0 }
    }
    /// Returns true while the player is holding use (desktop RMB/keybind or Android touch use).
    pub fn is_use_held() -> bool {
        unsafe { is_use_held() != 0 }
    }
    pub fn is_using_item() -> bool {
        unsafe { is_using_item() != 0 }
    }
    pub fn use_item_ticks() -> i32 {
        unsafe { get_use_item_ticks() }
    }
    pub fn use_item_remaining_ticks() -> i32 {
        unsafe { get_use_item_remaining_ticks() }
    }
    /// Returns `0` for main hand, `1` for offhand, or `-1` when not using an item.
    pub fn used_hand() -> i32 {
        unsafe { get_used_hand() }
    }
    pub fn is_blocking() -> bool {
        unsafe { is_blocking() != 0 }
    }
    /// Interpolated swing progress (`0.0..=1.0`) for `0` (main hand) or `1` (offhand).
    pub fn swing_progress(hand: i32) -> f32 {
        unsafe { get_swing_progress(hand) }
    }
    /// Melee attack cooldown scale (`0.0..=1.0`).
    pub fn attack_strength() -> f32 {
        unsafe { get_attack_strength() }
    }
    pub fn is_crossbow_charged(hand: i32) -> bool {
        unsafe { is_crossbow_charged(hand) != 0 }
    }
    pub fn is_fishing_rod_cast() -> bool {
        unsafe { is_fishing_rod_cast() != 0 }
    }
    pub fn is_main_hand_left() -> bool {
        unsafe { is_main_hand_left() != 0 }
    }

    pub const HAND_MAIN: i32 = 0;
    pub const HAND_OFF: i32 = 1;
    pub const HAND_BOTH: i32 = -1;

    pub const HAND_OVERRIDE_SUPPRESS_SWING: i32 = 1 << 0;
    pub const HAND_OVERRIDE_SUPPRESS_EQUIP: i32 = 1 << 1;
    pub const HAND_OVERRIDE_SUPPRESS_USE: i32 = 1 << 2;
    pub const HAND_OVERRIDE_SUPPRESS_SWAY: i32 = 1 << 3;
    pub const HAND_OVERRIDE_FORCE_OFFHAND_ARM: i32 = 1 << 4;
    pub const HAND_OVERRIDE_HIDE_HAND: i32 = 1 << 5;

    /// Sets the first-person hand transform (`hand`: 0=main, 1=off; translation in blocks, rotation in degrees, uniform scale).
    pub fn set_hand_pose(
        hand: i32,
        dx: f32,
        dy: f32,
        dz: f32,
        rx: f32,
        ry: f32,
        rz: f32,
        scale: f32,
    ) {
        unsafe { set_hand_pose(hand, dx, dy, dz, rx, ry, rz, scale) }
    }
    /// Sets an additional transform applied only to the first-person arm mesh.
    pub fn set_arm_pose(
        hand: i32,
        dx: f32,
        dy: f32,
        dz: f32,
        rx: f32,
        ry: f32,
        rz: f32,
        scale: f32,
    ) {
        unsafe { set_arm_pose(hand, dx, dy, dz, rx, ry, rz, scale) }
    }
    /// Sets an additional transform applied only to the held item mesh.
    pub fn set_item_pose(
        hand: i32,
        dx: f32,
        dy: f32,
        dz: f32,
        rx: f32,
        ry: f32,
        rz: f32,
        scale: f32,
    ) {
        unsafe { set_item_pose(hand, dx, dy, dz, rx, ry, rz, scale) }
    }
    /// Sets bitmask flags (`HAND_OVERRIDE_*`) suppressing vanilla first-person animations or forcing the empty offhand arm.
    pub fn set_hand_override(hand: i32, flags: i32) {
        unsafe { set_hand_override(hand, flags) }
    }
    /// Clears custom hand/arm/item poses and override flags for `0` (main), `1` (off), or `-1` (both).
    pub fn reset_hand_pose(hand: i32) {
        unsafe { reset_hand_pose(hand) }
    }
    pub fn hud_item(x: f32, y: f32, scale: f32, item_id: &str, count: i32) {
        unsafe { hud_item(x, y, scale, item_id.as_ptr(), item_id.len() as i32, count) }
    }
    /// Register or update a native button on a built-in Horizon screen.
    /// `screen`: `"pause"` (Pause Menu) or `"options"` / `"video"` (Options).
    /// `callback_export`: exact name of an exported `pub extern "C" fn()` WASM function.
    /// Android touch taps, virtual cursor clicks, and mouse left-clicks are handled automatically.
    pub fn register_menu_entry(
        screen: &str,
        id: &str,
        label: &str,
        callback_export: &str,
    ) -> bool {
        unsafe {
            screen_register_menu_entry(
                screen.as_ptr(),
                screen.len() as i32,
                id.as_ptr(),
                id.len() as i32,
                label.as_ptr(),
                label.len() as i32,
                callback_export.as_ptr(),
                callback_export.len() as i32,
            ) != 0
        }
    }
}


pub mod api {
    #[link(wasm_import_module = "diamond")]
    extern "C" {
        fn dmod_register_settings_page(
            page_id_ptr: i32,
            page_id_len: i32,
            title_ptr: i32,
            title_len: i32,
            icon_ptr: i32,
            icon_len: i32,
        ) -> i32;
        fn set_shader_pack(name_ptr: i32, name_len: i32) -> i32;
        fn reload_shader_pack() -> i32;
        fn get_active_shader_pack(out_ptr: i32, out_cap: i32) -> i32;
        fn set_shader_option(
            pack_ptr: i32,
            pack_len: i32,
            key_ptr: i32,
            key_len: i32,
            val_ptr: i32,
            val_len: i32,
        ) -> i32;
        fn get_shader_option(
            pack_ptr: i32,
            pack_len: i32,
            key_ptr: i32,
            key_len: i32,
            out_ptr: i32,
            out_cap: i32,
        ) -> i32;
        fn list_shader_packs(out_ptr: i32, out_cap: i32) -> i32;
        fn get_shader_pack_options_json(
            pack_ptr: i32,
            pack_len: i32,
            out_ptr: i32,
            out_cap: i32,
        ) -> i32;
        fn object_share_set(k_ptr: i32, k_len: i32, v_ptr: i32, v_len: i32) -> i32;
        fn object_share_get(k_ptr: i32, k_len: i32, out_ptr: i32, out_cap: i32) -> i32;
        fn object_share_has(k_ptr: i32, k_len: i32) -> i32;
        fn hook_register(
            target_ptr: i32,
            target_len: i32,
            phase: i32,
            priority: i32,
            exp_ptr: i32,
            exp_len: i32,
        ) -> i32;
        fn hook_cancel() -> i32;
        fn hook_set_return_f64(val: f64);
        fn access_capability_check(cap_ptr: i32, cap_len: i32) -> i32;
        fn get_device_capabilities_json(out_ptr: i32, out_cap: i32) -> i32;
        fn get_display_refresh_hz() -> i32;
        fn get_thermal_headroom() -> f32;
    }

    pub fn register_settings_page(page_id: &str, title: &str, icon: &str) -> bool {
        unsafe {
            dmod_register_settings_page(
                page_id.as_ptr() as i32,
                page_id.len() as i32,
                title.as_ptr() as i32,
                title.len() as i32,
                icon.as_ptr() as i32,
                icon.len() as i32,
            ) != 0
        }
    }

    pub fn select_shader_pack(name: &str) -> bool {
        unsafe { set_shader_pack(name.as_ptr() as i32, name.len() as i32) != 0 }
    }

    pub fn reload_shaders() -> bool {
        unsafe { reload_shader_pack() != 0 }
    }

    pub fn active_shader_pack(buf: &mut [u8]) -> usize {
        let n = unsafe { get_active_shader_pack(buf.as_mut_ptr() as i32, buf.len() as i32) };
        if n > 0 { n as usize } else { 0 }
    }

    pub fn set_pack_option(pack: &str, key: &str, value: &str) -> bool {
        unsafe {
            set_shader_option(
                pack.as_ptr() as i32,
                pack.len() as i32,
                key.as_ptr() as i32,
                key.len() as i32,
                value.as_ptr() as i32,
                value.len() as i32,
            ) != 0
        }
    }

    pub fn get_pack_option(pack: &str, key: &str, buf: &mut [u8]) -> usize {
        let n = unsafe {
            get_shader_option(
                pack.as_ptr() as i32,
                pack.len() as i32,
                key.as_ptr() as i32,
                key.len() as i32,
                buf.as_mut_ptr() as i32,
                buf.len() as i32,
            )
        };
        if n > 0 { n as usize } else { 0 }
    }

    pub fn shader_packs_json(buf: &mut [u8]) -> usize {
        let n = unsafe { list_shader_packs(buf.as_mut_ptr() as i32, buf.len() as i32) };
        if n > 0 { n as usize } else { 0 }
    }

    pub fn shader_pack_options_json(pack: &str, buf: &mut [u8]) -> usize {
        let n = unsafe {
            get_shader_pack_options_json(
                pack.as_ptr() as i32,
                pack.len() as i32,
                buf.as_mut_ptr() as i32,
                buf.len() as i32,
            )
        };
        if n > 0 { n as usize } else { 0 }
    }

    pub fn share_set(key: &str, value: &str) -> bool {
        unsafe {
            object_share_set(
                key.as_ptr() as i32,
                key.len() as i32,
                value.as_ptr() as i32,
                value.len() as i32,
            ) != 0
        }
    }

    pub fn share_get(key: &str, buf: &mut [u8]) -> usize {
        let n = unsafe {
            object_share_get(
                key.as_ptr() as i32,
                key.len() as i32,
                buf.as_mut_ptr() as i32,
                buf.len() as i32,
            )
        };
        if n > 0 { n as usize } else { 0 }
    }

    pub fn share_has(key: &str) -> bool {
        unsafe { object_share_has(key.as_ptr() as i32, key.len() as i32) != 0 }
    }

    pub fn register_hook(target: &str, phase: i32, priority: i32, export_fn: &str) -> bool {
        unsafe {
            hook_register(
                target.as_ptr() as i32,
                target.len() as i32,
                phase,
                priority,
                export_fn.as_ptr() as i32,
                export_fn.len() as i32,
            ) != 0
        }
    }

    pub fn cancel_hook() -> bool {
        unsafe { hook_cancel() != 0 }
    }

    pub fn set_hook_return(val: f64) {
        unsafe { hook_set_return_f64(val) }
    }

    pub fn has_capability(cap: &str) -> bool {
        unsafe { access_capability_check(cap.as_ptr() as i32, cap.len() as i32) != 0 }
    }

    pub fn device_capabilities_json(buf: &mut [u8]) -> usize {
        let n = unsafe { get_device_capabilities_json(buf.as_mut_ptr() as i32, buf.len() as i32) };
        if n > 0 { n as usize } else { 0 }
    }

    pub fn display_refresh_hz() -> i32 {
        unsafe { get_display_refresh_hz() }
    }

    pub fn thermal_headroom() -> f32 {
        unsafe { get_thermal_headroom() }
    }
}
