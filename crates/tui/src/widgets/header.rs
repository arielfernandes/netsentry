use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};

use crate::app::App;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let iface = app
        .traffic
        .interfaces
        .get(app.selected_interface)
        .map(|i| i.name.to_string())
        .unwrap_or_else(|| "-".into());

    let line = Line::from(vec![
        Span::styled(" NETSENTRY ", t.selected()),
        Span::raw("  "),
        Span::styled(format!("iface: {iface}"), t.title()),
        Span::styled(
            format!("  ({} interfaces)", app.traffic.interfaces.len()),
            t.muted(),
        ),
        Span::styled(format!("  [ theme: {} ]", t.name), t.muted()),
    ]);
    frame.render_widget(line, area);
}
