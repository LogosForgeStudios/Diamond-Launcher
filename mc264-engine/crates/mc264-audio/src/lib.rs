pub mod mixer_runtime;
pub use mixer_runtime::{ActiveVoice, ListenerState, MIX_QUANTUM_FRAMES, RealtimeAudioEngine};
pub mod ogg_stream;
pub use ogg_stream::{DecodedOgg, decode_ogg_vorbis_bytes, decode_ogg_vorbis_reader, push_interleaved_to_ring};
pub mod pcm_ring;
pub use pcm_ring::{AUDIO_RING_FRAMES, PcmRingBuffer, mix_mono_into_stereo};
use hashbrown::HashMap;
use mc264_core::{Identifier, Vec3};
use mc264_registry::JukeboxSongDef;
use std::collections::VecDeque;

pub const SFX_PCM_LRU_BUDGET_BYTES: usize = 24 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SoundSource {
    Master = 0,
    Music = 1,
    Records = 2,
    Weather = 3,
    Blocks = 4,
    Hostile = 5,
    Neutral = 6,
    Players = 7,
    Ambient = 8,
    Voice = 9,
    Ui = 10,
}

impl SoundSource {
    pub const COUNT: usize = 11;
}

#[derive(Debug, Clone)]
pub struct AudioMixer {
    volumes: [f32; SoundSource::COUNT],
    cached_sfx_bytes: usize,
    sfx_lru: VecDeque<(Identifier, usize)>,
    sfx_map: HashMap<Identifier, usize>,
}

impl Default for AudioMixer {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioMixer {
    pub fn new() -> Self {
        Self {
            volumes: [1.0; SoundSource::COUNT],
            cached_sfx_bytes: 0,
            sfx_lru: VecDeque::new(),
            sfx_map: HashMap::new(),
        }
    }

    pub fn set_volume(&mut self, source: SoundSource, volume: f32) {
        self.volumes[source as usize] = volume.clamp(0.0, 1.0);
    }

    pub fn effective_gain(&self, source: SoundSource, listener: Vec3, emitter: Vec3, attenuation_dist: f32) -> f32 {
        let base = self.volumes[SoundSource::Master as usize] * self.volumes[source as usize];
        if attenuation_dist <= 0.0 {
            return base;
        }
        let dx = emitter.x - listener.x;
        let dy = emitter.y - listener.y;
        let dz = emitter.z - listener.z;
        let dist = (dx * dx + dy * dy + dz * dz).sqrt() as f32;
        let atten = (1.0 - dist / attenuation_dist).clamp(0.0, 1.0);
        base * atten
    }

    pub fn cache_sfx(&mut self, id: Identifier, byte_len: usize) {
        if self.sfx_map.contains_key(&id) {
            return;
        }
        while self.cached_sfx_bytes + byte_len > SFX_PCM_LRU_BUDGET_BYTES {
            let Some((old_id, old_len)) = self.sfx_lru.pop_front() else {
                break;
            };
            self.sfx_map.remove(&old_id);
            self.cached_sfx_bytes = self.cached_sfx_bytes.saturating_sub(old_len);
        }
        self.cached_sfx_bytes += byte_len;
        self.sfx_map.insert(id.clone(), byte_len);
        self.sfx_lru.push_back((id, byte_len));
    }

    pub fn cached_bytes(&self) -> usize {
        self.cached_sfx_bytes
    }
}

#[derive(Debug, Clone, Default)]
pub struct JukeboxPlaylist {
    pub queue: Vec<(Identifier, JukeboxSongDef)>,
    pub current_index: usize,
    pub elapsed_ticks: u64,
}

impl JukeboxPlaylist {
    pub fn push_disc(&mut self, id: Identifier, song: JukeboxSongDef) {
        self.queue.push((id, song));
    }

    pub fn current_song(&self) -> Option<(&Identifier, &JukeboxSongDef)> {
        self.queue
            .get(self.current_index)
            .map(|(id, def)| (id, def))
    }

    pub fn comparator_output(&self) -> u8 {
        self.current_song().map_or(0, |(_, s)| s.comparator_output)
    }

    pub fn tick(&mut self) -> bool {
        let Some((_, song)) = self.queue.get(self.current_index) else {
            return false;
        };
        self.elapsed_ticks += 1;
        let duration_ticks = (song.length_in_seconds * 20.0).ceil() as u64;
        if self.elapsed_ticks >= duration_ticks {
            self.elapsed_ticks = 0;
            self.current_index += 1;
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_attenuation_lru_and_26_4_jukebox_playlist() {
        let mut mixer = AudioMixer::new();
        mixer.set_volume(SoundSource::Records, 0.5);
        let gain = mixer.effective_gain(
            SoundSource::Records,
            Vec3::ZERO,
            Vec3::new(8.0, 0.0, 0.0),
            16.0,
        );
        assert!((gain - 0.25).abs() < 1e-6);

        let mut playlist = JukeboxPlaylist::default();
        playlist.push_disc(
            Identifier::vanilla("flurry").unwrap(),
            JukeboxSongDef {
                comparator_output: 7,
                description: serde_json::json!({"translate": "jukebox_song.minecraft.flurry"}),
                length_in_seconds: 154.0,
                sound_event: Identifier::vanilla("music_disc.flurry").unwrap(),
            },
        );
        assert_eq!(playlist.comparator_output(), 7);
    }
}
