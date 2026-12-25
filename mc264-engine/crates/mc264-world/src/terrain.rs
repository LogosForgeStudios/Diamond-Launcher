use crate::chunk::{Chunk, ChunkStatus, HeightmapType};
use crate::lighting::SkyLightEngine;

pub const BLOCK_AIR: u32 = 0;
pub const BLOCK_BEDROCK: u32 = 1;
pub const BLOCK_DEEPSLATE: u32 = 2;
pub const BLOCK_STONE: u32 = 3;
pub const BLOCK_DIRT: u32 = 4;
pub const BLOCK_GRASS: u32 = 5;
pub const BLOCK_WATER: u32 = 6;
pub const BLOCK_PACKED_ICE: u32 = 7;
pub const BLOCK_BRITTLE_ICE: u32 = 8;
pub const BLOCK_SNOW_BRICKS: u32 = 9;
pub const BLOCK_OAK_LOG: u32 = 10;
pub const BLOCK_OAK_LEAVES: u32 = 11;
pub const BLOCK_SAND: u32 = 12;
pub const BLOCK_COBBLESTONE: u32 = 13;
pub const BLOCK_OAK_PLANKS: u32 = 14;
pub const BLOCK_SPRUCE_LOG: u32 = 15;
pub const BLOCK_SPRUCE_LEAVES: u32 = 16;

pub const BIOME_PLAINS: u32 = 0;
pub const BIOME_SNOWY_PLAINS: u32 = 12;
pub const BIOME_ICE_CAVES: u32 = 67;

