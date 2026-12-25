//! Multi-noise biome resolution over an imported immutable parameter table.
//! Vanilla biome JSON codecs and built-in preset builders remain separate work.
use super::{
    DecodeError,
    climate::{
        ClimateIndex, ClimateSampler, ClimateSearch, ClimateVolume, IndexError, Parameter,
        ParameterPoint,
    },
    density::identifier,
};
use horizon_core::density::{SampleError, SamplerContext};

/// Canonical namespaced identifier for the Minecraft 26.4 ("Deep Freeze") biome.
pub const ICE_CAVES_BIOME_ID: &str = "minecraft:ice_caves";

/// Static descriptor for a natively supported biome definition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeBiomeDescriptor {
    pub id: &'static str,
    pub base_temperature: f32,
    pub downfall: f32,
    pub has_precipitation: bool,
    pub subterranean: bool,
    pub climate_point: ParameterPoint,
}

/// Native Minecraft 26.4 ("Deep Freeze") `minecraft:ice_caves` biome descriptor:
/// cold subterranean cavern (`temperature = -0.5`, snowy precipitation, underground
/// depth band `0.2..=0.9`, cold temperature band `-1.0..=-0.45`).
pub const ICE_CAVES_BIOME: NativeBiomeDescriptor = NativeBiomeDescriptor {
    id: ICE_CAVES_BIOME_ID,
    base_temperature: -0.5,
    downfall: 0.4,
    has_precipitation: true,
    subterranean: true,
    climate_point: ParameterPoint {
        coordinates: [
            Parameter::new(-10_000, -4_500), // temperature: [-1.0, -0.45]
            Parameter::new(-10_000, 10_000), // humidity: [-1.0, 1.0]
            Parameter::new(-10_000, 10_000), // continentalness: [-1.0, 1.0]
            Parameter::new(-10_000, 10_000), // erosion: [-1.0, 1.0]
            Parameter::new(2_000, 9_000),    // depth: [0.2, 0.9] (cavern layer)
            Parameter::new(-10_000, 10_000), // weirdness: [-1.0, 1.0]
        ],
        offset: 0,
    },
};

/// Look up a native biome descriptor by bare or `"minecraft:"`-namespaced ID.
pub fn native_biome(name: &str) -> Option<NativeBiomeDescriptor> {
    let bare = name.strip_prefix("minecraft:").unwrap_or(name);
    match bare {
        "ice_caves" => Some(ICE_CAVES_BIOME),
        _ => None,
    }
}

/// Version-gated native biome lookup: only returns biomes that exist in `version`.
pub fn native_biome_for_version(
    name: &str,
    version: horizon_version::GameVersion,
) -> Option<NativeBiomeDescriptor> {
    if !crate::version_worldgen::is_biome_valid_for_version(name, version) {
        return None;
    }
    native_biome(name)
}

/// Multi-noise parameter table entry for `minecraft:ice_caves`, suitable for
/// inclusion in [`MultiNoiseBiomeSource::new`].
pub fn ice_caves_parameter_entry() -> (ParameterPoint, String) {
    (ICE_CAVES_BIOME.climate_point, ICE_CAVES_BIOME_ID.to_owned())
}

/// Identity within an immutable biome registry snapshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BiomeId(pub u32);

#[derive(Debug)]
pub enum BiomeError {
    Decode(DecodeError),
    Index(IndexError),
    Sample(SampleError),
    OutsideVolume,
}
impl std::fmt::Display for BiomeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Decode(e) => e.fmt(f),
            Self::Index(e) => e.fmt(f),
            Self::Sample(e) => e.fmt(f),
            Self::OutsideVolume => f.write_str("biome query is outside the prepared quart volume"),
        }
    }
}
impl std::error::Error for BiomeError {}
impl From<DecodeError> for BiomeError {
    fn from(e: DecodeError) -> Self {
        Self::Decode(e)
    }
}
impl From<IndexError> for BiomeError {
    fn from(e: IndexError) -> Self {
        Self::Index(e)
    }
}
impl From<SampleError> for BiomeError {
    fn from(e: SampleError) -> Self {
        Self::Sample(e)
    }
}

