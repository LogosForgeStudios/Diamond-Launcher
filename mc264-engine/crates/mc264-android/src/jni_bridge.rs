use crate::{InputEvent, Mc264EngineSession};
use jni::JNIEnv;
use jni::objects::{JClass, JObject, JString};
use jni::sys::{jboolean, jfloat, jint, jlong, jstring};
use std::io::Write;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

fn log_path_slot() -> &'static Mutex<Option<PathBuf>> {
    static LOG_PATH: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();
    LOG_PATH.get_or_init(|| Mutex::new(None))
}

fn append_engine_log(line: &str) {
    if let Ok(guard) = log_path_slot().lock()
        && let Some(path) = guard.as_ref()
    {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
        {
            let _ = writeln!(f, "[mc264] {line}");
        }
    }
}

fn panic_message(payload: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "unknown Rust panic".to_string()
    }
}

#[cfg(all(target_os = "android", feature = "gpu-wgpu"))]
mod android_vulkan {
    use crate::native_surface::Mc264SurfaceRenderer;
    use std::ffi::c_void;
    use std::ptr::NonNull;
    use std::sync::{Mutex, OnceLock};

    #[link(name = "android")]
    unsafe extern "C" {
        pub fn ANativeWindow_fromSurface(env: *mut c_void, surface: *mut c_void) -> *mut c_void;
        pub fn ANativeWindow_release(window: *mut c_void);
    }

    pub struct ActiveSurface {
        pub renderer: Mc264SurfaceRenderer,
        pub native_window: NonNull<c_void>,
    }

    unsafe impl Send for ActiveSurface {}

    impl Drop for ActiveSurface {
        fn drop(&mut self) {
            unsafe {
                ANativeWindow_release(self.native_window.as_ptr());
            }
        }
    }

    pub fn global_surface() -> &'static Mutex<Option<ActiveSurface>> {
        static SURFACE: OnceLock<Mutex<Option<ActiveSurface>>> = OnceLock::new();
        SURFACE.get_or_init(|| Mutex::new(None))
    }
}

