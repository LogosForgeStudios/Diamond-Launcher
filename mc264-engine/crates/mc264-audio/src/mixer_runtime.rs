use crate::pcm_ring::PcmRingBuffer;
use crate::{AudioMixer, SoundSource};
use mc264_core::Vec3;

pub const MIX_QUANTUM_FRAMES: usize = 256;

#[derive(Debug, Clone, Copy)]
pub struct ListenerState {
    pub pos: Vec3,
    pub yaw_deg: f32,
}

impl Default for ListenerState {
    fn default() -> Self {
        Self {
            pos: Vec3::new(0.0, 0.0, 0.0),
            yaw_deg: 0.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ActiveVoice {
    pub source: SoundSource,
    pub pos: Vec3,
    pub attenuation_dist: f32,
    pub samples_mono: Vec<f32>,
    pub cursor: usize,
    pub looping: bool,
}

impl ActiveVoice {
    pub fn is_finished(&self) -> bool {
        !self.looping && self.cursor >= self.samples_mono.len()
    }
}

pub struct RealtimeAudioEngine {
    pub mixer: AudioMixer,
    pub listener: ListenerState,
    pub voices: Vec<ActiveVoice>,
    pub ring: PcmRingBuffer,
    scratch: [f32; MIX_QUANTUM_FRAMES * 2],
}

impl Default for RealtimeAudioEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl RealtimeAudioEngine {
    pub fn new() -> Self {
        Self {
            mixer: AudioMixer::new(),
            listener: ListenerState::default(),
            voices: Vec::new(),
            ring: PcmRingBuffer::new(),
            scratch: [0.0; MIX_QUANTUM_FRAMES * 2],
        }
    }

    pub fn spawn_voice(&mut self, voice: ActiveVoice) {
        self.voices.push(voice);
    }

    pub fn mix_quantum(&mut self) -> usize {
        self.scratch.fill(0.0);
        let yaw = self.listener.yaw_deg.to_radians();
        let right_x = yaw.cos();
        let right_z = yaw.sin();

        for voice in &mut self.voices {
            if voice.samples_mono.is_empty() {
                continue;
            }
            let gain = self.mixer.effective_gain(
                voice.source,
                self.listener.pos,
                voice.pos,
                voice.attenuation_dist,
            );
            let dx = (voice.pos.x - self.listener.pos.x) as f32;
            let dz = (voice.pos.z - self.listener.pos.z) as f32;
            let horiz = (dx * dx + dz * dz).sqrt();
            let pan = if horiz > 1e-4 && voice.attenuation_dist > 0.0 {
                ((dx * right_x + dz * right_z) / horiz).clamp(-1.0, 1.0)
            } else {
                0.0
            };
            let gain_l = gain * ((1.0 - pan) * 0.5).sqrt();
            let gain_r = gain * ((1.0 + pan) * 0.5).sqrt();

            for i in 0..MIX_QUANTUM_FRAMES {
                if voice.cursor >= voice.samples_mono.len() {
                    if voice.looping {
                        voice.cursor = 0;
                    } else {
                        break;
                    }
                }
                let s = voice.samples_mono[voice.cursor];
                voice.cursor += 1;
                self.scratch[i * 2] += s * gain_l;
                self.scratch[i * 2 + 1] += s * gain_r;
            }
        }

        self.voices.retain(|v| !v.is_finished());

        let mut pushed = 0;
        for i in 0..MIX_QUANTUM_FRAMES {
            let l = soft_clip(self.scratch[i * 2]);
            let r = soft_clip(self.scratch[i * 2 + 1]);
            if self.ring.push_frame(l, r) {
                pushed += 1;
            } else {
                break;
            }
        }
        pushed
    }
}

fn soft_clip(x: f32) -> f32 {
    x / (1.0 + x.abs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pans_right_emitter_to_right_channel_and_silences_far_emitters() {
        let mut engine = RealtimeAudioEngine::new();
        engine.listener = ListenerState {
            pos: Vec3::new(0.0, 64.0, 0.0),
            yaw_deg: 0.0,
        };
        engine.spawn_voice(ActiveVoice {
            source: SoundSource::Blocks,
            pos: Vec3::new(4.0, 64.0, 0.0),
            attenuation_dist: 16.0,
            samples_mono: vec![0.8; MIX_QUANTUM_FRAMES],
            cursor: 0,
            looping: false,
        });
        let frames = engine.mix_quantum();
        assert_eq!(frames, MIX_QUANTUM_FRAMES);
        assert!(engine.voices.is_empty());

        let mut out = [[0.0f32; 2]; MIX_QUANTUM_FRAMES];
        assert_eq!(engine.ring.pop_into_slice(&mut out), MIX_QUANTUM_FRAMES);
        let sum_l: f32 = out.iter().map(|f| f[0].abs()).sum();
        let sum_r: f32 = out.iter().map(|f| f[1].abs()).sum();
        assert!(sum_r > sum_l * 2.0, "expected strong right pan: L={sum_l}, R={sum_r}");

        engine.spawn_voice(ActiveVoice {
            source: SoundSource::Ambient,
            pos: Vec3::new(100.0, 64.0, 0.0),
            attenuation_dist: 16.0,
            samples_mono: vec![1.0; MIX_QUANTUM_FRAMES],
            cursor: 0,
            looping: false,
        });
        engine.mix_quantum();
        let mut far_out = [[0.0f32; 2]; MIX_QUANTUM_FRAMES];
        assert_eq!(engine.ring.pop_into_slice(&mut far_out), MIX_QUANTUM_FRAMES);
        let far_sum: f32 = far_out.iter().map(|f| f[0].abs() + f[1].abs()).sum();
        assert!(far_sum < 1e-6, "far voice should be silent, got {far_sum}");
    }
}
