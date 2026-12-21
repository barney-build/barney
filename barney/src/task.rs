// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Task tracking for easy reporting

/// TaskId encapsulation
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TaskId(u64);

/// Basic task abstraction for reporting
/// Individual implementations are free to order as they please
/// as long as they can yield updates and queryable information
pub enum TaskKind {
    CompileRecipe,
}

/// The task registry is shared between operations
#[derive(Debug)]
pub(crate) struct Registry {}

impl Registry {
    // Return a newly initialised task registry
    pub fn new() -> Self {
        Self {}
    }
}
