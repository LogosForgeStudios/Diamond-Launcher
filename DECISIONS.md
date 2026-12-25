# DECISIONS.md — Architecture Decisions, Crate License Audit & Hardware Budgets

**Project:** Diamond Launcher — Native Rust Minecraft: Java Edition `26.4` ("The Deep Freeze")  
**Branch:** `feat/mc-26-4-native-rust`  
**Status:** Active (Milestone 1 locked)

---

## ADR-001: Clean-Room Standalone `mc264-engine/` Workspace Architecture

### Decision
Build Minecraft `26.4` ("The Deep Freeze", `world_version: 5136`, `protocol_version: 778`, RP `104.0`, DP `129.0`) as a **completely independent Cargo workspace** at `mc264-engine/` with **zero dependency** on any `horizon-*` or `diamond-dmod-*` crate.

### Rationale
- `horizon-backend/` was architected around `26.3` (`DATA_VERSION = 5023`, `PROTOCOL_VERSION = 777`) and `dmod` ABI v9. Patching Horizon in-place caused severe `26.x → 1.8.9` version leaks (audited in `report_08_codebase_audit_leaks.md`) and risks breaking `26.3` and existing `.dmod` mods.
- Strict version isolation mandates that `26.4` owns its own assets, registries, data formats, protocol `778`, rendering rules, and gameplay logic directly from the user's official `26.4` Mojang JAR.
- Clean-room legal compliance: zero Mojang source code or assets are committed or shipped in the repository or APK; unobfuscated class/field names are used strictly to document data formats and observable behaviour, and official assets are downloaded only on the user's device from Mojang servers.

### Crate Dependency Graph (11 Workspace Crates)

```text
                       ┌──────────────────┐
                       │  mc264-android   │  (cdylib -> libmc264_android.so)
                       └─┬──┬──┬──┬──┬──┬─┘
       ┌─────────────────┘  │  │  │  │  └─────────────────┐
       ▼                    ▼  │  │  ▼                    ▼
┌─────────────┐  ┌──────────┴┐ │  │ ┌───────────┐  ┌──────────────┐
│  mc264-ui   │  │mc264-audio│ │  │ │mc264-proto│  │ mc264-render │
└──────┬──────┘  └─────┬─────┘ │  │ └─────┬─────┘  └──────┬───────┘
       │               │       │  │       │               │
       │               │       ▼  ▼       │               │
       │               │ ┌──────────────┐ │               │
       │               │ │ mc264-entity │ │               │
       │               │ └──────┬───────┘ │               │
       │               │        ▼         │               │
       │               │ ┌──────────────┐ │               │
       │               │ │mc264-physics │ │               │
       │               │ └──────┬───────┘ │               │
       │               │        ▼         │               │
       │               │ ┌──────────────┐ │               │
       ├───────────────┼─► mc264-world  ◄─┼───────────────┤
       │               │ └──────┬───────┘ │               │
       │               │        ▼         │               │
       │               │ ┌──────────────┐ │               │
       ├───────────────┼─►mc264-registry◄─┼───────────────┤
       │               │ └──────┬───────┘ │               │
       │               ▼        ▼         │               ▼
       │         ┌────────────────────────┴───────────────┐
       └────────►│              mc264-assets              │
                 └───────────────────┬────────────────────┘
                                     ▼
                           ┌──────────────────┐
                           │    mc264-core    │
                           └──────────────────┘
```

