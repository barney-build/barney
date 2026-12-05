// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Syntax helpers / errors

mod arg;
pub use arg::BnyArgument;
mod prop;
use bny_diag::BnyDiagnostic;
pub use prop::BnyProperty;

mod interner;
pub use interner::{BnyInterner, StringId};

mod spec;
pub use spec::BnySpec;

mod tree;
use thiserror::Error;
pub use tree::{BnyArgumentRef, BnyNodeRef, BnyPropertyRef, BnyTree};
mod value;
pub use value::ProcessedValue;

mod symbol;
pub use symbol::*;

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    Kdl(#[from] kdl::KdlError),
}

#[derive(Debug, Clone)]
pub enum SyntaxError {
    Kdl(kdl::KdlError),
}

impl BnyDiagnostic for SyntaxError {}
