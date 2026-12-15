use ratatui::style::{Color, Modifier, Style};

pub const BORDER: Color = Color::Rgb(90, 100, 120);
pub const TITLE: Color = Color::Rgb(230, 230, 240);
pub const ACCENT: Color = Color::Rgb(120, 200, 255);
pub const DOWNLOAD: Color = Color::Rgb(80, 220, 140);
pub const UPLOAD: Color = Color::Rgb(255, 120, 160);
pub const MUTED: Color = Color::Rgb(120, 120, 140);
pub const ERROR: Color = Color::Rgb(255, 90, 90);

pub fn border() -> Style {
    Style::new().fg(BORDER)
}

pub fn title() -> Style {
    Style::new().fg(TITLE).add_modifier(Modifier::BOLD)
}

pub fn muted() -> Style {
    Style::new().fg(MUTED)
}

pub fn selected() -> Style {
    Style::new()
        .fg(ACCENT)
        .add_modifier(Modifier::BOLD | Modifier::REVERSED)
}
