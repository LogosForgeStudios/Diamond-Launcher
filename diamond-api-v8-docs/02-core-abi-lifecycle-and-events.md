# 02 — Core ABI, Lifecycle & Events

DiamondAPI v8 executes `.dmod` WebAssembly modules inside a deterministic `wasmi` sandbox targeting `wasm32-unknown-unknown`.

## 1. Module Namespace, Memory & Allocation ABI

- **Host import module:** `"diamond"` (legacy `"env"` is also accepted by the validator for backwards compatibility).
- **Required linear memory export:** `"memory"` (`Memory` export #0).
- **Dynamic guest allocation:** Export `dmod_alloc(size: i32) -> i32` (and optionally `dmod_free(ptr: i32, size: i32)`) so the host can allocate temporary UTF-8 strings or binary payloads inside guest linear memory before invoking callbacks that take `(ptr, len)` parameters.

### Primitive Calling Conventions

| WASM Type | Size | Usage |
| :--- | :---: | :--- |
| `i32` | 4 B | Booleans (`0` = false, non-zero = true), enums, bitmasks, handle IDs, linear-memory pointers (`ptr`), byte lengths (`len`), packed `0xAARRGGBB` colors |
| `i64` | 8 B | Millisecond timestamps, world ticks, resource/fluid/energy quantities, packed `(hi << 32) \| (lo & 0xFFFF_FFFF)` pairs |
| `f32` | 4 B | Logical GUI pixels, UVs (`0.0..=1.0`), angles (degrees for camera/player, radians for world models), health/saturation, shader uniforms |
| `f64` | 8 B | World coordinates `(x, y, z)`, velocities, entity attributes |

### String & Buffer Transfer Pattern

- **Guest -> Host:** Pass `(ptr: i32, len: i32)` pointing to UTF-8 bytes in guest linear memory.
- **Host -> Guest:** Pass `(out_ptr: i32, out_cap: i32)`. The host writes up to `out_cap` UTF-8 bytes and returns the number of bytes written (`>= 0`), or `-1` on error / missing key.

### Standard Out-Buffer Structs (Little-Endian)

| Host Function | Byte Size | Layout |
| :--- | :---: | :--- |
| `get_camera_pos` / `get_player_pos` / `get_entity_pos` | 24 | `[f64; 3]` (`x, y, z`) |
| `get_camera_rot` / `get_player_rot` / `get_entity_rot` | 8 | `[f32; 2]` (`yaw, pitch` in degrees) |
| `get_mouse_delta` | 8 | `[f32; 2]` (`dx, dy`) |
| `get_window_size(out_w, out_h)` | 4 + 4 | `i32` width at `out_w`, `i32` height at `out_h` |
| `world_to_screen(x, y, z, out_ptr)` | 12 | `[f32; 3]` (`screen_x_px, screen_y_px, ndc_z`); returns `1` if visible |
| `raycast_block(max_dist, out_ptr)` | 20 | `[i32; 5]` (`x, y, z, face(0..=5), block_id`); returns `1` on hit |
| `get_held_food_info` / `get_slot_food_info` | 24 | `[i32; 6]` (`is_food, nutrition, saturation_f32_bits, can_always_eat, is_rotten, regen_hp_f32_bits`) |
| `get_nearest_entity(out_ptr)` | 32 | `0..4: id(i32)`, `4..12: x(f64)`, `12..20: y(f64)`, `20..28: z(f64)`, `28..32: dist(f32)` |

## 2. Lifecycle Phase Barriers

Mods are topologically sorted according to `depends`, `load_after`, and `load_before`, then advanced together across strict phase barriers:

1. **Discovery & Validation:** Manifest parsing, SemVer resolution, environment filtering (`*`/`both`/`client`/`server`), and WASM import verification.
2. **Pre-Launch (`dmod_pre_launch`):** Runs before registries freeze. Use for early logging, capability checks (`get_api_version`, `get_api_capabilities_mask`), or pre-init configuration.
3. **Common Initialization (`dmod_init`):** Register custom blocks, items, entities, fluids, block entities, registries, tags, recipes, commands, event handlers, and interop entrypoints.
4. **Client Initialization (`dmod_client_init`):** Client-only setup — HUD layers, keybinds, touch buttons, Material 3 settings widgets, menu entries (`screen_register_menu_entry`), post-shaders, and render pipeline providers (`gfx_register_pipeline_provider`).
5. **Load Complete (`dmod_on_load_complete`):** All mods have finished `dmod_init` / `dmod_client_init`. Safe to resolve cross-mod entrypoints (`get_entrypoint_providers`, `invoke_mod_entrypoint`), send IMC messages, and query finalized registries.
6. **Active Runtime Loop:**
   - World & Server lifecycle: `dmod_on_server_starting` -> `dmod_on_server_start` -> `dmod_on_server_started`, `dmod_on_world_join`, `dmod_tick` (client) / `dmod_server_tick` (server), `dmod_on_world_leave`, `dmod_on_server_stopping` -> `dmod_on_server_stop`.
   - Reload hooks: `dmod_on_resource_reload`, `dmod_on_datapack_reload`, `dmod_on_tags_loaded`, `dmod_on_settings_reload`, `dmod_on_config_changed`.
7. **Shutdown (`dmod_on_shutdown`):** Flush state and release archive handles (`vfs_close_archive`).

## 3. Event Ordering, Cancellation & `HookContext`

### Priority Tiers (`set_event_priority`)

| Constant | Value | Execution Order |
| :--- | :---: | :--- |
| `HIGHEST` | `-200` | Runs first |
| `HIGH` | `-100` | Early |
| `NORMAL` | `0` | Default |
| `LOW` | `100` | Late |
| `LOWEST` | `200` | Runs last (monitors/finalizers) |

Mods can also register dynamic listeners with `register_event_handler`, `register_event_handler_ex`, or `register_event_listener`.

### Cancellation & TriState Convention

- Call `set_event_cancelled(1)` inside a cancellable event callback to cancel the default action, and check `is_event_cancelled()` in downstream listeners.
- TriState callbacks (such as `dmod_on_allow_elytra_flight` or `dmod_on_allow_sleep`) return:
  - `0` — `DEFAULT` (defer to vanilla/other mods)
  - `1` — `DENY` / `CANCEL`
  - `2` — `FORCE_ALLOW`

### `HookContext` Cooperative Mutation

When multiple mods participate in a single hook dispatch (for example modifying FOV, damage, tooltips, or pipeline parameters), use the `HookContext` host functions:

- `hook_claim(slot)` — claim exclusive ownership of a hook slot.
- `hook_get_i32(slot)` / `hook_set_i32(slot, val)` — read/write integer hook parameters.
- `hook_get_f32(slot)` / `hook_set_f32(slot, val)` — read/write float hook parameters.
- `hook_get_tristate(slot)` / `hook_set_tristate(slot, val)` — read/write TriState outcome.
- `hook_collect_str(slot, ptr, len)` — append strings (such as tooltip or debug lines) into the active hook collector.

## 4. Built-In WASI Shim (`wasi_snapshot_preview1`)

Standard toolchains (Rust `wasm32-wasip1`, Zig, WASI-SDK C/C++) often emit imports under `wasi_snapshot_preview1`. DiamondAPI v8 provides a deterministic, sandboxed WASI shim so compiled modules run without host filesystem or network escape:

- **Clock & Entropy:** `clock_time_get` and `random_get` are backed by the sandboxed runtime clock/PRNG.
- **Standard Streams:** `fd_write` to `stdout` (fd `1`) and `stderr` (fd `2`) forwards cleanly to the mod logger (`log_level`).
- **Process / Args / Env:** `environ_sizes_get`, `environ_get`, `args_sizes_get`, `args_get`, and `proc_exit` return safe sandboxed defaults without crashing the host process.
- **Filesystem Escape Blocked:** Direct WASI file open/path operations return `ENOSYS`/`EACCES`; use the sandboxed `vfs_*` host functions (see [04 — GUI, Screens, Input & Sandboxed VFS](04-gui-screens-input-and-vfs.md)) for read-only archive and directory access.
