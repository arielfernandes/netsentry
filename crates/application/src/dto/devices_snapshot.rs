use std::net::IpAddr;
use std::time::SystemTime;

use netsentry_domain::device::TrustLevel;
use netsentry_domain::shared::MacAddress;

#[derive(Debug, Clone, Default)]
pub struct DevicesSnapshot {
    pub devices: Vec<DeviceView>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceView {
    pub mac: MacAddress,
    pub ip: IpAddr,
    pub name: String,
    pub vendor: Option<String>,
    pub trust: TrustLevel,
    pub is_new: bool,
    pub online: bool,
    pub first_seen: SystemTime,
}
