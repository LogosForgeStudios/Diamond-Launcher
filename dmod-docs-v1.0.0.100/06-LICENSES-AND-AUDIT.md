# License & Origin Audit (v1.0.100)

## First-Party Ownership
- All Diamond Launcher and `diamond-dmod-core` code is original software owned by **LogosForgeStudios**.
- Zero GPL, LGPL, AGPL, PolyForm Shield, or source-restricted code, assets, or mod names are included in Diamond Launcher or `diamond-dmod-core`.

## Dependency Graph Audit (`horizon-backend/Cargo.lock`)
- **Total crates audited:** 583
- **GPL-only / LGPL-only / AGPL / PolyForm Shield / SSPL crates:** **0**
- **Dual-licensed `r-efi` (`MIT OR Apache-2.0 OR LGPL-2.1-or-later`):** consumed under `MIT OR Apache-2.0`.
- **MPL-2.0 crates:** 6 (disclosed in `horizon-backend/THIRD_PARTY_NOTICES.md` and `app/src/main/assets/THIRD_PARTY_NOTICES.txt`).
- **BSL-1.0 crates:** 3 (`clipboard-win`, `error-code`, `xxhash-rust` — permissive Boost Software License 1.0).

## Android Gradle Dependencies
- AndroidX Core/Lifecycle/Activity/Compose/Material3 (`Apache-2.0`)
- JUnit 4 (`EPL-1.0`, test-only)
