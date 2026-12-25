use diamond_dmod_core::abi::{is_known_host_function, is_supported_api_version, API_VERSION_STR, CURRENT_API_VERSION_STR, DMOD_CORE_VERSION};
use diamond_dmod_core::config::{
    list_dynamic_settings_pages, load_config_schema, reset_config_to_defaults, save_config_value,
};
use diamond_dmod_core::facade::{
    get_abi_info_json, load_mod_config_schema_json, save_mod_config_value_json,
    scan_and_resolve_mods_dir_json, verify_dmod_file_json,
};
use diamond_dmod_core::hooks::{
    CapabilityGate, DynamicRegistryHub, HookBus, HookEntry, HookPhase, ObjectShare,
};
use diamond_dmod_core::manifest::{extract_dmod_bytes, parse_manifest_json};
use diamond_dmod_core::resolver::{resolve_manifests, scan_and_resolve_mods_dir};
use diamond_dmod_core::semver::{SemVer, VersionPredicate};
use diamond_dmod_core::verifier::{verify_dmod_bytes, VerificationStatus};
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;

fn make_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut zw = zip::ZipWriter::new(&mut cursor);
        let opts = SimpleFileOptions::default();
        for (name, data) in entries {
            zw.start_file(*name, opts).unwrap();
            zw.write_all(data).unwrap();
        }
        zw.finish().unwrap();
    }
    cursor.into_inner()
}

fn minimal_wasm_with_import_and_export(import_mod: &str, import_fn: &str, export_fn: &str) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"\0asm\x01\0\0\0");

    // Type section (id=1): 1 type: () -> ()
    let type_sec = vec![1, 0x60, 0, 0];
    out.push(1);
    out.push(type_sec.len() as u8);
    out.extend_from_slice(&type_sec);

    // Import section (id=2): 1 func import
    let mut imp_sec = vec![1];
    imp_sec.push(import_mod.len() as u8);
    imp_sec.extend_from_slice(import_mod.as_bytes());
    imp_sec.push(import_fn.len() as u8);
    imp_sec.extend_from_slice(import_fn.as_bytes());
    imp_sec.push(0x00); // func
    imp_sec.push(0x00); // type 0
    out.push(2);
    out.push(imp_sec.len() as u8);
    out.extend_from_slice(&imp_sec);

    // Function section (id=3): 1 local func of type 0
    let func_sec = vec![1, 0];
    out.push(3);
    out.push(func_sec.len() as u8);
    out.extend_from_slice(&func_sec);

    // Memory section (id=5): 1 memory min=1
    let mem_sec = vec![1, 0, 1];
    out.push(5);
    out.push(mem_sec.len() as u8);
    out.extend_from_slice(&mem_sec);

    // Export section (id=7): memory + export_fn
    let mut exp_sec = vec![2];
    exp_sec.push(6);
    exp_sec.extend_from_slice(b"memory");
    exp_sec.push(0x02);
    exp_sec.push(0x00);
    exp_sec.push(export_fn.len() as u8);
    exp_sec.extend_from_slice(export_fn.as_bytes());
    exp_sec.push(0x00);
    exp_sec.push(0x01);
    out.push(7);
    out.push(exp_sec.len() as u8);
    out.extend_from_slice(&exp_sec);

    // Code section (id=10): 1 empty body
    let code_sec = vec![1, 2, 0, 0x0b];
    out.push(10);
    out.push(code_sec.len() as u8);
    out.extend_from_slice(&code_sec);

    out
}

#[test]
fn semver_and_predicates_work() {
    let v = SemVer::parse("1.21.4").unwrap();
    assert!(VersionPredicate::parse(">=1.21.0 <1.22.0").unwrap().matches(&v));
    assert!(VersionPredicate::parse("^1.21.0").unwrap().matches(&v));
    assert!(VersionPredicate::parse("~1.21.0").unwrap().matches(&v));
    assert!(VersionPredicate::parse("1.20.* || 1.21.*").unwrap().matches(&v));
    assert!(!VersionPredicate::parse(">=1.22.0").unwrap().matches(&v));
    assert!(SemVer::parse("1.0.0-alpha.1").unwrap() < SemVer::parse("1.0.0").unwrap());
    assert!(SemVer::parse("1.0.0.100").unwrap() > SemVer::parse("1.0.0.99").unwrap());
}

