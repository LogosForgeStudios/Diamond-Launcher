use crate::mesher::{Face, SectionSnapshot, TierBVertex};

#[derive(Debug, Default)]
pub struct GreedyChunkMesh {
    pub vertices: Vec<TierBVertex>,
    pub quad_count: usize,
}

pub fn greedy_mesh_top_faces(snapshot: &SectionSnapshot) -> GreedyChunkMesh {
    let mut mesh = GreedyChunkMesh::default();
    for y in 0..16i32 {
        let mut mask = [0u16; 16 * 16];
        for z in 0..16i32 {
            for x in 0..16i32 {
                let b = snapshot.get(x, y, z);
                if b != 0 && snapshot.get(x, y + 1, z) == 0 {
                    mask[(z as usize) * 16 + (x as usize)] = b;
                }
            }
        }
        let mut visited = [false; 16 * 16];
        for z in 0..16usize {
            for x in 0..16usize {
                let idx = z * 16 + x;
                let block = mask[idx];
                if block == 0 || visited[idx] {
                    continue;
                }
                let mut w = 1usize;
                while x + w < 16 && !visited[z * 16 + (x + w)] && mask[z * 16 + (x + w)] == block {
                    w += 1;
                }
                let mut h = 1usize;
                'grow_h: while z + h < 16 {
                    for dx in 0..w {
                        let cidx = (z + h) * 16 + (x + dx);
                        if visited[cidx] || mask[cidx] != block {
                            break 'grow_h;
                        }
                    }
                    h += 1;
                }
                for dz in 0..h {
                    for dx in 0..w {
                        visited[(z + dz) * 16 + (x + dx)] = true;
                    }
                }
                let x0 = x as u8;
                let z0 = z as u8;
                let x1 = (x + w) as u8;
                let z1 = (z + h) as u8;
                let py = (y + 1) as u8;
                let corners = [(x0, py, z0), (x0, py, z1), (x1, py, z1), (x1, py, z0)];
                let tiles = [(0, 0), (0, h as u8), (w as u8, h as u8), (w as u8, 0)];
                for i in 0..4 {
                    mesh.vertices.push(TierBVertex::pack(
                        corners[i].0,
                        corners[i].1,
                        corners[i].2,
                        Face::PosY,
                        0xFF,
                        block,
                        tiles[i].0,
                        tiles[i].1,
                        0x00FF_FFFF,
                        3,
                    ));
                }
                mesh.quad_count += 1;
            }
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greedy_mesher_merges_full_16x16_layer_into_single_tier_b_quad() {
        let mut snap = SectionSnapshot::new();
        for z in 0..16 {
            for x in 0..16 {
                snap.set(x, 0, z, 3);
            }
        }
        let mesh = greedy_mesh_top_faces(&snap);
        assert_eq!(mesh.quad_count, 1);
        assert_eq!(mesh.vertices.len(), 4);
    }
}
