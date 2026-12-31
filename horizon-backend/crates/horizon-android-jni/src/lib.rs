use jni::objects::{JClass, JFloatArray, JString};
use jni::sys::{jboolean, jint, jlong, jstring, JNI_FALSE, JNI_TRUE};
#[global_allocator]
static ALLOCATOR: horizon_threads::GameAllocator = horizon_threads::GAME_ALLOCATOR;

use jni::JNIEnv;
use std::path::PathBuf;
use std::sync::{mpsc, OnceLock};
use std::thread;

static ANDROID_INPUT_TX: OnceLock<mpsc::Sender<horizon_client::entry::AndroidInputEvent>> =
    OnceLock::new();

fn enqueue_android_input(event: horizon_client::entry::AndroidInputEvent) {
    // Push directly into the lock-fast input queue without an extra thread hop
    // so camera look deltas and touch taps have minimal latency on mobile CPUs.
    horizon_client::entry::push_android_input(event);
}


fn protocol_id_to_version_id(protocol_id: i32) -> &'static str {
    match protocol_id {
        779 => "26.4.1",
        778 => "26.4",
        777 => "26.3",
        769 => "1.21.4",
        763 => "1.20.1",
        754 => "1.16.5",
        340 => "1.12.2",
        47 => "1.8.9",
        _ => "26.4.1",
    }
}

fn apply_version_env_vars(protocol_id: i32, active_version_id: Option<&str>) {
    let cleaned_ver = active_version_id
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let applied_by_id = cleaned_ver
        .map(horizon_client::entry::set_android_game_version_id)
        .unwrap_or(false);
    if !applied_by_id {
        horizon_client::entry::set_android_game_version(protocol_id);
    }
    let resolved_protocol = horizon_client::entry::get_android_game_version();
    let resolved_version = cleaned_ver
        .unwrap_or_else(|| protocol_id_to_version_id(resolved_protocol));
    unsafe {
        std::env::set_var("HORIZON_ACTIVE_VERSION", resolved_version);
        std::env::set_var("HORIZON_GAME_VERSION", resolved_version);
        std::env::set_var("HORIZON_PROTOCOL_ID", resolved_protocol.to_string());
        std::env::set_var("HORIZON_GAME_PROTOCOL_ID", resolved_protocol.to_string());
    }
}

fn apply_dir_env_vars(game_dir: &std::path::Path, resources_dir: &std::path::Path) {
    let tmp_dir = game_dir.join("tmp");
    let _ = std::fs::create_dir_all(&tmp_dir);
    unsafe {
        std::env::set_var("HORIZON_HOME", game_dir);
        std::env::set_var("HORIZON_GAME_DIR", game_dir);
        std::env::set_var("HORIZON_RESOURCES", resources_dir);
        std::env::set_var("HORIZON_RESOURCES_DIR", resources_dir);
        std::env::set_var("TMPDIR", &tmp_dir);
    }
}

struct SelectedVersionProfile {
    protocol_id: i32,
    version_id: String,
    jar_path: Option<PathBuf>,
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    resources_dir: Option<PathBuf>,
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    instance_dir: Option<PathBuf>,
}

fn read_selected_version_profile(home: &std::path::Path, root: &std::path::Path) -> Option<SelectedVersionProfile> {
    let mut candidates = vec![
        home.join("selected-version.json"),
        root.join("selected-version.json"),
    ];
    if let Some(parent) = home.parent() {
        candidates.push(parent.join("selected-version.json"));
        if let Some(grandparent) = parent.parent() {
            candidates.push(grandparent.join("selected-version.json"));
        }
    }
    for candidate in candidates {
        let Ok(raw) = std::fs::read_to_string(&candidate) else {
            continue;
        };
        let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
            continue;
        };
        let protocol_id = val
            .get("protocolId")
            .and_then(|v| v.as_i64())
            .map(|n| n as i32)?;
        let version_id = val
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or_else(|| protocol_id_to_version_id(protocol_id))
            .to_string();
        let jar_path = val
            .get("jarPath")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(PathBuf::from);
        let resources_dir = val
            .get("resourcesDir")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(PathBuf::from);
        let instance_dir = val
            .get("instanceDir")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(PathBuf::from);
        return Some(SelectedVersionProfile {
            protocol_id,
            version_id,
            jar_path,
            resources_dir,
            instance_dir,
        });
    }
    None
}

fn jstring_to_string(env: &mut JNIEnv, s: &JString) -> Option<String> {
    if s.is_null() {
        return None;
    }
    match env.get_string(s) {
        Ok(val) => Some(val.to_string_lossy().into_owned()),
        Err(_) => {
            let _ = env.exception_clear();
            None
        }
    }
}

#[cfg(target_os = "android")]
mod android {
    use android_activity::AndroidApp;
    use std::path::PathBuf;

