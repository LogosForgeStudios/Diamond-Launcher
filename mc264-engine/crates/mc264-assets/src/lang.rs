use hashbrown::HashMap;
use serde::Deserialize;

#[derive(Debug, Clone, Default)]
pub struct LangTable {
    entries: HashMap<String, String>,
}

impl LangTable {
    pub fn from_json_bytes(bytes: &[u8]) -> Result<Self, serde_json::Error> {
        let entries: HashMap<String, String> = serde_json::from_slice(bytes)?;
        Ok(Self { entries })
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.get(key).map(String::as_str)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeprecatedLang {
    #[serde(default)]
    pub removed: Vec<String>,
    #[serde(default)]
    pub renamed: HashMap<String, String>,
}
