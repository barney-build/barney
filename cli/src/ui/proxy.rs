// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! UI proxy type for async goodness

use tokio::sync::mpsc::{UnboundedSender, error::SendError};

/// Allow implementations to decide when to exit
#[derive(Debug, Default, Clone, Copy)]
pub enum ControlFlow {
    #[default]
    Continue,

    /// exit loop
    Exit,
}

/// Simplistic UI proxy type
#[derive(Debug, Clone)]
pub struct UiProxy<Msg>
where
    Msg: Send + Sync,
{
    tx: UnboundedSender<Msg>,
}

impl<Msg> UiProxy<Msg>
where
    Msg: Send + Sync,
{
    /// Send a message to the proxy origin
    pub fn send(&self, message: Msg) -> Result<(), SendError<Msg>> {
        self.tx.send(message)
    }

    /// Construct a new UiProxy (internal)
    pub(super) fn new(tx: UnboundedSender<Msg>) -> Self {
        Self { tx }
    }
}
