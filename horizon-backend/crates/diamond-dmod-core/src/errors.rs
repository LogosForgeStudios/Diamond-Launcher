use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Info,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticItem {
    pub code: String,
    pub severity: DiagnosticSeverity,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mod_id: Option<String>,
}

impl DiagnosticItem {
    pub fn error(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            severity: DiagnosticSeverity::Error,
            message: message.into(),
            mod_id: None,
        }
    }

    pub fn warning(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            severity: DiagnosticSeverity::Warning,
            message: message.into(),
            mod_id: None,
        }
    }

    pub fn with_mod_id(mut self, mod_id: impl Into<String>) -> Self {
        self.mod_id = Some(mod_id.into());
        self
    }
}

#[derive(Debug, Error)]
pub enum DmodError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Archive error: {0}")]
    Archive(String),
    #[error("Zip bomb or size limit exceeded: {0}")]
    SizeLimitExceeded(String),
    #[error("Unsafe archive path traversal detected: {0}")]
    PathTraversal(String),
    #[error("Missing manifest (dmod.json) in archive")]
    MissingManifest,
    #[error("Invalid manifest: {0}")]
    InvalidManifest(String),
    #[error("Invalid SemVer '{raw}': {reason}")]
    InvalidSemVer { raw: String, reason: String },
    #[error("Duplicate mod ID '{0}'")]
    DuplicateModId(String),
    #[error("Missing required dependency '{dep}' for mod '{mod_id}' (required: {req})")]
    MissingDependency {
        mod_id: String,
        dep: String,
        req: String,
    },
    #[error("Dependency version mismatch for '{dep}' required by '{mod_id}': found {found}, required {req}")]
    VersionMismatch {
        mod_id: String,
        dep: String,
        found: String,
        req: String,
    },
    #[error("Mod '{mod_id}' conflicts with or breaks '{other}' ({req})")]
    ModConflict {
        mod_id: String,
        other: String,
        req: String,
    },
    #[error("Cyclic dependency detected involving: {0}")]
    CyclicDependency(String),
    #[error("Invalid WASM binary: {0}")]
    InvalidWasm(String),
    #[error("Unknown host function import '{0}'")]
    UnknownHostImport(String),
    #[error("Capability '{capability}' denied for mod '{mod_id}'")]
    CapabilityDenied { mod_id: String, capability: String },
    #[error("Config error: {0}")]
    Config(String),
    #[error("Registry error: {0}")]
    Registry(String),
    #[error("Hook error: {0}")]
    Hook(String),
}