    #[cfg(any(target_arch = "aarch64", target_arch = "arm"))]
    unsafe extern "C" fn stack_trampoline(arg: *mut std::ffi::c_void) {
        let closure = unsafe { Box::from_raw(arg as *mut Box<dyn FnOnce()>) };
        if let Err(payload) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(closure)) {
            let msg = payload
                .downcast_ref::<&str>()
                .copied()
                .or_else(|| payload.downcast_ref::<String>().map(|s| s.as_str()))
                .unwrap_or("unknown panic");
            eprintln!("Horizon android_main panicked: {msg}");
            horizon_client::audio::shutdown_android_audio();
            unsafe { libc::_exit(1) };
        }
    }

    #[cfg(target_arch = "aarch64")]
    fn run_with_64mb_stack(f: impl FnOnce()) {
        const STACK_SIZE: usize = if cfg!(target_pointer_width = "32") { 8 * 1024 * 1024 } else { 16 * 1024 * 1024 };
        const GUARD_SIZE: usize = 64 * 1024;
        unsafe {
            let map = libc::mmap(
                std::ptr::null_mut(),
                STACK_SIZE,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            );
            if map == libc::MAP_FAILED || map.is_null() {
                f();
                return;
            }
            let _ = libc::mprotect(map, GUARD_SIZE, libc::PROT_NONE);
            let boxed: Box<Box<dyn FnOnce()>> = Box::new(Box::new(f));
            let arg = Box::into_raw(boxed) as *mut std::ffi::c_void;
            let top = ((map as usize) + STACK_SIZE - 64) & !15usize;
            let tramp_fn = stack_trampoline as usize;
            core::arch::asm!(
                "stp x19, x29, [sp, #-16]!",
                "mov x19, sp",
                "mov sp, x1",
                "mov x29, #0",
                "blr x2",
                "mov sp, x19",
                "ldp x19, x29, [sp], #16",
                inout("x0") arg => _,
                inout("x1") top => _,
                inout("x2") tramp_fn => _,
                out("x3") _,
                out("x4") _,
                out("x5") _,
                out("x6") _,
                out("x7") _,
                out("x8") _,
                out("x9") _,
                out("x10") _,
                out("x11") _,
                out("x12") _,
                out("x13") _,
                out("x14") _,
                out("x15") _,
                out("x16") _,
                out("x17") _,
                out("x30") _,
                clobber_abi("C"),
            );
            libc::munmap(map, STACK_SIZE);
        }
    }

    #[cfg(target_arch = "arm")]
    fn run_with_64mb_stack(f: impl FnOnce()) {
        const STACK_SIZE: usize = if cfg!(target_pointer_width = "32") { 8 * 1024 * 1024 } else { 16 * 1024 * 1024 };
        const GUARD_SIZE: usize = 64 * 1024;
        unsafe {
            let map = libc::mmap(
                std::ptr::null_mut(),
                STACK_SIZE,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            );
            if map == libc::MAP_FAILED || map.is_null() {
                f();
                return;
            }
            let _ = libc::mprotect(map, GUARD_SIZE, libc::PROT_NONE);
            let boxed: Box<Box<dyn FnOnce()>> = Box::new(Box::new(f));
            let arg = Box::into_raw(boxed) as *mut std::ffi::c_void;
            let top = ((map as usize) + STACK_SIZE - 64) & !7usize;
            let tramp_fn = stack_trampoline as *const () as usize;
            core::arch::asm!(
                "push {{r4, r7, r11, lr}}",
                "mov r4, sp",
                "mov sp, r1",
                "mov r7, #0",
                "mov r11, #0",
                "blx r2",
                "mov sp, r4",
                "pop {{r4, r7, r11, lr}}",
                inout("r0") arg => _,
                inout("r1") top => _,
                inout("r2") tramp_fn => _,
                clobber_abi("C"),
            );
            libc::munmap(map, STACK_SIZE);
        }
    }

    #[cfg(not(any(target_arch = "aarch64", target_arch = "arm")))]
    fn run_with_64mb_stack(f: impl FnOnce()) {
        f();
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn android_main(app: AndroidApp) {
        run_with_64mb_stack(move || {
            let base = app
                .external_data_path()
                .or_else(|| app.internal_data_path())
                .unwrap_or_else(|| {
                    PathBuf::from("/storage/emulated/0/Android/data/com.logosforgestudios.diamond/files")
                });
            let root = base.join("horizon");
            let env_game_dir = std::env::var_os("HORIZON_GAME_DIR")
                .filter(|v| !v.is_empty())
                .or_else(|| std::env::var_os("HORIZON_HOME").filter(|v| !v.is_empty()))
                .map(PathBuf::from);
            let pre_profile = super::read_selected_version_profile(
                env_game_dir.as_deref().unwrap_or(&root),
                &root,
            );
            let env_active_version = std::env::var("HORIZON_ACTIVE_VERSION")
                .ok()
                .filter(|v| !v.trim().is_empty())
                .or_else(|| {
                    std::env::var("HORIZON_GAME_VERSION")
                        .ok()
                        .filter(|v| !v.trim().is_empty())
                });
            let env_protocol_id = std::env::var("HORIZON_PROTOCOL_ID")
                .ok()
                .and_then(|v| v.trim().parse::<i32>().ok())
                .or_else(|| {
                    std::env::var("HORIZON_GAME_PROTOCOL_ID")
                        .ok()
                        .and_then(|v| v.trim().parse::<i32>().ok())
                });
            let home = env_game_dir.unwrap_or_else(|| {
                if let Some(ref ver) = env_active_version {
                    root.join("instances").join(ver.trim())
                } else if let Some(ref prof) = pre_profile {
                    prof.instance_dir
                        .clone()
                        .unwrap_or_else(|| root.join("instances").join(&prof.version_id))
                } else {
                    root.join("instance")
                }
            });
            let selected_profile = super::read_selected_version_profile(&home, &root).or(pre_profile);
            let effective_protocol = env_protocol_id
                .or_else(|| selected_profile.as_ref().map(|p| p.protocol_id))
                .unwrap_or_else(horizon_client::entry::get_android_game_version);
            let effective_version = env_active_version
                .or_else(|| selected_profile.as_ref().map(|p| p.version_id.clone()))
                .unwrap_or_else(|| super::protocol_id_to_version_id(effective_protocol).to_string());
            let env_resources = std::env::var_os("HORIZON_RESOURCES_DIR")
                .filter(|v| !v.is_empty())
                .or_else(|| std::env::var_os("HORIZON_RESOURCES").filter(|v| !v.is_empty()))
                .map(PathBuf::from);
            let effective_resources = env_resources.unwrap_or_else(|| {
                if let Some(ref prof) = selected_profile {
                    if let Some(ref res_dir) = prof.resources_dir {
                        if res_dir.is_dir() {
                            return res_dir.clone();
                        }
                    }
                }
                root.join(".local/horizon-client").join(&effective_version)
            });
            let internal_base = app
                .internal_data_path()
                .unwrap_or_else(|| PathBuf::from("/data/data/com.logosforgestudios.diamond/files"));
            let msa_session = root.join("sessions/session-msa.json");
            let internal_msa_session = internal_base.join("sessions/session-msa.json");
            let internal_horizon_msa_session = internal_base.join("horizon/sessions/session-msa.json");
            let session = std::env::var_os("HORIZON_SESSION_FILE")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
                .filter(|p| p.is_file())
                .or_else(|| msa_session.is_file().then_some(msa_session))
                .or_else(|| internal_msa_session.is_file().then_some(internal_msa_session))
                .or_else(|| internal_horizon_msa_session.is_file().then_some(internal_horizon_msa_session));
            let legacy_instance = root.join("instance");
            let offline_skin = [
                home.join("horizon-skin.png"),
                legacy_instance.join("horizon-skin.png"),
                root.join("horizon-skin.png"),
                internal_base.join("horizon-skin.png"),
            ]
            .into_iter()
            .find(|p| p.is_file());
            let offline_skin_model = std::env::var("HORIZON_OFFLINE_SKIN_MODEL")
                .ok()
                .filter(|v| !v.is_empty())
                .or_else(|| {
                    [
                        home.join("horizon-skin-model.txt"),
                        legacy_instance.join("horizon-skin-model.txt"),
                        root.join("horizon-skin-model.txt"),
                    ]
                    .into_iter()
                    .find_map(|p| {
                        std::fs::read_to_string(p)
                            .ok()
                            .map(|s| s.trim().to_ascii_lowercase())
                            .filter(|s| s == "slim" || s == "classic")
                    })
                })
                .unwrap_or_else(|| "classic".to_string());
            let player_name = [
                home.join("horizon-player.txt"),
                legacy_instance.join("horizon-player.txt"),
                root.join("horizon-player.txt"),
            ]
            .into_iter()
            .find_map(|p| {
                std::fs::read_to_string(p).ok().and_then(|t| {
                    t.lines()
                        .find_map(|l| l.trim_end_matches('\r').strip_prefix("name:"))
                        .map(|n| n.trim().to_string())
                        .filter(|n| !n.is_empty())
                })
            });
            let internal_cache = internal_base.join(".horizon-cache");

            let _ = std::fs::create_dir_all(&home);
            let _ = std::fs::create_dir_all(&internal_cache);
            let _ = std::env::set_current_dir(&home);
            super::apply_dir_env_vars(&home, &effective_resources);
            super::apply_version_env_vars(effective_protocol, Some(&effective_version));
            unsafe {
                std::env::set_var("HORIZON_INTERNAL_CACHE", &internal_cache);
                if let Some(ref prof) = selected_profile {
                    if let Some(ref jar) = prof.jar_path {
                        if jar.is_file() {
                            std::env::set_var("HORIZON_CLIENT_JAR", jar);
                        }
                    }
                }
                if let Some(ref name) = player_name {
                    std::env::set_var("HORIZON_PLAYER_NAME", name);
                }
                if let Some(ref sess) = session {
                    if sess.is_file() {
                        std::env::set_var("HORIZON_SESSION_FILE", sess);
                    }
                }
                if let Some(ref skin_path) = offline_skin {
                    std::env::set_var("HORIZON_OFFLINE_SKIN", skin_path);
                    std::env::set_var("HORIZON_OFFLINE_SKIN_MODEL", &offline_skin_model);
                }
            }

            let crash_home = home.clone();
            let prev_hook = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |info| {
                let crash_dir = crash_home.join("crash-reports");
                let _ = std::fs::create_dir_all(&crash_dir);
                let msg = format!("Rust Panic in :game process:\n{info}");
                let _ = std::fs::write(crash_dir.join("last_crash_summary.txt"), &msg);
                prev_hook(info);
            }));

            let _ = horizon_platform::hooks::register(&horizon_friends::game::HOOKS);
            horizon_client::entry::set_android_app(app);
            horizon_client::entry::main();
            horizon_client::audio::shutdown_android_audio();
            let exit_code = horizon_client::entry::android_exit_code();
            if exit_code == 0 {
                let _ = std::fs::write(root.join(".game_session_clean"), "clean");
                let _ = std::fs::remove_file(root.join(".game_session_active"));
            }
            unsafe { libc::_exit(exit_code); }
        });
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeGetEngineInfo<
    'local,
