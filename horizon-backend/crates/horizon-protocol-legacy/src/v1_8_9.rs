use std::fmt;

pub const PROTOCOL_VERSION_1_8_9: i32 = 47;

pub const PACKET_ID_HANDSHAKE: i32 = 0x00;
pub const PACKET_ID_LOGIN_START: i32 = 0x00;
pub const PACKET_ID_LOGIN_SUCCESS: i32 = 0x02;
pub const PACKET_ID_KEEP_ALIVE: i32 = 0x00;
pub const PACKET_ID_CHAT_C2S: i32 = 0x01;
pub const PACKET_ID_CHAT_S2C: i32 = 0x02;
pub const PACKET_ID_USE_ENTITY: i32 = 0x02;
pub const PACKET_ID_PLAYER_POSITION: i32 = 0x04;
pub const PACKET_ID_PLAYER_LOOK: i32 = 0x05;
pub const PACKET_ID_PLAYER_POSITION_AND_LOOK: i32 = 0x06;
pub const PACKET_ID_PLAYER_BLOCK_PLACEMENT: i32 = 0x08;
pub const PACKET_ID_HELD_ITEM_CHANGE: i32 = 0x09;
pub const PACKET_ID_SWING_ARM: i32 = 0x0A;
pub const PACKET_ID_MAP_CHUNK: i32 = 0x21;
pub const PACKET_ID_MAP_CHUNK_BULK: i32 = 0x26;

pub const SECTION_BLOCK_COUNT: usize = 4096;
pub const SECTION_LIGHT_BYTES: usize = 2048;
pub const CHUNK_BIOME_BYTES: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodecError {
    UnexpectedEof,
    VarIntTooLong,
    InvalidUtf8,
    InvalidPacketId { expected: i32, actual: i32 },
    InvalidEnumDiscriminant(i32),
    InvalidChunkDataLength { expected: usize, actual: usize },
    NegativeLength(i32),
}

impl fmt::Display for CodecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedEof => f.write_str("unexpected end of packet buffer"),
            Self::VarIntTooLong => f.write_str("varint exceeds 5 bytes"),
            Self::InvalidUtf8 => f.write_str("invalid utf-8 string in packet"),
            Self::InvalidPacketId { expected, actual } => {
                write!(f, "expected packet id {:#x}, got {:#x}", expected, actual)
            }
            Self::InvalidEnumDiscriminant(v) => write!(f, "invalid enum discriminant {}", v),
            Self::InvalidChunkDataLength { expected, actual } => {
                write!(
                    f,
                    "invalid chunk data length: expected {}, got {}",
                    expected, actual
                )
            }
            Self::NegativeLength(v) => write!(f, "negative length field {}", v),
        }
    }
}

impl std::error::Error for CodecError {}

#[derive(Debug, Default, Clone)]
pub struct PacketWriter {
    buf: Vec<u8>,
}

impl PacketWriter {
    pub fn new() -> Self {
        Self { buf: Vec::new() }
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.buf
    }

    pub fn as_slice(&self) -> &[u8] {
        &self.buf
    }

    pub fn write_u8(&mut self, v: u8) {
        self.buf.push(v);
    }

    pub fn write_i8(&mut self, v: i8) {
        self.buf.push(v as u8);
    }

    pub fn write_bool(&mut self, v: bool) {
        self.buf.push(u8::from(v));
    }

    pub fn write_u16(&mut self, v: u16) {
        self.buf.extend_from_slice(&v.to_be_bytes());
    }

    pub fn write_i16(&mut self, v: i16) {
        self.buf.extend_from_slice(&v.to_be_bytes());
    }

    pub fn write_i32(&mut self, v: i32) {
        self.buf.extend_from_slice(&v.to_be_bytes());
    }

    pub fn write_i64(&mut self, v: i64) {
        self.buf.extend_from_slice(&v.to_be_bytes());
    }

    pub fn write_f32(&mut self, v: f32) {
        self.buf.extend_from_slice(&v.to_be_bytes());
    }

    pub fn write_f64(&mut self, v: f64) {
        self.buf.extend_from_slice(&v.to_be_bytes());
    }

    pub fn write_varint(&mut self, value: i32) {
        let mut v = value as u32;
        loop {
            if (v & !0x7F) == 0 {
                self.buf.push(v as u8);
                return;
            }
            self.buf.push(((v & 0x7F) | 0x80) as u8);
            v >>= 7;
        }
    }

    pub fn write_string(&mut self, s: &str) {
        self.write_varint(s.len() as i32);
        self.buf.extend_from_slice(s.as_bytes());
    }

    pub fn write_bytes(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
    }

    pub fn write_position(&mut self, pos: BlockPos) {
        self.write_i64(pos.encode_1_8());
    }
}

