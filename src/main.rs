use color_eyre::eyre::{Context, Result, bail};
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    text::Line,
    widgets::{Block, Paragraph, Widget},
};

#[derive(Debug, Default)]
pub struct App {
    exit: bool,
    counter: u32,
}

impl App {
    fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        while !self.exit {
            terminal.draw(|f| self.draw(f))?;
            self.handle_events().wrap_err("handle events failed")?;
        }

        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_events(&mut self) -> Result<()> {
        let event = crossterm::event::read()?;
        if let Some(key_event) = event.as_key_press_event() {
            return self
                .handle_key_event(key_event)
                .wrap_err_with(|| format!("handling key event failed: \n {key_event:#?}"));
        }
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) -> Result<()> {
        match key_event.code {
            KeyCode::Up => self.increment_counter()?,
            KeyCode::Down => self.decrement_counter()?,
            KeyCode::Esc | KeyCode::Char('q') => self.exit(),
            _ => {}
        }
        Ok(())
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn increment_counter(&mut self) -> Result<()> {
        self.counter = self.counter.saturating_add(1);
        if self.counter > 10 {
            bail!("counter overflow");
        }
        Ok(())
    }

    fn decrement_counter(&mut self) -> Result<()> {
        self.counter = self.counter.saturating_sub(1);
        Ok(())
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from("crabtype".bold());
        let instructions = Line::from(vec![
            "Decrement".into(),
            "<Down>".into(),
            "Increment".into(),
            "<Up>".into(),
            "Quit".into(),
            "<Q>".into(),
        ]);
        let block = Block::bordered()
            .title(title.centered())
            .title_bottom(instructions.centered());

        let counter_text = Line::from(format!("Counter: {}", self.counter));

        Paragraph::new(counter_text)
            .centered()
            .block(block)
            .render(area, buf);
    }
}

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let mut terminal = ratatui::init();
    let app_result = App::default().run(&mut terminal);
    ratatui::restore();
    app_result
}

#[cfg(test)]
mod tests {
    use ratatui::style::Style;

    use super::*;

    #[test]
    fn render() {
        let app = App::default();
        let mut buf = Buffer::empty(Rect::new(0, 0, 50, 4));

        app.render(buf.area, &mut buf);

        let mut expected = Buffer::with_lines(vec![
            "┌────────────────────crabtype────────────────────┐",
            "│                   Counter: 0                   │",
            "│                                                │",
            "└──────Decrement<Down>Increment<Up>Quit<Q>───────┘",
        ]);
        let title_style = Style::new().bold();
        expected.set_style(Rect::new(21, 0, 8, 1), title_style);

        assert_eq!(buf, expected);
    }

    #[test]
    fn handle_key_events() {
        let mut app = App::default();
        app.handle_key_event(KeyCode::Up.into()).unwrap();
        assert_eq!(app.counter, 1);

        app.handle_key_event(KeyCode::Down.into()).unwrap();
        assert_eq!(app.counter, 0);

        app.handle_key_event(KeyCode::Char('q').into()).unwrap();
        assert!(app.exit);
    }

    #[test]
    fn decrement_counter_saturating() {
        let mut app = App::default();
        app.decrement_counter().unwrap();
        app.decrement_counter().unwrap();
        assert_eq!(app.counter, 0);
    }
}