>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let info = format!(
            "Horizon Rust Engine (MC {}, JNI Active)",
            horizon_client::entry::active_game_version().version_name(),
        );
        match env.new_string(info) {
            Ok(s) => s.into_raw(),
            Err(_) => {
                let _ = env.exception_clear();
                std::ptr::null_mut()
            }
        }
    }))
    .unwrap_or(std::ptr::null_mut())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeValidateUsername<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    username: JString<'local>,
) -> jboolean {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Some(s) = jstring_to_string(&mut env, &username) else {
            return JNI_FALSE;
        };
        let len = s.len();
        let valid = (3..=16).contains(&len)
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_');
        if valid { JNI_TRUE } else { JNI_FALSE }
    }))
    .unwrap_or(JNI_FALSE)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativePrepareResources<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    minecraft_dir: JString<'local>,
    output_dir: JString<'local>,
    version_id: JString<'local>,
) -> jint {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Some(mc_str) = jstring_to_string(&mut env, &minecraft_dir) else {
            return -1;
        };
        let Some(out_str) = jstring_to_string(&mut env, &output_dir) else {
            return -2;
        };
        let Some(_version) = jstring_to_string(&mut env, &version_id) else {
            return -3;
        };
        let mc_path = PathBuf::from(mc_str);
        let out_path = PathBuf::from(out_str);

        let root = out_path
            .ancestors()
            .nth(3)
            .map_or_else(|| mc_path.clone(), |path| path.to_path_buf());
        let options = horizon_platform::prepare::Options {
            root,
            import: true,
            minecraft_dir: Some(mc_path),
            server_jar: None,
            java_home: None,
            inputs: Default::default(),
            output: Some(out_path.clone()),
        };

        let err_path = out_path.join("prepare-error.txt");
        match horizon_platform::prepare::prepare(&options, &|_line| {}) {
            Ok(_) => {
                let _ = std::fs::remove_file(&err_path);
                0
            }
            Err(e) => {
                let _ = std::fs::write(&err_path, format!("{e}"));
                -4
            }
        }
    }))
    .unwrap_or(-99)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeLaunchClient<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    game_home_dir: JString<'local>,
    session_file: JString<'local>,
    graphics_api: JString<'local>,
    resources_dir: JString<'local>,
) -> jint {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        horizon_client::audio::reset_android_audio();
        let Some(home_str) = jstring_to_string(&mut env, &game_home_dir) else {
            return -1;
        };
        let Some(session_str) = jstring_to_string(&mut env, &session_file) else {
            return -2;
        };
        let Some(api_str) = jstring_to_string(&mut env, &graphics_api) else {
            return -3;
        };
        let Some(res_str) = jstring_to_string(&mut env, &resources_dir) else {
            return -4;
        };

        let home_path = PathBuf::from(&home_str);
        let res_path = PathBuf::from(&res_str);
        let _ = std::fs::create_dir_all(&home_path);
        let root_path = home_path.parent().unwrap_or(&home_path);
        let selected_profile = read_selected_version_profile(&home_path, root_path);
        apply_dir_env_vars(&home_path, &res_path);
        unsafe {
            std::env::set_var("HORIZON_SESSION_FILE", session_str);
            std::env::set_var("HORIZON_GRAPHICS_API", api_str);
        }
        let has_explicit_version = std::env::var("HORIZON_ACTIVE_VERSION")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .is_some();
        if let Some(ref prof) = selected_profile {
            if !has_explicit_version {
                apply_version_env_vars(prof.protocol_id, Some(&prof.version_id));
            }
            if let Some(ref jar) = prof.jar_path {
                if jar.is_file() {
                    unsafe {
                        std::env::set_var("HORIZON_CLIENT_JAR", jar);
                    }
                }
            }
        } else if !has_explicit_version {
            apply_version_env_vars(horizon_client::entry::get_android_game_version(), None);
        }

        0
    }))
    .unwrap_or(-99)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeLaunchClientWithVersion<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    game_home_dir: JString<'local>,
    session_file: JString<'local>,
    graphics_api: JString<'local>,
    resources_dir: JString<'local>,
    active_version_id: JString<'local>,
    protocol_id: jint,
) -> jint {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        horizon_client::audio::reset_android_audio();
        let Some(home_str) = jstring_to_string(&mut env, &game_home_dir) else {
            return -1;
        };
        let Some(session_str) = jstring_to_string(&mut env, &session_file) else {
            return -2;
        };
        let Some(api_str) = jstring_to_string(&mut env, &graphics_api) else {
            return -3;
        };
        let Some(res_str) = jstring_to_string(&mut env, &resources_dir) else {
            return -4;
        };
        let ver_opt = jstring_to_string(&mut env, &active_version_id);

        let home_path = PathBuf::from(&home_str);
        let res_path = PathBuf::from(&res_str);
        let _ = std::fs::create_dir_all(&home_path);
        let root_path = home_path.parent().unwrap_or(&home_path);
        let selected_profile = read_selected_version_profile(&home_path, root_path);

        apply_dir_env_vars(&home_path, &res_path);
        apply_version_env_vars(protocol_id, ver_opt.as_deref());
        unsafe {
            std::env::set_var("HORIZON_SESSION_FILE", session_str);
            std::env::set_var("HORIZON_GRAPHICS_API", api_str);
            if let Some(ref prof) = selected_profile {
                if let Some(ref jar) = prof.jar_path {
                    if jar.is_file() {
                        std::env::set_var("HORIZON_CLIENT_JAR", jar);
                    }
                }
            }
        }

        0
    }))
    .unwrap_or(-99)
}

