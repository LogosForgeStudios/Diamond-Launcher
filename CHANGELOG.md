# Changelog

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
