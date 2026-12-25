use std::collections::BTreeMap;
use std::io::{Cursor, Read, Write};
use thiserror::Error;

pub type NbtCompound = BTreeMap<String, NbtTag>;

#[derive(Debug, Error)]
pub enum NbtError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid NBT tag id: {0}")]
    InvalidTag(u8),
    #[error("invalid UTF-8 string in NBT")]
    InvalidUtf8,
    #[error("root NBT tag must be Compound (10), found {0}")]
    NonCompoundRoot(u8),
}

#[derive(Debug, Clone, PartialEq)]
pub enum NbtTag {
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    ByteArray(Vec<i8>),
    String(String),
    List(u8, Vec<NbtTag>),
    Compound(NbtCompound),
    IntArray(Vec<i32>),
    LongArray(Vec<i64>),
}

impl NbtTag {
    pub fn type_id(&self) -> u8 {
        match self {
            NbtTag::Byte(_) => 1,
            NbtTag::Short(_) => 2,
            NbtTag::Int(_) => 3,
            NbtTag::Long(_) => 4,
            NbtTag::Float(_) => 5,
            NbtTag::Double(_) => 6,
            NbtTag::ByteArray(_) => 7,
            NbtTag::String(_) => 8,
            NbtTag::List(_, _) => 9,
            NbtTag::Compound(_) => 10,
            NbtTag::IntArray(_) => 11,
            NbtTag::LongArray(_) => 12,
        }
    }

    pub fn write_root_compound(root_name: &str, map: &NbtCompound) -> Result<Vec<u8>, NbtError> {
        let mut out = Vec::new();
        out.write_all(&[10u8])?;
        write_string(&mut out, root_name)?;
        write_compound_body(&mut out, map)?;
        Ok(out)
    }

    pub fn read_root_compound(bytes: &[u8]) -> Result<(String, NbtCompound), NbtError> {
        let mut cur = Cursor::new(bytes);
        let tag_id = read_u8(&mut cur)?;
        if tag_id != 10 {
            return Err(NbtError::NonCompoundRoot(tag_id));
        }
        let name = read_string(&mut cur)?;
        let map = read_compound_body(&mut cur)?;
        Ok((name, map))
    }
}

fn read_u8<R: Read>(r: &mut R) -> Result<u8, NbtError> {
    let mut b = [0u8; 1];
    r.read_exact(&mut b)?;
    Ok(b[0])
}

fn read_i16<R: Read>(r: &mut R) -> Result<i16, NbtError> {
    let mut b = [0u8; 2];
    r.read_exact(&mut b)?;
    Ok(i16::from_be_bytes(b))
}

fn read_i32<R: Read>(r: &mut R) -> Result<i32, NbtError> {
    let mut b = [0u8; 4];
    r.read_exact(&mut b)?;
    Ok(i32::from_be_bytes(b))
}

fn read_i64<R: Read>(r: &mut R) -> Result<i64, NbtError> {
    let mut b = [0u8; 8];
    r.read_exact(&mut b)?;
    Ok(i64::from_be_bytes(b))
}

fn read_string<R: Read>(r: &mut R) -> Result<String, NbtError> {
    let mut len_b = [0u8; 2];
    r.read_exact(&mut len_b)?;
    let len = u16::from_be_bytes(len_b) as usize;
    let mut buf = vec![0u8; len];
    r.read_exact(&mut buf)?;
    String::from_utf8(buf).map_err(|_| NbtError::InvalidUtf8)
}

fn write_string<W: Write>(w: &mut W, s: &str) -> Result<(), NbtError> {
    let bytes = s.as_bytes();
    w.write_all(&(bytes.len() as u16).to_be_bytes())?;
    w.write_all(bytes)?;
    Ok(())
}

fn read_compound_body<R: Read>(r: &mut R) -> Result<NbtCompound, NbtError> {
    let mut map = BTreeMap::new();
    loop {
        let tag_id = read_u8(r)?;
        if tag_id == 0 {
            break;
        }
        let key = read_string(r)?;
        let val = read_payload(r, tag_id)?;
        map.insert(key, val);
    }
    Ok(map)
}

