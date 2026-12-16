use std::net::IpAddr;

#[derive(Debug, Clone, Default)]
pub struct NetInfo {
    pub gateway: Option<IpAddr>,
    pub resolvers: Vec<IpAddr>,
}
