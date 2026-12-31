// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container digest (BLAKE3)

use zerocopy::{Immutable, IntoBytes, KnownLayout, TryFromBytes};

/// 256-bit BLAKE3 digest
#[repr(C)]
#[derive(Debug, Clone, Immutable, KnownLayout, TryFromBytes, IntoBytes)]
pub struct Digest {
    bytes: [u8; 32],
}

impl Digest {
    pub fn new(bytes: [u8; 32]) -> Self {
        Self { bytes }
    }
}

impl From<blake3::Hash> for Digest {
    fn from(value: blake3::Hash) -> Self {
        Self {
            bytes: value.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::Digest;

    #[test]
    fn test_sizing() {
        assert_eq!(size_of::<Digest>(), 32);
    }
}
