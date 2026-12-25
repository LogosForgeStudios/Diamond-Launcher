use crate::errors::DmodError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{Cursor, Read};
use std::path::{Component, Path};

pub const MAX_MANIFEST_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_WASM_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_ASSET_BYTES: usize = 32 * 1024 * 1024;
pub const MAX_ARCHIVE_ENTRIES: usize = 4096;
pub const MAX_NESTED_DEPTH: usize = 4;

pub const MANIFEST_CANDIDATES: &[&str] = &[
    "dmod.json",
    "diamond.mod.json",
    "fabric.mod.json",
    "mod.json",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SettingFieldType {
    Toggle,
    IntSlider,
    FloatSlider,
    Select,
    Text,
    Color,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsPageSpec {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub category: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SettingFieldSpec {
    pub key: String,
    pub label: String,
    #[serde(default)]
    pub description: String,
    #[serde(rename = "type")]
    pub field_type: SettingFieldType,
    #[serde(default)]
    pub default_value: String,
    #[serde(default)]
    pub min: f64,
    #[serde(default = "default_max")]
    pub max: f64,
    #[serde(default = "default_step")]
    pub step: f64,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub page_id: String,
}

fn default_max() -> f64 {
    100.0
}

fn default_step() -> f64 {
    1.0
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HookDeclaration {
    pub target: String,
    #[serde(default = "default_phase")]
    pub phase: String,
    #[serde(default)]
    pub priority: i32,
    #[serde(default)]
    pub export: String,
}

fn default_phase() -> String {
    "post".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NestedJarRef {
    pub file: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DmodManifest {
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub version: String,
    #[serde(default = "default_api_version")]
    pub api_version: String,
    #[serde(default = "default_env")]
    pub environment: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub authors: Vec<String>,
    #[serde(default)]
    pub license: String,
    #[serde(default)]
    pub homepage: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub wasm: String,
    #[serde(default)]
    pub entrypoints: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub provides: Vec<String>,
    #[serde(default)]
    pub depends: BTreeMap<String, String>,
    #[serde(default)]
    pub recommends: BTreeMap<String, String>,
    #[serde(default)]
    pub suggests: BTreeMap<String, String>,
    #[serde(default)]
    pub conflicts: BTreeMap<String, String>,
    #[serde(default)]
    pub breaks: BTreeMap<String, String>,
    #[serde(default)]
    pub capabilities: Vec<String>,
    #[serde(default)]
    pub hooks: Vec<HookDeclaration>,
    #[serde(default)]
    pub mixins: Vec<String>,
    #[serde(default, alias = "accessWidener", skip_serializing_if = "Option::is_none")]
    pub access_widener: Option<String>,
    #[serde(default)]
    pub jars: Vec<NestedJarRef>,
    #[serde(default)]
    pub settings_pages: Vec<SettingsPageSpec>,
    #[serde(default)]
    pub settings: Vec<SettingFieldSpec>,
}

fn default_api_version() -> String {
    crate::abi::CURRENT_API_VERSION_STR.to_string()
}

fn default_env() -> String {
    "*".to_string()
}

pub fn is_valid_mod_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    if bytes.len() < 2 || bytes.len() > 64 {
        return false;
    }
    if !bytes[0].is_ascii_lowercase() {
        return false;
    }
    bytes
        .iter()
        .all(|&b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

pub fn validate_archive_entry_path(raw_name: &str) -> Result<(), DmodError> {
    if raw_name.is_empty() || raw_name.starts_with('/') || raw_name.starts_with('\\') {
        return Err(DmodError::PathTraversal(raw_name.to_string()));
    }
    if raw_name.contains('\0') {
        return Err(DmodError::PathTraversal(raw_name.to_string()));
    }
    let path = Path::new(raw_name);
    for comp in path.components() {
        match comp {
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(DmodError::PathTraversal(raw_name.to_string()));
            }
            Component::Normal(_) | Component::CurDir => {}
        }
    }
    Ok(())
}

pub fn read_zip_entry_bounded<R: Read + std::io::Seek>(
    archive: &mut zip::ZipArchive<R>,
    name: &str,
    max_bytes: usize,
) -> Result<Vec<u8>, DmodError> {
    validate_archive_entry_path(name)?;
    let entry = archive
        .by_name(name)
        .map_err(|e| DmodError::Archive(format!("failed to open '{name}': {e}")))?;
    if entry.size() as usize > max_bytes {
        return Err(DmodError::SizeLimitExceeded(format!(
            "entry '{name}' declared size {} exceeds limit {max_bytes}",
            entry.size()
        )));
    }
    let mut buf = Vec::with_capacity((entry.size() as usize).min(max_bytes));
    let mut limited = entry.take((max_bytes as u64) + 1);
    limited.read_to_end(&mut buf)?;
    if buf.len() > max_bytes {
        return Err(DmodError::SizeLimitExceeded(format!(
            "entry '{name}' decompressed size exceeds limit {max_bytes}"
        )));
    }
    Ok(buf)
}

pub fn parse_manifest_json(raw: &str) -> Result<DmodManifest, DmodError> {
    let val: serde_json::Value = serde_json::from_str(raw)
        .map_err(|e| DmodError::InvalidManifest(format!("invalid JSON: {e}")))?;
    let obj = val
        .as_object()
        .ok_or_else(|| DmodError::InvalidManifest("manifest root must be a JSON object".into()))?;

    let id = obj
        .get("id")
        .or_else(|| obj.get("mod_id"))
        .or_else(|| obj.get("modId"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if id.is_empty() {
        return Err(DmodError::InvalidManifest("missing required 'id' field".into()));
    }

    let version = obj
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if version.is_empty() {
        return Err(DmodError::InvalidManifest(
            "missing required 'version' field".into(),
        ));
    }

    let name = obj
        .get("name")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| id.clone());

    let api_version = match obj.get("api_version").or_else(|| obj.get("apiVersion")) {
        Some(serde_json::Value::String(s)) if !s.trim().is_empty() => s.trim().to_string(),
        Some(serde_json::Value::Number(n)) => n.to_string(),
        _ => crate::abi::CURRENT_API_VERSION_STR.to_string(),
    };

    let environment = obj
        .get("environment")
        .and_then(|v| v.as_str())
        .unwrap_or("*")
        .trim()
        .to_ascii_lowercase();

    let description = obj
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let mut authors = Vec::new();
    if let Some(arr) = obj.get("authors").and_then(|v| v.as_array()) {
        for item in arr {
            if let Some(s) = item.as_str() {
                authors.push(s.to_string());
            } else if let Some(n) = item.get("name").and_then(|v| v.as_str()) {
                authors.push(n.to_string());
            }
        }
    } else if let Some(a) = obj.get("author").and_then(|v| v.as_str()) {
        authors.push(a.to_string());
    }

    let license = match obj.get("license") {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Array(arr)) => arr
            .iter()
            .filter_map(|v| v.as_str())
            .collect::<Vec<_>>()
            .join(" OR "),
        _ => String::new(),
    };

    let homepage = obj
        .get("homepage")
        .or_else(|| obj.get("contact").and_then(|c| c.get("homepage")))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let icon = obj
        .get("icon")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let wasm = obj
        .get("wasm")
        .or_else(|| obj.get("entry"))
        .or_else(|| obj.get("entrypoint"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    let entrypoints = parse_string_list_map(obj.get("entrypoints"));
    let provides = parse_string_vec(obj.get("provides"));
    let depends = parse_dep_map(obj.get("depends"));
    let recommends = parse_dep_map(obj.get("recommends"));
    let suggests = parse_dep_map(obj.get("suggests"));
    let conflicts = parse_dep_map(obj.get("conflicts"));
    let breaks = parse_dep_map(obj.get("breaks"));
    let capabilities = parse_string_vec(
        obj.get("capabilities")
            .or_else(|| obj.get("access_capabilities")),
    );

    let hooks = match obj.get("hooks") {
        None | Some(serde_json::Value::Null) => Vec::new(),
        Some(v) => serde_json::from_value::<Vec<HookDeclaration>>(v.clone()).map_err(|e| {
            DmodError::InvalidManifest(format!("invalid 'hooks' declaration in manifest: {e}"))
        })?,
    };

    let mixins = parse_mixins_vec(obj.get("mixins"));
    let access_widener = obj
        .get("accessWidener")
        .or_else(|| obj.get("access_widener"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let jars = match obj.get("jars") {
        None | Some(serde_json::Value::Null) => Vec::new(),
        Some(v) => serde_json::from_value::<Vec<NestedJarRef>>(v.clone()).map_err(|e| {
            DmodError::InvalidManifest(format!("invalid 'jars' declaration in manifest: {e}"))
        })?,
    };

    let settings_pages = parse_settings_pages(obj.get("settings_pages").or_else(|| obj.get("pages")));
    let settings = parse_settings_fields(
        obj.get("settings")
            .or_else(|| obj.get("config_schema"))
            .or_else(|| obj.get("options")),
    );

    Ok(DmodManifest {
        id,
        name,
        version,
        api_version,
        environment,
        description,
        authors,
        license,
        homepage,
        icon,
        wasm,
        entrypoints,
        provides,
        depends,
        recommends,
        suggests,
        conflicts,
        breaks,
        capabilities,
        hooks,
        mixins,
        access_widener,
        jars,
        settings_pages,
        settings,
    })
}

fn parse_string_vec(val: Option<&serde_json::Value>) -> Vec<String> {
    match val {
        Some(serde_json::Value::Array(arr)) => arr
            .iter()
            .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
            .filter(|s| !s.is_empty())
            .collect(),
        _ => Vec::new(),
    }
}

fn parse_mixins_vec(val: Option<&serde_json::Value>) -> Vec<String> {
    match val {
        Some(serde_json::Value::Array(arr)) => arr
            .iter()
            .filter_map(|v| {
                v.as_str()
                    .map(|s| s.trim().to_string())
                    .or_else(|| {
                        v.get("config")
                            .and_then(|c| c.as_str())
                            .map(|s| s.trim().to_string())
                    })
            })
            .filter(|s| !s.is_empty())
            .collect(),
        Some(serde_json::Value::String(s)) if !s.trim().is_empty() => vec![s.trim().to_string()],
        _ => Vec::new(),
    }
}

fn parse_string_list_map(val: Option<&serde_json::Value>) -> BTreeMap<String, Vec<String>> {
    let mut out = BTreeMap::new();
    if let Some(serde_json::Value::Object(map)) = val {
        for (k, v) in map {
            let list = match v {
                serde_json::Value::String(s) => vec![s.clone()],
                serde_json::Value::Array(arr) => arr
                    .iter()
                    .filter_map(|item| {
                        item.as_str()
                            .map(|s| s.to_string())
                            .or_else(|| item.get("value").and_then(|x| x.as_str()).map(|s| s.to_string()))
                    })
                    .collect(),
                _ => Vec::new(),
            };
            if !list.is_empty() {
                out.insert(k.clone(), list);
            }
        }
    }
    out
}

fn parse_dep_map(val: Option<&serde_json::Value>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    if let Some(serde_json::Value::Object(map)) = val {
        for (k, v) in map {
            match v {
                serde_json::Value::String(s) => {
                    out.insert(k.clone(), s.clone());
                }
                serde_json::Value::Array(arr) => {
                    let joined = arr
                        .iter()
                        .filter_map(|x| x.as_str())
                        .collect::<Vec<_>>()
                        .join(" || ");
                    if !joined.is_empty() {
                        out.insert(k.clone(), joined);
                    }
                }
                _ => {}
            }
        }
    }
    out
}

pub fn parse_settings_pages(val: Option<&serde_json::Value>) -> Vec<SettingsPageSpec> {
    let mut out = Vec::new();
    if let Some(serde_json::Value::Array(arr)) = val {
        for item in arr {
            if let Some(obj) = item.as_object() {
                let id = obj
                    .get("id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string();
                let title = obj
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if id.is_empty() || title.is_empty() {
                    continue;
                }
                let icon = obj
                    .get("icon")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string();
                let category = obj
                    .get("category")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string();
                out.push(SettingsPageSpec {
                    id,
                    title,
                    icon,
                    category,
                });
            }
        }
    }
    out
}

pub fn parse_settings_fields(val: Option<&serde_json::Value>) -> Vec<SettingFieldSpec> {
    let mut out = Vec::new();
    let Some(arr) = val.and_then(|v| v.as_array()) else {
        return out;
    };
    for item in arr {
        let Some(obj) = item.as_object() else {
            continue;
        };
        let key = obj
            .get("key")
            .or_else(|| obj.get("id"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if key.is_empty() {
            continue;
        }
        let label = obj
            .get("label")
            .or_else(|| obj.get("name"))
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| key.clone());
        let description = obj
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let raw_type = obj
            .get("type")
            .and_then(|v| v.as_str())
            .unwrap_or("text")
            .trim()
            .to_ascii_lowercase();
        let field_type = match raw_type.as_str() {
            "bool" | "boolean" | "toggle" | "switch" => SettingFieldType::Toggle,
            "int" | "integer" | "int_slider" => SettingFieldType::IntSlider,
            "float" | "double" | "number" | "slider" | "float_slider" => {
                SettingFieldType::FloatSlider
            }
            "select" | "enum" | "dropdown" | "choice" => SettingFieldType::Select,
            "color" | "colour" | "hex_color" => SettingFieldType::Color,
            _ => SettingFieldType::Text,
        };
        let default_value = match obj.get("default").or_else(|| obj.get("default_value")) {
            Some(serde_json::Value::String(s)) => s.clone(),
            Some(serde_json::Value::Bool(b)) => b.to_string(),
            Some(serde_json::Value::Number(n)) => n.to_string(),
            _ => match field_type {
                SettingFieldType::Toggle => "false".to_string(),
                SettingFieldType::IntSlider | SettingFieldType::FloatSlider => "0".to_string(),
                SettingFieldType::Color => "#FFFFFF".to_string(),
                _ => String::new(),
            },
        };
        let min = obj.get("min").and_then(|v| v.as_f64()).unwrap_or(0.0);
        let max = obj.get("max").and_then(|v| v.as_f64()).unwrap_or(100.0);
        let step = obj.get("step").and_then(|v| v.as_f64()).unwrap_or(1.0);
        let options = parse_string_vec(obj.get("options").or_else(|| obj.get("choices")));
        let page_id = obj
            .get("page")
            .or_else(|| obj.get("page_id"))
            .or_else(|| obj.get("pageId"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        out.push(SettingFieldSpec {
            key,
            label,
            description,
            field_type,
            default_value,
            min,
            max,
            step,
            options,
            page_id,
        });
    }
    out
}

pub struct ExtractedArchive {
    pub manifest: DmodManifest,
    pub wasm_bytes: Option<Vec<u8>>,
    pub wasm_entry_name: Option<String>,
    pub entry_names: Vec<String>,
    pub sha256_hex: String,
}

pub fn extract_dmod_bytes(bytes: &[u8]) -> Result<ExtractedArchive, DmodError> {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let sha256_hex = digest.iter().map(|b| format!("{b:02x}")).collect::<String>();

    let cursor = Cursor::new(bytes);
    let mut archive = zip::ZipArchive::new(cursor)
        .map_err(|e| DmodError::Archive(format!("invalid zip archive: {e}")))?;
    if archive.len() > MAX_ARCHIVE_ENTRIES {
        return Err(DmodError::SizeLimitExceeded(format!(
            "archive has {} entries (limit {MAX_ARCHIVE_ENTRIES})",
            archive.len()
        )));
    }

    let mut entry_names = Vec::with_capacity(archive.len());
    for i in 0..archive.len() {
        let f = archive
            .by_index(i)
            .map_err(|e| DmodError::Archive(format!("corrupt entry at index {i}: {e}")))?;
        let name = f.name().map_err(|e| DmodError::Archive(format!("invalid entry name at index {i}: {e}")))?.into_owned();
        validate_archive_entry_path(&name)?;
        entry_names.push(name);
    }

    let manifest_entry = MANIFEST_CANDIDATES
        .iter()
        .find(|cand| entry_names.iter().any(|n| n == *cand))
        .copied()
        .ok_or(DmodError::MissingManifest)?;

    let manifest_bytes = read_zip_entry_bounded(&mut archive, manifest_entry, MAX_MANIFEST_BYTES)?;
    let manifest_str = std::str::from_utf8(&manifest_bytes)
        .map_err(|e| DmodError::InvalidManifest(format!("manifest is not valid UTF-8: {e}")))?;
    let manifest = parse_manifest_json(manifest_str)?;

    let wasm_candidate = if !manifest.wasm.is_empty() {
        Some(manifest.wasm.clone())
    } else {
        entry_names
            .iter()
            .find(|n| n.ends_with(".wasm") && !n.contains('/'))
            .cloned()
            .or_else(|| entry_names.iter().find(|n| n.ends_with(".wasm")).cloned())
    };

    let (wasm_bytes, wasm_entry_name) = match wasm_candidate {
        Some(name) if entry_names.iter().any(|n| n == &name) => {
            let w = read_zip_entry_bounded(&mut archive, &name, MAX_WASM_BYTES)?;
            (Some(w), Some(name))
        }
        Some(name) => {
            return Err(DmodError::InvalidManifest(format!(
                "declared WASM entrypoint '{name}' not found in archive"
            )));
        }
        None => (None, None),
    };

    Ok(ExtractedArchive {
        manifest,
        wasm_bytes,
        wasm_entry_name,
        entry_names,
        sha256_hex,
    })
}

/// Recursively extracts raw Jar-in-Jar (JiJ) nested `.dmod` archive bytes declared in `manifest.jars`,
/// enforcing `MAX_NESTED_DEPTH`, path traversal checks, and bounded decompression.
pub fn extract_nested_dmod_bytes(
    bytes: &[u8],
    depth: usize,
) -> Result<Vec<(String, Vec<u8>)>, DmodError> {
    if depth >= MAX_NESTED_DEPTH {
        return Err(DmodError::Archive(format!(
            "nested jar depth limit ({MAX_NESTED_DEPTH}) exceeded"
        )));
    }
    let outer = extract_dmod_bytes(bytes)?;
    if outer.manifest.jars.is_empty() {
        return Ok(Vec::new());
    }
    let cursor = Cursor::new(bytes);
    let mut archive = zip::ZipArchive::new(cursor)
        .map_err(|e| DmodError::Archive(format!("invalid zip archive: {e}")))?;

    let mut nested_out = Vec::new();
    for jar in &outer.manifest.jars {
        let rel = jar.file.trim().trim_start_matches("./");
        validate_archive_entry_path(rel)?;
        let nested_bytes = read_zip_entry_bounded(&mut archive, rel, MAX_ASSET_BYTES)?;
        let extracted = extract_dmod_bytes(&nested_bytes)?;
        let has_children = !extracted.manifest.jars.is_empty();
        nested_out.push((rel.to_string(), nested_bytes.clone()));
        if has_children {
            let children = extract_nested_dmod_bytes(&nested_bytes, depth + 1)?;
            for (child_rel, child_bytes) in children {
                nested_out.push((format!("{rel}!{child_rel}"), child_bytes));
            }
        }
    }
    Ok(nested_out)
}

/// Recursively extracts Jar-in-Jar (JiJ) nested `.dmod` archives declared in `manifest.jars`,
/// enforcing `MAX_NESTED_DEPTH`, path traversal checks, and bounded decompression.
pub fn extract_nested_dmods(
    bytes: &[u8],
    depth: usize,
) -> Result<Vec<(String, ExtractedArchive)>, DmodError> {
    let nested_bytes = extract_nested_dmod_bytes(bytes, depth)?;
    let mut nested_out = Vec::with_capacity(nested_bytes.len());
    for (rel, raw) in nested_bytes {
        nested_out.push((rel, extract_dmod_bytes(&raw)?));
    }
    Ok(nested_out)
}
