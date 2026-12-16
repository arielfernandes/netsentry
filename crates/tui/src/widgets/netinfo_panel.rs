use std::net::IpAddr;

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::List;

use crate::app::App;
use crate::widgets::panel;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();
    let info = &app.net_info;
    let mut lines: Vec<Line> = Vec::new();

    let gateway = match info.gateway {
        Some(ip) => ip.to_string(),
        None => "unknown".to_string(),
    };
    lines.push(Line::from(vec![
        Span::styled("gateway  ", t.title()),
        Span::styled(gateway, t.accent()),
    ]));

    if info.resolvers.is_empty() {
        lines.push(Line::from(Span::styled("no resolvers found", t.muted())));
    } else {
        for resolver in &info.resolvers {
            let public = is_public(*resolver);
            let tag = if public { "  public" } else { "  local" };
            let style = if public { t.error() } else { t.download() };
            lines.push(Line::from(vec![
                Span::styled("dns      ", t.title()),
                Span::styled(resolver.to_string(), style),
                Span::styled(tag, t.muted()),
            ]));
        }
    }

    frame.render_widget(
        List::new(lines).block(panel::rounded(t).title(panel::title(t, 'N', "network"))),
        area,
    );
}

fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => !(v4.is_private() || v4.is_loopback() || v4.is_link_local()),
        IpAddr::V6(v6) => !v6.is_loopback(),
    }
}
