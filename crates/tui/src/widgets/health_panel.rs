use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{List, ListItem, Paragraph};

use netsentry_application::dto::HealthView;

use crate::app::App;
use crate::widgets::panel;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let targets = &app.health.targets;
    let block = panel::rounded(t).title(panel::title(t, 'H', "health"));

    if targets.is_empty() {
        frame.render_widget(
            Paragraph::new("measuring latency...")
                .style(t.muted())
                .block(block),
            area,
        );
        return;
    }

    let items: Vec<ListItem> = targets
        .iter()
        .map(|h| {
            ListItem::new(Line::from(vec![
                Span::styled(format!("{:<10}", h.label), t.title()),
                Span::styled(latency(h), latency_style(h, t)),
                Span::styled(format!("  jit {:.0}ms", h.jitter_ms), t.muted()),
                Span::styled(format!("  loss {:.0}%", h.loss_pct), loss_style(h, t)),
            ]))
        })
        .collect();

    frame.render_widget(List::new(items).block(block), area);
}

fn latency(h: &HealthView) -> String {
    match h.last_ms {
        Some(ms) => format!("{ms:>5.0}ms"),
        None => "  ---".to_string(),
    }
}

fn latency_style(h: &HealthView, t: &crate::theme::Theme) -> Style {
    match h.last_ms {
        Some(ms) if ms < 40.0 => t.download(),
        Some(ms) if ms < 120.0 => t.upload(),
        Some(_) => t.error(),
        None => t.error(),
    }
}

fn loss_style(h: &HealthView, t: &crate::theme::Theme) -> Style {
    if h.loss_pct > 0.0 {
        t.error()
    } else {
        t.muted()
    }
}
