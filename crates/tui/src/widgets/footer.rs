use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};

use crate::app::App;
use crate::theme;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let mut spans = vec![
        Span::styled(" ↑/↓ ", theme::selected()),
        Span::styled(" select interface  ", theme::muted()),
        Span::styled(" q ", theme::selected()),
        Span::styled(" quit ", theme::muted()),
    ];
    if let Some(err) = &app.last_error {
        spans.push(Span::styled(
            format!("  ⚠ {err}"),
            Style::new().fg(theme::ERROR),
        ));
    }
    frame.render_widget(Line::from(spans), area);
}
