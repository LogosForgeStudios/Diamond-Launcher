use crate::codec::{LpVec3, ProtoError, read_string, read_varint, write_string, write_varint};
use mc264_core::PROTOCOL_VERSION;
use std::io::{Read, Write};

pub const MAX_INTENTION_HOST_LEN: usize = 1024;
pub const PLAY_S2C_BUNDLE_DELIMITER_ID: i32 = 0x00;
pub const PLAY_S2C_ADD_ENTITY_MOTION_ID: i32 = 0x02;
pub const PLAY_S2C_ENTITY_POSITION_SYNC_ID: i32 = 0x24;
pub const PLAY_S2C_EXPLODE_ID: i32 = 0x25;
pub const PLAY_S2C_KEEP_ALIVE_ID: i32 = 0x2B;
pub const PLAY_S2C_LEVEL_CHUNK_WITH_LIGHT_ID: i32 = 0x2F;
pub const PLAY_S2C_LIGHT_UPDATE_ID: i32 = 0x32;
pub const PLAY_S2C_SET_ENTITY_DATA_ID: i32 = 0x66;
pub const CONFIG_S2C_KNOWN_PACKS_ID: i32 = 0x0E;
pub const CONFIG_C2S_FINISH_CONFIGURATION_ID: i32 = 0x03;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientIntentionPacket {
    pub protocol_version: i32,
    pub host_name: String,
    pub port: u16,
    pub intention: i32,
}

impl ClientIntentionPacket {
    pub fn write<W: Write>(&self, w: &mut W) -> Result<(), ProtoError> {
        if self.protocol_version != PROTOCOL_VERSION as i32 {
            return Err(ProtoError::WrongProtocol(self.protocol_version));
        }
        write_varint(w, self.protocol_version)?;
        write_string(w, &self.host_name, MAX_INTENTION_HOST_LEN)?;
        w.write_all(&self.port.to_be_bytes())?;
        write_varint(w, self.intention)?;
        Ok(())
    }

