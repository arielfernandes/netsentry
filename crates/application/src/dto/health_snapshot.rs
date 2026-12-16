use std::net::IpAddr;

#[derive(Debug, Clone, Default)]
pub struct HealthSnapshot {
    pub targets: Vec<HealthView>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HealthView {
    pub label: String,
    pub target: IpAddr,
    pub last_ms: Option<f64>,
    pub avg_ms: f64,
    pub jitter_ms: f64,
    pub loss_pct: f64,
}
