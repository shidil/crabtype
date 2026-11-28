use color_eyre::eyre::{Result, bail};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    text::Line,
    widgets::{Block, Paragraph, Widget},
};

#[derive(Debug, Default)]
pub struct App {
    pub should_exit: bool,
    pub counter: u32,
}

impl App {
    pub fn exit(&mut self) {
        self.should_exit = true;
    }

    pub fn increment_counter(&mut self) -> Result<()> {
        self.counter = self.counter.saturating_add(1);
        if self.counter > 10 {
            bail!("counter overflow");
        }
        Ok(())
    }

    pub fn decrement_counter(&mut self) -> Result<()> {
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

#[cfg(test)]
mod tests {
    use ratatui::style::Style;

    use crate::app::App;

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

    //#[test]
    //fn handle_key_events() {
    //    let mut app = App::default();
    //    app.handle_key_event(KeyCode::Up.into()).unwrap();
    //    assert_eq!(app.counter, 1);

    //    app.handle_key_event(KeyCode::Down.into()).unwrap();
    //    assert_eq!(app.counter, 0);

    //    app.handle_key_event(KeyCode::Char('q').into()).unwrap();
    //    assert!(app.exit);
    //}

    #[test]
    fn test_app_increment_counter() {
        let mut app = App::default();
        app.increment_counter().unwrap();
        app.increment_counter().unwrap();
        assert_eq!(app.counter, 2);
    }

    #[test]
    fn test_app_decrement_counter() {
        let mut app = App::default();
        app.counter = 10;
        app.decrement_counter().unwrap();
        app.decrement_counter().unwrap();
        assert_eq!(app.counter, 8);
    }

    #[test]
    fn test_decrement_counter_saturating() {
        let mut app = App::default();
        app.decrement_counter().unwrap();
        app.decrement_counter().unwrap();
        assert_eq!(app.counter, 0);
    }
}
