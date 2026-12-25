# DiamondMod (`.dmod`) — Forge/Fabric-Grade Modding Specification (`DiamondAPI v4`)

Diamond Launcher runs a native Rust + WebAssembly (`.dmod`) modding architecture (`DiamondAPI v4`) inside `horizon-backend/crates/horizon-client/src/game/dmod.rs`. Every `.dmod` archive has full Forge/Fabric-level client capabilities—including **container & inventory slot manipulation** (used by `mouse-tweaks.dmod`), **3D block raycasting & world queries**, **entity inspection**, **camera & shader pipeline hooks**, **custom 2D HUD & 3D world gizmo rendering**, **cancellable input/scroll/container events**, and **live in-game settings in `Options -> Mods`**.

---

## 1. `.dmod` Package Layout

A `.dmod` file is a standard ZIP archive with `.dmod` extension placed in `<game_dir>/mods/` or `<game_dir>/diamond-mods/` (or imported directly via the Launcher **Manager** tab):

```text
my-mod.dmod (ZIP archive)
├── dmod.json    # Mod metadata manifest
└── mod.wasm     # Compiled WebAssembly module (Rust, C/C++, Zig, or WAT)
```

### `dmod.json` Schema
```json
{
  "id": "mouse_tweaks",
  "name": "Mouse Tweaks (DiamondAPI v4)",
  "version": "2.26.0",
  "author": "YaLTeR / GoyDevv",
  "description": "RMB drag distribute, LMB drag gather, Shift+LMB quick-move sweep, scroll wheel transfer & inventory sorting.",
  "entry": "mod.wasm"
}
```

---

## 2. Exported Lifecycle & Event Bus Hooks

Export any subset of these C-ABI functions from your `.wasm` module:

| Exported Symbol | Signature | Description |
| :--- | :--- | :--- |
| `dmod_init` | `extern "C" fn()` | Called once when the mod is loaded. Register settings buttons, initialize shaders, or load saved config via `kv_get`. |
| `dmod_tick` | `extern "C" fn(tick: i32)` | Called every game tick (20 TPS). Inspect world state, raycast blocks, or run periodic logic. |
| `dmod_camera` | `extern "C" fn(partial: f32, speed: f32, on_ground: i32, sneaking: i32)` | Called every frame before building the view matrix. Call `set_camera_pose`, `set_camera_pos_offset`, or `set_fov_scale`. |
| `dmod_world_render` | `extern "C" fn(partial: f32)` | Called every frame during world preparation. Emit 3D lines/boxes with `draw_world_line` and `draw_world_box`. |
| `dmod_hud` | `extern "C" fn(screen_w: f32, screen_h: f32)` | Called every frame during HUD rendering. Draw overlays with `hud_rect`, `hud_text`, `hud_line`, and `hud_circle`. |
| `dmod_container_tick` | `extern "C" fn(container_type: i32, slot_count: i32, hovered_slot: i32, mouse_mask: i32)` | Called every tick while an inventory/container screen is open. |
| `dmod_container_drag` | `extern "C" fn(hovered_slot: i32, button: i32, shift_down: i32) -> i32` | **Cancellable (`return 1`)**: Called when dragging across container slots (`0` = LMB, `1` = RMB). |
| `dmod_container_scroll` | `extern "C" fn(hovered_slot: i32, delta: f32) -> i32` | **Cancellable (`return 1`)**: Called when scrolling over a container slot. |
| `dmod_input` | `extern "C" fn(key_or_btn: i32, action: i32) -> i32` | **Cancellable (`return 1`)**: Called on keyboard or mouse button press/release. |
| `dmod_settings_click` | `extern "C" fn(btn_id: i32)` | Called when the player clicks one of your mod's buttons inside **Options -> Mods**. |

---

## 3. Host Import API (`#[link(wasm_import_module = "diamond")]`)

