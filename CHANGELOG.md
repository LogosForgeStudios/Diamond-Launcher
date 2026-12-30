# Changelog

## v1.0.0.210 — Microsoft Login 403 Hotfix

> **NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.**

### Fixes
- **Fixed `"Minecraft Xbox login failed (403)"` on Microsoft Sign-In:**
  - Gated the custom Azure Entra AppID behind an explicit `MICROSOFT_AZURE_APP_APPROVED` build flag (default `false` until Mojang completes `aka.ms/mce-reviewappid` allowlisting) so sign-ins use the working Microsoft Live OAuth flow out of the box without hitting Mojang's 403 app-registration rejection.
  - Added automatic runtime fallback to the standard Live OAuth flow on Retry if an Azure AppID ever receives HTTP 403 from `api.minecraftservices.com/authentication/login_with_xbox`, plus clearer error diagnostics.

### Special Thanks — DL Testers (Discord)
Thanks to our Discord **DL Testers**: **! PRICKX | *Has Unlocked Games***, **NAHIM G**, **Atlast**, **ISG®TRX IRAQ**, **PHANTOM [BUSY]**, **R3han**, **Sion**, and **Tempy**.

---

## v1.0.0.200 — Zero-Latency Input, Controller Fix, Microsoft Session Fix & Android 16 (16 KB)

> **NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.**

### Critical Fixes (Auth, Input & Controllers)
- **Fixed Microsoft "Failed to log in: Invalid session" After Sign-In:**
  - Shared `SecretTokenStore` cache process-wide with file-stamp invalidation (`lastModified` + `length`) so `LauncherScreen` immediately sees tokens saved by `ProfileManagerActivity` without requiring a launcher restart.
  - Synchronized `HorizonEngine.saveMicrosoftAccount()` writes (`secretTokenStore.put`, `accounts.json`, and `writeSessionFile`) before returning, added file-stamp invalidation to `loadAccounts()`, and added a pre-launch token hydration safety net.
  - Added automatic legacy Live-to-Azure refresh token fallback in `MicrosoftAuthClient` so accounts signed in before the Entra AppID rollout refresh cleanly with the matching RPS prefix (`d=` vs `t=`).
- **Eliminated Persistent `MotionEvent` ANR & Controller Crash:**
  - Fixed `NativeActivity` input queue starvation (`window.takeInputQueue(null)` in `HorizonGameActivity.onCreate`) and consumed early boot touches in `TouchControlsOverlay`.
  - Fixed `SIGSEGV` crash on Bluetooth/USB gamepad connect/disconnect and closed all controller gaps: removed double deadzone, wired custom `GamepadSettings.bindings`, auto-detected `-1..1` triggers and `RX/RY` right sticks, polled gamepads during `RedrawRequested`, and handled `ACTION_CANCEL` + `onWindowFocusChanged(false)`.
- **MC 26.4 Entity Position Sync Protocol Fix:** Fixed `position_sync_26_4` stepped-path decoding order (`start_immediately` before step count) so 26.4 entity movement coordinates decode cleanly.
- **Zero-Delay In-Game Touch Controls:**
  - Enabled `requestUnbufferedDispatch` for touch events, set `desired_maximum_frame_latency = 1`, removed the `inputDispatchExecutor` thread hop, and added pre-look `poll_android_inputs` inside the frame loop.

### Security, Compliance & Android 16 Readiness (`targetSdk = 36`)
- **Official LogosForge Studios Microsoft Entra AppID:** Wired `MICROSOFT_CLIENT_ID` into release builds via encrypted GitHub Actions Secrets.
- **DiamondHUB Download Verification:** Enforced HTTPS-only URLs and redirects, streaming SHA-256 verification (when provided), and mandatory `DmodValidator.validateArchive()` validation before installing downloaded `.dmod` files.
- **Font & Third-Party Notice Sync:** Renamed `google_sans_*.ttf` resources to `plus_jakarta_sans_*.ttf` (`Type.kt`) and added an interactive in-app **View Third-Party Licenses & Notices** reader dialog in `Settings -> About`.
- **16 KB Native Page Alignment & `targetSdk = 36`:** Bumped `targetSdk` to 36 (`versionCode = 103`, `versionName = "1.0.0.200"`) and built both `libhorizon_android_jni.so` and `libmc264_android.so` with NDK r28c and `-Wl,-z,max-page-size=16384`.