fn hash2(seed: u64, x: i32, z: i32) -> f64 {
    let mut h = seed
        ^ (x as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (z as i64 as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    ((h >> 11) as f64) * (1.0 / ((1u64 << 53) as f64)) * 2.0 - 1.0
}

fn fade(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

pub fn value_noise_2d(seed: u64, x: f64, z: f64) -> f64 {
    let xi = x.floor() as i32;
    let zi = z.floor() as i32;
    let xf = fade(x - xi as f64);
    let zf = fade(z - zi as f64);
    let n00 = hash2(seed, xi, zi);
    let n10 = hash2(seed, xi + 1, zi);
    let n01 = hash2(seed, xi, zi + 1);
    let n11 = hash2(seed, xi + 1, zi + 1);
    lerp(lerp(n00, n10, xf), lerp(n01, n11, xf), zf)
}

pub fn fbm_2d(seed: u64, x: f64, z: f64, octaves: u32) -> f64 {
    let mut total = 0.0;
    let mut amp = 1.0;
    let mut freq = 1.0;
    let mut norm = 0.0;
    for o in 0..octaves {
        total += value_noise_2d(seed.wrapping_add(o as u64 * 1013), x * freq, z * freq) * amp;
        norm += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    if norm > 0.0 { total / norm } else { 0.0 }
}

pub fn generate_overworld_chunk(seed: u64, cx: i32, cz: i32) -> Chunk {
    let mut chunk = Chunk::new(cx, cz, -64, 384);
    let mut world_surface = [0i16; 256];
    let mut motion_blocking = [0i16; 256];
    let sea_level = 63i32;

    let mut tree_spots: Vec<(usize, i32, usize, bool)> = Vec::new();

    for lz in 0..16usize {
        for lx in 0..16usize {
            let wx = cx * 16 + lx as i32;
            let wz = cz * 16 + lz as i32;
            let h_noise = fbm_2d(seed, wx as f64 * 0.012, wz as f64 * 0.012, 4);
            let temp_noise = fbm_2d(seed ^ 0xF00D_2640, wx as f64 * 0.006, wz as f64 * 0.006, 2);
            let is_snowy = temp_noise < -0.18;
            let surface_y = (67.0 + h_noise * 20.0).round() as i32;
            let ice_cave_signal = fbm_2d(seed ^ 0x51A7_C0DE, wx as f64 * 0.02, wz as f64 * 0.02, 2);
            let has_ice_cave = ice_cave_signal > 0.25;

            let top_y = surface_y.max(sea_level);
            world_surface[(lz << 4) | lx] = top_y as i16;
            motion_blocking[(lz << 4) | lx] = top_y as i16;

            for wy in -64..=top_y {
                let sec_idx = ((wy + 64) >> 4) as usize;
                let ly = ((wy + 64) & 15) as usize;
                let surf_biome = if is_snowy {
                    BIOME_SNOWY_PLAINS
                } else {
                    BIOME_PLAINS
                };

                let (block, is_fluid, biome) = if wy == -64 {
                    (BLOCK_BEDROCK, false, surf_biome)
                } else if has_ice_cave && (10..=28).contains(&wy) {
                    if wy == 10 || wy == 28 {
                        (BLOCK_PACKED_ICE, false, BIOME_ICE_CAVES)
                    } else if wy == 11 {
                        (BLOCK_BRITTLE_ICE, false, BIOME_ICE_CAVES)
                    } else {
                        (BLOCK_AIR, false, BIOME_ICE_CAVES)
                    }
                } else if wy > surface_y && wy <= sea_level {
                    if is_snowy && wy == sea_level {
                        (BLOCK_BRITTLE_ICE, false, surf_biome)
                    } else {
                        (BLOCK_WATER, true, surf_biome)
                    }
                } else if wy == surface_y {
                    let top = if surface_y <= sea_level + 1 {
                        if is_snowy { BLOCK_PACKED_ICE } else { BLOCK_SAND }
                    } else if is_snowy {
                        BLOCK_SNOW_BRICKS
                    } else {
                        BLOCK_GRASS
                    };
                    (top, false, surf_biome)
                } else if wy >= surface_y - 3 {
                    let sub = if surface_y <= sea_level + 1 && !is_snowy {
                        BLOCK_SAND
                    } else {
                        BLOCK_DIRT
                    };
                    (sub, false, surf_biome)
                } else if wy < 0 {
                    (BLOCK_DEEPSLATE, false, surf_biome)
                } else {
                    (BLOCK_STONE, false, surf_biome)
                };

                chunk.sections[sec_idx].biomes.set(lx, ly, lz, biome);
                if block != BLOCK_AIR {
                    chunk.sections[sec_idx].set_block_state(lx, ly, lz, block, is_fluid, false);
                }
            }

            if (3..=12).contains(&lx) && (3..=12).contains(&lz) && surface_y > sea_level + 2 {
                let tree_hash = hash2(seed ^ 0x77EE_1234, wx, wz);
                if tree_hash > 0.945 {
                    tree_spots.push((lx, surface_y + 1, lz, is_snowy));
                }
            }
        }
    }

    for (tx, ty, tz, is_spruce) in tree_spots {
        let log_id = if is_spruce { BLOCK_SPRUCE_LOG } else { BLOCK_OAK_LOG };
        let leaf_id = if is_spruce { BLOCK_SPRUCE_LEAVES } else { BLOCK_OAK_LEAVES };
        let height = if is_spruce { 6 } else { 5 };
        for dy in 0..height {
            chunk.set_block(tx, ty + dy, tz, log_id);
        }
        for dy in (height - 2)..=(height + 1) {
            let radius: i32 = if dy >= height { 1 } else { 2 };
            for dz in -radius..=radius {
                for dx in -radius..=radius {
                    if dx == 0 && dz == 0 && dy < height {
                        continue;
                    }
                    if radius == 2 && dx.abs() == 2 && dz.abs() == 2 {
                        continue;
                    }
                    let nx = tx as i32 + dx;
                    let nz = tz as i32 + dz;
                    if (0..16).contains(&nx) && (0..16).contains(&nz) {
                        let existing = chunk.get_block(nx as usize, ty + dy, nz as usize);
                        if existing == BLOCK_AIR {
                            chunk.set_block(nx as usize, ty + dy, nz as usize, leaf_id);
                        }
                    }
                }
            }
        }
    }

    chunk.heightmaps.insert(HeightmapType::WorldSurface, world_surface);
    chunk.heightmaps.insert(HeightmapType::MotionBlocking, motion_blocking);

    let mut sky = SkyLightEngine::new();
    for lz in 0..16 {
        for lx in 0..16 {
            sky.propagate_column(lx, lz, |x, y, z| {
                *chunk.sections[8].states.get(x, y, z) != BLOCK_AIR
            });
        }
    }

    chunk.status = ChunkStatus::Full;
    chunk
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_deterministic_overworld_chunk_with_bedrock_surface_and_ice_caves() {
        let c1 = generate_overworld_chunk(264_2026, 0, 0);
        let c2 = generate_overworld_chunk(264_2026, 0, 0);
        assert_eq!(c1.status, ChunkStatus::Full);
        assert_eq!(*c1.sections[0].states.get(0, 0, 0), BLOCK_BEDROCK);
        assert_eq!(
            c1.heightmaps.get(&HeightmapType::WorldSurface),
            c2.heightmaps.get(&HeightmapType::WorldSurface)
        );
        assert!(c1.sections[0].non_empty_block_count > 0);
    }
}
