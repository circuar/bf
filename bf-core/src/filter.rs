use core::fmt;

use crate::{BasicBloom, CountingBloom, ScalableBloom};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterKind {
    Basic,
    Counting,
    Scalable,
}

impl FilterKind {
    pub fn parse(input: &str) -> Option<Self> {
        match input.trim().to_ascii_uppercase().as_str() {
            "BASIC" => Some(Self::Basic),
            "COUNTING" => Some(Self::Counting),
            "SCALABLE" => Some(Self::Scalable),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Basic => "BASIC",
            Self::Counting => "COUNTING",
            Self::Scalable => "SCALABLE",
        }
    }
}

#[derive(Clone, Debug)]
pub enum FilterInstance {
    Basic(BasicBloom),
    Counting(CountingBloom),
    Scalable(ScalableBloom),
}

impl FilterInstance {
    pub fn kind(&self) -> FilterKind {
        match self {
            Self::Basic(_) => FilterKind::Basic,
            Self::Counting(_) => FilterKind::Counting,
            Self::Scalable(_) => FilterKind::Scalable,
        }
    }

    pub fn insert(&mut self, item: &[u8]) -> bool {
        match self {
            Self::Basic(inner) => inner.insert(item),
            Self::Counting(inner) => inner.insert(item),
            Self::Scalable(inner) => inner.insert(item),
        }
    }

    pub fn contains(&self, item: &[u8]) -> bool {
        match self {
            Self::Basic(inner) => inner.contains(item),
            Self::Counting(inner) => inner.contains(item),
            Self::Scalable(inner) => inner.contains(item),
        }
    }

    pub fn remove(&mut self, item: &[u8]) -> bool {
        match self {
            Self::Counting(inner) => inner.remove(item),
            _ => false,
        }
    }

    pub fn clear(&mut self) {
        match self {
            Self::Basic(inner) => inner.clear(),
            Self::Counting(inner) => inner.clear(),
            Self::Scalable(inner) => inner.clear(),
        }
    }

    pub fn item_count(&self) -> usize {
        match self {
            Self::Basic(inner) => inner.item_count(),
            Self::Counting(inner) => inner.item_count(),
            Self::Scalable(inner) => inner.item_count(),
        }
    }

    pub fn summary(&self) -> String {
        match self {
            Self::Basic(inner) => format!(
                "kind=BASIC;items={};bits={};k={}",
                inner.item_count(),
                inner.bit_size(),
                inner.hash_count()
            ),
            Self::Counting(inner) => format!(
                "kind=COUNTING;items={};bits={};k={};max_counter={}",
                inner.item_count(),
                inner.bit_size(),
                inner.hash_count(),
                inner.max_counter()
            ),
            Self::Scalable(inner) => format!(
                "kind=SCALABLE;items={};layers={};base_bits={};k={};layer_capacity={}",
                inner.item_count(),
                inner.layer_count(),
                inner.base_bits(),
                inner.base_k(),
                inner.layer_capacity()
            ),
        }
    }

    pub fn list_record(&self, name: &str) -> String {
        match self {
            Self::Basic(inner) => format!(
                "{};{};{};{};bits={},k={}",
                name,
                self.kind().as_str(),
                inner.item_count(),
                1,
                inner.bit_size(),
                inner.hash_count()
            ),
            Self::Counting(inner) => format!(
                "{};{};{};{};bits={},k={},max_counter={}",
                name,
                self.kind().as_str(),
                inner.item_count(),
                1,
                inner.bit_size(),
                inner.hash_count(),
                inner.max_counter()
            ),
            Self::Scalable(inner) => format!(
                "{};{};{};{};base_bits={},k={},layer_capacity={},layer_items={}",
                name,
                self.kind().as_str(),
                inner.item_count(),
                inner.layer_count(),
                inner.base_bits(),
                inner.base_k(),
                inner.layer_capacity(),
                inner.layers()
                    .iter()
                    .map(|l| l.item_count().to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        }
    }
}

pub fn create_filter(kind: FilterKind, bits: usize, k: usize, layer_capacity: usize) -> FilterInstance {
    match kind {
        FilterKind::Basic => FilterInstance::Basic(BasicBloom::new(bits, k)),
        FilterKind::Counting => FilterInstance::Counting(CountingBloom::new(bits, k)),
        FilterKind::Scalable => FilterInstance::Scalable(ScalableBloom::new(bits, k, layer_capacity)),
    }
}

impl fmt::Display for FilterKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
