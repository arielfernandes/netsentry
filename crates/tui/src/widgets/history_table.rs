use std::time::{SystemTime, UNIX_EPOCH};

use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::widgets::{Cell, Row, Table};

use crate::app::App;
use crate::widgets::panel;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let now = unix_now();

    let endpoints: Vec<_> = app
        .history
        .endpoints
        .iter()
        .filter(|e| {
            app.matches_filter(&format!(
                "{} {} {}",
                e.process,
                e.remote_ip,
                e.country.clone().unwrap_or_default()
            ))
        })
        .collect();

    let header = Row::new([
        "PROCESS", "REMOTE", "PORT", "CC", "HITS", "SESS", "PATTERN", "FIRST", "LAST",
    ])
    .style(t.title());

    let rows = endpoints.iter().map(|e| {
        let (pattern, beacon) = match e.beacon_period_secs {
            Some(period) => (format!("beacon ~{}", human_period(period)), true),
            None => (String::new(), false),
        };
        let style = if beacon { t.error() } else { t.muted() };
        Row::new([
            Cell::from(e.process.clone()),
            Cell::from(e.remote_ip.clone()),
            Cell::from(e.remote_port.to_string()),
            Cell::from(e.country.clone().unwrap_or_default()),
            Cell::from(e.hits.to_string()),
            Cell::from(e.contacts.to_string()),
            Cell::from(pattern),
            Cell::from(ago(now, e.first_seen_unix)),
            Cell::from(ago(now, e.last_seen_unix)),
        ])
        .style(style)
    });

    let widths = [
        Constraint::Fill(2),
        Constraint::Fill(3),
        Constraint::Length(6),
        Constraint::Length(3),
        Constraint::Length(6),
        Constraint::Length(5),
        Constraint::Length(13),
        Constraint::Length(7),
        Constraint::Length(7),
    ];

    let label = format!("connection history ({})", endpoints.len());
    let table = Table::new(rows, widths)
        .header(header)
        .block(panel::rounded(t).title(panel::title(t, '6', &label)));

    frame.render_widget(table, area);
}

fn human_period(secs: u64) -> String {
    if secs < 90 {
        format!("{secs}s")
    } else if secs < 5400 {
        format!("{}m", (secs + 30) / 60)
    } else {
        format!("{}h", (secs + 1800) / 3600)
    }
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn ago(now: u64, then: u64) -> String {
    if then == 0 || now < then {
        return "-".to_string();
    }
    let secs = now - then;
    if secs < 60 {
        format!("{secs}s")
    } else if secs < 3600 {
        format!("{}m", secs / 60)
    } else if secs < 86400 {
        format!("{}h", secs / 3600)
    } else {
        format!("{}d", secs / 86400)
    }
}
