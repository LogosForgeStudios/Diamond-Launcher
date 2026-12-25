use crate::AssetError;
use serde::Deserialize;
use serde_json::Value;
use std::io::Cursor;

#[derive(Debug, Clone)]
pub struct DecodedTexture {
    pub width: u32,
    pub height: u32,
    pub rgba8: Vec<u8>,
}

impl DecodedTexture {
    pub fn decode_png(path: &str, bytes: &[u8]) -> Result<Self, AssetError> {
        let mut decoder = png::Decoder::new(Cursor::new(bytes));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder.read_info().map_err(|source| AssetError::Png {
            path: path.to_string(),
            source,
        })?;
        let mut buf = vec![0u8; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buf).map_err(|source| AssetError::Png {
            path: path.to_string(),
            source,
        })?;
        let raw = &buf[..info.buffer_size()];
        let pixel_count = (info.width as usize) * (info.height as usize);
        let mut rgba8 = Vec::with_capacity(pixel_count * 4);
        match info.color_type {
            png::ColorType::Rgba => rgba8.extend_from_slice(raw),
            png::ColorType::Rgb => {
                for chunk in raw.chunks_exact(3) {
                    rgba8.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
                }
            }
            png::ColorType::GrayscaleAlpha => {
                for chunk in raw.chunks_exact(2) {
                    rgba8.extend_from_slice(&[chunk[0], chunk[0], chunk[0], chunk[1]]);
                }
            }
            png::ColorType::Grayscale => {
                for &g in raw {
                    rgba8.extend_from_slice(&[g, g, g, 255]);
                }
            }
            png::ColorType::Indexed => {
                rgba8.extend_from_slice(raw);
            }
        }
        Ok(Self {
            width: info.width,
            height: info.height,
            rgba8,
        })
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct TextureMcmeta {
    #[serde(default)]
    pub animation: Option<AnimationMeta>,
    #[serde(default)]
    pub gui: Option<Value>,
    #[serde(default)]
    pub texture: Option<Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AnimationMeta {
    #[serde(default = "default_frametime")]
    pub frametime: u32,
    #[serde(default)]
    pub interpolate: bool,
    #[serde(default)]
    pub width: Option<u32>,
    #[serde(default)]
    pub height: Option<u32>,
    #[serde(default)]
    pub frames: Vec<Value>,
}

fn default_frametime() -> u32 {
    1
}
