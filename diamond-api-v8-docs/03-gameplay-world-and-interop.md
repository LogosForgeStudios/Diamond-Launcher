# 03 — Gameplay, World & Mod-to-Mod Interop

DiamondAPI v8 exposes full gameplay parity across Fabric 26.3 and NeoForge 26.3 domains while maintaining deterministic sandbox boundaries.

## 1. Registries, Data Maps & Convention Tags

### Custom Content Registration (`dmod_init`)

- **Blocks & Items:** `register_custom_block`, `register_custom_item`, `register_armor_material`, `register_tool_tier`, `register_data_component_type`, `add_item_to_creative_tab`, `add_item_to_creative_tab_relative`.
- **Entities & Status Effects:** `register_custom_entity`, `register_status_effect`, `register_particle_type`, `register_sound_event`.
- **Fluids:** `register_custom_fluid`, `register_fluid_interaction`, `register_fluid_renderer`.
- **Worldgen & Dimensions:** `register_custom_dimension`, `modify_dimension_attributes`, `register_biome_modifier`, `add_biome_feature`, `remove_biome_feature`, `add_biome_spawn`.
- **Recipes, Loot & Advancements:** `register_recipe_type`, `register_recipe_json`, `register_custom_ingredient`, `register_loot_table_json`, `register_loot_modifier`, `loot_add_drop`, `register_advancement_trigger`, `fire_advancement_trigger`, `register_enchantment_effect_component`.
- **Villagers & POI:** `register_poi_type`, `register_villager_profession`, `register_villager_trade`.

### Dynamic Registries & Data Maps

- Create custom static or reloadable registries via `register_custom_registry` / `register_dynamic_registry`.
- Inspect entries with `get_registry_size`, `get_registry_id_at`, `get_registry_entry_json`, `registry_get`, `registry_put`, and trigger reloads with `reload_dynamic_registries`.
- Attach structured JSON metadata to registry entries with `register_data_map`, `register_data_map_json`, and query with `get_data_map_json`.
- Query tags via `is_in_tag` / `query_tag_contains` (19 `#c:*` common convention tags are pre-seeded automatically).

## 2. World, Blocks, Block Entities & Sub-Voxels

### Block & Light Queries

- `get_block_at`, `set_block_at`, `set_transient_block`
- `get_block_state_json`, `set_block_state_json`, `get_block_property`, `set_block_property`
- `get_light_level`, `get_block_light_level`, `get_sky_light_level`, `get_highest_block_y`, `get_biome_name`, `is_chunk_loaded`
- `set_fire_spread_blocked`, `set_fluid_flow_blocked`, `register_block_content_rule`, `modify_block_transformer`

### Block Entities (`be_*`)

- Register types with `register_block_entity` / `register_block_entity_type`.
- Read/write per-position JSON/NBT data with `be_exists`, `be_get_type`, `be_get_data`, `be_set_data`, `be_mark_dirty`, `be_get_render_data`, `get_block_entity_data`, `set_block_entity_data`, `remove_block_entity_data`, `list_block_entities_in_chunk`, `save_block_entities_to_disk`.
- Tick and interaction callbacks: `dmod_be_tick`, `dmod_on_block_entity_tick`, `dmod_be_interact`, `dmod_on_be_render`.

### Sub-Voxel & Custom Collision Grids

For microblock / chiseling mods, DiamondAPI provides native sub-voxel grids and custom collision boxes:

- `get_subvoxel_bit`, `set_subvoxel_bit`, `get_subvoxel_grid`, `set_subvoxel_grid`, `clear_subvoxel_grid`
- `rebuild_subvoxel_mesh`, `get_subvoxel_mesh_quad_count`, `raycast_subvoxel_at_cursor`, `get_subvoxel_hit_info`
- `set_block_collision_boxes`, `get_block_collision_box_count`, `clear_block_collision_boxes`

### Capabilities & Transactional Transfer API

- Register capabilities with `register_block_capability` / `register_capability_provider` and check via `has_block_capability`.
- Perform atomic multi-step item, fluid, and energy transfers using `transfer_begin_tx`, `transfer_commit_tx`, `transfer_abort_tx`, `transfer_insert_item`/`extract_item`, `transfer_insert_fluid`/`extract_fluid`, `transfer_insert_energy`/`extract_energy`, `transfer_set_pool`, and `transfer_move_resource`.

## 3. Entities, Players & Server Events

### Player & Entity Inspection

