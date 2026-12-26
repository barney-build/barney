// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Bit manipulation / bits & bobs APIs
//!
//! Low level primitives in the Barney plumbing to support
//! domain-indexed tables, slab allocation and others.

mod address_mask;
pub use address_mask::{AddressMask, AddressMaskIterator, SLOTS};

pub mod bucket;
