use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};

use crate::app::App;
use crate::view::View;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let t = app.theme();

    if let Some((_, buffer)) = &app.editing {
        let line = Line::from(vec![
            Span::styled(" alias ", t.selected()),
            Span::styled(format!(" {buffer}"), t.title()),
            Span::styled("_", t.accent()),
            Span::styled("   enter save · esc cancel", t.muted()),
        ]);
        frame.render_widget(line, area);
        return;
    }

    let mut spans = vec![
        Span::styled(" 1-6 ", t.selected()),
        Span::styled(" views  ", t.muted()),
        Span::styled(" ↑/↓ ", t.selected()),
        Span::styled(" select  ", t.muted()),
    ];
    if app.view == View::Lan {
        spans.push(Span::styled(" s ", t.selected()));
        spans.push(Span::styled(" scan  ", t.muted()));
        spans.push(Span::styled(" d ", t.selected()));
        spans.push(Span::styled(" discover  ", t.muted()));
        spans.push(Span::styled(" f/b/u ", t.selected()));
        spans.push(Span::styled(" trust  ", t.muted()));
        spans.push(Span::styled(" a ", t.selected()));
        spans.push(Span::styled(" alias  ", t.muted()));
    }
    if app.view == View::Security {
        spans.push(Span::styled(" x ", t.selected()));
        spans.push(Span::styled(" clear  ", t.muted()));
    }
    spans.push(Span::styled(" e ", t.selected()));
    spans.push(Span::styled(" export  ", t.muted()));
    spans.push(Span::styled(" t ", t.selected()));
    spans.push(Span::styled(" theme  ", t.muted()));
    spans.push(Span::styled(" q ", t.selected()));
    spans.push(Span::styled(" quit ", t.muted()));

    let alerts = app.alerts.alerts.len();
    if alerts > 0 {
        spans.push(Span::styled(
            format!("  ⚠ {alerts} alert(s) · press 5"),
            t.error(),
        ));
    }
    if let Some(err) = &app.last_error {
        spans.push(Span::styled(format!("  ⚠ {err}"), t.error()));
    }
    if let Some(notice) = &app.notice {
        spans.push(Span::styled(format!("  ✓ {notice}"), t.accent()));
    }
    frame.render_widget(Line::from(spans), area);
}