### Special Thanks — DL Testers (Discord)
Huge thank you to our Discord **DL Testers** who tested builds, sent crash logs, and caught critical bugs before `v1.0.0.200`:
- **! PRICKX | *Has Unlocked Games***
- **NAHIM G**
- **Atlast**
- **ISG®TRX IRAQ**
- **PHANTOM [BUSY]**
- **R3han**
- **Sion**
- **Tempy**

---

## v1.0.0.100 — Stability, Instances, Performance & DiamondAPI 1.0.1.00

> **NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.**

### Instances & Storage
- **Visible Top-Level Custom Instances:** Custom instances now live directly inside `instances/<version>_<id>` alongside default instances, with automatic zero-data-loss migration for legacy `instances/<version>/custom/<id>` folders.
- **Full Custom Instance Isolation:** Fixed `HorizonEngine.instanceDir()`, Manage tab badges/paths, Open Folder buttons, pre-launch `.dmod` validation, dynamic Mod Options pages, custom skins, `CrashDetector`, and in-game `latest.log` viewing to target the active custom instance while keeping version resources shared.
- **No More Repeated Downloads:** Added automatic local repair (`ensurePreparedFromLocalIfInstalled`) when the client JAR, version JSON, and asset index are already on disk, relaxed false-negative readiness checks, and wired `ON_RESUME` to refresh version readiness after background downloads.
- **Safer Instance Operations:** Fixed active-instance deletion state cleanup, expanded `duplicateInstance()` to copy all isolated mod/config/server/skin files, made `instances_manifest.json` writes atomic, cleared stale settings cache on version switch, and moved heavy instance copy/delete I/O off the UI thread.

### Performance & Stability
- **Hypixel Skyblock GUI 1–2 FPS Freeze & Disconnect Fix:** Added `visual_components_tag` to skip per-frame cloning/JSON conversion of heavyweight non-visual NBT blobs (`minecraft:lore`, `minecraft:custom_data`, etc.) during item rendering, and keyed `FAST_GUI_ITEM_CACHE` by `(item_id, dyed_color)` so dyed armor hits the fast vertex cache instead of stalling `Ping -> Pong` replies.
- **Aquatic Mob Over-Spawning Fix:** Normalized entity categories (case-insensitive) with canonical vanilla `MobCategory` fallbacks for squids, glow squids, dolphins, fish, tadpoles, axolotls, and bats; added global cap re-checks per chunk and fixed spawning outside `entity_ticking` chunks with Android-scaled mob caps and `simulationDistance` down to 2.
- **GPU, Audio & Threading Stability:**
  - Removed silent Android downgrades/caps and eliminated shader-pack GPU pipeline stalls.
  - Fixed Mali-G52 Mailbox swapchain ANR, Android 16 `AudioTrack` `SIGABRT`, 4096 atlas crash, and Save & Quit Mali/memory teardown.
  - Increased Shader pack, Server, and World init thread stacks to 16 MiB to prevent `SIGSEGV`.
  - Restored release panic unwinding and hardened crash reporting.
- **Background Asset Downloads & Reliable Networking:**
  - Added `DownloadForegroundService` (`dataSync`) so Minecraft asset downloads stay alive in the background.
  - Fixed asset download DNS failures with HTTP Keep-Alive, backoff retries, and DoH TLS SNI fallback on Android.
- **Security & Compliance:** Added Android Keystore token vault (`SecretTokenStore`), updated in-app Mojang disclaimer/branding, and resolved crate license overrides.

### Gameplay, Controls & UI
- **Protocol & Gameplay Fixes:**
  - Resolved `26.4.1` `horizon:payloads` multiplayer disconnect.
  - Remapped `OpenScreen` menu IDs across all protocol adapter versions (fixes MC `26.4` station off-by-one bug).
  - Fixed singleplayer spear lunge swap, 3D skin layers, inventory hitch, and adaptive chunk loading.
- **Input & Touch Controls:**
  - Added **Touch Tap Gestures**.
  - Fixed diagonal sprint-strafing (`W+A` / `W+D`) across touch WASD, joystick, keyboard, and gamepad.
  - Fixed hardware mouse routing, keyboard `Escape` handling, and Mouse Tweaks drag.
  - Fixed touch HUD, chat autocomplete, persistent/movable chat cursor, IME focus, and eliminated the IME inset feedback loop that caused chat bar flashing.
