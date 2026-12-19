// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Compiler for `.bny` files, multi-crate unification

use bny_recipe::context::{self, BnyContext};
use thiserror::Error;

use crate::Session;

#[derive(Debug, Error)]
pub enum Error {
    #[error("context: {0}")]
    Context(#[from] context::Error),
}

/// Wrap the various bny crates to perform compilation of recipes
/// into binary units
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
}
