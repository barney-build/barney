// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Compiler for `.bny` files, multi-crate unification

use std::{fmt::Debug, path::PathBuf};

pub(super) mod builder {
    use std::path::PathBuf;

    use crate::{Operation, Session, session::PendingOperation};

    /// Build up a compile command
    pub struct CompileBuilder<'a> {
        targets: Vec<PathBuf>,
        mode: super::Mode,
        session: &'a Session,
    }

    pub(crate) fn compile<'a, I>(session: &'a Session, paths: I) -> CompileBuilder<'a>
    where
        I: IntoIterator,
        I::Item: Into<PathBuf>,
    {
        CompileBuilder {
            session,
            targets: paths.into_iter().map(|i| i.into()).collect::<Vec<_>>(),
            mode: super::Mode::default(),
        }
    }

    impl<'a> CompileBuilder<'a> {
        /// Only allow validation
        pub fn validate_only(self) -> Self {
            Self {
                mode: super::Mode::Validate,
                ..self
            }
        }

        /// Finish building the compile command
        pub fn finish(self) -> PendingOperation<'a> {
            let Self {
                targets,
                mode,
                session,
            } = self;
            let operation = Operation::Compile(super::Payload {
                _targets: targets,
                _mode: mode,
            });
            PendingOperation { operation, session }
        }
    }
}

// Right now we lock down to validation only
#[derive(Default, Debug, Clone)]
enum Mode {
    #[default]
    Validate,
}

#[derive(Debug, Clone)]
pub struct Payload {
    _mode: Mode,
    _targets: Vec<PathBuf>,
}