#[test]
fn builtin_shader_host_fn_is_removed_from_canonical_abi() {
    assert!(!is_known_host_function("set_builtin_shader"));
    assert!(is_known_host_function("set_shader_pack"));
    assert!(is_known_host_function("list_shader_packs"));
    assert!(is_known_host_function("dmod_register_settings_page"));
    assert!(is_known_host_function("object_share_set"));
    assert!(is_known_host_function("hook_register"));
    assert_eq!(DMOD_CORE_VERSION, "1.0.1.00");
    assert_eq!(API_VERSION_STR, "1.0.1.00");
    assert_eq!(CURRENT_API_VERSION_STR, "1.0.1.00");
    assert!(is_supported_api_version("1.0.1.00"));
    assert!(is_supported_api_version("1.0.100"));
    assert!(is_supported_api_version("8"));
    assert!(!is_supported_api_version("2.0.0"));
}

#[test]
fn verifier_accepts_valid_dmod_and_rejects_removed_or_unknown_imports() {
    let manifest = r#"{
        "id": "sample_renderer",
        "name": "Sample Renderer",
        "version": "1.0.0",
        "api_version": "1.0.100",
        "environment": "client",
        "license": "MIT",
        "wasm": "mod.wasm",
        "depends": { "minecraft": ">=1.21.4", "dmod-loader": ">=1.0.100" },
        "settings_pages": [
            { "id": "graphics_ext", "title": "Graphics Extension", "icon": "tune", "category": "video" }
        ],
        "settings": [
            { "key": "enabled", "label": "Enabled", "type": "toggle", "default": true, "page_id": "graphics_ext" }
        ]
    }"#;
    let good_wasm = minimal_wasm_with_import_and_export("env", "set_shader_pack", "dmod_init");
    let good_zip = make_zip(&[("dmod.json", manifest.as_bytes()), ("mod.wasm", &good_wasm)]);
    let report = verify_dmod_bytes(&good_zip);
    assert_eq!(report.status, VerificationStatus::Ok, "errors: {:?}, warnings: {:?}", report.errors, report.warnings);
    assert_eq!(report.mod_id, "sample_renderer");
    assert_eq!(report.exported_hooks, vec!["dmod_init"]);
    assert_eq!(report.imported_host_fns, vec!["set_shader_pack"]);
    assert_eq!(report.settings_pages, 1);

    let bad_wasm = minimal_wasm_with_import_and_export("env", "set_builtin_shader", "dmod_init");
    let bad_zip = make_zip(&[("dmod.json", manifest.as_bytes()), ("mod.wasm", &bad_wasm)]);
    let bad_report = verify_dmod_bytes(&bad_zip);
    assert_eq!(bad_report.status, VerificationStatus::Error);
    assert!(bad_report.errors.iter().any(|e| e.contains("set_builtin_shader")));
}

