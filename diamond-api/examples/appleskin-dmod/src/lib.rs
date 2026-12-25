use diamond_api::*;

static mut SHOW_FOOD_TOOLTIP: bool = true;
static mut SHOW_FOOD_TOOLTIP_ALWAYS: bool = true;
static mut SHOW_SATURATION_HUD: bool = true;
static mut SHOW_FOOD_VALUES_HUD: bool = true;
static mut SHOW_FOOD_OFFHAND: bool = true;
static mut SHOW_EXHAUSTION_HUD: bool = true;
static mut SHOW_HEALTH_HUD: bool = true;
static mut SHOW_VANILLA_ANIM: bool = true;
static mut FLASH_ALPHA: f32 = 0.0;
static mut ALPHA_DIR: f32 = 1.0;

static mut BTN_SAT: i32 = -1;
static mut BTN_FOOD_HUD: i32 = -1;
static mut BTN_OFFHAND: i32 = -1;
static mut BTN_EXH: i32 = -1;
static mut BTN_HEALTH: i32 = -1;
static mut BTN_ANIM: i32 = -1;
static mut BTN_TOOLTIP: i32 = -1;
static mut BTN_TOOLTIP_ALWAYS: i32 = -1;

const MAX_EXHAUSTION: f32 = 4.0;
const REGEN_EXHAUSTION_INCREMENT: f32 = 6.0;

#[no_mangle]
pub extern "C" fn dmod_init() {
    Diamond::log("AppleSkin 26.3 (1:1 Port) initialized!");
    unsafe {
        BTN_SAT = Diamond::register_setting_button("as_saturation_hud", "Saturation HUD Overlay: ON");
        BTN_FOOD_HUD = Diamond::register_setting_button("as_food_hud", "Food Values HUD Overlay: ON");
        BTN_OFFHAND = Diamond::register_setting_button("as_offhand_hud", "Offhand Food Overlay: ON");
        BTN_EXH = Diamond::register_setting_button("as_exhaustion_hud", "Exhaustion Underlay: ON");
        BTN_HEALTH = Diamond::register_setting_button("as_health_hud", "Health Regen Overlay: ON");
        BTN_ANIM = Diamond::register_setting_button("as_vanilla_anim", "Vanilla Jitter Sync: ON");
        BTN_TOOLTIP = Diamond::register_setting_button("as_tooltip", "Tooltip Food Values: ON");
        BTN_TOOLTIP_ALWAYS = Diamond::register_setting_button("as_tooltip_always", "Tooltip Always Show: ON");
    }
}

#[no_mangle]
pub extern "C" fn dmod_on_setting_button(btn_id: i32) {
    unsafe {
        if btn_id == BTN_SAT {
            SHOW_SATURATION_HUD = !SHOW_SATURATION_HUD;
            Diamond::update_setting_button(btn_id, if SHOW_SATURATION_HUD { "Saturation HUD Overlay: ON" } else { "Saturation HUD Overlay: OFF" });
        } else if btn_id == BTN_FOOD_HUD {
            SHOW_FOOD_VALUES_HUD = !SHOW_FOOD_VALUES_HUD;
            Diamond::update_setting_button(btn_id, if SHOW_FOOD_VALUES_HUD { "Food Values HUD Overlay: ON" } else { "Food Values HUD Overlay: OFF" });
        } else if btn_id == BTN_OFFHAND {
            SHOW_FOOD_OFFHAND = !SHOW_FOOD_OFFHAND;
            Diamond::update_setting_button(btn_id, if SHOW_FOOD_OFFHAND { "Offhand Food Overlay: ON" } else { "Offhand Food Overlay: OFF" });
        } else if btn_id == BTN_EXH {
            SHOW_EXHAUSTION_HUD = !SHOW_EXHAUSTION_HUD;
            Diamond::update_setting_button(btn_id, if SHOW_EXHAUSTION_HUD { "Exhaustion Underlay: ON" } else { "Exhaustion Underlay: OFF" });
        } else if btn_id == BTN_HEALTH {
            SHOW_HEALTH_HUD = !SHOW_HEALTH_HUD;
            Diamond::update_setting_button(btn_id, if SHOW_HEALTH_HUD { "Health Regen Overlay: ON" } else { "Health Regen Overlay: OFF" });
        } else if btn_id == BTN_ANIM {
            SHOW_VANILLA_ANIM = !SHOW_VANILLA_ANIM;
            Diamond::update_setting_button(btn_id, if SHOW_VANILLA_ANIM { "Vanilla Jitter Sync: ON" } else { "Vanilla Jitter Sync: OFF" });
        } else if btn_id == BTN_TOOLTIP {
            SHOW_FOOD_TOOLTIP = !SHOW_FOOD_TOOLTIP;
            Diamond::update_setting_button(btn_id, if SHOW_FOOD_TOOLTIP { "Tooltip Food Values: ON" } else { "Tooltip Food Values: OFF" });
        } else if btn_id == BTN_TOOLTIP_ALWAYS {
            SHOW_FOOD_TOOLTIP_ALWAYS = !SHOW_FOOD_TOOLTIP_ALWAYS;
            Diamond::update_setting_button(btn_id, if SHOW_FOOD_TOOLTIP_ALWAYS { "Tooltip Always Show: ON" } else { "Tooltip Always Show: OFF" });
        }
    }
}

