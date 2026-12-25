pub const AUDIO_RING_FRAMES: usize = 4096;

pub struct PcmRingBuffer {
    samples: Box<[[f32; 2]; AUDIO_RING_FRAMES]>,
    read_idx: usize,
    write_idx: usize,
}

impl Default for PcmRingBuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl PcmRingBuffer {
    pub fn new() -> Self {
        Self {
            samples: vec![[0.0, 0.0]; AUDIO_RING_FRAMES]
                .into_boxed_slice()
                .try_into()
                .expect("exact ring size"),
            read_idx: 0,
            write_idx: 0,
        }
    }

    pub fn push_frame(&mut self, left: f32, right: f32) -> bool {
        let next = (self.write_idx + 1) % AUDIO_RING_FRAMES;
        if next == self.read_idx {
            return false;
        }
        self.samples[self.write_idx] = [left.clamp(-1.0, 1.0), right.clamp(-1.0, 1.0)];
        self.write_idx = next;
        true
    }

    pub fn pop_into_slice(&mut self, dst: &mut [[f32; 2]]) -> usize {
        let mut count = 0;
        for slot in dst.iter_mut() {
            if self.read_idx == self.write_idx {
                *slot = [0.0, 0.0];
            } else {
                *slot = self.samples[self.read_idx];
                self.read_idx = (self.read_idx + 1) % AUDIO_RING_FRAMES;
                count += 1;
            }
        }
        count
    }
}

pub fn mix_mono_into_stereo(src_mono: &[f32], gain_l: f32, gain_r: f32, dst: &mut [[f32; 2]]) {
    let n = src_mono.len().min(dst.len());
    for i in 0..n {
        dst[i][0] = (dst[i][0] + src_mono[i] * gain_l).clamp(-1.0, 1.0);
        dst[i][1] = (dst[i][1] + src_mono[i] * gain_r).clamp(-1.0, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_alloc_pcm_ring_mixes_and_drains_cleanly() {
        let mut ring = PcmRingBuffer::new();
        let mut mix = [[0.0f32; 2]; 4];
        mix_mono_into_stereo(&[0.5, -0.5, 0.25, 1.0], 0.8, 0.4, &mut mix);
        for frame in mix {
            assert!(ring.push_frame(frame[0], frame[1]));
        }
        let mut out = [[0.0f32; 2]; 6];
        let popped = ring.pop_into_slice(&mut out);
        assert_eq!(popped, 4);
        assert!((out[0][0] - 0.4).abs() < 1e-5);
        assert_eq!(out[4], [0.0, 0.0]);
    }
}
