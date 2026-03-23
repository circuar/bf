pub fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

pub fn hash64(data: &[u8], seed: u64) -> u64 {
    let mut h = 0xcbf29ce484222325u64 ^ seed.wrapping_mul(0x9e3779b97f4a7c15);
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
        h ^= h.rotate_left(13);
        h = h.wrapping_add(seed ^ 0x9e3779b97f4a7c15);
    }
    h ^= (data.len() as u64).wrapping_mul(0x517cc1b727220a95);
    mix64(h ^ seed)
}

pub fn indexes(data: &[u8], m: usize, k: usize) -> Vec<usize> {
    let m = m.max(1);
    let k = k.max(1);
    let h1 = hash64(data, 0x243f6a8885a308d3);
    let mut h2 = hash64(data, 0x13198a2e03707344);
    if h2 == 0 {
        h2 = 1;
    }

    let mut out = Vec::with_capacity(k);
    for i in 0..k {
        let ii = i as u64;
        let combined = h1
            .wrapping_add(ii.wrapping_mul(h2))
            .wrapping_add(ii.wrapping_mul(ii));
        out.push((combined % m as u64) as usize);
    }
    out
}
