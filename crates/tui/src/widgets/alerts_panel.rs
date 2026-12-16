use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{List, ListItem, Paragraph};

use netsentry_application::dto::AlertView;
use netsentry_domain::security::Severity;

use crate::app::App;
use crate::widgets::panel;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let alerts = &app.alerts.alerts;
    let label = format!("alerts ({})", alerts.len());
    let block = panel::rounded(t).title(panel::title(t, '4', &label));

    if alerts.is_empty() {
        let p = Paragraph::new("no alerts — network looks clean")
            .style(t.muted())
            .block(block);
        frame.render_widget(p, area);
        return;
    }

    let items: Vec<ListItem> = alerts
        .iter()
        .map(|a| {
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!(" {} ", severity_tag(a.severity)),
                    severity_style(a, t),
                ),
                Span::styled(format!(" {} ", a.title), t.title()),
                Span::styled(a.detail.clone(), t.muted()),
            ]))
        })
        .collect();

    frame.render_widget(List::new(items).block(block), area);
}

fn severity_tag(severity: Severity) -> &'static str {
    match severity {
        Severity::Critical => "CRIT",
        Severity::High => "HIGH",
        Severity::Medium => "MED ",
        Severity::Low => "LOW ",
        Severity::Info => "INFO",
    }
}

fn severity_style(a: &AlertView, t: &crate::theme::Theme) -> Style {
    match a.severity {
        Severity::Critical | Severity::High => t.error(),
        Severity::Medium => t.upload(),
        _ => t.muted(),
    }
}