- **Replay Studio & Discover:** Repaired built-in Replay Studio end-to-end on Android and fixed Discover floating pagination with a working Next button.

### DiamondAPI 1.0.1.00 (MC 26.4.1) & Modding
- **New Jade / Block-Info & Pause Menu `.dmod` APIs:** Added host functions for targeted block name/state, entity max health/custom name, `hud_item` rendering, targeted fluid name, held item name/count, and Pause Menu entries.
- **DDK & Docs Synced:** Synced `diamond-api` crate, `DMOD_API_DOCS.md`, and `diamond-api-v8-docs` with DiamondAPI `1.0.1.00`.
- **Mod Folder & Migration:** Fixed mod folder opener and legacy mod migration.

### Special Thanks — DL Testers (Discord)
Huge thank you to our Discord **DL Testers** who tested builds, reported bugs, and helped make `1.0.0.100` solid:
- **! PRICKX | *Has Unlocked Games***
- **NAHIM G**
- **Atlast**
- **ISG®TRX IRAQ**
- **PHANTOM [BUSY]**
- **R3han**
- **Sion**
- **Tempy**

## v1.0.0.000 — Official Release

### Highlights
- **Official Release (`1.0.0.000`):** Signed multi-ABI builds (`arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86`, and `universal`) with `SHA256SUMS.txt` verification for in-app OTA updates.
- **Control Editor Monochrome Theme + Full Appearance Customizer:** Unified the entire launcher to the pure neutral Control Editor palette (`#050505` / `#0B0B0B` / `#141414` / `#1C1C1C` / `#2B2B2B` / `#4A4A4A` / `#FFFFFF`), plus **Material You** dynamic colors and an interactive **HSV Color Wheel** with persistent saving.
- **New About Section (`Settings → About`):** Displays **GoyDevv** with live GitHub avatar alongside the real **LogosForge Studios** monogram, direct repository link, credits (GoyDevv, Horizon Engine, MIT & open-source contributors), and live **Check for Updates**.

### Input, Keyboard & Virtual Mouse
- **IME Keyboard Overlay Fix:** Touch controls popup physically clips cleanly above the soft keyboard (`decor.height - imeBottom`) while keeping button coordinates anchored, so Gboard always renders on top and receives 100% of taps without hiding non-covered controls.
- **Full Android Touch Keyboard Input:** Full support for backspace, autocorrect, and spacebar cursor swipe.
- **In-Game Virtual Mouse & Customization:** Replaced the blocky cursor with crisp vector styles (`Diamond Arrow`, `Classic Arrow`, `Dot Ring`, `Pixel Crosshair`, `MC Cross`, and `Custom PNG`), constrained strictly inside the game viewport behind touch controls, with customizable **Size**, **Speed**, **Opacity**, and **Color** in **Settings → Controls**.
- **Hardware Keyboard & Mouse Pointer Capture:** Connected USB/Bluetooth keyboards and mice send inputs directly to the game, with the system mouse hardlocked in the center via Android Pointer Capture and driving the virtual mouse smoothly in menus.

### Modding (`.dmod`) & Multiplayer
- **Declarative `.dmod` Settings In-Game:** Community `.dmod` archives using `dmod.json` `"settings"` now seed defaults automatically and appear with clickable controls in the in-game **Mods → Settings** menu.
- **Android Key Routing for Mods:** Android touch button presses and hardware keys now forward both winit and GLFW/ASCII keycodes to `.dmod` mods (`is_key_down` & keybinds), and `dmod_hud` `fov_scale` updates apply immediately.
- **Outdated Mod Warning & One-Tap Migration:** Importing or selecting an outdated `.dmod` prompts a warning dialog with a **Migrate Mod** button that backs up the archive (`.bak`) and updates `dmod.json` cleanly.
- **Multiplayer Networking & Frame Pacing:** Enabled `TCP_QUICKACK` + `1 MiB`/`256 KiB` socket buffers and tuned per-frame chunk packet budgets for responsive multiplayer worlds and smooth mob movement.
- **GitHub-Synced Release Notes:** In-app release notes sync directly with the installed GitHub Release version.
