// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Task tracking for easy reporting

use std::{
    collections::HashMap,
    sync::{
        RwLock,
        atomic::{AtomicU64, Ordering},
    },
};

use crate::{Operation, operations, task::Error};

#[derive(Debug)]
struct OperationContext {
    _op: operations::Operation,
}

/// The task registry is shared between operations
#[derive(Debug)]
pub(crate) struct Registry {
    operations: RwLock<HashMap<operations::Id, OperationContext>>,
    next_id: AtomicU64,
}

impl Registry {
    // Return a newly initialised task registry
    pub fn new() -> Self {
        Self {
            operations: RwLock::new(HashMap::new()),
            next_id: AtomicU64::new(1),
        }
    }

    /// Register an operation with the registry
    pub fn register_operation(&self, op: Operation) -> Result<operations::Id, Error> {
        let mut guard = self
            .operations
            .write()
            .map_err(|_| Error::RegistrationFailed)?;

        let res = self.next_id.fetch_add(1, Ordering::Relaxed);
        let id = operations::Id(res);

        guard.insert(id, OperationContext { _op: op });

        Ok(id)
    }
}
