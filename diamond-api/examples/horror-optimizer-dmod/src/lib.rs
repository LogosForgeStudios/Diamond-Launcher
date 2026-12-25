use diamond_api::*;

static mut HORROR_ENABLED: bool = true;
static mut OPTIMIZER_ENABLED: bool = true;
static mut VHS_ENABLED: bool = false;
static mut HEARTBEAT_PHASE: f32 = 0.0;
static mut BTN_HORROR: i32 = -1;
static mut BTN_OPT: i32 = -1;
static mut BTN_VHS: i32 = -1;

#[no_mangle]
pub extern "C" fn dmod_init() {
    Diamond::log("Horror & Optimizer Mod (DiamondAPI v4) initialized!");

    unsafe {
        BTN_HORROR = Diamond::register_setting_button("toggle_horror", "Horror Atmosphere: ON");
        BTN_OPT = Diamond::register_setting_button("toggle_optimizer", "Performance Optimizer: ON");
        BTN_VHS = Diamond::register_setting_button("toggle_vhs", "VHS + Fisheye: OFF");
    }

    apply_settings();
}

fn apply_settings() {
    let horror = unsafe { HORROR_ENABLED };
    let opt = unsafe { OPTIMIZER_ENABLED };
    let vhs = unsafe { VHS_ENABLED };

    if horror {
        Diamond::set_fog_density(1.85);
        Diamond::set_fog_color(0.04, 0.01, 0.02, 1.0);
        Diamond::set_sky_color(0.02, 0.01, 0.03);
        Diamond::set_vignette(0.18, 0.0, 0.02, 0.65);
        Diamond::set_saturation(0.62);
        Diamond::set_gamma(0.78);
    } else {
        Diamond::set_fog_density(1.0);
        Diamond::clear_sky_color();
        Diamond::set_vignette(0.0, 0.0, 0.0, 0.0);
        Diamond::set_saturation(1.0);
        Diamond::set_gamma(1.0);
    }

    if opt {
        Diamond::set_particle_density(0.35);
        Diamond::set_culling_flags(0b111);
        Diamond::set_fps_limit(0);
    } else {
        Diamond::set_particle_density(1.0);
        Diamond::set_culling_flags(0b001);
        Diamond::set_fps_limit(0);
    }

    Diamond::set_vhs_fisheye(vhs, if vhs { 0.95 } else { 0.0 });
}

#[no_mangle]
pub extern "C" fn dmod_on_setting_button(btn_id: i32) {
    unsafe {
        if btn_id == BTN_HORROR {
            HORROR_ENABLED = !HORROR_ENABLED;
            let label = if HORROR_ENABLED {
                "Horror Atmosphere: ON"
            } else {
                "Horror Atmosphere: OFF"
            };
            Diamond::update_setting_button(BTN_HORROR, label);
            apply_settings();
        } else if btn_id == BTN_OPT {
            OPTIMIZER_ENABLED = !OPTIMIZER_ENABLED;
            let label = if OPTIMIZER_ENABLED {
                "Performance Optimizer: ON"
            } else {
                "Performance Optimizer: OFF"
            };
            Diamond::update_setting_button(BTN_OPT, label);
            apply_settings();
        } else if btn_id == BTN_VHS {
            VHS_ENABLED = !VHS_ENABLED;
            let label = if VHS_ENABLED {
                "VHS + Fisheye: ON"
            } else {
                "VHS + Fisheye: OFF"
            };
            Diamond::update_setting_button(BTN_VHS, label);
            apply_settings();
        }
    }
}

#[no_mangle]
pub extern "C" fn dmod_settings_click(btn_id: i32) {
    dmod_on_setting_button(btn_id);
}

#[no_mangle]
pub extern "C" fn dmod_tick() {
    if !Diamond::is_in_world() {
        return;
    }

    let horror = unsafe { HORROR_ENABLED };
    if horror {
        let (hp, _max_hp) = Diamond::player_health();
        let [px, py, pz] = Diamond::player_pos();
        let light = Diamond::light_level(px as i32, py as i32, pz as i32);

        let darkness_factor = (15 - light.clamp(0, 15)) as f32 / 15.0;
        let low_hp_factor = (1.0 - (hp / 20.0).clamp(0.0, 1.0)) * 0.5;
        let pulse = unsafe {
            HEARTBEAT_PHASE += 0.18 + darkness_factor * 0.15;
            (HEARTBEAT_PHASE.sin() * 0.5 + 0.5) * 0.25
        };

        let vig_strength = (0.45 + darkness_factor * 0.35 + low_hp_factor + pulse).clamp(0.0, 0.95);
        Diamond::set_vignette(0.22, 0.0, 0.03, vig_strength);
    }
}

#[no_mangle]
pub extern "C" fn dmod_camera(partial_ticks: f32) {
    let horror = unsafe { HORROR_ENABLED };
    if !horror || !Diamond::is_in_world() {
        return;
    }

    let t = (Diamond::world_time() as f32 + partial_ticks) * 0.07;
    let [px, py, pz] = Diamond::player_pos();
    let light = Diamond::light_level(px as i32, py as i32, pz as i32);

    if light <= 7 {
        let dread = (7 - light.max(0)) as f32 / 7.0;
        let yaw_tremor = (t * 3.7).sin() * 0.35 * dread;
        let pitch_tremor = (t * 5.1).cos() * 0.25 * dread;
        let roll_sway = (t * 1.9).sin() * 1.4 * dread;
        Diamond::set_camera_pose(yaw_tremor, pitch_tremor, roll_sway);
        Diamond::set_fov_scale(1.0 - 0.06 * dread);
    } else {
        Diamond::set_fov_scale(1.0);
    }
}

#[no_mangle]
pub extern "C" fn dmod_hud(_screen_w: f32, _screen_h: f32) {}
