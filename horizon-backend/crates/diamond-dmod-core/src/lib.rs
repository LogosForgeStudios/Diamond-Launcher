pub mod abi;
pub mod config;
pub mod errors;
pub mod facade;
pub mod hooks;
pub mod manifest;
pub mod resolver;
pub mod semver;
pub mod verifier;
pub mod wasm_inspect;

pub use abi::{
    is_known_export_hook, is_known_host_function, is_supported_api_version, API_VERSION_STR,
    CURRENT_API_VERSION_CODE, CURRENT_API_VERSION_STR, DMOD_CORE_VERSION, KNOWN_EXPORT_HOOKS,
    KNOWN_HOST_FUNCTIONS, TARGET_HORIZON_VERSION, TARGET_MC_VERSION,
};
pub use config::{
    list_dynamic_settings_pages, load_config_schema, reset_config_to_defaults, save_config_value,
    DmodConfigSchema, DynamicSettingsPageEntry,
};
pub use errors::{DiagnosticItem, DiagnosticSeverity, DmodError};
pub use hooks::{CapabilityGate, DynamicRegistryHub, HookBus, HookDispatchResult, HookEntry, HookPhase, ObjectShare};
pub use manifest::{
    extract_dmod_bytes, extract_nested_dmods, is_valid_mod_id, parse_manifest_json, DmodManifest,
    HookDeclaration, NestedJarRef, SettingFieldSpec, SettingFieldType, SettingsPageSpec,
};
pub use resolver::{builtin_virtual_versions, discover_mods_dir, resolve_manifests, scan_and_resolve_mods_dir, DiscoveredMod, ResolutionResult};
pub use semver::{SemVer, VersionPredicate};
pub use verifier::{verify_dmod_bytes, verify_dmod_file, VerificationReport, VerificationStatus};
pub use wasm_inspect::{inspect_wasm, WasmExport, WasmImport, WasmInspection};
