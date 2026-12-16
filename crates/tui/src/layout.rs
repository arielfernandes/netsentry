use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::widgets::Block;

use crate::app::App;
use crate::widgets;

pub fn render(frame: &mut Frame, app: &App) {
    let theme = app.theme();
    frame.render_widget(Block::new().style(theme.base()), frame.area());

    let [header, chart, middle, connections, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Percentage(40),
        Constraint::Percentage(30),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    let [interfaces, devices] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(middle);

    widgets::header::render(frame, header, app);
    widgets::traffic_chart::render(frame, chart, app);
    widgets::interfaces_table::render(frame, interfaces, app);
    widgets::devices_table::render(frame, devices, app);
    widgets::connections_table::render(frame, connections, app);
    widgets::footer::render(frame, footer, app);
}
