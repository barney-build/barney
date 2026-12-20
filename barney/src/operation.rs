// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Core barney operations for scoping / context

use std::sync::{Arc, RwLock};

use bny_diag::DiagnosticQueue;

use crate::{Diagnostic, compiler, events::EventQueue};

/// Encapsulation of operations
#[derive(Debug)]
pub struct Operation {
    pub(super) context: OperationContext,
    pub(super) kind: OperationKind,
}

/// Enum dispatch target
#[derive(Debug)]
pub(super) enum OperationKind {
    Compile(compiler::Compiler),
}

#[derive(Debug)]
pub(super) struct OperationContext {
    pub(super) events: EventQueue,
    pub(super) diagnostics: Arc<RwLock<DiagnosticQueue<Diagnostic>>>,
}

impl Operation {
    /// Consume the operation by running it
    pub fn run(self) {
        match self.kind {
            OperationKind::Compile(compiler) => compiler.run(self.context),
        }
    }
}
