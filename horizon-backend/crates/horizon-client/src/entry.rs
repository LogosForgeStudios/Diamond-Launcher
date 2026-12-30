//! Startup shared by the gameplay library and its executable.
use crate::{crash, game, logging};

#[derive(Clone, Debug)]
pub enum AndroidInputEvent {
    Key { key: String, pressed: bool },
    MouseButton { button: i32, pressed: bool },
    CursorDelta { dx: f32, dy: f32 },
    CursorPos { x: f32, y: f32 },
    Scroll { dx: f32, dy: f32 },
    Touch { action: i32, x: f32, y: f32, dx: f32, dy: f32 },
    TextCommit { text: String },
    ImeSetComposing { text: String, new_cursor_position: i32 },
    ImeSetComposingRegion { start_utf16: i32, end_utf16: i32 },
    ImeFinishComposing,
    ImeCommitText { text: String, new_cursor_position: i32 },
    ImeDeleteSurrounding { before_utf16: i32, after_utf16: i32 },
    ImeSetSelection { start_utf16: i32, end_utf16: i32 },
    ImeContextMenuAction { action_id: i32 },
    DismissIme,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AndroidImeSnapshot {
    pub text: String,
    pub sel_start: i32,
    pub sel_end: i32,
    pub comp_start: i32,
    pub comp_end: i32,
    pub max_length: i32,
    pub multiline: bool,
    pub revision: u64,
}

impl Default for AndroidImeSnapshot {
    fn default() -> Self {
        Self {
            text: String::new(),
            sel_start: 0,
            sel_end: 0,
            comp_start: -1,
            comp_end: -1,
            max_length: 256,
            multiline: false,
            revision: 0,
        }
    }
}

static ANDROID_IME_SNAPSHOT: std::sync::Mutex<AndroidImeSnapshot> =
    std::sync::Mutex::new(AndroidImeSnapshot {
        text: String::new(),
        sel_start: 0,
        sel_end: 0,
        comp_start: -1,
        comp_end: -1,
        max_length: 256,
        multiline: false,
        revision: 0,
    });

static ANDROID_IME_REVISION: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);

pub fn update_android_ime_snapshot(
    text: &str,
    sel_start: i32,
    sel_end: i32,
    comp_start: i32,
    comp_end: i32,
    max_length: i32,
    multiline: bool,
) {
    if let Ok(mut snap) = ANDROID_IME_SNAPSHOT.lock() {
        if snap.text != text
            || snap.sel_start != sel_start
            || snap.sel_end != sel_end
            || snap.comp_start != comp_start
            || snap.comp_end != comp_end
            || snap.max_length != max_length
            || snap.multiline != multiline
        {
            snap.text.clear();
            snap.text.push_str(text);
            snap.sel_start = sel_start;
            snap.sel_end = sel_end;
            snap.comp_start = comp_start;
            snap.comp_end = comp_end;
            snap.max_length = max_length;
            snap.multiline = multiline;
            let next_rev = ANDROID_IME_REVISION
                .fetch_add(1, std::sync::atomic::Ordering::AcqRel)
                .wrapping_add(1);
            snap.revision = next_rev;
        }
    }
}

pub fn clear_android_ime_snapshot() {
    update_android_ime_snapshot("", 0, 0, -1, -1, 256, false);
}

pub fn android_ime_revision() -> u64 {
    ANDROID_IME_REVISION.load(std::sync::atomic::Ordering::Acquire)
}

pub fn android_ime_snapshot() -> AndroidImeSnapshot {
    ANDROID_IME_SNAPSHOT
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default()
}

static ANDROID_INPUT_QUEUE: std::sync::Mutex<std::collections::VecDeque<AndroidInputEvent>> =
    std::sync::Mutex::new(std::collections::VecDeque::new());

static ANDROID_CURSOR_CAPTURED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn set_android_cursor_captured(captured: bool) {
    ANDROID_CURSOR_CAPTURED.store(captured, std::sync::atomic::Ordering::Relaxed);
}

pub fn is_android_cursor_captured() -> bool {
    ANDROID_CURSOR_CAPTURED.load(std::sync::atomic::Ordering::Relaxed)
}

static ANDROID_IME_WANTED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

static ANDROID_IME_TEXT_FOCUSED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn set_android_ime_wanted(wanted: bool) {
    ANDROID_IME_TEXT_FOCUSED.store(wanted, std::sync::atomic::Ordering::Relaxed);
    if !wanted {
        ANDROID_IME_WANTED.store(false, std::sync::atomic::Ordering::Relaxed);
    }
}

