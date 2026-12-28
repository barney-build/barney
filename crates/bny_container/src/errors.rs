// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container file header

use thiserror::Error;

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
}
