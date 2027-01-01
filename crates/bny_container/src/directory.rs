// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container payload and blob directories

use zerocopy::{Immutable, IntoBytes, KnownLayout, LittleEndian, TryFromBytes, U32, U64};

use crate::{Digest, IDENTITY_BACKPATCHING, Identity};

#[repr(C)]
#[derive(Debug, Clone, Immutable, TryFromBytes, KnownLayout, IntoBytes)]
pub struct DirectoryEntry {
    pub(crate) digest: Digest,
    pub(crate) offset: U64<LittleEndian>,
    pub(crate) length: U64<LittleEndian>,

    pub(crate) version: U32<LittleEndian>,
    pub(crate) identity: Identity,

    /// Flags currently unused
    pub(crate) flags: U32<LittleEndian>,
}

impl DirectoryEntry {
    pub(crate) fn backpatching() -> Self {
        Self {
            digest: Digest::new([0; 32]),
            offset: U64::new(0),
            length: U64::new(0),
            version: U32::new(0),
            identity: IDENTITY_BACKPATCHING,
            flags: U32::new(0),
        }
    }

    /// Retrieve the version field
    pub fn version(&self) -> u32 {
        self.version.get()
    }

    /// Retrieve the identity
    pub fn identity(&self) -> Identity {
        self.identity
    }

    /// Retrieve the offset
    pub fn offset(&self) -> u64 {
        self.offset.get()
    }

    /// Retrieve length
    pub fn length(&self) -> u64 {
        self.length.get()
    }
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
