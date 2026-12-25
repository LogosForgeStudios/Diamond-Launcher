# Archive Layout & `dmod.json` Specification (v1.0.100)

## Folder Layout
```text
<game_dir>/
  mods/
    my_mod.dmod                 # Enabled mod archive (ZIP)
    other_mod.dmod.disabled     # Disabled mod archive
  config/
    my_mod.json                 # Persisted mod settings (atomic temp+rename)
  shaderpacks/
    <pack>.zip                  # External shader packs (managed by shader mods)
```

## Inside a `.dmod` Archive
```text
my_mod.dmod (ZIP, max 4096 entries, no path traversal)
  dmod.json                     # Required manifest (<= 2 MiB UTF-8 JSON)
  mod.wasm                      # Optional WebAssembly module (<= 16 MiB)
  icon.png                      # Optional mod icon
  assets/<namespace>/...        # Optional bundled assets (<= 32 MiB)
```

## `dmod.json` Schema
| Field | Type | Required | Description |
|---|---|---|---|
| `id` | string | Yes | 2..=64 chars, starts with `[a-z]`, `[a-z0-9_-]` |
| `name` | string | No | Display title (defaults to `id`) |
| `version` | string | Yes | SemVer (`major.minor.patch[.build][-pre][+meta]`) |
| `api_version` | string (or legacy integer `1..=8`) | No | Canonical: `"1.0.100"` |
| `environment` | string | No | `"*"`, `"both"`, `"client"`, or `"server"` |
| `license` | string or array | Recommended | SPDX license identifier(s) |
| `wasm` | string | No | Relative path to `.wasm` module inside archive |
| `depends` | map<id, range> | No | Required SemVer predicates (`>=`, `<=`, `^`, `~`, `*`, `||`, space-AND) |
| `recommends` | map<id, range> | No | Soft recommended mods (warning if absent) |
| `suggests` | map<id, range> | No | Optional integrations |
| `conflicts` / `breaks` | map<id, range> | No | Hard incompatibilities |
| `provides` | array<string> | No | Virtual mod ID aliases |
| `capabilities` | array<string> | No | Requested `CapabilityGate` grants (`read_world`, `write_world`, `render_overlay`, `shader_pipeline`, `network_channel`, `screen_extension`, `input_intercept`, `registry_mutate`, `audio_hook`, `object_share`, `config_io`) |
| `hooks` | array<object> | No | Declarative hooks (`target`, `phase`, `priority`, `export`) |
| `settings_pages` | array<object> | No | Dynamic settings pages (`id`, `title`, `icon`, `category`) |
| `settings` | array<object> | No | Dynamic settings fields (`key`, `label`, `type`: `toggle`/`int_slider`/`float_slider`/`select`/`text`/`color`, `default`, `min`, `max`, `step`, `options`, `page_id`) |

## Built-In Virtual Providers
- `minecraft`: `1.21.4`
- `horizon`: `26.3`
- `dmod-loader`: `1.0.100`
- `diamond-api`: `1.0.100`