#[no_mangle]
pub extern "C" fn dmod_settings_click(btn_id: i32) {
    dmod_on_setting_button(btn_id);
}

#[no_mangle]
pub extern "C" fn dmod_tick() {
    unsafe {
        FLASH_ALPHA += ALPHA_DIR * 0.125;
        if FLASH_ALPHA >= 1.5 {
            ALPHA_DIR = -1.0;
        } else if FLASH_ALPHA <= -0.5 {
            ALPHA_DIR = 1.0;
        }
    }
}

fn estimated_health_regen(mut food: i32, mut sat: f32, mut exh: f32, bonus_regen: f32) -> f32 {
    let mut health = 0.0f32;
    while food >= 18 {
        while exh > MAX_EXHAUSTION {
            exh -= MAX_EXHAUSTION;
            if sat > 0.0 {
                sat = (sat - 1.0).max(0.0);
            } else {
                food -= 1;
            }
        }
        if food >= 20 && sat > f32::MIN_POSITIVE {
            let limited = sat.min(REGEN_EXHAUSTION_INCREMENT);
            let until_max = (MAX_EXHAUSTION + 0.0001) - exh;
            let iters = (until_max / limited).ceil().max(1.0);
            health += (limited / REGEN_EXHAUSTION_INCREMENT) * iters;
            exh += limited * iters;
        } else if food >= 18 {
            health += 1.0;
            exh += REGEN_EXHAUSTION_INCREMENT;
        }
    }
    health + bonus_regen
}

fn bar_jitter(seed: i64, idx: i32) -> f32 {
    let mut x = (seed as u64).wrapping_mul(312871).wrapping_add(idx as u64 * 17);
    x ^= x << 13;
    x ^= x >> 7;
    ((x % 3) as i32 - 1) as f32
}

#[no_mangle]
pub extern "C" fn dmod_hud(screen_w: f32, screen_h: f32) {
    if !Diamond::is_in_world() || Diamond::screen_id() != 0 {
        return;
    }
    let gm = Diamond::player_gamemode();
    if gm == 1 || gm == 3 {
        return;
    }

    let food = Diamond::player_hunger().clamp(0, 20);
    let sat = Diamond::player_saturation().clamp(0.0, 20.0);
    let exh = Diamond::player_exhaustion().clamp(0.0, MAX_EXHAUSTION);
    let (hp, max_hp) = Diamond::player_health();
    let ticks = Diamond::tick_count();
    let anim = unsafe { SHOW_VANILLA_ANIM };
    let alpha = unsafe { (FLASH_ALPHA.clamp(0.0, 1.0) * 0.65 * 255.0) as u32 };

    let right = (screen_w * 0.5).floor() + 91.0;
    let left = (screen_w * 0.5).floor() - 91.0;
    let top = screen_h - 39.0;

    if unsafe { SHOW_EXHAUSTION_HUD } && exh > 0.01 {
        let ratio = (exh / MAX_EXHAUSTION).clamp(0.0, 1.0);
        let width = ratio * 81.0;
        Diamond::hud_rect(right - width, top, width, 9.0, 0x40FFFFFF);
    }

    if unsafe { SHOW_SATURATION_HUD } && sat > 0.0 {
        let end = (sat / 2.0).ceil() as i32;
        for i in 0..end.min(10) {
            let x = right - (i as f32) * 8.0 - 9.0;
            let mut y = top;
            if anim && sat <= 0.0 && ticks % (food as i64 * 3 + 1) == 0 {
                y += bar_jitter(ticks, i);
            }
            let effective = (sat / 2.0) - (i as f32);
            if effective >= 0.75 {
                Diamond::hud_rect(x + 1.0, y + 1.0, 7.0, 7.0, 0xCCFFCC00);
            } else if effective >= 0.25 {
                Diamond::hud_rect(x + 5.0, y + 1.0, 3.0, 7.0, 0xCCFFCC00);
            }
        }
    }

    let held = Diamond::held_food_info(0).or_else(|| {
        if unsafe { SHOW_FOOD_OFFHAND } {
            Diamond::held_food_info(1)
        } else {
            None
        }
    });

    if let Some((nutrition, add_sat, can_always, is_rotten, regen_hp)) = held {
        if (food < 20 || can_always) && alpha > 0 {
            if unsafe { SHOW_FOOD_VALUES_HUD } {
                let new_food = (food + nutrition as i32).min(20);
                let start = food / 2;
                let end = (new_food + 1) / 2;
                let food_sprite = if is_rotten { "hud/food_full_hunger" } else { "hud/food_full" };
                let half_sprite = if is_rotten { "hud/food_half_hunger" } else { "hud/food_half" };
                let tint = (alpha << 24) | 0x00FFFFFF;
                for i in start..end.min(10) {
                    let x = right - (i as f32) * 8.0 - 9.0;
                    let is_half = (i * 2 + 1) == new_food;
                    Diamond::hud_sprite(if is_half { half_sprite } else { food_sprite }, x, top, 9.0, 9.0, 0.0, 0.0, 1.0, 1.0, tint);
                }
                if unsafe { SHOW_SATURATION_HUD } {
                    let new_sat = (sat + add_sat).min(new_food as f32);
                    let sat_end = (new_sat / 2.0).ceil() as i32;
                    let sat_color = (alpha << 24) | 0x00FFDD33;
                    for i in 0..sat_end.min(10) {
                        let x = right - (i as f32) * 8.0 - 9.0;
                        Diamond::hud_rect(x + 1.0, top + 1.0, 7.0, 7.0, sat_color);
                    }
                }
            }

            if unsafe { SHOW_HEALTH_HUD } && hp < max_hp {
                let est = estimated_health_regen((food + nutrition as i32).min(20), (sat + add_sat).min(20.0), exh, regen_hp);
                if est > 0.0 {
                    let start_hp = hp.ceil() as i32;
                    let end_hp = (hp + est).ceil().min(max_hp) as i32;
                    let tint = (alpha << 24) | 0x00FFFFFF;
                    for h_idx in (start_hp / 2)..((end_hp + 1) / 2).min(10) {
                        let x = left + (h_idx as f32) * 8.0;
                        let is_half = (h_idx * 2 + 1) == end_hp;
                        Diamond::hud_sprite(if is_half { "hud/heart/half" } else { "hud/heart/full" }, x, top, 9.0, 9.0, 0.0, 0.0, 1.0, 1.0, tint);
                    }
                }
            }
        }
    }
}

