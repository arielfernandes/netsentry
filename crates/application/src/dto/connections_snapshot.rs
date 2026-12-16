use std::net::SocketAddr;

use netsentry_domain::connection::{ConnectionState, Protocol};
use netsentry_domain::process::ProcessId;

#[derive(Debug, Clone, Default)]
pub struct ConnectionsSnapshot {
    pub connections: Vec<ConnectionView>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionView {
    pub protocol: Protocol,
    pub state: ConnectionState,
    pub local: SocketAddr,
    pub remote: SocketAddr,
    pub pid: Option<ProcessId>,
    pub process: Option<String>,
    pub remote_hostname: Option<String>,
    pub country: Option<String>,
}

impl ConnectionView {
    pub fn remote_label(&self) -> String {
        match &self.remote_hostname {
            Some(host) => format!("{host}:{}", self.remote.port()),
            None => self.remote.to_string(),
        }
    }

    pub fn process_label(&self) -> String {
        match (&self.process, self.pid) {
            (Some(name), Some(pid)) => format!("{name} ({pid})"),
            (Some(name), None) => name.clone(),
            (None, Some(pid)) => format!("pid {pid}"),
            (None, None) => "-".into(),
        }
    }
}
