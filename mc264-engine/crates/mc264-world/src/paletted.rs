use mc264_core::SimpleBitStorage;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContainerStrategy {
    BlockStates,
    Biomes,
    NoiseBiomes,
}

impl ContainerStrategy {
    pub const fn bits_per_axis(self) -> u32 {
        match self {
            ContainerStrategy::BlockStates => 4,
            ContainerStrategy::Biomes => 4,
            ContainerStrategy::NoiseBiomes => 2,
        }
    }

    pub const fn axis_len(self) -> usize {
        1usize << self.bits_per_axis()
    }

    pub const fn entry_count(self) -> usize {
        let a = self.axis_len();
        a * a * a
    }

    pub const fn min_indirect_bits(self) -> u32 {
        match self {
            ContainerStrategy::BlockStates => 4,
            ContainerStrategy::Biomes | ContainerStrategy::NoiseBiomes => 1,
        }
    }

    pub const fn max_indirect_bits(self) -> u32 {
        match self {
            ContainerStrategy::BlockStates => 8,
            ContainerStrategy::Biomes | ContainerStrategy::NoiseBiomes => 3,
        }
    }

    #[inline]
    pub const fn index(self, x: usize, y: usize, z: usize) -> usize {
        let b = self.bits_per_axis();
        ((y << b) | z) << b | x
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaletteStorage<T: Clone + PartialEq> {
    SingleValue(T),
    Indirect {
        palette: Vec<T>,
        storage: SimpleBitStorage,
    },
    Direct {
        values: Vec<T>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalettedContainer<T: Clone + PartialEq> {
    strategy: ContainerStrategy,
    inner: PaletteStorage<T>,
}

impl<T: Clone + PartialEq> PalettedContainer<T> {
    pub fn new_single(strategy: ContainerStrategy, initial: T) -> Self {
        Self {
            strategy,
            inner: PaletteStorage::SingleValue(initial),
        }
    }

    pub fn strategy(&self) -> ContainerStrategy {
        self.strategy
    }

    pub fn entry_count(&self) -> usize {
        self.strategy.entry_count()
    }

    pub fn bits_per_entry(&self) -> u32 {
        match &self.inner {
            PaletteStorage::SingleValue(_) => 0,
            PaletteStorage::Indirect { storage, .. } => storage.bits(),
            PaletteStorage::Direct { .. } => 15,
        }
    }

    pub fn get(&self, x: usize, y: usize, z: usize) -> &T {
        let idx = self.strategy.index(x, y, z);
        match &self.inner {
            PaletteStorage::SingleValue(v) => v,
            PaletteStorage::Indirect { palette, storage } => &palette[storage.get(idx) as usize],
            PaletteStorage::Direct { values } => &values[idx],
        }
    }

    pub fn set(&mut self, x: usize, y: usize, z: usize, value: T) -> T {
        let idx = self.strategy.index(x, y, z);
        match &mut self.inner {
            PaletteStorage::SingleValue(cur) => {
                if *cur == value {
                    return cur.clone();
                }
                let prev = cur.clone();
                let bits = self.strategy.min_indirect_bits();
                let mut storage = SimpleBitStorage::new(bits, self.strategy.entry_count());
                storage.set(idx, 1);
                let palette = vec![prev.clone(), value];
                self.inner = PaletteStorage::Indirect { palette, storage };
                prev
            }
            PaletteStorage::Indirect { palette, storage } => {
                let prev = palette[storage.get(idx) as usize].clone();
                if let Some(pos) = palette.iter().position(|p| p == &value) {
                    storage.set(idx, pos as u64);
                    return prev;
                }
                let next_id = palette.len();
                let max_for_bits = 1usize << storage.bits();
                if next_id < max_for_bits {
                    palette.push(value);
                    storage.set(idx, next_id as u64);
                    return prev;
                }
                let new_bits = storage.bits() + 1;
                if new_bits <= self.strategy.max_indirect_bits() {
                    let mut new_storage =
                        SimpleBitStorage::new(new_bits, self.strategy.entry_count());
                    for i in 0..self.strategy.entry_count() {
                        new_storage.set(i, storage.get(i));
                    }
                    palette.push(value);
                    new_storage.set(idx, next_id as u64);
                    *storage = new_storage;
                    return prev;
                }
                let mut values = Vec::with_capacity(self.strategy.entry_count());
                for i in 0..self.strategy.entry_count() {
                    values.push(palette[storage.get(i) as usize].clone());
                }
                values[idx] = value;
                self.inner = PaletteStorage::Direct { values };
                prev
            }
            PaletteStorage::Direct { values } => std::mem::replace(&mut values[idx], value),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_26_4_4096_biomes_and_64_noise_biomes_strategies() {
        assert_eq!(ContainerStrategy::BlockStates.entry_count(), 4096);
        assert_eq!(ContainerStrategy::Biomes.entry_count(), 4096);
        assert_eq!(ContainerStrategy::NoiseBiomes.entry_count(), 64);

        let mut biomes = PalettedContainer::new_single(ContainerStrategy::Biomes, 0u32);
        assert_eq!(biomes.bits_per_entry(), 0);
        biomes.set(15, 15, 15, 67);
        assert_eq!(*biomes.get(15, 15, 15), 67);
        assert_eq!(*biomes.get(0, 0, 0), 0);
        assert_eq!(biomes.bits_per_entry(), 1);
    }
}
