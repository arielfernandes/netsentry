use std::net::IpAddr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScanStatus {
    #[default]
    Idle,
    Running,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenPort {
    pub port: u16,
    pub service: &'static str,
    pub risky: bool,
    pub banner: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ScanSnapshot {
    pub target: Option<IpAddr>,
    pub status: ScanStatus,
    pub open: Vec<OpenPort>,
}
