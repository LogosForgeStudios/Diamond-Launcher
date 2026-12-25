# Diamond Launcher `dmod` Documentation — v1.0.100

**Owner:** LogosForgeStudios
**Core Crate:** `diamond-dmod-core` (`v1.0.100`, API 1.0.100)
**Target Game Version:** Minecraft `1.21.4` / Horizon `26.3`
**Runtime:** Native Rust + Sandboxed WebAssembly (`wasmi 0.40`, no JVM)

## ONE CORE Architecture
`horizon-backend/crates/diamond-dmod-core` is the single source of truth for:
- `.dmod` archive discovery and zip-bomb / path-traversal safety
- `dmod.json` manifest parsing and validation
- Pure-Rust WASM binary import/export verification against the 456 canonical host functions
- Fabric-compatible SemVer dependency, `provides`, `conflicts`, `breaks`, and topological DAG resolution
- Declarative native hooks (`HookBus`), capability-gated state access (`CapabilityGate`), `ObjectShare`, and `DynamicRegistryHub`
- Mod settings schema parsing, dynamic settings page registration, and atomic JSON config persistence

Both the Android launcher (`DmodValidator.kt`, `DmodSettingsEngine.kt`, `LauncherScreen.kt`), the in-game UI (`HorizonGameActivity.kt`), and the Rust game client (`horizon-client`) consume `diamond-dmod-core` via JNI (`horizon-android-jni`) or direct crate dependency. No duplicate validation or settings logic exists in Kotlin.

## Built-In Shaders Policy
The launcher ships **no built-in shaders option**. Shader pack management and shader settings screens are registered dynamically by external mods via `dmod_register_settings_page` and the public DiamondAPI 1.0.100 shader host APIs (`list_shader_packs`, `set_shader_pack`, `get_active_shader_pack`, `reload_shader_pack`, `get_shader_option`, `set_shader_option`, `get_shader_pack_options_json`).
