# PARITY_26.4.md — Minecraft: Java Edition 26.4 ("The Deep Freeze") Parity Tracker

**Target Release:** Minecraft: Java Edition `26.4` ("The Deep Freeze", released `2026-12-08T09:53:28+00:00`)  
**Version Constants (`version.json`):** `world_version: 5136` | `protocol_version: 778` | `resource_pack: 104.0` | `data_pack: 129.0` | `asset_index: 36`  
**Official JAR Baseline Inspected:** `client_26.4.jar` (`42,626,456` bytes, `35,198` ZIP entries, `7,536` top-level classes, `11,785` asset files / `11,995` asset entries, `10,282` data files / `10,852` data entries)  
**Manifest Note:** Mojang's manifest also lists `26.4.1-rc-1`; this engine strictly targets stable **`26.4`**.  
**Engine Workspace:** Standalone clean-room Rust `mc264-engine/` (zero JVM, zero `horizon-*` dependencies, zero Mojang code or assets committed/shipped).

## Status Legend

- `NOT_STARTED` — Not yet implemented.
- `IN_PROGRESS` — Implementation underway or partially complete.
- `UNVERIFIED` — Implemented, not yet verified by automated tests or live checks against 26.4 behaviour.
- `TESTED` — Implemented and verified against 26.4 behaviour with real tests that were actually run.

> **Honesty Rule:** Zero fake checkmarks. No feature is marked `TESTED` until code exists, compiles, and passes verification against `26.4`.

---

## Milestone 1: Parity Tracking & Version Isolation

| ID | System / Feature | Details & 26.4 Source Grounding | Status |
|---|---|---|---|
| M1.1 | `PARITY_26.4.md` Complete Catalog | All 10 build-order milestones derived from unobfuscated `client_26.4.jar` research reports `R1`–`R8` | `TESTED` |
| M1.2 | `DECISIONS.md` Architecture & License Audit | 11-crate `mc264-engine/` DAG, strict non-GPL/AGPL license table, Helio G85 / Mali-G52 budgets, Android dispatch | `TESTED` |
| M1.3 | `PROGRESS.md` Milestone Log | Wave 1 research log, `26.4.1-rc-1` note, Milestone 1 status, exact next steps | `TESTED` |
| M1.4 | `BUGS.md` Bug & Leak Register | Track all open/fixed `26.x → 1.8.9` leaks and future `mc264-engine` defects | `TESTED` |
| M1.5 | Eliminate `26.x → 1.8.9` Kotlin Leaks | Gated `horizon-resources.zip` to `26.3`, removed `lastModified` asset-index fallback, passed `EXTRA_ACTIVE_VERSION_ID` (`ISO-001/002/004/005` fixed); `ISO-003/006/007/008/009` remaining | `IN_PROGRESS` |
| M1.6 | Eliminate `26.x → 1.8.9` Rust Leaks | Fixed `horizon-android-jni` resource fallback & banner (`ISO-011/014`), `legacy_rules.rs` strict `1.8.9` combat (`ISO-023`), `horizon-shaders` dynamic `active_mc_version()` (`ISO-024`); remaining crates tracked in `BUGS.md` | `IN_PROGRESS` |
| M1.7 | Version-Isolation Regression Tests & CI Guardrails | `scripts/check_version_isolation.sh` passing (7 invariants incl. `ADR-001` zero `horizon-*` in `mc264-engine/`); `mc264-assets` strictly rejects `client_26.3.jar`; Kotlin/Rust unit tests for remaining leaks pending | `IN_PROGRESS` |
| M1.8 | Standalone `mc264-engine/` Workspace & `deny.toml` | Clean-room workspace (`mc264-core`, `mc264-assets`, `mc264-registry`, `mc264-render`) + `deny.toml` built & verified with zero `horizon-*` deps | `TESTED` |
| M1.9 | Android Version Dispatch (`:game264`) | `Mc264GameActivity` (`:game264`), `Mc264NativeBridge.kt`, `AndroidManifest.xml`, `HorizonEngine.kt` dispatch, and `mc264-android` `jni_bridge.rs` (`jni = 0.21`) wired; Android APK/NDK build & on-device launch pending | `UNVERIFIED` |

---

## Milestone 2: Asset & Data Loading (`mc264-assets`)

