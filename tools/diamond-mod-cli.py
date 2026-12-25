#!/usr/bin/env python3
"""
Diamond Mod CLI (diamond-mod-cli.py)
Developer CLI for scaffolding, validating, packing, and inspecting `.dmod`
WebAssembly mods targeting Diamond Launcher / Horizon Engine (DiamondAPI v7).
"""

import argparse
import json
import os
import re
import shutil
import sys
import zipfile
from pathlib import Path
from typing import Dict, List, Optional, Set, Tuple

CURRENT_API_VERSION_STR = "1.0.100"
CURRENT_API_VERSION = CURRENT_API_VERSION_STR
MAX_WASM_BYTES = 16 * 1024 * 1024
VALID_ENVIRONMENTS = {"*", "client", "server"}

KNOWN_HOST_FUNCTIONS: Set[str] = {
    "add_camera_shake", "add_debug_line", "add_item_to_creative_tab", "add_player_velocity",
    "are_slots_compatible", "attachment_get", "attachment_set", "chat_local",
    "check_permission", "clear_block_collision_boxes", "clear_post_shader", "clear_sky_color",
    "clear_subvoxel_grid", "close_custom_menu", "config_get_str", "config_set_str",
    "container_click", "container_put_one", "container_quick_move", "container_sort",
    "draw_world_box", "draw_world_cuboid", "draw_world_line", "draw_world_model",
    "draw_world_text", "get_api_capabilities_mask", "get_api_version", "get_biome_name",
    "get_block_at", "get_block_collision_box_count", "get_block_entity_data", "get_block_id",
    "get_block_light_level", "get_camera_pos", "get_camera_rot", "get_carried_item_count",
    "get_carried_item_id", "get_carried_item_name", "get_carried_max_stack", "get_container_slot_count",
    "get_cursor_x", "get_cursor_y", "get_custom_block_count", "get_custom_item_count",
    "get_custom_menu_slot", "get_custom_metadata", "get_day_count", "get_difficulty",
    "get_dimension", "get_fps", "get_frame_time_ms", "get_gui_ticks",
    "get_held_food_info", "get_highest_block_y", "get_hovered_slot", "get_keybind",
    "get_light_level", "get_loaded_mod_count", "get_mod_version", "get_moon_phase",
    "get_mouse_delta", "get_nearby_entity_count", "get_nearest_entity", "get_open_container_type",
    "get_player_absorption", "get_player_air", "get_player_armor", "get_player_exhaustion",
    "get_player_flags", "get_player_gamemode", "get_player_health", "get_player_health_f32",
    "get_player_hunger", "get_player_max_health", "get_player_pos", "get_player_rot",
    "get_player_saturation", "get_player_status_mask", "get_player_vel", "get_player_xp_level",
    "get_player_xp_progress", "get_screen_id", "get_selected_slot", "get_server_address",
    "get_sky_light_level", "get_slot_component_json", "get_slot_durability", "get_slot_enchantment_count",
    "get_slot_food_info", "get_slot_id_at_index", "get_slot_item_count", "get_slot_item_id",
    "get_slot_item_name", "get_slot_max_durability", "get_slot_max_stack", "get_subvoxel_bit",
    "get_subvoxel_grid", "get_subvoxel_hit_info", "get_subvoxel_mesh_quad_count", "get_targeted_block_face",
    "get_targeted_block_id", "get_targeted_block_name", "get_targeted_block_x", "get_targeted_block_y",
    "get_targeted_block_z", "get_targeted_entity_health", "get_targeted_entity_id", "get_targeted_entity_name",
    "get_tick_count", "get_time_ms", "get_window_size", "get_world_time",
    "hook_claim", "hook_collect_str", "hook_get_f32", "hook_get_i32",
    "hook_get_tristate", "hook_set_f32", "hook_set_i32", "hook_set_tristate",
    "hud_circle", "hud_line", "hud_pop_scissor", "hud_push_scissor",
    "hud_rect", "hud_register_layer", "hud_sprite", "hud_text",
    "hud_text_scaled", "hud_texture", "is_alt_down", "is_burning",
    "is_chunk_loaded", "is_ctrl_down", "is_custom_menu_open", "is_event_cancelled",
    "is_gliding", "is_hardcore", "is_in_world", "is_key_down",
    "is_mod_loaded", "is_mounted_with_health", "is_mouse_button_down", "is_multiplayer",
    "is_payload_channel_registered", "is_player_in_water", "is_player_on_ground", "is_player_sneaking",
    "is_player_sprinting", "is_raining", "is_shift_down", "is_slot_crafting_output",
    "is_slot_player_inventory", "is_sneaking", "is_sprinting", "is_swimming",
    "is_thundering", "kv_get", "kv_set", "list_block_entities_in_chunk",
    "log", "log_level", "open_custom_menu", "play_sound",
    "play_sound_local", "play_world_sound", "query_tag_contains", "raycast_block",
    "raycast_subvoxel_at_cursor", "read_resource_asset", "rebuild_subvoxel_mesh", "register_attachment_type",
    "register_biome_modifier", "register_block_color_provider", "register_block_entity_type", "register_capability_provider",
    "register_client_command", "register_command_schema", "register_config_entry", "register_creative_tab",
    "register_custom_block", "register_custom_entity", "register_custom_fluid", "register_custom_item",
    "register_custom_registry", "register_data_component_type", "register_data_map_json", "register_data_pack_json",
    "register_event_handler", "register_event_handler_ex", "register_event_listener", "register_fluid_interaction",
    "register_item_color_provider", "register_keybind", "register_keybind_ex", "register_loot_modifier",
    "register_loot_table_json", "register_menu_type", "register_particle_type", "register_payload_channel",
    "register_post_shader", "register_recipe_json", "register_resource_asset", "register_setting_button",
    "register_sound_event", "register_status_effect", "register_tag_json", "registry_get",
    "registry_put", "reload_dynamic_registries", "remove_block_entity_data", "reset_sky_color",
    "save_block_entities_to_disk", "scoped_attachment_get", "scoped_attachment_set", "screen_add_button",
    "send_chat", "send_custom_payload", "send_imc_message", "send_payload_near",
    "send_payload_to_all", "send_payload_to_player", "send_payload_tracking_chunk", "set_block_at",
    "set_block_collision_boxes", "set_block_entity_data", "set_builtin_shader", "set_camera_pos_offset",
    "set_camera_pose", "set_camera_pose_full", "set_container_input_policy", "set_culling_flags",
    "set_custom_menu_slot", "set_custom_menu_title", "set_dynamic_shadows", "set_entity_post_effect",
    "set_event_cancelled", "set_fire_spread_blocked", "set_fluid_flow_blocked", "set_fog_color",
    "set_fog_density", "set_fov_scale", "set_fps_limit", "set_fullbright",
    "set_gamma", "set_grayscale", "set_keybind", "set_motion_blur",
    "set_mouse_tweaks_config", "set_particle_density", "set_player_angles", "set_post_affect_ui",
    "set_post_shader_enabled", "set_post_shader_param", "set_post_shader_strength", "set_render_distance",
    "set_resolution_scale", "set_saturation", "set_selected_slot", "set_sky_color",
    "set_slot_component_json", "set_subvoxel_bit", "set_subvoxel_grid", "set_text_input_focus",
    "set_transient_block", "set_vhs_fisheye", "set_vignette", "set_vignette_intensity",
    "set_window_aspect", "show_actionbar", "spawn_entity", "spawn_particle",
    "stop_all_sounds", "submit_world_quads", "swing_arm", "tooltip_add_line",
    "transfer_abort_tx", "transfer_begin_tx", "transfer_commit_tx", "transfer_move_resource",
    "transfer_set_pool", "update_setting_button",
}


