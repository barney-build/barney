// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container encapsulation

use crate::{ContainerSchema, ContainerView, Error};

/// A container is simply a way to materialise a container *view*
pub struct Container<'a> {
    bytes: &'a [u8],
}

impl<'a> Container<'a> {
    /// Return a container oriented view of the storage and allow the underlying
    /// schema to validate it
    pub fn view<'b, S: ContainerSchema>(&'b self) -> Result<S::View<'b>, Error> {
        let view = ContainerView::new(self.bytes)?;
        if view.header().identity() != S::IDENTITY {
            return Err(Error::IdentityMismatch {
                expected: S::IDENTITY,
                encountered: view.header().identity(),
            });
        }

        if view.header().version() != S::VERSION {
            return Err(Error::VersionMismatch {
                expected: S::VERSION,
                encountered: view.header().version(),
            });
        }

        S::open(view)
    }
}