pub fn request_android_ime_from_user_tap() {
    if ANDROID_IME_TEXT_FOCUSED.load(std::sync::atomic::Ordering::Relaxed) {
        ANDROID_IME_WANTED.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

pub fn dismiss_android_ime() {
    ANDROID_IME_WANTED.store(false, std::sync::atomic::Ordering::Relaxed);
}

pub fn is_android_ime_wanted() -> bool {
    ANDROID_IME_WANTED.load(std::sync::atomic::Ordering::Relaxed)
}

static ANDROID_BOOT_DRAWN: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn set_android_boot_drawn(drawn: bool) {
    ANDROID_BOOT_DRAWN.store(drawn, std::sync::atomic::Ordering::Relaxed);
}

pub fn is_android_boot_drawn() -> bool {
    ANDROID_BOOT_DRAWN.load(std::sync::atomic::Ordering::Relaxed)
}

static ANDROID_GAME_LOADED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn set_android_game_loaded(loaded: bool) {
    ANDROID_GAME_LOADED.store(loaded, std::sync::atomic::Ordering::Relaxed);
}

pub fn is_android_game_loaded() -> bool {
    ANDROID_GAME_LOADED.load(std::sync::atomic::Ordering::Relaxed)
}

static ANDROID_RESOLUTION_SCALE: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(100);
static ANDROID_RESOLUTION_SCALE_DIRTY: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn set_android_resolution_scale(scale_percent: u32) {
    ANDROID_RESOLUTION_SCALE.store(
        scale_percent.clamp(10, 200),
        std::sync::atomic::Ordering::Relaxed,
    );
    ANDROID_RESOLUTION_SCALE_DIRTY.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub fn android_resolution_scale() -> u32 {
    ANDROID_RESOLUTION_SCALE
        .load(std::sync::atomic::Ordering::Relaxed)
        .clamp(10, 200)
}

pub fn take_android_resolution_scale() -> Option<u32> {
    if ANDROID_RESOLUTION_SCALE_DIRTY.swap(false, std::sync::atomic::Ordering::Relaxed) {
        Some(android_resolution_scale())
    } else {
        None
    }
}

static ANDROID_EXIT_CODE: std::sync::atomic::AtomicI32 =
    std::sync::atomic::AtomicI32::new(0);

pub fn android_exit_code() -> i32 {
    ANDROID_EXIT_CODE.load(std::sync::atomic::Ordering::Acquire)
}

static ANDROID_HUD_HIDDEN: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn set_android_hud_hidden(hidden: bool) {
    ANDROID_HUD_HIDDEN.store(hidden, std::sync::atomic::Ordering::Relaxed);
}

pub fn is_android_hud_hidden() -> bool {
    ANDROID_HUD_HIDDEN.load(std::sync::atomic::Ordering::Relaxed)
}

static ANDROID_HARDWARE_KEYBOARD: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn set_android_hardware_keyboard(connected: bool) {
    ANDROID_HARDWARE_KEYBOARD.store(connected, std::sync::atomic::Ordering::Relaxed);
}

pub fn is_android_hardware_keyboard() -> bool {
    ANDROID_HARDWARE_KEYBOARD.load(std::sync::atomic::Ordering::Relaxed)
}

static ANDROID_IME_INSET_PERMILLE: std::sync::atomic::AtomicI32 =
    std::sync::atomic::AtomicI32::new(0);

pub fn set_android_ime_inset_permille(permille: i32) {
    ANDROID_IME_INSET_PERMILLE.store(permille.clamp(0, 10_000), std::sync::atomic::Ordering::Relaxed);
}

pub fn android_ime_inset_permille() -> i32 {
    ANDROID_IME_INSET_PERMILLE.load(std::sync::atomic::Ordering::Relaxed)
}

static ANDROID_HARDWARE_MOUSE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn set_android_hardware_mouse(connected: bool) {
    ANDROID_HARDWARE_MOUSE.store(connected, std::sync::atomic::Ordering::Relaxed);
}

pub fn is_android_hardware_mouse() -> bool {
    ANDROID_HARDWARE_MOUSE.load(std::sync::atomic::Ordering::Relaxed)
}

static ANDROID_POINTER_STYLE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static ANDROID_POINTER_SIZE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(100);
static ANDROID_POINTER_OPACITY: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(95);
static ANDROID_POINTER_COLOR: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0xFFFFFF);

pub fn set_android_pointer_config(style_id: u32, size_percent: u32, opacity_percent: u32, color_rgb: u32) {
    ANDROID_POINTER_STYLE.store(style_id, std::sync::atomic::Ordering::Relaxed);
    ANDROID_POINTER_SIZE.store(size_percent.clamp(50, 220), std::sync::atomic::Ordering::Relaxed);
    ANDROID_POINTER_OPACITY.store(opacity_percent.clamp(25, 100), std::sync::atomic::Ordering::Relaxed);
    ANDROID_POINTER_COLOR.store(color_rgb & 0x00FF_FFFF, std::sync::atomic::Ordering::Relaxed);
}

pub fn android_pointer_config() -> (u32, u32, u32, u32) {
    (
        ANDROID_POINTER_STYLE.load(std::sync::atomic::Ordering::Relaxed),
        ANDROID_POINTER_SIZE.load(std::sync::atomic::Ordering::Relaxed),
        ANDROID_POINTER_OPACITY.load(std::sync::atomic::Ordering::Relaxed),
        ANDROID_POINTER_COLOR.load(std::sync::atomic::Ordering::Relaxed),
    )
}

struct AndroidGamepadFeed {
    buttons: u32,
    pending_buttons: u32,
    left: [f32; 2],
    right: [f32; 2],
    triggers: [f32; 2],
    pending_triggers: [f32; 2],
    family: u32,
    connected: bool,
    settings_dirty: bool,
    look_sensitivity: f32,
    invert_y: bool,
    deadzone: f32,
    cursor_speed: f32,
}

impl Default for AndroidGamepadFeed {
    fn default() -> Self {
        Self {
            buttons: 0,
            pending_buttons: 0,
            left: [0.0, 0.0],
            right: [0.0, 0.0],
            triggers: [0.0, 0.0],
            pending_triggers: [0.0, 0.0],
            family: 0,
            connected: false,
            settings_dirty: false,
            look_sensitivity: 0.5,
            invert_y: false,
            deadzone: 0.15,
            cursor_speed: 1.0,
        }
    }
}

static ANDROID_GAMEPAD_FEED: std::sync::OnceLock<std::sync::Mutex<AndroidGamepadFeed>> =
    std::sync::OnceLock::new();
static ANDROID_GAMEPAD_CONNECTED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
static ANDROID_GAMEPAD_LAST_BUTTONS: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(0);

fn android_gamepad_mutex() -> &'static std::sync::Mutex<AndroidGamepadFeed> {
    ANDROID_GAMEPAD_FEED.get_or_init(|| std::sync::Mutex::new(AndroidGamepadFeed::default()))
}

pub fn is_android_gamepad_connected() -> bool {
    ANDROID_GAMEPAD_CONNECTED.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn set_android_gamepad_state(
    buttons: u32,
    lx: f32,
    ly: f32,
    rx: f32,
    ry: f32,
    lt: f32,
    rt: f32,
    family: u32,
    connected: bool,
) {
    let prev_connected = ANDROID_GAMEPAD_CONNECTED.swap(connected, std::sync::atomic::Ordering::Relaxed);
    let prev_buttons = ANDROID_GAMEPAD_LAST_BUTTONS.swap(if connected { buttons } else { 0 }, std::sync::atomic::Ordering::Relaxed);
    let sticks_centered = lx == 0.0 && ly == 0.0 && rx == 0.0 && ry == 0.0 && lt == 0.0 && rt == 0.0;
    let discrete_change = prev_connected != connected || prev_buttons != buttons || sticks_centered;
    // Never stall the Android UI thread on high-frequency analog stick MotionEvents if the
    // game loop currently holds the lock; only block on discrete button/connection transitions.
    let guard = if discrete_change {
        Some(android_gamepad_mutex().lock().unwrap_or_else(|e| e.into_inner()))
    } else {
        match android_gamepad_mutex().try_lock() {
            Ok(g) => Some(g),
            Err(std::sync::TryLockError::Poisoned(e)) => Some(e.into_inner()),
            Err(std::sync::TryLockError::WouldBlock) => None,
        }
    };
    if let Some(mut feed) = guard {
        let newly_pressed = buttons & !feed.buttons;
        feed.pending_buttons |= newly_pressed;
        let lt_c = if lt.is_finite() { lt.clamp(0.0, 1.0) } else { 0.0 };
        let rt_c = if rt.is_finite() { rt.clamp(0.0, 1.0) } else { 0.0 };
        if lt_c >= 0.45 && feed.triggers[0] < 0.45 {
            feed.pending_triggers[0] = feed.pending_triggers[0].max(lt_c);
        }
        if rt_c >= 0.45 && feed.triggers[1] < 0.45 {
            feed.pending_triggers[1] = feed.pending_triggers[1].max(rt_c);
        }
        feed.buttons = buttons;
        feed.left = [
            if lx.is_finite() { lx.clamp(-1.0, 1.0) } else { 0.0 },
            if ly.is_finite() { ly.clamp(-1.0, 1.0) } else { 0.0 },
        ];
        feed.right = [
            if rx.is_finite() { rx.clamp(-1.0, 1.0) } else { 0.0 },
            if ry.is_finite() { ry.clamp(-1.0, 1.0) } else { 0.0 },
        ];
        feed.triggers = [lt_c, rt_c];
        feed.family = family;
        feed.connected = connected;
        if !connected {
            feed.buttons = 0;
            feed.pending_buttons = 0;
            feed.left = [0.0, 0.0];
            feed.right = [0.0, 0.0];
            feed.triggers = [0.0, 0.0];
            feed.pending_triggers = [0.0, 0.0];
        }
    }
}

pub fn set_android_gamepad_settings(
    look_sensitivity: f32,
    invert_y: bool,
    deadzone: f32,
    cursor_speed: f32,
) {
    let mut feed = android_gamepad_mutex().lock().unwrap_or_else(|e| e.into_inner());
    {
        feed.look_sensitivity = if look_sensitivity.is_finite() {
            look_sensitivity.clamp(0.1, 3.0)
        } else {
            0.5
        };
        feed.invert_y = invert_y;
        feed.deadzone = if deadzone.is_finite() {
            deadzone.clamp(0.0, 0.45)
        } else {
            0.0
        };
        feed.cursor_speed = if cursor_speed.is_finite() {
            cursor_speed.clamp(0.3, 3.0)
        } else {
            1.0
        };
        feed.settings_dirty = true;
    }
}

pub fn poll_android_gamepad_state() -> Option<(horizon_client::gamepad::PadState, u32)> {
    if !ANDROID_GAMEPAD_CONNECTED.load(std::sync::atomic::Ordering::Relaxed)
        && ANDROID_GAMEPAD_LAST_BUTTONS.load(std::sync::atomic::Ordering::Relaxed) == 0
    {
        return None;
    }
    let mut feed = android_gamepad_mutex().lock().unwrap_or_else(|e| e.into_inner());
    if !feed.connected && feed.buttons == 0 && feed.pending_buttons == 0 {
        return None;
    }
    let pending_b = std::mem::take(&mut feed.pending_buttons);
    let pending_t = std::mem::take(&mut feed.pending_triggers);
    let state = horizon_client::gamepad::PadState {
        buttons: feed.buttons | pending_b,
        left: feed.left,
        right: feed.right,
        triggers: [
            feed.triggers[0].max(pending_t[0]),
            feed.triggers[1].max(pending_t[1]),
        ],
    };
    Some((state, feed.family))
}

pub fn take_android_gamepad_settings() -> Option<(f32, bool, f32, f32)> {
    let mut feed = android_gamepad_mutex().lock().unwrap_or_else(|e| e.into_inner());
    if !feed.settings_dirty {
        return None;
    }
    feed.settings_dirty = false;
    Some((
        feed.look_sensitivity,
        feed.invert_y,
        feed.deadzone,
        feed.cursor_speed,
    ))
}

pub fn set_android_builtin_shader(enabled: bool, strength_or_mask: u32) {
    if !enabled {
        horizon_client_render::gfx::set_shader_custom_mask(0);
    } else if (strength_or_mask & 1) != 0 || strength_or_mask >= 8 {
        horizon_client_render::gfx::set_shader_custom_mask(strength_or_mask | 1);
    } else {
        let strength = (strength_or_mask.clamp(0, 100) as f32) / 100.0;
        horizon_client_render::gfx::set_builtin_shader(true, strength);
    }
}

pub fn push_android_input(event: AndroidInputEvent) {
    if matches!(&event, AndroidInputEvent::DismissIme) {
        dismiss_android_ime();
    }
    if let Ok(mut queue) = ANDROID_INPUT_QUEUE.lock() {
        match &event {
            AndroidInputEvent::CursorPos { x, y } => {
                for existing in queue.iter_mut().rev() {
                    if let AndroidInputEvent::CursorPos { x: ex, y: ey } = existing {
                        *ex = *x;
                        *ey = *y;
                        return;
                    }
                    if matches!(existing, AndroidInputEvent::MouseButton { .. } | AndroidInputEvent::Touch { .. }) {
                        break;
                    }
                }
            }
            AndroidInputEvent::CursorDelta { dx, dy } => {
                if let Some(AndroidInputEvent::CursorDelta { dx: edx, dy: edy }) = queue.back_mut() {
                    *edx += *dx;
                    *edy += *dy;
                    return;
                }
            }
            AndroidInputEvent::Touch { action: 1, x, y, dx, dy } => {
                if let Some(AndroidInputEvent::Touch { action: 1, x: ex, y: ey, dx: edx, dy: edy }) = queue.back_mut() {
                    *ex = *x;
                    *ey = *y;
                    *edx += *dx;
                    *edy += *dy;
                    return;
                }
            }
            _ => {}
        }
        if queue.len() > 512 {
            queue.pop_front();
        }
        queue.push_back(event);
    }
}

pub fn drain_android_inputs() -> Vec<AndroidInputEvent> {
    if let Ok(mut queue) = ANDROID_INPUT_QUEUE.lock() {
        queue.drain(..).collect()
    } else {
        Vec::new()
    }
}

/// The app handle the system passes `android_main` (`horizon-android-jni`),
/// kept for the event loop the game builds when it opens a window.
#[cfg(target_os = "android")]
static ANDROID_APP: std::sync::Mutex<Option<winit::platform::android::activity::AndroidApp>> =
    std::sync::Mutex::new(None);

/// Give the game the `AndroidApp` its window needs (Android only; `android_main` calls it).
#[cfg(target_os = "android")]
pub fn set_android_app(app: winit::platform::android::activity::AndroidApp) {
    if let Ok(mut guard) = ANDROID_APP.lock() {
        *guard = Some(app);
    }
}

/// The event loop every window path runs on.
///
/// On Android winit must be given the app from `android_main`, and a process
/// builds its event loop only once, so all paths build theirs through this.
/// Off Android it is `EventLoop::new()`.
pub fn event_loop(
) -> std::result::Result<winit::event_loop::EventLoop<()>, winit::error::EventLoopError> {
    let mut builder = winit::event_loop::EventLoop::builder();
    #[cfg(target_os = "android")]
    if let Ok(guard) = ANDROID_APP.lock()
        && let Some(app) = guard.as_ref()
    {
        use winit::platform::android::EventLoopBuilderExtAndroid;
        builder.with_android_app(app.clone());
    }
    builder.build()
}

/// Start the game. The executable supplies the allocator and retains the mod API marker.
pub fn main() {
    main_with(Default::default());
}

/// Start the game with trait mods in dispatch order.
pub fn main_with(mods: crate::mod_api::Mods) {
    // First: a trait injection into anything below (logging, the crash handler) calls its mod.
    if crate::mod_api::MODS.set(mods).is_err() {
        log::warn!("Trait mods already installed; ignoring the second list");
    }
    horizon_threads::configure_allocator();
    // The platform's features the dedicated server loads from server.toml, through the engine's hooks.
    horizon_chat_filter::install();
    crate::horizon_look::give();
    // OptiFine's and Polytone's pack formats (platform, docs/layers.md), before any pack loads.
    horizon_client::pack_formats::install();
    // horizon-extras (docs/forking.md): without the feature, no Horizon Settings or Mods page.
    horizon_client::options_ui::HORIZON_EXTRAS
        .store(true, std::sync::atomic::Ordering::Relaxed);
    horizon_client::telemetry::mark_start();
    // Opt-in telemetry keeps each crash report (docs/telemetry.md), whatever the mode.
    crash::on_report(horizon_client::telemetry::keep_crash);
    // Crates above the engine registered their hooks before this (horizon-official's `main`),
    // then the Horizon parts still in this crate; none registers after this point.
    game::player_hooks::register();
    horizon_hooks::engine::seal();
    // The text crates ship (`horizon_hooks::lang`), loaded with the game's own languages.
    horizon_client::lang::install_crate_files(horizon_hooks::lang::engine::all());
    horizon_client::spans::startup::init(std::time::Instant::now());
    let args: Vec<String> = std::env::args().skip(1).collect();
    let game_args = args.iter().take_while(|a| *a != "--dedicated");
    let help = game_args
        .clone()
        .any(|a| a == "--help" || a == "-h" || a == "--launch-api");
    // --home before the log opens in it.
    if let Some(dir) = game_args.clone().skip_while(|a| *a != "--home").nth(1) {
        logging::set_game_home(std::path::absolute(dir).unwrap_or_else(|_| dir.into()));
    }
    // The dedicated server logs in its own folder (--game-dir's), as vanilla's does; the game in its home.
    let (home, side, thread) = if args.iter().any(|a| a == "--dedicated") {
        let folder = game_args
            .clone()
            .skip_while(|a| *a != "--game-dir" && *a != "--gameDir")
            .nth(1)
            .and_then(|dir| std::path::absolute(dir).ok())
            .unwrap_or_else(|| ".".into());
        (folder, "server", "Server thread")
    } else {
        // --player-dir too (a game's, not a server's): a player of a shared game folder keeps
        // its log and crash reports in its own; crash telemetry stays with the home's consent.
        if let Some(dir) = game_args
            .clone()
            .skip_while(|a| *a != "--player-dir")
            .nth(1)
        {
            logging::set_player_dir(std::path::absolute(dir).unwrap_or_else(|_| dir.into()));
        }
        (logging::game_home(), "client", "Render thread")
    };
    // Before the log opens, so a mod's injection hears its first lines.
    logging::set_line_hook(crate::native_client_hooks::native_log_line);
    if !help {
        logging::init(
            logging::player_dir_override().unwrap_or(home.as_path()),
            thread,
        );
        // The log's first line names the build, so a bug report that carries the log says which one it was.
        log::info!("Horizon {}", crash::version());
        crash::install(home.clone(), side);
    }
    let renderers = crate::mod_api::mods()
        .iter()
        .filter_map(|m| m.render())
        .collect();
    if crate::gfx::native_render::install(renderers).is_err() {
        log::warn!("Trait renderers already installed; keeping the first list");
    }
    if horizon_world::native_load_hooks::install(
        horizon_world::native_load_hooks::NativeLoadHooks {
            loot_table_load: |id, table| {
                crate::mod_api::dispatch_loot_table_load(crate::mod_api::mods(), id, table);
            },
            modify_default_components: |item, components| {
                crate::mod_api::dispatch_modify_default_components(
                    crate::mod_api::mods(),
                    item,
                    components,
                );
            },
            loot_function: |kind, data, ctx, stack| {
                crate::mod_api::dispatch_loot_function(
                    crate::mod_api::mods(),
                    kind,
                    data,
                    ctx,
                    stack,
                );
            },
            loot_condition: |kind, data, ctx, holds| {
                crate::mod_api::dispatch_loot_condition(
                    crate::mod_api::mods(),
                    kind,
                    data,
                    ctx,
                    holds,
                );
            },
        },
    )
    .is_err()
    {
        log::warn!("Native data-load hooks already installed; keeping the first callbacks");
    }
    if horizon_world::worldgen::native_generate::install(
        horizon_world::worldgen::native_generate::NativeGenerateHooks {
            chunk_generate: |dimension, chunk, seed, flat, chunk_out, generate| {
                crate::mod_api::dispatch_chunk_generate(
                    crate::mod_api::mods(),
                    dimension,
                    chunk,
                    seed,
                    flat,
                    chunk_out,
                    generate,
                );
            },
            lod_column: |dimension, column, seed, flat, column_out| {
                crate::mod_api::dispatch_lod_column(
                    crate::mod_api::mods(),
                    dimension,
                    column,
                    seed,
                    flat,
                    column_out,
                );
            },
        },
    )
    .is_err()
    {
        log::warn!("Native generation hooks already installed; keeping the first callbacks");
    }
    if crate::native_client_hooks::install(crate::native_client_hooks::NativeClientHooks {
        menu_slot_rules: |menu, slot, stack, may_place, max_stack| {
            crate::mod_api::dispatch_menu_slot_rules(
                crate::mod_api::mods(),
                menu,
                slot,
                stack,
                may_place,
                max_stack,
            );
        },
        player_chat: |player, name, message, replies, cancel| {
            crate::mod_api::dispatch_player_chat(
                crate::mod_api::mods(),
                player,
                name,
                message,
                replies,
                cancel,
            );
        },
        player_chat_v2: |player, name, level, message, replies, cancel| {
            crate::mod_api::dispatch_player_chat_v2(
                crate::mod_api::mods(),
                player,
                name,
                level,
                message,
                replies,
                cancel,
            );
        },
        chat_decorate: |player, name, message, decorated| {
            crate::mod_api::dispatch_chat_decorate(
                crate::mod_api::mods(),
                player,
                name,
                message,
                decorated,
            );
        },
        sound_play: |sound, volume, pitch, cancel| {
            crate::mod_api::dispatch_sound_play(
                crate::mod_api::mods(),
                sound,
                volume,
                pitch,
                cancel,
            );
        },
        living_heal: |entity, amount, cancel| {
            crate::mod_api::dispatch_living_heal(crate::mod_api::mods(), entity, amount, cancel);
        },
        living_breathe: |entity, kind, can_breathe, consume, refill| {
            crate::mod_api::dispatch_living_breathe(
                crate::mod_api::mods(),
                entity,
                kind,
                can_breathe,
                consume,
                refill,
            );
        },
        living_drown: |entity, kind, is_drowning, damage_amount, bubble_count, cancel| {
            crate::mod_api::dispatch_living_drown(
                crate::mod_api::mods(),
                entity,
                kind,
                is_drowning,
                damage_amount,
                bubble_count,
                cancel,
            );
        },
        living_fall: |entity, kind, distance, multiplier, cancel| {
            crate::mod_api::dispatch_living_fall(
                crate::mod_api::mods(),
                entity,
                kind,
                distance,
                multiplier,
                cancel,
            );
        },
        living_jump: |entity, kind| {
            crate::mod_api::dispatch_living_jump(crate::mod_api::mods(), entity, kind);
        },
        living_death_message: |entity, kind, message| {
            crate::mod_api::dispatch_living_death_message(
                crate::mod_api::mods(),
                entity,
                kind,
                message,
            );
        },
        register_goals: |mob| {
            crate::mod_api::dispatch_register_goals(crate::mod_api::mods(), mob);
        },
        player_pre_login: |player, name, address, defer| {
            crate::mod_api::dispatch_player_pre_login(
                crate::mod_api::mods(),
                player,
                name,
                address,
                defer,
            );
        },
        player_profile: |player, name, properties| {
            crate::mod_api::dispatch_player_profile(
                crate::mod_api::mods(),
                player,
                name,
                properties,
            );
        },
        ingredient: |kind, data, items| {
            crate::mod_api::dispatch_ingredient(crate::mod_api::mods(), kind, data, items);
        },
        ingredient_test: |kind, data, stack, accept| {
            crate::mod_api::dispatch_ingredient_test(
                crate::mod_api::mods(),
                kind,
                data,
                stack,
                accept,
            );
        },
        log_line: |level, thread, message, line| {
            crate::mod_api::dispatch_log_line(crate::mod_api::mods(), level, thread, message, line);
        },
        handshake: |address, host, intent, cancel, reason| {
            crate::mod_api::dispatch_handshake(
                crate::mod_api::mods(),
                address,
                host,
                intent,
                reason,
                cancel,
            );
        },
    })
    .is_err()
    {
        log::warn!("Native client hooks already installed; keeping the first callbacks");
    }
    if horizon_client::sound_engine::install_playback_hook(
        horizon_client::sound_playback::native_sound_play,
    )
    .is_err()
    {
        log::warn!("Native sound hook already installed; keeping the first callback");
    }
    raise_open_file_limit();
    if let Err(error) = game::run_with() {
        // A bad command line is the caller's mistake, not a crash: no report.
        let usage = error.is::<game::UsageError>();
        log::error!("Horizon: {error}");
        logging::flush();
        // The report's path is the last line on stderr (crash::SAVED_LINE).
        if !help && !usage {
            let summary_dir = home.join("crash-reports");
            let _ = std::fs::create_dir_all(&summary_dir);
            let _ = std::fs::write(
                summary_dir.join("last_crash_summary.txt"),
                format!("Horizon Fatal Error:\n{error}"),
            );
            crash::report_error(&home, side, &*error);
        }
        // Started from Explorer, the console window closes with the game:
        // keep the message on screen until it is read.
        #[cfg(windows)]
        if std::io::IsTerminal::is_terminal(&std::io::stdin()) {
            eprintln!("Press Enter to close.");
            let _ = std::io::stdin().read_line(&mut String::new());
        }
        let code = if usage {
            game::exit_code::USAGE
        } else {
            game::exit_code::ERROR
        };
        #[cfg(target_os = "android")]
        {
            horizon_client::audio::shutdown_android_audio();
            ANDROID_EXIT_CODE.store(code, std::sync::atomic::Ordering::SeqCst);
            return;
        }
        #[cfg(not(target_os = "android"))]
        std::process::exit(code);
    }
    #[cfg(target_os = "android")]
    horizon_client::audio::shutdown_android_audio();
    horizon_hooks::engine::shutdown();
    logging::flush();
}

/// The JVM raises its open-file limit to the hard limit as it starts
/// (`-XX:+MaxFDLimit`, on by default), so a vanilla server may hold as many
/// sockets and region files as the host allows, not the soft default (often
/// 1024 in a container). The same here; macOS caps it at `OPEN_MAX`, as the
/// JVM does there.
fn raise_open_file_limit() {
    #[cfg(unix)]
    {
        use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
        let limit = getrlimit(Resource::Nofile);
        let hard = if cfg!(target_os = "macos") {
            Some(limit.maximum.map_or(10_240, |h| h.min(10_240)))
        } else {
            limit.maximum
        };
        let raised = match (limit.current, hard) {
            (Some(soft), Some(hard)) => hard > soft,
            (Some(_), None) => true,
            (None, _) => false,
        };
        if raised {
            let to = Rlimit {
                current: hard,
                maximum: limit.maximum,
            };
            match setrlimit(Resource::Nofile, to) {
                Ok(()) => log::info!(
                    "Open file limit raised from {:?} to {hard:?}",
                    limit.current
                ),
                Err(e) => log::warn!("Open file limit stays at {:?}: {e}", limit.current),
            }
        }
    }
}


pub fn set_android_shader_flags(builtin_shader: bool, dynamic_shadows: bool, vhs_fisheye: bool) {
    horizon_client_render::gfx::set_shader_mode_flags(builtin_shader, dynamic_shadows, vhs_fisheye);
}

static ANDROID_VIRTUAL_MOUSE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn set_android_virtual_mouse(enabled: bool) {
    ANDROID_VIRTUAL_MOUSE.store(enabled, std::sync::atomic::Ordering::Relaxed);
}

pub fn is_android_virtual_mouse() -> bool {
    ANDROID_VIRTUAL_MOUSE.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn init_android_shader_flags(builtin_shader: bool, dynamic_shadows: bool, vhs_fisheye: bool) {
    horizon_client_render::gfx::init_user_shader_mode_flags(builtin_shader, dynamic_shadows, vhs_fisheye);
}

pub fn get_android_shader_flags() -> u32 {
    horizon_client_render::gfx::get_shader_mode_flags()
}


pub fn set_android_window_aspect(aspect_milli: u32, stretch_to_fullscreen: bool) {
    horizon_client_render::gfx::set_window_aspect_mode(aspect_milli, stretch_to_fullscreen);
}

pub fn poll_android_tts_request() -> Option<String> {
    horizon_narrator::poll_android_tts_request()
}

static ANDROID_SHADER_PACK: std::sync::Mutex<Option<String>> =
    std::sync::Mutex::new(None);
static ANDROID_SHADER_PACK_RELOAD: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
static ANDROID_MOD_SETTINGS_QUEUE: std::sync::Mutex<Vec<(String, String, String)>> =
    std::sync::Mutex::new(Vec::new());
static ANDROID_MOD_CONFIG_RELOAD: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn set_android_shader_pack(name: String) {
    if let Ok(mut guard) = ANDROID_SHADER_PACK.lock() {
        *guard = Some(name);
    }
}

pub fn take_android_shader_pack() -> Option<String> {
    ANDROID_SHADER_PACK.lock().ok().and_then(|mut guard| guard.take())
}

pub fn request_android_shader_pack_reload() {
    ANDROID_SHADER_PACK_RELOAD.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub fn take_android_shader_pack_reload() -> bool {
    ANDROID_SHADER_PACK_RELOAD.swap(false, std::sync::atomic::Ordering::Relaxed)
}

pub fn push_android_mod_setting(mod_id: String, key: String, value: String) {
    if let Ok(mut queue) = ANDROID_MOD_SETTINGS_QUEUE.lock() {
        if queue.len() > 256 {
            queue.remove(0);
        }
        queue.push((mod_id, key, value));
    }
}

pub fn drain_android_mod_settings() -> Vec<(String, String, String)> {
    if let Ok(mut queue) = ANDROID_MOD_SETTINGS_QUEUE.lock() {
        std::mem::take(&mut *queue)
    } else {
        Vec::new()
    }
}

pub fn request_android_mod_config_reload() {
    ANDROID_MOD_CONFIG_RELOAD.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub fn take_android_mod_config_reload() -> bool {
    ANDROID_MOD_CONFIG_RELOAD.swap(false, std::sync::atomic::Ordering::Relaxed)
}


static ANDROID_IS_RIDING: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
static ANDROID_CLIPBOARD_WRITE: std::sync::Mutex<Option<String>> =
    std::sync::Mutex::new(None);
static ANDROID_CLIPBOARD_READ: std::sync::Mutex<String> =
    std::sync::Mutex::new(String::new());

pub fn set_android_is_riding(riding: bool) {
    ANDROID_IS_RIDING.store(riding, std::sync::atomic::Ordering::Relaxed);
}

pub fn is_android_is_riding() -> bool {
    ANDROID_IS_RIDING.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn push_android_clipboard_write(text: String) {
    if let Ok(mut guard) = ANDROID_CLIPBOARD_WRITE.lock() {
        *guard = Some(text);
    }
}

pub fn poll_android_clipboard_write() -> Option<String> {
    ANDROID_CLIPBOARD_WRITE.lock().ok().and_then(|mut guard| guard.take())
}

static ANDROID_OPEN_URL: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

pub fn push_android_open_url(url: String) {
    if let Ok(mut guard) = ANDROID_OPEN_URL.lock() {
        *guard = Some(url);
    }
}

pub fn poll_android_open_url() -> Option<String> {
    ANDROID_OPEN_URL.lock().ok().and_then(|mut guard| guard.take())
}

pub fn sync_android_clipboard_read(text: String) {
    if let Ok(mut guard) = ANDROID_CLIPBOARD_READ.lock() {
        *guard = text;
    }
}

pub fn get_android_clipboard_read() -> String {
    ANDROID_CLIPBOARD_READ
        .lock()
        .map(|guard| guard.clone())
        .unwrap_or_default()
}

static ACTIVE_GAME_PROTOCOL: std::sync::atomic::AtomicI32 =
    std::sync::atomic::AtomicI32::new(horizon_version::GameVersion::V26_3.protocol_id());

pub fn parse_game_version_id(version_id: &str) -> Option<horizon_version::GameVersion> {
    match version_id.trim() {
        "26.4" => Some(horizon_version::GameVersion::V26_4),
        "26.4.1" => Some(horizon_version::GameVersion::V26_4_1),
        "26.3" => Some(horizon_version::GameVersion::V26_3),
        "1.21.4" => Some(horizon_version::GameVersion::V1_21_4),
        "1.20.1" => Some(horizon_version::GameVersion::V1_20_1),
        "1.16.5" => Some(horizon_version::GameVersion::V1_16_5),
        "1.12.2" => Some(horizon_version::GameVersion::V1_12_2),
        "1.8.9" => Some(horizon_version::GameVersion::V1_8_9),
        _ => None,
    }
}

pub fn set_android_game_version(protocol_id: i32) {
    let resolved = horizon_version::GameVersion::from_protocol_id(protocol_id)
        .map(|v| v.protocol_id())
        .unwrap_or(horizon_version::GameVersion::V26_3.protocol_id());
    ACTIVE_GAME_PROTOCOL.store(resolved, std::sync::atomic::Ordering::Relaxed);
}

pub fn set_android_game_version_id(version_id: &str) -> bool {
    let Some(version) = parse_game_version_id(version_id) else {
        return false;
    };
    ACTIVE_GAME_PROTOCOL.store(version.protocol_id(), std::sync::atomic::Ordering::Relaxed);
    true
}

pub fn get_android_game_version() -> i32 {
    ACTIVE_GAME_PROTOCOL.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn active_game_version() -> horizon_version::GameVersion {
    horizon_version::GameVersion::from_protocol_id(get_android_game_version())
        .unwrap_or(horizon_version::GameVersion::V26_3)
}

#[cfg(test)]
mod version_tests {
    use super::*;
    use horizon_version::GameVersion;

    #[test]
    fn parse_game_version_id_supports_26_4_and_26_3() {
        assert_eq!(parse_game_version_id("26.4"), Some(GameVersion::V26_4));
        assert_eq!(parse_game_version_id(" 26.4 "), Some(GameVersion::V26_4));
        assert_eq!(parse_game_version_id("26.3"), Some(GameVersion::V26_3));
        assert_eq!(parse_game_version_id("1.21.4"), Some(GameVersion::V1_21_4));
        assert_eq!(parse_game_version_id("1.8.9"), Some(GameVersion::V1_8_9));
        assert_eq!(parse_game_version_id("26.5"), None);
    }

    #[test]
    fn active_game_version_switches_cleanly_between_26_4_and_26_3() {
        let prev = get_android_game_version();

        assert!(set_android_game_version_id("26.4"));
        assert_eq!(get_android_game_version(), 778);
        assert_eq!(active_game_version(), GameVersion::V26_4);

        set_android_game_version(777);
        assert_eq!(get_android_game_version(), 777);
        assert_eq!(active_game_version(), GameVersion::V26_3);

        set_android_game_version(778);
        assert_eq!(active_game_version(), GameVersion::V26_4);

        assert!(!set_android_game_version_id("unknown"));
        assert_eq!(active_game_version(), GameVersion::V26_4);

        set_android_game_version(prev);
    }
}
