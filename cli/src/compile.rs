// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Compile command

use std::{io, time::Duration};

use bny_i18n::LocalisationResource;
use clap::{Arg, ArgAction, ArgMatches, Command};
use ratatui::{DefaultTerminal, Frame, style::Style, text::Line, widgets::Widget};
use thiserror::Error;
use tokio::{sync::mpsc::error::SendError, time::sleep};

use crate::ui::{self, ControlFlow, TUI, UpdatePayload};

#[derive(Debug, Error)]
pub enum Error {
    #[error("could not load configuration file: {0}")]
    ConfigurationFile(io::Error),

    #[error(transparent)]
    UI(#[from] ui::Error),

    #[error("proxy ui: {0}")]
    Proxy(#[from] SendError<CompileMessage>),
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

enum Status {
    Loading,
}

struct AppState<'a> {
    bundle: &'a LocalisationResource,
    status: Status,
}

#[derive(Clone, Debug)]
pub enum CompileMessage {
    AddText(String),
    End,
}

fn update_ui(
    _state: &mut AppState,
    term: &mut DefaultTerminal,
    payload: UpdatePayload<CompileMessage>,
) -> Result<ControlFlow, io::Error> {
    let UpdatePayload::Message(msg) = payload;

    match msg {
        CompileMessage::AddText(msg) => {
            term.insert_before(1, |f| {
                Line::from(format!(" ✓ {msg}"))
                    .style(Style::default().italic())
                    .render(*f.area(), f)
            })?;
        }
        CompileMessage::End => return Ok(ControlFlow::Exit),
    }

    Ok(ControlFlow::Continue)
}

fn render_ui(state: &AppState, frame: &mut Frame) -> Result<(), io::Error> {
    let status = match state.status {
        Status::Loading => state.bundle.fmt_id("console-compile-status", None),
    };
    let text = Line::raw(status).style(Style::default().dim());
    frame.render_widget(text, frame.area());
    Ok(())
}

/// `compile` entry point
pub async fn process(bundle: &LocalisationResource, args: &ArgMatches) -> Result<(), Error> {
    let paths = args
        .get_many::<String>("file")
        .unwrap_or_default()
        .map(|a| a.as_str());

    let mut ui = TUI::new(
        1,
        &update_ui,
        &render_ui,
        AppState {
            bundle,
            status: Status::Loading,
        },
    );

    let proxy = ui.proxy();
    let (ui_res, work_res) = tokio::join!(ui.run(), async move {
        for p in paths.into_iter() {
            proxy.send(CompileMessage::AddText(p.to_owned()))?;
            sleep(Duration::from_millis(500)).await;
        }
        proxy.send(CompileMessage::End)?;

        Ok::<(), Error>(())
    });

    ui_res?;
    work_res?;

    Ok(())
}
