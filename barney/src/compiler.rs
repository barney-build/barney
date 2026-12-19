// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Compiler for `.bny` files, multi-crate unification

use crate::Session;
use bny_recipe::context::{self, BnyContext};
use std::fmt::Debug;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("context: {0}")]
    Context(#[from] context::Error),
}

/// Wrap the various bny crates to perform compilation of recipes
/// into binary units
#[derive(Debug)]
pub struct Compiler<'a> {
    _session: &'a Session,
    _context: BnyContext,
}

impl<'a> Compiler<'a> {
    pub(super) fn new(owner: &'a Session) -> Result<Self, Error> {
        let compiler = Compiler {
            _session: owner,
            _context: BnyContext::new()?,
        };
        Ok(compiler)
    }

    /// Push source to the compilation pipeline
    #[tracing::instrument]
    pub(super) fn push_source<S: AsRef<str> + Debug>(
        &mut self,
        source_path: S,
    ) -> Result<(), Error> {
        Ok(())
    }
}