def is_safe_relative_entry_path(path: str) -> bool:
    trimmed = path.strip()
    return (
        bool(trimmed)
        and not trimmed.startswith("/")
        and not trimmed.startswith("\\")
        and ".." not in trimmed
        and ":" not in trimmed
    )


def _read_uleb128(data: bytes, pos: int) -> Tuple[int, int]:
    result = 0
    shift = 0
    while pos < len(data):
        b = data[pos]
        pos += 1
        result |= (b & 0x7F) << shift
        if (b & 0x80) == 0:
            break
        shift += 7
        if shift > 35:
            break
    return result, pos


def _read_str(data: bytes, pos: int) -> Tuple[str, int]:
    length, pos = _read_uleb128(data, pos)
    if length < 0 or length > len(data) - pos:
        return "", len(data)
    s = data[pos : pos + length].decode("utf-8", errors="replace")
    return s, pos + length


def inspect_wasm_binary(wasm_bytes: bytes) -> Dict[str, object]:
    errors: List[str] = []
    warnings: List[str] = []
    exported_hooks: List[str] = []
    imported_host_fns: List[str] = []
    has_memory_export = False

    if len(wasm_bytes) < 8:
        errors.append(f"WASM binary is too small ({len(wasm_bytes)} bytes).")
        return {
            "errors": errors,
            "warnings": warnings,
            "exported_hooks": exported_hooks,
            "imported_host_fns": imported_host_fns,
            "has_memory_export": has_memory_export,
        }

    if len(wasm_bytes) > MAX_WASM_BYTES:
        errors.append(f"WASM binary exceeds 16 MiB limit ({len(wasm_bytes)} bytes).")

    if wasm_bytes[0:4] != b"\x00asm":
        errors.append("Entry file is not a valid WebAssembly module (bad magic header).")
        return {
            "errors": errors,
            "warnings": warnings,
            "exported_hooks": exported_hooks,
            "imported_host_fns": imported_host_fns,
            "has_memory_export": has_memory_export,
        }

    if wasm_bytes[4:8] != b"\x01\x00\x00\x00":
        errors.append("Unsupported WebAssembly binary version (expected v1).")
        return {
            "errors": errors,
            "warnings": warnings,
            "exported_hooks": exported_hooks,
            "imported_host_fns": imported_host_fns,
            "has_memory_export": has_memory_export,
        }

    pos = 8
    while pos < len(wasm_bytes):
        sec_id = wasm_bytes[pos]
        pos += 1
        sec_len, pos = _read_uleb128(wasm_bytes, pos)
        if sec_len < 0 or sec_len > len(wasm_bytes) - pos:
            errors.append(f"Corrupt WASM section #{sec_id} (length {sec_len} exceeds file size).")
            break
        sec_end = pos + sec_len

        if sec_id == 2:  # Import section
            count, pos = _read_uleb128(wasm_bytes, pos)
            for _ in range(count):
                if pos >= sec_end:
                    break
                mod_name, pos = _read_str(wasm_bytes, pos)
                field_name, pos = _read_str(wasm_bytes, pos)
                if pos >= sec_end:
                    break
                kind = wasm_bytes[pos]
                pos += 1
                if kind == 0:  # Function
                    _, pos = _read_uleb128(wasm_bytes, pos)
                    imported_host_fns.append(f"{mod_name}.{field_name}")
                    if mod_name in ("env", "diamond"):
                        if field_name not in KNOWN_HOST_FUNCTIONS:
                            errors.append(f"Unknown DiamondAPI host import: {mod_name}.{field_name}")
                    else:
                        warnings.append(f"Non-standard import module '{mod_name}.{field_name}' (will be stubbed).")
                elif kind == 1:  # Table
                    if pos < sec_end:
                        pos += 1
                    flags, pos = _read_uleb128(wasm_bytes, pos)
                    _, pos = _read_uleb128(wasm_bytes, pos)
                    if (flags & 1) != 0:
                        _, pos = _read_uleb128(wasm_bytes, pos)
                elif kind == 2:  # Memory
                    flags, pos = _read_uleb128(wasm_bytes, pos)
                    _, pos = _read_uleb128(wasm_bytes, pos)
                    if (flags & 1) != 0:
                        _, pos = _read_uleb128(wasm_bytes, pos)
                elif kind == 3:  # Global
                    if pos + 2 <= sec_end:
                        pos += 2
                elif kind == 4:  # Tag
                    if pos < sec_end:
                        pos += 1
                    _, pos = _read_uleb128(wasm_bytes, pos)
                else:
                    break

        elif sec_id == 7:  # Export section
            count, pos = _read_uleb128(wasm_bytes, pos)
            for _ in range(count):
                if pos >= sec_end:
                    break
                exp_name, pos = _read_str(wasm_bytes, pos)
                if pos >= sec_end:
                    break
                kind = wasm_bytes[pos]
                pos += 1
                _, pos = _read_uleb128(wasm_bytes, pos)
                if kind == 2 and exp_name == "memory":
                    has_memory_export = True
                elif kind == 0 and exp_name.startswith("dmod_"):
                    exported_hooks.append(exp_name)

        pos = sec_end

    if not has_memory_export:
        warnings.append("WASM module does not export linear 'memory' (string/buffer host calls may fail).")
    if not exported_hooks:
        errors.append("WASM module exports zero dmod_* lifecycle hooks (e.g. dmod_init, dmod_tick, dmod_hud).")

    return {
        "errors": errors,
        "warnings": warnings,
        "exported_hooks": list(dict.fromkeys(exported_hooks)),
        "imported_host_fns": list(dict.fromkeys(imported_host_fns)),
        "has_memory_export": has_memory_export,
    }


