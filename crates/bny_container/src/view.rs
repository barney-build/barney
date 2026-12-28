// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container file header
//! WIP

use zerocopy::TryFromBytes;

use crate::{BlobDirectory, DirectoryEntry, Error, Header, PayloadDirectory, Provenance};

/// Given a set of input bytes, returns a usable view into a container
pub struct ContainerView<'a> {
    header: &'a Header,
    provenance: Option<&'a Provenance>,
    payload_directory: &'a PayloadDirectory,
    blob_directory: &'a BlobDirectory,
}

impl ContainerView<'_> {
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

    /// Construct new view from the parent's storage
    pub(crate) fn new<'b>(bytes: &'b [u8]) -> Result<ContainerView<'b>, Error> {
        // Grab header + digest
        let (header, _) = Header::try_ref_from_prefix(bytes).map_err(|_| Error::HeaderError)?;

        // Verify magic
        header.validate()?;

        // Validate core length
        let core_length = usize::try_from(header.core_length()).map_err(|_| Error::RangeError)?;
        if core_length > bytes.len() {
            return Err(Error::RangeError);
        }

        let provenance = if let Some(provenance) = header.provenance_offset() {
            let len = u64::try_from(size_of::<Provenance>()).map_err(|_| Error::RangeError)?;

            let prov = Provenance::try_ref_from_bytes(Self::region(
                bytes,
                provenance,
                len,
                header.core_length(),
            )?)
            .map_err(|_| Error::ProvenanceError)?;
            Some(prov)
        } else {
            None
        };

        let num_payloads = usize::try_from(header.num_payloads()).map_err(|_| Error::RangeError)?;

        let payload_table_size: u64 = num_payloads
            .checked_mul(size_of::<DirectoryEntry>())
            .ok_or(Error::RangeError)?
            .try_into()
            .map_err(|_| Error::RangeError)?;

        let (payload_directory, _) = PayloadDirectory::try_ref_from_prefix_with_elems(
            Self::region(
                bytes,
                header.payloads_offset(),
                payload_table_size,
                header.core_length(),
            )?,
            num_payloads,
        )
        .map_err(|_| Error::PayloadError)?;

        let num_blobs = usize::try_from(header.num_blobs()).map_err(|_| Error::RangeError)?;
        let blob_table_size: u64 = num_blobs
            .checked_mul(size_of::<DirectoryEntry>())
            .ok_or(Error::RangeError)?
            .try_into()
            .map_err(|_| Error::RangeError)?;

        let (blob_directory, _) = BlobDirectory::try_ref_from_prefix_with_elems(
            Self::region(
                bytes,
                header.blobs_offset(),
                blob_table_size,
                header.core_length(),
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

    /// Access the payload directory entries
    pub fn payload_directory(&self) -> &[DirectoryEntry] {
        self.payload_directory.entries()
    }

    /// Access the blob directory entries
    pub fn blob_directory(&self) -> &[DirectoryEntry] {
        self.blob_directory.entries()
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
