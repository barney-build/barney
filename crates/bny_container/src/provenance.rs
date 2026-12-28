// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container provenance (binary & chain)

use zerocopy::{Immutable, KnownLayout, TryFromBytes};

use crate::Digest;

/// Input and output provenance for 1:1 cache/build/mapping
#[repr(C)]
#[derive(Debug, Clone, Immutable, KnownLayout, TryFromBytes)]
pub struct Provenance {
    input: Digest,
    output: Digest,
}

#[cfg(test)]
mod tests {
    use crate::Provenance;

    #[test]
    fn test_sizing() {
        assert_eq!(size_of::<Provenance>(), 64);
    }
}
