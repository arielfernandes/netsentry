#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Overview,
    Connections,
    Lan,
    Security,
    Capture,
}

impl View {
    pub const ALL: [View; 5] = [
        View::Overview,
        View::Connections,
        View::Lan,
        View::Security,
        View::Capture,
    ];

    pub fn label(self) -> &'static str {
        match self {
            View::Overview => "overview",
            View::Connections => "connections",
            View::Lan => "lan",
            View::Security => "security",
            View::Capture => "capture",
        }
    }

    pub fn key(self) -> char {
        match self {
            View::Overview => '1',
            View::Connections => '2',
            View::Lan => '3',
            View::Security => '4',
            View::Capture => '5',
        }
    }

    pub fn from_key(key: char) -> Option<View> {
        Self::ALL.into_iter().find(|v| v.key() == key)
    }
}
