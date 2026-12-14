// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Diagnostic sink

use std::{marker::PhantomData, range::Range};

use bny_slots::{Block, LinkedSlotStorage, SlotStorage};

use crate::{BnyDiagnostic, BnyDiagnosticRef, BnyDiagnosticSink, Severity, Span, SpanRole};

#[derive(Debug)]
pub(crate) struct BnyDiag<T>
where
    T: BnyDiagnostic,
{
    pub(crate) severity: Severity,
    pub(crate) datum: T,
    pub(crate) labels: Option<u32>,
    pub(crate) span: Span,
}

#[derive(Debug, Clone, Copy)]
pub struct DiagnosticId(Block);

#[derive(Debug)]
pub struct DiagnosticQueueAdapter<'a, T, A, F>
where
    T: BnyDiagnostic,
    A: BnyDiagnostic,
    F: Fn(A) -> T,
{
    phantom: PhantomData<A>,
    parent: &'a mut DiagnosticQueue<T>,
    func: F,
}
/// Push diagnostics into a sink rather than maintain
/// multiple Vecs or require bail-early patterns
/// We may support warn/advice if/when needed
#[derive(Debug)]
pub struct DiagnosticQueue<T>
where
    T: BnyDiagnostic,
{
    _phantom: PhantomData<T>,
    pub(crate) diagnostics: SlotStorage<BnyDiag<T>>,
    pub(crate) labels: LinkedSlotStorage<DiagnosticLabel>,
}

#[derive(Debug)]
pub struct DiagnosticLabel {
    pub span: Span,
    pub role: SpanRole,
}

impl<T> BnyDiagnosticSink<T> for DiagnosticQueue<T>
where
    T: BnyDiagnostic,
{
    fn push(&mut self, severity: Severity, datum: T, span: Span) -> DiagnosticId {
        let block = self.diagnostics.allocate(1, move || BnyDiag {
            severity,
            datum: datum.clone(),
            labels: None,
            span,
        });
        DiagnosticId(block)
    }

    // First span is the primary label, everything else is secondary
    fn push_span(&mut self, id: DiagnosticId, span: Span, role: SpanRole) {
        let diag = self.diagnostics.get_mut(id.0.0.start);
        match diag.labels {
            // Link list of labels (head is primary, everything else is secondary)
            Some(head) => {
                self.labels.push(
                    Block(Range {
                        start: head,
                        end: head + 1,
                    }),
                    0,
                    DiagnosticLabel { span, role },
                );
            }
            None => {
                let alloc = self.labels.allocate(1);
                self.labels.push(alloc, 0, DiagnosticLabel { span, role });
                diag.labels.replace(alloc.0.start);
            }
        }
    }
}

impl<T> DiagnosticQueue<T>
where
    T: BnyDiagnostic,
{
    pub fn new() -> Self {
        Self {
            _phantom: PhantomData {},
            diagnostics: SlotStorage::new(),
            labels: LinkedSlotStorage::new(),
        }
    }

    pub(crate) fn get_internal(&self, id: DiagnosticId) -> &BnyDiag<T> {
        self.diagnostics.get(id.0.0.start)
    }

    /// Get a ref
    pub fn get(&self, id: DiagnosticId) -> BnyDiagnosticRef<T> {
        BnyDiagnosticRef {
            _phantom: PhantomData {},
            id,
        }
    }

    // Retrieve all diagnostics
    pub fn iter(&self) -> impl Iterator<Item = BnyDiagnosticRef<T>> {
        self.diagnostics
            .iter()
            .enumerate()
            .map(|(id, _)| BnyDiagnosticRef {
                _phantom: PhantomData {},
                id: DiagnosticId(Block(Range {
                    start: id as u32,
                    end: id as u32 + 1,
                })),
            })
    }

    /// Returns true if any diagnostic has an error in it
    pub fn errors(&self) -> bool {
        for item in self.diagnostics.iter() {
            if item.severity == Severity::Error {
                return true;
            }
        }
        false
    }

    pub fn adapt<'a, A, F>(&'a mut self, func: F) -> DiagnosticQueueAdapter<'a, T, A, F>
    where
        T: BnyDiagnostic,
        A: BnyDiagnostic,
        F: Fn(A) -> T,
    {
        DiagnosticQueueAdapter {
            phantom: PhantomData {},
            parent: self,
            func,
        }
    }
}

impl<'a, T, A, F> BnyDiagnosticSink<A> for DiagnosticQueueAdapter<'a, T, A, F>
where
    T: BnyDiagnostic,
    A: BnyDiagnostic,
    F: Fn(A) -> T,
{
    fn push(&mut self, severity: Severity, datum: A, span: Span) -> DiagnosticId {
        let f = &self.func;
        self.parent.push(severity, f(datum), span)
    }

    fn push_span(&mut self, id: DiagnosticId, span: Span, role: SpanRole) {
        self.parent.push_span(id, span, role)
    }
}

impl<T> Default for DiagnosticQueue<T>
where
    T: BnyDiagnostic,
{
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use crate::{BnyDiagnostic, BnyDiagnosticSink, DiagnosticQueue};
    use thiserror::Error;

    #[derive(Debug, Error, Clone, Copy)]
    enum FakeError {
        #[error("this is some kind of error message :O")]
        Main,
    }

    impl BnyDiagnostic for FakeError {}

    #[test]
    fn test_basic_emit() {
        let mut sink: DiagnosticQueue<FakeError> = DiagnosticQueue::new();
        let id = sink.push(
            crate::Severity::Error,
            FakeError::Main,
            crate::Span {
                origin: 0,
                start: 0,
                end: 20,
            },
        );
        sink.push_span(
            id,
            crate::Span {
                origin: 0,
                start: 0,
                end: 4,
            },
            crate::SpanRole::Primary,
        );
    }
}
