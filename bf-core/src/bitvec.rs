#[derive(Clone, Debug)]
pub struct BitVec {
    data: Vec<u8>,
    bits: usize,
}

impl BitVec {
    pub fn new(bits: usize) -> Self {
        let bits = bits.max(1);
        let bytes = (bits + 7) / 8;
        Self {
            data: vec![0; bytes],
            bits,
        }
    }

    pub fn len(&self) -> usize {
        self.bits
    }

    pub fn set(&mut self, index: usize, value: bool) {
        let index = index % self.bits;
        let byte = index / 8;
        let bit = index % 8;
        let mask = 1u8 << bit;
        if value {
            self.data[byte] |= mask;
        } else {
            self.data[byte] &= !mask;
        }
    }

    pub fn get(&self, index: usize) -> bool {
        let index = index % self.bits;
        let byte = index / 8;
        let bit = index % 8;
        (self.data[byte] >> bit) & 1u8 == 1
    }

    pub fn clear(&mut self) {
        for b in &mut self.data {
            *b = 0;
        }
    }
}