def _validate_dep_array(manifest: dict, field_name: str, mod_id: str, errors: List[str]) -> None:
    if field_name not in manifest or manifest[field_name] is None:
        return
    arr = manifest[field_name]
    if not isinstance(arr, list):
        errors.append(f"dmod.json field '{field_name}' must be a JSON array.")
        return
    for i, item in enumerate(arr):
        dep_id = item.strip() if isinstance(item, str) else ""
        if not dep_id:
            errors.append(f"dmod.json field '{field_name}' contains a blank or invalid entry at index {i}.")
        elif mod_id and dep_id == mod_id:
            errors.append(f"dmod.json field '{field_name}' cannot reference its own mod id '{mod_id}' (self-dependency).")


def _validate_dep_map(manifest: dict, field_name: str, mod_id: str, reject_self: bool, errors: List[str]) -> None:
    if field_name not in manifest or manifest[field_name] is None:
        return
    obj = manifest[field_name]
    if not isinstance(obj, dict):
        errors.append(f"dmod.json field '{field_name}' must be a JSON object.")
        return
    for raw_key, value in obj.items():
        key = raw_key.strip() if isinstance(raw_key, str) else ""
        if not key:
            errors.append(f"dmod.json field '{field_name}' contains a blank dependency key.")
            continue
        if reject_self and mod_id and key == mod_id:
            errors.append(f"dmod.json field '{field_name}' cannot reference its own mod id '{mod_id}' (self-dependency).")
        if isinstance(value, str):
            if not value.strip():
                errors.append(f"dmod.json field '{field_name}' entry '{key}' must have a non-blank version range string.")
        elif isinstance(value, list):
            if not value:
                errors.append(f"dmod.json field '{field_name}' entry '{key}' version range array must not be empty.")
            else:
                for i, elem in enumerate(value):
                    if not isinstance(elem, str) or not elem.strip():
                        errors.append(f"dmod.json field '{field_name}' entry '{key}' contains a blank or non-string item at index {i}.")
        else:
            errors.append(f"dmod.json field '{field_name}' entry '{key}' must be a non-blank string or non-empty JSON array of strings.")


