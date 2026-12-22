// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Session APIs for a target Barney project

mod manager;
mod message;
mod proxy;
mod streaming;

pub use message::{Callback, RegistrationStatus};
pub use streaming::EventQueue;

use std::{fmt::Debug, io, path::PathBuf};

use bny_diag::DiagnosticQueue;
use crossbeam_channel::SendError;
use thiserror::Error;
use tracing::trace;

use crate::{
    Diagnostic, Operation, Project, operations,
    session::{
        self, manager::SessionManager, message::ControlMessage, proxy::SessionProxy,
        streaming::EventStream,
    },
};

/// Core barney error types
#[derive(Debug, Error)]
pub enum Error {
    #[error("threading: {0}")]
    Thread(#[from] io::Error),

    #[error("control message: {0}")]
    Submit(#[from] SendError<ControlMessage>),

    #[error("session manager: {0}")]
    Session(#[from] session::manager::Error),

    #[error("stream: {0}")]
    Stream(#[from] streaming::Error),
}

/// A Barney session is tied to a specific project configuration
#[derive(Debug)]
pub struct Session {
    _project: Project,
    diagnostics: DiagnosticQueue<Diagnostic>,

    stream: EventStream,
    proxy: SessionProxy,
}

impl Session {
    /// Protected constructor for a barney session
    pub(super) fn new() -> Result<Self, Error> {
        trace!("Session initialised with scratch project");

        let proxy = SessionManager::run()?;

        Ok(Self {
            _project: Project::default(),
            diagnostics: DiagnosticQueue::new(),
            stream: EventStream::new(),
            proxy,
        })
    }

    // Submit an operation to the control thread
    fn submit<CB>(
        &self,
        operation: Operation,
        callback: CB,
    ) -> Result<(), SendError<ControlMessage>>
    where
        CB: FnOnce(RegistrationStatus) + Send + 'static,
    {
        self.proxy.send(ControlMessage::RegisterOperation {
            operation,
            callback: Callback(Box::new(callback)),
        })
    }

    /// Clone the event queue for subscribing to events
    pub fn events(&mut self) -> Result<EventQueue, Error> {
        self.stream.reader().map_err(Error::Stream)
    }

    /// compile a set of incoming paths
    #[tracing::instrument]
    pub fn compile<'a, I>(&'a self, paths: I) -> operations::CompileBuilder<'a>
    where
        I: IntoIterator + Debug,
        I::Item: Into<PathBuf>,
    {
        operations::compile(self, paths)
    }
}

pub struct PendingOperation<'a> {
    pub(crate) operation: Operation,
    pub(crate) session: &'a Session,
}

impl<'a> PendingOperation<'a> {
    pub fn run<CB>(self, callback: CB) -> Result<(), Error>
    where
        CB: FnOnce(RegistrationStatus) + Send + 'static,
    {
        self.session.stream.send(crate::Event::TestEvent {
            id: format!("you asked me to do a: {:?}", self.operation),
        })?;
        let Self { operation, session } = self;
        Ok(session.submit(operation, callback)?)
    }
}
