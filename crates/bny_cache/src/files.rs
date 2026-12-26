// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Source caching APIs

use std::{
    collections::HashMap,
    fs::{self, Metadata},
    hash::Hash,
    io::{self, Read},
    path::Path,
};

use memmap2::{MapIfSafeError, Mmap};
use thiserror::Error;

use crate::slab::{self, ByteAllocator, Lease};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id(u32);

const MMAP_LIMIT: usize = slab::PAGE_SIZE;

/// Caching of files by byte storage or mmap
pub struct FileCache {
    allocator: ByteAllocator,
    datums: HashMap<Id, StoredFile>,
    next_id: u32,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("allocator: {0}")]
    Allocator(#[from] slab::Error),

    #[error("invalid allocation lease")]
    InvalidLease,

    #[error("io: {0}")]
    IO(#[from] io::Error),

    #[error("unable to mmap: {0}")]
    MemoryMap(#[from] MapIfSafeError),

    #[error("the file handle is unknown")]
    UnknownFile,
}

impl FileCache {
    /// Create new FileCache
    pub fn new() -> Self {
        Self {
            allocator: ByteAllocator::default(),
            datums: HashMap::new(),
            next_id: 0,
        }
    }

    /// Load path into storage and cache it
    pub fn load_path(&mut self, path: impl AsRef<Path>) -> Result<Id, Error> {
        let path = path.as_ref();
        let fi = fs::OpenOptions::new().read(true).open(path)?;
        let meta = fi.metadata()?;

        let data = if meta.len() == 0 {
            StoredFile {
                kind: FileKind::Empty,
                count: 1,
            }
        } else if meta.len() as usize <= MMAP_LIMIT {
            self.load_owned(fi, meta)?
        } else {
            self.load_mapped(fi)?
        };
        self.next_id = self.next_id.checked_add(1).ok_or(Error::InvalidLease)?;
        let id = Id(self.next_id);
        self.datums.insert(id, data);
        Ok(id)
    }

    // Load runtime owned data
    fn load_owned(&mut self, mut file: fs::File, meta: Metadata) -> Result<StoredFile, Error> {
        let storage = self.allocator.allocate(meta.len() as usize)?;
        let handle = match self.allocator.get_mut(storage) {
            Some(handle) => handle,
            None => {
                let _ = self.allocator.free(storage);
                return Err(Error::InvalidLease);
            }
        };

        match file.read_exact(handle) {
            Ok(_) => Ok(StoredFile {
                kind: FileKind::Owned(storage),
                count: 1,
            }),
            Err(e) => {
                let _ = self.allocator.free(storage);
                Err(e.into())
            }
        }
    }

    // Load mmapped data
    fn load_mapped(&mut self, file: fs::File) -> Result<StoredFile, Error> {
        let handle = Mmap::map_if_safe(&file)?;
        Ok(StoredFile {
            kind: FileKind::Mapped(handle),
            count: 1,
        })
    }

    /// Unload specific file by handle
    pub fn unload(&mut self, id: Id) -> Result<(), Error> {
        let whom = self.datums.get_mut(&id).ok_or(Error::UnknownFile)?;
        whom.count = whom.count.saturating_sub(1);
        if whom.count == 0
            && let Some(removed) = self.datums.remove(&id)
        {
            removed.kind.unload(&mut self.allocator)?;
        }

        Ok(())
    }

    /// Retrieve value of a file
    pub fn get(&self, id: Id) -> Result<&[u8], Error> {
        self.datums
            .get(&id)
            .ok_or(Error::UnknownFile)?
            .kind
            .get(&self.allocator)
    }
}

impl Default for FileCache {
    fn default() -> Self {
        Self::new()
    }
}

/// A stored file
struct StoredFile {
    kind: FileKind,
    count: usize,
}

/// The kind of file in question
enum FileKind {
    Owned(Lease),
    Mapped(Mmap),
    Empty,
}

impl FileKind {
    // handle file unloading
    fn unload(&self, allocator: &mut ByteAllocator) -> Result<(), Error> {
        if let FileKind::Owned(lease) = self {
            allocator.free(*lease)?
        }
        Ok(())
    }

    fn get<'b>(&'b self, allocator: &'b ByteAllocator) -> Result<&'b [u8], Error> {
        match self {
            FileKind::Owned(lease) => Ok(allocator.get(*lease).ok_or(Error::InvalidLease)?),
            FileKind::Mapped(mmap) => Ok(mmap),
            FileKind::Empty => Ok(&[]),
        }
    }
}
