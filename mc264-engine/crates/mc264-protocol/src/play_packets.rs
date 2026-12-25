use crate::codec::{ProtoError, read_string, read_varint, write_string, write_varint};
use std::io::{Read, Write};

pub const PLAY_S2C_BUNDLE_DELIMITER_ID: i32 = 0x00;
pub const PLAY_C2S_CHAT_ID: i32 = 0x07;
pub const PLAY_C2S_CONTAINER_CLICK_ID: i32 = 0x11;
pub const PLAY_C2S_MOVE_PLAYER_POS_ROT_ID: i32 = 0x1D;
pub const PLAY_S2C_LEVEL_CHUNK_WITH_LIGHT_ID: i32 = 0x2F;
pub const PLAY_S2C_LIGHT_UPDATE_ID: i32 = 0x32;
pub const PLAY_S2C_SET_ENTITY_DATA_ID: i32 = 0x66;
pub const CONFIG_S2C_TRANSFER_ID: i32 = 0x0B;

#[derive(Debug, Clone, PartialEq)]
pub struct ServerboundMovePlayerPosRotPacket {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub y_rot: f32,
    pub x_rot: f32,
    pub flags: u8,
}

impl ServerboundMovePlayerPosRotPacket {
    pub fn write<W: Write>(&self, w: &mut W) -> Result<(), ProtoError> {
        write_varint(w, PLAY_C2S_MOVE_PLAYER_POS_ROT_ID)?;
        w.write_all(&self.x.to_be_bytes())?;
        w.write_all(&self.y.to_be_bytes())?;
        w.write_all(&self.z.to_be_bytes())?;
        w.write_all(&self.y_rot.to_be_bytes())?;
        w.write_all(&self.x_rot.to_be_bytes())?;
        w.write_all(&[self.flags])?;
        Ok(())
    }

