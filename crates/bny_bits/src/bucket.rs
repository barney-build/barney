// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Bucketising indices

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("the value {0} is outside the 2^24 address space")]
    OutOfRange(u32),
}

/// A BucketIndex is used in barney for splitting a u32 into
/// a distinct domain and index with 2^24 address space, primarily
/// for our bucket tables
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct Index(u32);

impl Index {
    /// Return the raw u32
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// Distinctly typed bucket domain - 8 bit number
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct Domain(u8);

impl Domain {
    /// Return the raw u8
    #[inline]
    pub const fn get(self) -> u8 {
        self.0
    }
}

/// The slot is an address in the 2^24 address space only
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct Slot(u32);

impl Slot {
    /// Return the raw u32
    #[inline]
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// Masking of the domain
pub const MASK: u32 = 0x00FF_FFFF;

impl Index {
    /// Split a bucket index into the domain and slot
    #[inline]
    pub fn unpacked(self) -> (Domain, Slot) {
        (Domain((self.0 >> 24) as u8), Slot(self.0 & MASK))
    }

    #[inline]
    pub fn packed(domain: u8, address: u32) -> Result<Index, Error> {
        if address > MASK {
            Err(Error::OutOfRange(address))
        } else {
            let addr = (domain as u32) << 24 | address;
            Ok(Index(addr))
        }
    }
}

#[cfg(test)]
mod tests {
    use core::mem::{align_of, size_of};

    use super::*;

    #[test]
    fn layout_matches_primitives() {
        assert_eq!(size_of::<Index>(), size_of::<u32>());
        assert_eq!(align_of::<Index>(), align_of::<u32>());
        assert_eq!(size_of::<Slot>(), size_of::<u32>());
        assert_eq!(align_of::<Slot>(), align_of::<u32>());
        assert_eq!(size_of::<Domain>(), size_of::<u8>());
        assert_eq!(align_of::<Domain>(), align_of::<u8>());
    }

    #[test]
    fn roundtrip_boundaries() {
        let cases = [
            (0_u8, 0_u32),
            (0, MASK),
            (1, 0x0012_3456),
            (u8::MAX, 0),
            (u8::MAX, MASK),
        ];

        for (raw_domain, raw_addr) in cases {
            let idx = Index::packed(raw_domain, raw_addr).expect("address fits in 24 bits");
            assert_eq!(idx.get(), ((raw_domain as u32) << 24) | raw_addr);

            let (domain, slot) = idx.unpacked();
            assert_eq!(domain.get(), raw_domain);
            assert_eq!(slot.0, raw_addr);
        }
    }

    #[test]
    fn rejects_out_of_range_addresses() {
        for bad in [MASK + 1, 1 << 24, 0xFF00_0000, u32::MAX] {
            let err = Index::packed(7, bad).unwrap_err();
            assert!(matches!(err, Error::OutOfRange(v) if v == bad));
            assert_eq!(
                err.to_string(),
                format!("the value {bad} is outside the 2^24 address space")
            );
        }
    }

    #[test]
    fn domain_bits_do_not_bleed_into_slot() {
        let idx = Index::packed(0xAB, 0x00CD_EF01).unwrap();
        assert_eq!(idx.get(), 0xABCD_EF01);

        let (domain, slot) = idx.unpacked();
        assert_eq!(domain.get(), 0xAB);
        assert_eq!(slot.0, 0x00CD_EF01);
    }

    #[test]
    fn ordering_groups_by_domain_then_slot() {
        let a = Index::packed(0, MASK).unwrap();
        let b = Index::packed(1, 0).unwrap();
        let c = Index::packed(1, 1).unwrap();

        assert!(a < b);
        assert!(b < c);
    }
}