### A. Container, Inventory & Slot Manipulation API (Forge `AbstractContainerScreen` Parity)
- `get_open_container_type() -> i32`: `0` = None, `1` = Player Inventory, `2` = Chest/Container, `3` = Crafting Table, `4` = Furnace/Station, `5` = Creative.
- `get_container_slot_count() -> i32`: Total slots in the open container.
- `get_hovered_slot() -> i32`: Slot ID currently under the virtual mouse / touch cursor (`-1` if none).
- `get_cursor_x() -> f32`, `get_cursor_y() -> f32`: Current GUI cursor coordinates.
- `is_shift_down() -> i32`, `is_ctrl_down() -> i32`, `is_alt_down() -> i32`: Modifier key states (includes Android Sneak toggle for Shift!).
- `get_slot_id_at_index(idx: i32) -> i32`: Maps sequential index `0..slot_count` to engine slot ID.
- `get_slot_item_id(slot: i32) -> i32`: Stable non-zero item hash ID for the stack in `slot` (`0` if empty).
- `get_slot_item_count(slot: i32) -> i32`: Stack size in `slot` (`0` if empty).
- `get_slot_max_stack(slot: i32) -> i32`: Maximum stack size (`64`, `16`, `1`) for `slot`.
- `get_slot_item_name(slot: i32, out_ptr: *mut u8, out_max: i32) -> i32`: Writes UTF-8 registry name (e.g. `"minecraft:diamond_sword"`).
- `is_slot_crafting_output(slot: i32) -> i32`: `1` if `slot` is a crafting or furnace output slot.
- `is_slot_player_inventory(slot: i32) -> i32`: `1` if `slot` belongs to the player's 36-slot inventory/hotbar.
- `get_carried_item_id() -> i32`, `get_carried_item_count() -> i32`, `get_carried_max_stack() -> i32`: Inspect the stack currently held on the cursor.
- `are_slots_compatible(slot_a: i32, slot_b: i32) -> i32`: Pass `-1` for the carried cursor stack; returns `1` if stacks can merge.
- `container_click(slot: i32, button: i32, action_type: i32) -> i32`:
  - `action_type`: `0` = `Pickup`, `1` = `QuickMove` (Shift-click), `2` = `Swap`, `3` = `Clone`, `4` = `Throw`, `5` = `QuickCraftOne`, `6` = `PickupAll`.
- `container_put_one(slot: i32) -> i32`: Places 1 item from the carried stack into `slot`.
- `container_quick_move(slot: i32) -> i32`: Instant Shift+Click transfer on `slot`.
- `container_sort() -> i32`: Sorts the open inventory/container slots.
- `set_mouse_tweaks_config(rmb: i32, lmb_item: i32, lmb_shift: i32, wheel: i32)`: Configures the engine's built-in MouseTweaks & sort buttons.

### B. World, Block Raycast, Entity & Player Control API
- `raycast_block(max_dist: f32, out_ptr: *mut i32) -> i32`: Writes `[x, y, z, face, state_id]` to `out_ptr` (`1` if hit, `0` if miss).
- `get_targeted_block_x() -> i32`, `get_targeted_block_y() -> i32`, `get_targeted_block_z() -> i32`, `get_targeted_block_id() -> i32`, `get_targeted_block_face() -> i32`
- `get_sky_light_level() -> i32`, `get_block_light_level() -> i32`, `get_biome_name(out_ptr: *mut u8, out_max: i32) -> i32`
- `get_player_pos(out_xyz: *mut f64)`, `get_player_vel(out_xyz: *mut f64)`, `get_player_rot(out_rot: *mut f32)`, `get_player_health(out_hp: *mut f32, out_max: *mut f32)`
- `set_player_angles(yaw: f32, pitch: f32)`, `add_player_velocity(vx: f32, vy: f32, vz: f32)`, `set_selected_slot(slot: i32)`, `swing_arm()`, `send_chat(ptr: *const u8, len: i32)`

### C. Built-In Shaders, Window Aspect Ratio, 2D HUD & 3D Gizmos
- `set_builtin_shader(enabled: i32, strength: f32)`: Toggles Vibrant Visuals (golden sunlight, water specular glints, ACES filmic grading).
- `set_dynamic_shadows(enabled: i32)`: Toggles **True 3D Depth-Buffer Raymarched Cast Shadows + Canopy & Contact AO Shadows**.
- `set_vhs_fisheye(enabled: i32, strength: f32)`: Toggles full-screen GoPro/Bodycam barrel Fisheye distortion, radial RGB chromatic aberration, and CRT scanlines.
- `set_window_aspect(aspect_milli: i32, stretch: i32)`: Sets true engine-level aspect ratio (e.g. `1778` = 16:9, `1333` = 4:3, `1250` = 5:4) and true GPU stretch-to-fullscreen (`1` = stretched, `0` = pillarboxed/letterboxed).
- `hud_rect`, `hud_text`, `hud_line`, `hud_circle`, `draw_world_line`, `draw_world_box`
- `register_setting_button`, `set_setting_button_label`, `kv_get`, `kv_set`