| ID | System / Feature | Details & 26.4 Source Grounding | Status |
|---|---|---|---|
| M2.1 | Official Mojang JAR Reader | `Mc264Jar::open()` reads real `client_26.4.jar` (`zip` deflate) and rejects `client_26.3.jar` | `TESTED` |
| M2.2 | `version.json` Parser & Validator | `VersionInfo::validate_is_26_4()` verified against `client_26.4.jar` & rejects `26.3` | `TESTED` |
| M2.3 | Resource Pack (`104.0`) & Data Pack (`129.0`) Loader | Layered `PackStack` + `pack.mcmeta` major/minor validation (`104.0`/`129.0`) tested in `mc264-assets`; bundled feature datapack loader pending | `IN_PROGRESS` |
| M2.4 | Texture Atlas Definitions (`atlases/`) | All **12/12** atlas JSONs parsed with 0 errors from `client_26.4.jar` | `TESTED` |
| M2.5 | Blockstate JSON Loader (`blockstates/`) | All **1,313/1,313** blockstates parsed with 0 errors from `client_26.4.jar` | `TESTED` |
| M2.6 | Block & Item Geometry Models (`models/`) | All **4,267/4,267** models parsed with 0 errors (incl. 26.4 `TextureSlot::Detailed` `force_translucent` + `shade_direction_override`) | `TESTED` |
| M2.7 | Client Item Definitions (`items/`) | All **1,686/1,686** `items/*.json` parsed with 0 errors from `client_26.4.jar` | `TESTED` |
| M2.8 | Localization & Texts (`lang/`, `texts/`) | `en_us.json` (`8,805/8,805` keys, verified `ice_caves` & `frostbite`) tested; additional locales & credits text pending | `IN_PROGRESS` |
| M2.9 | Mojang Asset Index `36.json` Resolver | `AssetIndex` JSON parser & content-addressed `objects/<h[0:2]>/<hash>` resolver tested in `mc264-assets`; on-device HTTP downloader pending | `IN_PROGRESS` |
| M2.10 | `sounds.json` & OGG Vorbis Loader | Parse `2,049` sound events (`stream`, `volume`, `pitch`, `weight`, `attenuation_distance`, `type: event`, `1,947` subtitles) + decode `5,231` `.ogg` files | `NOT_STARTED` |
| M2.11 | Colormaps, Fonts, Particles, Equipment & `.mcmeta` | All `particles/` (116+), `equipment/` (45+), `post_effect/` (5+), `waypoint_style/` (2+), `font/` (7+), and `221` `.png.mcmeta` parsed with 0 errors from `client_26.4.jar`; colormap tinting pending | `IN_PROGRESS` |
| M2.12 | Data Pack JSON & Structure NBT Loader | Load `10,282` files across 46 `data/minecraft/` directories (`8,768` `.json`, `1,511` `.nbt` structures, `3` `.mcmeta`) | `NOT_STARTED` |

---

## Milestone 3: Registries, Blocks & Items (`mc264-registry`)

| ID | System / Feature | Details & 26.4 Source Grounding | Status |
|---|---|---|---|
| M3.1 | Four-Tier Registry Core (`160` Registries) | `Registry<T>` + `RegistryTier` + freeze/ID mapping implemented & tested; remaining static/dynamic types in progress | `IN_PROGRESS` |
| M3.2 | Static Built-In Registries (`97`) | Deterministic bootstrap order matching `BuiltInRegistries` / `BuiltinRegistryBuilder` (blocks, items, fluids, entities, block entities, effects, potions, sounds, recipes, dispense behavior types, data components, worldgen/loot codecs) | `NOT_STARTED` |
| M3.3 | Synchronized Dynamic Registries (`34`) | Loaded & tested from `client_26.4.jar`: `dimension_type` (4), `worldgen/biome` (68), `timeline` (4), `jukebox_song` (23), `block_sound_set` (138), `dispense_behavior` (27), `sulfur_cube_archetype` (`cold`), `damage_type` (51); remaining 26 synced registries pending | `IN_PROGRESS` |
| M3.4 | Block Registry & `BlockState` Tables | ~1,226+ blocks (+25 new in 26.4), state property cartesian IDs, collision/occlusion `VoxelShape`s, `lightEmission`, `lightDampening`, `propagatesSkylightDown`, `useShapeForLightOcclusion`, friction | `NOT_STARTED` |
| M3.5 | Unified 3-Entry Fluid Registry | `Fluid` (3 entries: `empty`/`water`/`lava`) + `FluidState.source` tested; rejects `flowing_water`/`flowing_lava` | `TESTED` |
| M3.6 | Item Registry & `ItemStack` Data Components | `1,246+` direct + color/copper items (+28 new in 26.4); `PatchedDataComponentMap` (CoW), `DataComponentPatch`, `ItemStackTemplate`, deferred `DataComponentInitializers`, all **123** `DataComponentType`s (incl. NEW `minecraft:dispense_behavior`) | `NOT_STARTED` |
| M3.7 | Data-Driven `block_sound_set` (`138` Sets) | All **138/138** `block_sound_set` JSONs (incl. inline `SoundRef` like `fire.json`) loaded & verified from `client_26.4.jar` | `TESTED` |
| M3.8 | Data-Driven `dispense_behavior` (`27`) & `block_transformer` (`4`) | All **27/27** `dispense_behavior` JSONs loaded & verified; execution dispatch & `block_transformer` pending | `IN_PROGRESS` |
| M3.9 | Data-Driven Recipes (`2,107` Files) | All **2,107/2,107** recipe JSONs (incl. 292 brewing) loaded & verified from `client_26.4.jar`; runtime matcher pending | `IN_PROGRESS` |
| M3.10 | Registry Tags (`917` Files / 17 Domains) | Recursive `TagRegistry` loaded & resolved across all `data/minecraft/tags/` domains (verified `#mineable/shovel` -> `snow_bricks`, `#does_not_break_brittle_ice` -> `frostbite`) | `TESTED` |
| M3.11 | Loot Tables (`1,473`) & Advancements (`1,919`) | All `1,473` loot tables + `1,919+` advancements (incl. `what_goes_around_comes_around`) & `block_transformer` JSONs parsed from `client_26.4.jar`; runtime trigger graph pending | `IN_PROGRESS` |