| Crate | Type | Responsibility | Direct Workspace Dependencies |
|---|---|---|---|
| `mc264-core` | `rlib` | Version constants (`26.4`/`5136`/`778`), `Identifier`, `Vec3`/`AABB`/`VoxelShape`, NBT reader/writer, `TickRateManager`, bit storage | *(none)* |
| `mc264-assets` | `rlib` | Official `client_26.4.jar` ZIP reader, Asset Index `36`, `version.json`, RP `104.0`/DP `129.0`, 12 atlases, blockstates, models, `items/`, `lang/`, `sounds.json`, OGG decoder | `mc264-core` |
| `mc264-registry` | `rlib` | 4-tier registry engine (97 static, 34 synced dynamic, 19 server, 1 dim, 8 reloadable), 3-fluid model, 123 `DataComponentType`s, `block_sound_set`, `dispense_behavior`, tags, recipes, loot | `mc264-core`, `mc264-assets` |
| `mc264-world` | `rlib` | Anvil `.mca`/`.mcc`, `LevelChunkSection` `PalettedContainer`, dual-queue BFS lighting, 11-stage chunk gen, 26.4 noise/density/`material_rule`, 68 biomes (`ice_caves`), 4 dimensions, 52 `EnvironmentAttributes`, 4 timelines | `mc264-core`, `mc264-registry` |
| `mc264-physics` | `rlib` | 20 TPS fixed loop, swept `VoxelShape` collision, auto-step, 18 poses, surface friction, powder snow, Elytra, 26.4 `EntityFluidInteraction` | `mc264-core`, `mc264-registry`, `mc264-world` |
| `mc264-entity` | `rlib` | Flat ECS for 163 `EntityTypes`, `GoalSelector` + `Brain`, 5 navigators + `#pathfinding/*`, combat/damage, 41 `MobEffects`, 26.4 `Frostbite`/`IceBall`/`Freezing`/`ColdSulfurCube` | `mc264-core`, `mc264-registry`, `mc264-world`, `mc264-physics` |
| `mc264-render` | `rlib` | `wgpu`/Vulkan TBDR Mali-G52 renderer, `etagere` atlas packer, bitboard greedy chunk mesher, `VisGraph`, sky + 26.4 `sky_occluder`, fog, lightmap, particles, entities | `mc264-core`, `mc264-assets`, `mc264-registry`, `mc264-world`, `mc264-entity` |
| `mc264-audio` | `rlib` | Android AAudio/Oboe mixer, 11 `SoundSource` categories, 3D attenuation, OGG streaming (music + 23 Jukebox discs incl. `flurry`), 24 MB SFX PCM LRU | `mc264-core`, `mc264-assets`, `mc264-registry` |
| `mc264-ui` | `rlib` | `UiDrawList`/`UiBatcher`, 9-slice sprites, fonts, HUD, all container screens (incl. 26.4 `JukeboxScreen`), menus, modular F3 debug overlay | `mc264-core`, `mc264-assets`, `mc264-registry`, `mc264-world`, `mc264-entity`, `mc264-render` |
| `mc264-protocol` | `rlib` | Protocol `778` state machine, VarInt21/Zlib/AES-128-CFB8, X25519+HKDF-SHA256+HMAC-SHA256+Java-LCG IVs, deferred login options, 145 S2C / 69 C2S Play packets | `mc264-core`, `mc264-registry`, `mc264-world`, `mc264-entity` |
| `mc264-android` | `cdylib` | `libmc264_android.so` entrypoint, `ANativeWindow` lifecycle, `ALooper` input coalescing, lock-free SPSC JNI bridge (`Mc264NativeBridge`), `mimalloc` allocator | All `mc264-*` crates above (**ZERO `horizon-*` or `diamond-dmod-*`**) |

**CI Invariant:** Automated check parses `mc264-engine/Cargo.toml` and every member `Cargo.toml` and fails the build if any `horizon-*` or `diamond-dmod-*` crate appears.

---

## ADR-002: Strict Crate License Audit (Closed-Source Commercial Policy)

