use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Paragraph, Row, Table};

use crate::app::App;
use crate::widgets::panel;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let capture = &app.capture;

    if !capture.available {
        let reason = capture
            .reason
            .clone()
            .unwrap_or_else(|| "starting packet capture...".to_string());
        let lines = vec![
            Line::from(Span::styled("packet capture is off", t.title())),
            Line::from(Span::styled(reason, t.error())),
            Line::from(Span::styled(
                "captures DNS, mDNS and TLS SNI from this host's own traffic",
                t.muted(),
            )),
        ];
        frame.render_widget(
            Paragraph::new(lines).block(panel::rounded(t).title(panel::title(t, '7', "capture"))),
            area,
        );
        return;
    }

    let events: Vec<_> = capture
        .events
        .iter()
        .filter(|e| app.matches_filter(&format!("{} {} {}", e.source, e.kind, e.host)))
        .collect();

    let header = Row::new(["SOURCE", "KIND", "HOST", "HITS"]).style(t.title());
    let rows = events.iter().map(|e| {
        let kind_style = match e.kind.as_str() {
            "sni" => t.upload(),
            "mdns" => t.accent(),
            _ => t.download(),
        };
        Row::new([
            Cell::from(e.source.clone()),
            Cell::from(e.kind.clone()).style(kind_style),
            Cell::from(e.host.clone()),
            Cell::from(e.hits.to_string()),
        ])
        .style(t.muted())
    });

    let widths = [
        Constraint::Length(24),
        Constraint::Length(6),
        Constraint::Fill(1),
        Constraint::Length(6),
    ];

    let label = format!("capture: dns / mdns / sni ({})", events.len());
    frame.render_widget(
        Table::new(rows, widths)
            .header(header)
            .block(panel::rounded(t).title(panel::title(t, '7', &label))),
        area,
    );
}
