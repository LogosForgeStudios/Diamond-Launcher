# 04 — GUI, Screens, Input, Config & Sandboxed VFS

DiamondAPI v8 unifies in-game screens, launcher Material 3 Expressive settings, configuration persistence, and sandboxed read-only archive/filesystem access.

## 1. Screens, Menus & `screen_register_menu_entry` (`v8`)

### Registering Native Menu Entries (`v8`)

- **`screen_register_menu_entry(screen_ptr: i32, screen_len: i32, id_ptr: i32, id_len: i32, label_ptr: i32, label_len: i32, cb_ptr: i32, cb_len: i32) -> i32`**
  - Injects a native button into a supported menu screen: `"pause"` (Pause Menu / `Screen::Paused`) or `"options"` / `"video"` (Options & Video Settings / `Screen::Options`).
  - **Layout & ordering:** Buttons render in a top-right vertical column (`120 × 20` logical px), sorted by `(order, id)` (default `order = 0` → alphabetical by `id`). Re-registering the same `(screen, id)` replaces the existing entry in place (useful for updating labels dynamically).
  - **Callback signature:** `cb_ptr` / `cb_len` names an exported WASM function with exact signature `#[no_mangle] pub extern "C" fn my_callback()` (`() -> ()`, invoked directly via `get_typed_func::<(), ()>` — **not** `dmod_on_screen_button`).
  - **Android touch support:** Automatic on `Screen::Paused` — direct finger taps, the virtual touch cursor, and hardware mouse clicks all hit-test `dmod_dynamic_menu_hitboxes` with no extra touch code required.
  - Returns `1` on success, `0` on failure.

### Custom Screens & Container Menus

- **Screens:** `open_custom_screen`, `close_current_screen`, `screen_add_button`, `get_screen_id`, `get_gui_ticks`, `set_text_input_focus`.
  - Callbacks: `dmod_on_screen_init`, `dmod_on_screen_render`, `dmod_on_screen_button`, `dmod_on_screen_click`, `dmod_on_screen_scroll`, `dmod_on_char_typed`.
- **Container Menus:** `register_menu_type`, `open_menu`, `open_custom_menu`, `close_custom_menu`, `is_custom_menu_open`, `set_custom_menu_title`, `get_custom_menu_slot`, `set_custom_menu_slot`, `get_open_container_type`, `get_container_slot_count`, `get_hovered_slot`, `container_click`, `container_quick_move`, `container_put_one`, `container_sort`, `set_container_input_policy`.
  - Callbacks: `dmod_on_custom_menu_click`, `dmod_container_tick`, `dmod_container_drag`, `dmod_container_scroll`.
- **Tooltips:** `tooltip_add_line`, `dmod_on_item_tooltip`, `dmod_on_item_tooltip_v2`, `dmod_on_tooltip_size`, `dmod_on_tooltip_draw`.

## 2. Input, Keybinds & Touch Controls

- **Keybinds:** `register_keybind`, `register_keybind_ex`, `register_keybind_v2`, `get_keybind`, `set_keybind`, handled by `dmod_on_keybind`.
- **Mobile Touch Buttons:** `register_touch_button` registers a first-class touch overlay action bound to your mod's keybind or callback so Android players never need a physical keyboard.
- **Polling:** `is_key_down`, `is_mouse_button_down`, `is_shift_down`, `is_ctrl_down`, `is_alt_down`, `get_cursor_x`, `get_cursor_y`, `get_mouse_delta`, plus `dmod_input`.

## 3. Material 3 Config Widgets & Unified Persistence

### Runtime Widget Registration

Register native Material 3 Expressive settings widgets during `dmod_init` / `dmod_client_init` (or declare them statically in `config.schema.json` inside your `.dmod`):

- `register_setting_toggle` — boolean switch (`dmod_on_setting_change_i32`)
- `register_setting_slider` — integer or floating-point slider (`dmod_on_setting_change_i32` / `dmod_on_setting_change_f32`)
- `register_setting_dropdown` — single-choice dropdown (`dmod_on_setting_change_str`)
- `register_setting_color` — `#RRGGBB` / `#AARRGGBB` color picker (`dmod_on_setting_change_str`)
- `register_setting_text` — text input field (`dmod_on_setting_change_str`)
- `register_setting_button` / `update_setting_button` — action button (`dmod_on_setting_button`)

### Unified Config & KV Precedence (v8)

Both the Kotlin settings engine (`DmodSettingsEngine`) and the Rust runtime use aligned storage locations under the instance game directory:

1. **Config file precedence (highest to lowest):**
   1. `config/<mod_id>.json`
   2. `diamond-mod-configs/<mod_id>.json`
   3. `diamond_mod_configs/<mod_id>.json`
2. **Runtime KV store (`kv_get` / `kv_set`):**
   - Primary directory: `diamond-mod-kv/<mod_id>.json`
   - Legacy fallback (read-only migration): `dmod_kv/<mod_id>.json`
3. **Config host functions:** `register_config_entry`, `config_get_str`, `config_set_str`, `kv_get`, `kv_set`, with hot-reload callbacks `dmod_on_settings_reload` and `dmod_on_config_changed`.

## 4. Sandboxed VFS & Archive Reader (`vfs_*`, New in v8)

Mods cannot escape the game directory or use raw OS paths. DiamondAPI v8 adds a read-only, sandboxed Virtual Filesystem & ZIP Archive API ideal for shader pack loaders, resource inspectors, and data-driven mods.

### Allowed Virtual Roots

Paths are resolved relative to the instance game root (e.g. `shaderpacks/`, `resourcepacks/`, `config/`, `mods/`, `datapacks/`). Path traversal (`..`), symlinks escaping the sandbox root, and absolute host paths are rejected.

### Host Functions

| Function | Signature | Description |
| :--- | :--- | :--- |
| `vfs_list_dir` | `(path_ptr: i32, path_len: i32, out_ptr: i32, out_cap: i32) -> i32` | Lists entries in a sandboxed directory as a UTF-8 JSON array of `{ "name", "is_dir", "size" }` objects. Returns bytes written or `< 0` on error. |
| `vfs_open_archive` | `(path_ptr: i32, path_len: i32) -> i32` | Opens a ZIP / `.dmod` / shaderpack archive inside the sandbox and returns a positive archive handle (`> 0`), or `< 0` on error. |
| `vfs_archive_list` | `(handle: i32, out_ptr: i32, out_cap: i32) -> i32` | Writes a UTF-8 JSON array of entry paths contained inside the open archive `handle`. Returns bytes written or `< 0`. |
| `vfs_archive_read` | `(handle: i32, entry_ptr: i32, entry_len: i32, out_ptr: i32, out_cap: i32) -> i32` | Reads the uncompressed bytes of `entry` from archive `handle` into `out_ptr` (up to `out_cap`). Returns bytes read or `< 0`. |
| `vfs_close_archive` | `(handle: i32) -> i32` | Releases an open archive handle. Always close handles when finished (or in `dmod_on_shutdown`) to avoid hitting per-mod handle limits. |
