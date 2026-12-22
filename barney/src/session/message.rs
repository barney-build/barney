// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Session message passing

use crate::{Operation, operations};
use std::fmt::Debug;

/// Registration callback
pub struct Callback(pub(super) Box<dyn FnOnce(RegistrationStatus) + Send>);

impl Debug for Callback {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Callback").finish()
    }
}

impl Callback {
    pub fn invoke(self, status: RegistrationStatus) {
        (self.0)(status)
    }
}

/// Registration/task status
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum RegistrationStatus {
    Success(operations::Id),
    Failure,
}

/// Internal control messaging
#[derive(Debug)]
pub enum ControlMessage {
    RegisterOperation {
        operation: Operation,
        callback: Callback,
    },
}
