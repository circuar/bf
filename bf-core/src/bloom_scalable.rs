use crate::bloom_basic::BasicBloom;

#[derive(Clone, Debug)]
pub struct ScalableBloom {
    layers: Vec<BasicBloom>,
    base_bits: usize,
    base_k: usize,
    layer_capacity: usize,
    growth_factor: usize,
    items: usize,
}

impl ScalableBloom {
    pub fn new(base_bits: usize, base_k: usize, layer_capacity: usize) -> Self {
        let base_bits = base_bits.max(1);
        let base_k = base_k.max(1);
        let layer_capacity = layer_capacity.max(1);
        Self {
            layers: vec![BasicBloom::new(base_bits, base_k)],
            base_bits,
            base_k,
            layer_capacity,
            growth_factor: 2,
            items: 0,
        }
    }

    fn ensure_layer(&mut self) {
        let need_new_layer = self
            .layers
            .last()
            .map(|layer| layer.item_count() >= self.layer_capacity)
            .unwrap_or(true);

        if need_new_layer {
            let next_index = self.layers.len();
            let mut next_bits = self.base_bits;
            for _ in 0..next_index {
                next_bits = next_bits.saturating_mul(self.growth_factor).max(1);
            }
            self.layers.push(BasicBloom::new(next_bits, self.base_k));
        }
    }

    pub fn insert(&mut self, item: &[u8]) -> bool {
        self.ensure_layer();
        if let Some(layer) = self.layers.last_mut() {
            layer.insert(item);
            self.items = self.items.saturating_add(1);
            true
        } else {
            false
        }
    }

    pub fn contains(&self, item: &[u8]) -> bool {
        self.layers.iter().any(|layer| layer.contains(item))
    }

    pub fn clear(&mut self) {
        self.layers.clear();
        self.layers.push(BasicBloom::new(self.base_bits, self.base_k));
        self.items = 0;
    }

    pub fn item_count(&self) -> usize {
        self.items
    }

    pub fn layer_count(&self) -> usize {
        self.layers.len()
    }

    pub fn base_bits(&self) -> usize {
        self.base_bits
    }

    pub fn base_k(&self) -> usize {
        self.base_k
    }

    pub fn layer_capacity(&self) -> usize {
        self.layer_capacity
    }

    pub fn layers(&self) -> &[BasicBloom] {
        &self.layers
    }
}
