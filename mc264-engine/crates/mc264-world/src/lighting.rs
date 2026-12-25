use std::collections::VecDeque;

pub const DATA_LAYER_BYTES: usize = 2048;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataLayer {
    Homogeneous(u8),
    Dense(Box<[u8; DATA_LAYER_BYTES]>),
}

impl DataLayer {
    pub fn empty() -> Self {
        Self::Homogeneous(0)
    }

    pub fn full_sky() -> Self {
        Self::Homogeneous(15)
    }

    #[inline]
    fn idx(x: usize, y: usize, z: usize) -> usize {
        (y << 8) | (z << 4) | x
    }

    pub fn get(&self, x: usize, y: usize, z: usize) -> u8 {
        match self {
            DataLayer::Homogeneous(v) => *v,
            DataLayer::Dense(buf) => {
                let i = Self::idx(x, y, z);
                let byte = buf[i >> 1];
                if (i & 1) == 0 {
                    byte & 0x0F
                } else {
                    (byte >> 4) & 0x0F
                }
            }
        }
    }

    pub fn set(&mut self, x: usize, y: usize, z: usize, value: u8) {
        let v = value & 0x0F;
        if let DataLayer::Homogeneous(cur) = *self {
            if cur == v {
                return;
            }
            let packed = cur | (cur << 4);
            *self = DataLayer::Dense(Box::new([packed; DATA_LAYER_BYTES]));
        }
        if let DataLayer::Dense(buf) = self {
            let i = Self::idx(x, y, z);
            let slot = &mut buf[i >> 1];
            if (i & 1) == 0 {
                *slot = (*slot & 0xF0) | v;
            } else {
                *slot = (*slot & 0x0F) | (v << 4);
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct ChunkSkyLightSources {
    min_y: i32,
    lowest_sources: [i32; 256],
}

impl ChunkSkyLightSources {
    pub fn new(min_y: i32) -> Self {
        Self {
            min_y,
            lowest_sources: [min_y; 256],
        }
    }

    pub fn set_column_height(&mut self, x: usize, z: usize, y: i32) {
        self.lowest_sources[(z << 4) | x] = y.max(self.min_y);
    }

    pub fn get_column_height(&self, x: usize, z: usize) -> i32 {
        self.lowest_sources[(z << 4) | x]
    }
}

pub struct BlockLightEngine {
    pub layer: DataLayer,
    increase_queue: VecDeque<(usize, usize, usize, u8)>,
    decrease_queue: VecDeque<(usize, usize, usize, u8)>,
}

impl Default for BlockLightEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl BlockLightEngine {
    pub fn new() -> Self {
        Self {
            layer: DataLayer::empty(),
            increase_queue: VecDeque::new(),
            decrease_queue: VecDeque::new(),
        }
    }

    pub fn add_emitter(&mut self, x: usize, y: usize, z: usize, emission: u8) {
        let level = emission.min(15);
        self.layer.set(x, y, z, level);
        self.increase_queue.push_back((x, y, z, level));
    }

    pub fn remove_emitter(&mut self, x: usize, y: usize, z: usize) {
        let old = self.layer.get(x, y, z);
        if old > 0 {
            self.layer.set(x, y, z, 0);
            self.decrease_queue.push_back((x, y, z, old));
        }
    }

    pub fn propagate(&mut self, is_opaque: impl Fn(usize, usize, usize) -> bool) {
        while let Some((x, y, z, old_level)) = self.decrease_queue.pop_front() {
            for (nx, ny, nz) in neighbors_16(x, y, z) {
                let n_level = self.layer.get(nx, ny, nz);
                if n_level != 0 && n_level < old_level {
                    self.layer.set(nx, ny, nz, 0);
                    self.decrease_queue.push_back((nx, ny, nz, n_level));
                } else if n_level >= old_level {
                    self.increase_queue.push_back((nx, ny, nz, n_level));
                }
            }
        }
        while let Some((x, y, z, level)) = self.increase_queue.pop_front() {
            if level <= 1 {
                continue;
            }
            let next_level = level - 1;
            for (nx, ny, nz) in neighbors_16(x, y, z) {
                if is_opaque(nx, ny, nz) {
                    continue;
                }
                if self.layer.get(nx, ny, nz) < next_level {
                    self.layer.set(nx, ny, nz, next_level);
                    self.increase_queue.push_back((nx, ny, nz, next_level));
                }
            }
        }
    }
}

pub struct SkyLightEngine {
    pub layer: DataLayer,
}

impl Default for SkyLightEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl SkyLightEngine {
    pub fn new() -> Self {
        Self {
            layer: DataLayer::full_sky(),
        }
    }

    pub fn propagate_column(
        &mut self,
        x: usize,
        z: usize,
        is_opaque: impl Fn(usize, usize, usize) -> bool,
    ) {
        let mut sky = 15u8;
        for y in (0..16).rev() {
            if is_opaque(x, y, z) {
                sky = 0;
            }
            self.layer.set(x, y, z, sky);
        }
    }
}

fn neighbors_16(x: usize, y: usize, z: usize) -> Vec<(usize, usize, usize)> {
    let mut out = Vec::with_capacity(6);
    if x > 0 { out.push((x - 1, y, z)); }
    if x + 1 < 16 { out.push((x + 1, y, z)); }
    if y > 0 { out.push((x, y - 1, z)); }
    if y + 1 < 16 { out.push((x, y + 1, z)); }
    if z > 0 { out.push((x, y, z - 1)); }
    if z + 1 < 16 { out.push((x, y, z + 1)); }
    out
}
