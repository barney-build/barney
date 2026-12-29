// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container schema matching

use crate::{ContainerView, Error, Identity};

/// Compliant schemas
pub trait ContainerSchema {
    /// Expected matching identity
    const IDENTITY: Identity;

    /// Expected matching version
    const VERSION: u32;

    /// Type of view used for schema's `open` method
    type View<'a>;

    /// Mandatory payloads
    const PAYLOADS: &[Identity];

    /// Optional payloads
    const OPTIONAL_PAYLOADS: &[Identity];

    /// Mandatory blobs
    const BLOBS: &[Identity];

    /// Optional blobs
    const OPTIONAL_BLOBS: &[Identity];

    /// Specialised views encapsulating ContainerView for refined results
    fn open<'a>(container: ContainerView<'a>) -> Result<Self::View<'a>, Error>;
}
