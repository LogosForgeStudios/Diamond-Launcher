use crate::abi::{
    CURRENT_API_VERSION_STR, DMOD_CORE_VERSION, KNOWN_EXPORT_HOOKS, KNOWN_HOST_FUNCTIONS,
    TARGET_HORIZON_VERSION, TARGET_MC_VERSION,
};
use crate::config::{
    list_dynamic_settings_pages, load_config_schema, reset_config_to_defaults, save_config_value,
};
use crate::resolver::scan_and_resolve_mods_dir;
use crate::verifier::verify_dmod_file;
use serde::Serialize;
use std::path::Path;

#[derive(Serialize)]
struct ErrorJson {
    error: String,
}

#[derive(Serialize)]
struct AbiInfoJson<'a> {
    core_version: &'a str,
    api_version: &'a str,
    target_mc_version: &'a str,
    target_horizon_version: &'a str,
    host_function_count: usize,
    export_hook_count: usize,
    host_functions: &'a [&'a str],
    export_hooks: &'a [&'a str],
}

pub fn verify_dmod_file_json(path: &Path) -> String {
    let report = verify_dmod_file(path);
    serde_json::to_string(&report).unwrap_or_else(|e| {
        serde_json::to_string(&ErrorJson {
            error: e.to_string(),
        })
        .unwrap_or_else(|_| "{\"error\":\"serialization failed\"}".to_string())
    })
}

pub fn scan_and_resolve_mods_dir_json(mods_dir: &Path) -> String {
    match scan_and_resolve_mods_dir(mods_dir) {
        Ok(res) => serde_json::to_string(&res).unwrap_or_else(|e| {
            format!("{{\"ok\":false,\"error\":\"{}\"}}", e)
        }),
        Err(e) => serde_json::to_string(&ErrorJson {
            error: e.to_string(),
        })
        .unwrap_or_else(|_| "{\"error\":\"scan failed\"}".to_string()),
    }
}

pub fn load_mod_config_schema_json(game_dir: &Path, dmod_path: &Path) -> String {
    match load_config_schema(game_dir, dmod_path) {
        Ok(schema) => serde_json::to_string(&schema).unwrap_or_else(|e| {
            format!("{{\"error\":\"{}\"}}", e)
        }),
        Err(e) => serde_json::to_string(&ErrorJson {
            error: e.to_string(),
        })
        .unwrap_or_else(|_| "{\"error\":\"schema load failed\"}".to_string()),
    }
}

pub fn save_mod_config_value_json(
    game_dir: &Path,
    dmod_path: Option<&Path>,
    mod_id: &str,
    key: &str,
    value: &str,
) -> String {
    match save_config_value(game_dir, dmod_path, mod_id, key, value) {
        Ok(normalized) => serde_json::json!({ "ok": true, "value": normalized }).to_string(),
        Err(e) => serde_json::json!({ "ok": false, "error": e.to_string() }).to_string(),
    }
}

pub fn reset_mod_config_json(game_dir: &Path, dmod_path: &Path) -> String {
    match reset_config_to_defaults(game_dir, dmod_path) {
        Ok(schema) => serde_json::to_string(&schema).unwrap_or_else(|e| {
            format!("{{\"error\":\"{}\"}}", e)
        }),
        Err(e) => serde_json::to_string(&ErrorJson {
            error: e.to_string(),
        })
        .unwrap_or_else(|_| "{\"error\":\"reset failed\"}".to_string()),
    }
}

pub fn list_dynamic_settings_pages_json(mods_dir: &Path) -> String {
    match list_dynamic_settings_pages(mods_dir) {
        Ok(pages) => serde_json::to_string(&pages)
            .unwrap_or_else(|e| format!("{{\"error\":\"{}\"}}", e)),
        Err(e) => serde_json::to_string(&ErrorJson {
            error: e.to_string(),
        })
        .unwrap_or_else(|_| "{\"error\":\"failed to list settings pages\"}".to_string()),
    }
}
pub fn get_abi_info_json() -> String {
    let info = AbiInfoJson {
        core_version: DMOD_CORE_VERSION,
        api_version: CURRENT_API_VERSION_STR,
        target_mc_version: TARGET_MC_VERSION,
        target_horizon_version: TARGET_HORIZON_VERSION,
        host_function_count: KNOWN_HOST_FUNCTIONS.len(),
        export_hook_count: KNOWN_EXPORT_HOOKS.len(),
        host_functions: KNOWN_HOST_FUNCTIONS,
        export_hooks: KNOWN_EXPORT_HOOKS,
    };
    serde_json::to_string(&info).unwrap_or_else(|_| "{}".to_string())
}
