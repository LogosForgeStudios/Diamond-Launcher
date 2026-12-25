use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::str::FromStr;
use thiserror::Error;

pub const DEFAULT_NAMESPACE: &str = "minecraft";

#[derive(Debug, Error, PartialEq, Eq)]
pub enum IdentifierError {
    #[error("empty identifier")]
    Empty,
    #[error("invalid namespace character in '{0}'")]
    InvalidNamespace(String),
    #[error("invalid path character in '{0}'")]
    InvalidPath(String),
    #[error("multiple ':' separators in '{0}'")]
    MultipleColons(String),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Identifier {
    namespace: String,
    path: String,
}

impl Identifier {
    pub fn new(namespace: impl Into<String>, path: impl Into<String>) -> Result<Self, IdentifierError> {
        let namespace = namespace.into();
        let path = path.into();
        if namespace.is_empty() || !namespace.bytes().all(is_valid_namespace_byte) {
            return Err(IdentifierError::InvalidNamespace(namespace));
        }
        if path.is_empty() || !path.bytes().all(is_valid_path_byte) {
            return Err(IdentifierError::InvalidPath(path));
        }
        Ok(Self { namespace, path })
    }

    pub fn vanilla(path: impl Into<String>) -> Result<Self, IdentifierError> {
        Self::new(DEFAULT_NAMESPACE, path)
    }

    pub fn parse(raw: &str) -> Result<Self, IdentifierError> {
        if raw.is_empty() {
            return Err(IdentifierError::Empty);
        }
        let mut parts = raw.split(':');
        let first = parts.next().unwrap_or("");
        match parts.next() {
            None => Self::new(DEFAULT_NAMESPACE, first),
            Some(second) => {
                if parts.next().is_some() {
                    return Err(IdentifierError::MultipleColons(raw.to_string()));
                }
                let ns = if first.is_empty() { DEFAULT_NAMESPACE } else { first };
                Self::new(ns, second)
            }
        }
    }

    pub fn namespace(&self) -> &str {
        &self.namespace
    }

    pub fn path(&self) -> &str {
        &self.path
    }
}

fn is_valid_namespace_byte(b: u8) -> bool {
    matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-' | b'.')
}

fn is_valid_path_byte(b: u8) -> bool {
    matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-' | b'.' | b'/')
}

impl fmt::Display for Identifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.namespace, self.path)
    }
}

impl FromStr for Identifier {
    type Err = IdentifierError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl Serialize for Identifier {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for Identifier {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Self::parse(&s).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_default_and_explicit_namespaces() {
        let a = Identifier::parse("ice_caves").unwrap();
        assert_eq!(a.namespace(), "minecraft");
        assert_eq!(a.path(), "ice_caves");
        assert_eq!(a.to_string(), "minecraft:ice_caves");

        let b = Identifier::parse("minecraft:visual/has_sky_occluder").unwrap();
        assert_eq!(b.namespace(), "minecraft");
        assert_eq!(b.path(), "visual/has_sky_occluder");

        assert!(Identifier::parse("Bad:Upper").is_err());
        assert!(Identifier::parse("a:b:c").is_err());
    }
}
