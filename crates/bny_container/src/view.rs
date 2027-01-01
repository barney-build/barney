// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container file header
//! WIP

use thiserror::Error;
use zerocopy::TryFromBytes;

use crate::{
    BlobDirectory, BlobSchema, DirectoryEntry, EntryKind, Error, Header, Identity,
    PayloadDirectory, PayloadSchema, Provenance, validate,
};

use crate::IntoTypedReadError;

#[derive(Debug, Error)]
pub enum ReaderError {
    #[error("could not find {kind} by identity {identity} in schema `{schema}`")]
    MissingEntry {
        schema: &'static str,
        identity: Identity,
        kind: EntryKind,
    },
}

/// Given a set of input bytes, returns a usable view into a container
pub struct ContainerView<'a> {
    header: &'a Header,
    provenance: Option<&'a Provenance>,
    payload_directory: &'a PayloadDirectory,
    blob_directory: &'a BlobDirectory,
    bytes: &'a [u8],
}

impl<'a> ContainerView<'a> {
    // Helper to grab a *checked* fixed region
    fn region(bytes: &[u8], offset: u64, length: u64, core_length: u64) -> Result<&[u8], Error> {
        let offset = usize::try_from(offset).map_err(Error::InvalidNumeric)?;
        let length = usize::try_from(length).map_err(Error::InvalidNumeric)?;

        let end = offset.checked_add(length).ok_or(Error::RangeError)?;

        if end > usize::try_from(core_length).map_err(Error::InvalidNumeric)? {
            return Err(Error::RangeError);
        }

        bytes.get(offset..end).ok_or(Error::RangeError)
    }

    /// Construct new view from the parent's storage
    pub(crate) fn new<'b>(bytes: &'b [u8]) -> Result<ContainerView<'b>, Error> {
        // Grab header + digest
        let header = Header::try_ref_from_prefix(bytes).into_typed_read_error()?;

        validate::envelope(header, bytes.len().try_into()?)?;

        let provenance = if let Some(provenance) = header.provenance_offset() {
            let len = u64::try_from(size_of::<Provenance>()).map_err(|_| Error::RangeError)?;

            let prov = Provenance::try_ref_from_prefix(Self::region(
                bytes,
                provenance,
                len,
                header.core_length(),
            )?)
            .into_typed_read_error()?;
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

        let payload_directory = PayloadDirectory::try_ref_from_prefix_with_elems(
            Self::region(
                bytes,
                header.payloads_offset(),
                payload_table_size,
                header.core_length(),
            )?,
            num_payloads,
        )
        .into_typed_read_error()?;

        let num_blobs = usize::try_from(header.num_blobs()).map_err(|_| Error::RangeError)?;
        let blob_table_size: u64 = num_blobs
            .checked_mul(size_of::<DirectoryEntry>())
            .ok_or(Error::RangeError)?
            .try_into()
            .map_err(|_| Error::RangeError)?;

        let blob_directory = BlobDirectory::try_ref_from_prefix_with_elems(
            Self::region(
                bytes,
                header.blobs_offset(),
                blob_table_size,
                header.core_length(),
            )?,
            num_blobs,
        )
        .into_typed_read_error()?;

        validate::extents(
            payload_directory.entries().iter(),
            blob_directory.entries().iter(),
        )?;

        Ok(ContainerView {
            header,
            provenance,
            payload_directory,
            blob_directory,
            bytes,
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

    // Helper to grab the entry + data region by directory + byte range
    fn find_entry<'d>(
        bytes: &'a [u8],
        table: &'d [DirectoryEntry],
        schema: &'static str,
        identity: Identity,
        kind: EntryKind,
        core_length: u64,
    ) -> Result<(&'d DirectoryEntry, &'a [u8]), Error> {
        let entry =
            table
                .iter()
                .find(|p| p.identity == identity)
                .ok_or(ReaderError::MissingEntry {
                    schema,
                    identity,
                    kind,
                })?;
        let data = Self::region(bytes, entry.offset.get(), entry.length.get(), core_length)?;

        Ok((entry, data))
    }

    /// Access a payload by its schema
    pub fn payload<P: PayloadSchema>(&self) -> Result<P::View<'a>, Error> {
        let (entry, data) = Self::find_entry(
            self.bytes,
            self.payload_directory(),
            P::ID,
            P::IDENTITY,
            EntryKind::Payload,
            self.header().core_length(),
        )?;
        validate::payload::<P>(entry)?;

        let pv = PayloadView::open(entry.clone(), data);
        P::open(pv)
    }

    /// Access a blob by its schema
    pub fn blob<B: BlobSchema>(&self) -> Result<B::View<'a>, Error> {
        let (entry, data) = Self::find_entry(
            self.bytes,
            self.blob_directory(),
            B::ID,
            B::IDENTITY,
            EntryKind::Blob,
            self.header().core_length(),
        )?;
        validate::blob::<B>(entry)?;

        let pv = BlobView::open(entry.clone(), data);
        B::open(pv)
    }
}

pub struct DataView<'a> {
    entry: DirectoryEntry,
    data: &'a [u8],
}

impl<'a> DataView<'a> {
    fn open(entry: DirectoryEntry, data: &'a [u8]) -> DataView<'a> {
        Self { entry, data }
    }

    /// Retrieve the data for this entry
    pub fn data(&self) -> &'a [u8] {
        self.data
    }

    /// Access the directory entry itself
    pub fn entry(&'a self) -> &'a DirectoryEntry {
        &self.entry
    }
}

pub type PayloadView<'a> = DataView<'a>;
pub type BlobView<'a> = DataView<'a>;