- Local player vitals & state: `get_player_health`, `get_player_health_f32`, `get_player_max_health`, `get_player_absorption`, `get_player_hunger`, `get_player_saturation`, `get_player_exhaustion`, `get_player_armor`, `get_player_air`, `get_player_xp_level`, `get_player_xp_progress`, `get_player_gamemode`, `get_player_flags`, `get_player_status_mask`, `get_player_pos`, `get_player_vel`, `get_player_rot`.
- Nearby & arbitrary entities: `get_nearby_entity_count`, `get_nearby_entity_ids`, `get_nearby_player_ids`, `get_nearest_entity`, `get_entity_type`, `get_entity_name`, `get_entity_uuid`, `get_entity_pos`, `get_entity_vel`, `get_entity_rot`, `get_entity_dimensions`, `get_entity_health`, `get_entity_max_health`, `get_entity_absorption`, `get_entity_armor`, `get_entity_attribute`, `set_entity_attribute`, `get_entity_flags`, `get_entity_equipment`, `get_entity_equipment_component_json`, `get_entity_effects_json`, `entity_sync_get`/`set`, `entity_teleport_dimension`.

### Server & World Events

Export any subset of these callbacks in your WASM module:

- Server lifecycle: `dmod_on_server_starting`, `dmod_on_server_start`, `dmod_on_server_started`, `dmod_server_tick`, `dmod_on_server_stopping`, `dmod_on_server_stop`
- World & chunks: `dmod_on_world_join`, `dmod_on_world_leave`, `dmod_on_chunk_load`, `dmod_on_chunk_unload`
- Combat & entity lifecycle: `dmod_on_entity_spawn`, `dmod_on_entity_despawn`, `dmod_on_attack_entity`, `dmod_on_interact_entity`, `dmod_on_entity_damage`, `dmod_on_entity_death`, `dmod_on_entity_heal`, `dmod_on_player_respawn`, `dmod_on_dimension_change`
- Block & item interactions: `dmod_on_attack_block`, `dmod_on_block_break`, `dmod_on_block_place`, `dmod_on_use_block_empty`, `dmod_on_block_changed`, `dmod_on_block_random_tick`, `dmod_on_block_neighbor_changed`, `dmod_get_block_redstone_power`, `dmod_on_use_item`, `dmod_on_item_finish_use`, `dmod_on_item_inventory_tick`, `dmod_on_item_damage`, `dmod_on_anvil_update`

## 4. Mod-to-Mod Interop (New in v8)

DiamondAPI v8 introduces first-class **Entrypoint Provider Discovery & Invocation** alongside IMC messages and custom payload networking.

### Entrypoint Provider API (`v8`)

Any mod can declare service entrypoints in `dmod.json`:

```json
{
  "id": "my_addon",
  "entrypoints": {
    "shader_pack_api:hooks": ["on_shader_pack_register"]
  }
}
```

A host or library mod discovers and invokes all registered providers during `dmod_on_load_complete` (or later):

- **`get_entrypoint_providers(key_ptr, key_len, out_ptr, out_cap) -> i32`**
  - Writes a JSON array of provider descriptors (`[{"mod_id": "my_addon", "symbol": "on_shader_pack_register"}, ...]`) matching `key` into `out_ptr`, returning the byte count written (or `-1` on error).
- **`invoke_mod_entrypoint(mod_id_ptr, mod_id_len, symbol_ptr, symbol_len, payload_ptr, payload_len, out_ptr, out_cap) -> i32`**
  - Invokes the exported WASM symbol `symbol` in target mod `mod_id`, passing `payload` (UTF-8 JSON or binary bytes allocated via the target mod's `dmod_alloc`) and copying any return buffer into `out_ptr`. Returns bytes written (`>= 0`) or a negative error code if the target mod/symbol is unavailable or traps.

### Additional Interop Channels

- **Mod Presence & Metadata:** `is_mod_loaded`, `get_loaded_mod_count`, `get_mod_version`, `get_custom_metadata`.
- **Inter-Mod Communications (IMC):** `send_imc_message` -> received by target's `dmod_on_imc_message`.
- **Attachments & Saved Data:** `register_attachment_type`, `attachment_get`/`set`, `entity_attachment_get`/`set`, `chunk_attachment_get`/`set`, `scoped_attachment_get`/`set`, `saved_data_get`/`set`.
- **Custom Networking:** `register_payload_channel`, `is_payload_channel_registered`, `register_config_channel`, `send_custom_payload`, `send_payload_to_player`, `send_payload_to_tracking`, `send_payload_to_all`, `send_payload_tracking_chunk`, `send_payload_near`, handled via `dmod_on_custom_payload`.
