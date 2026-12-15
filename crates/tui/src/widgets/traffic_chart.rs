use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::symbols::Marker;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Axis, Block, Chart, Dataset, GraphType, Paragraph};

use crate::app::App;
use crate::theme;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::bordered().border_style(theme::border());

    let Some(iface) = app.traffic.interfaces.get(app.selected_interface) else {
        let p = Paragraph::new("collecting samples...")
            .style(theme::muted())
            .block(block.title(" Traffic "));
        frame.render_widget(p, area);
        return;
    };

    let to_mbps = |v: f64| v * 8.0 / 1e6;
    let len = iface.history.len();
    let rx: Vec<(f64, f64)> = iface
        .history
        .iter()
        .enumerate()
        .map(|(i, r)| (i as f64, to_mbps(r.rx.bytes_per_second())))
        .collect();
    let tx: Vec<(f64, f64)> = iface
        .history
        .iter()
        .enumerate()
        .map(|(i, r)| (i as f64, to_mbps(r.tx.bytes_per_second())))
        .collect();

    let peak = to_mbps(
        iface
            .peak_rx
            .bytes_per_second()
            .max(iface.peak_tx.bytes_per_second()),
    )
    .max(0.1)
        * 1.1;

    let title = Line::from(vec![
        Span::styled(format!(" Traffic · {} ", iface.name), theme::title()),
        Span::styled(
            format!("▼ {} ", iface.current.rx),
            Style::new().fg(theme::DOWNLOAD),
        ),
        Span::styled(
            format!("▲ {} ", iface.current.tx),
            Style::new().fg(theme::UPLOAD),
        ),
        Span::styled(
            format!("· peak ▼ {} ▲ {} ", iface.peak_rx, iface.peak_tx),
            theme::muted(),
        ),
    ]);

    let datasets = vec![
        Dataset::default()
            .name("download")
            .marker(Marker::Braille)
            .graph_type(GraphType::Line)
            .style(Style::new().fg(theme::DOWNLOAD))
            .data(&rx),
        Dataset::default()
            .name("upload")
            .marker(Marker::Braille)
            .graph_type(GraphType::Line)
            .style(Style::new().fg(theme::UPLOAD))
            .data(&tx),
    ];

    let chart = Chart::new(datasets)
        .block(block.title(title))
        .x_axis(Axis::default().bounds([0.0, len.max(2) as f64 - 1.0]))
        .y_axis(
            Axis::default()
                .style(theme::muted())
                .bounds([0.0, peak])
                .labels([Line::from("0"), Line::from(format!("{peak:.1} Mbps"))]),
        );
    frame.render_widget(chart, area);
}
