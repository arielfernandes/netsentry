#[derive(Debug, Clone, Default)]
pub struct HistorySnapshot {
    pub endpoints: Vec<EndpointView>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndpointView {
    pub process: String,
    pub remote_ip: String,
    pub remote_port: u16,
    pub country: Option<String>,
    pub hits: u64,
    pub contacts: u64,
    pub beacon_period_secs: Option<u64>,
    pub first_seen_unix: u64,
    pub last_seen_unix: u64,
}
