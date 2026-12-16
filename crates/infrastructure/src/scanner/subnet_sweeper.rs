use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};

use netsentry_application::AppError;

const PROBE_PORT: u16 = 9;

pub struct SubnetSweeper;

impl Default for SubnetSweeper {
    fn default() -> Self {
        Self::new()
    }
}

impl SubnetSweeper {
    pub fn new() -> Self {
        Self
    }

    pub fn sweep(&self) -> Result<(), AppError> {
        let local =
            local_ipv4().ok_or_else(|| AppError::port("discovery", "no local IPv4 address"))?;
        let socket = UdpSocket::bind("0.0.0.0:0").map_err(|e| AppError::port("discovery", e))?;

        for host in subnet_hosts(local) {
            let _ = socket.send_to(&[0u8], SocketAddr::new(IpAddr::V4(host), PROBE_PORT));
        }
        Ok(())
    }
}

fn local_ipv4() -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(v4) => Some(v4),
        IpAddr::V6(_) => None,
    }
}

fn subnet_hosts(ip: Ipv4Addr) -> Vec<Ipv4Addr> {
    let [a, b, c, _] = ip.octets();
    (1..=254).map(|last| Ipv4Addr::new(a, b, c, last)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sweeps_the_whole_slash_24() {
        let hosts = subnet_hosts(Ipv4Addr::new(192, 168, 0, 24));
        assert_eq!(hosts.len(), 254);
        assert_eq!(hosts[0], Ipv4Addr::new(192, 168, 0, 1));
        assert_eq!(hosts[253], Ipv4Addr::new(192, 168, 0, 254));
    }
}