fn global_session() -> &'static Mutex<Mc264EngineSession> {
    static SESSION: OnceLock<Mutex<Mc264EngineSession>> = OnceLock::new();
    SESSION.get_or_init(|| Mutex::new(Mc264EngineSession::new()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_Mc264NativeBridge_nativeGetEngineBanner<
    'local,
>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    env.new_string(Mc264EngineSession::version_banner())
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_Mc264NativeBridge_nativeInitSession<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    jar_path: JString<'local>,
    instance_dir: JString<'local>,
) -> jint {
    let jar_owned: String = match env.get_string(&jar_path) {
        Ok(s) => s.into(),
        Err(_) => return -1,
    };
    let inst_owned: String = env
        .get_string(&instance_dir)
        .map(|s| s.into())
        .unwrap_or_default();
    if !inst_owned.is_empty() {
        let p = PathBuf::from(&inst_owned)
            .parent()
            .and_then(|p| p.parent())
            .map(|root| root.join("logs").join("latest.log"))
            .unwrap_or_else(|| PathBuf::from(&inst_owned).join("logs").join("latest.log"));
        if let Ok(mut guard) = log_path_slot().lock() {
            *guard = Some(p);
        }
    }
    append_engine_log(&format!("initSession jar={jar_owned}"));
    let res = catch_unwind(AssertUnwindSafe(|| {
        let Ok(mut session) = global_session().lock() else {
            return -2;
        };
        if !inst_owned.is_empty() {
            session.instance_dir = Some(PathBuf::from(&inst_owned));
        }
        if jar_owned.is_empty() {
            return 0;
        }
        match session.load_official_26_4_jar(&jar_owned) {
            Ok(()) => {
                append_engine_log("26.4 JAR & block texture atlas loaded successfully");
                0
            }
            Err(e) => {
                append_engine_log(&format!("26.4 JAR load error: {e}"));
                session.gpu_status = format!("JAR Err: {e}");
                -3
            }
        }
    }));
    match res {
        Ok(code) => code,
        Err(p) => {
            let msg = panic_message(p);
            append_engine_log(&format!("initSession PANIC: {msg}"));
            -99
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_Mc264NativeBridge_nativeAttachSurface<
    'local,
>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
    surface: JObject<'local>,
    width: jint,
    height: jint,
) -> jint {
    let w = width.max(1) as u32;
    let h = height.max(1) as u32;
    append_engine_log(&format!("attachSurface {w}x{h}"));
    if let Ok(mut session) = global_session().lock() {
        session.surface_width = w;
        session.surface_height = h;
        session.on_surface_created();
    }

    #[cfg(all(target_os = "android", feature = "gpu-wgpu"))]
    {
        let raw_env = env.get_raw() as *mut std::ffi::c_void;
        let raw_surface = surface.as_raw() as *mut std::ffi::c_void;
        let res = catch_unwind(AssertUnwindSafe(|| {
            let win_ptr =
                unsafe { android_vulkan::ANativeWindow_fromSurface(raw_env, raw_surface) };
            let Some(non_null) = std::ptr::NonNull::new(win_ptr) else {
                if let Ok(mut session) = global_session().lock() {
                    session.gpu_status = "ANativeWindow_fromSurface null".to_string();
                }
                append_engine_log("ANativeWindow_fromSurface returned null");
                return -10;
            };

            if let Ok(mut slot) = android_vulkan::global_surface().lock() {
                *slot = None;
                match unsafe {
                    crate::native_surface::Mc264SurfaceRenderer::from_native_window(
                        non_null, w, h,
                    )
                } {
                    Ok(renderer) => {
                        let gpu_name = renderer.adapter_name.clone();
                        append_engine_log(&format!("Vulkan surface ready on {gpu_name}"));
                        if let Ok(mut session) = global_session().lock() {
                            if !session.atlas_rgba8.is_empty() {
                                renderer.upload_atlas(&session.atlas_rgba8);
                                session.atlas_dirty = false;
                            }
                            session.chunks_dirty = true;
                            session.gpu_status = format!("Vulkan ({gpu_name})");
                        }
                        *slot = Some(android_vulkan::ActiveSurface {
                            renderer,
                            native_window: non_null,
                        });
                        return 0;
                    }
                    Err(err) => {
                        unsafe {
                            android_vulkan::ANativeWindow_release(non_null.as_ptr());
                        }
                        append_engine_log(&format!("Vulkan init error: {err}"));
                        if let Ok(mut session) = global_session().lock() {
                            session.gpu_status = format!("Vulkan Err: {err}");
                        }
                        return -11;
                    }
                }
            }
            -12
        }));
        match res {
            Ok(code) => code,
            Err(p) => {
                let msg = panic_message(p);
                append_engine_log(&format!("attachSurface PANIC: {msg}"));
                if let Ok(mut session) = global_session().lock() {
                    session.gpu_status = format!("Vulkan Panic: {msg}");
                }
                -99
            }
        }
    }

    #[cfg(not(all(target_os = "android", feature = "gpu-wgpu")))]
    {
        let _ = (env, surface);
        0
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_Mc264NativeBridge_nativeResizeSurface<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    width: jint,
    height: jint,
) {
    let w = width.max(1) as u32;
    let h = height.max(1) as u32;
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if let Ok(mut session) = global_session().lock() {
            session.surface_width = w;
            session.surface_height = h;
        }
        #[cfg(all(target_os = "android", feature = "gpu-wgpu"))]
        if let Ok(mut slot) = android_vulkan::global_surface().lock()
            && let Some(active) = slot.as_mut()
        {
            active.renderer.resize(w, h);
        }
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_Mc264NativeBridge_nativeOnSurfaceCreated<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    width: jint,
    height: jint,
) {
    if let Ok(mut session) = global_session().lock() {
        session.surface_width = width.max(1) as u32;
        session.surface_height = height.max(1) as u32;
        session.on_surface_created();
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_Mc264NativeBridge_nativeOnSurfaceDestroyed<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        #[cfg(all(target_os = "android", feature = "gpu-wgpu"))]
        if let Ok(mut slot) = android_vulkan::global_surface().lock() {
            *slot = None;
        }
        if let Ok(mut session) = global_session().lock() {
            session.on_surface_destroyed();
            session.gpu_status = "Surface Destroyed".to_string();
        }
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_Mc264NativeBridge_nativeSetMoveInput<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    strafe: jfloat,
    forward: jfloat,
    jump: jboolean,
    sneak: jboolean,
) {
    if let Ok(mut session) = global_session().lock() {
        session.move_strafe = strafe.clamp(-1.0, 1.0);
        session.move_forward = forward.clamp(-1.0, 1.0);
        session.jump_held = jump != 0;
        session.sneak_held = sneak != 0;
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_Mc264NativeBridge_nativeSetSelectedBlock<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    block_id: jint,
) {
    if let Ok(mut session) = global_session().lock() {
        session.selected_place_block = block_id.clamp(1, 16) as u32;
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_Mc264NativeBridge_nativeSaveWorld<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    world_name: JString<'local>,
) -> jint {
    let name: String = match env.get_string(&world_name) {
        Ok(s) => s.into(),
        Err(_) => "New World".to_string(),
    };
    let res = catch_unwind(AssertUnwindSafe(|| {
        let Ok(session) = global_session().lock() else {
            return -1;
        };
        let Some(ref inst) = session.instance_dir else {
            return -2;
        };
        let safe_folder: String = name
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
            .collect();
        let save_dir = inst.join("saves").join(if safe_folder.is_empty() {
            "New_World".to_string()
        } else {
            safe_folder
        });
        match session.save_world_snapshot(&save_dir, &name) {
            Ok(()) => {
                append_engine_log(&format!("saved world '{name}' to {}", save_dir.display()));
                0
            }
            Err(e) => {
                append_engine_log(&format!("save world error: {e}"));
                -3
            }
        }
    }));
    res.unwrap_or(-99)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_Mc264NativeBridge_nativeBlockAction<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    is_place: jboolean,
) -> jboolean {
    let res = catch_unwind(AssertUnwindSafe(|| {
        if let Ok(mut session) = global_session().lock() {
            if session.raycast_and_modify_block(is_place != 0) {
                return 1;
            }
        }
        0
    }));
    res.unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_Mc264NativeBridge_nativePushTouchEvent<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    action: jint,
    pointer_id: jint,
    x: jfloat,
    y: jfloat,
) {
    let ev = match action {
        0 | 5 => InputEvent::TouchDown { pointer_id, x, y },
        1 | 3 | 6 => InputEvent::TouchUp { pointer_id, x, y },
        _ => InputEvent::TouchMove { pointer_id, x, y },
    };
    if let Ok(mut session) = global_session().lock() {
        session.input_ring.push(ev);
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_Mc264NativeBridge_nativePushKeyEvent<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    key_code: jint,
    pressed: jboolean,
) {
    if let Ok(mut session) = global_session().lock() {
        session.input_ring.push(InputEvent::Key {
            key_code,
            pressed: pressed != 0,
        });
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_Mc264NativeBridge_nativePushPointerDelta<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    dx: jfloat,
    dy: jfloat,
) {
    if let Ok(mut session) = global_session().lock() {
        session
            .input_ring
            .push(InputEvent::PointerDelta { dx, dy });
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_Mc264NativeBridge_nativeStepFrame<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jlong {
    let res = catch_unwind(AssertUnwindSafe(|| {
        let Ok(mut session) = global_session().lock() else {
            return -1;
        };
        session.step_tick();

        #[cfg(all(target_os = "android", feature = "gpu-wgpu"))]
        if let Ok(mut slot) = android_vulkan::global_surface().lock()
            && let Some(active) = slot.as_mut()
        {
            if session.atlas_dirty && !session.atlas_rgba8.is_empty() {
                active.renderer.upload_atlas(&session.atlas_rgba8);
                session.atlas_dirty = false;
            }
            if session.chunks_dirty && !session.loaded_chunks.is_empty() {
                active.renderer.rebuild_meshes(&session.loaded_chunks);
                session.chunks_dirty = false;
            }
            let cam = session.camera_state();
            let sky_rgb = [0.47, 0.67, 0.98];
            match active.renderer.render_frame(&cam, sky_rgb) {
                Ok(drawn) => {
                    session.drawn_sections = drawn;
                }
                Err(err) => {
                    session.gpu_status = format!("Render Err: {err}");
                }
            }
        }

        session.tick_manager.tick_count() as jlong
    }));
    match res {
        Ok(tick) => tick,
        Err(p) => {
            let msg = panic_message(p);
            append_engine_log(&format!("stepFrame PANIC: {msg}"));
            if let Ok(mut session) = global_session().lock() {
                session.gpu_status = format!("Frame Panic: {msg}");
            }
            -99
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_Mc264NativeBridge_nativeGetDebugHudText<
    'local,
>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    let text = if let Ok(session) = global_session().lock() {
        let biomes = session.datapack.as_ref().map_or(0, |d| d.biomes.len());
        let p = session.player_physics.pos;
        format!(
            "{} | {}\nXYZ: {:.1} / {:.1} / {:.1} | Yaw: {:.0} Pitch: {:.0}\nChunks: {} | Drawn: {} | Biomes: {} | Tick: {}",
            Mc264EngineSession::version_banner(),
            session.gpu_status,
            p.x,
            p.y,
            p.z,
            session.player_yaw,
            session.player_pitch,
            session.loaded_chunks.len(),
            session.drawn_sections,
            biomes,
            session.tick_manager.tick_count(),
        )
    } else {
        Mc264EngineSession::version_banner()
    };
    env.new_string(text)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_Mc264NativeBridge_nativeSpawnSingleplayerWorld<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    seed: jlong,
) -> jint {
    let res = catch_unwind(AssertUnwindSafe(|| {
        let Ok(mut session) = global_session().lock() else {
            return -1;
        };
        session.spawn_singleplayer_world(seed);
        append_engine_log(&format!(
            "spawned {} chunks at {:?}",
            session.loaded_chunks.len(),
            session.player_physics.pos
        ));
        session.loaded_chunks.len() as jint
    }));
    match res {
        Ok(n) => n,
        Err(p) => {
            let msg = panic_message(p);
            append_engine_log(&format!("spawnWorld PANIC: {msg}"));
            -99
        }
    }
}