#[derive(Debug)]
pub struct MultiNoiseBiomeSource {
    parameters: ClimateIndex<String>,
}
impl MultiNoiseBiomeSource {
    pub fn new(entries: Vec<(ParameterPoint, String)>) -> Result<Self, BiomeError> {
        let entries = entries
            .into_iter()
            .map(|(point, name)| Ok((point, identifier(&name)?)))
            .collect::<Result<_, DecodeError>>()?;
        Ok(Self {
            parameters: ClimateIndex::new(entries)?,
        })
    }
    /// Horizon's quantized import format, not the vanilla biome definition
    /// codec: [{"coordinates":[[min,max]; six],"offset":long,"biome":id}].
    /// Built-in numeric tables stay private and are authenticated by the runner.
    pub fn from_quantized_json(json: &str) -> Result<Self, BiomeError> {
        let input: serde_json::Value = serde_json::from_str(json).map_err(DecodeError::from)?;
        let mut entries = Vec::new();
        for entry in input
            .as_array()
            .ok_or(DecodeError::Field("biome parameter list"))?
        {
            let raw = entry["coordinates"]
                .as_array()
                .filter(|v| v.len() == 6)
                .ok_or(DecodeError::Field("climate coordinates"))?;
            let mut coordinates = [Parameter::new(0, 0); 6];
            for (coordinate, raw) in coordinates.iter_mut().zip(raw) {
                let raw = raw
                    .as_array()
                    .filter(|v| v.len() == 2)
                    .ok_or(DecodeError::Field("climate interval"))?;
                *coordinate = Parameter::new(
                    raw[0]
                        .as_i64()
                        .ok_or(DecodeError::Field("climate minimum"))?,
                    raw[1]
                        .as_i64()
                        .ok_or(DecodeError::Field("climate maximum"))?,
                );
            }
            let offset = entry["offset"]
                .as_i64()
                .ok_or(DecodeError::Field("climate offset"))?;
            let biome = entry["biome"]
                .as_str()
                .ok_or(DecodeError::Field("biome identifier"))?;
            entries.push((
                ParameterPoint {
                    coordinates,
                    offset,
                },
                biome.to_owned(),
            ));
        }
        Self::new(entries)
    }
    pub fn parameters(&self) -> &ClimateIndex<String> {
        &self.parameters
    }
    pub fn resolver<'a>(&'a self, climate: &'a ClimateSampler) -> BiomeResolver<'a> {
        BiomeResolver {
            climate,
            search: self.parameters.searcher(),
        }
    }
}
#[derive(Debug)]
pub struct BiomeResolver<'a> {
    climate: &'a ClimateSampler,
    search: ClimateSearch<'a, String>,
}
impl<'a> BiomeResolver<'a> {
    pub fn sample(
        &mut self,
        context: &mut SamplerContext,
        quart: [i32; 3],
    ) -> Result<&'a str, BiomeError> {
        Ok(self
            .search
            .find(self.climate.sample(context, quart)?)?
            .as_str())
    }
    pub fn prepare_volume(
        &self,
        context: &mut SamplerContext,
        minimum: [i32; 3],
        extents: [i32; 3],
    ) -> Result<ClimateVolume, BiomeError> {
        Ok(self.climate.sample_volume(context, minimum, extents)?)
    }
    /// Query order shares the same previous-leaf state as scalar resolution.
    pub fn sample_prepared(
        &mut self,
        volume: &ClimateVolume,
        quart: [i32; 3],
    ) -> Result<&'a str, BiomeError> {
        let target = volume.target(quart).ok_or(BiomeError::OutsideVolume)?;
        Ok(self.search.find(target)?.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldgen::climate::TargetPoint;

    #[test]
    fn ice_caves_native_biome_descriptor_and_multi_noise_lookup() {
        let biome = native_biome("minecraft:ice_caves").unwrap();
        assert_eq!(native_biome("ice_caves"), Some(biome));
        assert_eq!(biome.id, ICE_CAVES_BIOME_ID);
        assert_eq!(biome.base_temperature, -0.5);
        assert!(biome.has_precipitation);
        assert!(biome.subterranean);
        assert!(native_biome("minecraft:plains").is_none());

        let surface_plains = (
            ParameterPoint {
                coordinates: [
                    Parameter::new(-1_500, 2_000),
                    Parameter::new(-10_000, 10_000),
                    Parameter::new(-10_000, 10_000),
                    Parameter::new(-10_000, 10_000),
                    Parameter::new(0, 0),
                    Parameter::new(-10_000, 10_000),
                ],
                offset: 0,
            },
            "minecraft:plains".to_owned(),
        );
        let source =
            MultiNoiseBiomeSource::new(vec![surface_plains, ice_caves_parameter_entry()]).unwrap();
        let mut search = source.parameters().searcher();
        let cold_cavern = TargetPoint::from_values([-0.6, 0.0, 0.0, 0.0, 0.5, 0.0]);
        assert_eq!(search.find(cold_cavern).unwrap(), ICE_CAVES_BIOME_ID);
        let temperate_surface = TargetPoint::from_values([0.1, 0.0, 0.0, 0.0, 0.0, 0.0]);
        assert_eq!(search.find(temperate_surface).unwrap(), "minecraft:plains");
    }
}
