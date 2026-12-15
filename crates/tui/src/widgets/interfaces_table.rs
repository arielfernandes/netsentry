use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::Style;
use ratatui::widgets::{Block, Cell, Row, Table, TableState};

use crate::app::App;
use crate::format::compact_rate;
use crate::theme;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let header = Row::new(["IFACE", "▼ NOW", "▲ NOW", "▼ TOTAL", "▲ TOTAL"]).style(theme::title());

    let rows = app.traffic.interfaces.iter().map(|i| {
        Row::new([
            Cell::from(i.name.to_string()),
            Cell::from(compact_rate(i.current.rx)).style(Style::new().fg(theme::DOWNLOAD)),
            Cell::from(compact_rate(i.current.tx)).style(Style::new().fg(theme::UPLOAD)),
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
        .row_highlight_style(theme::selected())
        .block(
            Block::bordered()
                .title(" Interfaces ")
                .title_style(theme::title())
                .border_style(theme::border()),
        );

    let mut state = TableState::default().with_selected(Some(app.selected_interface));
    frame.render_stateful_widget(table, area, &mut state);
}
