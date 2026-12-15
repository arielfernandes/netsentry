use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};

use crate::app::App;
use crate::widgets;

pub fn render(frame: &mut Frame, app: &App) {
    let [header, chart, middle, connections, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Percentage(40),
        Constraint::Percentage(30),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    let [interfaces, processes] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(middle);

    widgets::header::render(frame, header, app);
    widgets::traffic_chart::render(frame, chart, app);
    widgets::interfaces_table::render(frame, interfaces, app);
    widgets::placeholder::render(
        frame,
        processes,
        " Processes ",
        "Phase 2: bandwidth per process",
    );
    widgets::placeholder::render(
        frame,
        connections,
        " Connections ",
        "Phase 2: connections, domains, GeoIP",
    );
    widgets::footer::render(frame, footer, app);
}
