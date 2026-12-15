use std::fmt;
use std::net::SocketAddr;

use crate::process::ProcessId;
use crate::shared::ByteCount;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Protocol {
    Tcp,
    Udp,
    Icmp,
    Quic,
}

impl fmt::Display for Protocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Tcp => "TCP",
            Self::Udp => "UDP",
            Self::Icmp => "ICMP",
            Self::Quic => "QUIC",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConnectionState {
    Listen,
    SynSent,
    Established,
    TimeWait,
    Closing,
    Closed,
    Stateless,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConnectionKey {
    pub protocol: Protocol,
    pub local: SocketAddr,
    pub remote: SocketAddr,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Connection {
    pub key: ConnectionKey,
    pub state: ConnectionState,
    pub owner: Option<ProcessId>,
    pub remote_hostname: Option<String>,
    pub bytes_in: ByteCount,
    pub bytes_out: ByteCount,
}

impl Connection {
    pub fn is_listening(&self) -> bool {
        self.state == ConnectionState::Listen
    }
}
