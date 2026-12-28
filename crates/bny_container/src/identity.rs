// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney identities

use zerocopy::{Immutable, KnownLayout, LittleEndian, TryFromBytes, U32};
pub mod vendors {
    /// Official vendor
    pub const BARNEY: u32 = 0;
}

pub mod identities {
    /// Formal specification barney container
    pub const FORMAL: u32 = 0;
}

/// Identity for the container to prevent loading anything we don't understand
#[repr(C)]
#[derive(Debug, Clone, Immutable, KnownLayout, TryFromBytes)]
pub struct Identity {
    vendor: U32<LittleEndian>,
    model: U32<LittleEndian>,
}

#[cfg(test)]
mod tests {
    use crate::Identity;

    #[test]
    fn test_sizing() {
        assert_eq!(size_of::<Identity>(), 8);
    }
}