    pub fn read<R: Read>(r: &mut R) -> Result<Self, ProtoError> {
        let protocol_version = read_varint(r)?;
        let host_name = read_string(r, MAX_INTENTION_HOST_LEN)?;
        let mut port_b = [0u8; 2];
        r.read_exact(&mut port_b)?;
        let port = u16::from_be_bytes(port_b);
        let intention = read_varint(r)?;
        Ok(Self {
            protocol_version,
            host_name,
            port,
            intention,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownPack {
    pub namespace: String,
    pub id: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownPacksPacket {
    pub packs: Vec<KnownPack>,
}

impl KnownPacksPacket {
    pub fn core_26_4() -> Self {
        Self {
            packs: vec![KnownPack {
                namespace: "minecraft".into(),
                id: "core".into(),
                version: "26.4".into(),
            }],
        }
    }

    pub fn write<W: Write>(&self, w: &mut W) -> Result<(), ProtoError> {
        write_varint(w, CONFIG_S2C_KNOWN_PACKS_ID)?;
        write_varint(w, self.packs.len() as i32)?;
        for p in &self.packs {
            write_string(w, &p.namespace, 256)?;
            write_string(w, &p.id, 256)?;
            write_string(w, &p.version, 256)?;
        }
        Ok(())
    }

    pub fn read<R: Read>(r: &mut R) -> Result<Self, ProtoError> {
        let id = read_varint(r)?;
        assert_eq!(id, CONFIG_S2C_KNOWN_PACKS_ID);
        let count = read_varint(r)?.max(0) as usize;
        let mut packs = Vec::with_capacity(count);
        for _ in 0..count {
            packs.push(KnownPack {
                namespace: read_string(r, 256)?,
                id: read_string(r, 256)?,
                version: read_string(r, 256)?,
            });
        }
        Ok(Self { packs })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeepAlivePacket {
    pub id: i64,
}

impl KeepAlivePacket {
    pub fn write<W: Write>(&self, w: &mut W) -> Result<(), ProtoError> {
        write_varint(w, PLAY_S2C_KEEP_ALIVE_ID)?;
        w.write_all(&self.id.to_be_bytes())?;
        Ok(())
    }

    pub fn read<R: Read>(r: &mut R) -> Result<Self, ProtoError> {
        let pid = read_varint(r)?;
        assert_eq!(pid, PLAY_S2C_KEEP_ALIVE_ID);
        let mut b = [0u8; 8];
        r.read_exact(&mut b)?;
        Ok(Self {
            id: i64::from_be_bytes(b),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClientboundAddEntityMotionPacket {
    pub entity_id: i32,
    pub delta: LpVec3,
}

impl ClientboundAddEntityMotionPacket {
    pub fn write<W: Write>(&self, w: &mut W) -> Result<(), ProtoError> {
        write_varint(w, PLAY_S2C_ADD_ENTITY_MOTION_ID)?;
        write_varint(w, self.entity_id)?;
        self.delta.write(w)
    }

    pub fn read<R: Read>(r: &mut R) -> Result<Self, ProtoError> {
        let packet_id = read_varint(r)?;
        assert_eq!(packet_id, PLAY_S2C_ADD_ENTITY_MOTION_ID);
        let entity_id = read_varint(r)?;
        let delta = LpVec3::read(r)?;
        Ok(Self { entity_id, delta })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClientboundEntityPositionSyncPacket {
    pub entity_id: i32,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub vx: f64,
    pub vy: f64,
    pub vz: f64,
    pub y_rot: f32,
    pub x_rot: f32,
    pub y_head_rot: f32,
    pub on_ground: bool,
}

impl ClientboundEntityPositionSyncPacket {
    pub fn write<W: Write>(&self, w: &mut W) -> Result<(), ProtoError> {
        write_varint(w, PLAY_S2C_ENTITY_POSITION_SYNC_ID)?;
        write_varint(w, self.entity_id)?;
        for v in [self.x, self.y, self.z, self.vx, self.vy, self.vz] {
            w.write_all(&v.to_be_bytes())?;
        }
        for v in [self.y_rot, self.x_rot, self.y_head_rot] {
            w.write_all(&v.to_be_bytes())?;
        }
        w.write_all(&[u8::from(self.on_ground)])?;
        Ok(())
    }

    pub fn read<R: Read>(r: &mut R) -> Result<Self, ProtoError> {
        let pid = read_varint(r)?;
        assert_eq!(pid, PLAY_S2C_ENTITY_POSITION_SYNC_ID);
        let entity_id = read_varint(r)?;
        let mut f64s = [0.0f64; 6];
        for slot in &mut f64s {
            let mut b = [0u8; 8];
            r.read_exact(&mut b)?;
            *slot = f64::from_be_bytes(b);
        }
        let mut f32s = [0.0f32; 3];
        for slot in &mut f32s {
            let mut b = [0u8; 4];
            r.read_exact(&mut b)?;
            *slot = f32::from_be_bytes(b);
        }
        let mut og = [0u8; 1];
        r.read_exact(&mut og)?;
        Ok(Self {
            entity_id,
            x: f64s[0],
            y: f64s[1],
            z: f64s[2],
            vx: f64s[3],
            vy: f64s[4],
            vz: f64s[5],
            y_rot: f32s[0],
            x_rot: f32s[1],
            y_head_rot: f32s[2],
            on_ground: og[0] != 0,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClientboundExplodePacket {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub radius: f32,
    pub block_count: i32,
}

impl ClientboundExplodePacket {
    pub fn write<W: Write>(&self, w: &mut W) -> Result<(), ProtoError> {
        write_varint(w, PLAY_S2C_EXPLODE_ID)?;
        w.write_all(&self.x.to_be_bytes())?;
        w.write_all(&self.y.to_be_bytes())?;
        w.write_all(&self.z.to_be_bytes())?;
        w.write_all(&self.radius.to_be_bytes())?;
        write_varint(w, self.block_count)?;
        Ok(())
    }

    pub fn read<R: Read>(r: &mut R) -> Result<Self, ProtoError> {
        let pid = read_varint(r)?;
        assert_eq!(pid, PLAY_S2C_EXPLODE_ID);
        let mut bx = [0u8; 8];
        let mut by = [0u8; 8];
        let mut bz = [0u8; 8];
        let mut br = [0u8; 4];
        r.read_exact(&mut bx)?;
        r.read_exact(&mut by)?;
        r.read_exact(&mut bz)?;
        r.read_exact(&mut br)?;
        let block_count = read_varint(r)?;
        Ok(Self {
            x: f64::from_be_bytes(bx),
            y: f64::from_be_bytes(by),
            z: f64::from_be_bytes(bz),
            radius: f32::from_be_bytes(br),
            block_count,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelChunkSectionHeader {
    pub non_empty_block_count: i16,
    pub fluid_count: i16,
}

impl LevelChunkSectionHeader {
    pub fn write<W: Write>(&self, w: &mut W) -> Result<(), ProtoError> {
        w.write_all(&self.non_empty_block_count.to_be_bytes())?;
        w.write_all(&self.fluid_count.to_be_bytes())?;
        Ok(())
    }

    pub fn read<R: Read>(r: &mut R) -> Result<Self, ProtoError> {
        let mut b = [0u8; 4];
        r.read_exact(&mut b)?;
        Ok(Self {
            non_empty_block_count: i16::from_be_bytes([b[0], b[1]]),
            fluid_count: i16::from_be_bytes([b[2], b[3]]),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trips_protocol_778_intention_config_and_play_packets() {
        let long_host = "a".repeat(600);
        let pkt = ClientIntentionPacket {
            protocol_version: 778,
            host_name: long_host,
            port: 25565,
            intention: 2,
        };
        let mut buf = Vec::new();
        pkt.write(&mut buf).expect("write 1024-limit intention");
        let parsed = ClientIntentionPacket::read(&mut Cursor::new(&buf)).expect("read intention");
        assert_eq!(parsed, pkt);

        let kp = KnownPacksPacket::core_26_4();
        let mut kbuf = Vec::new();
        kp.write(&mut kbuf).unwrap();
        assert_eq!(KnownPacksPacket::read(&mut Cursor::new(&kbuf)).unwrap(), kp);

        let ka = KeepAlivePacket { id: 0x1122_3344_5566_7788 };
        let mut kabuf = Vec::new();
        ka.write(&mut kabuf).unwrap();
        assert_eq!(KeepAlivePacket::read(&mut Cursor::new(&kabuf)).unwrap(), ka);

        let sync = ClientboundEntityPositionSyncPacket {
            entity_id: 7,
            x: 10.5,
            y: 64.0,
            z: -3.25,
            vx: 0.1,
            vy: -0.05,
            vz: 0.2,
            y_rot: 90.0,
            x_rot: 15.0,
            y_head_rot: 95.0,
            on_ground: true,
        };
        let mut sbuf = Vec::new();
        sync.write(&mut sbuf).unwrap();
        assert_eq!(
            ClientboundEntityPositionSyncPacket::read(&mut Cursor::new(&sbuf)).unwrap(),
            sync
        );

        let explode = ClientboundExplodePacket {
            x: 1.0,
            y: 65.0,
            z: 2.0,
            radius: 4.0,
            block_count: 18,
        };
        let mut ebuf = Vec::new();
        explode.write(&mut ebuf).unwrap();
        assert_eq!(
            ClientboundExplodePacket::read(&mut Cursor::new(&ebuf)).unwrap(),
            explode
        );

        let motion = ClientboundAddEntityMotionPacket {
            entity_id: 42,
            delta: LpVec3 { x: 0.25, y: 0.5, z: -0.125 },
        };
        let mut mbuf = Vec::new();
        motion.write(&mut mbuf).expect("write motion");
        let mparsed = ClientboundAddEntityMotionPacket::read(&mut Cursor::new(&mbuf)).unwrap();
        assert_eq!(mparsed.entity_id, 42);
        assert!((mparsed.delta.y - 0.5).abs() < 0.001);

        let hdr = LevelChunkSectionHeader {
            non_empty_block_count: 1024,
            fluid_count: 64,
        };
        let mut hbuf = Vec::new();
        hdr.write(&mut hbuf).unwrap();
        assert_eq!(hbuf.len(), 4);
        assert_eq!(LevelChunkSectionHeader::read(&mut Cursor::new(&hbuf)).unwrap(), hdr);
    }
}
