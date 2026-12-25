use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegistryEntry {
    pub id: String,
    pub owner_mod: String,
    pub numeric_id: i32,
    pub metadata_json: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SharedRegistry {
    pub name: String,
    pub sync_to_client: bool,
    pub frozen: bool,
    pub entries: BTreeMap<String, RegistryEntry>,
    pub next_id: i32,
}

impl SharedRegistry {
    pub fn new(name: impl Into<String>, sync_to_client: bool) -> Self {
        Self {
            name: name.into(),
            sync_to_client,
            frozen: false,
            entries: BTreeMap::new(),
            next_id: 0,
        }
    }

    pub fn register(
        &mut self,
        id: &str,
        owner_mod: &str,
        metadata_json: &str,
    ) -> Result<i32, String> {
        if self.frozen {
            return Err(format!("registry '{}' is frozen", self.name));
        }
        if id.trim().is_empty() {
            return Err(format!("empty entry id for registry '{}'", self.name));
        }
        if owner_mod.trim().is_empty() {
            return Err(format!(
                "empty owner mod for entry '{}' in registry '{}'",
                id, self.name
            ));
        }
        if self.entries.contains_key(id) {
            return Err(format!(
                "duplicate entry '{}' in registry '{}'",
                id, self.name
            ));
        }
        let numeric_id = self.next_id;
        self.next_id = self
            .next_id
            .checked_add(1)
            .ok_or_else(|| format!("numeric id overflow in registry '{}'", self.name))?;
        self.entries.insert(
            id.to_string(),
            RegistryEntry {
                id: id.to_string(),
                owner_mod: owner_mod.to_string(),
                numeric_id,
                metadata_json: metadata_json.to_string(),
            },
        );
        Ok(numeric_id)
    }

    pub fn get(&self, id: &str) -> Option<&RegistryEntry> {
        self.entries.get(id)
    }

    pub fn contains(&self, id: &str) -> bool {
        self.entries.contains_key(id)
    }

    pub fn freeze(&mut self) {
        self.frozen = true;
    }

    pub fn keys(&self) -> Vec<&str> {
        self.entries.keys().map(String::as_str).collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LootModifierEntry {
    pub id: String,
    pub owner_mod: String,
    pub target_pattern: String,
    pub modifier_json: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BiomeModifierEntry {
    pub id: String,
    pub owner_mod: String,
    pub modifier_json: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SharedRegistryHub {
    pub registries: BTreeMap<String, SharedRegistry>,
    pub data_maps: BTreeMap<String, BTreeMap<String, String>>,
    pub tags: BTreeMap<String, HashSet<String>>,
    pub loot_modifiers: Vec<LootModifierEntry>,
    pub biome_modifiers: Vec<BiomeModifierEntry>,
    pub creative_tabs: BTreeMap<String, (String, String, Vec<String>)>,
    pub fluid_interactions: Vec<(String, String, String)>,
    pub datapack_overlays: BTreeMap<String, Vec<u8>>,
}

impl SharedRegistryHub {
    pub fn new_with_builtin_registries() -> Self {
        let mut hub = Self::default();
        let builtins = [
            ("minecraft:block", true),
            ("minecraft:item", true),
            ("minecraft:entity_type", true),
            ("minecraft:fluid", true),
            ("minecraft:block_entity_type", true),
            ("minecraft:sound_event", true),
            ("minecraft:potion", true),
            ("minecraft:enchantment", true),
            ("minecraft:biome", true),
            ("minecraft:dimension_type", true),
            ("minecraft:damage_type", true),
            ("minecraft:particle_type", true),
            ("minecraft:menu", true),
            ("minecraft:attribute", true),
            ("minecraft:villager_profession", true),
            ("minecraft:recipe_serializer", true),
            ("minecraft:loot_table", false),
            ("minecraft:recipe", false),
            ("minecraft:advancement", false),
            ("minecraft:worldgen/configured_feature", false),
            ("minecraft:worldgen/placed_feature", false),
        ];
        for (name, sync) in builtins {
            hub.registries
                .insert(name.to_string(), SharedRegistry::new(name, sync));
        }
        hub
    }

    pub fn register_custom_registry(&mut self, name: &str, sync: bool) -> bool {
        if name.trim().is_empty() || self.registries.contains_key(name) {
            return false;
        }
        self.registries
            .insert(name.to_string(), SharedRegistry::new(name, sync));
        true
    }

    pub fn put_entry(
        &mut self,
        reg: &str,
        id: &str,
        owner: &str,
        json: &str,
    ) -> Result<i32, String> {
        let registry = self
            .registries
            .get_mut(reg)
            .ok_or_else(|| format!("unknown registry '{}'", reg))?;
        registry.register(id, owner, json)
    }

    pub fn get_entry(&self, reg: &str, id: &str) -> Option<&RegistryEntry> {
        self.registries.get(reg).and_then(|r| r.get(id))
    }

    pub fn freeze_static_registries(&mut self) {
        for (name, registry) in &mut self.registries {
            if !Self::is_dynamic_registry(name) {
                registry.freeze();
            }
        }
    }

    pub fn put_data_map(&mut self, reg: &str, map_id: &str, json: &str) {
        self.data_maps
            .entry(reg.to_string())
            .or_default()
            .insert(map_id.to_string(), json.to_string());
    }

    pub fn get_data_map(&self, reg: &str, map_id: &str) -> Option<&str> {
        self.data_maps
            .get(reg)
            .and_then(|maps| maps.get(map_id))
            .map(String::as_str)
    }

    pub fn add_tag_entries(&mut self, reg: &str, tag: &str, entries: &[String]) {
        let key = Self::tag_key(reg, tag);
        let set = self.tags.entry(key).or_default();
        for entry in entries {
            set.insert(entry.clone());
        }
    }

    pub fn query_tag_contains(&self, reg: &str, tag: &str, entry: &str) -> bool {
        let key = Self::tag_key(reg, tag);
        self.tags.get(&key).is_some_and(|set| set.contains(entry))
    }

    pub fn add_loot_modifier(
        &mut self,
        id: &str,
        owner: &str,
        target_pattern: &str,
        modifier_json: &str,
    ) {
        self.loot_modifiers.push(LootModifierEntry {
            id: id.to_string(),
            owner_mod: owner.to_string(),
            target_pattern: target_pattern.to_string(),
            modifier_json: modifier_json.to_string(),
        });
    }

    pub fn matching_loot_modifiers(&self, table_id: &str) -> Vec<&LootModifierEntry> {
        self.loot_modifiers
            .iter()
            .filter(|entry| glob_match(&entry.target_pattern, table_id))
            .collect()
    }

    pub fn add_biome_modifier(&mut self, id: &str, owner: &str, modifier_json: &str) {
        self.biome_modifiers.push(BiomeModifierEntry {
            id: id.to_string(),
            owner_mod: owner.to_string(),
            modifier_json: modifier_json.to_string(),
        });
    }

    pub fn add_creative_tab(&mut self, id: &str, title: &str, icon: &str, items: Vec<String>) {
        self.creative_tabs
            .insert(id.to_string(), (title.to_string(), icon.to_string(), items));
    }

    pub fn add_fluid_interaction(&mut self, fluid_a: &str, fluid_b: &str, result_block: &str) {
        self.fluid_interactions.push((
            fluid_a.to_string(),
            fluid_b.to_string(),
            result_block.to_string(),
        ));
    }

    pub fn add_datapack_overlay(&mut self, path: &str, bytes: Vec<u8>) {
        self.datapack_overlays.insert(path.to_string(), bytes);
    }

    pub fn reload_dynamic_registries(&mut self) {
        for (name, registry) in &mut self.registries {
            if Self::is_dynamic_registry(name) {
                registry.frozen = false;
                registry.entries.clear();
                registry.next_id = 0;
            }
        }
    }

    fn tag_key(reg: &str, tag: &str) -> String {
        format!("{reg}#{tag}")
    }

    fn is_dynamic_registry(name: &str) -> bool {
        matches!(
            name,
            "minecraft:loot_table"
                | "minecraft:recipe"
                | "minecraft:advancement"
                | "minecraft:worldgen/configured_feature"
                | "minecraft:worldgen/placed_feature"
        )
    }
}

fn glob_match(pattern: &str, text: &str) -> bool {
    let p = pattern.as_bytes();
    let t = text.as_bytes();
    let mut pi = 0usize;
    let mut ti = 0usize;
    let mut star_idx: Option<usize> = None;
    let mut match_idx = 0usize;

    while ti < t.len() {
        if pi < p.len() && (p[pi] == b'?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == b'*' {
            star_idx = Some(pi);
            match_idx = ti;
            pi += 1;
        } else if let Some(si) = star_idx {
            pi = si + 1;
            match_idx += 1;
            ti = match_idx;
        } else {
            return false;
        }
    }

    while pi < p.len() && p[pi] == b'*' {
        pi += 1;
    }

    pi == p.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cross_mod_put_and_get_entry() {
        let mut hub = SharedRegistryHub::new_with_builtin_registries();
        let id_a = hub
            .put_entry(
                "minecraft:item",
                "alpha:ruby_sword",
                "alpha",
                r#"{"damage":9}"#,
            )
            .expect("alpha registration should succeed");
        let id_b = hub
            .put_entry(
                "minecraft:item",
                "beta:sapphire_pickaxe",
                "beta",
                r#"{"tier":"diamond"}"#,
            )
            .expect("beta registration should succeed");

        assert_eq!(id_a, 0);
        assert_eq!(id_b, 1);

        let entry_a = hub
            .get_entry("minecraft:item", "alpha:ruby_sword")
            .expect("alpha entry should exist");
        assert_eq!(entry_a.owner_mod, "alpha");
        assert_eq!(entry_a.numeric_id, 0);
        assert_eq!(entry_a.metadata_json, r#"{"damage":9}"#);

        let entry_b = hub
            .get_entry("minecraft:item", "beta:sapphire_pickaxe")
            .expect("beta entry should exist");
        assert_eq!(entry_b.owner_mod, "beta");
        assert_eq!(entry_b.numeric_id, 1);

        assert!(hub
            .put_entry("minecraft:item", "alpha:ruby_sword", "gamma", "{}")
            .is_err());
        assert!(hub
            .put_entry("minecraft:missing_reg", "alpha:x", "alpha", "{}")
            .is_err());
    }

    #[test]
    fn freeze_enforcement_blocks_static_but_reloads_dynamic() {
        let mut hub = SharedRegistryHub::new_with_builtin_registries();
        assert!(hub.register_custom_registry("magic:spell", true));
        assert!(!hub.register_custom_registry("magic:spell", true));

        hub.put_entry("magic:spell", "magic:fireball", "magic", "{}")
            .expect("pre-freeze custom registration should succeed");
        hub.put_entry("minecraft:recipe", "magic:wand_recipe", "magic", "{}")
            .expect("pre-freeze dynamic registration should succeed");

        hub.freeze_static_registries();

        let frozen_err = hub
            .put_entry("magic:spell", "magic:ice_bolt", "magic", "{}")
            .expect_err("frozen static registry must reject new entries");
        assert!(frozen_err.contains("frozen"));

        let block_err = hub
            .put_entry("minecraft:block", "magic:altar", "magic", "{}")
            .expect_err("builtin static registry must be frozen");
        assert!(block_err.contains("frozen"));

        assert!(hub
            .put_entry("minecraft:recipe", "magic:staff_recipe", "magic", "{}")
            .is_ok());

        hub.reload_dynamic_registries();
        assert!(hub
            .get_entry("minecraft:recipe", "magic:wand_recipe")
            .is_none());
        assert!(hub.get_entry("magic:spell", "magic:fireball").is_some());
    }

    #[test]
    fn tag_lookup_and_isolation() {
        let mut hub = SharedRegistryHub::new_with_builtin_registries();
        hub.add_tag_entries(
            "minecraft:block",
            "minecraft:mineable/pickaxe",
            &[
                "alpha:ruby_ore".to_string(),
                "beta:sapphire_ore".to_string(),
            ],
        );
        hub.add_tag_entries(
            "minecraft:item",
            "minecraft:swords",
            &["alpha:ruby_sword".to_string()],
        );

        assert!(hub.query_tag_contains(
            "minecraft:block",
            "minecraft:mineable/pickaxe",
            "alpha:ruby_ore"
        ));
        assert!(hub.query_tag_contains(
            "minecraft:block",
            "minecraft:mineable/pickaxe",
            "beta:sapphire_ore"
        ));
        assert!(!hub.query_tag_contains(
            "minecraft:item",
            "minecraft:mineable/pickaxe",
            "alpha:ruby_ore"
        ));
        assert!(!hub.query_tag_contains(
            "minecraft:block",
            "minecraft:mineable/axe",
            "alpha:ruby_ore"
        ));
    }

    #[test]
    fn data_maps_store_and_overwrite() {
        let mut hub = SharedRegistryHub::new_with_builtin_registries();
        hub.put_data_map(
            "minecraft:item",
            "neoforge:furnace_fuels",
            r#"{"alpha:coal_chunk":1600}"#,
        );
        assert_eq!(
            hub.get_data_map("minecraft:item", "neoforge:furnace_fuels"),
            Some(r#"{"alpha:coal_chunk":1600}"#)
        );
        assert_eq!(
            hub.get_data_map("minecraft:block", "neoforge:furnace_fuels"),
            None
        );

        hub.put_data_map(
            "minecraft:item",
            "neoforge:furnace_fuels",
            r#"{"alpha:coal_chunk":3200}"#,
        );
        assert_eq!(
            hub.get_data_map("minecraft:item", "neoforge:furnace_fuels"),
            Some(r#"{"alpha:coal_chunk":3200}"#)
        );
    }

    #[test]
    fn loot_modifier_pattern_matching_and_content_hooks() {
        let mut hub = SharedRegistryHub::new_with_builtin_registries();
        hub.add_loot_modifier(
            "alpha:dungeon_bonus",
            "alpha",
            "minecraft:chests/*",
            r#"{"add":"alpha:ruby"}"#,
        );
        hub.add_loot_modifier(
            "beta:exact_zombie",
            "beta",
            "minecraft:entities/zombie",
            r#"{"add":"beta:brain"}"#,
        );
        hub.add_loot_modifier(
            "gamma:all_chests_and_bosses",
            "gamma",
            "*dungeon*",
            r#"{"multiplier":2}"#,
        );

        let chest_matches = hub.matching_loot_modifiers("minecraft:chests/simple_dungeon");
        assert_eq!(chest_matches.len(), 2);
        assert_eq!(chest_matches[0].id, "alpha:dungeon_bonus");
        assert_eq!(chest_matches[1].id, "gamma:all_chests_and_bosses");

        let zombie_matches = hub.matching_loot_modifiers("minecraft:entities/zombie");
        assert_eq!(zombie_matches.len(), 1);
        assert_eq!(zombie_matches[0].id, "beta:exact_zombie");

        assert!(hub
            .matching_loot_modifiers("minecraft:entities/creeper")
            .is_empty());

        hub.add_biome_modifier("alpha:ruby_gen", "alpha", r#"{"feature":"alpha:ruby_ore"}"#);
        assert_eq!(hub.biome_modifiers.len(), 1);

        hub.add_creative_tab(
            "alpha:tab",
            "Alpha Mod",
            "alpha:ruby",
            vec!["alpha:ruby".to_string(), "alpha:ruby_sword".to_string()],
        );
        assert_eq!(hub.creative_tabs.len(), 1);

        hub.add_fluid_interaction("minecraft:lava", "alpha:liquid_frost", "minecraft:packed_ice");
        assert_eq!(hub.fluid_interactions.len(), 1);

        hub.add_datapack_overlay("data/alpha/recipe/ruby.json", vec![123, 125]);
        assert_eq!(
            hub.datapack_overlays.get("data/alpha/recipe/ruby.json"),
            Some(&vec![123, 125])
        );
    }

    #[test]
    fn shared_registry_keys_and_contains() {
        let mut reg = SharedRegistry::new("test:items", false);
        assert!(!reg.contains("test:a"));
        reg.register("test:b", "test", "{}").unwrap();
        reg.register("test:a", "test", "{}").unwrap();
        assert!(reg.contains("test:a"));
        assert_eq!(reg.keys(), vec!["test:a", "test:b"]);
    }
}
