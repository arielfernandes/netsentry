use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};

use crate::app::App;
use crate::view::View;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let mut spans = Vec::new();

    for view in View::ALL {
        let active = view == app.view;
        let style = if active { t.title() } else { t.muted() };
        spans.push(Span::styled(format!(" {}", view.key()), t.hotkey()));
        spans.push(Span::styled(format!(" {}", view.label()), style));
        spans.push(Span::raw("  "));
    }

    frame.render_widget(Line::from(spans), area);
}