---

## Milestone 4: Window, Rendering, Textures & Models (`mc264-render`)

| ID | System / Feature | Details & 26.4 Source Grounding | Status |
|---|---|---|---|
| M4.1 | Android `ANativeWindow` / `winit` Lifecycle | Drop `wgpu::Surface` synchronously before suspend; recreate on resume keeping `Device`/`Queue`/atlases/chunk arenas alive | `NOT_STARTED` |
| M4.2 | `wgpu`/Vulkan TBDR Mali-G52 Core | `PresentMode::Fifo`, `desired_maximum_frame_latency: 2`, `VkSwapchainKHR` pre-rotation, persisted `wgpu::PipelineCache`, `SHADER_F16` | `NOT_STARTED` |
| M4.3 | Single-Pass Forward Render Graph (≤ 8 B/px) | AFBC swapchain (`RENDER_ATTACHMENT` only) + lazily-allocated transient depth (`StoreOp::Discard`); Sky → Opaque (front-to-back FPK) → Cutout → Entities → Clouds/Weather → Translucent → Hand → 2D HUD/UI in **1 pass** | `NOT_STARTED` |
| M4.4 | Texture Atlas Packer & Mipmap Bleed Prevention | `SkylineAtlasPacker` (2048² Mali-G52 budget, 2px edge-clamped gutter) tested on 200+ real 26.4 block PNGs; mipmap generator & 20 Hz animation uploader pending | `IN_PROGRESS` |
| M4.5 | Culled & Bitboard Greedy Chunk Mesher | `8 B` `TierAVertex` / `12 B` `TierBVertex` (`MC264-008`), 18³ `SectionSnapshot` face-culling mesher, and 2D greedy quad mesher (`greedy.rs`, merges 16×16 layer into 1 quad) tested; GPU slab arenas pending | `IN_PROGRESS` |
| M4.6 | `VisGraph` Cave & Frustum Culling | Per-section 6×6 flood-fill face visibility bitmask (`visgraph.rs`, `u64` + BFS) tested; frustum culling integration pending | `IN_PROGRESS` |
| M4.7 | Sky, Celestials, Clouds, Weather & 26.4 `sky_occluder` | Reversed-Z fullscreen-triangle `SKY_OCCLUDER_WGSL` + `SkyOccluderUniforms` (`sky_occluder.rs`) tested; `SkyRenderer`, `celestials.json`, clouds & weather pending | `IN_PROGRESS` |
| M4.8 | Fog & 16×16 Lightmap System | `FogUniforms` (Ice Caves `#14559b`, powder snow) & `Lightmap16x16` RGBA8 texture generator tested in `mc264-render`; GPU UBO/texture upload pending | `IN_PROGRESS` |
| M4.9 | Particle Renderer | `particles.json` (`306` sprites, `116` particle specs incl. 26.4 `FreezingParticle`, `BubbleColumnUp`/`WaterCurrentDown` options) | `NOT_STARTED` |
| M4.10 | Entity & Block Entity Renderer | Articulated mob models, armor/equipment layers (`45`), `FrostbiteRenderer` + `FrostbiteOuterLayer`, block entity renderers (chest, sign, bed, banner, conduit, decorated pot, copper golem statue), shadows | `NOT_STARTED` |
| M4.11 | Post-Processing & Optional `Fabulous` OIT | Fullscreen-triangle `post_effect/` (`blur`, `creeper`, `entity_outline`, `invert`, `spider`); optional `Fabulous` 3-stage OIT (`blit_clouds.fsh`, `blit_depth_bounds.fsh`) gated off by default on Mali-G52 | `NOT_STARTED` |

---

## Milestone 5: World, Chunks, Lighting & Generation (`mc264-world`)

