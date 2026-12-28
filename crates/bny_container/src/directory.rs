// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container payload and blob directories

use zerocopy::{Immutable, KnownLayout, LittleEndian, TryFromBytes, U32, U64};

use crate::{Digest, Identity};

#[repr(C)]
#[derive(Debug, Immutable, TryFromBytes, KnownLayout)]
pub struct DirectoryEntry {
    digest: Digest,
    offset: U64<LittleEndian>,
    length: U64<LittleEndian>,

    version: U32<LittleEndian>,
    identity: Identity,

    /// Flags currently unused
    flags: U32<LittleEndian>,
}

#[repr(C)]
#[derive(Debug, Immutable, TryFromBytes, KnownLayout)]
pub struct BlobDirectory {
    entries: [DirectoryEntry],
}

impl BlobDirectory {
    /// Access the entries
    #[inline]
    pub fn entries(&self) -> &[DirectoryEntry] {
        &self.entries
    }
}

#[repr(C)]
#[derive(Debug, Immutable, TryFromBytes, KnownLayout)]
pub struct PayloadDirectory {
    entries: [DirectoryEntry],
}

impl PayloadDirectory {
    /// Access the entries
    #[inline]
    pub fn entries(&self) -> &[DirectoryEntry] {
        &self.entries
    }
}

#[cfg(test)]
mod tests {
    use crate::DirectoryEntry;

    #[test]
    fn test_sizing() {
        assert_eq!(size_of::<DirectoryEntry>(), 64);
    }
}
