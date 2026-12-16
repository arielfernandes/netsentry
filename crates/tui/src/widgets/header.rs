use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::text::{Line, Span};

use crate::app::App;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let [left, right] =
        Layout::horizontal([Constraint::Fill(1), Constraint::Length(10)]).areas(area);

    let iface = app
        .traffic
        .interfaces
        .get(app.selected_interface)
        .map(|i| i.name.to_string())
        .unwrap_or_else(|| "-".into());

    let title = Line::from(vec![
        Span::styled(" NETSENTRY ", t.selected()),
        Span::raw(" "),
        Span::styled(hostname(), t.title()),
        Span::styled(format!("  iface {iface}"), t.accent()),
        Span::styled(
            format!("  ({} up)", app.traffic.interfaces.len()),
            t.muted(),
        ),
        Span::styled(format!("  theme {}", t.name), t.muted()),
    ]);

    let clock = Line::from(Span::styled(now(), t.title())).alignment(Alignment::Right);

    frame.render_widget(title, left);
    frame.render_widget(clock, right);
}

fn hostname() -> String {
    std::fs::read_to_string("/etc/hostname")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "netsentry".into())
}

fn now() -> String {
    chrono::Local::now().format("%H:%M:%S").to_string()
}
