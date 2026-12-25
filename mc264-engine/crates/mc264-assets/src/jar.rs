use mc264_core::{Identifier, VersionError, VersionInfo};
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;
use thiserror::Error;
use zip::ZipArchive;

#[derive(Debug, Error)]
pub enum AssetError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("ZIP archive error: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("JSON parse error in '{path}': {source}")]
    Json {
        path: String,
        #[source]
        source: serde_json::Error,
    },
    #[error("PNG decode error in '{path}': {source}")]
    Png {
        path: String,
        #[source]
        source: png::DecodingError,
    },
    #[error("JAR version validation failed: {0}")]
    Version(#[from] VersionError),
    #[error("missing required entry '{0}' in 26.4 JAR")]
    MissingEntry(String),
}

pub struct Mc264Jar {
    archive: ZipArchive<BufReader<File>>,
    version: VersionInfo,
    entries: Vec<String>,
}

impl Mc264Jar {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, AssetError> {
        let file = File::open(path)?;
        let mut archive = ZipArchive::new(BufReader::new(file))?;

        let version_bytes = {
            let mut entry = archive
                .by_name("version.json")
                .map_err(|_| AssetError::MissingEntry("version.json".into()))?;
            let mut buf = Vec::with_capacity(entry.size() as usize);
            entry.read_to_end(&mut buf)?;
            buf
        };
        let version: VersionInfo =
            serde_json::from_slice(&version_bytes).map_err(|source| AssetError::Json {
                path: "version.json".into(),
                source,
            })?;
        version.validate_is_26_4()?;

        let mut entries = Vec::with_capacity(archive.len());
        for i in 0..archive.len() {
            let e = archive.by_index_raw(i)?;
            if !e.is_dir() {
                entries.push(e.name().to_string());
            }
        }

        Ok(Self {
            archive,
            version,
            entries,
        })
    }

    pub fn version(&self) -> &VersionInfo {
        &self.version
    }

    pub fn entries(&self) -> &[String] {
        &self.entries
    }

    pub fn list_prefix<'a>(&'a self, prefix: &'a str) -> impl Iterator<Item = &'a str> + 'a {
        self.entries
            .iter()
            .filter(move |name| name.starts_with(prefix))
            .map(String::as_str)
    }

    pub fn list_json_under<'a>(&'a self, prefix: &'a str) -> impl Iterator<Item = &'a str> + 'a {
        self.entries
            .iter()
            .filter(move |name| name.starts_with(prefix) && name.ends_with(".json"))
            .map(String::as_str)
    }

    pub fn contains(&self, entry: &str) -> bool {
        self.entries.iter().any(|n| n == entry)
    }

    pub fn read_bytes(&mut self, path: &str) -> Result<Vec<u8>, AssetError> {
        let mut entry = self
            .archive
            .by_name(path)
            .map_err(|_| AssetError::MissingEntry(path.to_string()))?;
        let mut buf = Vec::with_capacity(entry.size() as usize);
        entry.read_to_end(&mut buf)?;
        Ok(buf)
    }

    pub fn read_string(&mut self, path: &str) -> Result<String, AssetError> {
        let bytes = self.read_bytes(path)?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    pub fn read_json<T: serde::de::DeserializeOwned>(&mut self, path: &str) -> Result<T, AssetError> {
        let bytes = self.read_bytes(path)?;
        serde_json::from_slice(&bytes).map_err(|source| AssetError::Json {
            path: path.to_string(),
            source,
        })
    }

    pub fn entry_to_identifier(path: &str, root_prefix: &str, suffix: &str) -> Option<Identifier> {
        let rest = path.strip_prefix(root_prefix)?.strip_suffix(suffix)?;
        let (namespace, inner) = rest.split_once('/')?;
        Identifier::new(namespace, inner).ok()
    }
}
