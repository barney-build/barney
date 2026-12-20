// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Core barney operations for scoping / context

mod compile;
pub(super) use compile::builder::{CompileBuilder, compile};

use bny_diag::DiagnosticQueue;
use std::sync::{Arc, RwLock};
use thiserror::Error;

use crate::{Diagnostic, events::EventQueue};

/// Public error types
#[derive(Debug, Error)]
pub enum Error {
    #[error("compile: {0}")]
    Compile(#[from] compile::Error),
}

/// Encapsulation of operations
#[derive(Debug)]
pub struct Operation {
    pub(super) context: Context,
    pub(super) kind: Kind,
}

/// Enum dispatch target
#[derive(Debug)]
pub(super) enum Kind {
    Compile(compile::Compile),
}

#[derive(Debug)]
pub(super) struct Context {
    pub(super) events: EventQueue,
    pub(super) diagnostics: Arc<RwLock<DiagnosticQueue<Diagnostic>>>,
}

impl Operation {
    /// Consume the operation by running it
    pub fn run(self) {
        match self.kind {
            Kind::Compile(compile) => compile.run(self.context),
        }
    }
}
