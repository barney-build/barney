// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Build queue entry point for Barney CLI

use std::{io, path::Path};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("could not load configuration file: {0}")]
    ConfigurationFile(io::Error),
}
// Load bootstrap config, handle emission of miette report if needed
pub async fn run_command(path: &Path) -> Result<(), Error> {
    // Ensure we have a real path firstly!
    let _path = path.canonicalize().map_err(Error::ConfigurationFile)?;

    eprintln!("Not yet implemented");
    Ok(())
}
