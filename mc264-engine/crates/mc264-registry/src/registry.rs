use hashbrown::HashMap;
use mc264_core::Identifier;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistryTier {
    Static,
    DynamicWorld,
    Dimension,
    Reloadable,
}

#[derive(Debug, Clone)]
pub struct Registry<T> {
    name: Identifier,
    tier: RegistryTier,
    entries: Vec<(Identifier, T)>,
    by_id: HashMap<Identifier, u32>,
    frozen: bool,
}

impl<T> Registry<T> {
    pub fn new(name: Identifier, tier: RegistryTier) -> Self {
        Self {
            name,
            tier,
            entries: Vec::new(),
            by_id: HashMap::new(),
            frozen: false,
        }
    }

    pub fn name(&self) -> &Identifier {
        &self.name
    }

    pub fn tier(&self) -> RegistryTier {
        self.tier
    }

    pub fn register(&mut self, id: Identifier, value: T) -> u32 {
        assert!(!self.frozen, "cannot register into frozen registry {}", self.name);
        if let Some(&existing) = self.by_id.get(&id) {
            self.entries[existing as usize].1 = value;
            return existing;
        }
        let raw_id = self.entries.len() as u32;
        self.by_id.insert(id.clone(), raw_id);
        self.entries.push((id, value));
        raw_id
    }

    pub fn freeze(&mut self) {
        self.frozen = true;
    }

    pub fn is_frozen(&self) -> bool {
        self.frozen
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get(&self, id: &Identifier) -> Option<&T> {
        let &raw = self.by_id.get(id)?;
        self.entries.get(raw as usize).map(|(_, v)| v)
    }

    pub fn get_by_str(&self, raw: &str) -> Option<&T> {
        let id = Identifier::parse(raw).ok()?;
        self.get(&id)
    }

    pub fn get_by_raw_id(&self, raw_id: u32) -> Option<(&Identifier, &T)> {
        self.entries
            .get(raw_id as usize)
            .map(|(k, v)| (k, v))
    }

    pub fn raw_id_of(&self, id: &Identifier) -> Option<u32> {
        self.by_id.get(id).copied()
    }

    pub fn iter(&self) -> impl Iterator<Item = (u32, &Identifier, &T)> {
        self.entries
            .iter()
            .enumerate()
            .map(|(i, (k, v))| (i as u32, k, v))
    }
}