def validate_manifest_and_entries(
    manifest: dict,
    has_entry: callable,
    read_entry: callable,
) -> Dict[str, object]:
    errors: List[str] = []
    warnings: List[str] = []
    exported_hooks: List[str] = []
    imported_host_fns: List[str] = []
    wasm_size = 0

    mod_id = str(manifest.get("id") or "").strip()
    mod_name = str(manifest.get("name") or "").strip()
    raw_entry = manifest.get("entry")
    entry_str = str(raw_entry).strip() if raw_entry is not None else "mod.wasm"
    entry_path = entry_str[2:] if entry_str.startswith("./") else entry_str
    raw_icon = str(manifest.get("icon") or "").strip()
    icon_path = raw_icon[2:] if raw_icon.startswith("./") else raw_icon
    api_version = manifest.get("api_version", CURRENT_API_VERSION_STR)

    if not mod_id:
        errors.append("dmod.json is missing required field: id")
    elif not all(c.isalnum() or c in ("_", "-") for c in mod_id):
        warnings.append(f"Mod id '{mod_id}' contains special characters; prefer lowercase a-z, 0-9, _ or -.")

    if not mod_name:
        warnings.append("dmod.json is missing display field: name")

    if isinstance(api_version, bool) or not isinstance(api_version, (int, str)):
        errors.append(f"dmod.json field 'api_version' must be a version string (e.g. '1.0.100') or legacy integer (got {api_version!r}).")
        api_version = CURRENT_API_VERSION_STR
    else:
        api_ver_str = str(api_version).strip().lstrip("vV")
        if api_ver_str.isdigit():
            if int(api_ver_str) < 1 or int(api_ver_str) > 8:
                errors.append(f"Mod requires unsupported legacy DiamondAPI v{api_ver_str}; use '{CURRENT_API_VERSION_STR}'.")
        elif api_ver_str not in (CURRENT_API_VERSION_STR, "1.0.0.100"):
            errors.append(f"Mod requires DiamondAPI {api_ver_str}, but this launcher supports '{CURRENT_API_VERSION_STR}'.")
        api_version = api_ver_str

    if "schema_version" in manifest and manifest["schema_version"] is not None:
        sv = manifest["schema_version"]
        if not isinstance(sv, int) or isinstance(sv, bool) or sv < 1:
            errors.append(f"dmod.json field 'schema_version' must be a positive integer (got {sv!r}).")

    if "environment" in manifest and manifest["environment"] is not None:
        env_val = manifest["environment"]
        env_str = env_val.strip() if isinstance(env_val, str) else ""
        if env_str not in VALID_ENVIRONMENTS:
            errors.append(f"dmod.json field 'environment' must be '*', 'client', or 'server' (got {env_val!r}).")

    _validate_dep_array(manifest, "depends_on", mod_id, errors)
    _validate_dep_array(manifest, "load_after", mod_id, errors)
    _validate_dep_array(manifest, "load_before", mod_id, errors)
    _validate_dep_map(manifest, "depends", mod_id, reject_self=True, errors=errors)
    _validate_dep_map(manifest, "breaks", mod_id, reject_self=True, errors=errors)
    _validate_dep_map(manifest, "recommends", mod_id, reject_self=False, errors=errors)
    _validate_dep_map(manifest, "conflicts", mod_id, reject_self=False, errors=errors)

    if "jars" in manifest and manifest["jars"] is not None:
        jars = manifest["jars"]
        if not isinstance(jars, list):
            errors.append("dmod.json field 'jars' must be a JSON array.")
        else:
            for i, item in enumerate(jars):
                if not isinstance(item, dict):
                    errors.append(f"dmod.json field 'jars' entry at index {i} must be a JSON object.")
                    continue
                raw_file = str(item.get("file") or "").strip()
                jar_path = raw_file[2:] if raw_file.startswith("./") else raw_file
                if not raw_file or not is_safe_relative_entry_path(jar_path):
                    errors.append(f"Unsafe or missing nested jar path '{raw_file}' in dmod.json 'jars' at index {i}.")
                elif not has_entry(jar_path):
                    errors.append(f"Declared nested jar '{jar_path}' in dmod.json 'jars' was not found inside the archive.")

    if raw_icon:
        if not is_safe_relative_entry_path(icon_path):
            errors.append(f"Unsafe icon path '{raw_icon}' declared in dmod.json (path traversal rejected).")
        elif not has_entry(icon_path):
            warnings.append(f"Declared icon '{icon_path}' was not found inside the archive.")

    if not is_safe_relative_entry_path(entry_path):
        errors.append(f"Unsafe WebAssembly entry path '{entry_str}' declared in dmod.json (path traversal rejected).")
    elif not has_entry(entry_path):
        errors.append(f"Missing WebAssembly entry file '{entry_path}' declared in dmod.json.")
    else:
        wasm_bytes = read_entry(entry_path)
        wasm_size = len(wasm_bytes)
        wasm_report = inspect_wasm_binary(wasm_bytes)
        errors.extend(wasm_report["errors"])
        warnings.extend(wasm_report["warnings"])
        exported_hooks = wasm_report["exported_hooks"]
        imported_host_fns = wasm_report["imported_host_fns"]

    status = "ERROR" if errors else ("WARN" if warnings else "OK")
    return {
        "status": status,
        "errors": errors,
        "warnings": warnings,
        "api_version": api_version,
        "exported_hooks": exported_hooks,
        "imported_host_fns": imported_host_fns,
        "wasm_bytes_size": wasm_size,
        "manifest": manifest,
    }


