// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Diagnostics used by bny_schema

use bny_diag::BnyDiagnostic;
use bny_syntax::StringId;

use crate::{BnyValueType, OccurrenceKind};

#[derive(Debug, Clone)]
pub enum PropertyDiagnostic {
    /// Expected type blahblah
    InvalidType {
        expected: BnyValueType,
        node: StringId,
    },

    /// Required property of any name
    MissingWildcard { node: StringId },

    /// Missing property
    Missing { id: StringId, node: StringId },

    /// Invalid ID / unrecognised property
    InvalidId { id: StringId, node: StringId },
}

#[derive(Debug, Clone)]
pub enum ArgumentDiagnostic {
    /// Invalid type for the rules at slot `positition`
    InvalidType {
        position: usize,
        expected: BnyValueType,

        node: StringId,
    },

    /// Missing argument
    Missing { position: usize, node: StringId },

    /// Illegal use of unspecified argument position
    InvalidPosition { position: usize, node: StringId },
}

#[derive(Debug, Clone)]
pub enum NodeDiagnostic {
    /// Invalid / illegal ID
    InvalidId {
        id: StringId,
        parent: Option<StringId>,
    },
}

#[derive(Debug, Clone)]
pub enum OccurrenceDiagnostic {
    Missing {
        /// name or wildcard accept
        id: Option<StringId>,

        /// parent or root document
        parent: Option<StringId>,

        /// the exact matching rule
        kind: OccurrenceKind,
    },
    Invalid {
        id: StringId,

        parent: Option<StringId>,

        kind: OccurrenceKind,
    },
}

impl BnyDiagnostic for OccurrenceDiagnostic {}

#[derive(Debug, Clone)]
pub enum SchemaDiagnostic {
    SyntaxError(bny_syntax::SyntaxError),

    /// Property specific diagnostic
    Property(PropertyDiagnostic),

    /// Argument specific diagnostic
    Argument(ArgumentDiagnostic),

    /// Node specific diagnostic
    Node(NodeDiagnostic),

    Occurrence(OccurrenceDiagnostic),
}

impl BnyDiagnostic for SchemaDiagnostic {}
