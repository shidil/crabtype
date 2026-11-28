use color_eyre::eyre::{Result, bail};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    text::Line,
    widgets::{Block, Paragraph, Widget},
};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum AppState {
    #[default]
    Running,
    Done,
}

#[derive(Debug, Default)]
pub struct App {
    state: AppState,
    counter: u32,
}

impl App {
    pub fn exit(&mut self) {
        self.state = AppState::Done;
    }

    pub fn should_exit(&self) -> bool {
        self.state == AppState::Done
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
    use crate::app::App;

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
