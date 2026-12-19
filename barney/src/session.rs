// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Session APIs for a target Barney project

use bny_diag::DiagnosticQueue;

use crate::{Diagnostic, Project};

/// A Barney session is tied to a specific project configuration
pub struct Session {
    _project: Project,
    // TODO: Adapt to BarneyDiagnostic
    _diagnostics: DiagnosticQueue<Diagnostic>,
}

impl Session {
    pub(super) fn new() -> Self {
        Self {
            _project: Project::default(),
            _diagnostics: DiagnosticQueue::new(),
        }
    }
}
