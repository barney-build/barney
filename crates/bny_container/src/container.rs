// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container encapsulation

use crate::{ContainerView, Error};

/// A container is simply a way to materialise a container *view*
pub struct Container<'a> {
    bytes: &'a [u8],
}

impl<'a> Container<'a> {
    /// Return a usable, checked view of the container
    pub fn view<'b>(&'b self) -> Result<ContainerView<'b>, Error> {
        ContainerView::new(self.bytes)
    }
}
