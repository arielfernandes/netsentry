use netsentry_domain::security::Severity;

#[derive(Debug, Clone, Default)]
pub struct AlertsSnapshot {
    pub alerts: Vec<AlertView>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlertView {
    pub severity: Severity,
    pub title: String,
    pub detail: String,
}

impl AlertsSnapshot {
    pub fn highest_severity(&self) -> Option<Severity> {
        self.alerts.iter().map(|a| a.severity).max()
    }
}
