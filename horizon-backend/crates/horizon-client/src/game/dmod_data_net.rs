use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};
use std::error::Error;
use std::fmt;
use std::fs;
use std::path::Path;

pub const MAX_C2S_BYTES: usize = 32 * 1024;
pub const MAX_S2C_BYTES: usize = 1024 * 1024;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum PayloadPhase {
    #[default]
    Play = 0,
    Configuration = 1,
}

impl PayloadPhase {
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Play),
            1 => Some(Self::Configuration),
            _ => None,
        }
    }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum PayloadDirection {
    C2S = 1,
    S2C = 2,
    #[default]
    Bidirectional = 3,
}

impl PayloadDirection {
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::C2S),
            2 => Some(Self::S2C),
            3 => Some(Self::Bidirectional),
            _ => None,
        }
    }

    pub const fn allows_c2s(self) -> bool {
        matches!(self, Self::C2S | Self::Bidirectional)
    }

    pub const fn allows_s2c(self) -> bool {
        matches!(self, Self::S2C | Self::Bidirectional)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RegisteredChannel {
    pub id: String,
    pub version: String,
    pub phase: PayloadPhase,
    pub direction: PayloadDirection,
}

impl RegisteredChannel {
    pub fn new(
        id: impl Into<String>,
        version: impl Into<String>,
        phase: PayloadPhase,
        direction: PayloadDirection,
    ) -> Self {
        Self {
            id: id.into(),
            version: version.into(),
            phase,
            direction,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum PacketTarget {
    Server,
    Player(i32),
    AllPlayers,
    TrackingChunk(i32, i32),
    Near([f64; 3], f64),
}

impl PacketTarget {
    pub const fn is_c2s(&self) -> bool {
        matches!(self, Self::Server)
    }

    pub const fn is_s2c(&self) -> bool {
        !self.is_c2s()
    }

    pub fn is_valid(&self) -> bool {
        match self {
            Self::Near(pos, radius) => {
                pos.iter().all(|v| v.is_finite()) && radius.is_finite() && *radius >= 0.0
            }
            _ => true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoutedPayload {
    pub channel: String,
    pub target: PacketTarget,
    pub data: Vec<u8>,
}

impl RoutedPayload {
    pub fn new(channel: impl Into<String>, target: PacketTarget, data: Vec<u8>) -> Self {
        Self {
            channel: channel.into(),
            target,
            data,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PayloadError {
    InvalidChannelId(String),
    DuplicateChannel(String),
    UnregisteredChannel(String),
    PhaseMismatch {
        channel: String,
        expected: PayloadPhase,
        actual: PayloadPhase,
    },
    DirectionNotAllowed {
        channel: String,
        direction: PayloadDirection,
        is_c2s: bool,
    },
    PayloadTooLarge {
        channel: String,
        size: usize,
        max: usize,
    },
    InvalidTarget(String),
}

impl fmt::Display for PayloadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidChannelId(id) => write!(f, "invalid channel id: {id}"),
            Self::DuplicateChannel(id) => write!(f, "duplicate channel registration: {id}"),
            Self::UnregisteredChannel(id) => write!(f, "unregistered channel: {id}"),
            Self::PhaseMismatch {
                channel,
                expected,
                actual,
            } => write!(
                f,
                "phase mismatch on channel {channel}: expected {expected:?}, got {actual:?}"
            ),
            Self::DirectionNotAllowed {
                channel,
                direction,
                is_c2s,
            } => write!(
                f,
                "direction not allowed on channel {channel}: direction={direction:?}, is_c2s={is_c2s}"
            ),
            Self::PayloadTooLarge { channel, size, max } => write!(
                f,
                "payload too large on channel {channel}: {size} bytes exceeds limit of {max} bytes"
            ),
            Self::InvalidTarget(detail) => write!(f, "invalid packet target: {detail}"),
        }
    }
}

impl Error for PayloadError {}

#[derive(Debug, Clone, Default)]
pub struct PayloadRouter {
    channels: BTreeMap<String, RegisteredChannel>,
    current_phase: PayloadPhase,
    queue: VecDeque<RoutedPayload>,
}

impl PayloadRouter {
    pub fn new() -> Self {
        Self::default()
    }

    pub const fn phase(&self) -> PayloadPhase {
        self.current_phase
    }

    pub fn set_phase(&mut self, phase: PayloadPhase) {
        self.current_phase = phase;
    }

    pub fn register_channel(&mut self, channel: RegisteredChannel) -> Result<(), PayloadError> {
        if channel.id.trim().is_empty() {
            return Err(PayloadError::InvalidChannelId(channel.id));
        }
        if let Some(existing) = self.channels.get(&channel.id) {
            if existing == &channel {
                return Ok(());
            }
            return Err(PayloadError::DuplicateChannel(channel.id));
        }
        self.channels.insert(channel.id.clone(), channel);
        Ok(())
    }

    pub fn unregister_channel(&mut self, id: &str) -> Option<RegisteredChannel> {
        self.channels.remove(id)
    }

    pub fn get_channel(&self, id: &str) -> Option<&RegisteredChannel> {
        self.channels.get(id)
    }

    pub fn is_registered(&self, id: &str) -> bool {
        self.channels.contains_key(id)
    }

    pub fn validate_payload(&self, payload: &RoutedPayload) -> Result<(), PayloadError> {
        let reg = self
            .channels
            .get(&payload.channel)
            .ok_or_else(|| PayloadError::UnregisteredChannel(payload.channel.clone()))?;

        if reg.phase != self.current_phase {
            return Err(PayloadError::PhaseMismatch {
                channel: payload.channel.clone(),
                expected: reg.phase,
                actual: self.current_phase,
            });
        }

        if !payload.target.is_valid() {
            return Err(PayloadError::InvalidTarget(payload.channel.clone()));
        }

        let is_c2s = payload.target.is_c2s();
        if is_c2s && !reg.direction.allows_c2s() {
            return Err(PayloadError::DirectionNotAllowed {
                channel: payload.channel.clone(),
                direction: reg.direction,
                is_c2s: true,
            });
        }
        if !is_c2s && !reg.direction.allows_s2c() {
            return Err(PayloadError::DirectionNotAllowed {
                channel: payload.channel.clone(),
                direction: reg.direction,
                is_c2s: false,
            });
        }

        let max = if is_c2s { MAX_C2S_BYTES } else { MAX_S2C_BYTES };
        if payload.data.len() > max {
            return Err(PayloadError::PayloadTooLarge {
                channel: payload.channel.clone(),
                size: payload.data.len(),
                max,
            });
        }

        Ok(())
    }

    pub fn send(&mut self, payload: RoutedPayload) -> Result<(), PayloadError> {
        self.validate_payload(&payload)?;
        self.queue.push_back(payload);
        Ok(())
    }

    pub fn drain_queued(&mut self) -> Vec<RoutedPayload> {
        self.queue.drain(..).collect()
    }

    pub fn queued_len(&self) -> usize {
        self.queue.len()
    }
}

#[repr(u8)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum AttachmentTargetKind {
    #[default]
    Global = 0,
    Level = 1,
    Chunk = 2,
    Entity = 3,
    BlockEntity = 4,
    ItemStack = 5,
}

impl AttachmentTargetKind {
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Global),
            1 => Some(Self::Level),
            2 => Some(Self::Chunk),
            3 => Some(Self::Entity),
            4 => Some(Self::BlockEntity),
            5 => Some(Self::ItemStack),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AttachmentSchema {
    pub id: String,
    pub target_kind: AttachmentTargetKind,
    pub persistent: bool,
    pub copy_on_death: bool,
    pub sync_to_client: bool,
}

impl AttachmentSchema {
    pub fn new(
        id: impl Into<String>,
        target_kind: AttachmentTargetKind,
        persistent: bool,
        copy_on_death: bool,
        sync_to_client: bool,
    ) -> Self {
        Self {
            id: id.into(),
            target_kind,
            persistent,
            copy_on_death,
            sync_to_client,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AttachmentScope {
    Global,
    Level(String),
    Chunk(String, i32, i32),
    Entity(i64),
    BlockEntity(String, i32, i32, i32),
    ItemStack(u64),
}

impl AttachmentScope {
    pub const fn kind(&self) -> AttachmentTargetKind {
        match self {
            Self::Global => AttachmentTargetKind::Global,
            Self::Level(_) => AttachmentTargetKind::Level,
            Self::Chunk(_, _, _) => AttachmentTargetKind::Chunk,
            Self::Entity(_) => AttachmentTargetKind::Entity,
            Self::BlockEntity(_, _, _, _) => AttachmentTargetKind::BlockEntity,
            Self::ItemStack(_) => AttachmentTargetKind::ItemStack,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttachmentError {
    InvalidSchemaId(String),
    DuplicateSchema(String),
    UnregisteredSchema(String),
    TargetKindMismatch {
        id: String,
        expected: AttachmentTargetKind,
        actual: AttachmentTargetKind,
    },
    Io(String),
    Codec(String),
}

impl fmt::Display for AttachmentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSchemaId(id) => write!(f, "invalid attachment schema id: {id}"),
            Self::DuplicateSchema(id) => write!(f, "duplicate attachment schema: {id}"),
            Self::UnregisteredSchema(id) => write!(f, "unregistered attachment schema: {id}"),
            Self::TargetKindMismatch {
                id,
                expected,
                actual,
            } => write!(
                f,
                "target kind mismatch for attachment {id}: expected {expected:?}, got {actual:?}"
            ),
            Self::Io(err) => write!(f, "attachment io error: {err}"),
            Self::Codec(err) => write!(f, "attachment codec error: {err}"),
        }
    }
}

impl Error for AttachmentError {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct PersistedAttachmentEntry {
    scope: AttachmentScope,
    attachment_id: String,
    data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct PersistedAttachmentStore {
    schemas: BTreeMap<String, AttachmentSchema>,
    entries: Vec<PersistedAttachmentEntry>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AttachmentStore {
    schemas: BTreeMap<String, AttachmentSchema>,
    entries: BTreeMap<(AttachmentScope, String), Vec<u8>>,
}

impl AttachmentStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_schema(&mut self, schema: AttachmentSchema) -> Result<(), AttachmentError> {
        if schema.id.trim().is_empty() {
            return Err(AttachmentError::InvalidSchemaId(schema.id));
        }
        if let Some(existing) = self.schemas.get(&schema.id) {
            if existing == &schema {
                return Ok(());
            }
            return Err(AttachmentError::DuplicateSchema(schema.id));
        }
        self.schemas.insert(schema.id.clone(), schema);
        Ok(())
    }

    pub fn get_schema(&self, id: &str) -> Option<&AttachmentSchema> {
        self.schemas.get(id)
    }

    fn validate_scope(
        &self,
        scope: &AttachmentScope,
        attachment_id: &str,
    ) -> Result<&AttachmentSchema, AttachmentError> {
        let schema = self
            .schemas
            .get(attachment_id)
            .ok_or_else(|| AttachmentError::UnregisteredSchema(attachment_id.to_string()))?;
        let actual = scope.kind();
        if schema.target_kind != actual {
            return Err(AttachmentError::TargetKindMismatch {
                id: attachment_id.to_string(),
                expected: schema.target_kind,
                actual,
            });
        }
        Ok(schema)
    }

    pub fn scoped_set(
        &mut self,
        scope: AttachmentScope,
        attachment_id: &str,
        data: Vec<u8>,
    ) -> Result<(), AttachmentError> {
        self.validate_scope(&scope, attachment_id)?;
        self.entries
            .insert((scope, attachment_id.to_string()), data);
        Ok(())
    }

    pub fn scoped_get(
        &self,
        scope: &AttachmentScope,
        attachment_id: &str,
    ) -> Result<Option<&[u8]>, AttachmentError> {
        self.validate_scope(scope, attachment_id)?;
        Ok(self
            .entries
            .get(&(scope.clone(), attachment_id.to_string()))
            .map(Vec::as_slice))
    }

    pub fn scoped_remove(
        &mut self,
        scope: &AttachmentScope,
        attachment_id: &str,
    ) -> Result<Option<Vec<u8>>, AttachmentError> {
        self.validate_scope(scope, attachment_id)?;
        Ok(self.entries.remove(&(scope.clone(), attachment_id.to_string())))
    }

    pub fn copy_entity_attachments_on_death(
        &mut self,
        old_entity_id: i64,
        new_entity_id: i64,
    ) -> usize {
        if old_entity_id == new_entity_id {
            return 0;
        }
        let mut to_copy = Vec::new();
        for ((scope, attachment_id), data) in &self.entries {
            if let AttachmentScope::Entity(entity_id) = scope {
                if *entity_id == old_entity_id {
                    if let Some(schema) = self.schemas.get(attachment_id) {
                        if schema.target_kind == AttachmentTargetKind::Entity
                            && schema.copy_on_death
                        {
                            to_copy.push((attachment_id.clone(), data.clone()));
                        }
                    }
                }
            }
        }
        let count = to_copy.len();
        for (attachment_id, data) in to_copy {
            self.entries
                .insert((AttachmentScope::Entity(new_entity_id), attachment_id), data);
        }
        count
    }

    pub fn collect_syncable(&self, scope: &AttachmentScope) -> Vec<(String, Vec<u8>)> {
        let mut out = Vec::new();
        for ((entry_scope, attachment_id), data) in &self.entries {
            if entry_scope == scope {
                if let Some(schema) = self.schemas.get(attachment_id) {
                    if schema.sync_to_client {
                        out.push((attachment_id.clone(), data.clone()));
                    }
                }
            }
        }
        out
    }

    pub fn save_to_disk(&self, path: &Path) -> Result<(), AttachmentError> {
        let mut persistent_entries = Vec::new();
        for ((scope, attachment_id), data) in &self.entries {
            if let Some(schema) = self.schemas.get(attachment_id) {
                if schema.persistent {
                    persistent_entries.push(PersistedAttachmentEntry {
                        scope: scope.clone(),
                        attachment_id: attachment_id.clone(),
                        data: data.clone(),
                    });
                }
            }
        }
        let snapshot = PersistedAttachmentStore {
            schemas: self.schemas.clone(),
            entries: persistent_entries,
        };
        let encoded =
            serde_json::to_vec_pretty(&snapshot).map_err(|e| AttachmentError::Codec(e.to_string()))?;
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| AttachmentError::Io(e.to_string()))?;
            }
        }
        fs::write(path, encoded).map_err(|e| AttachmentError::Io(e.to_string()))
    }

    pub fn load_from_disk(path: &Path) -> Result<Self, AttachmentError> {
        let raw = fs::read(path).map_err(|e| AttachmentError::Io(e.to_string()))?;
        let snapshot: PersistedAttachmentStore =
            serde_json::from_slice(&raw).map_err(|e| AttachmentError::Codec(e.to_string()))?;
        let mut store = Self {
            schemas: snapshot.schemas,
            entries: BTreeMap::new(),
        };
        for entry in snapshot.entries {
            if let Some(schema) = store.schemas.get(&entry.attachment_id) {
                if schema.persistent && schema.target_kind == entry.scope.kind() {
                    store
                        .entries
                        .insert((entry.scope, entry.attachment_id), entry.data);
                }
            }
        }
        Ok(store)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ResourcePool {
    pub capacity: u64,
    pub resources: BTreeMap<String, u64>,
}

impl ResourcePool {
    pub fn new(capacity: u64) -> Self {
        Self {
            capacity,
            resources: BTreeMap::new(),
        }
    }

    pub fn total_amount(&self) -> u64 {
        self.resources
            .values()
            .copied()
            .fold(0u64, u64::saturating_add)
    }

    pub fn remaining_capacity(&self) -> u64 {
        self.capacity.saturating_sub(self.total_amount())
    }

    pub fn amount_of(&self, resource_id: &str) -> u64 {
        self.resources.get(resource_id).copied().unwrap_or(0)
    }

    pub fn set_amount(&mut self, resource_id: impl Into<String>, amount: u64) {
        let key = resource_id.into();
        if amount == 0 {
            self.resources.remove(&key);
        } else {
            self.resources.insert(key, amount);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransferError {
    TxNotFound(u64),
    StorageNotFound(i64),
    SameStorage(i64),
    ZeroAmount,
    InvalidResourceId(String),
    InsufficientResource {
        storage_id: i64,
        resource_id: String,
        available: u64,
        requested: u64,
    },
    CapacityExceeded {
        storage_id: i64,
        remaining: u64,
        requested: u64,
    },
}

impl fmt::Display for TransferError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TxNotFound(tx_id) => write!(f, "transaction not found: {tx_id}"),
            Self::StorageNotFound(id) => write!(f, "storage not found: {id}"),
            Self::SameStorage(id) => write!(f, "cannot transfer within same storage: {id}"),
            Self::ZeroAmount => write!(f, "transfer amount must be greater than zero"),
            Self::InvalidResourceId(id) => write!(f, "invalid resource id: {id}"),
            Self::InsufficientResource {
                storage_id,
                resource_id,
                available,
                requested,
            } => write!(
                f,
                "insufficient {resource_id} in storage {storage_id}: available={available}, requested={requested}"
            ),
            Self::CapacityExceeded {
                storage_id,
                remaining,
                requested,
            } => write!(
                f,
                "capacity exceeded in storage {storage_id}: remaining={remaining}, requested={requested}"
            ),
        }
    }
}

impl Error for TransferError {}

#[derive(Debug, Clone, Default)]
pub struct TransferTxManager {
    pub storages: BTreeMap<i64, ResourcePool>,
    next_tx_id: u64,
    active_txs: BTreeMap<u64, BTreeMap<i64, ResourcePool>>,
}

impl TransferTxManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_storage(&mut self, storage_id: i64, pool: ResourcePool) {
        self.storages.insert(storage_id, pool);
    }

    pub fn get_storage(&self, storage_id: i64) -> Option<&ResourcePool> {
        self.storages.get(&storage_id)
    }

    pub fn active_tx_count(&self) -> usize {
        self.active_txs.len()
    }

    pub fn begin_tx(&mut self) -> u64 {
        self.next_tx_id = self.next_tx_id.saturating_add(1);
        let tx_id = self.next_tx_id;
        self.active_txs.insert(tx_id, self.storages.clone());
        tx_id
    }

    pub fn move_resource(
        &mut self,
        tx_id: u64,
        from_storage: i64,
        to_storage: i64,
        resource_id: &str,
        amount: u64,
    ) -> Result<u64, TransferError> {
        if !self.active_txs.contains_key(&tx_id) {
            return Err(TransferError::TxNotFound(tx_id));
        }
        if amount == 0 {
            return Err(TransferError::ZeroAmount);
        }
        if resource_id.trim().is_empty() {
            return Err(TransferError::InvalidResourceId(resource_id.to_string()));
        }
        if from_storage == to_storage {
            return Err(TransferError::SameStorage(from_storage));
        }

        let available = self
            .storages
            .get(&from_storage)
            .ok_or(TransferError::StorageNotFound(from_storage))?
            .amount_of(resource_id);
        if available < amount {
            return Err(TransferError::InsufficientResource {
                storage_id: from_storage,
                resource_id: resource_id.to_string(),
                available,
                requested: amount,
            });
        }

        let remaining = self
            .storages
            .get(&to_storage)
            .ok_or(TransferError::StorageNotFound(to_storage))?
            .remaining_capacity();
        if remaining < amount {
            return Err(TransferError::CapacityExceeded {
                storage_id: to_storage,
                remaining,
                requested: amount,
            });
        }

        if let Some(from_pool) = self.storages.get_mut(&from_storage) {
            from_pool.set_amount(resource_id, available - amount);
        }
        if let Some(to_pool) = self.storages.get_mut(&to_storage) {
            let current = to_pool.amount_of(resource_id);
            to_pool.set_amount(resource_id, current + amount);
        }

        Ok(amount)
    }

    pub fn commit_tx(&mut self, tx_id: u64) -> Result<(), TransferError> {
        self.active_txs
            .remove(&tx_id)
            .map(|_| ())
            .ok_or(TransferError::TxNotFound(tx_id))
    }

    pub fn abort_tx(&mut self, tx_id: u64) -> Result<(), TransferError> {
        let snapshot = self
            .active_txs
            .remove(&tx_id)
            .ok_or(TransferError::TxNotFound(tx_id))?;
        self.storages = snapshot;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_test_file(name: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!("dmod_data_net_{name}_{nanos}.json"))
    }

    #[test]
    fn test_payload_channel_registration_and_limits() {
        let mut router = PayloadRouter::new();
        router
            .register_channel(RegisteredChannel::new(
                "dmod:sync_c2s",
                "1.0.0",
                PayloadPhase::Play,
                PayloadDirection::C2S,
            ))
            .unwrap();
        router
            .register_channel(RegisteredChannel::new(
                "dmod:sync_s2c",
                "1.0.0",
                PayloadPhase::Play,
                PayloadDirection::S2C,
            ))
            .unwrap();
        router
            .register_channel(RegisteredChannel::new(
                "dmod:config",
                "1.0.0",
                PayloadPhase::Configuration,
                PayloadDirection::Bidirectional,
            ))
            .unwrap();

        let err_unreg = router
            .send(RoutedPayload::new(
                "dmod:unknown",
                PacketTarget::Server,
                vec![1, 2],
            ))
            .unwrap_err();
        assert_eq!(
            err_unreg,
            PayloadError::UnregisteredChannel("dmod:unknown".to_string())
        );

        let err_dir = router
            .send(RoutedPayload::new(
                "dmod:sync_c2s",
                PacketTarget::AllPlayers,
                vec![1],
            ))
            .unwrap_err();
        assert_eq!(
            err_dir,
            PayloadError::DirectionNotAllowed {
                channel: "dmod:sync_c2s".to_string(),
                direction: PayloadDirection::C2S,
                is_c2s: false,
            }
        );

        let err_phase = router
            .send(RoutedPayload::new(
                "dmod:config",
                PacketTarget::Server,
                vec![1],
            ))
            .unwrap_err();
        assert_eq!(
            err_phase,
            PayloadError::PhaseMismatch {
                channel: "dmod:config".to_string(),
                expected: PayloadPhase::Configuration,
                actual: PayloadPhase::Play,
            }
        );

        router
            .send(RoutedPayload::new(
                "dmod:sync_c2s",
                PacketTarget::Server,
                vec![0u8; MAX_C2S_BYTES],
            ))
            .unwrap();
        let err_c2s_size = router
            .send(RoutedPayload::new(
                "dmod:sync_c2s",
                PacketTarget::Server,
                vec![0u8; MAX_C2S_BYTES + 1],
            ))
            .unwrap_err();
        assert_eq!(
            err_c2s_size,
            PayloadError::PayloadTooLarge {
                channel: "dmod:sync_c2s".to_string(),
                size: MAX_C2S_BYTES + 1,
                max: MAX_C2S_BYTES,
            }
        );

        router
            .send(RoutedPayload::new(
                "dmod:sync_s2c",
                PacketTarget::TrackingChunk(4, -2),
                vec![0u8; MAX_S2C_BYTES],
            ))
            .unwrap();
        let err_s2c_size = router
            .send(RoutedPayload::new(
                "dmod:sync_s2c",
                PacketTarget::Near([0.0, 64.0, 0.0], 32.0),
                vec![0u8; MAX_S2C_BYTES + 1],
            ))
            .unwrap_err();
        assert_eq!(
            err_s2c_size,
            PayloadError::PayloadTooLarge {
                channel: "dmod:sync_s2c".to_string(),
                size: MAX_S2C_BYTES + 1,
                max: MAX_S2C_BYTES,
            }
        );

        assert_eq!(router.queued_len(), 2);
        let drained = router.drain_queued();
        assert_eq!(drained.len(), 2);
        assert_eq!(router.queued_len(), 0);

        router.set_phase(PayloadPhase::Configuration);
        router
            .send(RoutedPayload::new(
                "dmod:config",
                PacketTarget::Player(7),
                vec![42],
            ))
            .unwrap();
        assert_eq!(router.queued_len(), 1);
    }

    #[test]
    fn test_copy_entity_attachments_on_death() {
        let mut store = AttachmentStore::new();
        store
            .register_schema(AttachmentSchema::new(
                "dmod:mana",
                AttachmentTargetKind::Entity,
                true,
                true,
                true,
            ))
            .unwrap();
        store
            .register_schema(AttachmentSchema::new(
                "dmod:temp_buff",
                AttachmentTargetKind::Entity,
                false,
                false,
                true,
            ))
            .unwrap();
        store
            .register_schema(AttachmentSchema::new(
                "dmod:chunk_heat",
                AttachmentTargetKind::Chunk,
                true,
                false,
                false,
            ))
            .unwrap();

        let old_id = 101;
        let new_id = 202;
        store
            .scoped_set(AttachmentScope::Entity(old_id), "dmod:mana", vec![10, 20])
            .unwrap();
        store
            .scoped_set(
                AttachmentScope::Entity(old_id),
                "dmod:temp_buff",
                vec![99],
            )
            .unwrap();
        store
            .scoped_set(
                AttachmentScope::Chunk("overworld".to_string(), 1, 2),
                "dmod:chunk_heat",
                vec![5],
            )
            .unwrap();

        let err_kind = store
            .scoped_set(AttachmentScope::Global, "dmod:mana", vec![1])
            .unwrap_err();
        assert_eq!(
            err_kind,
            AttachmentError::TargetKindMismatch {
                id: "dmod:mana".to_string(),
                expected: AttachmentTargetKind::Entity,
                actual: AttachmentTargetKind::Global,
            }
        );

        let copied = store.copy_entity_attachments_on_death(old_id, new_id);
        assert_eq!(copied, 1);
        assert_eq!(
            store
                .scoped_get(&AttachmentScope::Entity(new_id), "dmod:mana")
                .unwrap(),
            Some(&[10, 20][..])
        );
        assert_eq!(
            store
                .scoped_get(&AttachmentScope::Entity(new_id), "dmod:temp_buff")
                .unwrap(),
            None
        );
    }

    #[test]
    fn test_attachment_disk_round_trip_filters_non_persistent() {
        let path = temp_test_file("attachments");
        let mut store = AttachmentStore::new();
        store
            .register_schema(AttachmentSchema::new(
                "dmod:world_seed_tag",
                AttachmentTargetKind::Global,
                true,
                false,
                false,
            ))
            .unwrap();
        store
            .register_schema(AttachmentSchema::new(
                "dmod:ephemeral_flag",
                AttachmentTargetKind::Level,
                false,
                false,
                true,
            ))
            .unwrap();

        store
            .scoped_set(
                AttachmentScope::Global,
                "dmod:world_seed_tag",
                b"horizon_v6".to_vec(),
            )
            .unwrap();
        store
            .scoped_set(
                AttachmentScope::Level("the_nether".to_string()),
                "dmod:ephemeral_flag",
                vec![1],
            )
            .unwrap();

        store.save_to_disk(&path).unwrap();
        let loaded = AttachmentStore::load_from_disk(&path).unwrap();

        assert_eq!(
            loaded
                .scoped_get(&AttachmentScope::Global, "dmod:world_seed_tag")
                .unwrap(),
            Some(&b"horizon_v6"[..])
        );
        assert_eq!(
            loaded
                .scoped_get(
                    &AttachmentScope::Level("the_nether".to_string()),
                    "dmod:ephemeral_flag",
                )
                .unwrap(),
            None
        );

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn test_transfer_tx_commit_and_rollback() {
        let mut mgr = TransferTxManager::new();

        let mut chest_a = ResourcePool::new(100);
        chest_a.set_amount("horizon:diamond", 40);
        chest_a.set_amount("horizon:iron", 20);

        let mut chest_b = ResourcePool::new(50);
        chest_b.set_amount("horizon:iron", 10);

        mgr.register_storage(1, chest_a);
        mgr.register_storage(2, chest_b);

        let tx_abort = mgr.begin_tx();
        assert_eq!(mgr.active_tx_count(), 1);
        mgr.move_resource(tx_abort, 1, 2, "horizon:diamond", 15)
            .unwrap();
        mgr.move_resource(tx_abort, 1, 2, "horizon:iron", 5)
            .unwrap();

        assert_eq!(mgr.get_storage(1).unwrap().amount_of("horizon:diamond"), 25);
        assert_eq!(mgr.get_storage(2).unwrap().amount_of("horizon:diamond"), 15);
        assert_eq!(mgr.get_storage(2).unwrap().amount_of("horizon:iron"), 15);

        let err_cap = mgr
            .move_resource(tx_abort, 1, 2, "horizon:diamond", 25)
            .unwrap_err();
        assert_eq!(
            err_cap,
            TransferError::CapacityExceeded {
                storage_id: 2,
                remaining: 20,
                requested: 25,
            }
        );

        mgr.abort_tx(tx_abort).unwrap();
        assert_eq!(mgr.active_tx_count(), 0);
        assert_eq!(mgr.get_storage(1).unwrap().amount_of("horizon:diamond"), 40);
        assert_eq!(mgr.get_storage(1).unwrap().amount_of("horizon:iron"), 20);
        assert_eq!(mgr.get_storage(2).unwrap().amount_of("horizon:diamond"), 0);
        assert_eq!(mgr.get_storage(2).unwrap().amount_of("horizon:iron"), 10);

        let tx_commit = mgr.begin_tx();
        mgr.move_resource(tx_commit, 1, 2, "horizon:diamond", 30)
            .unwrap();
        mgr.commit_tx(tx_commit).unwrap();

        assert_eq!(mgr.active_tx_count(), 0);
        assert_eq!(mgr.get_storage(1).unwrap().amount_of("horizon:diamond"), 10);
        assert_eq!(mgr.get_storage(2).unwrap().amount_of("horizon:diamond"), 30);
        assert_eq!(
            mgr.abort_tx(tx_commit).unwrap_err(),
            TransferError::TxNotFound(tx_commit)
        );
    }
}
