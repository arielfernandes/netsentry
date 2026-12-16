#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Overview,
    Connections,
    Processes,
    Lan,
    Security,
    History,
    Capture,
}

impl View {
    pub const ALL: [View; 7] = [
        View::Overview,
        View::Connections,
        View::Processes,
        View::Lan,
        View::Security,
        View::History,
        View::Capture,
    ];

    pub fn label(self) -> &'static str {
        match self {
            View::Overview => "overview",
            View::Connections => "connections",
            View::Processes => "processes",
            View::Lan => "lan",
            View::Security => "security",
            View::History => "history",
            View::Capture => "capture",
        }
    }

    pub fn key(self) -> char {
        match self {
            View::Overview => '1',
            View::Connections => '2',
            View::Processes => '3',
            View::Lan => '4',
            View::Security => '5',
            View::History => '6',
            View::Capture => '7',
        }
    }

    pub fn from_key(key: char) -> Option<View> {
        Self::ALL.into_iter().find(|v| v.key() == key)
    }
}
