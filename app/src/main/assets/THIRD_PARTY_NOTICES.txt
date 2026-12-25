# Third-Party Open-Source Notices

**Diamond Launcher** — Copyright © 2026 **LogosForge Studios**. All rights reserved.

Diamond Launcher uses a combined licensing model: all original code, UI/UX, Android/Kotlin sources, JNI/NDK bridges, DiamondMOD API (`diamond-api`), `mc264-engine`, shaders, modifications, and additions authored by LogosForge Studios are proprietary software (see `LICENSE`), while the unmodified upstream open-source components listed below remain governed by their respective licenses. LogosForge Studios gratefully acknowledges all upstream authors and contributors.

> **NON-AFFILIATION NOTICE:** NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.

---

## Summary of Third-Party Components

| Component | Version | License | Upstream Source |
|---|---|---|---|
| `horizon-backend` (upstream base) | 0.1.0 / 0.2.0 | MIT | Horizon Project |
| `symphonia` (`symphonia`, `symphonia-codec-vorbis`, `symphonia-core`, `symphonia-format-ogg`, `symphonia-metadata`, `symphonia-utils-xiph`) | 0.5.5 | MPL-2.0 | https://github.com/pdeljanov/Symphonia |
| `wgpu` / `wgpu-hal` / `naga` | 30.0.1 | MIT OR Apache-2.0 | https://github.com/gfx-rs/wgpu |
| `mimalloc` / `libmimalloc-sys` | 0.1.52 / 0.1.49 | MIT | https://github.com/microsoft/mimalloc |
| `wasmi` (`wasmi`, `wasmi_collections`, `wasmi_core`, `wasmi_ir`) | 0.40.0 | MIT OR Apache-2.0 | https://github.com/wasmi-labs/wasmi |
| AMD FidelityFX SDK (FSR 3.1 WGSL shader ports) | 1.1.4 | MIT | https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK |
| Catnip / Ponder (`FluidRenderHelper` tiling/UV rules) | 1.0.82 | MIT | Create / Ponder (`net.createmod.ponder`) |
| CIT Resewn / CIT Resewn Continuation (condition semantics) | `b792f9a` | MIT | https://github.com/SHsuperCM/CITResewn |
| FusionExamples (tile layout tables) | `8c9c56e` | MIT | https://github.com/SuperMartijn642/FusionExamples |
| Pixelify Sans Font | — | SIL OFL-1.1 | https://github.com/eifetx/Pixelify-Sans |
| Pixelarticons | — | MIT | https://github.com/halfmage/pixelarticons |
| Hugeicons (`@hugeicons/core-free-icons`) | 4.4.0 | MIT | https://github.com/hugeicons/hugeicons |
| Simple Icons (Discord glyph) | 13.21.0 | CC0 1.0 | https://github.com/simple-icons/simple-icons |
| Quilt Loader Artwork | — | CC0 1.0 | https://quiltmc.org/ |
| NeoForged Artwork (by Ridanisaurus) | — | CC BY 4.0 | https://neoforged.net/ |
| `JOML` (Java OpenGL Math Library) | — | MIT | https://github.com/JOML-CI/JOML |
| AndroidX / Jetpack Compose / Material 3 | BOM 2026.09.00 / M3 1.5.0 | Apache-2.0 | https://developer.android.com/jetpack/androidx |

---

## Component Attributions & License Notices

### 1. horizon-backend (Upstream Base)
- **License:** MIT License (preserved in `horizon-backend/LICENSE`)
- **Copyright:** Copyright (c) 2026 Ludovic Marie and the Horizon contributors
- **Scope:** Unmodified upstream Horizon files remain licensed under the MIT License (full text below). All modifications, extensions, and additions authored by LogosForge Studios are proprietary under the root `LICENSE`.

### 2. Symphonia (0.5.5)
- **Crates Included:** `symphonia` 0.5.5, `symphonia-codec-vorbis` 0.5.5, `symphonia-core` 0.5.5, `symphonia-format-ogg` 0.5.5, `symphonia-metadata` 0.5.5, `symphonia-utils-xiph` 0.5.5
- **License:** Mozilla Public License, Version 2.0 (MPL-2.0)
- **Copyright:** Copyright (c) The Project Symphonia Developers
- **MPL-2.0 §3.2 Source Code Availability Notice:** This software incorporates unmodified compiled forms of the Symphonia 0.5.5 crates covered by the Mozilla Public License, Version 2.0. Pursuant to Section 3.2 of the MPL-2.0, the Source Code Form is publicly available at **https://github.com/pdeljanov/Symphonia**. You may obtain a copy of the MPL-2.0 at https://mozilla.org/MPL/2.0/. Under the MPL-2.0, the larger work (Diamond Launcher) is distributed under LogosForge Studios' proprietary license terms while the MPL-2.0 covered files remain governed by the MPL-2.0.

