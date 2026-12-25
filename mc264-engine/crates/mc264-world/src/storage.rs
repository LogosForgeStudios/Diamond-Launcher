use crate::anvil::{CompressionType, RegionFile};
use crate::nbt::{NbtCompound, NbtTag};
use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use mc264_core::{MC_VERSION_ID, WORLD_VERSION};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub struct LevelDat {
    pub level_name: String,
    pub data_version: i32,
    pub version_name: String,
    pub seed: i64,
    pub day_time: i64,
    pub game_time: i64,
    pub spawn_x: i32,
    pub spawn_y: i32,
    pub spawn_z: i32,
    pub difficulty: u8,
    pub hardcore: bool,
}

impl LevelDat {
    pub fn new_26_4(level_name: impl Into<String>, seed: i64) -> Self {
        Self {
            level_name: level_name.into(),
            data_version: WORLD_VERSION as i32,
            version_name: MC_VERSION_ID.to_string(),
            seed,
            day_time: 0,
            game_time: 0,
            spawn_x: 0,
            spawn_y: 80,
            spawn_z: 0,
            difficulty: 2,
            hardcore: false,
        }
    }

    pub fn to_nbt(&self) -> NbtCompound {
        let mut ver = NbtCompound::new();
        ver.insert("Id".into(), NbtTag::Int(self.data_version));
        ver.insert("Name".into(), NbtTag::String(self.version_name.clone()));
        ver.insert("Snapshot".into(), NbtTag::Byte(0));

        let mut data = NbtCompound::new();
        data.insert("DataVersion".into(), NbtTag::Int(self.data_version));
        data.insert("Version".into(), NbtTag::Compound(ver));
        data.insert("LevelName".into(), NbtTag::String(self.level_name.clone()));
        data.insert("RandomSeed".into(), NbtTag::Long(self.seed));
        data.insert("DayTime".into(), NbtTag::Long(self.day_time));
        data.insert("Time".into(), NbtTag::Long(self.game_time));
        data.insert("SpawnX".into(), NbtTag::Int(self.spawn_x));
        data.insert("SpawnY".into(), NbtTag::Int(self.spawn_y));
        data.insert("SpawnZ".into(), NbtTag::Int(self.spawn_z));
        data.insert("Difficulty".into(), NbtTag::Byte(self.difficulty as i8));
        data.insert("hardcore".into(), NbtTag::Byte(i8::from(self.hardcore)));

        let mut root = NbtCompound::new();
        root.insert("Data".into(), NbtTag::Compound(data));
        root
    }

    pub fn from_nbt(root: &NbtCompound) -> std::io::Result<Self> {
        let Some(NbtTag::Compound(data)) = root.get("Data") else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "missing Data compound in level.dat",
            ));
        };
        let int = |k: &str| match data.get(k) {
            Some(NbtTag::Int(v)) => *v,
            _ => 0,
        };
        let long = |k: &str| match data.get(k) {
            Some(NbtTag::Long(v)) => *v,
            _ => 0,
        };
        let byte = |k: &str| match data.get(k) {
            Some(NbtTag::Byte(v)) => *v,
            _ => 0,
        };
        let string = |k: &str| match data.get(k) {
            Some(NbtTag::String(v)) => v.clone(),
            _ => String::new(),
        };
        let version_name = match data.get("Version") {
            Some(NbtTag::Compound(vc)) => match vc.get("Name") {
                Some(NbtTag::String(s)) => s.clone(),
                _ => String::new(),
            },
            _ => String::new(),
        };
        Ok(Self {
            level_name: string("LevelName"),
            data_version: int("DataVersion"),
            version_name,
            seed: long("RandomSeed"),
            day_time: long("DayTime"),
            game_time: long("Time"),
            spawn_x: int("SpawnX"),
            spawn_y: int("SpawnY"),
            spawn_z: int("SpawnZ"),
            difficulty: byte("Difficulty") as u8,
            hardcore: byte("hardcore") != 0,
        })
    }

    pub fn save_atomic(&self, world_dir: &Path) -> std::io::Result<()> {
        fs::create_dir_all(world_dir)?;
        let raw = NbtTag::write_root_compound("", &self.to_nbt())
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))?;
        let mut gz = GzEncoder::new(Vec::new(), Compression::default());
        gz.write_all(&raw)?;
        let compressed = gz.finish()?;

        let tmp = world_dir.join("level.dat_new");
        let cur = world_dir.join("level.dat");
        let old = world_dir.join("level.dat_old");
        fs::write(&tmp, &compressed)?;
        if cur.exists() {
            let _ = fs::rename(&cur, &old);
        }
        fs::rename(&tmp, &cur)?;
        Ok(())
    }

    pub fn load(world_dir: &Path) -> std::io::Result<Self> {
        let compressed = fs::read(world_dir.join("level.dat"))?;
        let mut dec = GzDecoder::new(&compressed[..]);
        let mut raw = Vec::new();
        dec.read_to_end(&mut raw)?;
        let (_, root) = NbtTag::read_root_compound(&raw)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))?;
        Self::from_nbt(&root)
    }
}

