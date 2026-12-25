use crate::errors::DmodError;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HookPhase {
    Pre,
    ModifyValue,
    Post,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HookEntry {
    pub mod_id: String,
    pub target: String,
    pub phase: HookPhase,
    pub priority: i32,
    pub export_fn: String,
}

#[derive(Debug, Default)]
pub struct HookBus {
    hooks: BTreeMap<(String, HookPhase), Vec<HookEntry>>,
}

impl HookBus {
    pub fn register(&mut self, entry: HookEntry) -> Result<(), DmodError> {
        if entry.target.trim().is_empty() || entry.export_fn.trim().is_empty() {
            return Err(DmodError::Hook(
                "hook target and export_fn must be non-empty".to_string(),
            ));
        }
        let list = self
            .hooks
            .entry((entry.target.clone(), entry.phase))
            .or_default();
        if let Some(existing) = list
            .iter_mut()
            .find(|e| e.mod_id == entry.mod_id && e.export_fn == entry.export_fn)
        {
            existing.priority = entry.priority;
        } else {
            list.push(entry);
        }
        list.sort_by(|a, b| {
            b.priority
                .cmp(&a.priority)
                .then_with(|| a.mod_id.cmp(&b.mod_id))
                .then_with(|| a.export_fn.cmp(&b.export_fn))
        });
        Ok(())
    }

    pub fn listeners(&self, target: &str, phase: HookPhase) -> &[HookEntry] {
        self.hooks
            .get(&(target.to_string(), phase))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub fn unregister_mod(&mut self, mod_id: &str) {
        for list in self.hooks.values_mut() {
            list.retain(|e| e.mod_id != mod_id);
        }
    }

    pub fn clear(&mut self) {
        self.hooks.clear();
    }

    pub fn total_hooks(&self) -> usize {
        self.hooks.values().map(Vec::len).sum()
    }

    /// Deterministically dispatches listeners for `(target, phase)` in priority order.
    /// Callback receives `(&HookEntry, current_value)` and returns `(cancelled, Option<new_value>)`.
    /// Stops immediately when a listener cancels the hook.
    pub fn dispatch_with<F>(
        &self,
        target: &str,
        phase: HookPhase,
        initial_value: f64,
        mut callback: F,
    ) -> HookDispatchResult
    where
        F: FnMut(&HookEntry, f64) -> (bool, Option<f64>),
    {
        let mut value = initial_value;
        let mut invoked_count = 0usize;
        for entry in self.listeners(target, phase) {
            invoked_count += 1;
            let (cancelled, next_val) = callback(entry, value);
            if let Some(v) = next_val {
                value = v;
            }
            if cancelled {
                return HookDispatchResult {
                    cancelled: true,
                    return_value: value,
                    invoked_count,
                };
            }
        }
        HookDispatchResult {
            cancelled: false,
            return_value: value,
            invoked_count,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HookDispatchResult {
    pub cancelled: bool,
    pub return_value: f64,
    pub invoked_count: usize,
}

pub const KNOWN_CAPABILITIES: &[&str] = &[
    "read_world",
    "write_world",
    "render_overlay",
    "shader_pipeline",
    "network_channel",
    "screen_extension",
    "input_intercept",
    "registry_mutate",
    "audio_hook",
    "object_share",
    "config_io",
];

#[derive(Debug, Default)]
pub struct CapabilityGate {
    grants: BTreeMap<String, BTreeSet<String>>,
}

impl CapabilityGate {
    pub fn grant_for_mod(&mut self, mod_id: &str, capabilities: &[String]) {
        let set = self.grants.entry(mod_id.to_string()).or_default();
        for cap in capabilities {
            if KNOWN_CAPABILITIES.contains(&cap.as_str()) {
                set.insert(cap.clone());
            }
        }
    }

    pub fn check(&self, mod_id: &str, capability: &str) -> Result<(), DmodError> {
        if self
            .grants
            .get(mod_id)
            .is_some_and(|s| s.contains(capability))
        {
            Ok(())
        } else {
            Err(DmodError::CapabilityDenied {
                mod_id: mod_id.to_string(),
                capability: capability.to_string(),
            })
        }
    }
}

#[derive(Debug, Default)]
pub struct ObjectShare {
    entries: BTreeMap<String, String>,
}

impl ObjectShare {
    pub fn set(&mut self, key: impl Into<String>, value: impl Into<String>) -> Result<(), DmodError> {
        let key = key.into();
        if !key.contains(':') || key.len() > 128 {
            return Err(DmodError::Registry(format!(
                "ObjectShare key '{key}' must be namespaced as '<mod_id>:<key>' (<= 128 chars)"
            )));
        }
        self.entries.insert(key, value.into());
        Ok(())
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.get(key).map(String::as_str)
    }

    pub fn contains(&self, key: &str) -> bool {
        self.entries.contains_key(key)
    }

    pub fn remove(&mut self, key: &str) -> Option<String> {
        self.entries.remove(key)
    }
}

#[derive(Debug, Default)]
pub struct DynamicRegistryHub {
    registries: BTreeMap<String, BTreeMap<String, serde_json::Value>>,
}

impl DynamicRegistryHub {
    pub fn register(
        &mut self,
        registry_id: &str,
        entry_id: &str,
        payload: serde_json::Value,
    ) -> Result<(), DmodError> {
        if !entry_id.contains(':') {
            return Err(DmodError::Registry(format!(
                "registry entry '{entry_id}' must be namespaced (e.g. 'modid:name')"
            )));
        }
        let reg = self.registries.entry(registry_id.to_string()).or_default();
        if reg.contains_key(entry_id) {
            return Err(DmodError::Registry(format!(
                "duplicate registry entry '{entry_id}' in '{registry_id}'"
            )));
        }
        reg.insert(entry_id.to_string(), payload);
        Ok(())
    }

    pub fn get(&self, registry_id: &str, entry_id: &str) -> Option<&serde_json::Value> {
        self.registries.get(registry_id).and_then(|r| r.get(entry_id))
    }

    pub fn list_ids(&self, registry_id: &str) -> Vec<String> {
        self.registries
            .get(registry_id)
            .map(|r| r.keys().cloned().collect())
            .unwrap_or_default()
    }
}
