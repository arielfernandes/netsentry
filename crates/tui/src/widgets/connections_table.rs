use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::widgets::{Block, Cell, Row, Table};

use netsentry_application::dto::ConnectionView;
use netsentry_domain::connection::ConnectionState;

use crate::app::App;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let connections = &app.connections.connections;

    let header = Row::new(["PROTO", "STATE", "LOCAL", "REMOTE", "PROCESS"]).style(t.title());

    let rows = connections.iter().map(|c| {
        Row::new([
            Cell::from(c.protocol.to_string()),
            Cell::from(state_label(c.state)),
            Cell::from(c.local.to_string()),
            Cell::from(c.remote_label()),
            Cell::from(c.process_label()),
        ])
        .style(row_style(c, t))
    });

    let widths = [
        Constraint::Length(5),
        Constraint::Length(11),
        Constraint::Percentage(25),
        Constraint::Percentage(30),
        Constraint::Fill(1),
    ];

    let title = format!(" Connections ({}) ", connections.len());
    let table = Table::new(rows, widths).header(header).block(
        Block::bordered()
            .title(title)
            .title_style(t.title())
            .border_style(t.border()),
    );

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
