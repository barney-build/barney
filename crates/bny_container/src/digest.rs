// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container digest (BLAKE3)

use zerocopy::{Immutable, KnownLayout, TryFromBytes};

/// 256-bit BLAKE3 digest
#[repr(C)]
#[derive(Debug, Clone, Immutable, KnownLayout, TryFromBytes)]
pub struct Digest {
    bytes: [u8; 32],
}

#[cfg(test)]
mod tests {
    use crate::Digest;

    #[test]
    fn test_sizing() {
        assert_eq!(size_of::<Digest>(), 32);
    }
}
