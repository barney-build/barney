// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Making diagnostics *usable* in Barney

use bny_diag::{DiagnosticLabel, Span, SpanRole};
use bny_i18n::{LocalisationResource, Location, langid};
use bny_schema::{NodeDiagnostic, OccurrenceDiagnostic, SchemaDiagnostic};
use bny_syntax::{BnyInterner, SyntaxError};

/// Public identifier for diagnostics
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Id(u32);

/// Return a new instance of the fallback locale bundle
pub fn locale_bundle() -> Result<LocalisationResource, bny_i18n::Error> {
    LocalisationResource::new(Location::Builtin {
        id: langid!("en-GB"),
        data: include_str!("../../locales/en-GB/diagnostics.ftl"),
    })
}

pub trait ReadableDiagnosticSink {
    fn set_message(&mut self, title: &str);
    fn push_help(&mut self, help: &str);
    fn push_note(&mut self, note: &str);
    fn push_span(&mut self, label: Option<impl AsRef<str>>, span: Span, role: SpanRole);
}

pub trait ReadableDiagnostic {
    fn as_readable_diagnostic<'a>(
        &self,
        bundle: &LocalisationResource,
        intern: &BnyInterner,
        sink: &mut impl ReadableDiagnosticSink,
        spans: impl Iterator<Item = &'a DiagnosticLabel>,
        merged: Option<usize>,
        main_span: Span,
    );
}

impl ReadableDiagnostic for SchemaDiagnostic {
    fn as_readable_diagnostic<'a>(
        &self,
        bundle: &LocalisationResource,
        intern: &BnyInterner,
        sink: &mut impl ReadableDiagnosticSink,
        spans: impl Iterator<Item = &'a DiagnosticLabel>,
        merged: Option<usize>,
        main_span: Span,
    ) {
        let args = match self {
            SchemaDiagnostic::SyntaxError(syntax_error) => {
                return syntax_error
                    .as_readable_diagnostic(bundle, intern, sink, spans, merged, main_span);
            }
            SchemaDiagnostic::Node(diag) => {
                PackedRenderer::from_node_diagnostic(intern, diag, merged)
            }
            SchemaDiagnostic::Occurrence(diag) => {
                PackedRenderer::from_occurrence_diagnostic(intern, diag, merged)
            }
            _ => PackedRenderer::default(),
        };

        if merged.is_some() {
            sink.set_message(&bundle.fmt_id("diag-invalid-nodes", args.arguments.as_ref()));
        } else {
            sink.set_message(&bundle.fmt_id(args.message_id, args.arguments.as_ref()));
        }

        if let Some(note) = args.note_id {
            sink.push_note(&bundle.fmt_id(note, args.arguments.as_ref()));
        }
        if let Some(help) = args.help_id {
            sink.push_help(&bundle.fmt_id(help, args.arguments.as_ref()));
        }

        for span in spans {
            let text = match span.role {
                SpanRole::Primary => Some(bundle.fmt_id(args.primary_id, args.arguments.as_ref())),
                SpanRole::Secondary => args
                    .secondary_id
                    .map(|p| bundle.fmt_id(p, args.arguments.as_ref())),
                SpanRole::Context => args
                    .context_id
                    .map(|p| bundle.fmt_id(p, args.arguments.as_ref())),
                SpanRole::Suppressed => args
                    .suppressed_id
                    .map(|p| bundle.fmt_id(p, args.arguments.as_ref())),
            };
            sink.push_span(text, span.span, span.role);
        }
    }
}

impl ReadableDiagnostic for SyntaxError {
    fn as_readable_diagnostic<'a>(
        &self,
        bundle: &LocalisationResource,
        _intern: &BnyInterner,
        sink: &mut impl ReadableDiagnosticSink,
        spans: impl Iterator<Item = &'a DiagnosticLabel>,
        _merged: Option<usize>,
        _main_span: Span,
    ) {
        match self {
            SyntaxError::Kdl { message, help } => {
                if let Some(message) = message {
                    sink.set_message(message.as_str());
                }
                if let Some(help) = help {
                    sink.push_help(help.as_str());
                }
            }
        }
        for span in spans {
            sink.push_span(
                Some(&bundle.fmt_id("label-here", None)),
                span.span,
                span.role,
            );
        }
    }
}

