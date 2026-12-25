use hashbrown::HashMap;
use mc264_core::Identifier;
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Clone, Deserialize)]
pub struct DimensionTypeDef {
    pub height: i32,
    pub min_y: i32,
    pub logical_height: i32,
    pub coordinate_scale: f64,
    #[serde(default)]
    pub ambient_light: f32,
    #[serde(default)]
    pub has_skylight: bool,
    #[serde(default)]
    pub has_ceiling: bool,
    #[serde(default)]
    pub attributes: HashMap<String, Value>,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

impl DimensionTypeDef {
    pub fn has_sky_occluder(&self) -> bool {
        self.attributes
            .get("minecraft:visual/has_sky_occluder")
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }

    pub fn straw_bed_rule(&self) -> Option<&Value> {
        self.attributes.get("minecraft:gameplay/straw_bed_rule")
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct BiomeDef {
    pub temperature: f32,
    pub downfall: f32,
    #[serde(default)]
    pub has_precipitation: bool,
    #[serde(default)]
    pub effects: Value,
    #[serde(default)]
    pub attributes: HashMap<String, Value>,
    #[serde(default)]
    pub carvers: Value,
    #[serde(default)]
    pub features: Vec<Value>,
}

impl BiomeDef {
    pub fn natural_mob_spawns(&self) -> Option<&Value> {
        self.attributes
            .get("minecraft:gameplay/natural_mob_spawns")
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct TimelineKeyframe {
    pub ticks: u64,
    pub value: Value,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TimelineTrack {
    #[serde(default)]
    pub ease: Option<Value>,
    #[serde(default)]
    pub modifier: Option<String>,
    pub keyframes: Vec<TimelineKeyframe>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TimelineDef {
    pub clock: Identifier,
    #[serde(default)]
    pub period_ticks: Option<u64>,
    #[serde(default)]
    pub tracks: HashMap<String, TimelineTrack>,
}

impl TimelineDef {
    pub fn sample_discrete_track(&self, track_key: &str, tick: u64) -> Option<&Value> {
        let track = self.tracks.get(track_key)?;
        if track.keyframes.is_empty() {
            return None;
        }
        let wrapped = match self.period_ticks {
            Some(period) if period > 0 => tick % period,
            _ => tick,
        };
        let mut active = &track.keyframes[track.keyframes.len() - 1];
        for kf in &track.keyframes {
            if kf.ticks <= wrapped {
                active = kf;
            } else {
                break;
            }
        }
        Some(&active.value)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct JukeboxSongDef {
    pub comparator_output: u8,
    pub description: Value,
    pub length_in_seconds: f32,
    pub sound_event: Identifier,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum SoundRef {
    Id(Identifier),
    Inline(Value),
}

#[derive(Debug, Clone, Deserialize)]
pub struct BlockSoundSetDef {
    #[serde(default)]
    pub break_sound: Option<SoundRef>,
    #[serde(default)]
    pub fall_sound: Option<SoundRef>,
    #[serde(default)]
    pub hit_sound: Option<SoundRef>,
    #[serde(default)]
    pub place_sound: Option<SoundRef>,
    #[serde(default)]
    pub step_sound: Option<SoundRef>,
    #[serde(default)]
    pub volume: Option<f32>,
    #[serde(default)]
    pub pitch: Option<f32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DispenseBehaviorStep {
    #[serde(rename = "type")]
    pub kind: Identifier,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SulfurCubeArchetypeDef {
    #[serde(default)]
    pub attribute_modifiers: Vec<Value>,
    pub items: String,
    #[serde(default)]
    pub knockback_modifiers: Value,
    #[serde(default)]
    pub location_based_effects: Vec<Value>,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DamageTypeDef {
    pub message_id: String,
    pub exhaustion: f32,
    pub scaling: String,
    #[serde(default)]
    pub effects: Option<String>,
    #[serde(default)]
    pub death_message_type: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RecipeDef {
    #[serde(rename = "type")]
    pub kind: Identifier,
    #[serde(flatten)]
    pub payload: HashMap<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LootTableDef {
    #[serde(rename = "type", default)]
    pub kind: Option<Identifier>,
    #[serde(default)]
    pub pools: Vec<Value>,
    #[serde(default)]
    pub functions: Vec<Value>,
    #[serde(default)]
    pub random_sequence: Option<Identifier>,
}
