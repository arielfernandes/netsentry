use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::widgets::{Cell, Row, Table};

use netsentry_application::dto::ConnectionView;
use netsentry_domain::connection::ConnectionState;

use crate::app::App;
use crate::widgets::panel;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let connections: Vec<_> = app
        .connections
        .connections
        .iter()
        .filter(|c| {
            app.matches_filter(&format!(
                "{} {} {} {}",
                c.local,
                c.remote_label(),
                c.country.clone().unwrap_or_default(),
                c.process_label()
            ))
        })
        .collect();

    let header = Row::new(["PROTO", "STATE", "LOCAL", "REMOTE", "CC", "PROCESS"]).style(t.title());

    let rows = connections.iter().map(|c| {
        Row::new([
            Cell::from(c.protocol.to_string()),
            Cell::from(state_label(c.state)),
            Cell::from(c.local.to_string()),
            Cell::from(c.remote_label()),
            Cell::from(c.country.clone().unwrap_or_default()),
            Cell::from(c.process_label()),
        ])
        .style(row_style(c, t))
    });

    let widths = [
        Constraint::Length(5),
        Constraint::Length(11),
        Constraint::Percentage(25),
        Constraint::Percentage(28),
        Constraint::Length(2),
        Constraint::Fill(1),
    ];

    let label = format!("connections ({})", connections.len());
    let table = Table::new(rows, widths)
        .header(header)
        .block(panel::rounded(t).title(panel::title(t, '4', &label)));

    frame.render_widget(table, area);
}

fn state_label(state: ConnectionState) -> &'static str {
    match state {
        ConnectionState::Established => "ESTABLISHED",
        ConnectionState::SynSent => "SYN_SENT",
        ConnectionState::Listen => "LISTEN",
        ConnectionState::TimeWait => "TIME_WAIT",
        ConnectionState::Closing => "CLOSING",
        ConnectionState::Closed => "CLOSED",
        ConnectionState::Stateless => "UDP",
    }
}

fn row_style(c: &ConnectionView, t: &crate::theme::Theme) -> ratatui::style::Style {
    match c.state {
        ConnectionState::Established => t.download(),
        ConnectionState::Listen => t.upload(),
        _ => t.muted(),
    }
}