def validate_target(target: Path, wasm_override: Optional[Path] = None) -> Dict[str, object]:
    if target.is_dir():
        manifest_path = target / "dmod.json"
        if not manifest_path.is_file():
            manifest_path = target / "diamond.mod.json"
        if not manifest_path.is_file():
            return {
                "status": "ERROR",
                "errors": [f"Missing dmod.json manifest in directory: {target}"],
                "warnings": [],
                "api_version": 1,
                "exported_hooks": [],
                "imported_host_fns": [],
                "wasm_bytes_size": 0,
            }
        try:
            manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
        except Exception as exc:
            return {
                "status": "ERROR",
                "errors": [f"Invalid JSON syntax in {manifest_path.name}: {exc}"],
                "warnings": [],
                "api_version": 1,
                "exported_hooks": [],
                "imported_host_fns": [],
                "wasm_bytes_size": 0,
            }

        entry_rel = str(manifest.get("entry") or "mod.wasm").strip().lstrip("./")

        def _has(p: str) -> bool:
            if p == entry_rel and wasm_override is not None:
                return wasm_override.is_file()
            return (target / p).is_file()

        def _read(p: str) -> bytes:
            if p == entry_rel and wasm_override is not None:
                return wasm_override.read_bytes()
            return (target / p).read_bytes()

        return validate_manifest_and_entries(manifest, _has, _read)

    if not target.is_file():
        return {
            "status": "ERROR",
            "errors": [f"Mod file does not exist on disk: {target}"],
            "warnings": [],
            "api_version": 1,
            "exported_hooks": [],
            "imported_host_fns": [],
            "wasm_bytes_size": 0,
        }

    if target.stat().st_size < 64:
        return {
            "status": "ERROR",
            "errors": [f"Mod archive is empty or truncated ({target.stat().st_size} bytes)."],
            "warnings": [],
            "api_version": 1,
            "exported_hooks": [],
            "imported_host_fns": [],
            "wasm_bytes_size": 0,
        }

    try:
        with zipfile.ZipFile(target, "r") as zf:
            names = set(zf.namelist())
            manifest_name = "dmod.json" if "dmod.json" in names else ("diamond.mod.json" if "diamond.mod.json" in names else None)
            if manifest_name is None:
                return {
                    "status": "ERROR",
                    "errors": ["Missing dmod.json manifest at archive root."],
                    "warnings": [],
                    "api_version": 1,
                    "exported_hooks": [],
                    "imported_host_fns": [],
                    "wasm_bytes_size": 0,
                }
            try:
                manifest = json.loads(zf.read(manifest_name).decode("utf-8"))
            except Exception as exc:
                return {
                    "status": "ERROR",
                    "errors": [f"Invalid JSON syntax in {manifest_name}: {exc}"],
                    "warnings": [],
                    "api_version": 1,
                    "exported_hooks": [],
                    "imported_host_fns": [],
                    "wasm_bytes_size": 0,
                }

            return validate_manifest_and_entries(
                manifest,
                lambda p: p in names,
                lambda p: zf.read(p),
            )
    except zipfile.BadZipFile as exc:
        return {
            "status": "ERROR",
            "errors": [f"Archive is not a valid ZIP/.dmod package: {exc}"],
            "warnings": [],
            "api_version": 1,
            "exported_hooks": [],
            "imported_host_fns": [],
            "wasm_bytes_size": 0,
        }


