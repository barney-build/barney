// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Core barney operations for scoping / context

mod compile;
pub(super) use compile::builder::{CompileBuilder, compile};

/// Encapsulation of operations
#[derive(Debug, Clone)]
pub enum Operation {
    Compile(compile::Payload),
}
