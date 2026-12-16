use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Row, Table, TableState};

use netsentry_application::dto::DeviceView;
use netsentry_domain::device::TrustLevel;

use crate::app::App;
use crate::widgets::panel;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let devices = &app.devices.devices;

    let header = Row::new(["", "IP", "MAC", "NAME", "TRUST"]).style(t.title());

    let rows = devices.iter().map(|d| {
        let dot = if d.online { "●" } else { "○" };
        let dot_style = if d.online { t.download() } else { t.muted() };
        Row::new([
            Cell::from(dot).style(dot_style),
            Cell::from(d.ip.to_string()),
            Cell::from(d.mac.to_string()),
            Cell::from(name_cell(d)),
            Cell::from(trust_label(d.trust)),
        ])
        .style(trust_style(d.trust, t))
    });

    let widths = [
        Constraint::Length(1),
        Constraint::Length(15),
        Constraint::Length(17),
        Constraint::Fill(1),
        Constraint::Length(8),
    ];

    let label = format!(
        "lan devices ({})  ·  s scan · d discover · f/b/u trust",
        devices.len()
    );
    let table = Table::new(rows, widths)
        .header(header)
        .row_highlight_style(t.selected())
        .block(panel::rounded(t).title(panel::title(t, '4', &label)));

    let mut state = TableState::default().with_selected(Some(app.selected_device));
    frame.render_stateful_widget(table, area, &mut state);
}

fn name_cell(d: &DeviceView) -> Line<'static> {
    let mut spans = vec![Span::raw(d.name.clone())];
    if d.is_new {
        spans.push(Span::raw("  NEW"));
    }
    if !d.online {
        spans.push(Span::raw("  offline"));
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
        TrustLevel::Unknown => t.muted(),
    }
}