### Policy
Diamond Launcher and `mc264-engine/` are **closed-source**. Every direct and transitive dependency MUST use an approved permissive or weak-file-copyleft-safe license:
- **Allowed SPDX:** `MIT`, `Apache-2.0`, `Apache-2.0 WITH LLVM-exception`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Zlib`, `BSL-1.0`, `MPL-2.0`, `Unicode-3.0`, `Unicode-DFS-2016`.
- **Strictly Forbidden:** `GPL-2.0`, `GPL-3.0`, `AGPL-3.0`, `LGPL-2.1`, `LGPL-3.0`, `SSPL-1.0`, `PolyForm-*`.
- **Enforcement:** `cargo deny check licenses` via `mc264-engine/deny.toml` runs in CI from Day 1.

### Approved Crate License Audit Table

| Subsystem | Crate(s) | License (SPDX) | Audit Status | Role in `mc264-engine` |
|---|---|---|---|---|
| **GPU / Vulkan / Shaders** | `wgpu`, `wgpu-hal`, `naga` | `MIT OR Apache-2.0` | APPROVED | Vulkan TBDR renderer & WGSL → SPIR-V compiler |
| **Raw Vulkan Interop** | `ash` | `MIT OR Apache-2.0` | APPROVED | Optional direct `VkSwapchainKHR` / `BLASTBufferQueue` interop |
| **Android Window / NDK** | `winit`, `ndk`, `ndk-sys`, `android-activity` | `Apache-2.0` / `MIT OR Apache-2.0` | APPROVED | `ANativeWindow` lifecycle, `ALooper`, `AInputQueue` |
| **JNI Bridge** | `jni` | `MIT OR Apache-2.0` | APPROVED | Minimal primitive JNI bridge for `Mc264NativeBridge` |
| **Math & SIMD** | `glam` | `MIT OR Apache-2.0` | APPROVED | NEON-accelerated `Vec3`, `Mat4`, `Quat`, frustum math |
| **Zero-Copy Casting** | `bytemuck` | `Zlib OR Apache-2.0 OR MIT` | APPROVED | `Pod`/`Zeroable` casting for 8 B / 12 B packed terrain vertices |
| **2D Atlas Packing** | `etagere` | `MIT OR Apache-2.0` | APPROVED | Skyline/Guillotine bin packer for 12 texture atlases |
| **Image Decoding** | `png` | `MIT OR Apache-2.0` | APPROVED | PNG decoding for sprites, colormaps, favicons, world icons |
| **Font Rasterization** | `ab_glyph` | `Apache-2.0` | APPROVED | Pure-Rust TTF glyph rasterization alongside bitmap/unihex fonts |
| **Memory Allocator** | `mimalloc` | `MIT` | APPROVED | Low-contention allocator across mesher/render threads on Android |
| **Concurrency / Lock-Free** | `rayon`, `crossbeam-channel`, `rtrb`, `parking_lot` | `MIT OR Apache-2.0` | APPROVED | Worker pool, lock-free SPSC input/audio ring buffers, fast locks |
| **Data Structures** | `hashbrown`, `smallvec`, `bitflags`, `slab` | `MIT OR Apache-2.0` | APPROVED | Zero-alloc small collections, GPU slab/arena allocators |
| **Archives & Compression** | `zip`, `flate2` (`miniz_oxide`), `lz4_flex` | `MIT` / `MIT OR Apache-2.0` | APPROVED | Official `26.4` JAR reading, Anvil `.mca` Zlib/GZip/LZ4, Protocol `778` compression |
| **Serialization** | `serde`, `serde_json` | `MIT OR Apache-2.0` | APPROVED | Resource/data pack JSONs, `version.json`, `sounds.json`, `atlases/` |
| **Audio Output (Android)** | `oboe` (or `ndk::audio` AAudio) | `Apache-2.0` | APPROVED | Real-time zero-alloc AAudio/Oboe mixer |
| **OGG Vorbis Decoding** | `lewton` (or `symphonia` `ogg`+`vorbis`) | `MIT OR Apache-2.0` (`MPL-2.0` for `symphonia`) | APPROVED | Pure-Rust OGG Vorbis decoding for `5,231` official sounds & Jukebox discs |
| **Protocol `778` Crypto** | `x25519-dalek`, `hkdf`, `hmac`, `sha2`, `aes`, `cfb8`, `crc32c`, `rand_core` | `BSD-3-Clause` / `MIT OR Apache-2.0` / `Apache-2.0` | APPROVED | 26.4 X25519 ECDH, HKDF-SHA256, HMAC-SHA256, AES-128/CFB8, `HashedStack` CRC32C |
| **Logging & Diagnostics** | `tracing`, `android_logger`, `log`, `thiserror` | `MIT` / `MIT OR Apache-2.0` | APPROVED | Structured diagnostics to `logcat` & F3 debug overlay |

---

## ADR-003: Helio G85 / Mali-G52 MC2 / 6 GB RAM Performance & Memory Budgets

### Target Hardware Profile
- **SoC / CPU:** MediaTek Helio G85 (2× Arm Cortex-A75 @ 2.0 GHz + 6× Arm Cortex-A55 @ 1.8 GHz)
- **GPU:** Arm Mali-G52 MC2 (Bifrost Gen 3, 2 shader cores, 16-wide warps, ~950 MHz, 16×16 TBDR tiles, **32 B/px** on-chip tile memory limit, ~1.9 GPix/s fillrate)
- **Memory:** 6 GB LPDDR4X (~14.4 GB/s peak bandwidth; ~1.5–2.0 GB safe app RSS before Android LMKD)

### Hard Engineering Budgets

| Budget Category | Hard Target / Cap | Architectural Enforcement |
|---|---|---|
| **Draw Calls / Frame** | **< 250–350** | 4 MB GPU slab arenas per `ChunkSectionLayer` (`Solid`, `Cutout`, `Translucent`), `UiBatcher` single-pass UI quads, `VisGraph` 6×6 flood-fill cave culling |
| **Terrain Vertex Size** | **8 B/vtx** (Tier A opaque/cutout) / **12 B/vtx** (Tier B tinted/non-cubic/greedy) | Bit-packed `2×u32` / `3×u32` structs (`bytemuck`), **0 B** per-chunk index buffers (single shared 196 KB `u16` quad index buffer) |
| **On-Chip Tile Budget** | **8 B/px** active (25% of 32 B/px Mali-G52 cap) | 1× MSAA default (`Rgba8UnormSrgb` 4 B + `Depth24Plus` 4 B); 2D HUD & UI drawn in the **same** render pass to save ~1.15 GB/s DRAM bandwidth |
| **Transient Depth Attachment** | **0 MB** physical DRAM | `LoadOp::Clear(1.0)` + **`StoreOp::Discard`** + `VK_IMAGE_USAGE_TRANSIENT_ATTACHMENT_BIT` + `VK_MEMORY_PROPERTY_LAZILY_ALLOCATED_BIT` |
| **AFBC & Transaction Elimination** | **100% preserved** on swapchain | `SurfaceConfiguration::usage = TextureUsages::RENDER_ATTACHMENT` ONLY (never `STORAGE_BINDING` or `COPY_SRC`); zero mid-pass `vkCmdClearAttachments` |
| **Texture Atlas Max Size** | **2048×2048** (vanilla 16×) / **4096×4096** hard ceiling | 4 mip levels max (`16→8→4→2→1`), alpha-weighted cutout mips, mip-safe UV clamp / 2px gutter; auto-downscale or `2DArray` if user pack exceeds 4096² |
| **Total Engine RAM Cap** | **< 512 MB** (`368 MB` @ RD 10; `453 MB` peak @ RD 12) | GPU mesh arena LRU cap **144 MB**; 16 pooled 18³ `SectionSnapshot`s (288 KB); 2×4 MB upload staging ring throttled to **≤ 2 MB/frame**; OGG music streamed, SFX capped at 24 MB LRU |
| **Frame Pacing & Threads** | **60 FPS** (`PresentMode::Fifo`, latency `2`) | `VkSwapchainKHR` pre-rotation, persisted `wgpu::PipelineCache`, `SHADER_F16` where supported, 3 dedicated chunk mesher worker threads, `ALooper` input coalescing |
| **Default Mobile Video Preset** | `Fast` / RD `8` / Sim `6` / `3×3` biome blend | Desktop `OitStage` gated strictly to optional `Fabulous` preset; zero extra-pass pause blur by default |

---

## ADR-004: Android Launcher Version Dispatch & Strict Version Isolation

### Decision
Dispatch Minecraft `26.4` to a dedicated Android `NativeActivity` process (`Mc264GameActivity`, `android:process=":game264"`, `libmc264_android.so`) while keeping `26.3` and all existing versions (`1.8.9`–`1.21.4`) on the untouched `HorizonGameActivity` (`android:process=":game"`, `libhorizon_android_jni.so`) and `diamond-dmod-core`.

### Key Integration Seams
1. **Separate Native Libraries (`app/src/main/jniLibs/{arm64-v8a,armeabi-v7a}/`):**
   - `libmc264_android.so` (built from `mc264-engine/crates/mc264-android`) sits beside `libhorizon_android_jni.so` with zero shared symbols.
2. **Separate Process & Activity (`AndroidManifest.xml`):**
   - `Mc264GameActivity` declares `android:process=":game264"` and `<meta-data android:name="android.app.lib_name" android:value="mc264_android" />`, completely isolating Vulkan pipelines, memory arenas, JNI globals, and crash domains from `:game`.
3. **Separate Kotlin JNI Bridge (`Mc264NativeBridge.kt`):**
   - Loads only `System.loadLibrary("mc264_android")` with flat-primitive input/lifecycle methods.
   - Reuses Diamond Launcher's existing `TouchControlsOverlay` unmodified via a thin `LauncherInputRouter` / `GameInputSink` interface that routes `26.4` → `Mc264NativeBridge` and `26.3`/`1.8.9`–`1.21.4` → `HorizonNativeBridge`.
4. **Disjoint Instance Storage:**
   - `26.4` reads/writes strictly under `instances/26.4/` (`worlds/`, `assets/`, `resources/`, `options.txt`, `logs/`).
   - `app/src/main/assets/horizon-resources.zip` (`26.3`) is strictly gated to `26.3` and is **never** extracted into `instances/26.4/` or `instances/1.8.9/`.
5. **100% Preservation of Existing Versions & `dmod`:**
   - `horizon-backend`, `HorizonGameActivity`, `HorizonNativeBridge`, `diamond-dmod-core`, and all `.dmod` hooks continue working unmodified for `26.3` and `1.8.9`–`1.21.4`, with `26.x → 1.8.9` leaks eliminated and guarded by automated regression tests.
