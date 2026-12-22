// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Session event streaming

use crossbeam_channel::{Receiver, SendError, Sender, bounded};
use thiserror::Error;

use crate::Event;

pub type EventSend = Sender<Event>;
pub type EventQueue = Receiver<Event>;

#[derive(Debug, Error)]
pub enum Error {
    #[error("send: {0}")]
    Send(#[from] SendError<Event>),

    #[error("reader already taken")]
    ReaderTaken,
}

/// EventStream is a single consumer system for barney to
/// emit updates/changes
#[derive(Debug)]
pub(super) struct EventStream {
    send: EventSend,
    recv: Option<EventQueue>,
}

impl EventStream {
    /// Construct a new event stream
    pub fn new() -> Self {
        let (send, recv) = bounded(1024);
        Self {
            send,
            recv: Some(recv),
        }
    }

    /// Send a message to the listener
    pub fn send(&self, event: Event) -> Result<(), Error> {
        self.send.send(event).map_err(Error::Send)
    }

    /// Take the reader
    pub fn reader(&mut self) -> Result<EventQueue, Error> {
        self.recv.take().ok_or(Error::ReaderTaken)
    }
}
