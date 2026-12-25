use crate::chunk::Chunk;
use crate::terrain::{BLOCK_AIR, BLOCK_BRITTLE_ICE, BLOCK_PACKED_ICE};

pub const BLOCK_ICICLE: u32 = 9;
pub const BLOCK_ICE_CRYSTAL: u32 = 10;
pub const BLOCK_CALCITE: u32 = 11;

pub fn place_ice_crevasse(chunk: &mut Chunk, local_x: usize, center_y: i32, local_z: usize, radius: i32) -> usize {
    let mut carved = 0;
    for dy in -radius..=radius {
        for dz in -radius..=radius {
            for dx in -radius..=radius {
                let nx = local_x as i32 + dx;
                let ny = center_y + dy;
                let nz = local_z as i32 + dz;
                if !(0..16).contains(&nx) || !(0..16).contains(&nz) || ny < -58 || ny > 60 {
                    continue;
                }
                let dist_sq = dx * dx + (dy * dy) / 2 + dz * dz;
                if dist_sq <= radius * radius {
                    if dist_sq == radius * radius {
                        chunk.set_block(nx as usize, ny, nz as usize, BLOCK_PACKED_ICE);
                    } else {
                        chunk.set_block(nx as usize, ny, nz as usize, BLOCK_AIR);
                    }
                    carved += 1;
                }
            }
        }
    }
    carved
}

pub fn place_large_icicle(chunk: &mut Chunk, local_x: usize, ceiling_y: i32, local_z: usize, length: i32) -> usize {
    let mut placed = 0;
    for step in 0..length {
        let y = ceiling_y - step;
        if y < -60 {
            break;
        }
        let block = if step == 0 {
            BLOCK_PACKED_ICE
        } else {
            BLOCK_ICICLE
        };
        chunk.set_block(local_x, y, local_z, block);
        placed += 1;
    }
    placed
}

pub fn place_ice_crystal_cluster(chunk: &mut Chunk, local_x: usize, y: i32, local_z: usize) -> usize {
    let offsets = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)];
    let mut placed = 0;
    for (dx, dz) in offsets {
        let nx = local_x as i32 + dx;
        let nz = local_z as i32 + dz;
        if (0..16).contains(&nx) && (0..16).contains(&nz) {
            chunk.set_block(nx as usize, y, nz as usize, BLOCK_ICE_CRYSTAL);
            placed += 1;
        }
    }
    placed
}

pub fn place_brittle_ice_bridge(chunk: &mut Chunk, y: i32, z: usize, x0: usize, x1: usize) -> usize {
    let mut placed = 0;
    for x in x0..=x1.min(15) {
        chunk.set_block(x, y, z.min(15), BLOCK_BRITTLE_ICE);
        placed += 1;
    }
    placed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::generate_overworld_chunk;

    #[test]
    fn ice_caves_features_carve_crevasse_and_place_icicles_crystals_and_brittle_ice() {
        let mut chunk = generate_overworld_chunk(0, 0, 264);
        assert!(place_ice_crevasse(&mut chunk, 8, 16, 8, 3) > 10);
        assert_eq!(place_large_icicle(&mut chunk, 8, 19, 8, 4), 4);
        assert_eq!(chunk.get_block(8, 16, 8), BLOCK_ICICLE);
        assert_eq!(place_ice_crystal_cluster(&mut chunk, 4, 14, 4), 5);
        assert_eq!(chunk.get_block(4, 14, 4), BLOCK_ICE_CRYSTAL);
        assert_eq!(place_brittle_ice_bridge(&mut chunk, 12, 8, 5, 10), 6);
        assert_eq!(chunk.get_block(7, 12, 8), BLOCK_BRITTLE_ICE);
    }
}
