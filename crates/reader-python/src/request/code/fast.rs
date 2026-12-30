//! A map whose keys are places in the code. The usual map of Rust protects
//! against keys that an attacker chooses; these ones are numbers of the program.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

pub(in crate::request) type Fast<K, V> = HashMap<K, V, BuildHasherDefault<Mix>>;

/// An odd number with its bits well spread.
const SPREAD: u64 = 0x9e37_79b9_7f4a_7c15;

#[derive(Clone, Copy, Debug, Default)]
pub(in crate::request) struct Mix(u64);

impl Hasher for Mix {
    fn write(&mut self, bytes: &[u8]) {
        for part in bytes.chunks(8) {
            let mut own = [0; 8];
            own[..part.len()].copy_from_slice(part);
            self.write_u64(u64::from_le_bytes(own));
        }
    }

    fn write_u8(&mut self, own: u8) {
        self.write_u64(u64::from(own));
    }

    fn write_u64(&mut self, own: u64) {
        self.0 = (self.0.rotate_left(5) ^ own).wrapping_mul(SPREAD);
    }

    fn write_usize(&mut self, own: usize) {
        self.write_u64(own as u64);
    }

    fn write_isize(&mut self, own: isize) {
        self.write_u64(own.cast_unsigned() as u64);
    }

    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 32)
    }
}