| ID | System / Feature | Details & 26.4 Source Grounding | Status |
|---|---|---|---|
| M5.1 | World Layout & `level.dat` (`DataVersion: 5136`) | Atomic `LevelDat` (`DataVersion: 5136`, `level.dat_old` rotation), `session.lock`, and `WorldStorage` (`entities/r.*.mca`) tested in `mc264-world` | `TESTED` |
| M5.2 | Anvil `.mca` & `.mcc` Region Storage | `RegionFile` 32×32 `.mca` reader/writer (Zlib/GZip/None, 8 KiB header, 4 KiB sectors) tested; LZ4 & external `.mcc` pending | `IN_PROGRESS` |
| M5.3 | Chunk NBT (`SerializableChunkData`) & `EntityStorage` | Sections, `Heightmaps` (6 types), `block_entities`, `block_ticks`/`fluid_ticks`, `structures`, **26.4 `retrogen`** (replaces `below_zero_retrogen`), **26.4 `noise_biomes`**, separate `entities/r.*.mca` | `NOT_STARTED` |
| M5.4 | `LevelChunkSection` & `PalettedContainer` | `PalettedContainer` (4,096 blocks, 4,096 biomes `bitsPerAxis=4`, 64 `noise_biomes` `bitsPerAxis=2`) + `fluid_count` counter tested (`MC264-001`) | `TESTED` |
| M5.5 | Dual-Queue BFS Lighting Engine | `DataLayer` (2048 B + homogeneous fast-path), `ChunkSkyLightSources`, dual-queue `BlockLightEngine` & `SkyLightEngine` tested; cross-chunk padding pending | `IN_PROGRESS` |
| M5.6 | 11-Stage `ChunkStatus` Pipeline | All 11 `ChunkStatus` stages & NBT serialization (`DataVersion: 5136`, `retrogen`) tested; worker-pool stage executor pending | `IN_PROGRESS` |
| M5.7 | 26.4 Noise, Density Functions & `ChunkTerrainBuilder` | All **171** 26.4 worldgen JSONs parsed (`MC264-005`) + deterministic 2D FBM Overworld + `minecraft:ice_caves` chunk terrain generator (`terrain.rs`) tested; full JSON density-function evaluator pending | `IN_PROGRESS` |
| M5.8 | All 68 Biomes (incl. `minecraft:ice_caves`) | Full 68-biome catalog, 6D multi-noise climate resolver (`CachedChunkBiomeResolver`), `gameplay/natural_mob_spawns` overlay attribute | `NOT_STARTED` |
| M5.9 | All 4 Dimension Types & 52 `EnvironmentAttributes` | All 4 dimensions + layered `EnvironmentAttributeResolver` (Dimension → Timelines → Biomes) tested against `client_26.4.jar` (`MC264-004`) | `TESTED` |
| M5.10 | All 4 Timelines & Clocks | `TimelineEvaluator` (`day` 24000t, `moon` 8 phases / 192000t, `early_game` 120000t) & `VillagerBrain` schedule tested; cubic-bezier keyframe tracks pending | `IN_PROGRESS` |
| M5.11 | Features, Carvers & Structures | `261` configured features (48 types incl. `crevasse`, `large_speleothem`, `speleothem_cluster`), `299` placed features (15 modifiers incl. `BelowHeightmapPredicate`), `4` carvers, `52` structures (`28` jigsaw + `24` non-jigsaw), `21` structure sets, `245` template pools, `40` processor lists | `NOT_STARTED` |

---

## Milestone 6: Player, Physics & Controls (`mc264-physics`, `mc264-android`)

