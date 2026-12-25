use crate::pcm_ring::PcmRingBuffer;
use lewton::inside_ogg::OggStreamReader;
use std::io::{Cursor, Read, Seek};

#[derive(Debug)]
pub struct DecodedOgg {
    pub sample_rate: u32,
    pub channels: u8,
    pub samples_f32: Vec<f32>,
}

pub fn decode_ogg_vorbis_bytes(bytes: &[u8]) -> Result<DecodedOgg, String> {
    decode_ogg_vorbis_reader(Cursor::new(bytes))
}

pub fn decode_ogg_vorbis_reader<R: Read + Seek>(reader: R) -> Result<DecodedOgg, String> {
    let mut srr = OggStreamReader::new(reader).map_err(|e| format!("ogg header error: {e:?}"))?;
    let sample_rate = srr.ident_hdr.audio_sample_rate;
    let channels = srr.ident_hdr.audio_channels;
    let mut samples_f32 = Vec::new();
    while let Some(pck) = srr
        .read_dec_packet_itl()
        .map_err(|e| format!("ogg packet error: {e:?}"))?
    {
        samples_f32.reserve(pck.len());
        for s in pck {
            samples_f32.push((s as f32) / 32768.0);
        }
    }
    Ok(DecodedOgg {
        sample_rate,
        channels,
        samples_f32,
    })
}

pub fn push_interleaved_to_ring(
    decoded: &DecodedOgg,
    gain: f32,
    ring: &mut PcmRingBuffer,
) -> usize {
    let mut pushed = 0;
    if decoded.channels <= 1 {
        for &s in &decoded.samples_f32 {
            let v = s * gain;
            if !ring.push_frame(v, v) {
                break;
            }
            pushed += 1;
        }
    } else {
        let ch = decoded.channels as usize;
        for frame in decoded.samples_f32.chunks_exact(ch) {
            if !ring.push_frame(frame[0] * gain, frame[1] * gain) {
                break;
            }
            pushed += 1;
        }
    }
    pushed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_ogg_bytes_and_streams_decoded_stereo_to_ring() {
        let err = decode_ogg_vorbis_bytes(b"not-an-ogg-stream").unwrap_err();
        assert!(err.contains("ogg header error"));

        let decoded = DecodedOgg {
            sample_rate: 44100,
            channels: 2,
            samples_f32: vec![0.5, -0.5, 0.25, -0.25],
        };
        let mut ring = PcmRingBuffer::new();
        assert_eq!(push_interleaved_to_ring(&decoded, 0.5, &mut ring), 2);
        let mut out = [[0.0f32; 2]; 2];
        assert_eq!(ring.pop_into_slice(&mut out), 2);
        assert!((out[0][0] - 0.25).abs() < 1e-5);
        assert!((out[0][1] + 0.25).abs() < 1e-5);
    }
}
