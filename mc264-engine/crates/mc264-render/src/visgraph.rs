use crate::mesher::{Face, SectionSnapshot};
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VisibilitySet(pub u64);

impl VisibilitySet {
    #[inline]
    fn bit(a: Face, b: Face) -> u64 {
        1u64 << ((a as u32) * 6 + (b as u32))
    }

    pub fn set_visible(&mut self, a: Face, b: Face) {
        self.0 |= Self::bit(a, b) | Self::bit(b, a);
    }

    pub fn is_visible(self, a: Face, b: Face) -> bool {
        (self.0 & Self::bit(a, b)) != 0
    }
}

pub fn compute_section_visibility(snapshot: &SectionSnapshot) -> VisibilitySet {
    let mut visited = [false; 4096];
    let mut vis = VisibilitySet::default();

    for y in 0..16usize {
        for z in 0..16usize {
            for x in 0..16usize {
                let idx = (y << 8) | (z << 4) | x;
                if visited[idx] || snapshot.get(x as i32, y as i32, z as i32) != 0 {
                    continue;
                }
                let mut touched_faces = 0u8;
                let mut q = VecDeque::new();
                visited[idx] = true;
                q.push_back((x, y, z));

                while let Some((cx, cy, cz)) = q.pop_front() {
                    if cy == 15 { touched_faces |= 1 << (Face::PosY as u8); }
                    if cy == 0  { touched_faces |= 1 << (Face::NegY as u8); }
                    if cx == 15 { touched_faces |= 1 << (Face::PosX as u8); }
                    if cx == 0  { touched_faces |= 1 << (Face::NegX as u8); }
                    if cz == 15 { touched_faces |= 1 << (Face::PosZ as u8); }
                    if cz == 0  { touched_faces |= 1 << (Face::NegZ as u8); }

                    let dirs = [
                        (cx.wrapping_sub(1), cy, cz, cx > 0),
                        (cx + 1, cy, cz, cx < 15),
                        (cx, cy.wrapping_sub(1), cz, cy > 0),
                        (cx, cy + 1, cz, cy < 15),
                        (cx, cy, cz.wrapping_sub(1), cz > 0),
                        (cx, cy, cz + 1, cz < 15),
                    ];
                    for (nx, ny, nz, ok) in dirs {
                        if !ok { continue; }
                        let nidx = (ny << 8) | (nz << 4) | nx;
                        if !visited[nidx] && snapshot.get(nx as i32, ny as i32, nz as i32) == 0 {
                            visited[nidx] = true;
                            q.push_back((nx, ny, nz));
                        }
                    }
                }

                for a in Face::ALL {
                    if (touched_faces & (1 << (a as u8))) == 0 { continue; }
                    for b in Face::ALL {
                        if (touched_faces & (1 << (b as u8))) != 0 {
                            vis.set_visible(a, b);
                        }
                    }
                }
            }
        }
    }
    vis
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visgraph_blocks_visibility_through_solid_wall() {
        let mut snap = SectionSnapshot::new();
        for y in 0..16 {
            for z in 0..16 {
                snap.set(8, y, z, 1);
            }
        }
        let vis = compute_section_visibility(&snap);
        assert!(!vis.is_visible(Face::NegX, Face::PosX));
        assert!(vis.is_visible(Face::NegX, Face::PosY));
    }
}
