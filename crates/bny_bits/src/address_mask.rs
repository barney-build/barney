// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! 256-bit address mask APIs
//! i.e bitmask for u8 indexed slots

use std::{fmt::Debug, range::Range};

/// Simplistic integration: 256 slots (0-255)
pub const SLOTS: usize = 256;

/// An address mask is simply 4 u64s allowing addressing
/// of 256 individual bits. Often useful for free lists etc
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[repr(align(32))]
pub struct AddressMask([u64; 4]);

impl AddressMask {
    /// Set a single bit ON
    #[inline]
    pub const fn set(&mut self, x: u8) {
        let (x, y) = Self::unpacked(x);
        self.0[x] |= 1u64 << y
    }

    /// Mark `range` (`start..end`, clamped to `SLOTS`) as allocated (`true`) or free (`false`).
    #[inline]
    pub fn set_range(&mut self, start: usize, end: usize, allocated: bool) {
        let start = start.min(SLOTS);
        let end = end.min(SLOTS);
        if start >= end {
            return;
        }

        let last = end - 1;
        let (start_word, start_bit) = Self::unpacked(start as u8);
        let (end_word, end_bit) = Self::unpacked(last as u8);

        let lo_mask = u64::MAX << start_bit;
        let hi_mask = u64::MAX >> (63 - end_bit);

        for word in start_word..=end_word {
            let mut bits = u64::MAX;
            if word == start_word {
                bits &= lo_mask;
            }
            if word == end_word {
                bits &= hi_mask;
            }

            if allocated {
                self.0[word] |= bits;
            } else {
                self.0[word] &= !bits;
            }
        }
    }

    /// Retrieve an indexed bit as bool
    #[inline]
    pub const fn get(&self, x: u8) -> bool {
        let (x, y) = Self::unpacked(x);
        self.0[x] & (1u64 << y) != 0
    }

    /// Clear an individual indexed bit
    #[inline]
    pub const fn unset(&mut self, x: u8) {
        let (x, y) = Self::unpacked(x);
        self.0[x] &= !(1u64 << y)
    }

    // internal helper for indexing:
    // - bucket, which bit
    #[inline]
    const fn unpacked(x: u8) -> (usize, u8) {
        ((x >> 6) as usize, x & 63)
    }

    /// Helper iterator for calculating free
    /// regions
    #[inline]
    pub fn free_regions(&self) -> AddressMaskIterator<'_> {
        AddressMaskIterator {
            mask: self,
            index: 0,
        }
    }

    /// Find the next bit matching `set` from the given position
    #[inline]
    fn find_bit(&self, from: usize, set: bool) -> Option<usize> {
        if from >= SLOTS {
            return None;
        }
        let (word_index, bit_index) = Self::unpacked(from as u8);

        for (i, &raw) in self.0.iter().enumerate().skip(word_index) {
            let shift = if i == word_index { bit_index } else { 0 };
            let candidates = (if set { raw } else { !raw }) >> shift;

            if candidates != 0 {
                let offset = candidates.trailing_zeros() as usize;
                return Some(i * 64 + shift as usize + offset);
            }
        }

        None
    }

    /// Find next free bit from the provided position
    #[inline]
    fn find_free(&self, from: usize) -> Option<usize> {
        self.find_bit(from, false)
    }

    /// Find next set (occupied) bit from the provided position
    #[inline]
    fn find_occupied(&self, from: usize) -> Option<usize> {
        self.find_bit(from, true)
    }
}

/// Lazy iterator to find free address ranges
/// Implementations like slabs should cache the results per slab
/// on mutation rather than constantly iterate
#[derive(Debug)]
pub struct AddressMaskIterator<'a> {
    mask: &'a AddressMask,
    index: usize,
}

impl Iterator for AddressMaskIterator<'_> {
    type Item = Range<usize>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let start = self.mask.find_free(self.index)?;

        let end = self.mask.find_occupied(start).unwrap_or(SLOTS);

        self.index = end;

        Some(Range { start, end })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_get_unset_word_edges() {
        let mut mask = AddressMask::default();
        for bit in [0_u8, 63, 64, 127, 128, 255] {
            assert!(!mask.get(bit));
            mask.set(bit);
            assert!(mask.get(bit));
            mask.unset(bit);
            assert!(!mask.get(bit));
        }
    }

    #[test]
    fn free_regions_empty_and_full() {
        let empty = AddressMask::default();
        let regions: Vec<_> = empty.free_regions().collect();
        assert_eq!(
            regions,
            vec![Range {
                start: 0,
                end: SLOTS
            }]
        );

        let full = AddressMask([u64::MAX; 4]);
        assert!(full.free_regions().next().is_none());
    }

    #[test]
    fn free_regions_across_words_and_tail() {
        let mut mask = AddressMask::default();
        for bit in [0_u8, 63, 64, 254] {
            mask.set(bit);
        }

        let regions: Vec<_> = mask.free_regions().collect();
        assert_eq!(
            regions,
            vec![
                Range { start: 1, end: 63 },
                Range {
                    start: 65,
                    end: 254
                },
                Range {
                    start: 255,
                    end: 256
                },
            ]
        );
    }

    #[test]
    fn set_range_single_cross_word_and_full() {
        let mut mask = AddressMask::default();

        // Empty or reversed range is a no-op
        mask.set_range(10, 10, true);
        mask.set_range(10, 9, true);
        assert_eq!(mask, AddressMask::default());

        // Single slot inside one word: 5..6
        mask.set_range(5, 6, true);
        assert_eq!(mask.0[0], 1u64 << 5);
        mask.set_range(5, 6, false);
        assert_eq!(mask.0[0], 0);

        // Cross-word span covering tail of word 0, all of word 1, head of word 2: 62..131
        mask.set_range(62, 131, true);
        for bit in 0..=255u8 {
            assert_eq!(mask.get(bit), (62..131).contains(&(bit as usize)));
        }

        // Clear just the inner slice (64..128) and verify edges stay set
        mask.set_range(64, 128, false);
        assert!(mask.get(63));
        assert!(!mask.get(64));
        assert!(!mask.get(127));
        assert!(mask.get(128));

        // Full 256-bit span (0..SLOTS) on and off, plus clamping above SLOTS
        mask.set_range(0, SLOTS + 10, true);
        assert_eq!(mask.0, [u64::MAX; 4]);
        mask.set_range(0, SLOTS, false);
        assert_eq!(mask.0, [0; 4]);
    }
}