| ID | System / Feature | Details & 26.4 Source Grounding | Status |
|---|---|---|---|
| M6.1 | 20 TPS Fixed Simulation Loop | `TickRateManager` (20 TPS / 50 ms, freeze/step/rate) tested in `mc264-core` & `mc264-android` | `TESTED` |
| M6.2 | Spatial Primitives (`Vec3`, `AABB`, `VoxelShape`) | `Vec3`, `Aabb` (`EPSILON = 1e-7`), `VoxelShape` tested in `mc264-core` | `TESTED` |
| M6.3 | Swept AABB Collision & Auto-Stepping | `sweep_move_with_step()` (`Y → max(|X|,|Z|) → other`, `step_height` auto-step) tested in `mc264-physics` | `TESTED` |
| M6.4 | All 18 `Pose`s & Player Dimensions | All 18 `Pose` variants & scalable `EntityDimensions::for_player()` tested in `mc264-physics` | `TESTED` |
| M6.5 | Kinematics, Friction, Powder Snow & Elytra | Gravity, jump, air drag, surface friction (`0.98`/`0.989`), powder snow leather-boots (`<=2.5`), and Elytra dive-lift + firework boost (`elytra.rs`) tested | `TESTED` |
| M6.6 | 26.4 Fluid Physics (`EntityFluidInteraction`) | `EntityFluidInteraction` (3-fluid model, Water `0.014`, Dolphin's Grace `0.96`, Lava `0.007`/`0.002333`, Depth Strider, fall multipliers) tested in `mc264-physics` | `TESTED` |
| M6.7 | Touch, Keyboard/Mouse & Gamepad Input | Version-isolated `LauncherInputRouter` → `Mc264NativeInputBridge` (256-slot lock-free SPSC ring, zero allocs), `ALooper` coalescing, `requestPointerCapture()`, Android IME (`PreeditEvent`/`CharacterEvent`), Gamepad radial deadzone (`0.15`) + cubic curve + menu virtual cursor, `KeyMapping` / `ToggleKeyMapping` | `NOT_STARTED` |

---

## Milestone 7: Entities, AI & Combat (`mc264-entity`)

| ID | System / Feature | Details & 26.4 Source Grounding | Status |
|---|---|---|---|
| M7.1 | Flat ECS Entity Architecture (`163` `EntityTypes`) | Orthogonal components (`Transform`, `Velocity`, `BoundingBox`, `FluidInteraction`, `LivingState`, `Attributes` [41], `Inventory`, `AiGoalSet`/`AiBrain`, `NavAgent`), 8 `MobCategory` buckets, 3-tick remote interpolation | `NOT_STARTED` |
| M7.2 | `GoalSelector` AI & `StandardLookControl` | Priority-mutex `GoalSelector` (`MOVE`/`LOOK`/`JUMP`/`TARGET`) tested in `mc264-entity`; 62 action goals & `StandardLookControl` pending | `IN_PROGRESS` |
| M7.3 | `Brain` AI & 26.4 Timeline Villager Schedules | 20 modern mob families: 24 `SensorType`s, 115 `MemoryModuleType`s, 26 `Activity`s, 119 behaviors; `gameplay/villager_activity` & `gameplay/baby_villager_activity` driven by `timeline/villager_schedule.json` | `NOT_STARTED` |
| M7.4 | Pathfinding & 26.4 `#pathfinding/*` Tags | Bounded A* `find_path_astar` with `PathType` malus (`Lava`/`Blocked`/`BrittleIce`/`PowderSnow`) tested; 5 navigator subclasses pending | `IN_PROGRESS` |
| M7.5 | Combat & Damage Pipeline (`51` `DamageTypes`) | `CombatState::hurt_server` (20-tick i-frames + delta override, shields, armor/toughness, Resistance, Protection EPF) tested; `CombatTracker`/`FellFromLocation` pending | `IN_PROGRESS` |
| M7.6 | Status Effects (`41` `MobEffects`) & Immunity Tags | `MobEffectInstance`, blend durations, attribute modifiers, 26.4's 5 granular `#minecraft:immune_to_{freezing,poison,regeneration,weakness,wither}` tags | `NOT_STARTED` |
| M7.7 | 26.4 `FreezingMobEffect` (`minecraft:freezing`) | `CombatState::tick_freezing_effect` (140t freeze, 1.5 dmg / 40t, `#immune_to_freezing`) + `FreezingParticle` 6-frame ticker tested | `TESTED` |
| M7.8 | 26.4 `RangedZombie`, `Frostbite` & `IceBall` | `Frostbite` (`MELEE_MODE_DISTANCE_SQR = 9`, `RANGED_MODE_DISTANCE_SQR = 25`, `MAX_RANGED = 16`, `MELEE_ATTACK_TICKS = 30`, `FREEZING_TICKS_ON_MELEE = 60`, `#does_not_break_brittle_ice`, zombie↔frostbite 300t conversion); `IceBall` (`ThrowableBallProjectile`, `BASE_DAMAGE = 1.3f`) | `NOT_STARTED` |
| M7.9 | 26.4 Cold Sulfur Cube (`SulfurCubeArchetypes.COLD`) | Activated by `blue_ice`; `+0.5` KB/explosion res, `+0.1` bounce, `-95%` friction, `-99%` air drag, `location_based_effects` `replace_disk` (radius `3.0` water → `frosted_ice[age=0]`), `fast_sliding` sounds | `NOT_STARTED` |

---

## Milestone 8: Inventory, Crafting, Menus, Sound & Saving (`mc264-ui`, `mc264-audio`)

| ID | System / Feature | Details & 26.4 Source Grounding | Status |
|---|---|---|---|
| M8.1 | Container Interaction Engine | Unified `AbstractContainerMenu` / `ClickType` state machine (left/right/shift/drag/double-click/hotbar/drop/bundle), touch tap/long-press/quick-move | `NOT_STARTED` |
| M8.2 | Crafting, Smelting, Anvil, Stonecutter & Workstations | `PlayerInventory` + 3×3 `CraftingGrid` shaped recipe matcher (`crafting.rs`, tested on 26.4 `snow_bricks` 2×2 recipe); shapeless/smelting/brewing/anvil/other workstations pending | `IN_PROGRESS` |
| M8.3 | 26.4 Jukebox Playlist UI (`JukeboxMenu` / `JukeboxScreen`) | Multi-disc playlist container, `playlistPosition`, `shouldLoop`, `tryToAdvancePlaylist`, `Playing Next` slot tooltip, `#minecraft:jukebox_containers` | `NOT_STARTED` |
| M8.4 | Core Menu Screens | `TitleScreen` (360° cubemap panorama, splashes, `LoadingOverlay`), `SelectWorldScreen` (`DataVersion: 5136` badge), `CreateWorldScreen` (Game/World/More tabs), `JoinMultiplayerScreen` (`servers.dat`, protocol `778`), `PauseScreen` (`Other Players`), `OptionsScreen` (`VideoSettingsScreen` Mali-G52 defaults, `ControlsScreen`, `SoundOptionsScreen`, Language, Packs, Accessibility) | `NOT_STARTED` |
| M8.5 | In-Game HUD (`GuiPipeline` / `UiBatcher`) | Crosshair + attack indicator, Hotbar + offhand, 48 heart sprites (incl. `frozen_*`), Armor, Hunger, Air, `ContextualBar` (XP / Jump / 26.4 `LocatorBar`), Bossbar, Chat + IME + Command Suggestions, Scoreboard, Effects, Tab List, Subtitles (`1,041` keys), Toasts, Overlays (`powder_snow_outline.png`, vignette, spyglass, underwater) | `NOT_STARTED` |
| M8.6 | 26.4 Modular F3 Debug Overlay | `DebugColumn` (Left/Right), `DebugGroup`, `DebugFact`, `DebugEntryEnvironmentAttribute`, `DebugEntryChunkLoadStatus`, `DebugEntryChunkSectionStatus`, `DebugEntryLightmapTexture`, FPS/TPS/Ping/Bandwidth/Pie charts | `NOT_STARTED` |
| M8.7 | Audio Engine & 26.4 Jukebox Tracks | Android AAudio/Oboe zero-alloc mixer, 11 `SoundSource` categories, 3D attenuation, OGG Vorbis streaming (music + all 23 Jukebox discs incl. `flurry`), 24 MB SFX PCM LRU cache, 32 background music events, 138 `block_sound_set`s | `NOT_STARTED` |
| M8.8 | World, Player & Config Saving | Atomic `level.dat` (`DataVersion: 5136`), dirty `.mca`/`.mcc` + `entities/` flush, `players/`, `options.txt`, `servers.dat` | `NOT_STARTED` |

---

## Milestone 9: All 26.4 "The Deep Freeze" New Content (Exhaustive Checklist)

Every new content addition identified in `report_01_diff_and_release.md` and `report_03_registries_blocks_items.md`:

### 9.1 New Blocks (25 Blocks)

| ID | Block ID | Key Mechanics / Properties | Status |
|---|---|---|---|
| M9.B1 | `minecraft:brittle_ice` | `age=0..3`, cracks on `stepOn` (exempt `#does_not_break_brittle_ice`), propagates melting, Silk Touch only, `#face_occluding_ice_blocks` | `NOT_STARTED` |
| M9.B2 | `minecraft:icicle` | `attached`, `thickness`, `vertical_direction`; stalactite-only growth; melts above light threshold or `#melts_icicle_above` (`magma_block`); falling damage (`icicle.land`) | `NOT_STARTED` |
| M9.B3 | `minecraft:ice_crystal` | `facing` (6 dirs), `waterlogged`, animated `.mcmeta`, ambient chime (`AmbientIceCrystalBlockSoundsPlayer`) on `#triggers_ambient_ice_crystal_sounds` | `NOT_STARTED` |
| M9.B4 | `minecraft:chiseled_soulshale` | Decorative pickaxe-mineable block, `block_sound_set/chiseled_soulshale`, Ancient City chest loot (`weight: 3`) | `NOT_STARTED` |
| M9.B5 | `minecraft:calcite_pillar` | `axis=x/y/z`, pickaxe-mineable, crafting + stonecutting | `NOT_STARTED` |
| M9.B6 | `minecraft:calcite_slab` | Slab, pickaxe-mineable, double drops 2 | `NOT_STARTED` |
| M9.B7 | `minecraft:calcite_stairs` | Stairs, pickaxe-mineable | `NOT_STARTED` |
| M9.B8 | `minecraft:calcite_wall` | Wall, pickaxe-mineable | `NOT_STARTED` |
| M9.B9 | `minecraft:polished_calcite` | Full block, pickaxe-mineable, `#sulfur_cube_archetype/slow_bouncy` | `NOT_STARTED` |
| M9.B10 | `minecraft:polished_calcite_slab` | Slab (incl. `polished_calcite_slab_double` model), pickaxe-mineable | `NOT_STARTED` |
| M9.B11 | `minecraft:polished_calcite_stairs` | Stairs, pickaxe-mineable | `NOT_STARTED` |
| M9.B12 | `minecraft:polished_calcite_wall` | Wall, pickaxe-mineable | `NOT_STARTED` |
| M9.B13 | `minecraft:polished_calcite_bricks` | Full block, pickaxe-mineable, `#sulfur_cube_archetype/slow_bouncy` | `NOT_STARTED` |
| M9.B14 | `minecraft:polished_calcite_brick_slab` | Slab, pickaxe-mineable | `NOT_STARTED` |
| M9.B15 | `minecraft:polished_calcite_brick_stairs` | Stairs, pickaxe-mineable | `NOT_STARTED` |
| M9.B16 | `minecraft:polished_calcite_brick_wall` | Wall, pickaxe-mineable | `NOT_STARTED` |
| M9.B17 | `minecraft:packed_ice_bricks` | Full block, pickaxe-mineable, `#minecraft:ice`, `#sulfur_cube_archetype/fast_sliding` | `NOT_STARTED` |
| M9.B18 | `minecraft:packed_ice_brick_slab` | Slab, pickaxe-mineable | `NOT_STARTED` |
| M9.B19 | `minecraft:packed_ice_brick_stairs` | Stairs, pickaxe-mineable | `NOT_STARTED` |
| M9.B20 | `minecraft:packed_ice_brick_wall` | Wall, pickaxe-mineable | `NOT_STARTED` |
| M9.B21 | `minecraft:chiseled_packed_ice` | Full block, pickaxe-mineable, `#minecraft:ice`, `#sulfur_cube_archetype/fast_sliding` | `NOT_STARTED` |
| M9.B22 | `minecraft:snow_bricks` | Full block, **shovel-mineable** (`#mineable/shovel`), `#sulfur_cube_archetype/fast_sliding` | `NOT_STARTED` |
| M9.B23 | `minecraft:snow_brick_slab` | Slab, **shovel-mineable** | `NOT_STARTED` |
| M9.B24 | `minecraft:snow_brick_stairs` | Stairs, **shovel-mineable** | `NOT_STARTED` |
| M9.B25 | `minecraft:snow_brick_wall` | Wall, **shovel-mineable** | `NOT_STARTED` |

### 9.2 New Standalone Items, Entities, Biome, Effects, Advancements, Attributes & Music

| ID | Category | Exact 26.4 Feature / Identifier | Status |
|---|---|---|---|
| M9.I1 | Standalone Item | `minecraft:ice_ball` (`IceBallItem` — throwable projectile, Frostbite drop/weapon, Freezing brewing reagent) | `NOT_STARTED` |
| M9.I2 | Standalone Item | `minecraft:music_disc_flurry` (`jukebox_song/flurry.json`, *Hyper Potions - Flurry*, `154.0s`, comparator `7`, 30% in `igloo_chest`) | `NOT_STARTED` |
| M9.I3 | Standalone Item | `minecraft:frostbite_spawn_egg` (spawns `minecraft:frostbite`) | `NOT_STARTED` |
| M9.I4 | BlockItems (25) | All 25 `BlockItem` entries matching M9.B1–M9.B25 (`assets/minecraft/items/*.json`) | `NOT_STARTED` |
| M9.E1 | Hostile Mob | `minecraft:frostbite` (`Frostbite` + `RangedZombie`, `FrostbiteModel`/`BabyFrostbiteModel`, `FrostbiteRenderer` + `FrostbiteOuterLayer`, `loot_table/entities/frostbite.json`, sounds) | `NOT_STARTED` |
| M9.E2 | Projectile Entity | `minecraft:ice_ball` (`IceBall` + `ThrowableBallProjectile`, `BASE_DAMAGE = 1.3f`, `#impact_projectiles`) | `NOT_STARTED` |
| M9.E3 | Mob Archetype | `minecraft:sulfur_cube_archetype/cold` (`blue_ice`, low friction/drag, Frost Walker `replace_disk` radius 3.0) | `NOT_STARTED` |
| M9.W1 | Biome | `minecraft:ice_caves` (`temp: 0.0`, `downfall: 0.0`, fog/water `#14559b`, sky `#7fa1ff`, `ice_cave_gradient` noise, `ice_cave_bands` calcite/packed_ice surface, spawns incl. `frostbite` w50) | `NOT_STARTED` |
| M9.W2 | Ice Caves Features | `ice_crevasse` (`CrevasseFeature`), `large_icicle` (`LargeSpeleothemFeature`), `icicle_cluster` (`speleothem_cluster`), `ice_crystals`, `snow_layers`, 16 configured / 21 placed `ice_cave_ore_*` features | `NOT_STARTED` |
| M9.F1 | Status Effect & Potions | `minecraft:freezing` (`FreezingMobEffect`), `Potions.FREEZING` & `LONG_FREEZING` (normal/splash/lingering + Tipped Arrow), 13 brewing recipes, `particles/freezing.json` (`freezing_0..5.png`) | `NOT_STARTED` |
| M9.A1 | Advancements | `adventure/what_goes_around_comes_around` (kill `frostbite` with `ice_ball`) + 52 recipe unlock advancements + updated `adventuring_time`, `kill_a_mob`, `kill_all_mobs`, `all_effects`, `all_potions` | `NOT_STARTED` |
| M9.V1 | Environment Attribute & Sky Occluder | `minecraft:visual/has_sky_occluder` (`overworld`/`overworld_caves: true`) + `sky_occluder.{vsh,fsh}` + `screentriangle.vsh` + `blit_clouds.fsh` + `blit_depth_bounds.fsh` | `NOT_STARTED` |
| M9.T1 | Recipes, Trades & Chest Loot | 21 shaped crafting + 31 stonecutting + 13 brewing recipes; Wandering Trader `emerald_ice_crystal` (2→1) & `emerald_icicle` (1→2); `igloo_chest` (`music_disc_flurry` 30%); `ancient_city` (`chiseled_soulshale` w3) | `NOT_STARTED` |
| M9.D1 | 26.4 Data-Driven Systems | 138 `block_sound_set`s, 27 `dispense_behavior`s, `block_transformer/honeycomb.json`, 9 `tags/block/pathfinding/*`, 5 `immune_to_*` entity tags, `JukeboxMenu`/`JukeboxScreen`, `/environmentattribute` | `NOT_STARTED` |

---

## Milestone 10: Multiplayer — Protocol `778` (`mc264-protocol`)

| ID | System / Feature | Details & 26.4 Source Grounding | Status |
|---|---|---|---|
| M10.1 | Connection State Machine | 5 states (`HANDSHAKING`, `STATUS`, `LOGIN`, `CONFIGURATION`, `PLAY`) with independent inbound/outbound protocol swaps & Play→Configuration reconfiguration (`0x79`) | `NOT_STARTED` |
| M10.2 | Framing & Primitives | `VarInt21` + Zlib packet framing over real loopback TCP (`transport.rs`), `VarInt`, `Utf8String`, `LpVec3` tested; `VarLong`/`BitSet`/Nameless Network NBT pending | `IN_PROGRESS` |
| M10.3 | Optional Zlib Compression | Zlib `dataLength` VarInt framing (`transport.rs`, tested over loopback TCP with `0x02` `AddEntityMotionPacket`); `0x03` handler wiring pending | `IN_PROGRESS` |
| M10.4 | 26.4 X25519 + HKDF-SHA256 + AES-128/CFB8 Encryption | `SessionKeyExchange` (X25519 ECDH, HKDF-SHA256 4-key, HMAC-SHA256 integrity, `JavaLcg` `IVGenerator`, 25-byte Base32-Hex auth hash) + `Aes128Cfb8` tested over real loopback TCP | `TESTED` |
| M10.5 | Handshaking & Status | `ClientIntentionPacket` (`0x00`: protocol `778`, **1024-char** `hostName` URI intention, `STATUS=1`/`LOGIN=2`/`TRANSFER=3`); `StatusRequest`/`StatusResponse`/`PingRequest`/`PongResponse` | `NOT_STARTED` |
| M10.6 | 26.4 Deferred Login Options Handshake | `ConnectionOptionsPacket` (`0x01=ENCRYPTION`, `0x02=COMPRESSION`), `ClientboundApplyOptionsPacket` (`0x06`), `ServerboundOptionsAppliedPacket` (`0x05`), `ClientboundLoginFinishedPacket` (`0x02` + `options` byte); strict inbound → ack → outbound activation order | `NOT_STARTED` |
| M10.7 | Configuration Phase (22 S2C / 10 C2S) | `KnownPacks` (`minecraft:core:26.4`), `RegistryData` (all 34 synced registries), `UpdateTags`, `UpdateEnabledFeatures`, `0x15` `CLIENTBOUND_COMMANDS`, `BrandPayload`, **26.4 `ModListPayload`**, `ClientboundTransferPacket` (+properties map), `CodeOfConduct`, `FinishConfiguration` | `NOT_STARTED` |
| M10.8 | Play Phase Core (145 S2C / 69 C2S) | `+1` S2C ID shift (`0x03..0x90`), **NEW `0x02` `ClientboundAddEntityMotionPacket`** (`LpVec3`), `0x24` `EntityPositionSync` (+`yHeadRot`), `0x25` `Explode`, `0x2F` `LevelChunkWithLight` (`fluid_count` + 4096 block_states + 4096 biomes), `0x32` `LightUpdate`, `0x66` `SetEntityData` (44 `EntityDataSerializers`), `ItemStack` `DataComponentPatch` & `HashedStack` (CRC32C), bundle delimiter (`0x00`), KeepAlive, movement, block/entity/container/chat packets | `NOT_STARTED` |
