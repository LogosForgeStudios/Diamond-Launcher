# 01 — Manifest v8 & `.dmod` Packaging

A `.dmod` package is a standard ZIP archive containing a root JSON manifest, an optional WebAssembly (`wasm32-unknown-unknown`) module, and optional resource/data directories (`assets/`, `data/`), icons, and nested libraries.

## 1. Accepted Manifest Filenames

Both the Kotlin pre-flight validator (`DmodValidator`) and the Rust runtime loader check the archive root in the following order:

1. `dmod.json` *(canonical)*
2. `diamond.mod.json` *(legacy alias)*
3. `mod.json` *(short alias, added in v8)*

Unpacked development directories inside `mods/` are also supported during local testing if they contain any of the three manifest files at their root.

## 2. Complete `dmod.json` v8 Schema

```json
{
  "schema_version": 1,
  "id": "example_pipeline_mod",
  "name": "Example Pipeline Mod",
  "version": "1.2.0",
  "description": "Demonstrates DiamondAPI v8 manifest features.",
  "author": "LogosForge Studios",
  "authors": ["LogosForge Studios"],
  "license": "MIT",
  "environment": "both",
  "api_version": "1.0.100",
  "minecraft": ">=26.3 <26.4",
  "entry": "./mod.wasm",
  "icon": "./icon.png",
  "provides": ["example_api"],
  "depends": {
    "core_lib": ">=2.0.0 <3.0.0"
  },
  "recommends": {
    "shader_utils": ">=1.0.0"
  },
  "suggests": {
    "mod_menu": "*"
  },
  "breaks": {
    "legacy_renderer": "<1.5.0"
  },
  "conflicts": {},
  "load_after": ["core_lib"],
  "load_before": [],
  "entrypoints": {
    "main": ["dmod_init"],
    "client": ["dmod_client_init"],
    "diamond:render_pipeline": ["my_pipeline_init"],
    "custom_api:provider": ["my_service_entry"]
  },
  "jars": [
    { "file": "META-INF/jars/helper-lib.dmod" }
  ],
  "custom": {
    "modmenu": {
      "links": {
        "modmenu.homepage": "https://example.invalid"
      }
    }
  }
}
```

### Field Reference

| Field | Type | Required | Notes |
| :--- | :--- | :---: | :--- |
| `id` | `string` | Yes | Unique mod identifier (`[a-z0-9_-]+` recommended). Used for config, KV, and interop lookup. |
| `name` | `string` | Recommended | Human-readable display name shown in the launcher and in-game Mod Menu. |
| `version` | `string` | Recommended | SemVer string (`MAJOR.MINOR.PATCH[-pre][+build]`). Defaults to `"0.0.0"` if omitted. |
| `api_version` | `string` (or legacy `int` `1..=8`) | Recommended | Target DiamondAPI version (canonical: `"1.0.100"`). Alias: `apiVersion`. |
| `environment` | `string` | Optional | `"*"` / `"both"` (universal), `"client"` (client-only), or `"server"` (server-only). |
| `entry` | `string` | Optional | Relative path inside the ZIP to the `.wasm` binary. Defaults to `"mod.wasm"`. Leading `./` prefixes are automatically normalized (`./mod.wasm` -> `mod.wasm`), and path traversal (`..`, absolute paths, drive letters) is rejected. |
| `icon` | `string` | Optional | Relative path to a PNG icon inside the archive (normalized for `./`). |
| `provides` | `string[]` | Optional | Virtual mod IDs satisfied by this package during dependency resolution. |
| `depends` | `object \| string[]` | Optional | Hard dependencies. Aliases accepted in v8: `dependencies`, `depends_on`, `dependsOn`. Self-dependencies are rejected. |
| `recommends` | `object` | Optional | Soft recommended mods (warnings only if absent). |
| `suggests` | `object \| string[]` | Optional | Optional integrations. Alias: `optional_dependencies`. |
| `breaks` | `object` | Optional | Incompatible mod version ranges (hard error if matched). |
| `conflicts` | `object` | Optional | Soft conflict declarations. |
| `load_after` / `load_before` | `string[]` | Optional | Explicit topological ordering hints (`loadAfter` / `loadBefore` aliases supported). |
| `entrypoints` | `object` | Optional | Maps entrypoint category keys (e.g., `"main"`, `"client"`, `"diamond:render_pipeline"`, or custom namespaces) to one or more exported WASM function names. |
| `jars` | `object[]` | Optional | Nested `.dmod` / library archives (`{ "file": "META-INF/jars/foo.dmod" }`) validated for safe relative paths and archive existence. |
| `custom` | `any` | Optional | Arbitrary metadata JSON readable at runtime via `get_custom_metadata`. |

## 3. SemVer Dependency Ranges

Dependency maps accept a single SemVer range string or an array of OR-ed range strings:

- Exact version: `"1.2.3"`
- Wildcard: `"*"`
- Caret / Tilde: `"^1.2.0"`, `"~1.2.0"`
- Comparators (AND-ed by space): `">=2.0.0 <3.0.0"`
- Multiple clauses (OR-ed via array): `[">=1.4.0 <2.0.0", ">=3.0.0"]`

## 4. Custom `entrypoints` & Resource/Data-Only `.dmod` Archives

DiamondAPI v8 relaxes the strict v7 requirement that every `.dmod` must ship a `mod.wasm` exporting `dmod_*` hooks:

1. **Custom `entrypoints` WASM mods:** If a WASM module declares `"entrypoints"` in `dmod.json` (for example, `"entrypoints": { "my_api:v1": ["provide_service"] }`), those exported WASM functions are recognized as valid exports alongside `dmod_*` hooks. Other mods can discover and call them using `get_entrypoint_providers` and `invoke_mod_entrypoint`.
2. **Resource/Data-only `.dmod` packs:** If `"entry"` is omitted, `"mod.wasm"` is not present, and the archive contains an `assets/` or `data/` directory, the validator and loader treat it as a valid content/datapack/resource `.dmod` without requiring any WASM binary.

## 5. Recommended `.dmod` Archive Layout

```text
my-mod-1.0.0.dmod (ZIP)
├── dmod.json
├── mod.wasm                        # Optional if assets/ or data/ is present
├── icon.png                        # Optional launcher & Mod Menu icon
├── config.schema.json              # Optional declarative M3 config schema
├── assets/
│   └── my_mod/
│       ├── textures/
│       ├── models/
│       ├── lang/en_us.json
│       └── shaders/
├── data/
│   └── my_mod/
│       ├── recipes/
│       ├── loot_tables/
│       └── tags/
└── META-INF/
    └── jars/
        └── bundled-lib.dmod
```

### Size & Security Limits

- Manifest size limit: **256 KiB**
- WASM module size limit: **16 MiB**
- Path safety: All `entry`, `icon`, and `jars[].file` paths must be safe relative paths (no leading `/` or `\`, no `..`, no `:`).
