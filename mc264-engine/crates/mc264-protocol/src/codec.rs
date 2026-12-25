use std::io::{Read, Write};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ProtoError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("VarInt exceeds 5 bytes")]
    VarIntTooLong,
    #[error("string length {len} exceeds maximum {max}")]
    StringTooLong { len: usize, max: usize },
    #[error("invalid UTF-8 string")]
    InvalidUtf8,
    #[error("invalid protocol version: expected 778, found {0}")]
    WrongProtocol(i32),
    #[error("invalid connection state transition")]
    InvalidTransition,
    #[error("unexpected packet id {0}")]
    InvalidPacketId(i32),
}

pub fn write_varint<W: Write>(w: &mut W, value: i32) -> Result<usize, ProtoError> {
    let mut v = value as u32;
    let mut count = 0;
    loop {
        let mut byte = (v & 0x7F) as u8;
        v >>= 7;
        if v != 0 {
            byte |= 0x80;
        }
        w.write_all(&[byte])?;
        count += 1;
        if v == 0 {
            return Ok(count);
        }
    }
}

pub fn read_varint<R: Read>(r: &mut R) -> Result<i32, ProtoError> {
    let mut num_read = 0u32;
    let mut result = 0u32;
    loop {
        let mut b = [0u8; 1];
        r.read_exact(&mut b)?;
        let val = (b[0] & 0x7F) as u32;
        result |= val << (7 * num_read);
        num_read += 1;
        if num_read > 5 {
            return Err(ProtoError::VarIntTooLong);
        }
        if (b[0] & 0x80) == 0 {
            return Ok(result as i32);
        }
    }
}

pub fn write_string<W: Write>(w: &mut W, s: &str, max_chars: usize) -> Result<(), ProtoError> {
    let char_len = s.chars().count();
    if char_len > max_chars {
        return Err(ProtoError::StringTooLong {
            len: char_len,
            max: max_chars,
        });
    }
    write_varint(w, s.len() as i32)?;
    w.write_all(s.as_bytes())?;
    Ok(())
}

pub fn read_string<R: Read>(r: &mut R, max_chars: usize) -> Result<String, ProtoError> {
    let byte_len = read_varint(r)?.max(0) as usize;
    if byte_len > max_chars * 4 {
        return Err(ProtoError::StringTooLong {
            len: byte_len,
            max: max_chars * 4,
        });
    }
    let mut buf = vec![0u8; byte_len];
    r.read_exact(&mut buf)?;
    let s = String::from_utf8(buf).map_err(|_| ProtoError::InvalidUtf8)?;
    if s.chars().count() > max_chars {
        return Err(ProtoError::StringTooLong {
            len: s.chars().count(),
            max: max_chars,
        });
    }
    Ok(s)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LpVec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl LpVec3 {
    const SCALE: f64 = 8000.0;

    pub fn write<W: Write>(&self, w: &mut W) -> Result<(), ProtoError> {
        let qx = (self.x.clamp(-3.9, 3.9) * Self::SCALE).round() as i16;
        let qy = (self.y.clamp(-3.9, 3.9) * Self::SCALE).round() as i16;
        let qz = (self.z.clamp(-3.9, 3.9) * Self::SCALE).round() as i16;
        w.write_all(&qx.to_be_bytes())?;
        w.write_all(&qy.to_be_bytes())?;
        w.write_all(&qz.to_be_bytes())?;
        Ok(())
    }

    pub fn read<R: Read>(r: &mut R) -> Result<Self, ProtoError> {
        let mut buf = [0u8; 6];
        r.read_exact(&mut buf)?;
        let qx = i16::from_be_bytes([buf[0], buf[1]]) as f64 / Self::SCALE;
        let qy = i16::from_be_bytes([buf[2], buf[3]]) as f64 / Self::SCALE;
        let qz = i16::from_be_bytes([buf[4], buf[5]]) as f64 / Self::SCALE;
        Ok(Self { x: qx, y: qy, z: qz })
    }
}
