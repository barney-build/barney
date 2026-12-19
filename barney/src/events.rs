// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Event notifications for subscribed consumers

use crossbeam_channel::Receiver;

use crate::{TaskId, diagnostics};

// EventQueue as used for pushing events to clients
pub type EventQueue = Receiver<Event>;

/// A task based update
#[derive(Debug, Clone, Copy)]
pub enum TaskEvent {
    Begin(TaskId),
    End(TaskId),
    Update(TaskId),
}

// The event that took place
#[derive(Debug, Clone, Copy)]
pub enum Event {
    /// A task based event
    Task(TaskEvent),

    /// New diagnostic emitted
    Diagnostic(diagnostics::Id),
}
