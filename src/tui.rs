use std::io;

use color_eyre::eyre::Result;
use crossterm::terminal::{EnterAlternateScreen, LeaveAlternateScreen};
use ratatui::crossterm::{
    execute,
    terminal::{self},
};

use crate::{app::App, event::EventHandler};

pub type CrosstermTerminal = ratatui::Terminal<ratatui::backend::CrosstermBackend<std::io::Stderr>>;

pub struct Tui {
    terminal: CrosstermTerminal,
    pub events: EventHandler,
}

impl Tui {
    pub fn new(terminal: CrosstermTerminal, events: EventHandler) -> Self {
        Self { terminal, events }
    }

    /// Initializes the terminal interface
    pub fn init(&mut self) -> Result<()> {
        terminal::enable_raw_mode()?;
        // TODO: alternate mode?
        execute!(io::stderr(), EnterAlternateScreen)?;
        // TODO: panic hook
        self.terminal.clear()?;
        Ok(())
    }

    /// Resets the terminal interface
    pub fn reset() -> Result<()> {
        terminal::disable_raw_mode()?;
        execute!(io::stderr(), LeaveAlternateScreen)?;
        Ok(())
    }

    /// Exits the terminal interface
    pub fn exit(&mut self) -> Result<()> {
        Self::reset()?;
        Ok(())
    }

    pub fn draw(&mut self, app: &App) -> Result<()> {
        self.terminal
            .draw(|frame| frame.render_widget(app, frame.area()))?;
        Ok(())
    }
}
