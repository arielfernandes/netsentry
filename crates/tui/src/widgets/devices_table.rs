use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Cell, Row, Table};

use netsentry_application::dto::DeviceView;
use netsentry_domain::device::TrustLevel;

use crate::app::App;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let devices = &app.devices.devices;

    let header = Row::new(["IP", "MAC", "NAME", "TRUST"]).style(t.title());

    let rows = devices.iter().map(|d| {
        Row::new([
            Cell::from(d.ip.to_string()),
            Cell::from(d.mac.to_string()),
            Cell::from(name_cell(d)),
            Cell::from(trust_label(d.trust)),
        ])
        .style(trust_style(d.trust, t))
    });

    let widths = [
        Constraint::Length(15),
        Constraint::Length(17),
        Constraint::Fill(1),
        Constraint::Length(8),
    ];

    let title = format!(" LAN Devices ({}) ", devices.len());
    let table = Table::new(rows, widths).header(header).block(
        Block::bordered()
            .title(title)
            .title_style(t.title())
            .border_style(t.border()),
    );

    frame.render_widget(table, area);
}

fn name_cell(d: &DeviceView) -> Line<'static> {
    let mut spans = vec![Span::raw(d.name.clone())];
    if d.is_new {
        spans.push(Span::raw("  NEW"));
    }
    Line::from(spans)
}

fn trust_label(trust: TrustLevel) -> &'static str {
    match trust {
        TrustLevel::Trusted => "trusted",
        TrustLevel::Blocked => "blocked",
        TrustLevel::Unknown => "unknown",
    }
}

fn trust_style(trust: TrustLevel, t: &crate::theme::Theme) -> ratatui::style::Style {
    match trust {
        TrustLevel::Trusted => t.download(),
        TrustLevel::Blocked => t.error(),
        TrustLevel::Unknown => t.upload(),
    }
}
