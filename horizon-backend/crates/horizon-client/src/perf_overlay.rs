use crate::{
    graphics::Overlay,
    hud::{HudAtlas, HudBatch, HudVertex, rgba},
    text::Text,
};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const HISTORY: usize = 160;
const REFRESH_INTERVAL: Duration = Duration::from_millis(50);

struct OverlayCache {
    at: Instant,
    key: (Overlay, u32, u32, u64, Option<u32>, usize),
    vertices: Vec<HudVertex>,
}

#[derive(Default)]
pub struct FrameGraph {
    frames: VecDeque<(f32, f32, f32)>,
    pub dynamic_scale: Option<u32>,
    cache: RefCell<Option<OverlayCache>>,
}

impl FrameGraph {
    pub fn record(&mut self, frame_ms: f32, cpu_ms: f32, gpu_ms: Option<f32>) {
        let gpu = gpu_ms.unwrap_or_else(|| self.frames.back().map_or(0.0, |f| f.2));
        if self.frames.len() == HISTORY {
            self.frames.pop_front();
        }
        self.frames.push_back((frame_ms, cpu_ms, gpu));
    }

    pub fn draw(&self, mode: Overlay, batch: &mut HudBatch, atlas: &HudAtlas) {
        if mode == Overlay::Off || self.frames.is_empty() {
            return;
        }
        let now = Instant::now();
        let key = (
            mode,
            batch.width.to_bits(),
            batch.height.to_bits(),
            atlas.font.epoch(),
            self.dynamic_scale,
            self.frames.len(),
        );
        if let Some(cached) = self.cache.borrow().as_ref()
            && cached.key == key
            && now.duration_since(cached.at) < REFRESH_INTERVAL
        {
            batch.vertices.extend_from_slice(&cached.vertices);
            return;
        }
        let start = batch.vertices.len();
        let n = self.frames.len() as f32;
        let (mut frame_sum, mut cpu_sum, mut gpu_sum, mut worst) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for &(f, c, g) in &self.frames {
            frame_sum += f;
            cpu_sum += c;
            gpu_sum += g;
            if f > worst {
                worst = f;
            }
        }
        let (frame, cpu, gpu) = (frame_sum / n, cpu_sum / n, gpu_sum / n);
        let lines = [
            match self.dynamic_scale {
                Some(scale) => format!("{:.0} fps  res {scale}%", 1000.0 / frame.max(0.001)),
                None => format!("{:.0} fps", 1000.0 / frame.max(0.001)),
            },
            format!("frame {frame:.1} ms  max {worst:.1}"),
            format!("cpu {cpu:.1}  gpu {gpu:.1} ms"),
        ];
        let width = 120.0f32.max(
            lines
                .iter()
                .map(|l| atlas.font.width(l))
                .fold(0.0, f32::max)
                + 6.0,
        );
        let x = batch.width - width - 2.0;
        let graph = if mode == Overlay::Graph { 42.0 } else { 0.0 };
        batch.fill(
            atlas,
            x,
            2.0,
            width,
            4.0 + lines.len() as f32 * 10.0 + graph,
            rgba(0, 0, 0, 144),
        );
        for (i, line) in lines.iter().enumerate() {
            let color = if i == 0 {
                rgba(255, 255, 255, 255)
            } else {
                rgba(200, 200, 200, 255)
            };
            batch.text_styled(
                atlas,
                &Text::literal(line.clone()),
                x + 3.0,
                4.0 + i as f32 * 10.0,
                color,
                true,
            );
        }
        if mode == Overlay::Graph {
            let (gy, gh) = (4.0 + lines.len() as f32 * 10.0 + 2.0, 36.0);
            let scale = gh / 33.3;
            let bar = (width - 6.0) / HISTORY as f32;
            for (i, &(ms, cpu_v, _)) in self.frames.iter().enumerate() {
                let height = (ms * scale).min(gh);
                let bx = x + 3.0 + i as f32 * bar;
                let color = if ms > 33.3 {
                    rgba(240, 90, 80, 255)
                } else if ms > 16.7 {
                    rgba(240, 200, 90, 255)
                } else {
                    rgba(110, 210, 120, 255)
                };
                batch.fill(atlas, bx, gy + gh - height, bar.max(1.0), height, color);
                let cpu_height = (cpu_v * scale).min(height);
                batch.fill(
                    atlas,
                    bx,
                    gy + gh - cpu_height,
                    bar.max(1.0),
                    cpu_height,
                    rgba(80, 140, 230, 200),
                );
            }
            for target in [16.7, 33.3] {
                let ly = gy + gh - target * scale;
                batch.fill(
                    atlas,
                    x + 3.0,
                    ly,
                    width - 6.0,
                    1.0,
                    rgba(255, 255, 255, 90),
                );
            }
        }
        let mut slot = self.cache.borrow_mut();
        match slot.as_mut() {
            Some(cached) => {
                cached.at = now;
                cached.key = key;
                cached.vertices.clear();
                cached.vertices.extend_from_slice(&batch.vertices[start..]);
            }
            None => {
                *slot = Some(OverlayCache {
                    at: now,
                    key,
                    vertices: batch.vertices[start..].to_vec(),
                });
            }
        }
    }
}
