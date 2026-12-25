use std::alloc::{alloc, dealloc, Layout};
use std::sync::atomic::{AtomicBool, Ordering};

#[link(wasm_import_module = "diamond")]
extern "C" {
    fn log(ptr: *const u8, len: i32);
    fn get_api_version_str(out_ptr: *mut u8, out_cap: i32) -> i32;
    fn get_fps() -> i32;
    fn is_in_world() -> i32;
    fn hud_rect(x: f32, y: f32, w: f32, h: f32, argb: i32);
    fn hud_text(x: f32, y: f32, ptr: *const u8, len: i32, argb: i32, scale: f32);
    fn config_get_str(key_ptr: *const u8, key_len: i32, out_ptr: *mut u8, out_cap: i32) -> i32;
}

static SHOW_HUD_BADGE: AtomicBool = AtomicBool::new(true);

fn log_str(msg: &str) {
    unsafe { log(msg.as_ptr(), msg.len() as i32) };
}

fn read_setting_bool(key: &str, default: bool) -> bool {
    let mut buf = [0u8; 16];
    let n = unsafe { config_get_str(key.as_ptr(), key.len() as i32, buf.as_mut_ptr(), buf.len() as i32) };
    if n <= 0 {
        return default;
    }
    let val = core::str::from_utf8(&buf[..n as usize]).unwrap_or("");
    matches!(val, "1" | "true" | "TRUE" | "yes")
}

#[no_mangle]
pub extern "C" fn dmod_alloc(size: i32) -> i32 {
    if size <= 0 {
        return 0;
    }
    let Ok(layout) = Layout::from_size_align(size as usize, 8) else {
        return 0;
    };
    unsafe { alloc(layout) as i32 }
}

#[no_mangle]
pub extern "C" fn dmod_dealloc(ptr: i32, size: i32) {
    if ptr == 0 || size <= 0 {
        return;
    }
    if let Ok(layout) = Layout::from_size_align(size as usize, 8) {
        unsafe { dealloc(ptr as *mut u8, layout) };
    }
}

#[no_mangle]
pub extern "C" fn dmod_pre_launch() {
    log_str("example_rust_mod: dmod_pre_launch()");
}

#[no_mangle]
pub extern "C" fn dmod_init() {
    let mut ver_buf = [0u8; 32];
    let n = unsafe { get_api_version_str(ver_buf.as_mut_ptr(), ver_buf.len() as i32) };
    let ver = if n > 0 { core::str::from_utf8(&ver_buf[..n as usize]).unwrap_or("1.0.1.00") } else { "1.0.1.00" };
    SHOW_HUD_BADGE.store(read_setting_bool("show_hud_badge", true), Ordering::Relaxed);
    log_str(&format!("example_rust_mod: initialized on DiamondAPI {ver}"));
}

#[no_mangle]
pub extern "C" fn dmod_on_instance_load() {
    SHOW_HUD_BADGE.store(read_setting_bool("show_hud_badge", true), Ordering::Relaxed);
}

#[no_mangle]
pub extern "C" fn dmod_on_setting_changed(_key_ptr: i32, _key_len: i32, _val_ptr: i32, _val_len: i32) {
    SHOW_HUD_BADGE.store(read_setting_bool("show_hud_badge", true), Ordering::Relaxed);
}

#[no_mangle]
pub extern "C" fn dmod_tick() {}

#[no_mangle]
pub extern "C" fn dmod_hud(_screen_w: f32, _screen_h: f32) {
    if unsafe { is_in_world() } == 0 || !SHOW_HUD_BADGE.load(Ordering::Relaxed) {
        return;
    }
    let fps = unsafe { get_fps() };
    let text = format!("DiamondMod | {} FPS", fps);
    unsafe {
        hud_rect(8.0, 8.0, 140.0, 20.0, 0xCC0B_0B0Fu32 as i32);
        hud_text(14.0, 13.0, text.as_ptr(), text.len() as i32, 0xFFFF_FFFFu32 as i32, 1.0);
    }
}
