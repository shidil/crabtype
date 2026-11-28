use color_eyre::eyre::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Direction, Layout, Rect},
    style::Stylize,
    text::Line,
    widgets::{Block, Padding, Paragraph, Widget, Wrap},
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
    user_input: String,
}

impl App {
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
            .constraints(vec![Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(area);

        let title = Line::from("crabtype".bold());
        let instructions = Line::from(vec!["Type the text shown".into()]);
        let block = Block::bordered()
            .padding(Padding::uniform(4))
            .title(title.centered())
            .title_bottom(instructions.centered());

        let target_text = Line::from(
            "every morning, quiet coastal towns wake up before the rest of the world notices the light changing over the water. Fishermen check their lines along the timber jetty while bakers pull warm loaves from stone ovens, filling narrow streets with the scent of roasted grain and sea salt",
        );

        Paragraph::new(target_text)
            .centered()
            .wrap(Wrap { trim: true })
            .block(block)
            .render(layout[0], buf);

        Paragraph::new(self.user_input.clone())
            .centered()
            .wrap(Wrap { trim: false })
            .block(Block::bordered().padding(Padding::uniform(4)))
            .render(layout[1], buf);
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    use crate::app::App;

    #[test]
    fn test_app_user_typing() {
        let mut app = App::default();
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
        let mut app = App::default();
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
