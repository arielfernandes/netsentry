use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::widgets::{Block, Cell, Row, Table, TableState};

use crate::app::App;
use crate::format::compact_rate;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let header = Row::new(["IFACE", "▼ NOW", "▲ NOW", "▼ TOTAL", "▲ TOTAL"]).style(t.title());

    let rows = app.traffic.interfaces.iter().map(|i| {
        Row::new([
            Cell::from(i.name.to_string()),
            Cell::from(compact_rate(i.current.rx)).style(t.download()),
            Cell::from(compact_rate(i.current.tx)).style(t.upload()),
            Cell::from(i.total_rx.to_string()),
            Cell::from(i.total_tx.to_string()),
        ])
    });

    let widths = [
        Constraint::Fill(2),
        Constraint::Length(7),
        Constraint::Length(7),
        Constraint::Length(10),
        Constraint::Length(10),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .row_highlight_style(t.selected())
        .block(
            Block::bordered()
                .title(" Interfaces ")
                .title_style(t.title())
                .border_style(t.border()),
        );

    let mut state = TableState::default().with_selected(Some(app.selected_interface));
    frame.render_stateful_widget(table, area, &mut state);
}
