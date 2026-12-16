use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType};

use crate::theme::Theme;

pub fn rounded(t: &Theme) -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(t.border())
}

pub fn hotkey(t: &Theme, key: char) -> Span<'static> {
    Span::styled(format!(" {key} "), t.hotkey())
}

pub fn label(t: &Theme, text: &str) -> Span<'static> {
    Span::styled(format!("{text} "), t.title())
}

pub fn title(t: &Theme, key: char, text: &str) -> Line<'static> {
    Line::from(vec![hotkey(t, key), label(t, text)])
}
