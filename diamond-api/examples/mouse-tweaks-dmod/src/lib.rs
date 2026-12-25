use diamond_api::Diamond;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

// Exact Config.java defaults from MouseTweaks 2.31:
// RMBTweak=1, LMBTweakWithItem=1, LMBTweakWithoutItem=1, WheelTweak=1,
// WheelSearchOrder=1 (LAST_TO_FIRST), WheelScrollDirection=0 (NORMAL),
// ScrollItemScaling=0 (PROPORTIONAL), Debug=0
static RMB_TWEAK: AtomicBool = AtomicBool::new(true);
static WHEEL_TWEAK: AtomicBool = AtomicBool::new(true);
static LMB_TWEAK_WITH_ITEM: AtomicBool = AtomicBool::new(true);
static LMB_TWEAK_WITHOUT_ITEM: AtomicBool = AtomicBool::new(true);
static WHEEL_SEARCH_ORDER: AtomicI32 = AtomicI32::new(1);
static WHEEL_SCROLL_DIRECTION: AtomicI32 = AtomicI32::new(0);
static SCROLL_ITEM_SCALING: AtomicI32 = AtomicI32::new(0);
static DEBUG_MODE: AtomicBool = AtomicBool::new(false);

static BTN_RMB: AtomicI32 = AtomicI32::new(-1);
static BTN_WHEEL: AtomicI32 = AtomicI32::new(-1);
static BTN_LMB_WITH_ITEM: AtomicI32 = AtomicI32::new(-1);
static BTN_LMB_WITHOUT_ITEM: AtomicI32 = AtomicI32::new(-1);
static BTN_SEARCH_ORDER: AtomicI32 = AtomicI32::new(-1);
static BTN_SCROLL_DIRECTION: AtomicI32 = AtomicI32::new(-1);
static BTN_SCROLL_SCALING: AtomicI32 = AtomicI32::new(-1);
static BTN_DEBUG: AtomicI32 = AtomicI32::new(-1);

static OLD_SELECTED_SLOT: AtomicI32 = AtomicI32::new(-1);
static CAN_DO_LMB_DRAG: AtomicBool = AtomicBool::new(false);
static CAN_DO_RMB_DRAG: AtomicBool = AtomicBool::new(false);
static RMB_TWEAK_LEFT_ORIGINAL_SLOT: AtomicBool = AtomicBool::new(false);

fn sync_packed_config() {
    let rmb = RMB_TWEAK.load(Ordering::Relaxed);
    let lmb_with = LMB_TWEAK_WITH_ITEM.load(Ordering::Relaxed);
    let lmb_without = LMB_TWEAK_WITHOUT_ITEM.load(Ordering::Relaxed);
    let wheel = WHEEL_TWEAK.load(Ordering::Relaxed)
        | ((WHEEL_SEARCH_ORDER.load(Ordering::Relaxed) & 1) != 0);
    Diamond::set_mouse_tweaks_config(rmb, lmb_with, lmb_without, WHEEL_TWEAK.load(Ordering::Relaxed));
    let _ = wheel;
}

fn rmb_tweak_maybe_click_slot(slot: i32) {
    if slot < 0 {
        return;
    }
    let carried_count = Diamond::carried_item_count();
    if carried_count <= 0 {
        return;
    }
    if Diamond::is_slot_crafting_output(slot) {
        return;
    }
    let slot_count = Diamond::slot_item_count(slot);
    let slot_max = Diamond::slot_max_stack(slot);
    if slot_count > 0 {
        if !Diamond::are_slots_compatible(-1, slot) {
            return;
        }
        if slot_count >= slot_max {
            return;
        }
    }
    Diamond::container_put_one(slot);
}

