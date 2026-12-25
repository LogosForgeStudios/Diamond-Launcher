pub mod flattening;
pub mod v1_8_9;
pub mod virtual_config;

pub use flattening::{
    CardinalConnections, StairFacing, StairHalf, StairShape, canonical_item_to_legacy,
    canonical_to_legacy_block, legacy_block_state_id, legacy_id_meta_to_canonical_block,
    legacy_item_to_canonical, legacy_to_canonical_block, resolve_fence_connections,
    resolve_pane_connections, resolve_stair_shape, split_legacy_block_state_id,
};
pub use v1_8_9::{
    BlockPos, ChatMessageC2S, ChatMessageS2C, ChunkSection1_8, CodecError, Handshake,
    HeldItemChange, KeepAlive, LegacySlot, LoginStart, LoginSuccess, MapChunk, MapChunkBulk,
    PacketReader, PacketWriter, PlayerBlockPlacement, PlayerLook, PlayerPosition,
    PlayerPositionAndLook, SwingArm, UseEntity, UseEntityAction, decode_frame, encode_frame,
};
pub use virtual_config::{
    ConnectionPhase, RegistryEntry, TagGroup, VirtualConfigError, VirtualConfigEvent,
    VirtualConfigMachine,
};
