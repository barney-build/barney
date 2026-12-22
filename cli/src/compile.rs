// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Compile command

use std::io;

use barney::Barney;
use bny_i18n::LocalisationResource;
use clap::{Arg, ArgAction, ArgMatches, Command};
use ratatui::{
    DefaultTerminal, Frame,
    style::{Color, Stylize},
    text::{Line, Span},
    widgets::{Paragraph, Widget, Wrap},
};
use thiserror::Error;
use tokio::{sync::mpsc::error::SendError, task::JoinError};

use crate::{
    pipe_barney_events,
    ui::{self, ControlFlow, TUI, UpdatePayload},
};

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    UI(#[from] ui::Error),

    #[error("proxy ui: {0}")]
    Proxy(#[from] SendError<CompileMessage>),

    #[error("I/O error: {0}")]
    IO(#[from] io::Error),

    #[error("join: {0}")]
    Join(#[from] JoinError),

    #[error("barney {0}")]
    Session(#[from] barney::Error),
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

/// Manage application state (TUI)
struct AppState {}

/// push updates to the UI worker
#[derive(Clone, Debug)]
pub enum CompileMessage {
    Backend(barney::Event),
    End,
}

impl From<barney::Event> for CompileMessage {
    fn from(value: barney::Event) -> Self {
        Self::Backend(value)
    }
}

fn update_ui(
    _state: &mut AppState,
    term: &mut DefaultTerminal,
    payload: UpdatePayload<CompileMessage>,
) -> Result<ControlFlow, io::Error> {
    match payload {
        UpdatePayload::Message(msg) => match msg {
            CompileMessage::Backend(event) => {
                let label = Paragraph::new(Line::from(vec![
                    Span::from(" ▲ backend").bold(),
                    Span::from(": "),
                    Span::from(format!("{event:?}")).fg(Color::Gray).dim(),
                ]))
                .wrap(Wrap { trim: true });
                term.insert_before(label.line_count(term.size()?.width) as u16, |f| {
                    label.render(*f.area(), f);
                })?;
            }
            CompileMessage::End => {
                term.insert_before(1, |f| {
                    Paragraph::new(" ✓ all work complete")
                        .light_green()
                        .bold()
                        .render(*f.area(), f);
                })?;
                return Ok(ControlFlow::Exit);
            }
        },
    }
    Ok(ControlFlow::Continue)
}

/// Render "status bar" for now, nothing fancy
fn render_ui(_state: &AppState, _frame: &mut Frame) -> Result<(), io::Error> {
    Ok(())
}

/// `compile` entry point
pub async fn process(_bundle: &LocalisationResource, args: &ArgMatches) -> Result<(), Error> {
    let paths = args
        .get_many::<String>("file")
        .unwrap_or_default()
        .cloned()
        .collect::<Vec<String>>();

    // Create our UI
    let ui = TUI::new(1, &update_ui, &render_ui, AppState {});
    let proxy = ui.proxy();
    let runner_proxy = proxy.clone();

    // Set up barney session + dispatch to our own UI
    let mut session = Barney::scratch()?;
    pipe_barney_events(proxy.clone(), session.events()?);
    session
        .compile(paths)
        .validate_only()
        .finish()
        .run(move |_| {
            let _ = runner_proxy.send(CompileMessage::End);
        })?;

    ui.run().await?;

    Ok(())
}
