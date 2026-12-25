use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Pod, Zeroable)]
pub struct TierAVertex {
    pub packed_pos_norm_light: u32,
    pub packed_uv: u32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Pod, Zeroable)]
pub struct TierBVertex {
    pub packed_pos_norm_light: u32,
    pub packed_sprite_tiles: u32,
    pub packed_tint_ao: u32,
}

impl TierAVertex {
    pub fn pack(x: u8, y: u8, z: u8, face: Face, ao: u8, light: u8, u: u16, v: u16) -> Self {
        let pos = ((x as u32 & 0x1F) << 0)
            | ((y as u32 & 0x1F) << 5)
            | ((z as u32 & 0x1F) << 10)
            | (((face as u32) & 0x7) << 15)
            | (((ao as u32) & 0x3) << 18)
            | (((light as u32) & 0xFF) << 20);
        let uv = (u as u32) | ((v as u32) << 16);
        Self {
            packed_pos_norm_light: pos,
            packed_uv: uv,
        }
    }
}

impl TierBVertex {
    pub fn pack(
        x: u8,
        y: u8,
        z: u8,
        face: Face,
        light: u8,
        sprite_id: u16,
        u_tiles: u8,
        v_tiles: u8,
        tint_rgb24: u32,
        ao: u8,
    ) -> Self {
        let pos = ((x as u32 & 0x1F) << 0)
            | ((y as u32 & 0x1F) << 5)
            | ((z as u32 & 0x1F) << 10)
            | (((face as u32) & 0x7) << 15)
            | (((light as u32) & 0xFF) << 20);
        let sprite_tiles =
            (sprite_id as u32) | ((u_tiles as u32) << 16) | ((v_tiles as u32) << 24);
        let tint_ao = (tint_rgb24 & 0x00FF_FFFF) | (((ao as u32) & 0x3) << 24);
        Self {
            packed_pos_norm_light: pos,
            packed_sprite_tiles: sprite_tiles,
            packed_tint_ao: tint_ao,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Face {
    PosY = 0,
    NegY = 1,
    PosX = 2,
    NegX = 3,
    PosZ = 4,
    NegZ = 5,
}

impl Face {
    pub const ALL: [Self; 6] = [
        Self::PosY,
        Self::NegY,
        Self::PosX,
        Self::NegX,
        Self::PosZ,
        Self::NegZ,
    ];

    pub const fn neighbor_offset(self) -> (i32, i32, i32) {
        match self {
            Self::PosY => (0, 1, 0),
            Self::NegY => (0, -1, 0),
            Self::PosX => (1, 0, 0),
            Self::NegX => (-1, 0, 0),
            Self::PosZ => (0, 0, 1),
            Self::NegZ => (0, 0, -1),
        }
    }

    pub const fn quad_corners(self, x: u8, y: u8, z: u8) -> [(u8, u8, u8); 4] {
        match self {
            Self::PosY => [(x, y + 1, z), (x, y + 1, z + 1), (x + 1, y + 1, z + 1), (x + 1, y + 1, z)],
            Self::NegY => [(x, y, z + 1), (x, y, z), (x + 1, y, z), (x + 1, y, z + 1)],
            Self::PosX => [(x + 1, y + 1, z + 1), (x + 1, y, z + 1), (x + 1, y, z), (x + 1, y + 1, z)],
            Self::NegX => [(x, y + 1, z), (x, y, z), (x, y, z + 1), (x, y + 1, z + 1)],
            Self::PosZ => [(x, y + 1, z + 1), (x, y, z + 1), (x + 1, y, z + 1), (x + 1, y + 1, z + 1)],
            Self::NegZ => [(x + 1, y + 1, z), (x + 1, y, z), (x, y, z), (x, y + 1, z)],
        }
    }
}

pub struct SectionSnapshot {
    blocks: [u16; 18 * 18 * 18],
}

impl Default for SectionSnapshot {
    fn default() -> Self {
        Self::new()
    }
}

impl SectionSnapshot {
    pub fn new() -> Self {
        Self {
            blocks: [0u16; 18 * 18 * 18],
        }
    }

    #[inline]
    fn idx(x: i32, y: i32, z: i32) -> usize {
        (((y + 1) as usize) * 18 + ((z + 1) as usize)) * 18 + ((x + 1) as usize)
    }

    pub fn set(&mut self, x: i32, y: i32, z: i32, block_state_id: u16) {
        self.blocks[Self::idx(x, y, z)] = block_state_id;
    }

    #[inline]
    pub fn get(&self, x: i32, y: i32, z: i32) -> u16 {
        self.blocks[Self::idx(x, y, z)]
    }
}

#[derive(Debug, Default)]
pub struct ChunkMesh {
    pub vertices: Vec<TierAVertex>,
    pub quad_count: usize,
}

pub fn mesh_section(snapshot: &SectionSnapshot) -> ChunkMesh {
    let mut mesh = ChunkMesh::default();
    for y in 0..16i32 {
        for z in 0..16i32 {
            for x in 0..16i32 {
                let block = snapshot.get(x, y, z);
                if block == 0 {
                    continue;
                }
                for face in Face::ALL {
                    let (dx, dy, dz) = face.neighbor_offset();
                    if snapshot.get(x + dx, y + dy, z + dz) != 0 {
                        continue;
                    }
                    let corners = face.quad_corners(x as u8, y as u8, z as u8);
                    let uvs = [(0u16, 0u16), (0, 65535), (65535, 65535), (65535, 0)];
                    for (i, (cx, cy, cz)) in corners.into_iter().enumerate() {
                        mesh.vertices.push(TierAVertex::pack(
                            cx, cy, cz, face, 3, 0xFF, uvs[i].0, uvs[i].1,
                        ));
                    }
                    mesh.quad_count += 1;
                }
            }
        }
    }
    mesh
}


pub fn block_face_tile_id(block_state_id: u16, face: Face) -> u16 {
    match block_state_id {
        1 => 0,
        2 => 1,
        3 => 2,
        4 => 3,
        5 => match face {
            Face::PosY => 4,
            Face::NegY => 3,
            _ => 5,
        },
        6 => 6,
        7 => 7,
        8 => 8,
        9 => 9,
        10 => match face {
            Face::PosY | Face::NegY => 11,
            _ => 10,
        },
        11 => 12,
        12 => 13,
        13 => 14,
        14 => 15,
        15 => match face {
            Face::PosY | Face::NegY => 11,
            _ => 16,
        },
        16 => 17,
        _ => 2,
    }
}

pub fn mesh_section_tier_b(snapshot: &SectionSnapshot) -> (Vec<TierBVertex>, Vec<u32>) {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for y in 0..16i32 {
        for z in 0..16i32 {
            for x in 0..16i32 {
                let block = snapshot.get(x, y, z);
                if block == 0 {
                    continue;
                }
                for face in Face::ALL {
                    let (dx, dy, dz) = face.neighbor_offset();
                    let nb = snapshot.get(x + dx, y + dy, z + dz);
                    let nb_transparent = nb == 0 || nb == 6 || nb == 11 || nb == 16;
                    if nb != 0 && (!nb_transparent || nb == block) {
                        continue;
                    }
                    let tile = block_face_tile_id(block, face) & 63;
                    let corners = face.quad_corners(x as u8, y as u8, z as u8);
                    let uv_bits: [u16; 4] = [0, 128, 192, 64];
                    let base = vertices.len() as u32;
                    for (i, (cx, cy, cz)) in corners.into_iter().enumerate() {
                        vertices.push(TierBVertex::pack(
                            cx,
                            cy,
                            cz,
                            face,
                            0xFF,
                            tile | uv_bits[i],
                            1,
                            1,
                            0xFF_FFFF,
                            3,
                        ));
                    }
                    indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
                }
            }
        }
    }
    (vertices, indices)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::size_of;

    #[test]
    fn vertex_sizes_match_mali_g52_budget() {
        assert_eq!(size_of::<TierAVertex>(), 8);
        assert_eq!(size_of::<TierBVertex>(), 12);
    }

    #[test]
    fn face_culling_emits_only_exposed_quads() {
        let mut snap = SectionSnapshot::new();
        snap.set(4, 4, 4, 1);
        snap.set(5, 4, 4, 1);
        let mesh = mesh_section(&snap);
        assert_eq!(mesh.quad_count, 10);
        assert_eq!(mesh.vertices.len(), 40);
    }
}
