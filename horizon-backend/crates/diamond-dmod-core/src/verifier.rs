use crate::abi::{
    is_known_export_hook, is_known_host_function, is_supported_api_version,
    CURRENT_API_VERSION_STR, KNOWN_HOST_MODULES,
};
use crate::manifest::{extract_dmod_bytes, is_valid_mod_id, validate_archive_entry_path, DmodManifest};
use crate::semver::{SemVer, VersionPredicate};
use crate::wasm_inspect::inspect_wasm;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VerificationStatus {
    Ok,
    Warn,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationReport {
    pub status: VerificationStatus,
    pub mod_id: String,
    pub name: String,
    pub version: String,
    pub api_version: String,
    pub environment: String,
    pub sha256: String,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub exported_hooks: Vec<String>,
    pub imported_host_fns: Vec<String>,
    pub wasm_bytes_size: usize,
    pub settings_pages: usize,
    pub settings_fields: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manifest: Option<DmodManifest>,
}

const VALID_ENVIRONMENTS: &[&str] = &["*", "both", "client", "server"];

pub fn verify_dmod_bytes(bytes: &[u8]) -> VerificationReport {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    let extracted = match extract_dmod_bytes(bytes) {
        Ok(e) => e,
        Err(e) => {
            return VerificationReport {
                status: VerificationStatus::Error,
                mod_id: String::new(),
                name: String::new(),
                version: String::new(),
                api_version: String::new(),
                environment: String::new(),
                sha256: String::new(),
                errors: vec![e.to_string()],
                warnings,
                exported_hooks: Vec::new(),
                imported_host_fns: Vec::new(),
                wasm_bytes_size: 0,
                settings_pages: 0,
                settings_fields: 0,
                manifest: None,
            };
        }
    };

    let m = &extracted.manifest;
    if !is_valid_mod_id(&m.id) {
        errors.push(format!(
            "invalid mod id '{}': must be 2..=64 chars, start with lowercase ASCII letter, and contain only [a-z0-9_-]",
            m.id
        ));
    }
    if let Err(e) = SemVer::parse(&m.version) {
        errors.push(format!("invalid mod version '{}': {e}", m.version));
    }
    if !is_supported_api_version(&m.api_version) {
        errors.push(format!(
            "unsupported api_version '{}' (current supported: {})",
            m.api_version, CURRENT_API_VERSION_STR
        ));
    }
    if !VALID_ENVIRONMENTS.contains(&m.environment.as_str()) {
        errors.push(format!(
            "invalid environment '{}' (expected one of *, both, client, server)",
            m.environment
        ));
    }
    if m.license.trim().is_empty() {
        warnings.push("manifest does not declare a 'license' field".to_string());
    }
    if let Some(ref aw) = m.access_widener {
        if let Err(e) = validate_archive_entry_path(aw) {
            errors.push(format!("invalid accessWidener path '{}': {e}", aw));
        }
    }
    for mixin in &m.mixins {
        if let Err(e) = validate_archive_entry_path(mixin) {
            errors.push(format!("invalid mixin config path '{}': {e}", mixin));
        }
    }
    for jar in &m.jars {
        let rel = jar.file.trim().trim_start_matches("./");
        if let Err(e) = validate_archive_entry_path(rel) {
            errors.push(format!("invalid nested jar path '{}': {e}", jar.file));
        } else if !extracted.entry_names.iter().any(|n| n == rel) {
            errors.push(format!("declared nested jar '{}' not found in archive", rel));
        }
    }
    for hook in &m.hooks {
        if hook.target.trim().is_empty() {
            errors.push("hook declaration has empty target".to_string());
        }
        let phase_lc = hook.phase.trim().to_ascii_lowercase();
        if !matches!(phase_lc.as_str(), "pre" | "modify_value" | "post") {
            errors.push(format!(
                "invalid hook phase '{}' for target '{}' (expected pre, modify_value, or post)",
                hook.phase, hook.target
            ));
        }
    }

    for (dep_id, pred) in m
        .depends
        .iter()
        .chain(m.recommends.iter())
        .chain(m.suggests.iter())
        .chain(m.conflicts.iter())
        .chain(m.breaks.iter())
    {
        if let Err(e) = VersionPredicate::parse(pred) {
            errors.push(format!(
                "invalid version predicate '{}' for '{}': {e}",
                pred, dep_id
            ));
        }
    }

    let mut exported_hooks = Vec::new();
    let mut imported_host_fns = Vec::new();
    let mut wasm_bytes_size = 0usize;

    if let Some(wasm) = &extracted.wasm_bytes {
        wasm_bytes_size = wasm.len();
        match inspect_wasm(wasm) {
            Ok(insp) => {
                for imp in &insp.imports {
                    if !KNOWN_HOST_MODULES.contains(&imp.module.as_str()) {
                        errors.push(format!(
                            "unsupported WASM import module '{}' for '{}'",
                            imp.module, imp.name
                        ));
                        continue;
                    }
                    if imp.kind == 0 {
                        imported_host_fns.push(imp.name.clone());
                        if !is_known_host_function(&imp.name) {
                            errors.push(format!(
                                "unknown host function import '{}.{}'",
                                imp.module, imp.name
                            ));
                        }
                    }
                }
                for exp in &insp.exports {
                    if exp.kind == 0 && (is_known_export_hook(&exp.name) || exp.name.starts_with("dmod_")) {
                        exported_hooks.push(exp.name.clone());
                    }
                }
                if !insp.exports.iter().any(|e| e.name == "memory" && e.kind == 2) {
                    warnings.push("WASM module does not export linear 'memory'".to_string());
                }
                if exported_hooks.is_empty() {
                    warnings.push("WASM module exports no recognized dmod_* lifecycle hooks".to_string());
                }
            }
            Err(e) => {
                errors.push(e.to_string());
            }
        }
    } else if m.settings.is_empty() && m.settings_pages.is_empty() {
        warnings.push("archive contains no .wasm module (data/resource-only dmod)".to_string());
    }

    exported_hooks.sort();
    exported_hooks.dedup();
    imported_host_fns.sort();
    imported_host_fns.dedup();

    let status = if !errors.is_empty() {
        VerificationStatus::Error
    } else if !warnings.is_empty() {
        VerificationStatus::Warn
    } else {
        VerificationStatus::Ok
    };

    VerificationReport {
        status,
        mod_id: m.id.clone(),
        name: m.name.clone(),
        version: m.version.clone(),
        api_version: m.api_version.clone(),
        environment: m.environment.clone(),
        sha256: extracted.sha256_hex,
        errors,
        warnings,
        exported_hooks,
        imported_host_fns,
        wasm_bytes_size,
        settings_pages: m.settings_pages.len(),
        settings_fields: m.settings.len(),
        manifest: Some(extracted.manifest),
    }
}

pub fn verify_dmod_file(path: &Path) -> VerificationReport {
    match std::fs::read(path) {
        Ok(bytes) => verify_dmod_bytes(&bytes),
        Err(e) => VerificationReport {
            status: VerificationStatus::Error,
            mod_id: String::new(),
            name: path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string(),
            version: String::new(),
            api_version: String::new(),
            environment: String::new(),
            sha256: String::new(),
            errors: vec![format!("failed to read '{}': {e}", path.display())],
            warnings: Vec::new(),
            exported_hooks: Vec::new(),
            imported_host_fns: Vec::new(),
            wasm_bytes_size: 0,
            settings_pages: 0,
            settings_fields: 0,
            manifest: None,
        },
    }
}
