// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container schema matching

use std::io;

use crate::{ContainerView, Error, Identity, PayloadView, PayloadWriteContext};

/// Compliant schemas
pub trait ContainerSchema {
    /// Expected matching identity
    const IDENTITY: Identity;

    /// Expected matching version
    const VERSION: u32;

    /// Friendly display name, ie `build.barney.container.manifest`
    const ID: &'static str;

    /// Type of view used for schema's `open` method
    type View<'a>;

    /// Mandatory payloads
    const PAYLOADS: &[Identity];

    /// Mandatory blobs
    const BLOBS: &[Identity];

    /// Specialised views encapsulating ContainerView for refined results
    fn open<'a>(container: ContainerView<'a>) -> Result<Self::View<'a>, Error>;
}

pub trait PayloadWriter {
    fn write(&self, context: &mut dyn PayloadWriteContext) -> io::Result<usize>;
}

/// Compositional payload schemas
pub trait PayloadSchema {
    const IDENTITY: Identity;

    const ID: &'static str;

    /// Expected matching version
    const VERSION: u32;

    type View<'a>;

    fn open<'a>(payload: PayloadView<'a>) -> Result<Self::View<'a>, Error>;
}
