<div align="center">

# Diamond Launcher

[![Sponsor GoyDevv](https://img.shields.io/badge/Sponsor-GoyDevv-EA4AAA?style=for-the-badge&logo=githubsponsors&logoColor=white)](https://github.com/sponsors/GoyDevv)
[![Join Discord](https://img.shields.io/badge/Discord-Join_Server-5865F2?style=for-the-badge&logo=discord&logoColor=white)](https://discord.gg/WpWHUzXDsR)

> **Disclaimer:** NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.  
> Published by **LogosForge Studios (GoyDevv)** · Contact: `Bludosdevsupport@gmail.com` · [Privacy Policy](PRIVACY.md) · [Security Policy](SECURITY.md)


**Native Rust + Vulkan Minecraft Client & WebAssembly Modding Platform for Android**

[![Release](https://img.shields.io/github/v/release/LogosForgeStudios/Diamond-Launcher?style=flat-square&label=Release&color=FFFFFF&labelColor=141414)](https://github.com/LogosForgeStudios/Diamond-Launcher/releases)
[![Platform](https://img.shields.io/badge/Android-8.0%2B-FFFFFF?style=flat-square&labelColor=141414)](https://github.com/LogosForgeStudios/Diamond-Launcher/releases)
[![Engine](https://img.shields.io/badge/Engine-Rust_%2B_Vulkan_(wgpu)-FFFFFF?style=flat-square&labelColor=141414)](#architecture)
[![Mod API](https://img.shields.io/badge/DiamondMOD-v1.0.1.00_(.dmod)-FFFFFF?style=flat-square&labelColor=141414)](#modding-with-dmod)
[![License](https://img.shields.io/badge/License-Proprietary_%2B_Upstream_MIT-FFFFFF?style=flat-square&labelColor=141414)](#credits--license)

Built by **[GoyDevv](https://github.com/GoyDevv)** at **[LogosForge Studios](https://github.com/LogosForgeStudios)**

</div>

---

## Overview

**Diamond Launcher** is a native Android Minecraft launcher and client powered by the **Horizon** Rust + Vulkan rendering engine and a sandboxed WebAssembly (`.dmod`) modding runtime. Designed with a sharp, pitch-black monochrome interface inspired by the Main, Material You dynamic theming, and a custom HSV color wheel, it delivers smooth multiplayer networking, full touch & hardware keyboard/mouse support, and automatic OTA updates from GitHub Releases.

---

## Key Features

- **Native Rust + Vulkan Engine (Horizon):** Built in Rust with `wgpu-hal` / Vulkan and `mimalloc` for Arm Mali and Qualcomm Adreno mobile GPUs, featuring fast chunk streaming, `TCP_QUICKACK` multiplayer networking, and zero-copy JNI surfaces.
- **Sandboxed WebAssembly Modding (`.dmod`):** Powered by `wasmi` (`diamond-dmod-core`) with declarative `dmod.json` settings that sync seamlessly between Launcher Settings and the in-game Mods menu, plus one-tap **Outdated Mod Migration**.
- **Precision Touch Controls & Visual Main:** Full drag-and-drop button and joystick layout editor, custom opacity and sizing, IME-aware overlay clipping so the Android keyboard always sits cleanly above controls, and full touch keyboard input (backspace, autocorrect, and spacebar cursor swipe).
- **In-Game Virtual Mouse & Hardware KBM Pointer Capture:** Sleek customizable virtual cursor (`Diamond Arrow`, `Classic Arrow`, `Dot Ring`, `Pixel Crosshair`, `MC Cross`, or `Custom PNG`) constrained strictly inside the game viewport with adjustable size, speed, opacity, and color. Connected USB/Bluetooth keyboards and mice send inputs directly to the game with Android Pointer Capture hardlocked to the center, smoothly driving the virtual cursor in menus.
- **Customizable Themes:** Main pure monochrome default, Material You dynamic colors (Android 12+), and an interactive HSV Color Wheel with persistent saving across every screen.
- **Built-in OTA Updater:** Automatic GitHub Releases check with CPU ABI matching (`arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86`, `universal`) and `SHA256SUMS.txt` integrity verification.

---

## Getting Started Guide

### 1. Download & Install
1. Go to the **[Releases](https://github.com/LogosForgeStudios/Diamond-Launcher/releases)** page.
2. Download the APK matching your device (`arm64-v8a` for almost all modern Android phones and tablets, or `universal` if unsure).
3. Install the APK and grant storage permissions when prompted.

### 2. First Launch & Setup
1. Open **Diamond Launcher** and select your profile/account in **Settings**.
2. Visit **Settings → Controls** to customize your touch layout in the **Main** or tune your **Virtual Mouse** style, size, speed, opacity, and color.
3. Visit **Settings → Appearance** to switch between **Main** (default monochrome), **Material You**, or **Custom** (interactive HSV color wheel).
4. Tap **Play** to launch into Singleplayer or Multiplayer.

### 3. Hardware Keyboard & Mouse
- Connect any USB-C or Bluetooth keyboard and mouse.
- During 3D gameplay, the system pointer is hardlocked in the center via Android Pointer Capture and sends raw relative camera movement directly to the engine.
- When opening menus, chat, or your inventory, the hardware mouse remains hardlocked and drives the customizable in-game virtual cursor smoothly inside the game viewport.

---

## Modding with `.dmod`

Diamond Launcher runs sandboxed WebAssembly mods packaged as `.dmod` ZIP archives containing `dmod.json` and `mod.wasm`.

1. Open the **Manage → Mods** tab and tap **Import .dmod**.
2. If a community mod targets an older API version, Diamond Launcher will prompt you with an **Outdated Mod Version** warning and a one-tap **Migrate Mod** button (automatically saving a `.bak` backup before updating `dmod.json`).
3. Mods with a `"settings"` array in `dmod.json` automatically appear in both **Manage → Mods → Settings** and the **in-game Mods → Settings** menu.

---

## Building from Source

```bash
# 1. Build native Rust JNI library (requires Android NDK + cargo-ndk)
cd horizon-backend
cargo ndk -t arm64-v8a -P 26 -o ../app/src/main/jniLibs build --release -p horizon-android-jni

# 2. Assemble release APK (requires JDK 21 + Android SDK)
cd ..
./gradlew assembleRelease -PenableAbiSplits=true
```

---

## Credits & License

- **GoyDevv (LogosForge Studios)** — Creator & Lead Developer
- **Horizon Engine** — Native Rust + Vulkan Minecraft runtime
- **Open-Source Community** — Built with MIT / Apache-2.0 open-source Rust crates, Wasmi, Jetpack Compose, Material 3, and community `.dmod` authors.

## Compliance, Security & Transparency Roadmap (`v1.0.0.200`+)

We are actively resolving every legal, licensing, and security audit item in the open. Below is our live progress tracker:

### Completed (`v1.0.0.000`)
- [x] **Keystore & Secrets Hygiene**: Removed all signing keystores from the repository and wiped legacy git history; release signing runs strictly via encrypted GitHub Actions Secrets (`KEYSTORE_BASE64`).
- [x] **Mandatory Mojang Non-Affiliation Disclaimer**: Added prominently to `README.md`, release notes, and repository documentation.
- [x] **CI Least-Privilege & Artifact-Only Commits**: Regular commits build & sign into GitHub Actions Artifacts only (no auto-tagging), with `contents: read` on build jobs and `contents: write` restricted strictly to tagged releases.
- [x] **Android Backup Exclusions**: Excluded `accounts.json`, `launcher_profiles.json`, `sessions/`, and `horizon_diamond_prefs.xml` from Android Auto Backup and device transfer.
- [x] **Community & Policy Files**: Added `SECURITY.md`, `PRIVACY.md`, `CODE_OF_CONDUCT.md`, and `.github/FUNDING.yml` (voluntary GitHub Sponsors only—zero paywalled APKs or in-game perks).

### Completed (`v1.0.0.100`)
- [x] **Android Keystore Token Encryption (`SecretTokenStore`)**: Microsoft refresh tokens and Minecraft access tokens are now sealed with AES-256-GCM in Android Keystore inside private internal storage (`diamond_secure_tokens.enc`), automatically migrated and scrubbed from `accounts.json`, and no longer written to `launcher_profiles.json`.
- [x] **In-App Mojang Disclaimer & Brand Asset Cleanup**: Removed Mojang's `img_grass_block.png` texture, updated the hero card to Diamond Launcher branding, and added the mandatory Mojang non-affiliation disclaimer and accurate proprietary + open-source license notice to `Settings → About`.
- [x] **Proprietary Crate License Overrides**: Overrode `license-file` on `diamond-dmod-core` and `horizon-android-jni` to reference the root proprietary `LICENSE` rather than inheriting upstream MIT.

### Completed (`v1.0.0.200`)
- [x] **Microsoft Auth Reliability & Entra AppID Readiness**: Wired `BuildConfig.MICROSOFT_CLIENT_ID` behind the `MICROSOFT_AZURE_APP_APPROVED` opt-in flag (using the working Live OAuth flow until Mojang completes `aka.ms/mce-reviewappid` allowlisting so `login_with_xbox` never 403s), with process-wide synchronized `SecretTokenStore` caching and automatic Live-to-Azure refresh fallback.
- [x] **DiamondHUB Download Verification**: Enforced HTTPS-only download and redirect validation, streaming SHA-256 verification (when provided), and mandatory `DmodValidator.validateArchive()` checks before installing `.dmod` files in `DiamondHubClient.kt`.
- [x] **Font & Third-Party Notice Sync**: Renamed `google_sans_*.ttf` font resources to `plus_jakarta_sans_*.ttf` in `res/font` and `Type.kt`, and added an interactive in-app `THIRD_PARTY_NOTICES.txt` reader dialog in `Settings -> About`.
- [x] **16 KB Native Page Alignment & `targetSdk = 36`**: Bumped `targetSdk` to 36 (`versionCode = 103`, `versionName = "1.0.0.200"`), enabled `-Wl,-z,max-page-size=16384` for both `libhorizon_android_jni.so` and `libmc264_android.so`, and rebuilt `mc264-android` with NDK r28c in CI.

### Next Milestone (`v1.0.0.300`)
- [ ] **On-Device Resource Generation Without Desktop JDK**: Replacing pre-packaged `horizon-resources.zip` exporter tables with pure on-device generation from the user's licensed Minecraft JAR (without requiring a desktop JDK 25 runtime).
- [ ] **External Legal & DiamondHUB Governance Filings**: U.S. Copyright Office DMCA § 512(c)(2) Designated Agent filing and DiamondHUB web Terms of Service / DMCA / EU DSA Art. 16 / COPPA 13+ policy pages.


## Community & Support

- **Discord Server:** https://discord.gg/WpWHUzXDsR
- **Website:** https://logosforgestudios.github.io/Diamond-Launcher/
- **DiamondHUB:** https://diamondhub-7lg.pages.dev
