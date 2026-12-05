//! A fast hash for the resolver's tables. Their keys are node numbers and names from the
//! project's own sources and libraries: nothing here needs the standard hasher's resistance to
//! chosen keys, and it shows in a profile (a sixth of the second pass).

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

#[derive(Default, Clone, Copy)]
pub struct Fx(u64);

const K: u64 = 0x517c_c1b7_2722_0a95;

impl Fx {
    #[inline]
    fn add(&mut self, w: u64) {
        self.0 = (self.0.rotate_left(5) ^ w).wrapping_mul(K);
    }
}

impl Hasher for Fx {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        let mut b = bytes;
        while b.len() >= 8 {
            self.add(u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]));
            b = &b[8..];
        }
        if !b.is_empty() {
            let mut last = [0u8; 8];
            last[..b.len()].copy_from_slice(b);
            self.add(u64::from_le_bytes(last));
        }
    }

    #[inline]
    fn write_u8(&mut self, i: u8) {
        self.add(i as u64);
    }

    #[inline]
    fn write_u32(&mut self, i: u32) {
        self.add(i as u64);
    }

    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.add(i);
    }

    #[inline]
    fn write_usize(&mut self, i: usize) {
        self.add(i as u64);
    }

    #[inline]
    fn finish(&self) -> u64 {
        // The table takes the top bits for its groups: spread the last word into them.
        self.0.wrapping_mul(K).rotate_left(26)
    }
}

pub type FxMap<K, V> = HashMap<K, V, BuildHasherDefault<Fx>>;
pub type FxSet<K> = HashSet<K, BuildHasherDefault<Fx>>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_spread() {
        let mut m: FxMap<Box<str>, u32> = FxMap::default();
        for i in 0..10_000u32 {
            m.insert(format!("kotlin.collections.Name{i}").into(), i);
        }
        assert_eq!(m.len(), 10_000);
        assert_eq!(m.get("kotlin.collections.Name77"), Some(&77));
        let mut s: FxSet<u32> = FxSet::default();
        s.extend(0..10_000u32);
        assert_eq!(s.len(), 10_000);
    }
}