def _repo_root() -> Path:
    return Path(__file__).resolve().parent.parent


def cmd_init(args: argparse.Namespace) -> int:
    dest = Path(args.path).resolve()
    if dest.exists() and any(dest.iterdir()) and not args.force:
        print(f"ERROR: Target directory '{dest}' already exists and is not empty (use --force to overwrite).", file=sys.stderr)
        return 1

    template_name = f"diamond-mod-{args.template}"
    template_dir = _repo_root() / "templates" / template_name
    if not template_dir.is_dir():
        print(f"ERROR: Template directory not found: {template_dir}", file=sys.stderr)
        return 1

    dest.mkdir(parents=True, exist_ok=True)
    shutil.copytree(template_dir, dest, dirs_exist_ok=True)

    mod_id = args.id or re.sub(r"[^a-z0-9_-]", "_", dest.name.lower()).strip("_-") or "my_diamond_mod"
    mod_name = args.name or dest.name.replace("-", " ").replace("_", " ").title()
    mod_version = args.version or "1.0.0"

    manifest_path = dest / "dmod.json"
    if manifest_path.is_file():
        manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
        manifest["id"] = mod_id
        manifest["name"] = mod_name
        manifest["version"] = mod_version
        manifest_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")

    cargo_path = dest / "Cargo.toml"
    if cargo_path.is_file():
        cargo_txt = cargo_path.read_text(encoding="utf-8")
        cargo_txt = cargo_txt.replace('name = "diamond-mod-template"', f'name = "{mod_id.replace("_", "-")}"')
        cargo_txt = cargo_txt.replace('version = "0.1.0"', f'version = "{mod_version}"')
        cargo_path.write_text(cargo_txt, encoding="utf-8")

    print(f"Scaffolded {args.template.upper()} mod '{mod_name}' ({mod_id} v{mod_version}) at {dest}")
    return 0


