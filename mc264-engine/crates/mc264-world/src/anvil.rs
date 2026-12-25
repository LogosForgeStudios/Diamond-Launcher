use crate::nbt::{NbtCompound, NbtError, NbtTag};
use flate2::read::{GzDecoder, ZlibDecoder};
use flate2::write::{GzEncoder, ZlibEncoder};
use flate2::Compression;
use std::io::{Read, Write};
use thiserror::Error;

pub const SECTOR_BYTES: usize = 4096;
pub const HEADER_BYTES: usize = 8192;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum CompressionType {
    GZip = 1,
    Zlib = 2,
    None = 3,
    Lz4 = 4,
}

#[derive(Debug, Error)]
pub enum AnvilError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("NBT error: {0}")]
    Nbt(#[from] NbtError),
    #[error("region buffer too small (must be at least 8192 bytes)")]
    BufferTooSmall,
    #[error("unsupported compression type: {0}")]
    UnsupportedCompression(u8),
    #[error("chunk ({0}, {1}) not present in region")]
    ChunkMissing(u8, u8),
}

pub struct RegionFile {
    locations: [u32; 1024],
    timestamps: [u32; 1024],
    sectors: Vec<[u8; SECTOR_BYTES]>,
}

impl Default for RegionFile {
    fn default() -> Self {
        Self::new()
    }
}

impl RegionFile {
    pub fn new() -> Self {
        Self {
            locations: [0u32; 1024],
            timestamps: [0u32; 1024],
            sectors: Vec::new(),
        }
    }

    #[inline]
    fn slot(local_x: u8, local_z: u8) -> usize {
        ((local_x as usize) & 31) + (((local_z as usize) & 31) * 32)
    }

    pub fn write_chunk(
        &mut self,
        local_x: u8,
        local_z: u8,
        compression: CompressionType,
        timestamp: u32,
        nbt: &NbtCompound,
    ) -> Result<(), AnvilError> {
        let raw_nbt = NbtTag::write_root_compound("", nbt)?;
        let payload = match compression {
            CompressionType::GZip => {
                let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                enc.write_all(&raw_nbt)?;
                enc.finish()?
            }
            CompressionType::Zlib => {
                let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                enc.write_all(&raw_nbt)?;
                enc.finish()?
            }
            CompressionType::None => raw_nbt,
            CompressionType::Lz4 => return Err(AnvilError::UnsupportedCompression(4)),
        };

        let length_field = (payload.len() + 1) as u32;
        let total_len = 4 + 1 + payload.len();
        let sector_count = total_len.div_ceil(SECTOR_BYTES);
        let start_sector = 2 + self.sectors.len();

        let mut framed = Vec::with_capacity(sector_count * SECTOR_BYTES);
        framed.extend_from_slice(&length_field.to_be_bytes());
        framed.push(compression as u8);
        framed.extend_from_slice(&payload);
        framed.resize(sector_count * SECTOR_BYTES, 0u8);

        for chunk_slice in framed.chunks_exact(SECTOR_BYTES) {
            let mut sec = [0u8; SECTOR_BYTES];
            sec.copy_from_slice(chunk_slice);
            self.sectors.push(sec);
        }

        let idx = Self::slot(local_x, local_z);
        self.locations[idx] = ((start_sector as u32) << 8) | ((sector_count as u32) & 0xFF);
        self.timestamps[idx] = timestamp;
        Ok(())
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(HEADER_BYTES + self.sectors.len() * SECTOR_BYTES);
        for &loc in &self.locations {
            out.extend_from_slice(&loc.to_be_bytes());
        }
        for &ts in &self.timestamps {
            out.extend_from_slice(&ts.to_be_bytes());
        }
        for sec in &self.sectors {
            out.extend_from_slice(sec);
        }
        out
    }

    pub fn read_chunk_from_bytes(
        bytes: &[u8],
        local_x: u8,
        local_z: u8,
    ) -> Result<NbtCompound, AnvilError> {
        if bytes.len() < HEADER_BYTES {
            return Err(AnvilError::BufferTooSmall);
        }
        let idx = Self::slot(local_x, local_z);
        let loc_off = idx * 4;
        let loc = u32::from_be_bytes([
            bytes[loc_off],
            bytes[loc_off + 1],
            bytes[loc_off + 2],
            bytes[loc_off + 3],
        ]);
        if loc == 0 {
            return Err(AnvilError::ChunkMissing(local_x, local_z));
        }
        let sector_offset = (loc >> 8) as usize;
        let byte_offset = sector_offset * SECTOR_BYTES;
        if byte_offset + 5 > bytes.len() {
            return Err(AnvilError::BufferTooSmall);
        }
        let length = u32::from_be_bytes([
            bytes[byte_offset],
            bytes[byte_offset + 1],
            bytes[byte_offset + 2],
            bytes[byte_offset + 3],
        ]) as usize;
        let comp = bytes[byte_offset + 4];
        let payload = &bytes[byte_offset + 5..byte_offset + 4 + length];
        let raw_nbt = match comp {
            1 => {
                let mut dec = GzDecoder::new(payload);
                let mut out = Vec::new();
                dec.read_to_end(&mut out)?;
                out
            }
            2 => {
                let mut dec = ZlibDecoder::new(payload);
                let mut out = Vec::new();
                dec.read_to_end(&mut out)?;
                out
            }
            3 => payload.to_vec(),
            other => return Err(AnvilError::UnsupportedCompression(other)),
        };
        let (_, compound) = NbtTag::read_root_compound(&raw_nbt)?;
        Ok(compound)
    }
}
