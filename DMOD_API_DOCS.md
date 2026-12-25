# Diamond `.dmod` Developer Documentation (DiamondAPI 1.0.100)

Welcome to the official specification and developer handbook for **DiamondAPI 1.0.100**, the WebAssembly (`wasm32-unknown-unknown`) modloader and runtime ABI powering **Diamond Launcher / Horizon Engine** (Minecraft 26.3, Rust `wasmi` sandbox, `API_VERSION_STR == "1.0.100"`).

- **Parity Status:** 47 / 47 Fabric API 26.3 Modules (100%) & 16 / 16 NeoForge 26.3 Domains (100%)
- **Host Surface:** **437 `diamond.*` host imports** (416 v4–v7 core/parity + 21 v8 additions) & **94 typed `dmod_*` callbacks**
- **Target Architecture:** `wasm32-unknown-unknown` (Rust, C/C++, Zig, AssemblyScript) + built-in `wasi_snapshot_preview1` shim + resource/data-only `.dmod` packs

## Documentation Suite (`diamond-api-v8-docs/`)

1. **[01 — Manifest v8 & Packaging (`01-manifest-v8-and-packaging.md`)](diamond-api-v8-docs/01-manifest-v8-and-packaging.md)**
   - `dmod.json` (plus `diamond.mod.json` and `mod.json` aliases), `./` path normalization, SemVer dependency ranges (`depends`, `dependencies`, `depends_on`, `recommends`, `suggests`, `breaks`, `conflicts`), custom `entrypoints`, nested `jars`, and resource/data-only `.dmod` archives.
2. **[02 — Core ABI, Lifecycle & Events (`02-core-abi-lifecycle-and-events.md`)](diamond-api-v8-docs/02-core-abi-lifecycle-and-events.md)**
   - WASM32 primitive types, out-buffer struct layouts, `dmod_alloc`/`dmod_free`, mod initialization phase barriers, priority-ordered event dispatch, `HookContext` (`hook_claim`, `hook_get_*`, `hook_set_*`), and the built-in WASI shim.
3. **[03 — Gameplay, World & Interop (`03-gameplay-world-and-interop.md`)](diamond-api-v8-docs/03-gameplay-world-and-interop.md)**
   - Static & dynamic registries, data maps, convention tags (`#c:*`), entities, blocks, block entities, sub-voxels, fluids, transactional transfer/capabilities, server lifecycle events, and mod-to-mod interop (`get_entrypoint_providers`, `invoke_mod_entrypoint`, IMC, attachments, networking).
4. **[04 — GUI, Screens, Input & Sandboxed VFS (`04-gui-screens-input-and-vfs.md`)](diamond-api-v8-docs/04-gui-screens-input-and-vfs.md)**
   - `screen_register_menu_entry`, custom menus/screens, keybinds & touch controls, Material 3 Expressive config widgets, unified config/KV persistence (`config/` -> `diamond-mod-configs/` -> `diamond_mod_configs/` and `diamond-mod-kv/`), and the sandboxed VFS / ZIP archive reader (`vfs_*`).
5. **[05 — Rendering Pipeline & HUD (`05-rendering-pipeline-and-hud.md`)](diamond-api-v8-docs/05-rendering-pipeline-and-hud.md)**
   - Generic `gfx_*` Render Pipeline Provider (`gfx_get_capabilities`, `gfx_register_pipeline_provider`, `gfx_register_pass_hook`, `gfx_read_frame_uniforms`), `ScenePassKind` stages, `hud_draw_render_target`, HUD layering, world overlays, multi-pass WGSL post-shaders, and mobile Vulkan TBDR (Mali-G52 / Adreno) best practices.
6. **[06 — Complete Host Function & Callback Reference (`06-host-function-reference.md`)](diamond-api-v8-docs/06-host-function-reference.md)**
   - Exhaustive categorized reference of all 437 `diamond.*` host imports (v4–v8) with exact signatures, plus all 94 `dmod_*` lifecycle and event exports.

## What's New in DiamondAPI v8

| Area | v8 Additions |
| :--- | :--- |
| **Manifest & Packaging** | Accepts `dmod.json`, `diamond.mod.json`, and `mod.json`; normalizes `./` entry paths; supports `dependencies` / `depends_on` / `depends` aliases; supports custom `entrypoints` and resource/data-only `.dmod` archives (no WASM required when `assets/` or `data/` is present). |
| **Mod-to-Mod Interop** | `get_entrypoint_providers`, `invoke_mod_entrypoint` for cross-mod service discovery and typed invocation. |
| **GUI, Menus & Dynamic Settings Pages** | `screen_register_menu_entry` and `dmod_register_settings_page` (persisting `pages` in `diamond-mod-kv/<mod_id>_runtime_schema.json`); unified config precedence (`config/` -> `diamond-mod-configs/` -> `diamond_mod_configs/`) and `diamond-mod-kv/` KV storage. |
| **Sandboxed VFS & Self-Bundle Assets** | `vfs_list_dir`, `vfs_open_archive`, `vfs_archive_list`, `vfs_archive_read`, `vfs_close_archive`, plus `dmod_list_self_assets` and `dmod_read_self_asset` for reading assets bundled inside the mod's own `.dmod` archive. |
| **Generic Render Pipeline & Shader Packs** | `gfx_get_capabilities`, `gfx_register_pipeline_provider`, `gfx_register_pass_hook`, `gfx_read_frame_uniforms`, `hud_draw_render_target`, plus `set_shader_pack`, `reload_shader_pack`, `get_active_shader_pack`, `set_shader_option`, and `get_shader_option` for live shader-pack control and options. |

## Quickstart Build & Package

```bash
rustup target add wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown --release
cp target/wasm32-unknown-unknown/release/my_mod.wasm mod.wasm
zip -r my-mod-1.0.0.dmod dmod.json mod.wasm icon.png assets/ data/
```
