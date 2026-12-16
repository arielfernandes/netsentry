use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::widgets::Paragraph;

use crate::theme::Theme;
use crate::widgets::panel;

pub fn render(frame: &mut Frame, area: Rect, t: &Theme, key: char, label: &str, message: &str) {
    let paragraph = Paragraph::new(message)
        .style(t.muted())
        .alignment(Alignment::Center)
        .block(panel::rounded(t).title(panel::title(t, key, label)));
    frame.render_widget(paragraph, area);
}
