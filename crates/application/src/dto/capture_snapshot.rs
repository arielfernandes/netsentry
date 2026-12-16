#[derive(Debug, Clone, Default)]
pub struct CaptureSnapshot {
    pub available: bool,
    pub reason: Option<String>,
    pub events: Vec<CaptureEvent>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureEvent {
    pub source: String,
    pub kind: String,
    pub host: String,
    pub hits: u64,
}
