// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Making diagnostics *usable* in Barney

use bny_diag::{DiagnosticLabel, Span, SpanRole};
use bny_i18n::{LocalisationResource, Location, langid};
use bny_schema::{NodeDiagnostic, SchemaDiagnostic};
use bny_syntax::{BnyInterner, SyntaxError};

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
    );
}

impl ReadableDiagnostic for SchemaDiagnostic {
    fn as_readable_diagnostic<'a>(
        &self,
        bundle: &LocalisationResource,
        intern: &BnyInterner,
        sink: &mut impl ReadableDiagnosticSink,
        spans: impl Iterator<Item = &'a DiagnosticLabel>,
    ) {
        match self {
            SchemaDiagnostic::SyntaxError(syntax_error) => {
                syntax_error.as_readable_diagnostic(bundle, intern, sink, spans)
            }
            SchemaDiagnostic::Node(node_diagnostic) => {
                node_diagnostic.as_readable_diagnostic(bundle, intern, sink, spans)
            }
            _ => {}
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

impl ReadableDiagnostic for NodeDiagnostic {
    fn as_readable_diagnostic<'a>(
        &self,
        bundle: &LocalisationResource,
        intern: &BnyInterner,
        sink: &mut impl ReadableDiagnosticSink,
        spans: impl Iterator<Item = &'a DiagnosticLabel>,
    ) {
        let args = match self {
            NodeDiagnostic::InvalidId { id } => PackedRenderer {
                message_id: "diag-node-invalid-id",
                arguments: Some(&bny_i18n::args![
                    "id" => intern.resolve(*id)
                ]),
                ..Default::default()
            },
            _ => PackedRenderer {
                message_id: "please implement me",
                ..Default::default()
            },
        };

        sink.set_message(&bundle.fmt_id(args.message_id, args.arguments));
        if let Some(note) = args.note_id {
            sink.push_note(&bundle.fmt_id(note, args.arguments));
        }
        if let Some(help) = args.help_id {
            sink.push_help(&bundle.fmt_id(help, args.arguments));
        }

        for span in spans {
            let text = match span.role {
                SpanRole::Primary => Some(bundle.fmt_id(args.primary_id, args.arguments)),
                SpanRole::Secondary => args.secondary_id.map(|p| bundle.fmt_id(p, args.arguments)),
                SpanRole::Context => args.context_id.map(|p| bundle.fmt_id(p, args.arguments)),
            };
            sink.push_span(text, span.span, span.role);
        }
    }
}

/// Easy conversion
#[derive(Debug)]
struct PackedRenderer<'a> {
    arguments: Option<&'a bny_i18n::Args<'a>>,
    message_id: &'static str,
    note_id: Option<&'static str>,
    help_id: Option<&'static str>,
    primary_id: &'static str,
    secondary_id: Option<&'static str>,
    context_id: Option<&'static str>,
}

impl<'a> Default for PackedRenderer<'a> {
    fn default() -> Self {
        Self {
            arguments: Default::default(),
            message_id: Default::default(),
            note_id: Default::default(),
            help_id: Default::default(),
            primary_id: "label-here",
            secondary_id: Default::default(),
            context_id: Default::default(),
        }
    }
}
