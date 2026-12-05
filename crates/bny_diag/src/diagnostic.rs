// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Diagnostic core type (miette power)

use std::{marker::PhantomData, range::Range};

use bny_slots::Block;

use crate::{BnyDiagnostic, DiagnosticId, DiagnosticLabel, DiagnosticQueue, Span};

#[derive(Debug)]
pub struct BnyDiagnosticRef<T>
where
    T: BnyDiagnostic,
{
    pub(crate) _phantom: PhantomData<T>,
    pub(crate) id: DiagnosticId,
}

impl<T> BnyDiagnosticRef<T>
where
    T: BnyDiagnostic,
{
    pub fn datum<'a>(&'a self, sink: &'a DiagnosticQueue<T>) -> &'a T {
        &sink.get_internal(self.id).datum
    }

    pub fn span(&self, sink: &DiagnosticQueue<T>) -> Span {
        let us = sink.get_internal(self.id);
        us.span
    }

    pub fn labels<'a>(
        &'a self,
        sink: &'a DiagnosticQueue<T>,
    ) -> impl Iterator<Item = &'a DiagnosticLabel> {
        let us = sink.get_internal(self.id);
        us.labels.iter().flat_map(|lbs| {
            sink.labels.iter(
                Block(Range {
                    start: *lbs,
                    end: lbs + 1,
                }),
                0,
            )
        })
    }
}