fn normalize_android_key_name(raw: &str) -> Option<String> {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed.is_empty() {
        return None;
    }
    let mapped = match trimmed.as_str() {
        "digit0" | "hotbar_0" | "hotbar0" => "0",
        "digit1" | "hotbar_1" | "hotbar1" => "1",
        "digit2" | "hotbar_2" | "hotbar2" => "2",
        "digit3" | "hotbar_3" | "hotbar3" => "3",
        "digit4" | "hotbar_4" | "hotbar4" => "4",
        "digit5" | "hotbar_5" | "hotbar5" => "5",
        "digit6" | "hotbar_6" | "hotbar6" => "6",
        "digit7" | "hotbar_7" | "hotbar7" => "7",
        "digit8" | "hotbar_8" | "hotbar8" => "8",
        "digit9" | "hotbar_9" | "hotbar9" => "9",
        "spacebar" => "space",
        "left_shift" | "shift_left" => "lshift",
        "right_shift" => "rshift",
        "left_ctrl" | "ctrl_left" | "lcontrol" => "lctrl",
        "right_ctrl" | "rcontrol" => "rctrl",
        "left_alt" => "lalt",
        "right_alt" => "ralt",
        other => other,
    };
    Some(mapped.to_string())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSendKey<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    key: JString<'local>,
    pressed: jboolean,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if let Some(key_str) = jstring_to_string(&mut env, &key)
            .and_then(|raw| normalize_android_key_name(&raw))
        {
            enqueue_android_input(horizon_client::entry::AndroidInputEvent::Key {
                key: key_str,
                pressed: pressed != 0,
            });
        }
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSendMouseButton<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    button: jint,
    pressed: jboolean,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        enqueue_android_input(horizon_client::entry::AndroidInputEvent::MouseButton {
            button,
            pressed: pressed != 0,
        });
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSendCursorDelta<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    dx: jni::sys::jfloat,
    dy: jni::sys::jfloat,
) {
    if !dx.is_finite() || !dy.is_finite() {
        return;
    }
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        enqueue_android_input(horizon_client::entry::AndroidInputEvent::CursorDelta { dx, dy });
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSendCursorPos<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    x: jni::sys::jfloat,
    y: jni::sys::jfloat,
) {
    if !x.is_finite() || !y.is_finite() {
        return;
    }
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        enqueue_android_input(horizon_client::entry::AndroidInputEvent::CursorPos {
            x: x.max(0.0),
            y: y.max(0.0),
        });
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSendScroll<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    dx: jni::sys::jfloat,
    dy: jni::sys::jfloat,
) {
    if !dx.is_finite() || !dy.is_finite() {
        return;
    }
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        enqueue_android_input(horizon_client::entry::AndroidInputEvent::Scroll { dx, dy });
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSendTouch<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    action: jint,
    x: jni::sys::jfloat,
    y: jni::sys::jfloat,
    dx: jni::sys::jfloat,
    dy: jni::sys::jfloat,
) {
    if !x.is_finite() || !y.is_finite() || !dx.is_finite() || !dy.is_finite() {
        return;
    }
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        enqueue_android_input(horizon_client::entry::AndroidInputEvent::Touch {
            action,
            x: x.max(0.0),
            y: y.max(0.0),
            dx,
            dy,
        });
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeIsCursorCaptured<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jboolean {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if horizon_client::entry::is_android_cursor_captured() {
            JNI_TRUE
        } else {
            JNI_FALSE
        }
    }))
    .unwrap_or(JNI_FALSE)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeIsImeWanted<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jboolean {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if horizon_client::entry::is_android_ime_wanted() {
            JNI_TRUE
        } else {
            JNI_FALSE
        }
    }))
    .unwrap_or(JNI_FALSE)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSendTextCommit<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    text: JString<'local>,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if let Some(s) = jstring_to_string(&mut env, &text) {
            if !s.is_empty() {
                enqueue_android_input(horizon_client::entry::AndroidInputEvent::TextCommit {
                    text: s,
                });
            }
        }
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeDismissIme<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        horizon_client::entry::dismiss_android_ime();
        enqueue_android_input(horizon_client::entry::AndroidInputEvent::DismissIme);
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeImeSetComposing<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    text: JString<'local>,
    new_cursor_pos: jint,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let s = jstring_to_string(&mut env, &text).unwrap_or_default();
        enqueue_android_input(horizon_client::entry::AndroidInputEvent::ImeSetComposing {
            text: s,
            new_cursor_position: new_cursor_pos,
        });
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeImeSetComposingRegion<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    start_utf16: jint,
    end_utf16: jint,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        enqueue_android_input(horizon_client::entry::AndroidInputEvent::ImeSetComposingRegion {
            start_utf16,
            end_utf16,
        });
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeImeFinishComposing<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        enqueue_android_input(horizon_client::entry::AndroidInputEvent::ImeFinishComposing);
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeImeCommitText<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    text: JString<'local>,
    new_cursor_pos: jint,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let s = jstring_to_string(&mut env, &text).unwrap_or_default();
        enqueue_android_input(horizon_client::entry::AndroidInputEvent::ImeCommitText {
            text: s,
            new_cursor_position: new_cursor_pos,
        });
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeImeDeleteSurrounding<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    before_utf16: jint,
    after_utf16: jint,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        enqueue_android_input(
            horizon_client::entry::AndroidInputEvent::ImeDeleteSurrounding {
                before_utf16,
                after_utf16,
            },
        );
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeImeSetSelection<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    start_utf16: jint,
    end_utf16: jint,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        enqueue_android_input(horizon_client::entry::AndroidInputEvent::ImeSetSelection {
            start_utf16,
            end_utf16,
        });
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeImeContextMenuAction<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    action_id: jint,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        enqueue_android_input(
            horizon_client::entry::AndroidInputEvent::ImeContextMenuAction { action_id },
        );
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeImeGetRevision<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jlong {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        horizon_client::entry::android_ime_revision() as jlong
    }))
    .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeImeGetSnapshot<
    'local,
