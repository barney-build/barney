// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Syntax document

use bny_diag::Span;

use crate::ProcessedValue;

/// An argument as provided to a node
#[derive(Debug)]
pub struct BnyArgument {
    pub(super) value: ProcessedValue,
    pub(super) span: Span,
}

impl BnyArgument {
    /// Arguments processed value
    pub fn value(&self) -> &ProcessedValue {
        &self.value
    }

    pub fn span(&self) -> Span {
        self.span
    }
}