/// Easy conversion
#[derive(Debug)]
pub struct PackedRenderer<'a> {
    pub arguments: Option<bny_i18n::Args<'a>>,
    pub message_id: &'static str,
    pub note_id: Option<&'static str>,
    pub help_id: Option<&'static str>,
    pub primary_id: &'static str,
    pub secondary_id: Option<&'static str>,
    pub context_id: Option<&'static str>,
    pub suppressed_id: Option<&'static str>,
}

impl<'a> Default for PackedRenderer<'a> {
    fn default() -> Self {
        Self {
            arguments: Default::default(),
            message_id: "label-here",
            note_id: Default::default(),
            help_id: Default::default(),
            primary_id: "label-here",
            secondary_id: Default::default(),
            context_id: Default::default(),
            suppressed_id: Some("label-suppressed"),
        }
    }
}

impl<'a> PackedRenderer<'a> {
    /// Packed renderer from a node diagnostic
    fn from_node_diagnostic(
        intern: &'a BnyInterner,
        diag: &NodeDiagnostic,
        merged: Option<usize>,
    ) -> Self {
        match diag {
            NodeDiagnostic::InvalidId { id, parent } => Self {
                primary_id: merged
                    .map(|_| "diag-node-invalid-id.label-merged")
                    .unwrap_or_else(|| "diag-node-invalid-id.label"),
                message_id: "diag-node-invalid-id",
                context_id: Some(
                    parent
                        .map(|_| "label-in-node")
                        .unwrap_or_else(|| "label-in-node.root"),
                ),
                arguments: Some(bny_i18n::args![
                    "id" => intern.resolve(*id),
                    "merged" => merged.unwrap_or(0),
                    "parent" => parent.map(|p|intern.resolve(p)),
                ]),
                ..Default::default()
            },
        }
    }

    fn from_occurrence_diagnostic(
        intern: &'a BnyInterner,
        diag: &OccurrenceDiagnostic,
        merged: Option<usize>,
    ) -> Self {
        match diag {
            // missing occurrence entirely
            OccurrenceDiagnostic::Missing { id, parent, .. } => Self {
                primary_id: merged
                    .map(|_| "diag-occurrence-missing.label-merged")
                    .unwrap_or_else(|| "diag-occurrence-missing.label"),
                message_id: "diag-occurrence-missing",
                context_id: Some(
                    parent
                        .map(|_| "label-in-node")
                        .unwrap_or_else(|| "label-in-node.root"),
                ),
                arguments: Some(bny_i18n::args![
                    "id" => id.map(|i|intern.resolve(i)),
                    "merged" => merged.unwrap_or(0),
                    "parent" => parent.map(|p|intern.resolve(p)),
                ]),
                ..Default::default()
            },
            // invalid occurrence
            // TODO: More specific occurrence *kind* errors
            OccurrenceDiagnostic::Invalid { id, parent, .. } => Self {
                primary_id: merged
                    .map(|_| "diag-occurrence-invalid.label-merged")
                    .unwrap_or_else(|| "diag-occurrence-invalid.label"),
                message_id: "diag-occurrence-invalid",
                context_id: Some(
                    parent
                        .map(|_| "label-in-node")
                        .unwrap_or_else(|| "label-in-node.root"),
                ),
                arguments: Some(bny_i18n::args![
                    "id" => intern.resolve(*id),
                    "merged" => merged.unwrap_or(0),
                    "parent" => parent.map(|p|intern.resolve(p)),
                ]),
                ..Default::default()
            },
        }
    }
}