#[no_mangle]
pub extern "C" fn dmod_init() {
    BTN_RMB.store(
        Diamond::register_setting_button("mt_rmb", "RMB Tweak: ON"),
        Ordering::Relaxed,
    );
    BTN_WHEEL.store(
        Diamond::register_setting_button("mt_wheel", "Wheel Tweak: ON"),
        Ordering::Relaxed,
    );
    BTN_LMB_WITH_ITEM.store(
        Diamond::register_setting_button("mt_lmb_item", "LMB Tweak With Item: ON"),
        Ordering::Relaxed,
    );
    BTN_LMB_WITHOUT_ITEM.store(
        Diamond::register_setting_button("mt_lmb_shift", "LMB Tweak Without Item: ON"),
        Ordering::Relaxed,
    );
    BTN_SEARCH_ORDER.store(
        Diamond::register_setting_button(
            "mt_wheel_search_order",
            "Wheel Tweak Search Order: Last to First",
        ),
        Ordering::Relaxed,
    );
    BTN_SCROLL_DIRECTION.store(
        Diamond::register_setting_button(
            "mt_wheel_scroll_direction",
            "Scroll Direction: Down to Push, Up to Pull",
        ),
        Ordering::Relaxed,
    );
    BTN_SCROLL_SCALING.store(
        Diamond::register_setting_button(
            "mt_scroll_item_scaling",
            "Scroll Scaling: Multiple Wheel Clicks Move Multiple Items",
        ),
        Ordering::Relaxed,
    );
    BTN_DEBUG.store(
        Diamond::register_setting_button("mt_debug", "Debug Mode: OFF"),
        Ordering::Relaxed,
    );
    sync_packed_config();
    Diamond::log("[Mouse Tweaks] Initialized v2.31 (1:1 MouseTweaks Config & Handlers)");
}

#[no_mangle]
pub extern "C" fn dmod_container_drag(hovered_slot: i32, button: i32, shift_down: i32) -> i32 {
    if button < 0 {
        OLD_SELECTED_SLOT.store(-1, Ordering::Relaxed);
        CAN_DO_LMB_DRAG.store(false, Ordering::Relaxed);
        CAN_DO_RMB_DRAG.store(false, Ordering::Relaxed);
        RMB_TWEAK_LEFT_ORIGINAL_SLOT.store(false, Ordering::Relaxed);
        return 0;
    }

    let old_slot = OLD_SELECTED_SLOT.load(Ordering::Relaxed);
    if old_slot == -1 {
        OLD_SELECTED_SLOT.store(hovered_slot, Ordering::Relaxed);
        let carried_count = Diamond::carried_item_count();
        if button == 0 {
            CAN_DO_LMB_DRAG.store(true, Ordering::Relaxed);
        } else if button == 1 && carried_count > 0 && RMB_TWEAK.load(Ordering::Relaxed) {
            CAN_DO_RMB_DRAG.store(true, Ordering::Relaxed);
            RMB_TWEAK_LEFT_ORIGINAL_SLOT.store(false, Ordering::Relaxed);
        }
        return 0;
    }

    if hovered_slot == old_slot {
        return 0;
    }

    if CAN_DO_RMB_DRAG.load(Ordering::Relaxed)
        && button == 1
        && !RMB_TWEAK_LEFT_ORIGINAL_SLOT.load(Ordering::Relaxed)
    {
        RMB_TWEAK_LEFT_ORIGINAL_SLOT.store(true, Ordering::Relaxed);
        rmb_tweak_maybe_click_slot(old_slot);
    }

    OLD_SELECTED_SLOT.store(hovered_slot, Ordering::Relaxed);

    if hovered_slot < 0 {
        return 0;
    }

    let carried_count = Diamond::carried_item_count();
    let slot_count = Diamond::slot_item_count(hovered_slot);
    let is_output = Diamond::is_slot_crafting_output(hovered_slot);

    if button == 0 {
        if !CAN_DO_LMB_DRAG.load(Ordering::Relaxed) || slot_count <= 0 {
            return 0;
        }
        if carried_count <= 0 {
            if !LMB_TWEAK_WITHOUT_ITEM.load(Ordering::Relaxed) || shift_down == 0 {
                return 0;
            }
            Diamond::container_quick_move(hovered_slot);
            return 1;
        } else {
            if !LMB_TWEAK_WITH_ITEM.load(Ordering::Relaxed) {
                return 0;
            }
            if !Diamond::are_slots_compatible(-1, hovered_slot) {
                return 0;
            }
            if shift_down != 0 {
                Diamond::container_quick_move(hovered_slot);
            } else {
                let max_s = Diamond::carried_max_stack();
                if carried_count + slot_count > max_s {
                    return 0;
                }
                Diamond::container_click(hovered_slot, 0, 0);
                if !is_output {
                    Diamond::container_click(hovered_slot, 0, 0);
                }
            }
            return 1;
        }
    } else if button == 1 {
        if !CAN_DO_RMB_DRAG.load(Ordering::Relaxed) {
            return 0;
        }
        rmb_tweak_maybe_click_slot(hovered_slot);
        return 1;
    }
    0
}

#[no_mangle]
pub extern "C" fn dmod_on_setting_button(btn_id: i32) {
    dmod_settings_click(btn_id);
}