>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let snap = horizon_client::entry::android_ime_snapshot();
        let json = serde_json::json!({
            "text": snap.text,
            "selStart": snap.sel_start,
            "selEnd": snap.sel_end,
            "compStart": snap.comp_start,
            "compEnd": snap.comp_end,
            "maxLength": snap.max_length,
            "multiline": snap.multiline,
            "revision": snap.revision,
        })
        .to_string();
        env.new_string(json)
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }))
    .unwrap_or(std::ptr::null_mut())
}

thread_local! {
    static AUDIO_BUF: std::cell::RefCell<Vec<f32>> = std::cell::RefCell::new(Vec::new());
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeMixAudio<
    'local,
>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
    out: JFloatArray<'local>,
    channels: jint,
    rate: jint,
) {
    if horizon_client::audio::is_android_audio_shutdown() {
        return;
    }
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if out.is_null() || horizon_client::audio::is_android_audio_shutdown() {
            return;
        }
        let len = match env.get_array_length(&out) {
            Ok(l) if l > 0 => l as usize,
            Ok(_) => return,
            Err(_) => {
                let _ = env.exception_clear();
                return;
            }
        };
        if len == 0 || len > 65536 {
            return;
        }
        AUDIO_BUF.with(|cell| {
            let mut buf = cell.borrow_mut();
            buf.resize(len, 0.0);
            buf.fill(0.0);
            horizon_client::audio::mix_android_audio(
                &mut buf,
                channels.max(1) as usize,
                rate.max(8000) as u32,
            );
            if env.set_float_array_region(&out, 0, &buf).is_err() {
                let _ = env.exception_clear();
            }
        });
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeIsBootDrawn<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jboolean {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if horizon_client::entry::is_android_boot_drawn() {
            JNI_TRUE
        } else {
            JNI_FALSE
        }
    }))
    .unwrap_or(JNI_FALSE)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeIsGameLoaded<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jboolean {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if horizon_client::entry::is_android_game_loaded() {
            JNI_TRUE
        } else {
            JNI_FALSE
        }
    }))
    .unwrap_or(JNI_FALSE)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSetResolutionScale<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    scale_percent: jint,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        horizon_client::entry::set_android_resolution_scale(scale_percent.clamp(10, 200) as u32);
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSetBuiltinShader<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    _enabled: jboolean,
    _strength_percent: jint,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        horizon_client::entry::set_android_builtin_shader(false, 0);
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSetHudHidden<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    hidden: jboolean,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        horizon_client::entry::set_android_hud_hidden(hidden != 0);
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSetHardwareKeyboardConnected<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    connected: jboolean,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        horizon_client::entry::set_android_hardware_keyboard(connected != 0);
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSetImeInsetPermille<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    permille: jint,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        horizon_client::entry::set_android_ime_inset_permille(permille);
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSetHardwareMouseConnected<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    connected: jboolean,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        horizon_client::entry::set_android_hardware_mouse(connected != 0);
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSetPointerConfig<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    style_id: jint,
    size_percent: jint,
    opacity_percent: jint,
    color_rgb: jint,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        horizon_client::entry::set_android_pointer_config(
            style_id.max(0) as u32,
            size_percent.max(50) as u32,
            opacity_percent.max(25) as u32,
            (color_rgb as u32) & 0x00FF_FFFF,
        );
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativePushGamepadState<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    buttons: jint,
    lx: f32,
    ly: f32,
    rx: f32,
    ry: f32,
    lt: f32,
    rt: f32,
    family: jint,
    connected: jboolean,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        horizon_client::entry::set_android_gamepad_state(
            buttons as u32,
            lx,
            ly,
            rx,
            ry,
            lt,
            rt,
            family.max(0) as u32,
            connected != 0,
        );
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSetGamepadSettings<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    look_sensitivity: f32,
    invert_y: jboolean,
    deadzone: f32,
    cursor_speed: f32,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        horizon_client::entry::set_android_gamepad_settings(
            look_sensitivity,
            invert_y != 0,
            deadzone,
            cursor_speed,
        );
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSetShaderFlags<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    _builtin_shader: jboolean,
    dynamic_shadows: jboolean,
    vhs_fisheye: jboolean,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        horizon_client::entry::set_android_shader_flags(
            false,
            dynamic_shadows != 0,
            vhs_fisheye != 0,
        );
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeInitShaderFlags<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    _builtin_shader: jboolean,
    dynamic_shadows: jboolean,
    vhs_fisheye: jboolean,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        horizon_client::entry::init_android_shader_flags(
            false,
            dynamic_shadows != 0,
            vhs_fisheye != 0,
        );
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeGetShaderFlags<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jint {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        horizon_client::entry::get_android_shader_flags() as jint
    }))
    .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSetVirtualMouse<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    enabled: jboolean,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        horizon_client::entry::set_android_virtual_mouse(enabled != 0);
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSetWindowAspect<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    aspect_milli: jint,
    stretch_to_fullscreen: jboolean,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let normalized_milli = if aspect_milli <= 100 {
            0
        } else {
            aspect_milli as u32
        };
        horizon_client::entry::set_android_window_aspect(
            normalized_milli,
            stretch_to_fullscreen != 0,
        );
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativePollTtsRequest<
    'local,
