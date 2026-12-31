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
    io::{self, SeekFrom},
    marker::PhantomData,
    mem,
    num::TryFromIntError,
};

use crate::{
    ContainerSchema, DirectoryEntry, EntryKind, Header, Identity, PayloadSchema, PayloadWriter,
    SchemaError,
};
use thiserror::Error;
use zerocopy::{IntoBytes, U32, U64};

mod context;
pub use context::{PayloadWriteContext, WriteContext};

/// Writer for barney container files
pub struct Writer<'a, S: ContainerSchema> {
    phantom: PhantomData<fn() -> S>,
    header: Header,
    payloads: Vec<PendingPayload<'a>>,
    core_length: usize,
    payloads_start: usize,
}

/// Builder pattern to create a valid writer
pub struct WriteBuilder<'a, S: ContainerSchema> {
    phantom: PhantomData<fn() -> S>,
    payloads: Vec<PendingPayload<'a>>,
}

/// Internal book-keeping for upcoming payloads
struct PendingPayload<'a> {
    identity: Identity,
    version: u32,
    writer: Box<dyn PayloadWriter + 'a>,
}

/// Begin building a writer
pub fn build<'a, S: ContainerSchema>() -> WriteBuilder<'a, S> {
    WriteBuilder {
        phantom: PhantomData {},
        payloads: Vec::new(),
    }
}

/// Errors specific to write ops
#[derive(Debug, Error)]
pub enum WriterError {
    #[error(transparent)]
    Numeric(#[from] TryFromIntError),

    /// the writer was instantiate wrong idfk
    #[error("invalid writer")]
    InvalidWriter,

    #[error("io error: {0}")]
    IO(#[from] io::Error),

    #[error("invalid range")]
    Range,

    #[error("schema: {0}")]
    Schema(#[from] SchemaError),
}

impl<'a, S: ContainerSchema> WriteBuilder<'a, S> {
    /// Add a payload
    pub fn with_payload<W: PayloadWriter + PayloadSchema + 'a>(mut self, payload: W) -> Self {
        self.payloads.push(PendingPayload {
            identity: W::IDENTITY,
            version: W::VERSION,
            writer: Box::new(payload),
        });
        self
    }

    /// Finish and try to construct the new writer
    pub fn finish(self) -> Result<Writer<'a, S>, WriterError> {
        Writer::new(self.payloads)
    }
}

impl<'a, S: ContainerSchema> Writer<'a, S> {
    fn new(payloads: Vec<PendingPayload<'a>>) -> Result<Self, WriterError> {
        let mut header = Header::new(S::VERSION, S::IDENTITY);
        header.num_payloads = U32::new(payloads.len().try_into()?);

        // Weed out illegal payloads
        for (position, identity) in payloads.iter().map(|p| &p.identity).enumerate() {
            match S::PAYLOADS.contains(identity) {
                true => continue,
                false => {
                    return Err(WriterError::Schema(SchemaError::IllegalEntry {
                        schema: S::ID,
                        position,
                        identity: identity.clone(),
                        kind: EntryKind::Payload,
                    }));
                }
            }
        }

        // weed out missing/dupes etc
        for identity in S::PAYLOADS.iter() {
            match payloads.iter().filter(|p| p.identity == *identity).count() {
                0 => {
                    return Err(WriterError::Schema(SchemaError::MissingEntry {
                        schema: S::ID,
                        identity: identity.clone(),
                        kind: EntryKind::Payload,
                    }));
                }
                1 => continue,
                many => {
                    return Err(WriterError::Schema(SchemaError::DuplicateEntry {
                        schema: S::ID,
                        identity: identity.clone(),
                        occurrence: many,
                        kind: EntryKind::Payload,
                    }));
                }
            }
        }

        Ok(Self {
            header,
            phantom: PhantomData,
            payloads,
            core_length: 0,
            payloads_start: 0,
        })
    }

    /// reserve directory entries for later backpatching
    fn reserve_entries<'p, W, I>(
        &mut self,
        target: &'p mut W,
        entries: I,
    ) -> Result<(), WriterError>
    where
        W: io::Write + io::Seek,
        I: Iterator<Item = &'p PendingPayload<'p>>,
    {
        for _ in entries {
            target.write_all(DirectoryEntry::backpatching().as_bytes())?;
            self.core_length = self
                .core_length
                .checked_add(size_of::<DirectoryEntry>())
                .ok_or(WriterError::Range)?;
        }

        Ok(())
    }

    /// Emit the entries for real, calling their write methods
    /// and producing updated directory entries
    fn emit_entries<'p, W, I>(
        &mut self,
        target: &'p mut W,
        entries: I,
    ) -> Result<Vec<DirectoryEntry>, WriterError>
    where
        W: io::Write + io::Seek,
        I: Iterator<Item = &'p PendingPayload<'p>>,
    {
        let mut resolved = vec![];
        for entry in entries {
            let start_pos = target.stream_position()?;

            let mut ctx = WriteContext::new(target, start_pos);
            entry.writer.as_ref().write(&mut ctx)?;

            resolved.push(ctx.finalize(entry.version, entry.identity.clone())?);
        }

        Ok(resolved)
    }

    /// Relink directory entries at the given offset
    pub fn emit_directory<'p, W, I>(
        &mut self,
        target: &'p mut W,
        start_offset: usize,
        entries: I,
    ) -> Result<(), WriterError>
    where
        W: io::Write + io::Seek,
        I: Iterator<Item = &'p DirectoryEntry>,
    {
        target.seek(SeekFrom::Start(start_offset.try_into()?))?;
        for item in entries {
            target.write_all(item.as_bytes())?;

            self.core_length = self
                .core_length
                .checked_add(item.length.get().try_into()?)
                .ok_or(WriterError::Range)?;
        }

        Ok(())
    }

    /// Finish/seal the header and write it
    fn finish_header<W>(&mut self, target: &mut W) -> Result<(), WriterError>
    where
        W: io::Write + io::Seek,
    {
        target.seek(SeekFrom::Start(0))?;

        // Map logical sizing
        self.header.payloads_offset = U64::new(self.payloads_start.try_into()?);
        self.header.core_length = U64::new(self.core_length.try_into()?);
        target.write_all(self.header.as_bytes())?;

        Ok(())
    }

    /// Perform all writing and consume the writer
    pub fn write<W>(mut self, target: &mut W) -> Result<(), WriterError>
    where
        W: io::Write + io::Seek,
    {
        // Begin envelope with standard header
        target.write_all(self.header.as_bytes())?;
        let ip = size_of::<Header>();
        self.core_length = ip;

        // steal payloads
        let payloads = mem::take(&mut self.payloads);
        // Record payload directory start
        self.payloads_start = ip;
        self.reserve_entries(target, payloads.iter())?;

        // emit all entries now
        let payload_entries = self.emit_entries(target, payloads.iter())?;
        self.payloads = payloads;

        // Emit the payload directory
        self.emit_directory(target, self.payloads_start, payload_entries.iter())?;

        // Finish up the header itself
        self.finish_header(target)?;

        target.flush()?;

        target.seek(SeekFrom::Start(0))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::io;

    use crate::{
        Container, ContainerSchema, ContainerView, Identity, PayloadSchema, PayloadView,
        PayloadWriteContext, PayloadWriter,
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

    impl PayloadWriter for PretendPayload {
        fn write(&self, context: &mut dyn PayloadWriteContext) -> io::Result<usize> {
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
}
