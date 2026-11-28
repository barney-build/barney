// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Diagnostic core type (miette power)

use std::range::Range;

use bny_slots::Block;

use crate::{BnyLabel, DiagnosticId, DiagnosticSink, Span};

#[derive(Debug)]
pub struct BnyDiagnosticRef {
    pub(crate) id: DiagnosticId,
}

impl BnyDiagnosticRef {
    pub fn message<'a>(&'a self, sink: &'a DiagnosticSink) -> &'a str {
        let us: &crate::BnyDiag = sink.get_internal(self.id);
        sink.intern.resolve(&us.message)
    }

    pub fn help<'a>(&'a self, sink: &'a DiagnosticSink) -> Option<&'a str> {
        let us: &crate::BnyDiag = sink.get_internal(self.id);
        us.help.as_ref().map(|s| sink.intern.resolve(s))
    }

    pub fn span(&self, sink: &DiagnosticSink) -> Span {
        let us: &crate::BnyDiag = sink.get_internal(self.id);
        if let Some(label) = us.labels.and_then(|lab| {
            sink.labels.get(
                Block(Range {
                    start: lab,
                    end: lab + 1,
                }),
                0,
            )
        }) {
            label.span
        } else {
            (0, 0).into()
        }
    }

    pub fn labels<'a>(&'a self, sink: &'a DiagnosticSink) -> impl Iterator<Item = &'a BnyLabel> {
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
