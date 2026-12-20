// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

use barney::EventQueue;
use thiserror::Error;
use tokio::task::spawn_blocking;

use crate::ui::UiProxy;

mod ariadne_diagnostics;
pub mod compile;
pub mod ui;

// TODO: Add proper codes for our app xD
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitCode {
    Normal = 0,
    Abnormal,
}

impl From<ExitCode> for i32 {
    fn from(val: ExitCode) -> Self {
        val as i32
    }
}

#[derive(Debug, Error)]
pub enum AppError {
    #[error(transparent)]
    Compile(#[from] compile::Error),
}

/// Pipe events from barney backend into our TUI
pub(crate) fn pipe_barney_events<Msg>(proxy: UiProxy<Msg>, events: EventQueue)
where
    Msg: Send + Sync + From<barney::Event> + 'static,
{
    spawn_blocking(move || {
        for event in events.iter() {
            if proxy.send(event.into()).is_err() {
                break;
            }
        }
    });
}
