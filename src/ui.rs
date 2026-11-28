use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Padding, Paragraph, Widget, Wrap},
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
        let target_words: Vec<&str> = self.target.split(char::is_whitespace).collect();
        let typed_words: Vec<&str> = self.typed.split(char::is_whitespace).collect();

        let mut spans = Vec::with_capacity(target_words.len());
        let active_word_idx = typed_words.len().saturating_sub(1);

        for (w_idx, &target_word) in target_words.iter().enumerate() {
            let typed_word = typed_words.get(w_idx).copied();
            let is_active_word = w_idx == active_word_idx;

            let target_chars: Vec<char> = target_word.chars().collect();
            let typed_chars: Vec<char> = typed_word.unwrap_or("").chars().collect();

            for (c_idx, &expected) in target_chars.iter().enumerate() {
                let (ch, style) = match typed_chars.get(c_idx) {
                    // correct at this point
                    Some(&actual) if actual == expected => {
                        (expected, Style::default().fg(Color::White).bold())
                    }
                    // wrong character typed
                    Some(&actual) => {
                        let display = if expected == ' ' { actual } else { expected };
                        (display, Style::default().fg(Color::Red))
                    }
                    // current cursor position - to be typed next
                    None if is_active_word && c_idx == typed_chars.len() => {
                        (expected, Style::default().fg(Color::LightYellow))
                    }
                    // not typed yet
                    None => (expected, Style::default().fg(Color::Gray)),
                };
                spans.push(Span::styled(ch.to_string(), style));
            }

            if typed_chars.len() > target_chars.len() {
                for &extra in &typed_chars[target_chars.len()..] {
                    spans.push(Span::styled(
                        extra.to_string(),
                        Style::default().fg(Color::LightRed),
                    ))
                }
            }

            if w_idx < target_words.len() - 1 {
                let space_style = if is_active_word && typed_chars.len() >= target_chars.len() {
                    Style::default().bg(Color::Yellow)
                } else {
                    Style::default()
                };
                spans.push(Span::styled(" ", space_style));
            }
        }

        let layout = Layout::vertical([Constraint::Length(16), Constraint::Fill(1)]);
        let [top_area, _] = area.layout(&layout);

        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .padding(Padding::uniform(4));

        Paragraph::new(Line::from(spans))
            .alignment(Alignment::Left)
            .wrap(Wrap { trim: false })
            .block(block)
            .render(top_area, buf);
    }
}
