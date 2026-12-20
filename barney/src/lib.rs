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

pub mod compiler;
pub use compiler::Compiler;

mod events;
pub use events::Event;

mod task;
pub use task::{Task, TaskId};

mod operation;
pub use operation::Operation;

pub struct Barney {}

impl Barney {
    /// Create a new scratch session for building/creation
    pub fn scratch() -> Session {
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
