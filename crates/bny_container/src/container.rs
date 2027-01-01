// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container encapsulation

use crate::{ContainerSchema, ContainerView, Error, validate};

/// A container is simply a way to materialise a container *view*
pub struct Container<'a> {
    bytes: &'a [u8],
}

impl<'a> Container<'a> {
    /// Return a new container for the bytes
    pub fn new(bytes: &'a [u8]) -> Container<'a> {
        Container { bytes }
    }

    /// Return a container oriented view of the storage and allow the underlying
    /// schema to validate it
    pub fn view<S: ContainerSchema>(&'a self) -> Result<S::View<'a>, Error> {
        let view = ContainerView::new(self.bytes)?;

        // validate the header itself
        validate::header::<S>(view.header())?;

        // Validate the payloads
        validate::payloads::<S, _>(view.payload_directory().iter().map(|p| &p.identity))?;
        // and blobs
        validate::blobs::<S, _>(view.blob_directory().iter().map(|p| &p.identity))?;

        S::open(view)
    }
}
