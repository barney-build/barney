// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Compiler for `.bny` files, multi-crate unification

use bny_recipe::context::BnyContext;
use std::fmt::Debug;
use thiserror::Error;

use crate::operation::OperationContext;

pub(super) mod builder {
    use std::path::PathBuf;

    use bny_recipe::context::BnyContext;

    use crate::{
        Compiler,
        compiler::Mode,
        operation::{Operation, OperationContext, OperationKind},
    };

    /// Build up a compile command
    pub struct CompileBuilder {
        targets: Vec<PathBuf>,
        context: OperationContext,
        mode: Mode,
    }

    pub(crate) fn compile<I>(context: OperationContext, paths: I) -> CompileBuilder
    where
        I: IntoIterator,
        I::Item: Into<PathBuf>,
    {
        CompileBuilder {
            context,
            targets: paths.into_iter().map(|i| i.into()).collect::<Vec<_>>(),
            mode: Mode::default(),
        }
    }

    impl CompileBuilder {
        /// Only allow validation
        pub fn validate_only(self) -> Self {
            Self {
                mode: Mode::Validate,
                ..self
            }
        }

        /// Finish building the compile command
        fn finish(self) -> Result<Operation, super::Error> {
            let compiler = Compiler {
                bny: BnyContext::new()?,
                mode: self.mode,
            };
            let res = Operation {
                context: self.context,
                kind: OperationKind::Compile(compiler),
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
pub struct Compiler {
    bny: BnyContext,
    mode: Mode,
}

impl Compiler {
    /// Run and consume the compile command
    pub(super) fn run(self, _context: OperationContext) {
        tracing::error!("not implemented")
    }
}
