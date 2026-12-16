use ratatui::style::{Color, Modifier, Style};

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub name: &'static str,
    background: Color,
    foreground: Color,
    border: Color,
    title: Color,
    accent: Color,
    download: Color,
    upload: Color,
    muted: Color,
    error: Color,
}

impl Theme {
    pub const ALL: [Theme; 4] = [MATRIX, CYBERPUNK, AMBER, BTOP];

    pub fn index_of(name: &str) -> usize {
        Self::ALL
            .iter()
            .position(|t| t.name == name)
            .unwrap_or_else(|| Self::ALL.iter().position(|t| t.name == "btop").unwrap_or(0))
    }

    pub fn base(&self) -> Style {
        Style::new().bg(self.background).fg(self.foreground)
    }

    pub fn border(&self) -> Style {
        Style::new().fg(self.border)
    }

    pub fn title(&self) -> Style {
        Style::new().fg(self.title).add_modifier(Modifier::BOLD)
    }

    pub fn muted(&self) -> Style {
        Style::new().fg(self.muted)
    }

    pub fn accent(&self) -> Style {
        Style::new().fg(self.accent)
    }

    pub fn hotkey(&self) -> Style {
        Style::new().fg(self.accent).add_modifier(Modifier::BOLD)
    }

    pub fn selected(&self) -> Style {
        Style::new()
            .fg(self.background)
            .bg(self.accent)
            .add_modifier(Modifier::BOLD)
    }

    pub fn download(&self) -> Style {
        Style::new().fg(self.download)
    }

    pub fn upload(&self) -> Style {
        Style::new().fg(self.upload)
    }

    pub fn error(&self) -> Style {
        Style::new().fg(self.error).add_modifier(Modifier::BOLD)
    }
}

const MATRIX: Theme = Theme {
    name: "matrix",
    background: Color::Rgb(0, 8, 0),
    foreground: Color::Rgb(0, 255, 65),
    border: Color::Rgb(0, 110, 30),
    title: Color::Rgb(180, 255, 180),
    accent: Color::Rgb(0, 255, 65),
    download: Color::Rgb(0, 255, 65),
    upload: Color::Rgb(0, 160, 40),
    muted: Color::Rgb(0, 120, 35),
    error: Color::Rgb(255, 60, 60),
};

const CYBERPUNK: Theme = Theme {
    name: "cyberpunk",
    background: Color::Rgb(10, 5, 20),
    foreground: Color::Rgb(220, 220, 255),
    border: Color::Rgb(120, 40, 160),
    title: Color::Rgb(255, 240, 0),
    accent: Color::Rgb(255, 0, 170),
    download: Color::Rgb(0, 240, 255),
    upload: Color::Rgb(255, 0, 170),
    muted: Color::Rgb(130, 100, 170),
    error: Color::Rgb(255, 50, 50),
};

const AMBER: Theme = Theme {
    name: "amber",
    background: Color::Rgb(15, 8, 0),
    foreground: Color::Rgb(255, 176, 0),
    border: Color::Rgb(140, 90, 0),
    title: Color::Rgb(255, 210, 120),
    accent: Color::Rgb(255, 176, 0),
    download: Color::Rgb(255, 200, 40),
    upload: Color::Rgb(220, 120, 0),
    muted: Color::Rgb(150, 100, 20),
    error: Color::Rgb(255, 70, 40),
};

const BTOP: Theme = Theme {
    name: "btop",
    background: Color::Reset,
    foreground: Color::Rgb(230, 230, 240),
    border: Color::Rgb(90, 100, 120),
    title: Color::Rgb(230, 230, 240),
    accent: Color::Rgb(120, 200, 255),
    download: Color::Rgb(80, 220, 140),
    upload: Color::Rgb(255, 120, 160),
    muted: Color::Rgb(120, 120, 140),
    error: Color::Rgb(255, 90, 90),
};
