// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Session APIs for a target Barney project

mod manager;
mod message;
mod proxy;

pub use message::{Callback, RegistrationStatus};

use std::{fmt::Debug, io, path::PathBuf};

use bny_diag::DiagnosticQueue;
use crossbeam_channel::{SendError, Sender, bounded};
use thiserror::Error;
use tracing::trace;

use crate::{
    Diagnostic, Event, Operation, Project,
    events::EventQueue,
    operations,
    session::{self, manager::SessionManager, message::ControlMessage, proxy::SessionProxy},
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
}

/// A Barney session is tied to a specific project configuration
#[derive(Debug)]
pub struct Session {
    _project: Project,
    diagnostics: DiagnosticQueue<Diagnostic>,

    proxy: SessionProxy,
    send: Sender<Event>,
    recv: EventQueue,
}

impl Session {
    /// Protected constructor for a barney session
    pub(super) fn new() -> Result<Self, Error> {
        trace!("Session initialised with scratch project");

        let (send, recv) = bounded(512);
        let proxy = SessionManager::run()?;

        Ok(Self {
            _project: Project::default(),
            diagnostics: DiagnosticQueue::new(),
            send,
            recv,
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
    pub fn events(&self) -> EventQueue {
        self.recv.clone()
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
        let Self { operation, session } = self;
        Ok(session.submit(operation, callback)?)
    }
}
