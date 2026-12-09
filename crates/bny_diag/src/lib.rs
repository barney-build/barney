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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span(pub (usize, usize));

impl Span {
    /// Offset for this source span
    pub fn offset(&self) -> usize {
        self.0.0
    }

    /// End of the span
    pub fn end(&self) -> usize {
        self.0.1
    }

    /// Length of the source span
    pub fn len(&self) -> usize {
        self.0.1 - self.0.0
    }

    /// Returns true if this is an empty span
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl From<(usize, usize)> for Span {
    fn from(value: (usize, usize)) -> Self {
        Self(value)
    }
}

// MIETTE HELPERS
impl From<miette::SourceSpan> for Span {
    fn from(value: miette::SourceSpan) -> Self {
        Self((value.offset(), value.offset() + value.len()))
    }
}

impl From<Span> for miette::SourceSpan {
    fn from(value: Span) -> Self {
        Self::from(value.0)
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
}
