// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container file header

use std::num::TryFromIntError;

use thiserror::Error;

use crate::Identity;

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

    #[error("expected identity {expected:?}, not {encountered:?}")]
    IdentityMismatch {
        expected: Identity,
        encountered: Identity,
    },

    #[error("expected version {expected}, not {encountered}")]
    VersionMismatch { expected: u32, encountered: u32 },
}
