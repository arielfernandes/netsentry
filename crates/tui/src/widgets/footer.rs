use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};

use crate::app::App;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let mut spans = vec![
        Span::styled(" ↑/↓ ", t.selected()),
        Span::styled(" select interface  ", t.muted()),
        Span::styled(" t ", t.selected()),
        Span::styled(" theme  ", t.muted()),
        Span::styled(" q ", t.selected()),
        Span::styled(" quit ", t.muted()),
    ];
    if let Some(err) = &app.last_error {
        spans.push(Span::styled(format!("  ⚠ {err}"), t.error()));
    }
    frame.render_widget(Line::from(spans), area);
}
