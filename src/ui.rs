use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Paragraph, Widget, Wrap},
};

pub struct TypingTest {
    target: String,
    typed: String,
}

impl TypingTest {
    pub fn new(target: &str, typed: &str) -> Self {
        TypingTest {
            target: target.into(),
            typed: typed.into(),
        }
    }
}

impl Widget for &TypingTest {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let target_chars: Vec<char> = self.target.chars().collect();
        let typed_chars: Vec<char> = self.typed.chars().collect();

        let mut spans = Vec::with_capacity(target_chars.len());

        for (i, &expected) in target_chars.iter().enumerate() {
            let (ch, style) = match typed_chars.get(i) {
                // correct at this point
                Some(&actual) if actual == expected => {
                    (expected, Style::default().fg(Color::White))
                }
                // wrong character typed
                Some(&actual) => {
                    let display = if expected == ' ' { actual } else { expected };
                    (display, Style::default().fg(Color::Red))
                }
                // current cursor position - to be typed next
                None if i == typed_chars.len() => (
                    expected,
                    Style::default()
                        .fg(Color::Gray)
                        .add_modifier(Modifier::BOLD),
                ),
                // not typed yet
                None => (expected, Style::default().fg(Color::Gray)),
            };
            spans.push(Span::styled(ch.to_string(), style));
        }

        Paragraph::new(Line::from(spans))
            .centered()
            .wrap(Wrap { trim: false })
            .render(area, buf);
    }
}
