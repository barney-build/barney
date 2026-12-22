// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Task tracking for easy reporting

use std::collections::HashMap;

use crate::{Operation, operations};

#[derive(Debug)]
struct OperationContext {
    _op: operations::Operation,
}

/// The task registry is shared between operations
#[derive(Debug)]
pub(crate) struct Registry {
    operations: HashMap<operations::Id, OperationContext>,
    next_id: u64,
}

impl Registry {
    // Return a newly initialised task registry
    pub fn new() -> Self {
        Self {
            operations: HashMap::new(),
            next_id: 0,
        }
    }

    /// Register an operation with the registry
    pub fn register_operation(&mut self, op: Operation) -> operations::Id {
        self.next_id += 1;
        let id = operations::Id(self.next_id);
        self.operations.insert(id, OperationContext { _op: op });
        id
    }
}
