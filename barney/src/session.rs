// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Session APIs for a target Barney project

use std::fmt::Debug;

use bny_diag::DiagnosticQueue;
use crossbeam_channel::{Sender, bounded};
use thiserror::Error;
use tracing::trace;

use crate::{Compiler, Diagnostic, Event, Project, compiler, events::EventQueue};

/// Core barney error types
#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    Compiler(#[from] compiler::Error),
}

/// A Barney session is tied to a specific project configuration
#[derive(Debug)]
pub struct Session {
    _project: Project,
    // TODO: Adapt to BarneyDiagnostic
    _diagnostics: DiagnosticQueue<Diagnostic>,

    // private send handle
    _send: Sender<Event>,
    recv: EventQueue,
}

impl Session {
    /// Protected constructor for a barney session
    pub(super) fn new() -> Self {
        trace!("Session initialised with scratch project");
        let (_send, recv) = bounded(512);
        Self {
            _project: Project::default(),
            _diagnostics: DiagnosticQueue::new(),
            _send,
            recv,
        }
    }

    /// Clone the event queue for subscribing to events
    pub fn events(&self) -> EventQueue {
        self.recv.clone()
    }

    /// compile a set of incoming paths
    #[tracing::instrument]
    pub fn compile<'a, I>(&'a mut self, paths: I) -> Result<Compiler<'a>, Error>
    where
        I: IntoIterator + Debug,
        I::Item: AsRef<str>,
    {
        let mut compiler = Compiler::new(self)?;
        for path in paths.into_iter() {
            compiler.push_source(path.as_ref())?;
        }
        Ok(compiler)
    }
}
