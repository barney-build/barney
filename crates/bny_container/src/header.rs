// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container file header

use zerocopy::{Immutable, KnownLayout, LittleEndian, TryFromBytes, U32, U64};

use crate::{Error, Identity};

/// Explicit magic for compiled bny files
pub const MAGIC: [u8; 8] = *b"BARNEY\0\0";

/// Explicit version
pub const CURRENT_VERSION: u32 = 1;

/// V1 specific container header
#[repr(C)]
#[derive(Debug, Clone, Immutable, KnownLayout, TryFromBytes)]
pub struct Header {
    /// Expects to be `BARNEY\0\0`
    magic: [u8; 8],

    /// explicit format version
    version: U32<LittleEndian>,

    /// Identity for matching the container
    identity: Identity,

    /// Payload directory storage
    payloads_offset: U64<LittleEndian>,
    num_payloads: U32<LittleEndian>,

    /// Blob storage
    blobs_offset: U64<LittleEndian>,
    num_blobs: U32<LittleEndian>,

    /// Length of core addressable file
    core_length: U64<LittleEndian>,

    /// As yet unused flags
    flags: U32<LittleEndian>,

    /// 0 sentinel meaning no provenance
    provenance_offset: U64<LittleEndian>,
}

impl Header {
    pub fn validate(&self) -> Result<(), Error> {
        if self.magic != MAGIC {
            Err(Error::InvalidMagic)
        } else {
            Ok(())
        }
    }

    /// Returns the core length
    #[inline]
    pub fn core_length(&self) -> u64 {
        self.core_length.get()
    }

    /// Offset to start position of payload directory
    #[inline]
    pub fn payloads_offset(&self) -> u64 {
        self.payloads_offset.get()
    }

    /// Retrieve number of specified payloads in directory
    #[inline]
    pub fn num_payloads(&self) -> u32 {
        self.num_payloads.get()
    }

    /// Offset to start position of blobs directory
    #[inline]
    pub fn blobs_offset(&self) -> u64 {
        self.blobs_offset.get()
    }

    /// Retrieve number of specified blobs in directory
    #[inline]
    pub fn num_blobs(&self) -> u32 {
        self.num_blobs.get()
    }

    /// Returns provenance offset, NONE if set to 0
    pub fn provenance_offset(&self) -> Option<u64> {
        let prov = self.provenance_offset.get();
        if prov == 0 { None } else { Some(prov) }
    }

    /// Returns the header assigned identity
    pub fn identity(&self) -> Identity {
        self.identity
    }

    /// Retrieve the version
    pub fn version(&self) -> u32 {
        self.version.get()
    }
}

#[cfg(test)]
mod tests {
    use crate::Header;

    #[test]
    fn test_sizing() {
        assert_eq!(size_of::<Header>(), 64);
    }
}
