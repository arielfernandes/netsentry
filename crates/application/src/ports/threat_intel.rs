use std::net::IpAddr;

pub trait ThreatIntel {
    fn lookup(&self, ip: IpAddr) -> Option<String>;
}
