use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{List, ListItem, Paragraph};

use netsentry_application::dto::ScanStatus;

use crate::app::App;
use crate::widgets::panel;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let scan = &app.scan;
    let block = panel::rounded(t).title(panel::title(t, 'S', "port scan"));

    let message = match (scan.status, scan.target) {
        (ScanStatus::Idle, _) => {
            Some("select a device and press 's' to scan its open TCP ports".to_string())
        }
        (ScanStatus::Running, Some(ip)) => Some(format!("scanning {ip} ...")),
        (ScanStatus::Done, Some(ip)) if scan.open.is_empty() => {
            Some(format!("{ip}: no common TCP ports open"))
        }
        _ => None,
    };

    if let Some(text) = message {
        frame.render_widget(Paragraph::new(text).style(t.muted()).block(block), area);
        return;
    }

    let items: Vec<ListItem> = scan
        .open
        .iter()
        .map(|p| {
            let style = if p.risky { t.error() } else { t.download() };
            let mut spans = vec![
                Span::styled(format!(" {:>5} ", p.port), style),
                Span::styled(p.service, t.title()),
                Span::styled(if p.risky { "  risky" } else { "" }, t.error()),
            ];
            if let Some(banner) = &p.banner {
                spans.push(Span::styled(format!("  · {banner}"), t.muted()));
            }
            ListItem::new(Line::from(spans))
        })
        .collect();

    let title = match scan.target {
        Some(ip) => format!("open ports on {ip} ({})", scan.open.len()),
        None => "port scan".to_string(),
    };
    frame.render_widget(
        List::new(items).block(panel::rounded(t).title(panel::title(t, 'S', &title))),
        area,
    );
}
