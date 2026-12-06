// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

use std::process;

use bny_i18n::{LocalisationResource, Location, langid};
use clap::command;
use cli::{AppError, compile};
use tokio::runtime;

/// Guarded main to enable future workers without bricking the
/// architecture.
fn main() {
    // TODO: Slightly more graceful init of tokio please
    let rt = runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();

    // Run internal async enabled runtime
    rt.block_on(async move { priv_async_main().await });
}

/// Main entry point
async fn priv_async_main() {
    let bundle = LocalisationResource::new(Location::Builtin {
        id: langid!("en-GB"),
        data: include_str!("../../locales/en-GB/bny_cli.ftl"),
    })
    .expect("Unable to load fallback translations");

    let matches = command!()
        .subcommand(compile::command(&bundle))
        .propagate_version(true)
        .subcommand_required(true)
        .arg_required_else_help(true)
        .get_matches();

    let result: Result<(), AppError> = match matches.subcommand() {
        Some((compile::NAME, args)) => compile::process(&bundle, args).await.map_err(Into::into),
        _ => unreachable!("all CLI names handled o_O"),
    };

    // TODO: capture intended failure code from decorated error
    if let Err(e) = result {
        eprintln!("{e:?}");
        process::exit(cli::ExitCode::Abnormal.into())
    }
}
