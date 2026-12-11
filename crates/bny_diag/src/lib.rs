// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! bny_diag: Diagnostics + sink

mod diagnostic;
use std::fmt::{Debug, Display};

pub use diagnostic::*;
mod sink;
pub use sink::*;

/// Basic diagnostics trait
pub trait BnyDiagnostic: Sized + Clone + Debug {}
pub trait BnyDiagnosticSink<T>
where
    T: BnyDiagnostic,
{
    fn push(&mut self, severity: Severity, datum: T, span: Span) -> DiagnosticId;
    fn push_span(&mut self, id: DiagnosticId, span: Span, role: SpanRole);
}

// Severity level
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Severity {
    Warning,
    Advice,

    #[default]
    Error,
}

impl Display for Severity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Warning => "warning",
            Self::Advice => "advice",
            Self::Error => "error",
        };
        f.write_str(s)
    }
}

/// A source span
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Span {
    pub origin: usize,
    pub start: usize,
    pub end: usize,
}

impl Span {
    /// Offset for this source span
    pub fn offset(&self) -> usize {
        self.start
    }

    /// End of the span
    pub fn end(&self) -> usize {
        self.end
    }

    /// Length of the source span
    pub fn len(&self) -> usize {
        self.end - self.start
    }

    /// Returns true if this is an empty span
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl From<Span> for miette::SourceSpan {
    fn from(value: Span) -> Self {
        Self::from((value.start, value.end))
    }
}

impl From<Severity> for miette::Severity {
    fn from(value: Severity) -> Self {
        match value {
            Severity::Warning => miette::Severity::Warning,
            Severity::Advice => miette::Severity::Advice,
            Severity::Error => miette::Severity::Error,
        }
    }
}

impl From<miette::Severity> for Severity {
    fn from(value: miette::Severity) -> Self {
        match value {
            miette::Severity::Advice => Self::Advice,
            miette::Severity::Warning => Self::Warning,
            miette::Severity::Error => Self::Error,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub enum SpanRole {
    /// primary diagnostic issue
    #[default]
    Primary,

    /// secondary concern (occurrences for example)
    Secondary,

    /// defining context (ie within a node)
    Context,

    /// visually suppressed as not allowed in evaluation
    Suppressed,
}
