mod app;
mod event;
mod test;
mod tui;
mod ui;

use color_eyre::eyre::Result;
use ratatui::{Terminal, backend::CrosstermBackend};

use crate::{event::EventHandler, tui::Tui};

fn main() -> Result<()> {
    color_eyre::install()?;
    let mut app = app::App::new();
    let backend = CrosstermBackend::new(std::io::stderr());
    let terminal = Terminal::new(backend)?;
    let event_handler = EventHandler::new(250);
    let mut tui = Tui::new(terminal, event_handler);
    tui.init()?;

    while !app.should_exit() {
        tui.draw(&app)?;
        match tui.events.next()? {
            event::Event::Tick => {}
            event::Event::Key(key_event) => app.update(key_event)?,
        }
    }

    tui.exit()?;
    Ok(())
}
