use crate::{hash::indexes, BitVec};

#[derive(Clone, Debug)]
pub struct BasicBloom {
    bits: BitVec,
    k: usize,
    items: usize,
}

impl BasicBloom {
    pub fn new(bits: usize, k: usize) -> Self {
        Self {
            bits: BitVec::new(bits.max(1)),
            k: k.max(1),
            items: 0,
        }
    }

    pub fn insert(&mut self, item: &[u8]) -> bool {
        for idx in indexes(item, self.bits.len(), self.k) {
            self.bits.set(idx, true);
        }
        self.items = self.items.saturating_add(1);
        true
    }

    pub fn contains(&self, item: &[u8]) -> bool {
        indexes(item, self.bits.len(), self.k)
            .into_iter()
            .all(|idx| self.bits.get(idx))
    }

    pub fn clear(&mut self) {
        self.bits.clear();
        self.items = 0;
    }

    pub fn item_count(&self) -> usize {
        self.items
    }

    pub fn bit_size(&self) -> usize {
        self.bits.len()
    }

    pub fn hash_count(&self) -> usize {
        self.k
    }

    pub fn load_factor(&self) -> f64 {
        let bit_size = self.bits.len().max(1) as f64;
        self.items as f64 / bit_size
    }
}
