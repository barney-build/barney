// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Session APIs for a target Barney project

use std::{
    fmt::Debug,
    path::PathBuf,
    sync::{Arc, RwLock},
};

use bny_diag::DiagnosticQueue;
use crossbeam_channel::{Sender, bounded};
use thiserror::Error;
use tracing::trace;

use crate::{
    Diagnostic, Event, Project,
    compiler::{self, builder::CompileBuilder},
    events::EventQueue,
    operation::OperationContext,
};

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
    diagnostics: Arc<RwLock<DiagnosticQueue<Diagnostic>>>,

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
            diagnostics: Arc::new(RwLock::new(DiagnosticQueue::new())),
            _send,
            recv,
        }
    }

    // create context for an operation
    fn context(&self) -> OperationContext {
        OperationContext {
            events: self.recv.clone(),
            diagnostics: self.diagnostics.clone(),
        }
    }

    /// Clone the event queue for subscribing to events
    pub fn events(&self) -> EventQueue {
        self.recv.clone()
    }

    /// compile a set of incoming paths
    #[tracing::instrument]
    pub fn compile<I>(&self, paths: I) -> CompileBuilder
    where
        I: IntoIterator + Debug,
        I::Item: Into<PathBuf>,
    {
        compiler::builder::compile(self.context(), paths)
    }
}
