// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Task tracking for easy reporting

mod registry;
pub(crate) use registry::Registry;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("task registration failed")]
    RegistrationFailed,
}

/// TaskId encapsulation
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TaskId(u64);

/// Basic task abstraction for reporting
/// Individual implementations are free to order as they please
/// as long as they can yield updates and queryable information
pub enum TaskKind {
    CompileRecipe,
}
