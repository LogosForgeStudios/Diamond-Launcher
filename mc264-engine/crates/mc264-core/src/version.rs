use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const MC_VERSION_ID: &str = "26.4";
pub const WORLD_VERSION: u32 = 5136;
pub const PROTOCOL_VERSION: u32 = 778;
pub const RESOURCE_PACK_MAJOR: u32 = 104;
pub const RESOURCE_PACK_MINOR: u32 = 0;
pub const DATA_PACK_MAJOR: u32 = 129;
pub const DATA_PACK_MINOR: u32 = 0;
pub const ASSET_INDEX_ID: &str = "36";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackVersion {
    pub resource_major: u32,
    pub resource_minor: u32,
    pub data_major: u32,
    pub data_minor: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionInfo {
    pub id: String,
    pub name: String,
    pub world_version: u32,
    pub series_id: String,
    pub protocol_version: u32,
    pub pack_version: PackVersion,
    pub build_time: String,
    #[serde(default)]
    pub stable: bool,
}

#[derive(Debug, Error)]
pub enum VersionError {
    #[error("version mismatch: expected Minecraft {expected}, found {found}")]
    WrongVersionId { expected: &'static str, found: String },
    #[error("world_version mismatch: expected {expected}, found {found}")]
    WrongWorldVersion { expected: u32, found: u32 },
    #[error("protocol_version mismatch: expected {expected}, found {found}")]
    WrongProtocolVersion { expected: u32, found: u32 },
    #[error("resource pack version mismatch: expected {expected_major}.{expected_minor}, found {found_major}.{found_minor}")]
    WrongResourcePackVersion {
        expected_major: u32,
        expected_minor: u32,
        found_major: u32,
        found_minor: u32,
    },
    #[error("data pack version mismatch: expected {expected_major}.{expected_minor}, found {found_major}.{found_minor}")]
    WrongDataPackVersion {
        expected_major: u32,
        expected_minor: u32,
        found_major: u32,
        found_minor: u32,
    },
}

impl VersionInfo {
    pub fn validate_is_26_4(&self) -> Result<(), VersionError> {
        if self.id != MC_VERSION_ID {
            return Err(VersionError::WrongVersionId {
                expected: MC_VERSION_ID,
                found: self.id.clone(),
            });
        }
        if self.world_version != WORLD_VERSION {
            return Err(VersionError::WrongWorldVersion {
                expected: WORLD_VERSION,
                found: self.world_version,
            });
        }
        if self.protocol_version != PROTOCOL_VERSION {
            return Err(VersionError::WrongProtocolVersion {
                expected: PROTOCOL_VERSION,
                found: self.protocol_version,
            });
        }
        if self.pack_version.resource_major != RESOURCE_PACK_MAJOR
            || self.pack_version.resource_minor != RESOURCE_PACK_MINOR
        {
            return Err(VersionError::WrongResourcePackVersion {
                expected_major: RESOURCE_PACK_MAJOR,
                expected_minor: RESOURCE_PACK_MINOR,
                found_major: self.pack_version.resource_major,
                found_minor: self.pack_version.resource_minor,
            });
        }
        if self.pack_version.data_major != DATA_PACK_MAJOR
            || self.pack_version.data_minor != DATA_PACK_MINOR
        {
            return Err(VersionError::WrongDataPackVersion {
                expected_major: DATA_PACK_MAJOR,
                expected_minor: DATA_PACK_MINOR,
                found_major: self.pack_version.data_major,
                found_minor: self.pack_version.data_minor,
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_exact_26_4_and_rejects_26_3() {
        let v264 = VersionInfo {
            id: "26.4".into(),
            name: "26.4".into(),
            world_version: 5136,
            series_id: "main".into(),
            protocol_version: 778,
            pack_version: PackVersion {
                resource_major: 104,
                resource_minor: 0,
                data_major: 129,
                data_minor: 0,
            },
            build_time: "2026-12-08T09:53:28+00:00".into(),
            stable: true,
        };
        assert!(v264.validate_is_26_4().is_ok());

        let mut v263 = v264.clone();
        v263.id = "26.3".into();
        v263.world_version = 5023;
        v263.protocol_version = 777;
        assert!(matches!(
            v263.validate_is_26_4(),
            Err(VersionError::WrongVersionId { .. })
        ));
    }
}
