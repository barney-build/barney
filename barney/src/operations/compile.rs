// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Compiler for `.bny` files, multi-crate unification

use bny_recipe::context::BnyContext;
use std::fmt::Debug;
use thiserror::Error;

use crate::operations::Context;

pub(super) mod builder {
    use std::path::PathBuf;

    use bny_recipe::context::BnyContext;

    use crate::{
        Operation, OperationError,
        operations::{Context, Kind},
    };

    /// Build up a compile command
    pub struct CompileBuilder {
        targets: Vec<PathBuf>,
        context: Context,
        mode: super::Mode,
    }

    pub(crate) fn compile<I>(context: Context, paths: I) -> CompileBuilder
    where
        I: IntoIterator,
        I::Item: Into<PathBuf>,
    {
        CompileBuilder {
            context,
            targets: paths.into_iter().map(|i| i.into()).collect::<Vec<_>>(),
            mode: super::Mode::default(),
        }
    }

    impl CompileBuilder {
        /// Only allow validation
        pub fn validate_only(self) -> Self {
            Self {
                mode: super::Mode::Validate,
                ..self
            }
        }

        /// Finish building the compile command
        pub fn finish(self) -> Result<Operation, OperationError> {
            let compiler = super::Compile {
                bny: BnyContext::new().map_err(|e| OperationError::Compile(e.into()))?,
                mode: self.mode,
            };
            let res = Operation {
                context: self.context,
                kind: Kind::Compile(compiler),
            };
            Ok(res)
        }
    }
}

// Right now we lock down to validation only
#[derive(Default, Debug, Clone)]
enum Mode {
    #[default]
    Validate,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("recipe: {0}")]
    Context(#[from] bny_recipe::context::Error),
}

/// Wrap the various bny crates to perform compilation of recipes
/// into binary units
#[derive(Debug)]
pub struct Compile {
    bny: BnyContext,
    mode: Mode,
}

impl Compile {
    /// Run and consume the compile command
    pub(super) fn run(self, _context: Context) {
        tracing::error!("not implemented")
    }
}
