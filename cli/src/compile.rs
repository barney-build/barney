// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Compile command

use std::io;

use bny_i18n::LocalisationResource;
use clap::{Arg, ArgAction, ArgMatches, Command};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("could not load configuration file: {0}")]
    ConfigurationFile(io::Error),
}

pub const NAME: &str = "compile";

/// `compile` CLI subcomand
pub fn command(bundle: &LocalisationResource) -> Command {
    Command::new(NAME)
        .about(bundle.fmt_id("command-compile", None).to_string())
        .long_about(bundle.fmt_id("command-compile.help", None).to_string())
        .args(&[Arg::new("file")
            .required(true)
            .action(ArgAction::Append)
            .help(bundle.fmt_id("command-compile.arg_file", None).to_string())])
}

/// `compile` entry point
pub async fn process(_bundle: &LocalisationResource, args: &ArgMatches) -> Result<(), Error> {
    eprintln!("Not yet implemented - schema & diagnostics first then compile SOON (TM)");
    let paths = args
        .get_many::<String>("file")
        .unwrap_or_default()
        .map(|a| a.as_str());

    for p in paths.into_iter() {
        eprintln!("TODO: process {p}");
    }

    Ok(())
}
