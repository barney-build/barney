// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Ariadne report sink for bny_diag

use std::fmt::Display;

use ariadne::{Color, Config, Label, ReportStyle, Style};
use ariadne::{Report, ReportBuilder};
use barney::diagnostics::{ReadableDiagnostic, ReadableDiagnosticSink};
use bny_diag::{Span, SpanRole};
use bny_i18n::LocalisationResource;
use bny_recipe::context::{BnyContext, Document};

pub struct AriadneMerger {}

type NativeSpan = (Document, std::ops::Range<usize>);

/// Map our native diagnostics to ariadne outputs
pub struct AriadneContext<'a> {
    report: &'a mut ReportBuilder<NativeSpan, AriadneReport>,
    spans: &'a mut Vec<(Span, Label<NativeSpan>)>,
}

/// Custom report type to override rendering style
#[derive(Debug)]
pub struct AriadneReport {}

impl Display for AriadneReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ERROR")
    }
}

impl ReportStyle for AriadneReport {
    fn get_color(&self, _config: &Config) -> Option<ariadne::Color> {
        None
    }

    fn get_style(&self, _config: &Config) -> Option<Style> {
        Some(Style::new().bold().red())
    }
}

impl<'a> AriadneContext<'a> {
    /// merge and consume remaining labels
    fn merge_spans(&mut self) {
        self.spans.sort_by_key(|s| s.0);
        self.spans.reverse();
        self.spans.dedup();
        for (_, label) in self.spans.drain(0..) {
            self.report.add_label(label);
        }
    }
}

impl<'a> ReadableDiagnosticSink for AriadneContext<'a> {
    fn set_message(&mut self, title: &str) {
        self.report.set_message(title);
    }

    fn push_help(&mut self, help: &str) {
        self.report.add_help(help);
    }

    fn push_note(&mut self, note: &str) {
        self.report.add_note(note);
    }

    /// push a span and assign correct label styling
    fn push_span(&mut self, label: Option<impl AsRef<str>>, span: Span, role: SpanRole) {
        let a_span = (Document(span.origin), span.start..span.end);
        let style = match role {
            SpanRole::Primary => "primary",
            SpanRole::Secondary => "secondary",
            SpanRole::Context => "context",
            SpanRole::Suppressed => "suppressed",
        };
        let label = match label {
            Some(label) => Label::new(a_span).with_message(label.as_ref()),
            None => Label::new(a_span),
        }
        .with_style(style);
        self.spans.push((span, label));
    }
}

impl AriadneMerger {
    /// Push all diagnostics into ariadne reports, merging them at the node-distinct level
    /// for grouping
    pub fn push_diagnostics(
        context: &BnyContext,
        bundle: &LocalisationResource,
    ) -> Vec<Report<NativeSpan, AriadneReport>> {
        let mut datums = context.sink().iter().collect::<Vec<_>>();
        datums.sort_by_key(|a| a.span(context.sink()));
        datums.reverse();

        let mut queue = datums.iter().peekable();
        let mut builder: Option<ReportBuilder<NativeSpan, AriadneReport>> = None;

        // prettier than most configs >_>
        let config = Config::new()
            .with_context_lines(3)
            .with_index_type(ariadne::IndexType::Byte)
            .with_style("primary", Style::new().bright_blue().bold())
            .with_style("secondary", Style::new().magenta())
            .with_style("context", Style::new().fg(Color::Fixed(250)))
            .with_style("suppressed", Style::new().fg(Color::Fixed(242)))
            .with_style("source-file", Style::new().underline());

        let mut reports = vec![];
        let mut spans = Vec::new();
        let mut merged_count = 0;

        while let Some(diag) = queue.next() {
            let main_span = diag.span(context.sink());
            merged_count += 1;

            // Mergeable wiht next?
            let is_continuing = queue
                .peek()
                .is_some_and(|next| next.span(context.sink()) == main_span);

            // Create new report if we haven't got one
            let mut report = if let Some(builder) = builder.take() {
                builder
            } else {
                Report::build(
                    AriadneReport {},
                    (Document(main_span.origin), main_span.start..main_span.end()),
                )
                .with_config(config.clone())
            };

            let mut helper = AriadneContext {
                report: &mut report,
                spans: &mut spans,
            };

            // barney diagnostics.rs relies on Option<usize> for merge count tracking
            let mer = if is_continuing || merged_count > 1 {
                Some(merged_count)
            } else {
                None
            };

            diag.datum(context.sink()).as_readable_diagnostic(
                bundle,
                context.interner(),
                &mut helper,
                diag.labels(context.sink()),
                mer,
                main_span,
            );

            // dump current report to outputs or continue merging
            if is_continuing {
                builder.replace(report);
            } else {
                let mut helper = AriadneContext {
                    report: &mut report,
                    spans: &mut spans,
                };
                helper.merge_spans();
                reports.push(report.finish());
                merged_count = 0;
            }
        }
        reports.reverse();
        reports
    }
}