fn write_compound_body<W: Write>(w: &mut W, map: &NbtCompound) -> Result<(), NbtError> {
    for (k, v) in map {
        w.write_all(&[v.type_id()])?;
        write_string(w, k)?;
        write_payload(w, v)?;
    }
    w.write_all(&[0u8])?;
    Ok(())
}

fn read_payload<R: Read>(r: &mut R, tag_id: u8) -> Result<NbtTag, NbtError> {
    match tag_id {
        1 => Ok(NbtTag::Byte(read_u8(r)? as i8)),
        2 => Ok(NbtTag::Short(read_i16(r)?)),
        3 => Ok(NbtTag::Int(read_i32(r)?)),
        4 => Ok(NbtTag::Long(read_i64(r)?)),
        5 => Ok(NbtTag::Float(f32::from_bits(read_i32(r)? as u32))),
        6 => Ok(NbtTag::Double(f64::from_bits(read_i64(r)? as u64))),
        7 => {
            let len = read_i32(r)?.max(0) as usize;
            let mut buf = vec![0u8; len];
            r.read_exact(&mut buf)?;
            Ok(NbtTag::ByteArray(buf.into_iter().map(|b| b as i8).collect()))
        }
        8 => Ok(NbtTag::String(read_string(r)?)),
        9 => {
            let elem_id = read_u8(r)?;
            let len = read_i32(r)?.max(0) as usize;
            let mut items = Vec::with_capacity(len);
            for _ in 0..len {
                items.push(read_payload(r, elem_id)?);
            }
            Ok(NbtTag::List(elem_id, items))
        }
        10 => Ok(NbtTag::Compound(read_compound_body(r)?)),
        11 => {
            let len = read_i32(r)?.max(0) as usize;
            let mut items = Vec::with_capacity(len);
            for _ in 0..len {
                items.push(read_i32(r)?);
            }
            Ok(NbtTag::IntArray(items))
        }
        12 => {
            let len = read_i32(r)?.max(0) as usize;
            let mut items = Vec::with_capacity(len);
            for _ in 0..len {
                items.push(read_i64(r)?);
            }
            Ok(NbtTag::LongArray(items))
        }
        other => Err(NbtError::InvalidTag(other)),
    }
}

fn write_payload<W: Write>(w: &mut W, tag: &NbtTag) -> Result<(), NbtError> {
    match tag {
        NbtTag::Byte(v) => w.write_all(&[*v as u8])?,
        NbtTag::Short(v) => w.write_all(&v.to_be_bytes())?,
        NbtTag::Int(v) => w.write_all(&v.to_be_bytes())?,
        NbtTag::Long(v) => w.write_all(&v.to_be_bytes())?,
        NbtTag::Float(v) => w.write_all(&v.to_bits().to_be_bytes())?,
        NbtTag::Double(v) => w.write_all(&v.to_bits().to_be_bytes())?,
        NbtTag::ByteArray(arr) => {
            w.write_all(&(arr.len() as i32).to_be_bytes())?;
            for &b in arr {
                w.write_all(&[b as u8])?;
            }
        }
        NbtTag::String(s) => write_string(w, s)?,
        NbtTag::List(elem_id, items) => {
            w.write_all(&[*elem_id])?;
            w.write_all(&(items.len() as i32).to_be_bytes())?;
            for item in items {
                write_payload(w, item)?;
            }
        }
        NbtTag::Compound(map) => write_compound_body(w, map)?,
        NbtTag::IntArray(arr) => {
            w.write_all(&(arr.len() as i32).to_be_bytes())?;
            for &v in arr {
                w.write_all(&v.to_be_bytes())?;
            }
        }
        NbtTag::LongArray(arr) => {
            w.write_all(&(arr.len() as i32).to_be_bytes())?;
            for &v in arr {
                w.write_all(&v.to_be_bytes())?;
            }
        }
    }
    Ok(())
}
