use std::collections::{BTreeMap, HashSet};

use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::widgets::{Cell, Row, Table};

use netsentry_domain::connection::ConnectionState;

use crate::app::App;
use crate::widgets::panel;

struct ProcessRow {
    label: String,
    established: usize,
    listening: usize,
    total: usize,
    remotes: HashSet<String>,
}

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let mut groups: BTreeMap<String, ProcessRow> = BTreeMap::new();

    for c in &app.connections.connections {
        let entry = groups
            .entry(c.process_label())
            .or_insert_with(|| ProcessRow {
                label: c.process_label(),
                established: 0,
                listening: 0,
                total: 0,
                remotes: HashSet::new(),
            });
        entry.total += 1;
        match c.state {
            ConnectionState::Established => {
                entry.established += 1;
                entry.remotes.insert(c.remote.ip().to_string());
            }
            ConnectionState::Listen => entry.listening += 1,
            _ => {}
        }
    }

    let mut rows: Vec<ProcessRow> = groups
        .into_values()
        .filter(|p| app.matches_filter(&p.label))
        .collect();
    rows.sort_by(|a, b| {
        b.established
            .cmp(&a.established)
            .then(b.total.cmp(&a.total))
            .then(a.label.cmp(&b.label))
    });

    let header = Row::new(["PROCESS", "CONNS", "ACTIVE", "LISTEN", "PEERS"]).style(t.title());

    let table_rows = rows.iter().map(|p| {
        Row::new([
            Cell::from(p.label.clone()),
            Cell::from(p.total.to_string()),
            Cell::from(p.established.to_string()),
            Cell::from(p.listening.to_string()),
            Cell::from(p.remotes.len().to_string()),
        ])
        .style(style_for(p, t))
    });

    let widths = [
        Constraint::Fill(1),
        Constraint::Length(7),
        Constraint::Length(7),
        Constraint::Length(7),
        Constraint::Length(7),
    ];

    let label = format!("processes ({})", rows.len());
    let table = Table::new(table_rows, widths)
        .header(header)
        .block(panel::rounded(t).title(panel::title(t, '3', &label)));

    frame.render_widget(table, area);
}

fn style_for(p: &ProcessRow, t: &crate::theme::Theme) -> ratatui::style::Style {
    if p.established > 0 {
        t.download()
    } else if p.listening > 0 {
        t.upload()
    } else {
        t.muted()
    }
}
