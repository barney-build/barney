// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Session APIs for a target Barney project

use bny_diag::DiagnosticQueue;
use crossbeam_channel::{Sender, bounded};

use crate::{Diagnostic, Event, Project, events::EventQueue};

/// A Barney session is tied to a specific project configuration
pub struct Session {
    _project: Project,
    // TODO: Adapt to BarneyDiagnostic
    _diagnostics: DiagnosticQueue<Diagnostic>,

    // private send handle
    _send: Sender<Event>,
    recv: EventQueue,
}

impl Session {
    /// Protected constructor for a barney session
    pub(super) fn new() -> Self {
        let (_send, recv) = bounded(512);
        Self {
            _project: Project::default(),
            _diagnostics: DiagnosticQueue::new(),
            _send,
            recv,
        }
    }

    /// Clone the event queue for subscribing to events
    pub fn events(&self) -> EventQueue {
        self.recv.clone()
    }
}
