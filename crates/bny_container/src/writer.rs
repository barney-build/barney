// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container writer APIs
//!
//! In order to prevent a few nasty situations the envelope for
//! our container format ensures HEADER is always first and allows
//! for a (future) append-only multisig approach that doesn't invalidate
//! the logical (provenance) digests.
//!
//! Consequently we emit all digests *up front* which optimises for secure
//! and efficient reading. Conversely this creates a bit of an issue at
//! *write* time in a chicken and egg situation: How do you know the digest
//! or content length before writing it? This applies more so in the case of
//! compressed data for large filesets - care should be taken to avoid intermediate
//! files and copies.
//!
//! As such, we take a simplistic backpatching approach whereby headers are *reserved*
//! and then filled in once known and verified.

use std::{
    io::{self, SeekFrom, Write},
    marker::PhantomData,
    num::TryFromIntError,
    range::Range,
};

use crate::{
    BlobSchema, ContainerSchema, DirectoryEntry, Error, Header, Identity, PayloadSchema,
    SchemaDataWriter, header, validate,
};
use thiserror::Error;
use zerocopy::{IntoBytes, U32, U64};

mod binary_writer;
pub use binary_writer::*;
mod context;
pub use context::{ContainerWriteContext, WriteContext};

/// Writer for barney container files
pub struct Writer<'a, S: ContainerSchema> {
    phantom: PhantomData<fn() -> S>,
    payloads: Vec<PendingSchemaData<'a>>,
    blobs: Vec<PendingSchemaData<'a>>,
}

/// Builder pattern to create a valid writer
pub struct WriteBuilder<'a, S: ContainerSchema> {
    phantom: PhantomData<fn() -> S>,
    payloads: Vec<PendingSchemaData<'a>>,
    blobs: Vec<PendingSchemaData<'a>>,
}

/// Internal book-keeping for upcoming payloads + blobs
struct PendingSchemaData<'a> {
    identity: Identity,
    version: u32,
    writer: Box<dyn SchemaDataWriter + 'a>,
}

/// Begin building a writer
pub fn build<'a, S: ContainerSchema>() -> WriteBuilder<'a, S> {
    WriteBuilder {
        phantom: PhantomData {},
        payloads: Vec::new(),
        blobs: Vec::new(),
    }
}

/// Errors specific to write ops
#[derive(Debug, Error)]
pub enum WriterError {
    #[error(transparent)]
    Numeric(#[from] TryFromIntError),

    #[error("stream: {0}")]
    Stream(#[from] BinaryWriterError),

    /// the writer was instantiate wrong idfk
    #[error("invalid writer")]
    InvalidWriter,

    #[error("write stream start is not aligned")]
    InvalidAlignment,

    #[error("io error: {0}")]
    IO(#[from] io::Error),

    #[error("invalid range")]
    Range,
}

impl<'a, S: ContainerSchema> WriteBuilder<'a, S> {
    /// Add a payload
    pub fn with_payload<W: SchemaDataWriter + PayloadSchema + 'a>(mut self, payload: W) -> Self {
        self.payloads.push(PendingSchemaData {
            identity: W::IDENTITY,
            version: W::VERSION,
            writer: Box::new(payload),
        });
        self
    }

    /// Add a blob
    pub fn with_blob<W: SchemaDataWriter + BlobSchema + 'a>(mut self, blob: W) -> Self {
        self.blobs.push(PendingSchemaData {
            identity: W::IDENTITY,
            version: W::VERSION,
            writer: Box::new(blob),
        });
        self
    }

    /// Finish and try to construct the new writer
    pub fn finish(self) -> Result<Writer<'a, S>, Error> {
        Writer::new(self.payloads, self.blobs)
    }
}

impl<'a, S: ContainerSchema> Writer<'a, S> {
    fn new(
        payloads: Vec<PendingSchemaData<'a>>,
        blobs: Vec<PendingSchemaData<'a>>,
    ) -> Result<Self, Error> {
        // Validate the payload set
        validate::payloads::<S, _>(payloads.iter().map(|p| &p.identity))?;
        validate::blobs::<S, _>(blobs.iter().map(|b| &b.identity))?;

        Ok(Self {
            phantom: PhantomData,
            payloads,
            blobs,
        })
    }

