use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};

use crate::app::App;
use crate::theme;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let iface = app
        .traffic
        .interfaces
        .get(app.selected_interface)
        .map(|i| i.name.to_string())
        .unwrap_or_else(|| "-".into());

    let line = Line::from(vec![
        Span::styled(" NETSENTRY ", theme::selected()),
        Span::raw("  "),
        Span::styled(format!("iface: {iface}"), theme::title()),
        Span::styled(
            format!("  ({} interfaces)", app.traffic.interfaces.len()),
            theme::muted(),
        ),
    ]);
    frame.render_widget(line, area);
}
