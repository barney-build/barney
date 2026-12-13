// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Compile command

use std::io;

use ansi_to_tui::IntoText;
use ariadne::{Color, Fmt, Source};
use barney::diagnostics::{self};
use bny_i18n::LocalisationResource;
use bny_recipe::context::{BnyContext, Document, ValidationError};
use clap::{Arg, ArgAction, ArgMatches, Command};
use ratatui::{DefaultTerminal, Frame, style::Style, text::Line, widgets::Widget};
use thiserror::Error;
use tokio::{fs, sync::mpsc::error::SendError};

use crate::{
    ariadne_diagnostics::AriadneMerger,
    compile::Status::Idle,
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

/// Status bar prettiness
#[derive(Debug, Clone, Copy)]
pub enum Status {
    Idle,
    Loading { current: usize, total: usize },
}

/// Manage application state (TUI)
struct AppState<'a> {
    bundle: &'a LocalisationResource,
    status: Status,
}

/// push updates to the UI worker
#[derive(Clone, Debug)]
pub enum CompileMessage {
    AddText(String),
    AddDiagnostic(Vec<u8>),
    UpdateStatus(Status),
    End,
}

/// Map ariadne to bnycontext
struct SourceCache<'a> {
    mapped: Vec<Option<ariadne::Source<&'a str>>>,
    paths: Vec<Option<String>>,
}

impl<'a> SourceCache<'a> {
    pub fn new() -> Self {
        Self {
            mapped: vec![],
            paths: vec![],
        }
    }

    // Lazy cache
    pub fn register<'b>(&'b mut self, context: &'a BnyContext, doc: Document, path: &str) {
        let source = Source::from(context.contents(doc));
        self.mapped.resize(doc.0 + 1, None);
        self.paths.resize(doc.0 + 1, None);
        self.mapped.insert(doc.0, Some(source));
        self.paths.insert(doc.0, Some(path.to_string()))
    }
}

impl<'a> ariadne::Cache<Document> for SourceCache<'a> {
    type Storage = &'a str;

    fn fetch(
        &mut self,
        id: &Document,
    ) -> Result<&ariadne::Source<Self::Storage>, impl std::fmt::Debug> {
        if let Some(source) = self.mapped.get(id.0).and_then(|m| m.as_ref()) {
            Ok(source)
        } else {
            Err(format!("Unknown document: {id:?}"))
        }
    }

    fn display<'b>(&self, id: &'b Document) -> Option<impl std::fmt::Display + 'b> {
        self.paths
            .get(id.0)
            .and_then(|p| p.as_ref().map(|s| s.to_string().fg(Color::Fixed(246))))
    }
}

fn update_ui(
    state: &mut AppState,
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
            term.insert_before(cleansed.height() as u16 + 1, |f| {
                cleansed.render(*f.area(), f)
            })?;
        }
        CompileMessage::UpdateStatus(status) => {
            state.status = status;
        }
        CompileMessage::End => return Ok(ControlFlow::Exit),
    }

    Ok(ControlFlow::Continue)
}

/// Render "status bar" for now, nothing fancy
fn render_ui(state: &AppState, frame: &mut Frame) -> Result<(), io::Error> {
    let status = match state.status {
        Status::Loading { current, total } => state
            .bundle
            .fmt_id(
                "console-compile-status.loading",
                Some(&bny_i18n::args![
                    "current" => current,
                    "total" => total,
                ]),
            )
            .to_string(),
        Idle => state
            .bundle
            .fmt_id("console-compile-status", None)
            .to_string(),
    };
    let text = Line::raw(status).style(Style::default().dim());
    frame.render_widget(text, frame.area());
    Ok(())
}

/// Process incoming paths and "compile" them, not yet but we will do it literally in time.
async fn process_items(proxy: &UiProxy<CompileMessage>, paths: Vec<&str>) -> Result<(), Error> {
    let mut diagnostics_bundle: LocalisationResource = diagnostics::locale_bundle()?;

    // hacky colouring functions
    diagnostics_bundle.add_function("NODE", |p, _named| {
        let text = match p.first() {
            Some(bny_i18n::Value::String(s)) => s.to_string(),
            Some(bny_i18n::Value::Number(n)) => n.as_string().to_string(),
            _ => return bny_i18n::Value::Error,
        };

        bny_i18n::Value::from(text.fg(Color::Green).to_string())
    })?;
    diagnostics_bundle.add_function("ERROR", |p, _named| {
        let text = match p.first() {
            Some(bny_i18n::Value::String(s)) => s.to_string(),
            Some(bny_i18n::Value::Number(n)) => n.as_string().to_string(),
            _ => return bny_i18n::Value::Error,
        };

        bny_i18n::Value::from(text.fg(Color::Red).to_string())
    })?;
    let mut ctx: BnyContext = BnyContext::new()?;
    let mut cacheables = vec![];
    let mut reports = vec![];
    let total = paths.len();

    // cache + report the incomings
    for (current, path) in paths.iter().enumerate() {
        let contents = fs::read_to_string(path).await?;
        let doc = ctx.document(contents);
        let _: bny_recipe::context::ValidatedDocument<'_> = ctx.validate(doc);
        proxy.send(CompileMessage::UpdateStatus(Status::Loading {
            current: current + 1,
            total,
        }))?;
        cacheables.push((doc, path));
    }

    // merge incoming diagnostics
    reports.extend(AriadneMerger::push_diagnostics(&ctx, &diagnostics_bundle));

    // build the cache
    let mut cache: SourceCache<'_> = SourceCache::new();
    for (cacheable, p) in cacheables {
        cache.register(&ctx, cacheable, p)
    }

    // yield all reports into single Vec<_>
    for report in reports {
        let mut output: Vec<u8> = Vec::new();
        report.write(&mut cache, &mut output)?;
        proxy.send(CompileMessage::AddDiagnostic(output))?;
    }

    proxy.send(CompileMessage::End)?;

    Ok(())
}

/// `compile` entry point
pub async fn process(bundle: &LocalisationResource, args: &ArgMatches) -> Result<(), Error> {
    let paths = args
        .get_many::<String>("file")
        .unwrap_or_default()
        .map(|a| a.as_str())
        .collect::<Vec<_>>();

    let mut ui = TUI::new(
        1,
        &update_ui,
        &render_ui,
        AppState {
            bundle,
            status: Status::Idle,
        },
    );

    let proxy = ui.proxy();
    let (ui_res, work_res) = tokio::join!(ui.run(), process_items(&proxy, paths));

    ui_res?;
    work_res?;

    Ok(())
}