    pub fn read<R: Read>(r: &mut R) -> Result<Self, ProtoError> {
        let pid = read_varint(r)?;
        if pid != PLAY_C2S_MOVE_PLAYER_POS_ROT_ID {
            return Err(ProtoError::InvalidPacketId(pid));
        }
        let mut d = [0u8; 24];
        let mut f = [0u8; 8];
        let mut fl = [0u8; 1];
        r.read_exact(&mut d)?;
        r.read_exact(&mut f)?;
        r.read_exact(&mut fl)?;
        Ok(Self {
            x: f64::from_be_bytes(d[0..8].try_into().unwrap()),
            y: f64::from_be_bytes(d[8..16].try_into().unwrap()),
            z: f64::from_be_bytes(d[16..24].try_into().unwrap()),
            y_rot: f32::from_be_bytes(f[0..4].try_into().unwrap()),
            x_rot: f32::from_be_bytes(f[4..8].try_into().unwrap()),
            flags: fl[0],
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerboundChatPacket {
    pub message: String,
    pub timestamp_ms: i64,
    pub salt: i64,
}

impl ServerboundChatPacket {
    pub fn write<W: Write>(&self, w: &mut W) -> Result<(), ProtoError> {
        write_varint(w, PLAY_C2S_CHAT_ID)?;
        write_string(w, &self.message, 256)?;
        w.write_all(&self.timestamp_ms.to_be_bytes())?;
        w.write_all(&self.salt.to_be_bytes())?;
        Ok(())
    }

    pub fn read<R: Read>(r: &mut R) -> Result<Self, ProtoError> {
        let pid = read_varint(r)?;
        if pid != PLAY_C2S_CHAT_ID {
            return Err(ProtoError::InvalidPacketId(pid));
        }
        let message = read_string(r, 256)?;
        let mut b = [0u8; 16];
        r.read_exact(&mut b)?;
        Ok(Self {
            message,
            timestamp_ms: i64::from_be_bytes(b[0..8].try_into().unwrap()),
            salt: i64::from_be_bytes(b[8..16].try_into().unwrap()),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientboundTransferPacket {
    pub host: String,
    pub port: i32,
    pub properties: Vec<(String, String)>,
}

impl ClientboundTransferPacket {
    pub fn write<W: Write>(&self, w: &mut W) -> Result<(), ProtoError> {
        write_varint(w, CONFIG_S2C_TRANSFER_ID)?;
        write_string(w, &self.host, 1024)?;
        write_varint(w, self.port)?;
        write_varint(w, self.properties.len() as i32)?;
        for (k, v) in &self.properties {
            write_string(w, k, 256)?;
            write_string(w, v, 1024)?;
        }
        Ok(())
    }

    pub fn read<R: Read>(r: &mut R) -> Result<Self, ProtoError> {
        let pid = read_varint(r)?;
        if pid != CONFIG_S2C_TRANSFER_ID {
            return Err(ProtoError::InvalidPacketId(pid));
        }
        let host = read_string(r, 1024)?;
        let port = read_varint(r)?;
        let len = read_varint(r)?.max(0) as usize;
        let mut properties = Vec::with_capacity(len);
        for _ in 0..len {
            let k = read_string(r, 256)?;
            let v = read_string(r, 1024)?;
            properties.push((k, v));
        }
        Ok(Self {
            host,
            port,
            properties,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientboundBundleDelimiterPacket;

impl ClientboundBundleDelimiterPacket {
    pub fn write<W: Write>(&self, w: &mut W) -> Result<(), ProtoError> {
        write_varint(w, PLAY_S2C_BUNDLE_DELIMITER_ID)?;
        Ok(())
    }

    pub fn read<R: Read>(r: &mut R) -> Result<Self, ProtoError> {
        let pid = read_varint(r)?;
        if pid != PLAY_S2C_BUNDLE_DELIMITER_ID {
            return Err(ProtoError::InvalidPacketId(pid));
        }
        Ok(Self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LightUpdateData {
    pub sky_y_mask: Vec<u64>,
    pub block_y_mask: Vec<u64>,
    pub empty_sky_y_mask: Vec<u64>,
    pub empty_block_y_mask: Vec<u64>,
    pub sky_updates: Vec<Vec<u8>>,
    pub block_updates: Vec<Vec<u8>>,
}

impl LightUpdateData {
    fn write_bitset<W: Write>(w: &mut W, bits: &[u64]) -> Result<(), ProtoError> {
        write_varint(w, bits.len() as i32)?;
        for &word in bits {
            w.write_all(&word.to_be_bytes())?;
        }
        Ok(())
    }

    fn read_bitset<R: Read>(r: &mut R) -> Result<Vec<u64>, ProtoError> {
        let len = read_varint(r)?.max(0) as usize;
        let mut out = Vec::with_capacity(len);
        let mut buf = [0u8; 8];
        for _ in 0..len {
            r.read_exact(&mut buf)?;
            out.push(u64::from_be_bytes(buf));
        }
        Ok(out)
    }

    fn write_arrays<W: Write>(w: &mut W, arrays: &[Vec<u8>]) -> Result<(), ProtoError> {
        write_varint(w, arrays.len() as i32)?;
        for arr in arrays {
            write_varint(w, arr.len() as i32)?;
            w.write_all(arr)?;
        }
        Ok(())
    }

    fn read_arrays<R: Read>(r: &mut R) -> Result<Vec<Vec<u8>>, ProtoError> {
        let count = read_varint(r)?.max(0) as usize;
        let mut out = Vec::with_capacity(count);
        for _ in 0..count {
            let len = read_varint(r)?.max(0) as usize;
            let mut bytes = vec![0u8; len];
            r.read_exact(&mut bytes)?;
            out.push(bytes);
        }
        Ok(out)
    }

    pub fn write<W: Write>(&self, w: &mut W) -> Result<(), ProtoError> {
        Self::write_bitset(w, &self.sky_y_mask)?;
        Self::write_bitset(w, &self.block_y_mask)?;
        Self::write_bitset(w, &self.empty_sky_y_mask)?;
        Self::write_bitset(w, &self.empty_block_y_mask)?;
        Self::write_arrays(w, &self.sky_updates)?;
        Self::write_arrays(w, &self.block_updates)?;
        Ok(())
    }

    pub fn read<R: Read>(r: &mut R) -> Result<Self, ProtoError> {
        Ok(Self {
            sky_y_mask: Self::read_bitset(r)?,
            block_y_mask: Self::read_bitset(r)?,
            empty_sky_y_mask: Self::read_bitset(r)?,
            empty_block_y_mask: Self::read_bitset(r)?,
            sky_updates: Self::read_arrays(r)?,
            block_updates: Self::read_arrays(r)?,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientboundLightUpdatePacket {
    pub chunk_x: i32,
    pub chunk_z: i32,
    pub light: LightUpdateData,
}

impl ClientboundLightUpdatePacket {
    pub fn write<W: Write>(&self, w: &mut W) -> Result<(), ProtoError> {
        write_varint(w, PLAY_S2C_LIGHT_UPDATE_ID)?;
        write_varint(w, self.chunk_x)?;
        write_varint(w, self.chunk_z)?;
        self.light.write(w)
    }

    pub fn read<R: Read>(r: &mut R) -> Result<Self, ProtoError> {
        let pid = read_varint(r)?;
        if pid != PLAY_S2C_LIGHT_UPDATE_ID {
            return Err(ProtoError::InvalidPacketId(pid));
        }
        let chunk_x = read_varint(r)?;
        let chunk_z = read_varint(r)?;
        let light = LightUpdateData::read(r)?;
        Ok(Self {
            chunk_x,
            chunk_z,
            light,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientboundLevelChunkWithLightPacket {
    pub chunk_x: i32,
    pub chunk_z: i32,
    pub heightmaps: Vec<(i32, Vec<u64>)>,
    pub section_data: Vec<u8>,
    pub light: LightUpdateData,
}

impl ClientboundLevelChunkWithLightPacket {
    pub fn write<W: Write>(&self, w: &mut W) -> Result<(), ProtoError> {
        write_varint(w, PLAY_S2C_LEVEL_CHUNK_WITH_LIGHT_ID)?;
        w.write_all(&self.chunk_x.to_be_bytes())?;
        w.write_all(&self.chunk_z.to_be_bytes())?;
        write_varint(w, self.heightmaps.len() as i32)?;
        for (hm_type, longs) in &self.heightmaps {
            write_varint(w, *hm_type)?;
            LightUpdateData::write_bitset(w, longs)?;
        }
        write_varint(w, self.section_data.len() as i32)?;
        w.write_all(&self.section_data)?;
        write_varint(w, 0)?; // block entities count
        self.light.write(w)
    }

    pub fn read<R: Read>(r: &mut R) -> Result<Self, ProtoError> {
        let pid = read_varint(r)?;
        if pid != PLAY_S2C_LEVEL_CHUNK_WITH_LIGHT_ID {
            return Err(ProtoError::InvalidPacketId(pid));
        }
        let mut xz = [0u8; 8];
        r.read_exact(&mut xz)?;
        let chunk_x = i32::from_be_bytes(xz[0..4].try_into().unwrap());
        let chunk_z = i32::from_be_bytes(xz[4..8].try_into().unwrap());
        let hm_count = read_varint(r)?.max(0) as usize;
        let mut heightmaps = Vec::with_capacity(hm_count);
        for _ in 0..hm_count {
            let hm_type = read_varint(r)?;
            let longs = LightUpdateData::read_bitset(r)?;
            heightmaps.push((hm_type, longs));
        }
        let data_len = read_varint(r)?.max(0) as usize;
        let mut section_data = vec![0u8; data_len];
        r.read_exact(&mut section_data)?;
        let _block_entities = read_varint(r)?;
        let light = LightUpdateData::read(r)?;
        Ok(Self {
            chunk_x,
            chunk_z,
            heightmaps,
            section_data,
            light,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum EntityDataValue {
    Byte(i8),
    VarInt(i32),
    Float(f32),
    String(String),
    Boolean(bool),
}

#[derive(Debug, Clone, PartialEq)]
pub struct EntityDataEntry {
    pub index: u8,
    pub value: EntityDataValue,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClientboundSetEntityDataPacket {
    pub entity_id: i32,
    pub entries: Vec<EntityDataEntry>,
}

impl ClientboundSetEntityDataPacket {
    pub fn write<W: Write>(&self, w: &mut W) -> Result<(), ProtoError> {
        write_varint(w, PLAY_S2C_SET_ENTITY_DATA_ID)?;
        write_varint(w, self.entity_id)?;
        for e in &self.entries {
            w.write_all(&[e.index])?;
            match &e.value {
                EntityDataValue::Byte(v) => {
                    write_varint(w, 0)?;
                    w.write_all(&[*v as u8])?;
                }
                EntityDataValue::VarInt(v) => {
                    write_varint(w, 1)?;
                    write_varint(w, *v)?;
                }
                EntityDataValue::Float(v) => {
                    write_varint(w, 3)?;
                    w.write_all(&v.to_be_bytes())?;
                }
                EntityDataValue::String(s) => {
                    write_varint(w, 4)?;
                    write_string(w, s, 32767)?;
                }
                EntityDataValue::Boolean(b) => {
                    write_varint(w, 8)?;
                    w.write_all(&[u8::from(*b)])?;
                }
            }
        }
        w.write_all(&[0xFF])?;
        Ok(())
    }

    pub fn read<R: Read>(r: &mut R) -> Result<Self, ProtoError> {
        let pid = read_varint(r)?;
        if pid != PLAY_S2C_SET_ENTITY_DATA_ID {
            return Err(ProtoError::InvalidPacketId(pid));
        }
        let entity_id = read_varint(r)?;
        let mut entries = Vec::new();
        loop {
            let mut idx = [0u8; 1];
            r.read_exact(&mut idx)?;
            if idx[0] == 0xFF {
                break;
            }
            let kind = read_varint(r)?;
            let value = match kind {
                0 => {
                    let mut b = [0u8; 1];
                    r.read_exact(&mut b)?;
                    EntityDataValue::Byte(b[0] as i8)
                }
                1 => EntityDataValue::VarInt(read_varint(r)?),
                3 => {
                    let mut b = [0u8; 4];
                    r.read_exact(&mut b)?;
                    EntityDataValue::Float(f32::from_be_bytes(b))
                }
                4 => EntityDataValue::String(read_string(r, 32767)?),
                8 => {
                    let mut b = [0u8; 1];
                    r.read_exact(&mut b)?;
                    EntityDataValue::Boolean(b[0] != 0)
                }
                other => return Err(ProtoError::InvalidPacketId(other)),
            };
            entries.push(EntityDataEntry {
                index: idx[0],
                value,
            });
        }
        Ok(Self { entity_id, entries })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerboundContainerClickPacket {
    pub container_id: i32,
    pub state_id: i32,
    pub slot: i16,
    pub button: i8,
    pub mode: i32,
    pub changed_slots: Vec<(i16, i32)>,
}

impl ServerboundContainerClickPacket {
    pub fn write<W: Write>(&self, w: &mut W) -> Result<(), ProtoError> {
        write_varint(w, PLAY_C2S_CONTAINER_CLICK_ID)?;
        write_varint(w, self.container_id)?;
        write_varint(w, self.state_id)?;
        w.write_all(&self.slot.to_be_bytes())?;
        w.write_all(&[self.button as u8])?;
        write_varint(w, self.mode)?;
        write_varint(w, self.changed_slots.len() as i32)?;
        for &(slot, item_hash) in &self.changed_slots {
            w.write_all(&slot.to_be_bytes())?;
            write_varint(w, item_hash)?;
        }
        Ok(())
    }

    pub fn read<R: Read>(r: &mut R) -> Result<Self, ProtoError> {
        let pid = read_varint(r)?;
        if pid != PLAY_C2S_CONTAINER_CLICK_ID {
            return Err(ProtoError::InvalidPacketId(pid));
        }
        let container_id = read_varint(r)?;
        let state_id = read_varint(r)?;
        let mut s = [0u8; 2];
        let mut b = [0u8; 1];
        r.read_exact(&mut s)?;
        r.read_exact(&mut b)?;
        let mode = read_varint(r)?;
        let count = read_varint(r)?.max(0) as usize;
        let mut changed_slots = Vec::with_capacity(count);
        for _ in 0..count {
            let mut cs = [0u8; 2];
            r.read_exact(&mut cs)?;
            let hash = read_varint(r)?;
            changed_slots.push((i16::from_be_bytes(cs), hash));
        }
        Ok(Self {
            container_id,
            state_id,
            slot: i16::from_be_bytes(s),
            button: b[0] as i8,
            mode,
            changed_slots,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModListPayload {
    pub mods: Vec<(String, String)>,
}

impl ModListPayload {
    pub const CHANNEL: &'static str = "minecraft:mod_list";

    pub fn write<W: Write>(&self, w: &mut W) -> Result<(), ProtoError> {
        write_varint(w, self.mods.len() as i32)?;
        for (mod_id, version) in &self.mods {
            write_string(w, mod_id, 128)?;
            write_string(w, version, 128)?;
        }
        Ok(())
    }

    pub fn read<R: Read>(r: &mut R) -> Result<Self, ProtoError> {
        let count = read_varint(r)?.max(0) as usize;
        let mut mods = Vec::with_capacity(count);
        for _ in 0..count {
            let id = read_string(r, 128)?;
            let ver = read_string(r, 128)?;
            mods.push((id, ver));
        }
        Ok(Self { mods })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trips_move_chat_and_26_4_transfer_with_properties() {
        let mv = ServerboundMovePlayerPosRotPacket {
            x: 12.5,
            y: 64.0,
            z: -8.25,
            y_rot: 180.0,
            x_rot: -10.0,
            flags: 1,
        };
        let mut buf = Vec::new();
        mv.write(&mut buf).unwrap();
        assert_eq!(
            ServerboundMovePlayerPosRotPacket::read(&mut Cursor::new(&buf)).unwrap(),
            mv
        );

        let chat = ServerboundChatPacket {
            message: "Exploring Ice Caves in 26.4!".into(),
            timestamp_ms: 1_765_600_000_000,
            salt: 42,
        };
        let mut cbuf = Vec::new();
        chat.write(&mut cbuf).unwrap();
        assert_eq!(
            ServerboundChatPacket::read(&mut Cursor::new(&cbuf)).unwrap(),
            chat
        );

        let tr = ClientboundTransferPacket {
            host: "ice.diamond.gg".into(),
            port: 25565,
            properties: vec![("region".into(), "in-wb".into())],
        };
        let mut tbuf = Vec::new();
        tr.write(&mut tbuf).unwrap();
        assert_eq!(
            ClientboundTransferPacket::read(&mut Cursor::new(&tbuf)).unwrap(),
            tr
        );
    }

    #[test]
    fn round_trips_chunk_light_entity_data_bundle_container_and_mod_list() {
        let mut bbuf = Vec::new();
        ClientboundBundleDelimiterPacket.write(&mut bbuf).unwrap();
        assert_eq!(
            ClientboundBundleDelimiterPacket::read(&mut Cursor::new(&bbuf)).unwrap(),
            ClientboundBundleDelimiterPacket
        );

        let light = LightUpdateData {
            sky_y_mask: vec![0b1111],
            block_y_mask: vec![0b0011],
            empty_sky_y_mask: vec![0],
            empty_block_y_mask: vec![0],
            sky_updates: vec![vec![0xFF; 2048]],
            block_updates: vec![vec![0x77; 2048]],
        };
        let light_pkt = ClientboundLightUpdatePacket {
            chunk_x: -4,
            chunk_z: 19,
            light: light.clone(),
        };
        let mut lbuf = Vec::new();
        light_pkt.write(&mut lbuf).unwrap();
        assert_eq!(
            ClientboundLightUpdatePacket::read(&mut Cursor::new(&lbuf)).unwrap(),
            light_pkt
        );

        let chunk_pkt = ClientboundLevelChunkWithLightPacket {
            chunk_x: 0,
            chunk_z: -2,
            heightmaps: vec![(1, vec![0x1234_5678_9ABC_DEF0; 37])],
            section_data: vec![1, 2, 3, 4, 5],
            light,
        };
        let mut chbuf = Vec::new();
        chunk_pkt.write(&mut chbuf).unwrap();
        assert_eq!(
            ClientboundLevelChunkWithLightPacket::read(&mut Cursor::new(&chbuf)).unwrap(),
            chunk_pkt
        );

        let edata = ClientboundSetEntityDataPacket {
            entity_id: 404,
            entries: vec![
                EntityDataEntry {
                    index: 0,
                    value: EntityDataValue::Byte(0x20),
                },
                EntityDataEntry {
                    index: 7,
                    value: EntityDataValue::VarInt(140),
                },
                EntityDataEntry {
                    index: 9,
                    value: EntityDataValue::Float(18.5),
                },
                EntityDataEntry {
                    index: 2,
                    value: EntityDataValue::String("Frostbite".into()),
                },
                EntityDataEntry {
                    index: 5,
                    value: EntityDataValue::Boolean(true),
                },
            ],
        };
        let mut ebuf = Vec::new();
        edata.write(&mut ebuf).unwrap();
        assert_eq!(
            ClientboundSetEntityDataPacket::read(&mut Cursor::new(&ebuf)).unwrap(),
            edata
        );

        let click = ServerboundContainerClickPacket {
            container_id: 2,
            state_id: 14,
            slot: 36,
            button: 0,
            mode: 0,
            changed_slots: vec![(36, 98765)],
        };
        let mut clbuf = Vec::new();
        click.write(&mut clbuf).unwrap();
        assert_eq!(
            ServerboundContainerClickPacket::read(&mut Cursor::new(&clbuf)).unwrap(),
            click
        );

        let mods = ModListPayload {
            mods: vec![("minecraft".into(), "26.4".into())],
        };
        let mut mbuf = Vec::new();
        mods.write(&mut mbuf).unwrap();
        assert_eq!(ModListPayload::read(&mut Cursor::new(&mbuf)).unwrap(), mods);
    }
}