pub struct WorldStorage {
    root: PathBuf,
}

impl WorldStorage {
    pub fn open_or_create(root: impl Into<PathBuf>) -> std::io::Result<Self> {
        let root = root.into();
        fs::create_dir_all(root.join("region"))?;
        fs::create_dir_all(root.join("entities"))?;
        fs::create_dir_all(root.join("players"))?;
        fs::write(root.join("session.lock"), b"\xE2\x98\x83")?;
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn save_entity_chunk(
        &self,
        chunk_x: i32,
        chunk_z: i32,
        entities_nbt: &NbtCompound,
    ) -> std::io::Result<()> {
        let rx = chunk_x.div_euclid(32);
        let rz = chunk_z.div_euclid(32);
        let path = self.root.join("entities").join(format!("r.{rx}.{rz}.mca"));
        let mut region = RegionFile::new();
        region
            .write_chunk(
                chunk_x.rem_euclid(32) as u8,
                chunk_z.rem_euclid(32) as u8,
                CompressionType::Zlib,
                0,
                entities_nbt,
            )
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))?;
        fs::write(&path, region.to_bytes())
    }

    pub fn load_entity_chunk(
        &self,
        chunk_x: i32,
        chunk_z: i32,
    ) -> std::io::Result<Option<NbtCompound>> {
        let rx = chunk_x.div_euclid(32);
        let rz = chunk_z.div_euclid(32);
        let path = self.root.join("entities").join(format!("r.{rx}.{rz}.mca"));
        if !path.exists() {
            return Ok(None);
        }
        let bytes = fs::read(&path)?;
        let root = RegionFile::read_chunk_from_bytes(
            &bytes,
            chunk_x.rem_euclid(32) as u8,
            chunk_z.rem_euclid(32) as u8,
        )
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))?;
        Ok(Some(root))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_level_dat_and_entity_storage_round_trip_with_data_version_5136() {
        let dir = std::env::temp_dir().join("mc264_world_storage_test");
        let _ = fs::remove_dir_all(&dir);
        let storage = WorldStorage::open_or_create(&dir).unwrap();
        assert!(dir.join("session.lock").exists());

        let mut lvl = LevelDat::new_26_4("Deep Freeze Test", 264_5136);
        lvl.day_time = 6000;
        lvl.save_atomic(storage.root()).unwrap();
        lvl.day_time = 12000;
        lvl.save_atomic(storage.root()).unwrap();
        assert!(dir.join("level.dat_old").exists());

        let loaded = LevelDat::load(storage.root()).unwrap();
        assert_eq!(loaded.data_version, 5136);
        assert_eq!(loaded.version_name, "26.4");
        assert_eq!(loaded.day_time, 12000);
        assert_eq!(loaded.seed, 264_5136);

        let mut ent = NbtCompound::new();
        ent.insert("DataVersion".into(), NbtTag::Int(5136));
        ent.insert("EntityId".into(), NbtTag::String("minecraft:frostbite".into()));
        storage.save_entity_chunk(-1, 2, &ent).unwrap();
        let loaded_ent = storage.load_entity_chunk(-1, 2).unwrap().unwrap();
        assert_eq!(
            loaded_ent.get("EntityId"),
            Some(&NbtTag::String("minecraft:frostbite".into()))
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