>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        match horizon_client::entry::poll_android_tts_request() {
            Some(req) => match env.new_string(req) {
                Ok(s) => s.into_raw(),
                Err(_) => {
                    let _ = env.exception_clear();
                    std::ptr::null_mut()
                }
            },
            None => std::ptr::null_mut(),
        }
    }))
    .unwrap_or(std::ptr::null_mut())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSetShaderPack<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    pack_name: JString<'local>,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if let Some(pack_str) = jstring_to_string(&mut env, &pack_name) {
            horizon_client::entry::set_android_shader_pack(pack_str);
        }
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeReloadShaderPack<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        horizon_client::entry::request_android_shader_pack_reload();
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSetModSetting<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    mod_id: JString<'local>,
    key: JString<'local>,
    value: JString<'local>,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Some(mod_str) = jstring_to_string(&mut env, &mod_id) else {
            return;
        };
        let Some(key_str) = jstring_to_string(&mut env, &key) else {
            return;
        };
        let Some(val_str) = jstring_to_string(&mut env, &value) else {
            return;
        };
        horizon_client::entry::push_android_mod_setting(mod_str, key_str, val_str);
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeReloadModConfigs<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        horizon_client::entry::request_android_mod_config_reload();
    }));
}

fn check_tracer_pid() -> bool {
    let Ok(status) = std::fs::read_to_string("/proc/self/status") else {
        return false;
    };
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("TracerPid:") {
            if let Ok(pid) = rest.trim().parse::<i32>() {
                return pid != 0;
            }
            return false;
        }
    }
    false
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeCheckRuntimeIntegrity<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    expected_pkg: JString<'local>,
) -> jint {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut flags: jint = 0;
        if check_tracer_pid() {
            flags |= 1;
        }
        let expected = jstring_to_string(&mut env, &expected_pkg)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "com.logosforgestudios.diamond".to_string());
        if let Ok(raw) = std::fs::read("/proc/self/cmdline") {
            let proc_name = raw
                .split(|&b| b == 0)
                .next()
                .and_then(|bytes| std::str::from_utf8(bytes).ok())
                .unwrap_or("");
            if !proc_name.is_empty()
                && (!proc_name.starts_with(expected.as_str())
                    || !proc_name.starts_with("com.logosforgestudios.diamond"))
            {
                flags |= 1 << 1;
            }
        }
        flags
    }))
    .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeIsRiding<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jboolean {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if horizon_client::entry::is_android_is_riding() {
            JNI_TRUE
        } else {
            JNI_FALSE
        }
    }))
    .unwrap_or(JNI_FALSE)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativePollClipboardWrite<
    'local,
