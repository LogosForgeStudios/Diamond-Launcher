use crate::errors::DmodError;
use crate::manifest::{extract_dmod_bytes, SettingFieldSpec, SettingFieldType, SettingsPageSpec};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DmodConfigSchema {
    pub mod_id: String,
    pub display_name: String,
    pub fields: Vec<SettingFieldSpec>,
    pub values: BTreeMap<String, String>,
    pub pages: Vec<SettingsPageSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicSettingsPageEntry {
    pub mod_id: String,
    pub mod_name: String,
    pub page: SettingsPageSpec,
}

fn sanitize_id(mod_id: &str) -> String {
    let s: String = mod_id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
        .collect();
    if s.is_empty() {
        "mod".to_string()
    } else {
        s
    }
}

fn parse_runtime_schema_overlay(
    game_dir: &Path,
    mod_id: &str,
) -> (Vec<SettingFieldSpec>, Vec<SettingsPageSpec>) {
    let safe_id = sanitize_id(mod_id);
    let candidates = [
        game_dir.join("config").join(format!("{safe_id}.runtime_schema.json")),
        game_dir.join("config").join(format!("{mod_id}.runtime_schema.json")),
        game_dir.join("diamond-mod-configs").join(format!("{safe_id}.runtime_schema.json")),
        game_dir.join("diamond-mod-configs").join(format!("{mod_id}.runtime_schema.json")),
        game_dir.join("diamond-mod-kv").join(format!("{safe_id}_runtime_schema.json")),
        game_dir.join("diamond-mod-kv").join(format!("{mod_id}_runtime_schema.json")),
    ];
    let mut fields: Vec<SettingFieldSpec> = Vec::new();
    let mut pages: Vec<SettingsPageSpec> = Vec::new();
    for path in &candidates {
        let Ok(raw) = std::fs::read_to_string(path) else {
            continue;
        };
        let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
            continue;
        };
        if let Some(arr) = val.get("pages").and_then(|v| v.as_array()) {
            for p in arr {
                let id = p.get("id").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
                let title = p.get("title").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
                if id.is_empty() || title.is_empty() || pages.iter().any(|x| x.id == id) {
                    continue;
                }
                pages.push(SettingsPageSpec {
                    id,
                    title,
                    icon: p.get("icon").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    category: p.get("category").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                });
            }
        }
        if let Some(arr) = val.get("fields").and_then(|v| v.as_array()) {
            for f in arr {
                let key = f
                    .get("key")
                    .and_then(|v| v.as_str())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .or_else(|| f.get("id").and_then(|v| v.as_i64()).map(|id| format!("setting_{id}")))
                    .unwrap_or_default();
                if key.is_empty() {
                    continue;
                }
                let min = f.get("min").and_then(|v| v.as_f64()).unwrap_or(0.0);
                let max = f.get("max").and_then(|v| v.as_f64()).unwrap_or(100.0);
                let step = f.get("step").and_then(|v| v.as_f64()).unwrap_or(1.0);
                let raw_type = f
                    .get("type")
                    .and_then(|v| v.as_str())
                    .or_else(|| f.get("field_type").and_then(|v| v.as_str()))
                    .unwrap_or("text")
                    .to_ascii_lowercase();
                let field_type = match raw_type.as_str() {
                    "toggle" | "bool" | "boolean" => SettingFieldType::Toggle,
                    "int_slider" | "int" | "integer" => SettingFieldType::IntSlider,
                    "float_slider" | "float" | "double" => SettingFieldType::FloatSlider,
                    "slider" => {
                        let is_int = step >= 1.0
                            && (step - step.round()).abs() < 1e-6
                            && (min - min.round()).abs() < 1e-6
                            && (max - max.round()).abs() < 1e-6;
                        if is_int {
                            SettingFieldType::IntSlider
                        } else {
                            SettingFieldType::FloatSlider
                        }
                    }
                    "select" | "dropdown" | "enum" | "choice" => SettingFieldType::Select,
                    "color" | "colour" => SettingFieldType::Color,
                    _ => SettingFieldType::Text,
                };
                let default_value = f
                    .get("default_value")
                    .or_else(|| f.get("default"))
                    .map(|v| match v {
                        serde_json::Value::String(s) => s.clone(),
                        serde_json::Value::Bool(b) => b.to_string(),
                        serde_json::Value::Number(n) => n.to_string(),
                        _ => v.to_string(),
                    })
                    .unwrap_or_default();
                let options = f
                    .get("options")
                    .and_then(|v| v.as_array())
                    .map(|a| {
                        a.iter()
                            .filter_map(|o| o.as_str().map(|s| s.to_string()))
                            .filter(|s| !s.is_empty())
                            .collect()
                    })
                    .unwrap_or_default();
                let spec = SettingFieldSpec {
                    key: key.clone(),
                    label: f
                        .get("label")
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.trim().is_empty())
                        .unwrap_or(&key)
                        .to_string(),
                    description: f.get("description").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    field_type,
                    default_value,
                    min,
                    max,
                    step,
                    options,
                    page_id: f.get("page_id").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                };
                if let Some(existing) = fields.iter_mut().find(|x| x.key == key) {
                    *existing = spec;
                } else {
                    fields.push(spec);
                }
            }
        }
    }
    (fields, pages)
}

