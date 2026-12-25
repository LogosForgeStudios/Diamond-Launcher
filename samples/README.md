# Diamond `.dmod` Sample Mods

This directory contains four validated `.dmod` WebAssembly mods ready for installation in Diamond Launcher or inspection with `tools/diamond-mod-cli.py`.

## Included Samples (`samples/dmods/`)

| File | Mod ID | Name | Version | Highlights |
| --- | --- | --- | --- | --- |
| `appleskin.dmod` | `appleskin` | AppleSkin | `3.0.10` | Pre-food exhaustion underlay, vanilla HUD shake, multi-row/hardcore hearts, FoodHelper regen & golden apple effects, rotten HUD/tooltip icons, F3 debug stats, and 8 ModConfig toggles. |
| `mouse-tweaks.dmod` | `mouse_tweaks` | Mouse Tweaks | `2.31` | RMB/LMB/Wheel inventory tweaks, search order & scroll direction options, and 8 official settings toggles. |
| `horror-optimizer.dmod` | `horror_optimizer` | True Horror VHS | `3.1.0` | Non-repeating VHS handheld shake & walk bob, crimson-ashen sky, footstep audio, barrel fisheye post-shader, and UI curve toggle. |
| `chisels-and-bits.dmod` | `chiselsandbits` | Chisels & Bits | `26.3-v6` | `16x16x16` sub-voxel carving & greedy meshing, 63-slot Bit Bag custom container menu (`B`), Chisel Modes (`R`), custom blocks/items/block entities with disk persistence, and bundled textures/models. |

## Validating & Inspecting

Run from the repository root:

```bash
python3 tools/diamond-mod-cli.py validate samples/dmods/*.dmod
python3 tools/diamond-mod-cli.py inspect samples/dmods/chisels-and-bits.dmod
```
