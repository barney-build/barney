// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container file header

use std::{
    fmt::{self, Display},
    num::TryFromIntError,
};

use thiserror::Error;

use crate::{Identity, ReaderError, WriterError};

/// Simplistic payload vs blob differentiation
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EntryKind {
    Payload,
    Blob,
}

impl Display for EntryKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EntryKind::Payload => f.write_str("payload"),
            EntryKind::Blob => f.write_str("blob"),
        }
    }
}

/// Schema mandated errors
#[derive(Debug, Error)]
pub enum SchemaError {
    /// container or payload mismatch of identity
    #[error("expected identity {expected:?}, not {encountered:?}")]
    IdentityMismatch {
        expected: Identity,
        encountered: Identity,
    },

    /// container or payload mismatch of identity
    #[error("expected version {expected}, not {encountered}")]
    VersionMismatch { expected: u32, encountered: u32 },

    /// ilegal section (payload or blob)
    #[error(
        "schema `{schema}` does not allow entry {kind} at position {position} with identity `{identity}`"
    )]
    IllegalEntry {
        schema: &'static str,
        position: usize,
        identity: Identity,
        kind: EntryKind,
    },

    #[error("schema `{schema}` requires entry {kind} with identity `{identity}` to be provided")]
    MissingEntry {
        schema: &'static str,
        identity: Identity,
        kind: EntryKind,
    },

    #[error(
        "schema `{schema}` supports at most 1 instance of entry `{identity}`, not {occurrence}"
    )]
    DuplicateEntry {
        schema: &'static str,
        identity: Identity,
        occurrence: usize,
        kind: EntryKind,
    },
}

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

    #[error(transparent)]
    InvalidNumeric(#[from] TryFromIntError),

    #[error("reader: {0}")]
    Reader(#[from] ReaderError),

    /// schema specific
    #[error("schema: {0}")]
    Schema(#[from] SchemaError),

    /// write api specific
    #[error("writer: {0}")]
    Writer(#[from] WriterError),
}
