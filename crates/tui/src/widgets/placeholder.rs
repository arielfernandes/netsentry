use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::widgets::{Block, Paragraph};

use crate::theme;

pub fn render(frame: &mut Frame, area: Rect, title: &str, message: &str) {
    let block = Block::bordered()
        .title(title)
        .title_style(theme::title())
        .border_style(theme::border());
    let text = Paragraph::new(message)
        .style(theme::muted())
        .alignment(Alignment::Center)
        .block(block);
    frame.render_widget(text, area);
}