#[no_mangle]
pub extern "C" fn dmod_settings_click(btn_id: i32) {
    if btn_id == BTN_RMB.load(Ordering::Relaxed) {
        let next = !RMB_TWEAK.load(Ordering::Relaxed);
        RMB_TWEAK.store(next, Ordering::Relaxed);
        Diamond::update_setting_button(
            btn_id,
            if next { "RMB Tweak: ON" } else { "RMB Tweak: OFF" },
        );
    } else if btn_id == BTN_WHEEL.load(Ordering::Relaxed) {
        let next = !WHEEL_TWEAK.load(Ordering::Relaxed);
        WHEEL_TWEAK.store(next, Ordering::Relaxed);
        Diamond::update_setting_button(
            btn_id,
            if next { "Wheel Tweak: ON" } else { "Wheel Tweak: OFF" },
        );
    } else if btn_id == BTN_LMB_WITH_ITEM.load(Ordering::Relaxed) {
        let next = !LMB_TWEAK_WITH_ITEM.load(Ordering::Relaxed);
        LMB_TWEAK_WITH_ITEM.store(next, Ordering::Relaxed);
        Diamond::update_setting_button(
            btn_id,
            if next {
                "LMB Tweak With Item: ON"
            } else {
                "LMB Tweak With Item: OFF"
            },
        );
    } else if btn_id == BTN_LMB_WITHOUT_ITEM.load(Ordering::Relaxed) {
        let next = !LMB_TWEAK_WITHOUT_ITEM.load(Ordering::Relaxed);
        LMB_TWEAK_WITHOUT_ITEM.store(next, Ordering::Relaxed);
        Diamond::update_setting_button(
            btn_id,
            if next {
                "LMB Tweak Without Item: ON"
            } else {
                "LMB Tweak Without Item: OFF"
            },
        );
    } else if btn_id == BTN_SEARCH_ORDER.load(Ordering::Relaxed) {
        let next = if WHEEL_SEARCH_ORDER.load(Ordering::Relaxed) == 0 { 1 } else { 0 };
        WHEEL_SEARCH_ORDER.store(next, Ordering::Relaxed);
        let label = if next == 0 {
            "Wheel Tweak Search Order: First to Last"
        } else {
            "Wheel Tweak Search Order: Last to First"
        };
        Diamond::update_setting_button(btn_id, label);
        Diamond::kv_set("WheelSearchOrder", if next == 0 { "0" } else { "1" });
    } else if btn_id == BTN_SCROLL_DIRECTION.load(Ordering::Relaxed) {
        let next = (WHEEL_SCROLL_DIRECTION.load(Ordering::Relaxed) + 1) % 4;
        WHEEL_SCROLL_DIRECTION.store(next, Ordering::Relaxed);
        let label = match next {
            0 => "Scroll Direction: Down to Push, Up to Pull",
            1 => "Scroll Direction: Up to Push, Down to Pull",
            2 => "Scroll Direction: Inventory Position Aware",
            _ => "Scroll Direction: Inventory Position Aware, Inverted",
        };
        Diamond::update_setting_button(btn_id, label);
        Diamond::kv_set(
            "WheelScrollDirection",
            match next {
                0 => "0",
                1 => "1",
                2 => "2",
                _ => "3",
            },
        );
    } else if btn_id == BTN_SCROLL_SCALING.load(Ordering::Relaxed) {
        let next = if SCROLL_ITEM_SCALING.load(Ordering::Relaxed) == 0 { 1 } else { 0 };
        SCROLL_ITEM_SCALING.store(next, Ordering::Relaxed);
        let label = if next == 0 {
            "Scroll Scaling: Multiple Wheel Clicks Move Multiple Items"
        } else {
            "Scroll Scaling: Always Move One Item (macOS Compatibility)"
        };
        Diamond::update_setting_button(btn_id, label);
        Diamond::kv_set("ScrollItemScaling", if next == 0 { "0" } else { "1" });
    } else if btn_id == BTN_DEBUG.load(Ordering::Relaxed) {
        let next = !DEBUG_MODE.load(Ordering::Relaxed);
        DEBUG_MODE.store(next, Ordering::Relaxed);
        Diamond::update_setting_button(
            btn_id,
            if next { "Debug Mode: ON" } else { "Debug Mode: OFF" },
        );
        Diamond::kv_set("Debug", if next { "1" } else { "0" });
        if next {
            Diamond::log("[Mouse Tweaks] Debug mode enabled.");
        }
    }
    sync_packed_config();
}
