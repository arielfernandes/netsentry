use std::net::IpAddr;
use std::time::SystemTime;

use crate::shared::MacAddress;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TrustLevel {
    #[default]
    Unknown,
    Trusted,
    Blocked,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Device {
    pub mac: MacAddress,
    pub ip: IpAddr,
    pub hostname: Option<String>,
    pub vendor: Option<String>,
    pub alias: Option<String>,
    pub trust: TrustLevel,
    pub first_seen: SystemTime,
    pub last_seen: SystemTime,
}

impl Device {
    pub fn display_name(&self) -> &str {
        self.alias
            .as_deref()
            .or(self.hostname.as_deref())
            .or(self.vendor.as_deref())
            .unwrap_or("unknown")
    }

    pub fn is_intruder_candidate(&self) -> bool {
        self.trust == TrustLevel::Unknown
    }
}
