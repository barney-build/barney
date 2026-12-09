// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Ariadne report sink for bny_diag

use ariadne::{Config, Label, Style};
use ariadne::{Report, ReportBuilder, ReportKind};
use barney::diagnostics::ReadableDiagnosticSink;
use bny_diag::{Severity, Span, SpanRole};

pub(crate) struct AriadneDiagnostics<'a> {
    report: ReportBuilder<(&'a str, std::ops::Range<usize>), ReportKind>,
}

impl<'a> AriadneDiagnostics<'a> {
    pub fn new(severity: Severity, span: Span) -> Self {
        let kind = match severity {
            Severity::Warning => ReportKind::Warning,
            Severity::Advice => ReportKind::Advice,
            Severity::Error => ReportKind::Error,
        };
        // TODO: Propogate proper span origins
        Self {
            report: Report::build(kind, ("", span.0.0..span.0.1)).with_config(
                Config::new()
                    .with_style("primary", Style::new().bright_blue().bold())
                    .with_style("context", Style::new().dim()),
            ),
        }
    }

    pub fn report(self) -> Report<(&'a str, std::ops::Range<usize>), ReportKind> {
        self.report.finish()
    }
}

impl<'a> ReadableDiagnosticSink for AriadneDiagnostics<'a> {
    fn set_message(&mut self, title: &str) {
        self.report.set_message(title)
    }

    fn push_help(&mut self, help: &str) {
        self.report.add_help(help)
    }

    fn push_note(&mut self, note: &str) {
        self.report.add_note(note);
    }

    fn push_span(&mut self, label: Option<impl AsRef<str>>, span: Span, role: SpanRole) {
        let a_span = ("", span.0.0..span.0.1);
        let style = match role {
            SpanRole::Primary => "primary",
            SpanRole::Secondary => "secondary",
            SpanRole::Context => "context",
        };
        let label = match label {
            Some(label) => Label::new(a_span).with_message(label.as_ref()),
            None => Label::new(a_span),
        };
        self.report.add_label(label.with_style(style));
    }
}