>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        match horizon_client::entry::poll_android_clipboard_write() {
            Some(text) => match env.new_string(text) {
                Ok(s) => s.into_raw(),
                Err(_) => {
                    let _ = env.exception_clear();
                    std::ptr::null_mut()
                }
            },
            None => std::ptr::null_mut(),
        }
    }))
    .unwrap_or(std::ptr::null_mut())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativePollOpenUrl<
    'local,
>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jni::sys::jstring {
    match horizon_client::entry::poll_android_open_url() {
        Some(url) => env
            .new_string(url)
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut()),
        None => std::ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSyncClipboardRead<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    text: JString<'local>,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let value = env
            .get_string(&text)
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        horizon_client::entry::sync_android_clipboard_read(value);
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSetGameVersion<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    protocol_id: jint,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        apply_version_env_vars(protocol_id, None);
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSetActiveVersion<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    protocol_id: jint,
    active_version_id: JString<'local>,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let ver_opt = jstring_to_string(&mut env, &active_version_id);
        apply_version_env_vars(protocol_id, ver_opt.as_deref());
    }));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeGetGameVersion<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jint {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        horizon_client::entry::get_android_game_version() as jint
    }))
    .unwrap_or(777)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeDmodVerifyFile<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    file_path: JString<'local>,
) -> jstring {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let path_str = env
            .get_string(&file_path)
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let json = diamond_dmod_core::facade::verify_dmod_file_json(std::path::Path::new(&path_str));
        env.new_string(json)
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }))
    .unwrap_or(std::ptr::null_mut())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeDmodScanAndResolve<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    mods_dir: JString<'local>,
) -> jstring {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let dir_str = env
            .get_string(&mods_dir)
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let json = diamond_dmod_core::facade::scan_and_resolve_mods_dir_json(std::path::Path::new(&dir_str));
        env.new_string(json)
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }))
    .unwrap_or(std::ptr::null_mut())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeDmodLoadConfigSchema<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    game_dir: JString<'local>,
    dmod_path: JString<'local>,
) -> jstring {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let g = env
            .get_string(&game_dir)
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let p = env
            .get_string(&dmod_path)
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let json = diamond_dmod_core::facade::load_mod_config_schema_json(
            std::path::Path::new(&g),
            std::path::Path::new(&p),
        );
        env.new_string(json)
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }))
    .unwrap_or(std::ptr::null_mut())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeDmodSaveConfigValue<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    game_dir: JString<'local>,
    dmod_path: JString<'local>,
    mod_id: JString<'local>,
    key: JString<'local>,
    value: JString<'local>,
) -> jstring {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let g = env.get_string(&game_dir).map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let p = env.get_string(&dmod_path).map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let m = env.get_string(&mod_id).map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let k = env.get_string(&key).map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let v = env.get_string(&value).map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let dmod_opt = if p.is_empty() { None } else { Some(std::path::Path::new(p.as_str())) };
        let json = diamond_dmod_core::facade::save_mod_config_value_json(
            std::path::Path::new(&g),
            dmod_opt,
            &m,
            &k,
            &v,
        );
        env.new_string(json)
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }))
    .unwrap_or(std::ptr::null_mut())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeDmodResetConfig<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    game_dir: JString<'local>,
    dmod_path: JString<'local>,
) -> jstring {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let g = env.get_string(&game_dir).map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let p = env.get_string(&dmod_path).map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let json = diamond_dmod_core::facade::reset_mod_config_json(
            std::path::Path::new(&g),
            std::path::Path::new(&p),
        );
        env.new_string(json)
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }))
    .unwrap_or(std::ptr::null_mut())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeDmodListSettingsPages<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    mods_dir: JString<'local>,
) -> jstring {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let d = env.get_string(&mods_dir).map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let json = diamond_dmod_core::facade::list_dynamic_settings_pages_json(std::path::Path::new(&d));
        env.new_string(json)
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }))
    .unwrap_or(std::ptr::null_mut())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeDmodGetAbiInfo<
    'local,
>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let json = diamond_dmod_core::facade::get_abi_info_json();
        env.new_string(json)
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }))
    .unwrap_or(std::ptr::null_mut())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_logosforgestudios_diamond_engine_HorizonNativeBridge_nativeSetDeviceTelemetry<
    'local,
>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    refresh_hz: jint,
    thermal_headroom: jni::sys::jfloat,
    total_ram_mb: jint,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        horizon_client::game::dmod::set_device_telemetry(
            refresh_hz.max(30) as u32,
            thermal_headroom,
            total_ram_mb.max(0) as u32,
        );
    }));
}
