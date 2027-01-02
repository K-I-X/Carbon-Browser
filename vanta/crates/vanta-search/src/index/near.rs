//! Finds pages that say nearly the same: a print of 64 bits from every three words that follow each other, where few changed
//! words change few bits.
use super::hash;
use crate::words::Word;

/// `None` for texts too short to tell.
pub fn print(words: &[Word]) -> Option<u64> {
    if words.len() < 24 {
        return None;
    }
    let mut bits = [0i32; 64];
    for three in words.windows(3) {
        let hash = mix(hash(&three[0].exact) as u64 ^ (hash(&three[1].exact) as u64).rotate_left(21) ^ (hash(&three[2].exact) as u64).rotate_left(42));
        for (n, bit) in bits.iter_mut().enumerate() {
            *bit += if hash >> n & 1 == 1 { 1 } else { -1 };
        }
    }
    Some(bits.iter().enumerate().filter(|(_, b)| **b > 0).fold(0, |print, (n, _)| print | 1 << n))
}

/// Spreads a change in any bit over all of them.
fn mix(mut n: u64) -> u64 {
    n = (n ^ n >> 33).wrapping_mul(0xff51_afd7_ed55_8ccd);
    n = (n ^ n >> 33).wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    n ^ n >> 33
}

/// How different two prints are. Up to `NEAR` is the same page for a reader.
pub fn apart(a: u64, b: u64) -> u32 {
    (a ^ b).count_ones()
}

pub const NEAR: u32 = 3;

/// Prints that can be asked for near ones: two prints that differ in three bits share one of their four quarters.
#[derive(Default)]
pub struct Prints {
    quarters: [std::collections::HashMap<u16, Vec<(u64, i64)>>; 4],
}

impl Prints {
    pub fn add(&mut self, print: u64, id: i64) {
        for (n, quarter) in self.quarters.iter_mut().enumerate() {
            quarter.entry((print >> (n * 16)) as u16).or_default().push((print, id));
        }
    }

    pub fn remove(&mut self, print: u64, id: i64) {
        for (n, quarter) in self.quarters.iter_mut().enumerate() {
            if let Some(list) = quarter.get_mut(&((print >> (n * 16)) as u16)) {
                list.retain(|e| *e != (print, id));
            }
        }
    }

    pub fn near(&self, print: u64) -> Option<i64> {
        self.quarters.iter().enumerate().find_map(|(n, quarter)| {
            let list = quarter.get(&((print >> (n * 16)) as u16))?;
            list.iter().find(|(other, _)| apart(*other, print) <= NEAR).map(|(_, id)| *id)
        })
    }
}