#[derive(Debug, Clone)]
pub struct PacketReader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> PacketReader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    pub fn remaining(&self) -> usize {
        self.buf.len().saturating_sub(self.pos)
    }

    pub fn read_u8(&mut self) -> Result<u8, CodecError> {
        if self.pos >= self.buf.len() {
            return Err(CodecError::UnexpectedEof);
        }
        let b = self.buf[self.pos];
        self.pos += 1;
        Ok(b)
    }

    pub fn read_i8(&mut self) -> Result<i8, CodecError> {
        Ok(self.read_u8()? as i8)
    }

    pub fn read_bool(&mut self) -> Result<bool, CodecError> {
        Ok(self.read_u8()? != 0)
    }

    pub fn read_exact(&mut self, len: usize) -> Result<&'a [u8], CodecError> {
        if self.remaining() < len {
            return Err(CodecError::UnexpectedEof);
        }
        let slice = &self.buf[self.pos..self.pos + len];
        self.pos += len;
        Ok(slice)
    }

    pub fn read_u16(&mut self) -> Result<u16, CodecError> {
        let bytes = self.read_exact(2)?;
        Ok(u16::from_be_bytes([bytes[0], bytes[1]]))
    }

    pub fn read_i16(&mut self) -> Result<i16, CodecError> {
        let bytes = self.read_exact(2)?;
        Ok(i16::from_be_bytes([bytes[0], bytes[1]]))
    }

    pub fn read_i32(&mut self) -> Result<i32, CodecError> {
        let bytes = self.read_exact(4)?;
        Ok(i32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    pub fn read_i64(&mut self) -> Result<i64, CodecError> {
        let bytes = self.read_exact(8)?;
        Ok(i64::from_be_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]))
    }

    pub fn read_f32(&mut self) -> Result<f32, CodecError> {
        let bytes = self.read_exact(4)?;
        Ok(f32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    pub fn read_f64(&mut self) -> Result<f64, CodecError> {
        let bytes = self.read_exact(8)?;
        Ok(f64::from_be_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]))
    }

    pub fn read_varint(&mut self) -> Result<i32, CodecError> {
        let mut result: u32 = 0;
        let mut shift = 0u32;
        for _ in 0..5 {
            let byte = self.read_u8()?;
            result |= ((byte & 0x7F) as u32) << shift;
            if (byte & 0x80) == 0 {
                return Ok(result as i32);
            }
            shift += 7;
        }
        Err(CodecError::VarIntTooLong)
    }

    pub fn read_string(&mut self) -> Result<String, CodecError> {
        let len = self.read_varint()?;
        if len < 0 {
            return Err(CodecError::NegativeLength(len));
        }
        let bytes = self.read_exact(len as usize)?;
        std::str::from_utf8(bytes)
            .map(ToString::to_string)
            .map_err(|_| CodecError::InvalidUtf8)
    }

    pub fn read_position(&mut self) -> Result<BlockPos, CodecError> {
        Ok(BlockPos::decode_1_8(self.read_i64()?))
    }
}

pub fn encode_frame(packet_id: i32, payload: &[u8]) -> Vec<u8> {
    let mut inner = PacketWriter::new();
    inner.write_varint(packet_id);
    inner.write_bytes(payload);
    let inner_bytes = inner.into_bytes();

    let mut frame = PacketWriter::new();
    frame.write_varint(inner_bytes.len() as i32);
    frame.write_bytes(&inner_bytes);
    frame.into_bytes()
}

