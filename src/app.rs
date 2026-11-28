use color_eyre::eyre::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Direction, Layout, Margin, Rect},
    style::Stylize,
    text::Line,
    widgets::{Block, Borders, Padding, Paragraph, Widget},
};

use crate::{test::Test, ui::TypingTest};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum AppState {
    #[default]
    Running,
    Done,
}

#[derive(Debug)]
pub struct App {
    state: AppState,
    test: Test,
    user_input: String,
}

impl App {
    pub fn new() -> Self {
        Self {
            state: AppState::Running,
            test: Test::random(),
            user_input: String::new(),
        }
    }

    pub fn exit(&mut self) {
        self.state = AppState::Done;
    }

    pub fn should_exit(&self) -> bool {
        self.state == AppState::Done
    }

    pub fn type_char(&mut self, c: char) -> Result<()> {
        self.user_input.push(c);
        Ok(())
    }

    pub fn delete_char(&mut self) -> Result<()> {
        self.user_input.pop();
        Ok(())
    }

    pub fn type_word(&mut self, text: &str) -> Result<()> {
        self.user_input.push_str(text);
        Ok(())
    }

    pub fn delete_word(&mut self) -> Result<()> {
        if let Some(idx) = self.user_input.rfind(char::is_whitespace) {
            self.user_input.truncate(idx + 1);
        }
        Ok(())
    }

    pub fn update(&mut self, key_event: KeyEvent) -> Result<()> {
        match (key_event.code, key_event.modifiers) {
            (KeyCode::Esc, _) => self.exit(),
            (KeyCode::Char(c), KeyModifiers::NONE) => self.type_char(c)?,
            (KeyCode::Char('w'), KeyModifiers::CONTROL)
            | (KeyCode::Backspace, KeyModifiers::CONTROL) => self.delete_word()?,
            (KeyCode::Backspace, KeyModifiers::NONE) => self.delete_char()?,
            _ => {}
        }
        Ok(())
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints(vec![
                Constraint::Length(2),
                Constraint::Fill(1),
                Constraint::Length(6),
            ]);
        let [header, body, _] = area.inner(Margin::new(2, 1)).layout(&layout);

        let title = Line::from("crabtype".bold());
        let block = Block::new()
            .borders(Borders::BOTTOM)
            .padding(Padding::horizontal(1));

        let test = body.inner(Margin::new(20, 2));

        Paragraph::new(title)
            .block(block)
            .alignment(Alignment::Left)
            .render(header, buf);

        TypingTest::new(&self.test.material, &self.user_input).render(test, buf);
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    use crate::app::App;

    #[test]
    fn test_app_user_typing() {
        let mut app = App::new();
        app.type_word("the").unwrap();
        app.type_char(' ').unwrap();
        app.type_word("quick brown fox").unwrap();
        app.delete_char().unwrap();
        assert_eq!(app.user_input, "the quick brown fo");
        app.delete_word().unwrap();
        assert_eq!(app.user_input, "the quick brown ");
    }

    #[test]
    fn test_app_update() {
        let mut app = App::new();
        for c in "the quick".chars() {
            app.update(KeyCode::Char(c).into()).unwrap();
        }
        app.update(KeyCode::Backspace.into()).unwrap();
        assert_eq!(app.user_input, "the quic");
        app.update(KeyEvent::new(KeyCode::Backspace, KeyModifiers::CONTROL))
            .unwrap();
        assert_eq!(app.user_input, "the ");
    }
}
