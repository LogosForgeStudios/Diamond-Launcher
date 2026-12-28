# Diamond `.dmod` Developer Documentation (DiamondAPI 1.0.1.00)

Welcome to the official specification and developer handbook for **DiamondAPI 1.0.1.00**, the WebAssembly (`wasm32-unknown-unknown`) modloader and runtime ABI powering **Diamond Launcher / Horizon Engine** (Minecraft **26.4.1**, Rust `wasmi` sandbox, `DMOD_CORE_VERSION == "1.0.1.00"`, `CURRENT_API_VERSION_CODE == 100101`).

- **Interactive Docs Portal:** [goydevv.github.io/DiamondMOD-APi](https://goydevv.github.io/DiamondMOD-APi/)
- **Parity Status:** 47 / 47 Fabric API 26.4.1 Modules (100%) & 16 / 16 NeoForge 26.4.1 Domains (100%)
- **Host Surface:** **486 `diamond.*` host imports** (including MC 26.4.1 Jade/Block-Info target inspection, `hud_item`, and native Pause/Options menu buttons) & **95 typed `dmod_*` callbacks**
- **Target Architecture:** `wasm32-unknown-unknown` (Rust, C/C++, Zig, AssemblyScript) + built-in `wasi_snapshot_preview1` shim + resource/data-only `.dmod` packs

## Documentation Suite (`diamond-api-v8-docs/`)

1. **[01 — Manifest v8 & Packaging (`01-manifest-v8-and-packaging.md`)](diamond-api-v8-docs/01-manifest-v8-and-packaging.md)**
   - `dmod.json` (plus `diamond.mod.json` and `mod.json` aliases), `./` path normalization, SemVer dependency ranges (`depends`, `dependencies`, `depends_on`, `recommends`, `suggests`, `breaks`, `conflicts`), custom `entrypoints`, nested `jars`, and resource/data-only `.dmod` archives.
2. **[02 — Core ABI, Lifecycle & Events (`02-core-abi-lifecycle-and-events.md`)](diamond-api-v8-docs/02-core-abi-lifecycle-and-events.md)**
   - WASM32 primitive types, out-buffer struct layouts, `dmod_alloc`/`dmod_free`, mod initialization phase barriers, priority-ordered event dispatch, `HookContext` (`hook_claim`, `hook_get_*`, `hook_set_*`), and the built-in WASI shim.
3. **[03 — Gameplay, World & Interop (`03-gameplay-world-and-interop.md`)](diamond-api-v8-docs/03-gameplay-world-and-interop.md)**
   - Static & dynamic registries, data maps, convention tags (`#c:*`), entities, blocks, block entities, sub-voxels, fluids, transactional transfer/capabilities, server lifecycle events, and mod-to-mod interop (`get_entrypoint_providers`, `invoke_mod_entrypoint`, IMC, attachments, networking).
4. **[04 — GUI, Screens, Input & Sandboxed VFS (`04-gui-screens-input-and-vfs.md`)](diamond-api-v8-docs/04-gui-screens-input-and-vfs.md)**
   - `screen_register_menu_entry` (Pause & Options menu buttons with automatic Android touch), custom menus/screens, keybinds & touch controls, Material 3 Expressive config widgets, unified config/KV persistence (`config/` -> `diamond-mod-configs/` -> `diamond_mod_configs/` and `diamond-mod-kv/`), and the sandboxed VFS / ZIP archive reader (`vfs_*`).
5. **[05 — Rendering Pipeline & HUD (`05-rendering-pipeline-and-hud.md`)](diamond-api-v8-docs/05-rendering-pipeline-and-hud.md)**
   - Generic `gfx_*` Render Pipeline Provider (`gfx_get_capabilities`, `gfx_register_pipeline_provider`, `gfx_register_pass_hook`, `gfx_read_frame_uniforms`), `ScenePassKind` stages, `hud_draw_render_target`, `hud_item`, HUD layering, world overlays, multi-pass WGSL post-shaders, and mobile Vulkan TBDR (Mali-G52 / Adreno) best practices.
6. **[06 — Complete Host Function & Callback Reference (`06-host-function-reference.md`)](diamond-api-v8-docs/06-host-function-reference.md)**
   - Categorized reference of `diamond.*` host imports (v4–v8 / 1.0.1.00) with exact signatures, plus all 95 `dmod_*` lifecycle and event exports.

## What's New in DiamondAPI v8 / 1.0.1.00 (MC 26.4.1)

| Area | Additions & Updates |
| :--- | :--- |
| **Jade / Block-Info & HUD Item Rendering** | `get_targeted_block_state`, `get_targeted_entity_max_health`, `get_targeted_entity_custom_name`, `get_targeted_fluid_x` / `_y` / `_z` / `_name` / `_state`, `get_held_item_name`, `get_held_item_count`, and live `hud_item` icon rendering. |
| **Pause & Options Menu Entries** | `screen_register_menu_entry(screen_ptr, screen_len, id_ptr, id_len, label_ptr, label_len, cb_ptr, cb_len) -> i32` injects native buttons into `"pause"` or `"options"`/`"video"` with direct `() -> ()` WASM callbacks and automatic Android touch handling. |
| **Manifest & Packaging** | Accepts `dmod.json`, `diamond.mod.json`, and `mod.json`; normalizes `./` entry paths; supports `dependencies` / `depends_on` / `depends` aliases; supports custom `entrypoints` and resource/data-only `.dmod` archives (no WASM required when `assets/` or `data/` is present). |
| **Mod-to-Mod Interop** | `get_entrypoint_providers`, `invoke_mod_entrypoint` for cross-mod service discovery and typed invocation. |
| **Dynamic Settings Pages & Config** | `dmod_register_settings_page` (persisting `pages` in `diamond-mod-kv/<mod_id>_runtime_schema.json`); unified config precedence (`config/` -> `diamond-mod-configs/` -> `diamond_mod_configs/`) and `diamond-mod-kv/` KV storage. |
| **Sandboxed VFS & Self-Bundle Assets** | `vfs_list_dir`, `vfs_open_archive`, `vfs_archive_list`, `vfs_archive_read`, `vfs_close_archive`, plus `dmod_list_self_assets` and `dmod_read_self_asset` for reading assets bundled inside the mod's own `.dmod` archive. |
| **Generic Render Pipeline & Shader Packs** | `gfx_get_capabilities`, `gfx_register_pipeline_provider`, `gfx_register_pass_hook`, `gfx_read_frame_uniforms`, `hud_draw_render_target`, plus `set_shader_pack`, `reload_shader_pack`, `get_active_shader_pack`, `set_shader_option`, and `get_shader_option` for live shader-pack control and options. |

## Quickstart Build & Package

```bash
rustup target add wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown --release
cp target/wasm32-unknown-unknown/release/my_mod.wasm mod.wasm
zip -r my-mod-1.0.0.dmod dmod.json mod.wasm icon.png assets/ data/
```
