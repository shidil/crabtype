mod app;
mod event;
mod tui;

use color_eyre::eyre::Result;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{Terminal, backend::CrosstermBackend};

use crate::{event::EventHandler, tui::Tui};

fn main() -> Result<()> {
    color_eyre::install()?;
    let mut app = app::App::default();
    let backend = CrosstermBackend::new(std::io::stderr());
    let terminal = Terminal::new(backend)?;
    let event_handler = EventHandler::new(250);
    let mut tui = Tui::new(terminal, event_handler);
    tui.init()?;

    while !app.should_exit {
        tui.draw(&mut app)?;
        match tui.events.next()? {
            event::Event::Tick => {}
            event::Event::Key(key_event) => update(&mut app, key_event)?,
        }
    }

    tui.exit()?;
    Ok(())
}

fn update(app: &mut app::App, key_event: KeyEvent) -> Result<()> {
    match key_event.code {
        KeyCode::Up => app.increment_counter()?,
        KeyCode::Down => app.decrement_counter()?,
        KeyCode::Esc | KeyCode::Char('q') => app.exit(),
        _ => {}
    }
    Ok(())
}
