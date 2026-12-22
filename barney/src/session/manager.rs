// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Internal session management

use std::{
    io,
    sync::Arc,
    thread::{self},
};

use crossbeam_channel::{Receiver, Sender, bounded, select_biased, unbounded};
use thiserror::Error;
use tracing::{error, info};

use crate::{
    session::{
        message::{ControlMessage, RegistrationStatus},
        proxy::SessionProxy,
    },
    task,
};

pub type ControlRecv = Receiver<ControlMessage>;
pub type ControlSend = Sender<ControlMessage>;
pub type StopSend = Sender<()>;
pub type StopRecv = Receiver<()>;

/// Session manager backend
#[derive(Debug)]
pub(super) struct SessionManager {
    registry: task::Registry,
}

/// Session management errors
#[derive(Debug, Error)]
pub enum Error {
    #[error("thread: {0}")]
    Thread(#[from] io::Error),
}

impl SessionManager {
    /// Construct a new SessionManager
    fn new() -> Arc<SessionManager> {
        Arc::new(Self {
            registry: task::Registry::new(),
        })
    }

    /// Run a newly allocated session manager
    pub(super) fn run() -> Result<SessionProxy, Error> {
        let manager = Self::new();

        let (send, recv) = unbounded();
        let (stop_send, stop_recv) = bounded(0);
        let handle = thread::Builder::new()
            .name("barney-session-manager".into())
            .spawn(move || manager.main_loop(recv, stop_recv))
            .map_err(Error::Thread)?;
        Ok(SessionProxy {
            handle: Some(handle),
            stop: Some(stop_send),
            send,
        })
    }

    // instance private main loop
    fn main_loop(&self, recv: ControlRecv, stop: StopRecv) {
        loop {
            select_biased! {
                recv(stop) -> _ => {
                    info!("Stopping execution");
                    break;
                }
                recv(recv) -> msg => {
                    match msg {
                        Ok(msg) => self.control_message(msg),
                        Err(e) => error!("error: {e:?}"),
                    }
                }
            }
        }
    }

    #[tracing::instrument]
    fn control_message(&self, msg: ControlMessage) {
        match msg {
            ControlMessage::RegisterOperation {
                operation,
                callback,
            } => {
                // TODO: Allow registry to consume the callback until execution or failure
                match self.registry.register_operation(operation) {
                    Ok(id) => callback.invoke(RegistrationStatus::Success(id)),
                    Err(_) => callback.invoke(RegistrationStatus::Failure),
                }
            }
        }
    }
}
