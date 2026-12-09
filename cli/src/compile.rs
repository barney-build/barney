// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Compile command

use std::io;

use ansi_to_tui::IntoText;
use barney::diagnostics::{self, ReadableDiagnostic};
use bny_i18n::LocalisationResource;
use bny_recipe::context::{BnyContext, ValidationError};
use clap::{Arg, ArgAction, ArgMatches, Command};
use ratatui::{DefaultTerminal, Frame, style::Style, text::Line, widgets::Widget};
use thiserror::Error;
use tokio::{fs, sync::mpsc::error::SendError};

use crate::{
    ariadne_diagnostics::AriadneDiagnostics,
    ui::{self, ControlFlow, TUI, UiProxy, UpdatePayload},
};

#[derive(Debug, Error)]
pub enum Error {
    #[error("could not load configuration file: {0}")]
    ConfigurationFile(io::Error),

    #[error(transparent)]
    UI(#[from] ui::Error),

    #[error("proxy ui: {0}")]
    Proxy(#[from] SendError<CompileMessage>),

    #[error("recipe context: {0}")]
    Recipe(#[from] bny_recipe::context::Error),

    #[error("I/O error: {0}")]
    IO(#[from] io::Error),

    #[error("validation: {0}")]
    Validation(#[from] ValidationError),

    #[error("localisation: {0}")]
    Localisation(#[from] bny_i18n::Error),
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
    AddDiagnostic(Vec<u8>),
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
        CompileMessage::AddDiagnostic(msg) => {
            let cleansed = String::from_utf8_lossy_owned(msg).into_text().unwrap();
            term.insert_before(cleansed.height() as u16, |f| cleansed.render(*f.area(), f))?;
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

async fn process_items(
    proxy: &UiProxy<CompileMessage>,
    paths: impl IntoIterator<Item = &str>,
) -> Result<(), Error> {
    let diagnostics_bundle: LocalisationResource = diagnostics::locale_bundle()?;

    for path in paths {
        let mut ctx = BnyContext::new()?;
        let contents = fs::read_to_string(path).await?;
        let doc = ctx.document(contents);
        let _: bny_recipe::context::ValidatedDocument<'_> = ctx.validate(doc);
        proxy.send(CompileMessage::AddText(format!("loaded {path}")))?;

        for item in ctx.sink().iter() {
            let mut builder =
                AriadneDiagnostics::new(bny_diag::Severity::Error, item.span(ctx.sink()));
            item.datum(ctx.sink()).as_readable_diagnostic(
                &diagnostics_bundle,
                ctx.interner(),
                &mut builder,
                item.labels(ctx.sink()),
            );
            let report = builder.report();
            let mut output: Vec<u8> = Vec::new();
            let mut cache = ("", ariadne::Source::from(ctx.contents(doc)));
            report.write(&mut cache, &mut output)?;

            proxy.send(CompileMessage::AddDiagnostic(output))?;
        }
    }
    proxy.send(CompileMessage::End)?;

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
    let (ui_res, work_res) = tokio::join!(ui.run(), process_items(&proxy, paths.into_iter()));

    ui_res?;
    work_res?;

    Ok(())
}
