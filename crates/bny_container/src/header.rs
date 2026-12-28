// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container file header
//! WIP

use thiserror::Error;
use zerocopy::{Immutable, KnownLayout, LittleEndian, TryFromBytes, U32, U64};

#[derive(Debug, Error)]
pub enum Error {
    #[error("failed to read header")]
    HeaderError,

    #[error("invalid magic")]
    InvalidMagic,

    #[error("error reading digest")]
    ProvenanceError,

    #[error("error reading payload descriptors")]
    PayloadError,

    #[error("error reading blob descriptors")]
    BlobError,

    #[error("out of range")]
    RangeError,
}

/// Explicit magic for compiled bny files
pub const MAGIC: [u8; 8] = *b"BARNEY\0\0";

/// Explicit version
pub const CURRENT_VERSION: u32 = 1;

pub mod vendor {
    /// Official vendor
    pub const BARNEY: u16 = 0;
}

pub mod identity {
    /// Formal specification barney container
    pub const FORMAL: u16 = 0;
}

/// Identity for the container to prevent loading anything we don't understand
#[repr(C)]
#[derive(Debug, Clone, Immutable, KnownLayout, TryFromBytes)]
pub struct Identity {
    vendor: U32<LittleEndian>,
    model: U32<LittleEndian>,
}

/// 256-bit BLAKE3 digest
#[repr(C)]
#[derive(Debug, Clone, Immutable, KnownLayout, TryFromBytes)]
pub struct Digest {
    bytes: [u8; 32],
}

/// Input and output provenance for 1:1 cache/build/mapping
#[repr(C)]
#[derive(Debug, Clone, Immutable, KnownLayout, TryFromBytes)]
pub struct Provenance {
    input: Digest,
    output: Digest,
}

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

#[repr(C)]
#[derive(Debug, Immutable, TryFromBytes, KnownLayout)]
pub struct PayloadDirectory {
    entries: [DirectoryEntry],
}

pub struct Container<'a> {
    bytes: &'a [u8],
}

impl<'a> Container<'a> {
    // Helper to grab a *checked* fixed region
    fn region(bytes: &[u8], offset: u64, length: u64, core_length: u64) -> Result<&[u8], Error> {
        let offset = usize::try_from(offset).map_err(|_| Error::RangeError)?;
        let length = usize::try_from(length).map_err(|_| Error::RangeError)?;

        let end = offset.checked_add(length).ok_or(Error::RangeError)?;

        if end > usize::try_from(core_length).map_err(|_| Error::RangeError)? {
            return Err(Error::RangeError);
        }

        bytes.get(offset..end).ok_or(Error::RangeError)
    }

    /// Return a usable, checked view of the container
    pub fn view<'b>(&'b self) -> Result<ContainerView<'b>, Error> {
        // Grab header + digest
        let (header, _) =
            Header::try_ref_from_prefix(self.bytes).map_err(|_| Error::HeaderError)?;

        // Verify magic
        if header.magic != MAGIC {
            return Err(Error::InvalidMagic);
        }

        // Validate core length
        let core_length =
            usize::try_from(header.core_length.get()).map_err(|_| Error::RangeError)?;
        if core_length > self.bytes.len() {
            return Err(Error::RangeError);
        }

        let provenance_offset = header.provenance_offset.get();
        let provenance = if provenance_offset != 0 {
            let len = u64::try_from(size_of::<Provenance>()).map_err(|_| Error::RangeError)?;
            let prov = Provenance::try_ref_from_bytes(Self::region(
                self.bytes,
                provenance_offset,
                len,
                header.core_length.get(),
            )?)
            .map_err(|_| Error::ProvenanceError)?;
            Some(prov)
        } else {
            None
        };

        let num_payloads =
            usize::try_from(header.num_payloads.get()).map_err(|_| Error::RangeError)?;

        let payload_table_size: u64 = num_payloads
            .checked_mul(size_of::<DirectoryEntry>())
            .ok_or(Error::RangeError)?
            .try_into()
            .map_err(|_| Error::RangeError)?;

        let (payload_directory, _) = PayloadDirectory::try_ref_from_prefix_with_elems(
            Self::region(
                self.bytes,
                header.payloads_offset.get(),
                payload_table_size,
                header.core_length.get(),
            )?,
            num_payloads,
        )
        .map_err(|_| Error::PayloadError)?;

        let num_blobs = usize::try_from(header.num_blobs.get()).map_err(|_| Error::RangeError)?;
        let blob_table_size: u64 = num_blobs
            .checked_mul(size_of::<DirectoryEntry>())
            .ok_or(Error::RangeError)?
            .try_into()
            .map_err(|_| Error::RangeError)?;

        let (blob_directory, _) = BlobDirectory::try_ref_from_prefix_with_elems(
            Self::region(
                self.bytes,
                header.blobs_offset.get(),
                blob_table_size,
                header.core_length.get(),
            )?,
            num_blobs,
        )
        .map_err(|_| Error::BlobError)?;

        Ok(ContainerView {
            header,
            provenance,
            payload_directory,
            blob_directory,
        })
    }
}

/// Given a set of input bytes, returns a usable view into a container
pub struct ContainerView<'a> {
    header: &'a Header,
    provenance: Option<&'a Provenance>,
    payload_directory: &'a PayloadDirectory,
    blob_directory: &'a BlobDirectory,
}

impl ContainerView<'_> {
    /// Access the payload directory entries
    pub fn payloads(&self) -> &[DirectoryEntry] {
        &self.payload_directory.entries
    }

    /// Access the blob directory entries
    pub fn blobs(&self) -> &[DirectoryEntry] {
        &self.blob_directory.entries
    }

    /// Access the header
    pub fn header(&self) -> &Header {
        self.header
    }

    /// Access provenance data
    pub fn provenance(&self) -> Option<&Provenance> {
        self.provenance
    }
}

#[cfg(test)]
mod tests {
    use crate::header::{Digest, DirectoryEntry, Header, Identity, Provenance};

    #[test]
    fn test_basic() {
        assert_eq!(size_of::<Header>(), 64);
        assert_eq!(size_of::<Identity>(), 8);
        assert_eq!(size_of::<Digest>(), 32);
        assert_eq!(size_of::<Provenance>(), 64);
        assert_eq!(size_of::<DirectoryEntry>(), 64);
    }
}
