// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container write context

use std::io::{self, Write};

use crate::{DirectoryEntry, Identity, WriterError};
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
pub struct WriteContext<'a, W>
where
    W: io::Write + io::Seek,
{
    hasher: blake3::Hasher,
    written: usize,
    target: &'a mut W,
    start: u64,
}

impl<W> private::Sealed for WriteContext<'_, W> where W: io::Write + io::Seek {}

impl<W> ContainerWriteContext for WriteContext<'_, W>
where
    W: io::Write + io::Seek,
{
    fn write_bytes(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.write(bytes)
    }
}

impl<W> io::Write for WriteContext<'_, W>
where
    W: io::Write + io::Seek,
{
    /// Write and update blake3 digest
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.target.write_all(buf)?;
        self.written += buf.len();
        self.hasher.update(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.target.flush()?;
        self.hasher.flush()?;
        Ok(())
    }
}

impl<'a, W> WriteContext<'a, W>
where
    W: io::Write + io::Seek,
{
    pub(super) fn new(target: &'a mut W, start_pos: u64) -> Self {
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
            length: U64::new(self.written.try_into()?),
            version: U32::new(version),
            identity,
            flags: U32::new(0),
        };
        Ok(entry)
    }
}
