use std::collections::HashMap;

use netsentry_domain::connection::ConnectionState;
use netsentry_domain::process::{Process, ProcessId};

use crate::AppError;
use crate::dto::{ConnectionView, ConnectionsSnapshot};
use crate::ports::{ConnectionSource, ProcessResolver};

pub struct MonitorConnections<C: ConnectionSource, R: ProcessResolver> {
    source: C,
    resolver: R,
}

impl<C: ConnectionSource, R: ProcessResolver> MonitorConnections<C, R> {
    pub fn new(source: C, resolver: R) -> Self {
        Self { source, resolver }
    }

    pub fn tick(&self) -> Result<ConnectionsSnapshot, AppError> {
        let connections = self.source.list_connections()?;
        let mut processes: HashMap<ProcessId, Option<Process>> = HashMap::new();

        let mut views: Vec<ConnectionView> = connections
            .into_iter()
            .map(|c| {
                let process = c.owner.and_then(|pid| {
                    processes
                        .entry(pid)
                        .or_insert_with(|| self.resolver.resolve(pid).ok().flatten())
                        .clone()
                });
                ConnectionView {
                    protocol: c.key.protocol,
                    state: c.state,
                    local: c.key.local,
                    remote: c.key.remote,
                    pid: c.owner,
                    process: process.map(|p| p.name),
                    remote_hostname: c.remote_hostname,
                    country: None,
                }
            })
            .collect();

        views.sort_by(|a, b| {
            state_rank(a.state)
                .cmp(&state_rank(b.state))
                .then_with(|| a.process.cmp(&b.process))
                .then_with(|| a.remote.cmp(&b.remote))
        });

        Ok(ConnectionsSnapshot { connections: views })
    }
}

fn state_rank(state: ConnectionState) -> u8 {
    match state {
        ConnectionState::Established => 0,
        ConnectionState::SynSent => 1,
        ConnectionState::Listen => 2,
        ConnectionState::TimeWait => 3,
        ConnectionState::Closing => 4,
        ConnectionState::Stateless => 5,
        ConnectionState::Closed => 6,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use netsentry_domain::connection::{Connection, ConnectionKey, Protocol};
    use netsentry_domain::shared::ByteCount;
    use std::net::SocketAddr;

    struct FakeConnections(Vec<Connection>);
    struct FakeProcesses;

    impl ConnectionSource for FakeConnections {
        fn list_connections(&self) -> Result<Vec<Connection>, AppError> {
            Ok(self.0.clone())
        }
    }

    impl ProcessResolver for FakeProcesses {
        fn resolve(&self, pid: ProcessId) -> Result<Option<Process>, AppError> {
            Ok(Some(Process {
                pid,
                name: format!("proc{}", pid.0),
                user: None,
                command_line: None,
            }))
        }
    }

    fn conn(remote_port: u16, state: ConnectionState, pid: Option<u32>) -> Connection {
        let local: SocketAddr = "127.0.0.1:1234".parse().unwrap();
        let remote: SocketAddr = format!("93.184.216.34:{remote_port}").parse().unwrap();
        Connection {
            key: ConnectionKey {
                protocol: Protocol::Tcp,
                local,
                remote,
            },
            state,
            owner: pid.map(ProcessId),
            remote_hostname: None,
            bytes_in: ByteCount::ZERO,
            bytes_out: ByteCount::ZERO,
        }
    }

    #[test]
    fn resolves_owner_and_orders_established_first() {
        let source = FakeConnections(vec![
            conn(80, ConnectionState::Listen, Some(10)),
            conn(443, ConnectionState::Established, Some(20)),
        ]);
        let uc = MonitorConnections::new(source, FakeProcesses);

        let snapshot = uc.tick().unwrap();

        assert_eq!(snapshot.connections.len(), 2);
        assert_eq!(snapshot.connections[0].state, ConnectionState::Established);
        assert_eq!(snapshot.connections[0].process.as_deref(), Some("proc20"));
        assert_eq!(snapshot.connections[1].state, ConnectionState::Listen);
    }

    #[test]
    fn keeps_connections_without_owner() {
        let source = FakeConnections(vec![conn(443, ConnectionState::Established, None)]);
        let uc = MonitorConnections::new(source, FakeProcesses);

        let snapshot = uc.tick().unwrap();

        assert_eq!(snapshot.connections.len(), 1);
        assert!(snapshot.connections[0].process.is_none());
    }
}