    /// Emit the entries for real, calling their write methods
    /// and producing updated directory entries
    fn emit_entries<'p, I>(
        target: &'p mut dyn BinaryWriter,
        entries: I,
    ) -> Result<Vec<DirectoryEntry>, Error>
    where
        I: Iterator<Item = &'p PendingSchemaData<'p>>,
    {
        let mut resolved = vec![];
        for entry in entries {
            let start_pos = target.logical_position();

            let mut ctx = WriteContext::new(target, start_pos);
            entry
                .writer
                .as_ref()
                .write(&mut ctx)
                .map_err(WriterError::IO)
                .map_err(Error::Writer)?;

            resolved.push(ctx.finalize(entry.version, entry.identity)?);
        }

        Ok(resolved)
    }

    /// Perform all writing and consume the writer
    pub fn write<W>(self, target_underlying: &mut W) -> Result<(), Error>
    where
        W: io::Write + io::Seek,
    {
        let Self {
            payloads, blobs, ..
        } = self;

        let mut writer =
            AlignedContainerWriter::new(target_underlying).map_err(WriterError::Stream)?;

        if !writer.is_aligned() {
            return Err(Error::Writer(WriterError::InvalidAlignment));
        }

        // Reserve the header
        let header_range = writer
            .reserve(size_of::<Header>())
            .map_err(WriterError::Stream)?;

        // reserve payload directory
        let payload_size = payloads
            .len()
            .checked_mul(size_of::<DirectoryEntry>())
            .ok_or(WriterError::Range)?;
        let payload_range = writer.reserve(payload_size).map_err(WriterError::Stream)?;

        // Reserve blob directory
        let blob_size = blobs
            .len()
            .checked_mul(size_of::<DirectoryEntry>())
            .ok_or(WriterError::Range)?;
        let blob_range = writer.reserve(blob_size).map_err(WriterError::Stream)?;

        // write the payloads
        let payload_entries = Self::emit_entries(&mut writer, payloads.iter())?;

        // write the blobs
        let blob_entries = Self::emit_entries(&mut writer, blobs.iter())?;

        // verify the extents
        validate::extents(payload_entries.iter(), blob_entries.iter())?;

        // patch the buhjesus out of everything
        let patch_set = payload_entries.iter().chain(blob_entries.iter());

        for (i, patch) in patch_set.into_iter().enumerate() {
            let start = size_of::<DirectoryEntry>()
                .checked_mul(i)
                .ok_or(WriterError::Range)?
                .try_into()?;
            let full_start = payload_range
                .start
                .checked_add(start)
                .ok_or(WriterError::Range)?;
            let end = full_start
                .checked_add(size_of::<DirectoryEntry>().try_into()?)
                .ok_or(WriterError::Range)?;
            let rng = Range {
                start: full_start,
                end,
            };
            writer
                .patch(rng, patch.as_bytes())
                .map_err(WriterError::Stream)?;
        }

        // Map logical sizing
        let mut header = Header::new(S::VERSION, S::IDENTITY);
        header.magic = header::MAGIC;
        header.payloads_offset = U64::new(payload_range.start);
        header.num_payloads = U32::new(payloads.len().try_into()?);
        header.blobs_offset = U64::new(blob_range.start);
        header.num_blobs = U32::new(blobs.len().try_into()?);
        header.core_length = U64::new(writer.logical_position());

        writer
            .patch(header_range, header.as_bytes())
            .map_err(WriterError::Stream)?;

        // In case we ever add specifics to the validation make sure we don't drift!
        validate::envelope(&header, header.core_length())?;
        validate::header::<S>(&header)?;

        writer
            .flush()
            .map_err(WriterError::IO)
            .map_err(Error::Writer)?;

        target_underlying
            .seek(SeekFrom::End(0))
            .map_err(WriterError::IO)
            .map_err(Error::Writer)?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::io::{self, Write};

    use crate::{
        Container, ContainerSchema, ContainerView, ContainerWriteContext, Error, Identity,
        PayloadSchema, PayloadView, SchemaDataWriter, WriterError,
    };

    struct PretendPackage {}

    struct PretendPackageView<'a> {
        _container: ContainerView<'a>,
        payload: PretendPayloadView<'a>,
    }

    const IDENT_CONTAINER_EPH: Identity = Identity::new(0xFF00_0000, 1);
    const IDENT_PAYLOAD_EPH_PP: Identity = Identity::new(0xFF00_0000, 2);

    impl ContainerSchema for PretendPackage {
        const IDENTITY: Identity = IDENT_CONTAINER_EPH;

        const VERSION: u32 = 1;

        type View<'a> = PretendPackageView<'a>;

        const PAYLOADS: &[crate::Identity] = &[IDENT_PAYLOAD_EPH_PP];

        const BLOBS: &[crate::Identity] = &[];

        fn open<'a>(container: crate::ContainerView<'a>) -> Result<Self::View<'a>, crate::Error> {
            Ok(Self::View {
                payload: container.payload::<PretendPayload>()?,
                _container: container,
            })
        }

        const ID: &'static str = "build.barney.container.testing";
    }

    struct PretendPayload {
        message: String,
    }

    struct PretendPayloadView<'a> {
        _view: PayloadView<'a>,
        data: &'a [u8],
    }

    impl SchemaDataWriter for PretendPayload {
        fn write(&self, context: &mut dyn ContainerWriteContext) -> io::Result<usize> {
            context.write_bytes(self.message.as_bytes())
        }
    }

    impl PayloadSchema for PretendPayload {
        const IDENTITY: Identity = IDENT_PAYLOAD_EPH_PP;

        const VERSION: u32 = 1;

        type View<'a> = PretendPayloadView<'a>;

        fn open<'a>(payload: PayloadView<'a>) -> Result<Self::View<'a>, crate::Error> {
            Ok(Self::View {
                data: payload.data(),
                _view: payload,
            })
        }

        const ID: &'static str = "build.barney.container.testing.pp_metadata";
    }

    static PKG_DATA: &'static [u8; 184] = include_bytes!("../testing.bny.pkg");

    #[test]
    fn test_basic() {
        let mut cursor: io::Cursor<Vec<u8>> = io::Cursor::new(Vec::<u8>::new());
        super::build::<PretendPackage>()
            .with_payload(PretendPayload {
                message: "Hello darkness my old friend :3 https://barney.build/ <3".into(),
            })
            .finish()
            .expect("failed to build writer")
            .write(&mut cursor)
            .expect("failed to write package");

        let ro = cursor.into_inner();
        eprintln!("got: {ro:?}");

        let container = Container::new(&ro);
        let view = container
            .view::<PretendPackage>()
            .expect("could not build a valid view");

        let data = str::from_utf8(view.payload.data).expect("failed to get a string back");
        assert_eq!(
            data,
            "Hello darkness my old friend :3 https://barney.build/ <3"
        );

        eprintln!("data: {ro:?}");
    }

    #[test]
    fn test_compiled() {
        let container = Container::new(PKG_DATA);
        let view = container
            .view::<PretendPackage>()
            .expect("could not load compiled pkg");
        let data = str::from_utf8(view.payload.data).expect("failed to load string data");
        assert_eq!(
            data,
            "Hello darkness my old friend :3 https://barney.build/ <3"
        );
    }

    #[test]
    fn test_alignment_bork() {
        let mut cursor: io::Cursor<Vec<u8>> = io::Cursor::new(Vec::<u8>::new());
        cursor
            .write_all(b"ALIGNED")
            .expect("failed to poison alignment");

        let writer = super::build::<PretendPackage>()
            .with_payload(PretendPayload {
                message: "This won't be seen".into(),
            })
            .finish()
            .expect("failed to build writer")
            .write(&mut cursor)
            .expect_err("alignment not poisioned");
        assert!(matches!(
            writer,
            Error::Writer(WriterError::InvalidAlignment)
        ));
    }
}
