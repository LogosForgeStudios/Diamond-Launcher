use hashbrown::{HashMap, HashSet};
use mc264_core::Identifier;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum TagEntry {
    Simple(String),
    Detailed {
        id: String,
        #[serde(default = "default_true")]
        required: bool,
    },
}

fn default_true() -> bool {
    true
}

impl TagEntry {
    pub fn raw_id(&self) -> &str {
        match self {
            TagEntry::Simple(s) => s.as_str(),
            TagEntry::Detailed { id, .. } => id.as_str(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct TagFile {
    #[serde(default)]
    pub replace: bool,
    pub values: Vec<TagEntry>,
}

#[derive(Debug, Clone, Default)]
pub struct TagRegistry {
    raw: HashMap<Identifier, Vec<String>>,
    resolved: HashMap<Identifier, HashSet<Identifier>>,
}

impl TagRegistry {
    pub fn insert_tag_file(&mut self, tag_id: Identifier, file: TagFile) {
        let entry = self.raw.entry(tag_id).or_default();
        if file.replace {
            entry.clear();
        }
        for val in file.values {
            entry.push(val.raw_id().to_string());
        }
    }

    pub fn resolve_all(&mut self) {
        self.resolved.clear();
        let keys: Vec<Identifier> = self.raw.keys().cloned().collect();
        for key in keys {
            let mut visited = HashSet::new();
            let mut acc = HashSet::new();
            self.collect_recursive(&key, &mut visited, &mut acc);
            self.resolved.insert(key, acc);
        }
    }

    fn collect_recursive(
        &self,
        tag_id: &Identifier,
        visited: &mut HashSet<Identifier>,
        acc: &mut HashSet<Identifier>,
    ) {
        if !visited.insert(tag_id.clone()) {
            return;
        }
        if let Some(entries) = self.raw.get(tag_id) {
            for raw in entries {
                if let Some(sub) = raw.strip_prefix('#') {
                    if let Ok(sub_id) = Identifier::parse(sub) {
                        self.collect_recursive(&sub_id, visited, acc);
                    }
                } else if let Ok(id) = Identifier::parse(raw) {
                    acc.insert(id);
                }
            }
        }
    }

    pub fn contains(&self, tag_id: &Identifier, value: &Identifier) -> bool {
        self.resolved
            .get(tag_id)
            .is_some_and(|set| set.contains(value))
    }

    pub fn members(&self, tag_id: &Identifier) -> Option<&HashSet<Identifier>> {
        self.resolved.get(tag_id)
    }

    pub fn len(&self) -> usize {
        self.raw.len()
    }

    pub fn is_empty(&self) -> bool {
        self.raw.is_empty()
    }
}