#[test]
fn adversarial_path_traversal_and_corrupt_wasm_rejected() {
    let evil_zip = make_zip(&[("../escape.txt", b"boom"), ("dmod.json", b"{}")]);
    assert!(extract_dmod_bytes(&evil_zip).is_err());

    let corrupt_wasm_zip = make_zip(&[
        ("dmod.json", br#"{"id":"bad_mod","version":"1.0.0","api_version":"1.0.100","license":"MIT","wasm":"mod.wasm"}"#),
        ("mod.wasm", b"NOT_A_WASM_BINARY"),
    ]);
    let report = verify_dmod_bytes(&corrupt_wasm_zip);
    assert_eq!(report.status, VerificationStatus::Error);
    assert!(report.errors.iter().any(|e| e.contains("WASM magic")));
}

#[test]
fn dependency_resolution_handles_order_conflicts_and_cycles() {
    let a = parse_manifest_json(r#"{"id":"mod_a","version":"1.0.0","depends":{"minecraft":">=1.21.4"}}"#).unwrap();
    let b = parse_manifest_json(r#"{"id":"mod_b","version":"1.0.0","depends":{"mod_a":">=1.0.0"}}"#).unwrap();
    let order = resolve_manifests(&[b.clone(), a.clone()]).unwrap();
    assert_eq!(order, vec!["mod_a", "mod_b"]);

    let conflict = parse_manifest_json(r#"{"id":"mod_c","version":"1.0.0","conflicts":{"mod_a":"*"}}"#).unwrap();
    let err = resolve_manifests(&[a.clone(), conflict]).unwrap_err();
    assert!(err.iter().any(|d| d.code == "MOD_CONFLICT"));

    let cyc1 = parse_manifest_json(r#"{"id":"cyc_1","version":"1.0.0","depends":{"cyc_2":"*"}}"#).unwrap();
    let cyc2 = parse_manifest_json(r#"{"id":"cyc_2","version":"1.0.0","depends":{"cyc_1":"*"}}"#).unwrap();
    let cyc_err = resolve_manifests(&[cyc1, cyc2]).unwrap_err();
    assert!(cyc_err.iter().any(|d| d.code == "CYCLIC_DEPENDENCY"));
}

#[test]
fn config_engine_and_facade_roundtrip() {
    let tmp = std::env::temp_dir().join(format!("diamond_dmod_core_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let mods_dir = tmp.join("mods");
    std::fs::create_dir_all(&mods_dir).unwrap();

    let manifest = r##"{
        "id": "shader_host_mod",
        "name": "Shader Host Mod",
        "version": "1.0.0",
        "api_version": "1.0.100",
        "license": "LGPL-3.0",
        "wasm": "mod.wasm",
        "settings_pages": [
            { "id": "shader_packs", "title": "Shader Packs", "icon": "layers", "category": "video" }
        ],
        "settings": [
            { "key": "shadow_res", "label": "Shadow Resolution", "type": "int_slider", "default": 1024, "min": 256, "max": 4096, "page_id": "shader_packs" },
            { "key": "tint", "label": "Tint", "type": "color", "default": "#FFFFFF", "page_id": "shader_packs" }
        ]
    }"##;
    let wasm = minimal_wasm_with_import_and_export("env", "set_shader_pack", "dmod_init");
    let dmod_bytes = make_zip(&[("dmod.json", manifest.as_bytes()), ("mod.wasm", &wasm)]);
    let dmod_path = mods_dir.join("shader_host_mod.dmod");
    std::fs::write(&dmod_path, &dmod_bytes).unwrap();

    let res = scan_and_resolve_mods_dir(&mods_dir).unwrap();
    assert!(res.ok);
    assert_eq!(res.load_order, vec!["shader_host_mod"]);

    let pages = list_dynamic_settings_pages(&mods_dir).unwrap();
    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].page.id, "shader_packs");

    let saved = save_config_value(&tmp, Some(&dmod_path), "shader_host_mod", "shadow_res", "99999").unwrap();
    assert_eq!(saved, "4096");
    let schema = load_config_schema(&tmp, &dmod_path).unwrap();
    assert_eq!(schema.values.get("shadow_res").map(String::as_str), Some("4096"));

    let reset = reset_config_to_defaults(&tmp, &dmod_path).unwrap();
    assert_eq!(reset.values.get("shadow_res").map(String::as_str), Some("1024"));

    assert!(verify_dmod_file_json(&dmod_path).contains("\"OK\""));
    assert!(scan_and_resolve_mods_dir_json(&mods_dir).contains("\"shader_host_mod\""));
    assert!(load_mod_config_schema_json(&tmp, &dmod_path).contains("\"shader_packs\""));
    assert!(save_mod_config_value_json(&tmp, Some(&dmod_path), "shader_host_mod", "tint", "#00ffaa").contains("#00FFAA"));
    assert!(get_abi_info_json().contains("\"1.0.1.00\""));

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn hooks_capabilities_object_share_and_registries_work() {
    let mut bus = HookBus::default();
    bus.register(HookEntry {
        mod_id: "mod_low".into(),
        target: "render.world.after_translucent".into(),
        phase: HookPhase::Post,
        priority: 10,
        export_fn: "dmod_on_hook".into(),
    })
    .unwrap();
    bus.register(HookEntry {
        mod_id: "mod_high".into(),
        target: "render.world.after_translucent".into(),
        phase: HookPhase::Post,
        priority: 100,
        export_fn: "dmod_on_hook".into(),
    })
    .unwrap();
    let listeners = bus.listeners("render.world.after_translucent", HookPhase::Post);
    assert_eq!(listeners.len(), 2);
    assert_eq!(listeners[0].mod_id, "mod_high");

    let mut gate = CapabilityGate::default();
    gate.grant_for_mod("mod_high", &["shader_pipeline".into()]);
    assert!(gate.check("mod_high", "shader_pipeline").is_ok());
    assert!(gate.check("mod_high", "write_world").is_err());

    let mut share = ObjectShare::default();
    assert!(share.set("invalid_key", "x").is_err());
    share.set("mod_high:active_pack", "pack_a").unwrap();
    assert_eq!(share.get("mod_high:active_pack"), Some("pack_a"));

    let mut reg = DynamicRegistryHub::default();
    reg.register("diamond:settings_page", "mod_high:shaders", serde_json::json!({"title":"Shaders"})).unwrap();
    assert!(reg.register("diamond:settings_page", "mod_high:shaders", serde_json::json!({})).is_err());
    assert_eq!(reg.list_ids("diamond:settings_page"), vec!["mod_high:shaders"]);
}

#[test]
fn fabric_parity_virtual_containers_and_api_1_0_100_policy() {
    let virtuals = diamond_dmod_core::builtin_virtual_versions();
    let expected = SemVer::parse("1.0.1.00").unwrap();
    for id in [
        "diamondloader",
        "diamondapi",
        "dmod-loader",
        "diamond-api",
        "fabricloader",
        "fabric-api",
        "fabric",
    ] {
        assert_eq!(
            virtuals.get(id),
            Some(&expected),
            "virtual container '{}' must be version 1.0.100",
            id
        );
    }

    assert!(is_supported_api_version("1.0.1.00"));
    assert!(is_supported_api_version("1.0.100"));
    assert!(!is_supported_api_version("9"));
    assert!(!is_supported_api_version("V9"));
    assert!(!is_supported_api_version("v9"));
    assert!(!is_supported_api_version("2.0.0"));

    // Verify a mod declaring api_version "V9" is rejected with 1.0.100 error message
    let v9_zip = make_zip(&[
        (
            "dmod.json",
            br#"{"id":"bad_v9_mod","version":"1.0.0","api_version":"V9","license":"MIT"}"#,
        ),
    ]);
    let rep = verify_dmod_bytes(&v9_zip);
    assert_eq!(rep.status, VerificationStatus::Error);
    assert!(rep.errors.iter().any(|e| e.contains("1.0.1.00")));
}

#[test]
fn fabric_mod_json_entrypoints_mixins_access_widener_and_breaks() {
    let fabric_json = r#"{
        "id": "fabric_compat_mod",
        "name": "Fabric Compat Mod",
        "version": "1.2.3",
        "api_version": "1.0.100",
        "environment": "client",
        "license": ["MIT", "Apache-2.0"],
        "entrypoints": {
            "preLaunch": ["dmod_pre_launch"],
            "main": [{ "value": "dmod_init" }],
            "client": "dmod_client_init",
            "server": ["dmod_server_init"],
            "modmenu": ["dmod_modmenu_init"]
        },
        "mixins": [
            "fabric_compat.mixins.json",
            { "config": "fabric_compat.client.mixins.json", "environment": "client" }
        ],
        "accessWidener": "fabric_compat.accesswidener",
        "provides": ["compat_api"],
        "depends": {
            "fabricloader": ">=1.0.100",
            "fabric-api": "^1.0.100",
            "diamondloader": ">=1.0.100",
            "diamondapi": ">=1.0.100",
            "minecraft": ">=1.21.4"
        },
        "recommends": { "optional_helper": ">=1.0.0" },
        "suggests": { "nice_to_have": "*" },
        "breaks": { "broken_legacy": "<2.0.0" },
        "conflicts": { "conflicting_mod": "*" }
    }"#;
    let wasm = minimal_wasm_with_import_and_export("env", "log", "dmod_init");
    let archive = make_zip(&[
        ("fabric.mod.json", fabric_json.as_bytes()),
        ("mod.wasm", &wasm),
    ]);
    let report = verify_dmod_bytes(&archive);
    assert_eq!(
        report.status,
        VerificationStatus::Ok,
        "errors: {:?}, warnings: {:?}",
        report.errors,
        report.warnings
    );
    let m = report.manifest.unwrap();
    assert_eq!(m.entrypoints.get("preLaunch").unwrap(), &vec!["dmod_pre_launch"]);
    assert_eq!(m.entrypoints.get("main").unwrap(), &vec!["dmod_init"]);
    assert_eq!(m.entrypoints.get("client").unwrap(), &vec!["dmod_client_init"]);
    assert_eq!(m.entrypoints.get("server").unwrap(), &vec!["dmod_server_init"]);
    assert_eq!(m.entrypoints.get("modmenu").unwrap(), &vec!["dmod_modmenu_init"]);
    assert_eq!(
        m.mixins,
        vec!["fabric_compat.mixins.json", "fabric_compat.client.mixins.json"]
    );
    assert_eq!(m.access_widener.as_deref(), Some("fabric_compat.accesswidener"));

    // Resolution with broken_legacy triggers MOD_BREAKS
    let legacy = parse_manifest_json(r#"{"id":"broken_legacy","version":"1.5.0"}"#).unwrap();
    let err = resolve_manifests(&[m.clone(), legacy]).unwrap_err();
    assert!(err.iter().any(|d| d.code == "MOD_BREAKS"));

    // Resolution with clean environment succeeds (recommends missing is only a warning)
    let order = resolve_manifests(&[m]).unwrap();
    assert_eq!(order, vec!["fabric_compat_mod"]);
}

#[test]
fn jar_in_jar_extraction_and_resolution_works() {
    let tmp = std::env::temp_dir().join(format!("diamond_dmod_jij_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let mods_dir = tmp.join("mods");
    std::fs::create_dir_all(&mods_dir).unwrap();

    let wasm = minimal_wasm_with_import_and_export("env", "log", "dmod_init");
    let inner_manifest = r#"{
        "id": "jij_inner_lib",
        "version": "1.0.0",
        "api_version": "1.0.100",
        "license": "MIT",
        "wasm": "mod.wasm"
    }"#;
    let inner_zip = make_zip(&[
        ("dmod.json", inner_manifest.as_bytes()),
        ("mod.wasm", &wasm),
    ]);

    let outer_manifest = r#"{
        "id": "jij_outer_mod",
        "version": "1.0.0",
        "api_version": "1.0.100",
        "license": "MIT",
        "wasm": "mod.wasm",
        "depends": { "jij_inner_lib": "^1.0.0", "fabricloader": ">=1.0.100" },
        "jars": [{ "file": "META-INF/jars/jij_inner_lib.dmod" }]
    }"#;
    let outer_zip = make_zip(&[
        ("dmod.json", outer_manifest.as_bytes()),
        ("mod.wasm", &wasm),
        ("META-INF/jars/jij_inner_lib.dmod", &inner_zip),
    ]);

    let nested = diamond_dmod_core::extract_nested_dmods(&outer_zip, 0).unwrap();
    assert_eq!(nested.len(), 1);
    assert_eq!(nested[0].0, "META-INF/jars/jij_inner_lib.dmod");
    assert_eq!(nested[0].1.manifest.id, "jij_inner_lib");

    std::fs::write(mods_dir.join("jij_outer_mod.dmod"), &outer_zip).unwrap();
    let res = scan_and_resolve_mods_dir(&mods_dir).unwrap();
    assert!(res.ok, "diagnostics: {:?}", res.diagnostics);
    assert_eq!(res.load_order, vec!["jij_inner_lib", "jij_outer_mod"]);

    // Unsafe JiJ path is rejected by verifier
    let evil_jij = make_zip(&[(
        "dmod.json",
        br#"{"id":"evil_jij","version":"1.0.0","api_version":"1.0.100","license":"MIT","jars":[{"file":"../escape.dmod"}]}"#,
    )]);
    let bad = verify_dmod_bytes(&evil_jij);
    assert_eq!(bad.status, VerificationStatus::Error);
    assert!(bad.errors.iter().any(|e| e.contains("invalid nested jar path")));

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn hook_bus_priority_cancellation_and_return_override_deterministic() {
    let mut bus = HookBus::default();
    bus.register(HookEntry {
        mod_id: "mod_low".into(),
        target: "entity.damage".into(),
        phase: HookPhase::ModifyValue,
        priority: 10,
        export_fn: "on_damage".into(),
    })
    .unwrap();
    bus.register(HookEntry {
        mod_id: "mod_high".into(),
        target: "entity.damage".into(),
        phase: HookPhase::ModifyValue,
        priority: 100,
        export_fn: "on_damage".into(),
    })
    .unwrap();
    bus.register(HookEntry {
        mod_id: "mod_mid".into(),
        target: "entity.damage".into(),
        phase: HookPhase::ModifyValue,
        priority: 50,
        export_fn: "on_damage".into(),
    })
    .unwrap();

    // Non-cancelling chain: high (+5) -> mid (*2) -> low (+1)
    let mut order = Vec::new();
    let res = bus.dispatch_with("entity.damage", HookPhase::ModifyValue, 10.0, |entry, val| {
        order.push(entry.mod_id.clone());
        match entry.mod_id.as_str() {
            "mod_high" => (false, Some(val + 5.0)),
            "mod_mid" => (false, Some(val * 2.0)),
            "mod_low" => (false, Some(val + 1.0)),
            _ => (false, None),
        }
    });
    assert!(!res.cancelled);
    assert_eq!(res.invoked_count, 3);
    assert_eq!(res.return_value, 31.0);
    assert_eq!(order, vec!["mod_high", "mod_mid", "mod_low"]);

    // Cancelling at mod_mid short-circuits mod_low
    let res_cancel = bus.dispatch_with("entity.damage", HookPhase::ModifyValue, 10.0, |entry, val| {
        if entry.mod_id == "mod_mid" {
            (true, Some(0.0))
        } else {
            (false, Some(val + 5.0))
        }
    });
    assert!(res_cancel.cancelled);
    assert_eq!(res_cancel.invoked_count, 2);
    assert_eq!(res_cancel.return_value, 0.0);
}

#[test]
fn settings_all_types_subpages_validation_and_reset_roundtrip() {
    let tmp = std::env::temp_dir().join(format!("diamond_dmod_cfg_full_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let mods_dir = tmp.join("mods");
    std::fs::create_dir_all(&mods_dir).unwrap();

    let manifest = r##"{
        "id": "full_settings_mod",
        "name": "Full Settings Mod",
        "version": "1.0.0",
        "api_version": "1.0.100",
        "license": "MIT",
        "settings_pages": [
            { "id": "general", "title": "General", "icon": "settings", "category": "main" },
            { "id": "advanced", "title": "Advanced", "icon": "tune", "category": "main" }
        ],
        "settings": [
            { "key": "enabled", "label": "Enabled", "type": "bool", "default": true, "page_id": "general" },
            { "key": "threads", "label": "Threads", "type": "int", "default": 4, "min": 1, "max": 16, "page_id": "general" },
            { "key": "scale", "label": "Scale", "type": "float", "default": 1.0, "min": 0.5, "max": 2.0, "step": 0.25, "page_id": "advanced" },
            { "key": "mode", "label": "Mode", "type": "enum", "default": "fast", "options": ["fast", "fancy", "ultra"], "page_id": "advanced" },
            { "key": "label", "label": "Label", "type": "text", "default": "hello", "page_id": "advanced" },
            { "key": "accent", "label": "Accent", "type": "color", "default": "#336699", "page_id": "advanced" }
        ]
    }"##;
    let dmod_path = mods_dir.join("full_settings_mod.dmod");
    std::fs::write(&dmod_path, make_zip(&[("dmod.json", manifest.as_bytes())])).unwrap();

    assert_eq!(save_config_value(&tmp, Some(&dmod_path), "full_settings_mod", "enabled", "off").unwrap(), "false");
    assert_eq!(save_config_value(&tmp, Some(&dmod_path), "full_settings_mod", "threads", "99").unwrap(), "16");
    assert_eq!(save_config_value(&tmp, Some(&dmod_path), "full_settings_mod", "scale", "1.75").unwrap(), "1.75");
    assert_eq!(save_config_value(&tmp, Some(&dmod_path), "full_settings_mod", "mode", "ultra").unwrap(), "ultra");
    assert!(save_config_value(&tmp, Some(&dmod_path), "full_settings_mod", "mode", "invalid_opt").is_err());
    assert_eq!(save_config_value(&tmp, Some(&dmod_path), "full_settings_mod", "label", "world").unwrap(), "world");
    assert_eq!(save_config_value(&tmp, Some(&dmod_path), "full_settings_mod", "accent", "#aabbcc").unwrap(), "#AABBCC");

    let loaded = load_config_schema(&tmp, &dmod_path).unwrap();
    assert_eq!(loaded.pages.len(), 2);
    assert_eq!(loaded.values.get("enabled").map(String::as_str), Some("false"));
    assert_eq!(loaded.values.get("threads").map(String::as_str), Some("16"));
    assert_eq!(loaded.values.get("scale").map(String::as_str), Some("1.75"));
    assert_eq!(loaded.values.get("mode").map(String::as_str), Some("ultra"));
    assert_eq!(loaded.values.get("label").map(String::as_str), Some("world"));
    assert_eq!(loaded.values.get("accent").map(String::as_str), Some("#AABBCC"));

    let reset = reset_config_to_defaults(&tmp, &dmod_path).unwrap();
    assert_eq!(reset.values.get("enabled").map(String::as_str), Some("true"));
    assert_eq!(reset.values.get("threads").map(String::as_str), Some("4"));
    assert_eq!(reset.values.get("mode").map(String::as_str), Some("fast"));

    let _ = std::fs::remove_dir_all(&tmp);
}
