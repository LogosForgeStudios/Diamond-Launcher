# AGENT_RULES.md — Diamond Launcher: Minecraft 26.4 From Scratch in Rust

## 1. Mission
Implement Minecraft: Java Edition **26.4 ("The Deep Freeze", released December 8, 2026)** natively in Rust, from scratch, inside `mc264-engine/`.
- **No JVM or Java** in the product.
- **Independent from Horizon**: Do NOT relabel, patch, or copy `horizon-backend` (26.3) and call it 26.4. Study Horizon and 26.3 to understand mechanics, but `mc264-engine/` must have **zero dependency** on any `horizon-*` crate.
- **Keep 26.3 working**: Do not break `horizon-backend`, `dmod`, the mod loader, or existing supported versions.
- **Target Version**: Target `26.4` (protocol `778`, RP `104.0`, DP `129.0`). Note that `26.4.1-rc-1` exists as a snapshot/RC, while `26.4` is the latest release.

## 2. Version Isolation (Critical)
- Each version has its own assets, registries, data formats, protocol, rendering rules, and behaviour, taken strictly from its own official Mojang jar.
- Only truly version-independent engine code may be shared, behind clear interfaces.
- **Never fall back** to another version's textures, models, or data.
- Audit and eliminate every place 26.x leaked into `1.8.9`, and add automated regression tests that prevent leaks from recurring.

## 3. Operating Loop & Living Docs
- Loop continuously: **study → plan → implement → build → test against 26.4 behaviour → review → log → next**.
- Maintain and update these five repository files continuously on the feature branch:
  - `AGENT_RULES.md` (these rules, also stored in persistent memory)
  - `PROGRESS.md` (current milestone, verified status, exact next step)
  - `PARITY_26.4.md` (every 26.4 system & feature from the official jar, with status: `NOT_STARTED` / `IN_PROGRESS` / `UNVERIFIED` / `TESTED`)
  - `BUGS.md` (open & fixed bugs, root causes, regression tests)
  - `DECISIONS.md` (architecture decisions, crate license audit, hardware budgets)
- Reread these files at every session start and whenever context grows long.

## 4. Build Order
1. `PARITY_26.4.md`: every system and feature listed from the 26.4 jar, each with status
2. Asset and data loading
3. Registries, blocks, items
4. Window, rendering, textures, models
5. World, chunks, lighting, generation
6. Player, physics, controls
7. Entities, AI, combat
8. Inventory, crafting, menus, sound, saving
9. All 26.4 new content
10. Multiplayer

Get something that launches early, then grow it. Every milestone must build and run.

## 5. Quality, Performance & Legal Rules
- **No stubs, placeholders, fake features, or hardcoded hacks.** A feature is `DONE` only when it works and is tested.
- **Honest verification**: Mark every item `TESTED` or `UNVERIFIED`. Never claim a test that was not actually run. Never say "26.4 is ported" while `PARITY_26.4.md` has unfinished items.
- **Target Hardware**: MediaTek Helio G85 / Arm Mali-G52 MC2, 6 GB RAM — design for TBDR tile efficiency, low draw calls, zero-alloc hot loops, bounded memory, and smooth frame pacing from day one.
- **Git Discipline**: Repo stays PRIVATE. Work on branch `feat/mc-26-4-native-rust`, small commits, **never force-push**.
- **Licensing (Closed Source)**: **NO GPL / AGPL crates or code.** Audit the license of every crate added to `mc264-engine/Cargo.toml` (MIT / Apache-2.0 / BSD-2-Clause / BSD-3-Clause / ISC / Zlib / MPL-2.0 only) and log in `DECISIONS.md`.
- **Mojang IP Compliance**: Never commit or ship Mojang code or assets. Never translate Mojang Java code line by line. Use unobfuscated names only to understand behaviour and data formats. Download assets only from official Mojang sources on the user's device.
- **Android Kotlin Code Rules**: Zero `//` or `/* */` comments, zero `TODO()`, zero placeholders/stubs in Kotlin files.
