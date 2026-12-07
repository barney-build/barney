// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Simple terminal user interface module, using ratatui fixed inline viewport

mod proxy;
pub use proxy::{ControlFlow, UiProxy};

use std::{io, marker::PhantomData, time::Duration};

use crossterm::{
    cursor,
    event::{self},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    DefaultTerminal, Frame, Terminal, TerminalOptions, Viewport, backend::CrosstermBackend,
};
use thiserror::Error;
use tokio::{
    select,
    sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
    time::{self, MissedTickBehavior},
};

/// Update payloads (event based (soon) or messaging)
pub enum UpdatePayload<Msg>
where
    Msg: Send + Sync,
{
    Message(Msg),
}

/// Simplistic wrapper for trivial implementation of inline viewport TUI
pub struct TUI<State, Msg, Update, View>
where
    State: Sized,
    Msg: Send + Sync,
    Update: FnMut(
        &mut State,
        &mut DefaultTerminal,
        UpdatePayload<Msg>,
    ) -> Result<ControlFlow, io::Error>,
    View: FnMut(&State, &mut Frame) -> Result<(), io::Error>,
{
    _data: PhantomData<fn(Msg)>,
    height: u16,
    fps: Duration,
    tx: UnboundedSender<Msg>,
    rx: UnboundedReceiver<Msg>,
    update: Update,
    view: View,
    state: State,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("Render loop failure: {0}")]
    Render(io::Error),

    #[error("Terminal error: {0}")]
    Terminal(io::Error),

    #[error("Update error: {0}")]
    Update(io::Error),
}

struct ViewTerminal {
    pub term: DefaultTerminal,
}

impl ViewTerminal {
    /// Construct a new ViewTerminal
    pub fn new(height: u16) -> Result<Self, Error> {
        enable_raw_mode().map_err(Error::Terminal)?;
        let term = Terminal::with_options(
            CrosstermBackend::new(io::stdout()),
            TerminalOptions {
                viewport: Viewport::Inline(height),
            },
        )
        .map_err(Error::Terminal)?;
        Ok(Self { term })
    }
}

impl Drop for ViewTerminal {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), cursor::Show);

        // drain event queue
        if event::poll(Duration::from_millis(20)).unwrap_or(false) {
            while event::poll(Duration::ZERO).unwrap_or(false) {
                let _ = event::read();
            }
        }

        let _ = disable_raw_mode();
    }
}

impl<State, Msg, Update, View> TUI<State, Msg, Update, View>
where
    State: Sized,
    Msg: Send + Sync,
    Update: FnMut(
        &mut State,
        &mut DefaultTerminal,
        UpdatePayload<Msg>,
    ) -> Result<ControlFlow, io::Error>,
    View: FnMut(&State, &mut Frame) -> Result<(), io::Error>,
{
    /// Construct a new TUI
    pub fn new(height: u16, update: Update, view: View, state: State) -> Self {
        let (tx, rx) = unbounded_channel();
        Self {
            _data: PhantomData {},
            tx,
            rx,
            height,
            // 30fps cap
            fps: Duration::from_secs_f32(1.0 / 30.0),
            update,
            view,
            state,
        }
    }

    /// Return a communication proxy
    pub fn proxy(&self) -> UiProxy<Msg> {
        UiProxy::new(self.tx.clone())
    }

    /// Run the main loop
    pub async fn run(&mut self) -> Result<(), Error> {
        let mut term = ViewTerminal::new(self.height)?;
        self.ui_loop(&mut term).await
    }

    /// Internal loop to enforce lifetimes/drops
    async fn ui_loop(&mut self, term: &mut ViewTerminal) -> Result<(), Error> {
        let mut ticker = time::interval(self.fps);
        let mut dirty = true;

        ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);

        // Draw a single frame before anything.
        term.term
            .try_draw(|f| (self.view)(&self.state, f))
            .map_err(Error::Render)?;

        loop {
            select! {
                // message loop
                msg = self.rx.recv() => match msg {
                    Some(msg) => {
                        let fnc = &mut self.update;
                        match fnc(&mut self.state, &mut term.term, UpdatePayload::Message(msg)).map_err(Error::Update)? {
                            ControlFlow::Exit => {
                                return Ok(());
                            }
                            ControlFlow::Continue => {},
                        }
                        while let Ok(msg) = self.rx.try_recv() {
                            if matches!(fnc(&mut self.state, &mut term.term, UpdatePayload::Message(msg)).map_err(Error::Render)?, ControlFlow::Exit) {
                                return Ok(())
                            }
                        }
                        dirty = true;
                    }
                    None => break,
                },
                // fps ticker / redraw
                _ = ticker.tick(), if dirty => {
                    term.term.try_draw(|f| (self.view)(&self.state, f)).map_err(Error::Render)?;
                    dirty = false;
                },
            }
        }

        Ok(())
    }
}
