// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Event notifications for subscribed consumers

use crate::{TaskId, diagnostics};

/// A task based update
#[derive(Debug, Clone, Copy)]
pub enum TaskEvent {
    Begin(TaskId),
    End(TaskId),
    Update(TaskId),
}

// The event that took place
#[derive(Debug, Clone)]
pub enum Event {
    /// A task based event
    Task(TaskEvent),

    /// New diagnostic emitted
    Diagnostic(diagnostics::Id),

    // Simple backend testing event
    TestEvent {
        id: String,
    },
}
