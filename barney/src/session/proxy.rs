// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Session API proxy

use std::thread::JoinHandle;

use crossbeam_channel::SendError;

use crate::session::{
    manager::{ControlSend, StopSend},
    message::ControlMessage,
};

#[derive(Debug)]
pub(super) struct SessionProxy {
    pub(super) handle: Option<JoinHandle<()>>,
    pub(super) send: ControlSend,
    pub(super) stop: Option<StopSend>,
}

impl Drop for SessionProxy {
    fn drop(&mut self) {
        // forcibly + gracefully await ending of session
        let _ = self.stop.take();
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

impl SessionProxy {
    // Send a message to the session manager
    pub(super) fn send(&self, msg: ControlMessage) -> Result<(), SendError<ControlMessage>> {
        self.send.send(msg)
    }
}