pub fn decode_frame(frame: &[u8]) -> Result<(i32, Vec<u8>), CodecError> {
    let mut reader = PacketReader::new(frame);
    let len = reader.read_varint()?;
    if len < 0 {
        return Err(CodecError::NegativeLength(len));
    }
    let body = reader.read_exact(len as usize)?;
    let mut body_reader = PacketReader::new(body);
    let packet_id = body_reader.read_varint()?;
    let payload = body_reader.read_exact(body_reader.remaining())?.to_vec();
    Ok((packet_id, payload))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl BlockPos {
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    pub const fn encode_1_8(self) -> i64 {
        let x = ((self.x as i64) & 0x3FF_FFFF) << 38;
        let y = ((self.y as i64) & 0xFFF) << 26;
        let z = (self.z as i64) & 0x3FF_FFFF;
        x | y | z
    }

    pub const fn decode_1_8(packed: i64) -> Self {
        let x = (packed >> 38) as i32;
        let y = ((packed << 26) >> 52) as i32;
        let z = ((packed << 38) >> 38) as i32;
        Self { x, y, z }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacySlot {
    pub item_id: i16,
    pub item_count: i8,
    pub item_damage: i16,
    pub nbt_bytes: Vec<u8>,
}

impl LegacySlot {
    pub fn simple(item_id: i16, item_count: i8, item_damage: i16) -> Self {
        Self {
            item_id,
            item_count,
            item_damage,
            nbt_bytes: Vec::new(),
        }
    }

    pub fn write_option(slot: &Option<Self>, w: &mut PacketWriter) {
        match slot {
            None => w.write_i16(-1),
            Some(s) => {
                w.write_i16(s.item_id);
                w.write_i8(s.item_count);
                w.write_i16(s.item_damage);
                if s.nbt_bytes.is_empty() {
                    w.write_u8(0x00);
                } else {
                    w.write_bytes(&s.nbt_bytes);
                }
            }
        }
    }

    pub fn read_option(r: &mut PacketReader<'_>) -> Result<Option<Self>, CodecError> {
        let item_id = r.read_i16()?;
        if item_id < 0 {
            return Ok(None);
        }
        let item_count = r.read_i8()?;
        let item_damage = r.read_i16()?;
        let nbt_tag = r.read_u8()?;
        let nbt_bytes = if nbt_tag == 0x00 {
            Vec::new()
        } else {
            vec![nbt_tag]
        };
        Ok(Some(Self {
            item_id,
            item_count,
            item_damage,
            nbt_bytes,
        }))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Handshake {
    pub protocol_version: i32,
    pub server_address: String,
    pub server_port: u16,
    pub next_state: i32,
}

impl Handshake {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = PacketWriter::new();
        w.write_varint(self.protocol_version);
        w.write_string(&self.server_address);
        w.write_u16(self.server_port);
        w.write_varint(self.next_state);
        encode_frame(PACKET_ID_HANDSHAKE, w.as_slice())
    }

    pub fn decode(frame: &[u8]) -> Result<Self, CodecError> {
        let (id, payload) = decode_frame(frame)?;
        if id != PACKET_ID_HANDSHAKE {
            return Err(CodecError::InvalidPacketId {
                expected: PACKET_ID_HANDSHAKE,
                actual: id,
            });
        }
        let mut r = PacketReader::new(&payload);
        Ok(Self {
            protocol_version: r.read_varint()?,
            server_address: r.read_string()?,
            server_port: r.read_u16()?,
            next_state: r.read_varint()?,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginStart {
    pub name: String,
}

impl LoginStart {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = PacketWriter::new();
        w.write_string(&self.name);
        encode_frame(PACKET_ID_LOGIN_START, w.as_slice())
    }

    pub fn decode(frame: &[u8]) -> Result<Self, CodecError> {
        let (id, payload) = decode_frame(frame)?;
        if id != PACKET_ID_LOGIN_START {
            return Err(CodecError::InvalidPacketId {
                expected: PACKET_ID_LOGIN_START,
                actual: id,
            });
        }
        let mut r = PacketReader::new(&payload);
        Ok(Self {
            name: r.read_string()?,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginSuccess {
    pub uuid: String,
    pub username: String,
}

impl LoginSuccess {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = PacketWriter::new();
        w.write_string(&self.uuid);
        w.write_string(&self.username);
        encode_frame(PACKET_ID_LOGIN_SUCCESS, w.as_slice())
    }

    pub fn decode(frame: &[u8]) -> Result<Self, CodecError> {
        let (id, payload) = decode_frame(frame)?;
        if id != PACKET_ID_LOGIN_SUCCESS {
            return Err(CodecError::InvalidPacketId {
                expected: PACKET_ID_LOGIN_SUCCESS,
                actual: id,
            });
        }
        let mut r = PacketReader::new(&payload);
        Ok(Self {
            uuid: r.read_string()?,
            username: r.read_string()?,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeepAlive {
    pub keep_alive_id: i32,
}

impl KeepAlive {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = PacketWriter::new();
        w.write_varint(self.keep_alive_id);
        encode_frame(PACKET_ID_KEEP_ALIVE, w.as_slice())
    }

    pub fn decode(frame: &[u8]) -> Result<Self, CodecError> {
        let (id, payload) = decode_frame(frame)?;
        if id != PACKET_ID_KEEP_ALIVE {
            return Err(CodecError::InvalidPacketId {
                expected: PACKET_ID_KEEP_ALIVE,
                actual: id,
            });
        }
        let mut r = PacketReader::new(&payload);
        Ok(Self {
            keep_alive_id: r.read_varint()?,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatMessageC2S {
    pub message: String,
}

impl ChatMessageC2S {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = PacketWriter::new();
        w.write_string(&self.message);
        encode_frame(PACKET_ID_CHAT_C2S, w.as_slice())
    }

    pub fn decode(frame: &[u8]) -> Result<Self, CodecError> {
        let (id, payload) = decode_frame(frame)?;
        if id != PACKET_ID_CHAT_C2S {
            return Err(CodecError::InvalidPacketId {
                expected: PACKET_ID_CHAT_C2S,
                actual: id,
            });
        }
        let mut r = PacketReader::new(&payload);
        Ok(Self {
            message: r.read_string()?,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatMessageS2C {
    pub json_data: String,
    pub position: i8,
}

impl ChatMessageS2C {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = PacketWriter::new();
        w.write_string(&self.json_data);
        w.write_i8(self.position);
        encode_frame(PACKET_ID_CHAT_S2C, w.as_slice())
    }

    pub fn decode(frame: &[u8]) -> Result<Self, CodecError> {
        let (id, payload) = decode_frame(frame)?;
        if id != PACKET_ID_CHAT_S2C {
            return Err(CodecError::InvalidPacketId {
                expected: PACKET_ID_CHAT_S2C,
                actual: id,
            });
        }
        let mut r = PacketReader::new(&payload);
        Ok(Self {
            json_data: r.read_string()?,
            position: r.read_i8()?,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerPosition {
    pub x: f64,
    pub feet_y: f64,
    pub z: f64,
    pub on_ground: bool,
}

impl PlayerPosition {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = PacketWriter::new();
        w.write_f64(self.x);
        w.write_f64(self.feet_y);
        w.write_f64(self.z);
        w.write_bool(self.on_ground);
        encode_frame(PACKET_ID_PLAYER_POSITION, w.as_slice())
    }

    pub fn decode(frame: &[u8]) -> Result<Self, CodecError> {
        let (id, payload) = decode_frame(frame)?;
        if id != PACKET_ID_PLAYER_POSITION {
            return Err(CodecError::InvalidPacketId {
                expected: PACKET_ID_PLAYER_POSITION,
                actual: id,
            });
        }
        let mut r = PacketReader::new(&payload);
        Ok(Self {
            x: r.read_f64()?,
            feet_y: r.read_f64()?,
            z: r.read_f64()?,
            on_ground: r.read_bool()?,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerLook {
    pub yaw: f32,
    pub pitch: f32,
    pub on_ground: bool,
}

impl PlayerLook {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = PacketWriter::new();
        w.write_f32(self.yaw);
        w.write_f32(self.pitch);
        w.write_bool(self.on_ground);
        encode_frame(PACKET_ID_PLAYER_LOOK, w.as_slice())
    }

    pub fn decode(frame: &[u8]) -> Result<Self, CodecError> {
        let (id, payload) = decode_frame(frame)?;
        if id != PACKET_ID_PLAYER_LOOK {
            return Err(CodecError::InvalidPacketId {
                expected: PACKET_ID_PLAYER_LOOK,
                actual: id,
            });
        }
        let mut r = PacketReader::new(&payload);
        Ok(Self {
            yaw: r.read_f32()?,
            pitch: r.read_f32()?,
            on_ground: r.read_bool()?,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerPositionAndLook {
    pub x: f64,
    pub feet_y: f64,
    pub z: f64,
    pub yaw: f32,
    pub pitch: f32,
    pub on_ground: bool,
}

impl PlayerPositionAndLook {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = PacketWriter::new();
        w.write_f64(self.x);
        w.write_f64(self.feet_y);
        w.write_f64(self.z);
        w.write_f32(self.yaw);
        w.write_f32(self.pitch);
        w.write_bool(self.on_ground);
        encode_frame(PACKET_ID_PLAYER_POSITION_AND_LOOK, w.as_slice())
    }

    pub fn decode(frame: &[u8]) -> Result<Self, CodecError> {
        let (id, payload) = decode_frame(frame)?;
        if id != PACKET_ID_PLAYER_POSITION_AND_LOOK {
            return Err(CodecError::InvalidPacketId {
                expected: PACKET_ID_PLAYER_POSITION_AND_LOOK,
                actual: id,
            });
        }
        let mut r = PacketReader::new(&payload);
        Ok(Self {
            x: r.read_f64()?,
            feet_y: r.read_f64()?,
            z: r.read_f64()?,
            yaw: r.read_f32()?,
            pitch: r.read_f32()?,
            on_ground: r.read_bool()?,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UseEntityAction {
    Interact,
    Attack,
    InteractAt { x: f32, y: f32, z: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UseEntity {
    pub target: i32,
    pub action: UseEntityAction,
}

impl UseEntity {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = PacketWriter::new();
        w.write_varint(self.target);
        match self.action {
            UseEntityAction::Interact => w.write_varint(0),
            UseEntityAction::Attack => w.write_varint(1),
            UseEntityAction::InteractAt { x, y, z } => {
                w.write_varint(2);
                w.write_f32(x);
                w.write_f32(y);
                w.write_f32(z);
            }
        }
        encode_frame(PACKET_ID_USE_ENTITY, w.as_slice())
    }

    pub fn decode(frame: &[u8]) -> Result<Self, CodecError> {
        let (id, payload) = decode_frame(frame)?;
        if id != PACKET_ID_USE_ENTITY {
            return Err(CodecError::InvalidPacketId {
                expected: PACKET_ID_USE_ENTITY,
                actual: id,
            });
        }
        let mut r = PacketReader::new(&payload);
        let target = r.read_varint()?;
        let action_id = r.read_varint()?;
        let action = match action_id {
            0 => UseEntityAction::Interact,
            1 => UseEntityAction::Attack,
            2 => UseEntityAction::InteractAt {
                x: r.read_f32()?,
                y: r.read_f32()?,
                z: r.read_f32()?,
            },
            other => return Err(CodecError::InvalidEnumDiscriminant(other)),
        };
        Ok(Self { target, action })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SwingArm;

impl SwingArm {
    pub fn encode(&self) -> Vec<u8> {
        encode_frame(PACKET_ID_SWING_ARM, &[])
    }

    pub fn decode(frame: &[u8]) -> Result<Self, CodecError> {
        let (id, _payload) = decode_frame(frame)?;
        if id != PACKET_ID_SWING_ARM {
            return Err(CodecError::InvalidPacketId {
                expected: PACKET_ID_SWING_ARM,
                actual: id,
            });
        }
        Ok(Self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerBlockPlacement {
    pub location: BlockPos,
    pub face: u8,
    pub held_item: Option<LegacySlot>,
    pub cursor_x: u8,
    pub cursor_y: u8,
    pub cursor_z: u8,
}

impl PlayerBlockPlacement {
    pub const SWORD_BLOCK_HIT_POS: BlockPos = BlockPos::new(-1, 255, -1);
    pub const SWORD_BLOCK_HIT_FACE: u8 = 255;

    pub fn sword_block_hit(held_item: Option<LegacySlot>) -> Self {
        Self {
            location: Self::SWORD_BLOCK_HIT_POS,
            face: Self::SWORD_BLOCK_HIT_FACE,
            held_item,
            cursor_x: 0,
            cursor_y: 0,
            cursor_z: 0,
        }
    }

    pub fn is_sword_block_hit(&self) -> bool {
        self.location == Self::SWORD_BLOCK_HIT_POS && self.face == Self::SWORD_BLOCK_HIT_FACE
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut w = PacketWriter::new();
        w.write_position(self.location);
        w.write_u8(self.face);
        LegacySlot::write_option(&self.held_item, &mut w);
        w.write_u8(self.cursor_x);
        w.write_u8(self.cursor_y);
        w.write_u8(self.cursor_z);
        encode_frame(PACKET_ID_PLAYER_BLOCK_PLACEMENT, w.as_slice())
    }

    pub fn decode(frame: &[u8]) -> Result<Self, CodecError> {
        let (id, payload) = decode_frame(frame)?;
        if id != PACKET_ID_PLAYER_BLOCK_PLACEMENT {
            return Err(CodecError::InvalidPacketId {
                expected: PACKET_ID_PLAYER_BLOCK_PLACEMENT,
                actual: id,
            });
        }
        let mut r = PacketReader::new(&payload);
        Ok(Self {
            location: r.read_position()?,
            face: r.read_u8()?,
            held_item: LegacySlot::read_option(&mut r)?,
            cursor_x: r.read_u8()?,
            cursor_y: r.read_u8()?,
            cursor_z: r.read_u8()?,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeldItemChange {
    pub slot: i16,
}

impl HeldItemChange {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = PacketWriter::new();
        w.write_i16(self.slot);
        encode_frame(PACKET_ID_HELD_ITEM_CHANGE, w.as_slice())
    }

    pub fn decode(frame: &[u8]) -> Result<Self, CodecError> {
        let (id, payload) = decode_frame(frame)?;
        if id != PACKET_ID_HELD_ITEM_CHANGE {
            return Err(CodecError::InvalidPacketId {
                expected: PACKET_ID_HELD_ITEM_CHANGE,
                actual: id,
            });
        }
        let mut r = PacketReader::new(&payload);
        Ok(Self {
            slot: r.read_i16()?,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkSection1_8 {
    pub blocks: Vec<u16>,
    pub block_light: Vec<u8>,
    pub sky_light: Option<Vec<u8>>,
}

impl ChunkSection1_8 {
    pub fn empty(has_skylight: bool) -> Self {
        Self {
            blocks: vec![0u16; SECTION_BLOCK_COUNT],
            block_light: vec![0u8; SECTION_LIGHT_BYTES],
            sky_light: if has_skylight {
                Some(vec![0xFFu8; SECTION_LIGHT_BYTES])
            } else {
                None
            },
        }
    }

    pub fn block_index(x: usize, y: usize, z: usize) -> usize {
        ((y & 0x0F) << 8) | ((z & 0x0F) << 4) | (x & 0x0F)
    }

    pub fn get_block(&self, x: usize, y: usize, z: usize) -> u16 {
        self.blocks[Self::block_index(x, y, z)]
    }

    pub fn set_block(&mut self, x: usize, y: usize, z: usize, state_id: u16) {
        let idx = Self::block_index(x, y, z);
        self.blocks[idx] = state_id;
    }

    pub fn get_block_light(&self, x: usize, y: usize, z: usize) -> u8 {
        read_nibble(&self.block_light, Self::block_index(x, y, z))
    }

    pub fn set_block_light(&mut self, x: usize, y: usize, z: usize, level: u8) {
        write_nibble(&mut self.block_light, Self::block_index(x, y, z), level);
    }

    pub fn get_sky_light(&self, x: usize, y: usize, z: usize) -> Option<u8> {
        self.sky_light
            .as_ref()
            .map(|buf| read_nibble(buf, Self::block_index(x, y, z)))
    }
}

fn read_nibble(buf: &[u8], index: usize) -> u8 {
    let byte = buf[index >> 1];
    if (index & 1) == 0 {
        byte & 0x0F
    } else {
        (byte >> 4) & 0x0F
    }
}

fn write_nibble(buf: &mut [u8], index: usize, value: u8) {
    let slot = &mut buf[index >> 1];
    let nibble = value & 0x0F;
    if (index & 1) == 0 {
        *slot = (*slot & 0xF0) | nibble;
    } else {
        *slot = (*slot & 0x0F) | (nibble << 4);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapChunk {
    pub chunk_x: i32,
    pub chunk_z: i32,
    pub ground_up_continuous: bool,
    pub primary_bit_mask: u16,
    pub sections: Vec<Option<ChunkSection1_8>>,
    pub biomes: Option<[u8; CHUNK_BIOME_BYTES]>,
}

impl MapChunk {
    pub fn expected_data_len(
        primary_bit_mask: u16,
        has_skylight: bool,
        ground_up_continuous: bool,
    ) -> usize {
        let section_count = primary_bit_mask.count_ones() as usize;
        let per_section =
            SECTION_BLOCK_COUNT * 2 + SECTION_LIGHT_BYTES + if has_skylight { SECTION_LIGHT_BYTES } else { 0 };
        let biome_len = if ground_up_continuous {
            CHUNK_BIOME_BYTES
        } else {
            0
        };
        section_count * per_section + biome_len
    }

    pub fn encode_section_data(&self, has_skylight: bool) -> Vec<u8> {
        let mut data = Vec::with_capacity(Self::expected_data_len(
            self.primary_bit_mask,
            has_skylight,
            self.ground_up_continuous,
        ));
        for bit in 0..16 {
            if (self.primary_bit_mask & (1u16 << bit)) != 0 {
                if let Some(Some(section)) = self.sections.get(bit) {
                    for &state in &section.blocks {
                        data.extend_from_slice(&state.to_le_bytes());
                    }
                }
            }
        }
        for bit in 0..16 {
            if (self.primary_bit_mask & (1u16 << bit)) != 0 {
                if let Some(Some(section)) = self.sections.get(bit) {
                    data.extend_from_slice(&section.block_light);
                }
            }
        }
        if has_skylight {
            for bit in 0..16 {
                if (self.primary_bit_mask & (1u16 << bit)) != 0 {
                    if let Some(Some(section)) = self.sections.get(bit) {
                        if let Some(sky) = &section.sky_light {
                            data.extend_from_slice(sky);
                        } else {
                            data.extend_from_slice(&[0xFFu8; SECTION_LIGHT_BYTES]);
                        }
                    }
                }
            }
        }
        if self.ground_up_continuous {
            if let Some(biomes) = &self.biomes {
                data.extend_from_slice(biomes);
            } else {
                data.extend_from_slice(&[0u8; CHUNK_BIOME_BYTES]);
            }
        }
        data
    }

    pub fn decode_section_data(
        chunk_x: i32,
        chunk_z: i32,
        ground_up_continuous: bool,
        primary_bit_mask: u16,
        has_skylight: bool,
        data: &[u8],
    ) -> Result<Self, CodecError> {
        let expected = Self::expected_data_len(primary_bit_mask, has_skylight, ground_up_continuous);
        if data.len() != expected {
            return Err(CodecError::InvalidChunkDataLength {
                expected,
                actual: data.len(),
            });
        }
        let mut cursor = 0usize;
        let mut sections: Vec<Option<ChunkSection1_8>> = vec![None; 16];

        for bit in 0..16 {
            if (primary_bit_mask & (1u16 << bit)) != 0 {
                let mut blocks = Vec::with_capacity(SECTION_BLOCK_COUNT);
                for _ in 0..SECTION_BLOCK_COUNT {
                    let state = u16::from_le_bytes([data[cursor], data[cursor + 1]]);
                    cursor += 2;
                    blocks.push(state);
                }
                sections[bit] = Some(ChunkSection1_8 {
                    blocks,
                    block_light: Vec::new(),
                    sky_light: None,
                });
            }
        }

        for bit in 0..16 {
            if (primary_bit_mask & (1u16 << bit)) != 0 {
                if let Some(section) = sections[bit].as_mut() {
                    section.block_light = data[cursor..cursor + SECTION_LIGHT_BYTES].to_vec();
                    cursor += SECTION_LIGHT_BYTES;
                }
            }
        }

        if has_skylight {
            for bit in 0..16 {
                if (primary_bit_mask & (1u16 << bit)) != 0 {
                    if let Some(section) = sections[bit].as_mut() {
                        section.sky_light =
                            Some(data[cursor..cursor + SECTION_LIGHT_BYTES].to_vec());
                        cursor += SECTION_LIGHT_BYTES;
                    }
                }
            }
        }

        let biomes = if ground_up_continuous {
            let mut arr = [0u8; CHUNK_BIOME_BYTES];
            arr.copy_from_slice(&data[cursor..cursor + CHUNK_BIOME_BYTES]);
            Some(arr)
        } else {
            None
        };

        Ok(Self {
            chunk_x,
            chunk_z,
            ground_up_continuous,
            primary_bit_mask,
            sections,
            biomes,
        })
    }

    pub fn encode(&self, has_skylight: bool) -> Vec<u8> {
        let data = self.encode_section_data(has_skylight);
        let mut w = PacketWriter::new();
        w.write_i32(self.chunk_x);
        w.write_i32(self.chunk_z);
        w.write_bool(self.ground_up_continuous);
        w.write_u16(self.primary_bit_mask);
        w.write_varint(data.len() as i32);
        w.write_bytes(&data);
        encode_frame(PACKET_ID_MAP_CHUNK, w.as_slice())
    }

    pub fn decode(frame: &[u8], has_skylight: bool) -> Result<Self, CodecError> {
        let (id, payload) = decode_frame(frame)?;
        if id != PACKET_ID_MAP_CHUNK {
            return Err(CodecError::InvalidPacketId {
                expected: PACKET_ID_MAP_CHUNK,
                actual: id,
            });
        }
        let mut r = PacketReader::new(&payload);
        let chunk_x = r.read_i32()?;
        let chunk_z = r.read_i32()?;
        let ground_up_continuous = r.read_bool()?;
        let primary_bit_mask = r.read_u16()?;
        let data_len = r.read_varint()?;
        if data_len < 0 {
            return Err(CodecError::NegativeLength(data_len));
        }
        let data = r.read_exact(data_len as usize)?;
        Self::decode_section_data(
            chunk_x,
            chunk_z,
            ground_up_continuous,
            primary_bit_mask,
            has_skylight,
            data,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapChunkBulk {
    pub sky_light_sent: bool,
    pub columns: Vec<MapChunk>,
}

impl MapChunkBulk {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = PacketWriter::new();
        w.write_bool(self.sky_light_sent);
        w.write_varint(self.columns.len() as i32);
        for col in &self.columns {
            w.write_i32(col.chunk_x);
            w.write_i32(col.chunk_z);
            w.write_u16(col.primary_bit_mask);
        }
        for col in &self.columns {
            let data = col.encode_section_data(self.sky_light_sent);
            w.write_bytes(&data);
        }
        encode_frame(PACKET_ID_MAP_CHUNK_BULK, w.as_slice())
    }

    pub fn decode(frame: &[u8]) -> Result<Self, CodecError> {
        let (id, payload) = decode_frame(frame)?;
        if id != PACKET_ID_MAP_CHUNK_BULK {
            return Err(CodecError::InvalidPacketId {
                expected: PACKET_ID_MAP_CHUNK_BULK,
                actual: id,
            });
        }
        let mut r = PacketReader::new(&payload);
        let sky_light_sent = r.read_bool()?;
        let count = r.read_varint()?;
        if count < 0 {
            return Err(CodecError::NegativeLength(count));
        }
        let mut metas = Vec::with_capacity(count as usize);
        for _ in 0..count {
            let chunk_x = r.read_i32()?;
            let chunk_z = r.read_i32()?;
            let primary_bit_mask = r.read_u16()?;
            metas.push((chunk_x, chunk_z, primary_bit_mask));
        }
        let mut columns = Vec::with_capacity(metas.len());
        for (chunk_x, chunk_z, primary_bit_mask) in metas {
            let len = MapChunk::expected_data_len(primary_bit_mask, sky_light_sent, true);
            let data = r.read_exact(len)?;
            let col = MapChunk::decode_section_data(
                chunk_x,
                chunk_z,
                true,
                primary_bit_mask,
                sky_light_sent,
                data,
            )?;
            columns.push(col);
        }
        Ok(Self {
            sky_light_sent,
            columns,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flattening::legacy_block_state_id;

    #[test]
    fn handshake_login_and_play_packets_roundtrip() {
        let hs = Handshake {
            protocol_version: PROTOCOL_VERSION_1_8_9,
            server_address: "mc.hypixel.net".to_string(),
            server_port: 25565,
            next_state: 2,
        };
        assert_eq!(Handshake::decode(&hs.encode()).unwrap(), hs);

        let ls = LoginStart {
            name: "Player189".to_string(),
        };
        assert_eq!(LoginStart::decode(&ls.encode()).unwrap(), ls);

        let lsucc = LoginSuccess {
            uuid: "069a79f4-44e9-4726-a5be-fca90e38aaf5".to_string(),
            username: "Player189".to_string(),
        };
        assert_eq!(LoginSuccess::decode(&lsucc.encode()).unwrap(), lsucc);

        let ka = KeepAlive {
            keep_alive_id: 987654,
        };
        assert_eq!(KeepAlive::decode(&ka.encode()).unwrap(), ka);

        let chat_c2s = ChatMessageC2S {
            message: "glhf".to_string(),
        };
        assert_eq!(ChatMessageC2S::decode(&chat_c2s.encode()).unwrap(), chat_c2s);

        let chat_s2c = ChatMessageS2C {
            json_data: "{\"text\":\"hello\"}".to_string(),
            position: 0,
        };
        assert_eq!(ChatMessageS2C::decode(&chat_s2c.encode()).unwrap(), chat_s2c);

        let pos = PlayerPosition {
            x: 12.5,
            feet_y: 64.0,
            z: -34.25,
            on_ground: true,
        };
        assert_eq!(PlayerPosition::decode(&pos.encode()).unwrap(), pos);

        let look = PlayerLook {
            yaw: 180.0,
            pitch: -15.5,
            on_ground: false,
        };
        assert_eq!(PlayerLook::decode(&look.encode()).unwrap(), look);

        let pos_look = PlayerPositionAndLook {
            x: 1.0,
            feet_y: 70.5,
            z: -2.0,
            yaw: 90.0,
            pitch: 10.0,
            on_ground: true,
        };
        assert_eq!(
            PlayerPositionAndLook::decode(&pos_look.encode()).unwrap(),
            pos_look
        );

        let attack = UseEntity {
            target: 42,
            action: UseEntityAction::Attack,
        };
        assert_eq!(UseEntity::decode(&attack.encode()).unwrap(), attack);

        let swing = SwingArm;
        assert_eq!(SwingArm::decode(&swing.encode()).unwrap(), swing);

        let held = HeldItemChange { slot: 3 };
        assert_eq!(HeldItemChange::decode(&held.encode()).unwrap(), held);
    }

    #[test]
    fn protocol_47_sword_block_hit_encoding_and_decoding() {
        let diamond_sword = LegacySlot::simple(276, 1, 0);
        let pkt = PlayerBlockPlacement::sword_block_hit(Some(diamond_sword.clone()));
        assert!(pkt.is_sword_block_hit());
        assert_eq!(pkt.location, BlockPos::new(-1, 255, -1));
        assert_eq!(pkt.face, 255);

        let bytes = pkt.encode();
        let (packet_id, _) = decode_frame(&bytes).unwrap();
        assert_eq!(packet_id, PACKET_ID_PLAYER_BLOCK_PLACEMENT);

        let decoded = PlayerBlockPlacement::decode(&bytes).unwrap();
        assert_eq!(decoded, pkt);
        assert!(decoded.is_sword_block_hit());
        assert_eq!(decoded.held_item, Some(diamond_sword));
    }

    #[test]
    fn map_chunk_and_map_chunk_bulk_1_8_9_roundtrip() {
        let mut section0 = ChunkSection1_8::empty(true);
        let red_wool = legacy_block_state_id(35, 14);
        let obsidian = legacy_block_state_id(49, 0);
        section0.set_block(3, 5, 7, red_wool);
        section0.set_block(0, 0, 0, obsidian);
        section0.set_block_light(3, 5, 7, 13);

        let mut sections = vec![None; 16];
        sections[0] = Some(section0);

        let mut biomes = [1u8; CHUNK_BIOME_BYTES];
        biomes[17] = 4;

        let chunk = MapChunk {
            chunk_x: -3,
            chunk_z: 8,
            ground_up_continuous: true,
            primary_bit_mask: 0b0000_0000_0000_0001,
            sections,
            biomes: Some(biomes),
        };

        let encoded = chunk.encode(true);
        let decoded = MapChunk::decode(&encoded, true).unwrap();
        assert_eq!(decoded, chunk);
        let sec = decoded.sections[0].as_ref().unwrap();
        assert_eq!(sec.get_block(3, 5, 7), red_wool);
        assert_eq!(sec.get_block(0, 0, 0), obsidian);
        assert_eq!(sec.get_block_light(3, 5, 7), 13);
        assert_eq!(sec.get_sky_light(3, 5, 7), Some(15));
        assert_eq!(decoded.biomes.unwrap()[17], 4);

        let bulk = MapChunkBulk {
            sky_light_sent: true,
            columns: vec![chunk.clone(), {
                let mut c2 = chunk;
                c2.chunk_x = -2;
                c2
            }],
        };
        let bulk_encoded = bulk.encode();
        let bulk_decoded = MapChunkBulk::decode(&bulk_encoded).unwrap();
        assert_eq!(bulk_decoded, bulk);
        assert_eq!(bulk_decoded.columns.len(), 2);
        assert_eq!(bulk_decoded.columns[1].chunk_x, -2);
    }
}
