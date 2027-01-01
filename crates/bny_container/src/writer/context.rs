// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container write context

use std::io::{self, Write};

use crate::{BinaryWriter, DirectoryEntry, Identity, WriterError};
use zerocopy::{U32, U64};

mod private {
    pub trait Sealed {}
}

pub trait ContainerWriteContext: private::Sealed {
    fn write_bytes(&mut self, bytes: &[u8]) -> io::Result<usize>;
}

/// A write context is more of a token API that can only be instantiated
/// and owned by the container creation and is passed as a checking/limited
/// window to payload / blob implementations
pub struct WriteContext<'a> {
    hasher: blake3::Hasher,
    written: u64,
    target: &'a mut dyn BinaryWriter,
    start: u64,
}

impl private::Sealed for WriteContext<'_> {}

impl ContainerWriteContext for WriteContext<'_> {
    fn write_bytes(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.write_all(bytes)?;
        Ok(bytes.len())
    }
}

impl io::Write for WriteContext<'_> {
    /// Write and update blake3 digest
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let many = self.target.write(buf)?;
        let n_elems = many
            .try_into()
            .map_err(|_| io::Error::from(io::ErrorKind::FileTooLarge))?;
        self.written = self
            .written
            .checked_add(n_elems)
            .ok_or(io::ErrorKind::FileTooLarge)?;
        self.hasher.update(&buf[..many]);
        Ok(many)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.target.flush()?;
        self.hasher.flush()?;
        Ok(())
    }
}

impl<'a> WriteContext<'a> {
    pub(super) fn new(target: &'a mut dyn BinaryWriter, start_pos: u64) -> Self {
        Self {
            hasher: blake3::Hasher::new(),
            written: 0,
            target,
            start: start_pos,
        }
    }

    /// Finalise the write operation into a fully resolved directory entry
    pub(super) fn finalize(
        self,
        version: u32,
        identity: Identity,
    ) -> Result<DirectoryEntry, WriterError> {
        let hash = self.hasher.finalize();
        let entry = DirectoryEntry {
            digest: hash.into(),
            offset: U64::new(self.start),
            length: U64::new(self.written),
            version: U32::new(version),
            identity,
            flags: U32::new(0),
        };
        Ok(entry)
    }
}
