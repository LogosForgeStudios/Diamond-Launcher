use bytemuck::{Pod, Zeroable};

#[derive(Debug, Clone, Copy)]
pub struct Plane {
    pub nx: f32,
    pub ny: f32,
    pub nz: f32,
    pub d: f32,
}

impl Plane {
    fn from_raw(a: f32, b: f32, c: f32, d: f32) -> Self {
        let len = (a * a + b * b + c * c).sqrt().max(1e-7);
        Self {
            nx: a / len,
            ny: b / len,
            nz: c / len,
            d: d / len,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Frustum {
    pub planes: [Plane; 6],
}

impl Frustum {
    pub fn from_view_proj(m: [[f32; 4]; 4]) -> Self {
        let row = |r: usize| [m[0][r], m[1][r], m[2][r], m[3][r]];
        let r0 = row(0);
        let r1 = row(1);
        let r2 = row(2);
        let r3 = row(3);
        let add = |a: [f32; 4], b: [f32; 4]| Plane::from_raw(a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]);
        let sub = |a: [f32; 4], b: [f32; 4]| Plane::from_raw(a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]);
        Self {
            planes: [
                add(r3, r0),
                sub(r3, r0),
                add(r3, r1),
                sub(r3, r1),
                add(r3, r2),
                sub(r3, r2),
            ],
        }
    }

    pub fn intersects_aabb(&self, min: [f32; 3], max: [f32; 3]) -> bool {
        for p in &self.planes {
            let px = if p.nx >= 0.0 { max[0] } else { min[0] };
            let py = if p.ny >= 0.0 { max[1] } else { min[1] };
            let pz = if p.nz >= 0.0 { max[2] } else { min[2] };
            if p.nx * px + p.ny * py + p.nz * pz + p.d < 0.0 {
                return false;
            }
        }
        true
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct FogUniforms {
    pub color: [f32; 4],
    pub start: f32,
    pub end: f32,
    pub shape: u32,
    pub _pad: u32,
}

impl FogUniforms {
    pub fn from_rgb_hex(hex: u32, start: f32, end: f32) -> Self {
        let r = ((hex >> 16) & 0xFF) as f32 / 255.0;
        let g = ((hex >> 8) & 0xFF) as f32 / 255.0;
        let b = (hex & 0xFF) as f32 / 255.0;
        Self {
            color: [r, g, b, 1.0],
            start,
            end,
            shape: 0,
            _pad: 0,
        }
    }

    pub fn ice_caves(render_distance_blocks: f32) -> Self {
        Self::from_rgb_hex(0x14559b, render_distance_blocks * 0.25, render_distance_blocks * 0.9)
    }

    pub fn powder_snow() -> Self {
        Self::from_rgb_hex(0x9FB7C9, 0.0, 2.0)
    }
}

pub struct Lightmap16x16 {
    pub rgba8: [u8; 16 * 16 * 4],
}

impl Lightmap16x16 {
    pub fn generate(sky_factor: f32, ambient: f32, gamma: f32) -> Self {
        let mut rgba8 = [0u8; 16 * 16 * 4];
        for sky in 0..16 {
            for block in 0..16 {
                let s = (sky as f32 / 15.0) * sky_factor;
                let b = block as f32 / 15.0;
                let base_r = (b * 1.0 + s * 0.92 + ambient).clamp(0.0, 1.0);
                let base_g = (b * 0.90 + s * 0.96 + ambient).clamp(0.0, 1.0);
                let base_b = (b * 0.72 + s * 1.0 + ambient).clamp(0.0, 1.0);
                let lift = |v: f32| -> u8 {
                    let g = v * (1.0 - gamma) + (1.0 - (1.0 - v).powi(4)) * gamma;
                    (g.clamp(0.0, 1.0) * 255.0).round() as u8
                };
                let idx = (sky * 16 + block) * 4;
                rgba8[idx] = lift(base_r);
                rgba8[idx + 1] = lift(base_g);
                rgba8[idx + 2] = lift(base_b);
                rgba8[idx + 3] = 255;
            }
        }
        Self { rgba8 }
    }

    pub fn sample_rgba(&self, block_light: u8, sky_light: u8) -> [u8; 4] {
        let idx = ((sky_light.min(15) as usize) * 16 + (block_light.min(15) as usize)) * 4;
        [
            self.rgba8[idx],
            self.rgba8[idx + 1],
            self.rgba8[idx + 2],
            self.rgba8[idx + 3],
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frustum_culling_ice_caves_fog_and_lightmap_work() {
        let identity = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
        let frustum = Frustum::from_view_proj(identity);
        assert!(frustum.intersects_aabb([-0.5, -0.5, -0.5], [0.5, 0.5, 0.5]));
        assert!(!frustum.intersects_aabb([2.0, 2.0, 2.0], [3.0, 3.0, 3.0]));

        let fog = FogUniforms::ice_caves(128.0);
        assert!((fog.color[2] - (0x9b as f32 / 255.0)).abs() < 1e-4);

        let lm = Lightmap16x16::generate(1.0, 0.04, 0.5);
        assert!(lm.sample_rgba(15, 15)[0] > lm.sample_rgba(0, 0)[0]);
    }
}
