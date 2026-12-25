#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimpleBitStorage {
    bits: u32,
    size: usize,
    values_per_long: usize,
    mask: u64,
    data: Vec<u64>,
}

impl SimpleBitStorage {
    pub fn new(bits: u32, size: usize) -> Self {
        assert!((1..=64).contains(&bits), "bits must be in 1..=64");
        let values_per_long = (64 / bits) as usize;
        let num_longs = size.div_ceil(values_per_long);
        let mask = if bits == 64 { u64::MAX } else { (1u64 << bits) - 1 };
        Self {
            bits,
            size,
            values_per_long,
            mask,
            data: vec![0u64; num_longs],
        }
    }

    pub fn from_raw(bits: u32, size: usize, data: Vec<u64>) -> Result<Self, &'static str> {
        if !(1..=64).contains(&bits) {
            return Err("bits must be in 1..=64");
        }
        let values_per_long = (64 / bits) as usize;
        let expected_longs = size.div_ceil(values_per_long);
        if data.len() != expected_longs {
            return Err("raw long buffer length does not match expected non-straddling layout");
        }
        let mask = if bits == 64 { u64::MAX } else { (1u64 << bits) - 1 };
        Ok(Self {
            bits,
            size,
            values_per_long,
            mask,
            data,
        })
    }

    pub fn len(&self) -> usize {
        self.size
    }

    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    pub fn bits(&self) -> u32 {
        self.bits
    }

    pub fn raw_data(&self) -> &[u64] {
        &self.data
    }

    pub fn get(&self, index: usize) -> u64 {
        debug_assert!(index < self.size);
        let cell = index / self.values_per_long;
        let bit_offset = (index % self.values_per_long) * (self.bits as usize);
        (self.data[cell] >> bit_offset) & self.mask
    }

    pub fn set(&mut self, index: usize, value: u64) -> u64 {
        debug_assert!(index < self.size);
        debug_assert!(value <= self.mask);
        let cell = index / self.values_per_long;
        let bit_offset = (index % self.values_per_long) * (self.bits as usize);
        let prev = (self.data[cell] >> bit_offset) & self.mask;
        self.data[cell] = (self.data[cell] & !(self.mask << bit_offset)) | ((value & self.mask) << bit_offset);
        prev
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_straddling_4096_section_packing() {
        let mut s = SimpleBitStorage::new(5, 4096);
        assert_eq!(s.raw_data().len(), 342);
        for i in 0..4096 {
            s.set(i, (i % 32) as u64);
        }
        for i in 0..4096 {
            assert_eq!(s.get(i), (i % 32) as u64);
        }
    }
}
