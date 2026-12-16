use std::net::IpAddr;
use std::time::SystemTime;

use crate::shared::MacAddress;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Info,
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AlertKind {
    NewDeviceOnNetwork {
        mac: MacAddress,
        ip: IpAddr,
    },
    ArpSpoofing {
        ip: IpAddr,
        expected: MacAddress,
        observed: MacAddress,
    },
    MacChanged {
        ip: IpAddr,
        previous: MacAddress,
        current: MacAddress,
    },
    PortScan {
        source: IpAddr,
        ports_probed: usize,
    },
    MaliciousEndpoint {
        ip: IpAddr,
        list: String,
    },
    UnusualUpload {
        process: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Alert {
    pub kind: AlertKind,
    pub severity: Severity,
    pub raised_at: SystemTime,
    pub acknowledged: bool,
}
