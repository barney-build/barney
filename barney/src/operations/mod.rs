// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Core barney operations for scoping / context

mod compile;
pub(super) use compile::builder::{CompileBuilder, compile};

/// Root level operation kind
#[derive(Debug, Clone)]
pub enum Kind {
    Compile,
}

/// Encapsulation of operations
#[derive(Debug)]
pub enum Operation {
    Compile(compile::Payload),
}

impl Operation {
    /// Returns the kind of operation
    pub fn kind(&self) -> Kind {
        match self {
            Operation::Compile(_) => Kind::Compile,
        }
    }
}

/// Unique identifier for operations
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id(pub(crate) u64);
