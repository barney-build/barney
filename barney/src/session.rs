// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Session APIs for a target Barney project

use std::{
    fmt::Debug,
    io,
    path::PathBuf,
    sync::Arc,
    thread::{self, JoinHandle},
    time::Duration,
};

use bny_diag::DiagnosticQueue;
use crossbeam_channel::{Receiver, SendError, Sender, bounded, unbounded};
use thiserror::Error;
use tracing::trace;

use crate::{Diagnostic, Event, Operation, Project, events::EventQueue, operations, task};

/// Core barney error types
#[derive(Debug, Error)]
pub enum Error {
    #[error("threading: {0}")]
    Thread(#[from] io::Error),

    #[error("control message: {0}")]
    Submit(#[from] SendError<ControlMessage>),
}

/// Registration callback
pub struct Callback(Box<dyn FnOnce(RegistrationStatus) + Send>);

impl Callback {
    fn invoke(self, status: RegistrationStatus) {
        (self.0)(status)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum RegistrationStatus {
    Success(operations::Id),
    Failure,
}

pub enum ControlMessage {
    End,
    RegisterOperation {
        operation: Operation,
        callback: Callback,
    },
}

/// A Barney session is tied to a specific project configuration
#[derive(Debug)]
pub struct Session {
    _project: Project,
    diagnostics: DiagnosticQueue<Diagnostic>,

    send: Sender<Event>,
    recv: EventQueue,
    registry: Arc<task::Registry>,

    ctrl_thread: Option<JoinHandle<()>>,
    ctrl_send: Sender<ControlMessage>,
}

impl Drop for Session {
    // ensure the thread's work finishes
    fn drop(&mut self) {
        if let Some(thr) = self.ctrl_thread.take() {
            // give it time to end..
            let _ = self
                .ctrl_send
                .send_timeout(ControlMessage::End, Duration::from_secs(2));
            let _ = thr.join();
        }
    }
}

impl Session {
    /// Protected constructor for a barney session
    pub(super) fn new() -> Result<Self, Error> {
        trace!("Session initialised with scratch project");
        let (send, recv) = bounded(512);

        // messaging paths
        let (ctrl_send, ctrl_recv) = unbounded();

        let registry = Arc::new(task::Registry::new());
        let our_registry = registry.clone();

        // Main work actually happens on the control thread
        let ctrl_thread = thread::Builder::new()
            .name("barney-control-thread".into())
            .spawn(move || Self::control_routine(ctrl_recv, registry))
            .map_err(Error::Thread)?;

        Ok(Self {
            _project: Project::default(),
            diagnostics: DiagnosticQueue::new(),
            send,
            recv,
            registry: our_registry,
            ctrl_thread: Some(ctrl_thread),
            ctrl_send,
        })
    }

    /// main control handling
    fn control_routine(recv: Receiver<ControlMessage>, registry: Arc<task::Registry>) {
        trace!("control routine now running");

        for msg in recv.iter() {
            match msg {
                // shutdown request
                ControlMessage::End => {
                    break;
                }
                ControlMessage::RegisterOperation {
                    operation,
                    callback,
                } => {
                    // TODO: Allow registry to consume the callback until execution or failure
                    trace!("Registering operation: {operation:?}");
                    match registry.register_operation(operation) {
                        Ok(id) => callback.invoke(RegistrationStatus::Success(id)),
                        Err(_) => callback.invoke(RegistrationStatus::Failure),
                    }
                }
            }
        }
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
        self.ctrl_send.send(ControlMessage::RegisterOperation {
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
