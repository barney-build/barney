// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Diagnostics used by bny_schema

use bny_diag::BnyDiagnostic;
use bny_syntax::StringId;

use crate::BnyValueType;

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

    OccurrenceRangeMismatch {
        id: Option<StringId>,
        min: usize,
        max: usize,
        occurs: usize,
    },

    OccurrenceExactMismatch {
        id: Option<StringId>,
        exact: usize,
        occurs: usize,
    },

    OccurrenceMaxExceeded {
        id: Option<StringId>,
        max: usize,
        occurs: usize,
    },

    OccurrenceMinUnmet {
        id: Option<StringId>,
        min: usize,
        occurs: usize,
    },
}

#[derive(Debug, Clone)]
pub enum SchemaDiagnostic {
    SyntaxError(bny_syntax::SyntaxError),

    /// Property specific diagnostic
    Property(PropertyDiagnostic),

    /// Argument specific diagnostic
    Argument(ArgumentDiagnostic),

    /// Node specific diagnostic
    Node(NodeDiagnostic),
}

impl BnyDiagnostic for SchemaDiagnostic {}