### 3. wgpu, wgpu-hal, and naga (30.0.1)
- **License:** Dual-licensed under MIT License OR Apache License, Version 2.0
- **Copyright:** Copyright (c) The wgpu-rs and gfx-rs Developers
- **Upstream:** https://github.com/gfx-rs/wgpu (includes vendored fixes in `horizon-backend/third_party/{wgpu-hal,naga}`)

### 4. mimalloc / libmimalloc-sys (0.1.52 / 0.1.49)
- **License:** MIT License
- **Copyright:** Copyright (c) 2018-2026 Microsoft Corporation, Daan Leijen, Octavian Oncescu, and the `mimalloc_rust` contributors
- **Upstream:** https://github.com/microsoft/mimalloc and https://github.com/purpleprotocol/mimalloc_rust

### 5. wasmi (0.40.0)
- **License:** Dual-licensed under MIT License OR Apache License, Version 2.0
- **Copyright:** Copyright (c) The Wasmi Contributors
- **Upstream:** https://github.com/wasmi-labs/wasmi

### 6. AMD FidelityFX SDK (FSR 3.1 Frame Generation)
- **Files:** `horizon-backend/crates/horizon-client-render/src/gfx/frame_gen/{optical_flow.wgsl,interpolation.wgsl,optical_flow.rs,interpolation.rs}`
- **License:** MIT License
- **Copyright:** Copyright (c) 2024 Advanced Micro Devices, Inc.
- **Trademark:** AMD and FidelityFX are trademarks of Advanced Micro Devices, Inc. Diamond Launcher is not affiliated with or endorsed by AMD.

### 7. Catnip / Ponder (1.0.82)
- **Files:** `horizon-backend/crates/horizon-client-render/src/fluid_render.rs`
- **License:** MIT License
- **Copyright:** Copyright (c) 2022 The Create Team

### 8. CIT Resewn & FusionExamples
- **CIT Resewn:** Condition semantics in `crates/horizon-optifine/src/cit.rs` and `crates/horizon-client-render/src/cit.rs` — Copyright (c) 2021 SHsuperCM, MIT License.
- **FusionExamples:** Connected texture tile tables in `crates/horizon-optifine/src/fusion/layout.rs` — Copyright (c) 2024 Martijn van den Brand, MIT License.

### 9. Fonts, Icons & Trademarks
- **Pixelify Sans:** Copyright (c) The Pixelify Sans Project Authors — SIL Open Font License 1.1 (`crates/horizon-theme/fonts/OFL-PixelifySans.txt`).
- **Pixelarticons:** Copyright (c) Gerrit Halfmann — MIT License.
- **Hugeicons (`@hugeicons/core-free-icons` 4.4.0):** MIT License.
- **Simple Icons (13.21.0):** CC0 1.0 (Discord glyph is Discord's trademark).
- **Mod Loader Marks:** Fabric, Quilt (CC0 1.0), NeoForged (CC BY 4.0, artwork by Ridanisaurus), and Minecraft Forge logos belong to their respective projects; use does not imply endorsement.
- **Microsoft Sign-In Mark:** Microsoft and its four-square logo are trademarks of the Microsoft group of companies; Diamond Launcher is not endorsed by or affiliated with Microsoft.

### 10. JOML & AndroidX / Jetpack Compose / Material 3
- **JOML:** Copyright (c) 2015-2026 JOML Contributors — MIT License.
- **AndroidX, Jetpack Compose & Material 3:** Copyright (c) The Android Open Source Project (Google LLC) — Apache License, Version 2.0.

---

## Standard License Texts

### MIT License

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

---

### Apache License, Version 2.0

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.

---

### Mozilla Public License, Version 2.0 (MPL-2.0)

This Source Code Form is subject to the terms of the Mozilla Public
License, v. 2.0. If a copy of the MPL was not distributed with this
file, You can obtain one at https://mozilla.org/MPL/2.0/.

For Symphonia 0.5.5 covered components, the complete Source Code Form is
available from https://github.com/pdeljanov/Symphonia in accordance with
MPL-2.0 Section 3.2.
