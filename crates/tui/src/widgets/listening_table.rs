use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::widgets::{Cell, Row, Table};

use netsentry_domain::connection::ConnectionState;

use crate::app::App;
use crate::widgets::panel;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let listening: Vec<_> = app
        .connections
        .connections
        .iter()
        .filter(|c| c.state == ConnectionState::Listen)
        .collect();

    let header = Row::new(["PROTO", "LOCAL", "PROCESS"]).style(t.title());
    let rows = listening.iter().map(|c| {
        Row::new([
            Cell::from(c.protocol.to_string()),
            Cell::from(c.local.to_string()),
            Cell::from(c.process_label()),
        ])
        .style(t.upload())
    });

    let widths = [
        Constraint::Length(6),
        Constraint::Percentage(45),
        Constraint::Fill(1),
    ];

    let label = format!("listening ports ({})", listening.len());
    let table = Table::new(rows, widths)
        .header(header)
        .block(panel::rounded(t).title(panel::title(t, 'L', &label)));

    frame.render_widget(table, area);
}
