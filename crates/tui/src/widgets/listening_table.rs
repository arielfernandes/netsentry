use std::net::IpAddr;

use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::widgets::{Cell, Row, Table};

use netsentry_application::dto::ConnectionView;
use netsentry_domain::connection::{ConnectionState, Protocol};

use crate::app::App;
use crate::widgets::panel;

fn is_service(c: &ConnectionView) -> bool {
    c.state == ConnectionState::Listen
        || (c.protocol == Protocol::Udp
            && c.state == ConnectionState::Stateless
            && c.remote.port() == 0)
}

fn is_exposed(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => !v4.is_loopback(),
        IpAddr::V6(v6) => !v6.is_loopback(),
    }
}

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let listening: Vec<_> = app
        .connections
        .connections
        .iter()
        .filter(|c| is_service(c))
        .collect();

    let header = Row::new(["PROTO", "LOCAL", "SCOPE", "PROCESS"]).style(t.title());
    let rows = listening.iter().map(|c| {
        let exposed = is_exposed(c.local.ip());
        let scope = if exposed { "exposed" } else { "local" };
        Row::new([
            Cell::from(c.protocol.to_string()),
            Cell::from(c.local.to_string()),
            Cell::from(scope),
            Cell::from(c.process_label()),
        ])
        .style(if exposed { t.error() } else { t.muted() })
    });

    let widths = [
        Constraint::Length(6),
        Constraint::Percentage(40),
        Constraint::Length(8),
        Constraint::Fill(1),
    ];

    let label = format!("listening ports ({})", listening.len());
    let table = Table::new(rows, widths)
        .header(header)
        .block(panel::rounded(t).title(panel::title(t, 'L', &label)));

    frame.render_widget(table, area);
}
