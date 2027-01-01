// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container file header

use std::{
    error,
    fmt::{self, Debug, Display},
    num::TryFromIntError,
};

use thiserror::Error;
use zerocopy::{TryCastError, TryFromBytes};

use crate::{
    BlobDirectory, Header, Identity, PayloadDirectory, Provenance, ReaderError, WriterError,
};

#[derive(Debug)]
pub struct TypedReadError<T>
where
    T: ?Sized + TryFromBytes + Debug,
{
    err: TryCastError<(), T>,
}

impl<T> Display for TypedReadError<T>
where
    T: ?Sized + TryFromBytes + Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.err {
            zerocopy::ConvertError::Alignment(a) => a.fmt(f),
            zerocopy::ConvertError::Size(sz) => sz.fmt(f),
            zerocopy::ConvertError::Validity(v) => v.fmt(f),
        }
    }
}

impl<T> error::Error for TypedReadError<T> where T: ?Sized + TryFromBytes + Debug {}

pub trait IntoTypedReadError<'a, T>
where
    T: ?Sized + TryFromBytes + Debug,
{
    fn into_typed_read_error(self) -> Result<&'a T, TypedReadError<T>>;
}

impl<'a, T> IntoTypedReadError<'a, T> for Result<(&'a T, &'a [u8]), TryCastError<&'a [u8], T>>
where
    T: ?Sized + TryFromBytes + Debug,
{
    fn into_typed_read_error(self) -> Result<&'a T, TypedReadError<T>> {
        self.map_err(|e| TypedReadError {
            err: e.map_src(drop),
        })
        .map(|(a, _)| a)
    }
}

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

    #[error("schema `{schema}` expected entry {kind} version `{expected}`, not `{encountered}`")]
    IllegalEntryVersion {
        schema: &'static str,
        kind: EntryKind,
        expected: u32,
        encountered: u32,
    },

    /// extreme schema cases like checked_sub bork
    #[error("file beyond usability limits")]
    Hosed,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("failed to read header")]
    InvalidHeader(#[from] TypedReadError<Header>),

    #[error("failed to read provenance")]
    InvalidProvenance(#[from] TypedReadError<Provenance>),

    #[error("failed to read payload directory")]
    InvalidPayloadDirectory(#[from] TypedReadError<PayloadDirectory>),

    #[error("failed to read blob directory")]
    InvalidBlobDirectory(#[from] TypedReadError<BlobDirectory>),

    #[error("expected magic `{expected:?}`, got `{encountered:?}`")]
    InvalidMagic {
        expected: [u8; 8],
        encountered: [u8; 8],
    },

    /// Overflow ie deliberate rewinding.
    #[error("section {kind} size would overflow u64")]
    SectionOverflow { kind: EntryKind, identity: Identity },

    #[error(
        "section {kind} with identity {identity_first} overlaps neighbour with identity {identity_second}"
    )]
    SectionOverlap {
        kind: EntryKind,
        offset_first: u64,
        offset_second: u64,
        length_first: u64,
        identity_first: Identity,
        identity_second: Identity,
    },

    #[error("section {kind} should have {expected} entries, not {encountered}")]
    InvalidEntryCount {
        kind: EntryKind,
        expected: usize,
        encountered: usize,
    },

    #[error("out of range")]
    RangeError,

    #[error(transparent)]
    InvalidNumeric(#[from] TryFromIntError),

    #[error("core length reported as {expected} but calculated to {encountered}")]
    InvalidCoreLength { expected: u64, encountered: u64 },

    #[error("reader: {0}")]
    Reader(#[from] ReaderError),

    /// schema specific
    #[error("schema: {0}")]
    Schema(#[from] SchemaError),

    /// write api specific
    #[error("writer: {0}")]
    Writer(#[from] WriterError),
}
