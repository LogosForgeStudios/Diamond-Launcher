use diamond_api::Diamond;

static mut ENABLED: bool = true;
static mut CURRENT_ROLL: f32 = 0.0;
static mut TARGET_ROLL: f32 = 0.0;
static mut SETTING_BTN_ID: i32 = -1;

#[no_mangle]
pub extern "C" fn dmod_init() {
    Diamond::log("Gyroscope Camera Mod (DiamondAPI v1) initialized!");
    unsafe {
        SETTING_BTN_ID = Diamond::register_setting_button("toggle_gyro", "Gyro Camera: Enabled");
    }
}

#[no_mangle]
pub extern "C" fn dmod_tick() {
    unsafe {
        if !ENABLED || !Diamond::is_in_world() {
            TARGET_ROLL = 0.0;
            return;
        }

        let mouse = Diamond::mouse_delta();
        let vel = Diamond::player_vel();
        let horiz_speed = ((vel[0] * vel[0] + vel[2] * vel[2]) as f32).max(0.0);

        let turn_tilt = (-mouse[0] * 0.15).clamp(-8.0, 8.0);
        let strafe_tilt = (vel[0] as f32 * 4.0).clamp(-5.0, 5.0);

        TARGET_ROLL = turn_tilt + (strafe_tilt * horiz_speed.min(1.0));
    }
}

#[no_mangle]
pub extern "C" fn dmod_camera(_partial: f32) {
    unsafe {
        if ENABLED {
            CURRENT_ROLL += (TARGET_ROLL - CURRENT_ROLL) * 0.2;
            Diamond::set_camera_pose(0.0, 0.0, CURRENT_ROLL);
        } else {
            Diamond::set_camera_pose(0.0, 0.0, 0.0);
        }
    }
}

#[no_mangle]
pub extern "C" fn dmod_hud() {
    unsafe {
        if !ENABLED || !Diamond::is_in_world() {
            return;
        }

        Diamond::hud_rect(8.0, 8.0, 92.0, 16.0, 0x88000000);
        Diamond::hud_text(12.0, 12.0, "GYRO: ON", 0xFF00FFCC, 1.0);
    }
}

#[no_mangle]
pub extern "C" fn dmod_input(_key_or_btn: i32, _action: i32) -> i32 {
    0
}

#[no_mangle]
pub extern "C" fn dmod_settings_click(btn_id: i32) {
    unsafe {
        if btn_id == SETTING_BTN_ID {
            ENABLED = !ENABLED;
            if ENABLED {
                Diamond::update_setting_button(btn_id, "Gyro Camera: Enabled");
            } else {
                Diamond::update_setting_button(btn_id, "Gyro Camera: Disabled");
            }
        }
    }
}
