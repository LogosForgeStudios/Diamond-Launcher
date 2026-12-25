use mc264_core::{DATA_PACK_MAJOR, DATA_PACK_MINOR, RESOURCE_PACK_MAJOR, RESOURCE_PACK_MINOR};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PackFormat {
    pub major: u32,
    pub minor: u32,
}

impl PackFormat {
    pub const RESOURCE_26_4: Self = Self {
        major: RESOURCE_PACK_MAJOR,
        minor: RESOURCE_PACK_MINOR,
    };
    pub const DATA_26_4: Self = Self {
        major: DATA_PACK_MAJOR,
        minor: DATA_PACK_MINOR,
    };

    pub fn is_compatible_with(self, min: PackFormat, max: PackFormat) -> bool {
        self >= min && self <= max
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct PackSection {
    pub description: Value,
    #[serde(default)]
    pub min_format: Option<Value>,
    #[serde(default)]
    pub max_format: Option<Value>,
    #[serde(default)]
    pub pack_format: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PackMcmeta {
    pub pack: PackSection,
}

impl PackMcmeta {
    pub fn parse_format_value(v: &Value) -> Option<PackFormat> {
        match v {
            Value::Number(n) => n.as_u64().map(|m| PackFormat {
                major: m as u32,
                minor: 0,
            }),
            Value::Array(arr) => {
                let major = arr.first()?.as_u64()? as u32;
                let minor = arr.get(1).and_then(Value::as_u64).unwrap_or(0) as u32;
                Some(PackFormat { major, minor })
            }
            _ => None,
        }
    }

    pub fn supports_resource_26_4(&self) -> bool {
        self.supports_format(PackFormat::RESOURCE_26_4)
    }

    pub fn supports_data_26_4(&self) -> bool {
        self.supports_format(PackFormat::DATA_26_4)
    }

    pub fn supports_format(&self, target: PackFormat) -> bool {
        if let (Some(min_v), Some(max_v)) = (&self.pack.min_format, &self.pack.max_format) {
            if let (Some(min), Some(max)) = (
                Self::parse_format_value(min_v),
                Self::parse_format_value(max_v),
            ) {
                return target.is_compatible_with(min, max);
            }
        }
        if let Some(pf) = self.pack.pack_format {
            return pf == target.major;
        }
        false
    }
}
