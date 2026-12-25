use hashbrown::HashMap;
use mc264_core::Identifier;
use serde_json::Value;
use std::sync::Arc;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DataComponentPatch {
    pub entries: HashMap<Identifier, Option<Value>>,
}

impl DataComponentPatch {
    pub fn set(&mut self, key: Identifier, value: Value) {
        self.entries.insert(key, Some(value));
    }

    pub fn remove(&mut self, key: Identifier) {
        self.entries.insert(key, None);
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[derive(Debug, Clone)]
pub struct PatchedDataComponentMap {
    prototype: Arc<HashMap<Identifier, Value>>,
    patch: DataComponentPatch,
}

impl PatchedDataComponentMap {
    pub fn new(prototype: Arc<HashMap<Identifier, Value>>) -> Self {
        Self {
            prototype,
            patch: DataComponentPatch::default(),
        }
    }

    pub fn get(&self, key: &Identifier) -> Option<&Value> {
        match self.patch.entries.get(key) {
            Some(Some(v)) => Some(v),
            Some(None) => None,
            None => self.prototype.get(key),
        }
    }

    pub fn set(&mut self, key: Identifier, value: Value) {
        if self.prototype.get(&key) == Some(&value) {
            self.patch.entries.remove(&key);
        } else {
            self.patch.set(key, value);
        }
    }

    pub fn remove(&mut self, key: Identifier) {
        if self.prototype.contains_key(&key) {
            self.patch.remove(key);
        } else {
            self.patch.entries.remove(&key);
        }
    }

    pub fn patch(&self) -> &DataComponentPatch {
        &self.patch
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn patched_map_supports_26_4_dispense_behavior_override_and_removal() {
        let mut proto = HashMap::new();
        let dispense_key = Identifier::vanilla("dispense_behavior").unwrap();
        let max_stack = Identifier::vanilla("max_stack_size").unwrap();
        proto.insert(dispense_key.clone(), json!("minecraft:projectile"));
        proto.insert(max_stack.clone(), json!(16));

        let mut map = PatchedDataComponentMap::new(Arc::new(proto));
        assert_eq!(map.get(&dispense_key), Some(&json!("minecraft:projectile")));
        map.remove(dispense_key.clone());
        assert_eq!(map.get(&dispense_key), None);
        map.set(max_stack.clone(), json!(64));
        assert_eq!(map.get(&max_stack), Some(&json!(64)));
    }
}
