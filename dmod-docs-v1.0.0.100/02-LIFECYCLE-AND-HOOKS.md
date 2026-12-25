# Lifecycle, Native Hooks & Access Capabilities (v1.0.100)

## Mod Lifecycle Order
1. **Discovery & Verification (`diamond-dmod-core`)**: Scans `<game_dir>/mods/*.dmod`, validates archive safety, parses `dmod.json`, inspects WASM imports/exports against the canonical ABI, and computes SHA-256.
2. **Dependency Resolution (`resolver.rs`)**: Verifies `depends`, `provides`, `conflicts`, `breaks`, detects duplicates and cycles, and computes deterministic topological load order.
3. **Instantiation (`wasmi 0.40`)**: Instantiates each mod with linear memory bounds and per-call fuel limits.
4. **Entrypoints**:
   - `dmod_pre_launch()` — Earliest safe hook before world/render init
   - `dmod_init()` — Common initialization (registries, config, `ObjectShare`, hooks)
   - `dmod_client_init()` — Client rendering, HUD, keybinds, dynamic settings pages
   - `dmod_server_init()` — Integrated/dedicated server logic
5. **Runtime Event & Hook Dispatch**:
   - `HookBus` phases: `Pre` (`0`, cancelable via `hook_cancel()`), `ModifyValue` (`1`, chainable via `hook_set_return_f64()`), `Post` (`2`).
   - Listeners execute in descending `priority`, deterministic tie-break by `mod_id`.
6. **Shutdown**: `dmod_shutdown()` flushes config and releases mod state.

## Native AccessWidener Equivalent (`CapabilityGate`)
Because Diamond Launcher has no JVM bytecode or reflection, private internal mutation is replaced by explicit, audited capabilities declared in `dmod.json` (`capabilities`) and checked via `access_capability_check(cap)`.
