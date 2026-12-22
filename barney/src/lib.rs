// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! The core Barney API

pub mod diagnostics;

mod project;
pub use project::Project;

mod session;
pub use session::{Error, Session};

use bny_diag::BnyDiagnostic;
use bny_schema::SchemaDiagnostic;

mod events;
pub use events::{Event, TaskEvent};
pub use session::EventQueue;

mod task;
pub use task::{TaskId, TaskKind};

mod operations;
pub use operations::Operation;

pub struct Barney {}

impl Barney {
    /// Create a new scratch session for building/creation
    pub fn scratch() -> Result<Session, Error> {
        Session::new()
    }
}

/// Encapsulates all diagnostics encountered in Barney
#[derive(Debug, Clone)]
pub enum Diagnostic {
    /// Schema based diagnostics
    Schema(SchemaDiagnostic),
}

impl BnyDiagnostic for Diagnostic {}