def cmd_validate(args: argparse.Namespace) -> int:
    exit_code = 0
    for raw_target in args.targets:
        target = Path(raw_target)
        report = validate_target(target)
        status = report["status"]
        print(f"[{status}] {target}")
        print(
            f"  API: v{report['api_version']} | WASM: {report['wasm_bytes_size']} bytes | "
            f"Hooks: {len(report['exported_hooks'])} | Host imports: {len(report['imported_host_fns'])}"
        )
        for err in report["errors"]:
            print(f"  ERROR: {err}")
        for warn in report["warnings"]:
            print(f"  WARN:  {warn}")

        if status == "ERROR" or (args.strict and status == "WARN"):
            exit_code = 1
    return exit_code


def _resolve_wasm_for_pack(project_dir: Path, entry_rel: str, explicit_wasm: Optional[str]) -> Optional[Path]:
    if explicit_wasm:
        p = Path(explicit_wasm)
        return p if p.is_file() else None
    direct = project_dir / entry_rel
    if direct.is_file():
        return direct
    release_dir = project_dir / "target" / "wasm32-unknown-unknown" / "release"
    if release_dir.is_dir():
        candidates = sorted(release_dir.glob("*.wasm"))
        if candidates:
            return candidates[0]
    return None


def cmd_pack(args: argparse.Namespace) -> int:
    project_dir = Path(args.project_dir).resolve()
    manifest_path = project_dir / "dmod.json"
    if not manifest_path.is_file():
        print(f"ERROR: Missing dmod.json in {project_dir}", file=sys.stderr)
        return 1

    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    mod_id = str(manifest.get("id") or project_dir.name).strip()
    entry_rel = str(manifest.get("entry") or "mod.wasm").strip().lstrip("./")
    wasm_path = _resolve_wasm_for_pack(project_dir, entry_rel, args.wasm)
    if wasm_path is None:
        print(
            f"ERROR: Could not find compiled WASM binary at '{entry_rel}' or target/wasm32-unknown-unknown/release/*.wasm. "
            "Pass --wasm <path> or build first.",
            file=sys.stderr,
        )
        return 1

    if not args.no_validate:
        report = validate_target(project_dir, wasm_override=wasm_path)
        if report["status"] == "ERROR":
            print(f"ERROR: Validation failed for {project_dir}:", file=sys.stderr)
            for err in report["errors"]:
                print(f"  - {err}", file=sys.stderr)
            return 1

    out_path = Path(args.output).resolve() if args.output else (project_dir / f"{mod_id}.dmod")
    out_path.parent.mkdir(parents=True, exist_ok=True)

    with zipfile.ZipFile(out_path, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
        zf.write(manifest_path, "dmod.json")
        zf.write(wasm_path, entry_rel)

        icon_rel = str(manifest.get("icon") or "").strip().lstrip("./")
        if icon_rel and (project_dir / icon_rel).is_file():
            zf.write(project_dir / icon_rel, icon_rel)

        for folder_name in ("assets", "data"):
            folder = project_dir / folder_name
            if folder.is_dir():
                for file_path in sorted(folder.rglob("*")):
                    if file_path.is_file():
                        zf.write(file_path, file_path.relative_to(project_dir).as_posix())

    print(f"Packed {out_path} ({out_path.stat().st_size} bytes)")
    return 0


def cmd_inspect(args: argparse.Namespace) -> int:
    target = Path(args.archive)
    if not target.is_file():
        print(f"ERROR: File not found: {target}", file=sys.stderr)
        return 1

    report = validate_target(target)
    manifest = report.get("manifest", {})
    with zipfile.ZipFile(target, "r") as zf:
        infos = zf.infolist()

    print(f"Archive:     {target} ({target.stat().st_size} bytes)")
    print(f"Status:      {report['status']}")
    print(f"Mod ID:      {manifest.get('id', '<missing>')}")
    print(f"Name:        {manifest.get('name', '<missing>')}")
    print(f"Version:     {manifest.get('version', '0.0.0')}")
    print(f"Schema:      v{manifest.get('schema_version', 1)}")
    print(f"DiamondAPI:  v{report['api_version']}")
    print(f"Environment: {manifest.get('environment', '*')}")
    print(f"Entrypoint:  {manifest.get('entry', 'mod.wasm')} ({report['wasm_bytes_size']} bytes)")
    print(f"Files ({len(infos)}):")
    for info in infos[:25]:
        print(f"  - {info.filename} ({info.file_size} B)")
    if len(infos) > 25:
        print(f"  ... and {len(infos) - 25} more files")
    print(f"Exported Hooks ({len(report['exported_hooks'])}): {', '.join(report['exported_hooks']) or '(none)'}")
    print(f"Host Imports ({len(report['imported_host_fns'])}): {', '.join(report['imported_host_fns']) or '(none)'}")
    for err in report["errors"]:
        print(f"ERROR: {err}")
    for warn in report["warnings"]:
        print(f"WARN:  {warn}")
    return 0 if report["status"] != "ERROR" else 1


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="diamond-mod-cli",
        description="Scaffold, validate, pack, and inspect .dmod WebAssembly mods (DiamondAPI v7).",
    )
    sub = parser.add_subparsers(dest="command", required=True)

    p_init = sub.add_parser("init", help="Scaffold a new .dmod project from a template.")
    p_init.add_argument("path", help="Destination directory for the new mod project.")
    p_init.add_argument("--template", choices=["rust", "c"], default="rust", help="Template language (default: rust).")
    p_init.add_argument("--id", help="Mod ID (default: derived from directory name).")
    p_init.add_argument("--name", help="Human-readable mod name.")
    p_init.add_argument("--version", default="1.0.0", help="Initial mod version (default: 1.0.0).")
    p_init.add_argument("--force", action="store_true", help="Overwrite existing files if directory is non-empty.")
    p_init.set_defaults(func=cmd_init)

    p_val = sub.add_parser("validate", help="Validate one or more .dmod archives or project directories.")
    p_val.add_argument("targets", nargs="+", help=".dmod file(s) or project directory(ies) to validate.")
    p_val.add_argument("--strict", action="store_true", help="Treat warnings as errors (exit code 1).")
    p_val.set_defaults(func=cmd_validate)

    p_pack = sub.add_parser("pack", help="Validate and pack a mod project directory into a .dmod archive.")
    p_pack.add_argument("project_dir", nargs="?", default=".", help="Mod project directory (default: current directory).")
    p_pack.add_argument("-o", "--output", help="Output .dmod file path.")
    p_pack.add_argument("--wasm", help="Explicit path to compiled .wasm binary.")
    p_pack.add_argument("--no-validate", action="store_true", help="Skip pre-pack validation.")
    p_pack.set_defaults(func=cmd_pack)

    p_insp = sub.add_parser("inspect", help="Inspect manifest, archive contents, hooks, and host imports of a .dmod.")
    p_insp.add_argument("archive", help="Path to .dmod archive.")
    p_insp.set_defaults(func=cmd_inspect)

    return parser


def main(argv: Optional[List[str]] = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    return args.func(args)


if __name__ == "__main__":
    sys.exit(main())