pub fn config_file_path(game_dir: &Path, mod_id: &str) -> Result<PathBuf, DmodError> {
    if mod_id.is_empty()
        || mod_id.contains('/')
        || mod_id.contains('\\')
        || mod_id.contains("..")
        || mod_id.contains('\0')
    {
        return Err(DmodError::Config(format!("unsafe mod_id '{mod_id}'")));
    }
    Ok(game_dir.join("config").join(format!("{mod_id}.json")))
}

pub fn validate_and_normalize_value(field: &SettingFieldSpec, raw: &str) -> Result<String, DmodError> {
    let trimmed = raw.trim();
    match field.field_type {
        SettingFieldType::Toggle => {
            let lower = trimmed.to_ascii_lowercase();
            match lower.as_str() {
                "true" | "1" | "yes" | "on" => Ok("true".to_string()),
                "false" | "0" | "no" | "off" => Ok("false".to_string()),
                _ => Err(DmodError::Config(format!(
                    "invalid boolean value '{raw}' for '{}'",
                    field.key
                ))),
            }
        }
        SettingFieldType::IntSlider => {
            let parsed = trimmed.parse::<f64>().map_err(|_| {
                DmodError::Config(format!("invalid integer '{raw}' for '{}'", field.key))
            })?;
            let clamped = parsed.clamp(field.min, field.max).round() as i64;
            Ok(clamped.to_string())
        }
        SettingFieldType::FloatSlider => {
            let parsed = trimmed.parse::<f64>().map_err(|_| {
                DmodError::Config(format!("invalid float '{raw}' for '{}'", field.key))
            })?;
            if !parsed.is_finite() {
                return Err(DmodError::Config(format!(
                    "non-finite float '{raw}' for '{}'",
                    field.key
                )));
            }
            let clamped = parsed.clamp(field.min, field.max);
            Ok(format!("{clamped:.4}")
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_string())
        }
        SettingFieldType::Select => {
            if !field.options.is_empty() && !field.options.iter().any(|o| o == trimmed) {
                return Err(DmodError::Config(format!(
                    "value '{trimmed}' is not in allowed options for '{}'",
                    field.key
                )));
            }
            Ok(trimmed.to_string())
        }
        SettingFieldType::Color => {
            let hex = trimmed.strip_prefix('#').unwrap_or(trimmed);
            if (hex.len() == 6 || hex.len() == 8) && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                Ok(format!("#{}", hex.to_ascii_uppercase()))
            } else {
                Err(DmodError::Config(format!(
                    "invalid hex color '{raw}' for '{}'",
                    field.key
                )))
            }
        }
        SettingFieldType::Text => Ok(raw.to_string()),
    }
}

pub fn load_persisted_values(game_dir: &Path, mod_id: &str) -> Result<BTreeMap<String, String>, DmodError> {
    let primary = config_file_path(game_dir, mod_id)?;
    let safe_id = sanitize_id(mod_id);
    let candidates = [
        game_dir.join("diamond-mod-configs").join(format!("{safe_id}.json")),
        game_dir.join("diamond-mod-kv").join(format!("{safe_id}.json")),
        game_dir.join("config").join(format!("{safe_id}.json")),
        primary,
    ];
    let mut out = BTreeMap::new();
    for path in &candidates {
        if !path.is_file() {
            continue;
        }
        let Ok(content) = std::fs::read_to_string(path) else {
            continue;
        };
        let Ok(val) = serde_json::from_str::<serde_json::Value>(&content) else {
            continue;
        };
        if let Some(obj) = val.as_object() {
            for (k, v) in obj {
                let s = match v {
                    serde_json::Value::String(s) => s.clone(),
                    serde_json::Value::Bool(b) => b.to_string(),
                    serde_json::Value::Number(n) => n.to_string(),
                    _ => v.to_string(),
                };
                out.insert(k.clone(), s);
            }
        }
    }
    Ok(out)
}

