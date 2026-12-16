use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::widgets::Block;

use crate::app::App;
use crate::view::View;
use crate::widgets;

pub fn render(frame: &mut Frame, app: &App) {
    let theme = app.theme();
    frame.render_widget(Block::new().style(theme.base()), frame.area());

    let [header, tabs, body, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    widgets::header::render(frame, header, app);
    widgets::tabbar::render(frame, tabs, app);

    match app.view {
        View::Overview => overview(frame, body, app),
        View::Connections => widgets::connections_table::render(frame, body, app),
        View::Processes => widgets::processes_table::render(frame, body, app),
        View::Lan => lan(frame, body, app),
        View::Security => security(frame, body, app),
        View::History => widgets::history_table::render(frame, body, app),
        View::Capture => widgets::notice::render(
            frame,
            body,
            theme,
            '7',
            "capture",
            "Phase 7: packet capture, DNS/SNI and TLS interception (own devices)",
        ),
    }

    widgets::footer::render(frame, footer, app);
}

fn overview(frame: &mut Frame, area: Rect, app: &App) {
    let [chart, bottom] =
        Layout::vertical([Constraint::Percentage(55), Constraint::Fill(1)]).areas(area);
    let [interfaces, health, alerts] = Layout::horizontal([
        Constraint::Percentage(40),
        Constraint::Percentage(30),
        Constraint::Fill(1),
    ])
    .areas(bottom);

    widgets::traffic_chart::render(frame, chart, app);
    widgets::interfaces_table::render(frame, interfaces, app);
    widgets::health_panel::render(frame, health, app);
    widgets::alerts_panel::render(frame, alerts, app);
}

fn lan(frame: &mut Frame, area: Rect, app: &App) {
    let [devices, scan] =
        Layout::horizontal([Constraint::Percentage(60), Constraint::Fill(1)]).areas(area);

    widgets::devices_table::render(frame, devices, app);
    widgets::scan_panel::render(frame, scan, app);
}

fn security(frame: &mut Frame, area: Rect, app: &App) {
    let [alerts, bottom] =
        Layout::vertical([Constraint::Percentage(50), Constraint::Fill(1)]).areas(area);
    let [listening, netinfo] =
        Layout::horizontal([Constraint::Percentage(62), Constraint::Fill(1)]).areas(bottom);

    widgets::alerts_panel::render(frame, alerts, app);
    widgets::listening_table::render(frame, listening, app);
    widgets::netinfo_panel::render(frame, netinfo, app);
}
