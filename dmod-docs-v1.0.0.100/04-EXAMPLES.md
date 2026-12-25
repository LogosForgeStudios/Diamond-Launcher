# `dmod` Examples (v1.0.100)

## 1. Dynamic Settings Page & Shader Pack Controller (Rust WASM)
```rust
use diamond_api::api;

#[no_mangle]
pub extern "C" fn dmod_client_init() {
    api::register_settings_page("custom_shaders", "Shader Packs", "layers");
    api::share_set("example_mod:ready", "true");
    let hz = api::display_refresh_hz();
    let _ = hz;
}

#[no_mangle]
pub extern "C" fn dmod_on_setting_changed() {
    let _ = api::reload_shaders();
}
```

## 2. Minimal `dmod.json`
```json
{
  "id": "example_mod",
  "name": "Example Mod",
  "version": "1.0.0",
  "api_version": "1.0.100",
  "environment": "client",
  "license": "MIT",
  "wasm": "mod.wasm",
  "depends": {
    "minecraft": ">=1.21.4",
    "dmod-loader": ">=1.0.100"
  },
  "capabilities": ["render_overlay", "shader_pipeline", "screen_extension"],
  "settings_pages": [
    { "id": "custom_shaders", "title": "Shader Packs", "icon": "layers", "category": "video" }
  ]
}
```