pub fn save_persisted_values_atomic(
    game_dir: &Path,
    mod_id: &str,
    values: &BTreeMap<String, String>,
) -> Result<(), DmodError> {
    let path = config_file_path(game_dir, mod_id)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    let serialized = serde_json::to_string_pretty(values)
        .map_err(|e| DmodError::Config(format!("failed to serialize config: {e}")))?;
    std::fs::write(&tmp, serialized.as_bytes())?;
    std::fs::rename(&tmp, &path)?;
    Ok(())
}

pub fn load_config_schema(game_dir: &Path, dmod_path: &Path) -> Result<DmodConfigSchema, DmodError> {
    let bytes = std::fs::read(dmod_path)?;
    let extracted = extract_dmod_bytes(&bytes)?;
    let m = extracted.manifest;
    let persisted = load_persisted_values(game_dir, &m.id)?;
    let (runtime_fields, runtime_pages) = parse_runtime_schema_overlay(game_dir, &m.id);

    let mut fields = m.settings;
    for rf in runtime_fields {
        if !fields.iter().any(|f| f.key == rf.key) {
            fields.push(rf);
        }
    }
    let mut pages = m.settings_pages;
    for rp in runtime_pages {
        if !pages.iter().any(|p| p.id == rp.id) {
            pages.push(rp);
        }
    }

    let mut values = BTreeMap::new();
    for f in &fields {
        let v = persisted
            .get(&f.key)
            .cloned()
            .unwrap_or_else(|| f.default_value.clone());
        values.insert(f.key.clone(), v);
    }
    for (k, v) in persisted {
        values.entry(k).or_insert(v);
    }
    Ok(DmodConfigSchema {
        mod_id: m.id,
        display_name: m.name,
        fields,
        values,
        pages,
    })
}

pub fn save_config_value(
    game_dir: &Path,
    dmod_path: Option<&Path>,
    mod_id: &str,
    key: &str,
    raw_value: &str,
) -> Result<String, DmodError> {
    let normalized = if let Some(path) = dmod_path {
        let schema = load_config_schema(game_dir, path)?;
        if let Some(field) = schema.fields.iter().find(|f| f.key == key) {
            validate_and_normalize_value(field, raw_value)?
        } else {
            raw_value.to_string()
        }
    } else {
        raw_value.to_string()
    };
    let mut values = load_persisted_values(game_dir, mod_id)?;
    values.insert(key.to_string(), normalized.clone());
    save_persisted_values_atomic(game_dir, mod_id, &values)?;
    Ok(normalized)
}

pub fn reset_config_to_defaults(
    game_dir: &Path,
    dmod_path: &Path,
) -> Result<DmodConfigSchema, DmodError> {
    let schema = load_config_schema(game_dir, dmod_path)?;
    let mut values = BTreeMap::new();
    for f in &schema.fields {
        values.insert(f.key.clone(), f.default_value.clone());
    }
    save_persisted_values_atomic(game_dir, &schema.mod_id, &values)?;
    Ok(DmodConfigSchema {
        mod_id: schema.mod_id,
        display_name: schema.display_name,
        fields: schema.fields,
        values,
        pages: schema.pages,
    })
}

pub fn list_dynamic_settings_pages(mods_dir: &Path) -> Result<Vec<DynamicSettingsPageEntry>, DmodError> {
    let discovered = crate::resolver::discover_mods_dir(mods_dir)?;
    let mut out = Vec::new();
    for item in discovered {
        if !item.enabled {
            continue;
        }
        if let Some(m) = item.report.manifest {
            for page in m.settings_pages {
                out.push(DynamicSettingsPageEntry {
                    mod_id: m.id.clone(),
                    mod_name: m.name.clone(),
                    page,
                });
            }
        }
    }
    Ok(out)
}
