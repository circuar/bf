use crate::hash::indexes;

#[derive(Clone, Debug)]
pub struct CountingBloom {
    counters: Vec<u16>,
    k: usize,
    items: usize,
}

impl CountingBloom {
    pub fn new(bits: usize, k: usize) -> Self {
        let bits = bits.max(1);
        Self {
            counters: vec![0; bits],
            k: k.max(1),
            items: 0,
        }
    }

    pub fn insert(&mut self, item: &[u8]) -> bool {
        for idx in indexes(item, self.counters.len(), self.k) {
            self.counters[idx] = self.counters[idx].saturating_add(1);
        }
        self.items = self.items.saturating_add(1);
        true
    }

    pub fn contains(&self, item: &[u8]) -> bool {
        indexes(item, self.counters.len(), self.k)
            .into_iter()
            .all(|idx| self.counters[idx] > 0)
    }

    pub fn remove(&mut self, item: &[u8]) -> bool {
        if !self.contains(item) {
            return false;
        }

        for idx in indexes(item, self.counters.len(), self.k) {
            if self.counters[idx] > 0 {
                self.counters[idx] -= 1;
            }
        }
        self.items = self.items.saturating_sub(1);
        true
    }

    pub fn clear(&mut self) {
        for c in &mut self.counters {
            *c = 0;
        }
        self.items = 0;
    }

    pub fn item_count(&self) -> usize {
        self.items
    }

    pub fn bit_size(&self) -> usize {
        self.counters.len()
    }

    pub fn hash_count(&self) -> usize {
        self.k
    }

    pub fn max_counter(&self) -> u16 {
        self.counters.iter().copied().max().unwrap_or(0)
    }
}