#[no_mangle]
pub extern "C" fn dmod_on_tooltip_size(nutrition: i32, saturation: f32, _can_always: i32, _is_rotten: i32, _regen_hp: f32) -> i64 {
    let show = unsafe { SHOW_FOOD_TOOLTIP && (SHOW_FOOD_TOOLTIP_ALWAYS || Diamond::is_shift_down()) };
    if !show || (nutrition <= 0 && saturation <= 0.0) {
        return 0;
    }
    let bars = ((nutrition + 1) / 2).clamp(1, 10);
    let w = (bars * 9 + 6) as i64;
    let h = 20i64;
    (w << 16) | h
}

#[no_mangle]
pub extern "C" fn dmod_on_tooltip_draw(x: f32, y: f32, nutrition: i32, saturation: f32, _can_always: i32, is_rotten: i32, _regen_hp: f32) {
    let show = unsafe { SHOW_FOOD_TOOLTIP && (SHOW_FOOD_TOOLTIP_ALWAYS || Diamond::is_shift_down()) };
    if !show {
        return;
    }
    let food_full = if is_rotten != 0 { "hud/food_full_hunger" } else { "hud/food_full" };
    let food_half = if is_rotten != 0 { "hud/food_half_hunger" } else { "hud/food_half" };
    let bars = ((nutrition + 1) / 2).clamp(0, 10);
    for i in 0..bars {
        let bx = x + (i as f32) * 9.0;
        let is_half = (i * 2 + 1) == nutrition;
        Diamond::hud_sprite(if is_half { food_half } else { food_full }, bx, y, 9.0, 9.0, 0.0, 0.0, 1.0, 1.0, 0xFFFFFFFF);
    }
    let sat_bars = (saturation / 2.0).ceil() as i32;
    for i in 0..sat_bars.min(10) {
        let bx = x + (i as f32) * 7.0;
        Diamond::hud_rect(bx, y + 11.0, 5.0, 5.0, 0xFFFFCC00);
    }
}

#[no_mangle]
pub extern "C" fn dmod_on_debug_lines() {
    if !Diamond::is_in_world() {
        return;
    }
    let food = Diamond::player_hunger();
    let sat = (Diamond::player_saturation() * 100.0).round() / 100.0;
    let exh = (Diamond::player_exhaustion() * 100.0).round() / 100.0;
    let msg = format!("hunger: {}, sat: {}, exh: {}/4", food, sat, exh);
    Diamond::add_debug_line(&msg);
}
