pub const EPSILON: f64 = 1.0e-7;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };

    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub fn length_sq(self) -> f64 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }

    pub fn length(self) -> f64 {
        self.length_sq().sqrt()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct BlockPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl BlockPos {
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    pub const fn section_pos(self) -> SectionPos {
        SectionPos {
            x: self.x >> 4,
            y: self.y >> 4,
            z: self.z >> 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SectionPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min_x: f64,
    pub min_y: f64,
    pub min_z: f64,
    pub max_x: f64,
    pub max_y: f64,
    pub max_z: f64,
}

impl Aabb {
    pub const fn new(
        min_x: f64,
        min_y: f64,
        min_z: f64,
        max_x: f64,
        max_y: f64,
        max_z: f64,
    ) -> Self {
        Self {
            min_x,
            min_y,
            min_z,
            max_x,
            max_y,
            max_z,
        }
    }

    pub fn unit_cube() -> Self {
        Self::new(0.0, 0.0, 0.0, 1.0, 1.0, 1.0)
    }

    pub fn offset(self, dx: f64, dy: f64, dz: f64) -> Self {
        Self::new(
            self.min_x + dx,
            self.min_y + dy,
            self.min_z + dz,
            self.max_x + dx,
            self.max_y + dy,
            self.max_z + dz,
        )
    }

    pub fn intersects(self, other: Self) -> bool {
        self.min_x < other.max_x
            && self.max_x > other.min_x
            && self.min_y < other.max_y
            && self.max_y > other.min_y
            && self.min_z < other.max_z
            && self.max_z > other.min_z
    }

    pub fn clip_y(self, moving: Self, dy: f64) -> f64 {
        if moving.max_x <= self.min_x + EPSILON
            || moving.min_x >= self.max_x - EPSILON
            || moving.max_z <= self.min_z + EPSILON
            || moving.min_z >= self.max_z - EPSILON
        {
            return dy;
        }
        if dy > 0.0 && moving.max_y <= self.min_y + EPSILON {
            let d = self.min_y - moving.max_y;
            if d < dy {
                return d;
            }
        } else if dy < 0.0 && moving.min_y >= self.max_y - EPSILON {
            let d = self.max_y - moving.min_y;
            if d > dy {
                return d;
            }
        }
        dy
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct VoxelShape {
    pub boxes: Vec<Aabb>,
}

impl VoxelShape {
    pub fn empty() -> Self {
        Self { boxes: Vec::new() }
    }

    pub fn full_cube() -> Self {
        Self {
            boxes: vec![Aabb::unit_cube()],
        }
    }

    pub fn is_empty(&self) -> bool {
        self.boxes.is_empty()
    }

    pub fn clip_y(&self, moving: Aabb, mut dy: f64) -> f64 {
        for b in &self.boxes {
            dy = b.clip_y(moving, dy);
        }
        dy
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voxel_shape_clips_falling_aabb() {
        let floor = VoxelShape::full_cube();
        let player = Aabb::new(0.2, 1.5, 0.2, 0.8, 3.3, 0.8);
        let clipped = floor.clip_y(player, -1.0);
        assert!((clipped - (-0.5)).abs() < 1e-9);
    }
}
