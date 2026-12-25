use crate::errors::DmodError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WasmImport {
    pub module: String,
    pub name: String,
    pub kind: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WasmExport {
    pub name: String,
    pub kind: u8,
}

#[derive(Debug, Clone, Default)]
pub struct WasmInspection {
    pub imports: Vec<WasmImport>,
    pub exports: Vec<WasmExport>,
    pub size_bytes: usize,
}

pub fn inspect_wasm(bytes: &[u8]) -> Result<WasmInspection, DmodError> {
    if bytes.len() < 8 {
        return Err(DmodError::InvalidWasm(
            "WASM binary shorter than 8-byte header".to_string(),
        ));
    }
    if &bytes[0..4] != b"\0asm" {
        return Err(DmodError::InvalidWasm(
            "missing WASM magic header \\0asm".to_string(),
        ));
    }
    let version = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
    if version != 1 {
        return Err(DmodError::InvalidWasm(format!(
            "unsupported WASM binary version {version}"
        )));
    }

    let mut result = WasmInspection {
        imports: Vec::new(),
        exports: Vec::new(),
        size_bytes: bytes.len(),
    };
    let mut pos = 8usize;
    while pos < bytes.len() {
        let section_id = bytes[pos];
        pos += 1;
        let section_len = read_u32_leb128(bytes, &mut pos)? as usize;
        let section_end = pos
            .checked_add(section_len)
            .filter(|&end| end <= bytes.len())
            .ok_or_else(|| {
                DmodError::InvalidWasm(format!(
                    "section {section_id} length {section_len} exceeds binary bounds"
                ))
            })?;

        match section_id {
            2 => {
                let mut cur = pos;
                let count = read_u32_leb128(bytes, &mut cur)? as usize;
                if count > 8192 {
                    return Err(DmodError::InvalidWasm(format!(
                        "excessive WASM import count: {count}"
                    )));
                }
                for _ in 0..count {
                    let module = read_utf8_name(bytes, &mut cur, section_end)?;
                    let name = read_utf8_name(bytes, &mut cur, section_end)?;
                    if cur >= section_end {
                        return Err(DmodError::InvalidWasm("truncated import descriptor".into()));
                    }
                    let kind = bytes[cur];
                    cur += 1;
                    match kind {
                        0 => {
                            let _type_idx = read_u32_leb128(bytes, &mut cur)?;
                        }
                        1 => {
                            if cur >= section_end {
                                return Err(DmodError::InvalidWasm("truncated table import".into()));
                            }
                            cur += 1;
                            skip_limits(bytes, &mut cur, section_end)?;
                        }
                        2 => {
                            skip_limits(bytes, &mut cur, section_end)?;
                        }
                        3 => {
                            if cur + 2 > section_end {
                                return Err(DmodError::InvalidWasm(
                                    "truncated global import".into(),
                                ));
                            }
                            cur += 2;
                        }
                        _ => {
                            return Err(DmodError::InvalidWasm(format!(
                                "unknown import kind {kind}"
                            )));
                        }
                    }
                    result.imports.push(WasmImport { module, name, kind });
                }
            }
            7 => {
                let mut cur = pos;
                let count = read_u32_leb128(bytes, &mut cur)? as usize;
                if count > 8192 {
                    return Err(DmodError::InvalidWasm(format!(
                        "excessive WASM export count: {count}"
                    )));
                }
                for _ in 0..count {
                    let name = read_utf8_name(bytes, &mut cur, section_end)?;
                    if cur >= section_end {
                        return Err(DmodError::InvalidWasm("truncated export descriptor".into()));
                    }
                    let kind = bytes[cur];
                    cur += 1;
                    let _index = read_u32_leb128(bytes, &mut cur)?;
                    result.exports.push(WasmExport { name, kind });
                }
            }
            _ => {}
        }
        pos = section_end;
    }

    Ok(result)
}

fn read_u32_leb128(bytes: &[u8], pos: &mut usize) -> Result<u32, DmodError> {
    let mut result: u32 = 0;
    let mut shift: u32 = 0;
    for _ in 0..5 {
        if *pos >= bytes.len() {
            return Err(DmodError::InvalidWasm("unexpected EOF in LEB128".into()));
        }
        let byte = bytes[*pos];
        *pos += 1;
        result |= ((byte & 0x7f) as u32) << shift;
        if (byte & 0x80) == 0 {
            return Ok(result);
        }
        shift += 7;
    }
    Err(DmodError::InvalidWasm("LEB128 u32 overflow".into()))
}

fn read_utf8_name(bytes: &[u8], pos: &mut usize, limit: usize) -> Result<String, DmodError> {
    let len = read_u32_leb128(bytes, pos)? as usize;
    let end = pos
        .checked_add(len)
        .filter(|&e| e <= limit)
        .ok_or_else(|| DmodError::InvalidWasm("name exceeds section bounds".into()))?;
    let s = std::str::from_utf8(&bytes[*pos..end])
        .map_err(|e| DmodError::InvalidWasm(format!("invalid UTF-8 name: {e}")))?;
    *pos = end;
    Ok(s.to_string())
}

fn skip_limits(bytes: &[u8], pos: &mut usize, limit: usize) -> Result<(), DmodError> {
    if *pos >= limit {
        return Err(DmodError::InvalidWasm("truncated limits".into()));
    }
    let flags = bytes[*pos];
    *pos += 1;
    let _min = read_u32_leb128(bytes, pos)?;
    if (flags & 0x01) != 0 {
        let _max = read_u32_leb128(bytes, pos)?;
    }
    Ok(())
}
