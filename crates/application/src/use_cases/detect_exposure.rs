use std::collections::HashSet;

use netsentry_domain::connection::ConnectionState;
use netsentry_domain::security::Severity;

use crate::AppError;
use crate::dto::{AlertView, AlertsSnapshot};
use crate::ports::{ConnectionSource, ThreatIntel};

const SUSPICIOUS_PORTS: &[(u16, &str)] = &[
    (23, "telnet"),
    (1080, "socks proxy"),
    (3389, "rdp"),
    (4444, "metasploit"),
    (4445, "metasploit"),
    (5900, "vnc"),
    (6667, "irc"),
    (6697, "irc tls"),
    (9001, "tor relay"),
    (9030, "tor dir"),
    (9050, "tor socks"),
    (31337, "backdoor"),
];

pub struct DetectExposure<C: ConnectionSource, T: ThreatIntel> {
    source: C,
    threat: T,
    known_listen: HashSet<u16>,
    baseline_done: bool,
    alerts: Vec<AlertView>,
    seen: HashSet<String>,
}

impl<C: ConnectionSource, T: ThreatIntel> DetectExposure<C, T> {
    pub fn new(source: C, threat: T) -> Self {
        Self {
            source,
            threat,
            known_listen: HashSet::new(),
            baseline_done: false,
            alerts: Vec::new(),
            seen: HashSet::new(),
        }
    }

    pub fn clear(&mut self) {
        self.alerts.clear();
        self.seen.clear();
    }

    pub fn tick(&mut self) -> Result<AlertsSnapshot, AppError> {
        let connections = self.source.list_connections()?;

        let listening: HashSet<u16> = connections
            .iter()
            .filter(|c| c.state == ConnectionState::Listen)
            .map(|c| c.key.local.port())
            .collect();

        if self.baseline_done {
            for port in &listening {
                if !self.known_listen.contains(port) {
                    self.raise(
                        format!("listen:{port}"),
                        Severity::High,
                        "listening port opened",
                        format!("local port {port} started listening"),
                    );
                }
            }
        }
        self.known_listen = listening;

        for connection in &connections {
            if connection.state != ConnectionState::Established {
                continue;
            }
            let port = connection.key.remote.port();
            if let Some((_, service)) = SUSPICIOUS_PORTS.iter().find(|(p, _)| *p == port) {
                self.raise(
                    format!("suspicious:{}", connection.key.remote),
                    Severity::Medium,
                    "suspicious destination",
                    format!("{} ({service})", connection.key.remote),
                );
            }
            let remote_ip = connection.key.remote.ip();
            if let Some(list) = self.threat.lookup(remote_ip) {
                self.raise(
                    format!("threat:{remote_ip}"),
                    Severity::High,
                    "malicious endpoint",
                    format!("{remote_ip} ({list})"),
                );
            }
        }

        self.baseline_done = true;
        Ok(self.snapshot())
    }

    fn raise(&mut self, key: String, severity: Severity, title: &str, detail: String) {
        if self.seen.insert(key) {
            self.alerts.push(AlertView {
                severity,
                title: title.to_string(),
                detail,
            });
        }
    }

    fn snapshot(&self) -> AlertsSnapshot {
        let mut alerts = self.alerts.clone();
        alerts.sort_by_key(|a| std::cmp::Reverse(a.severity));
        AlertsSnapshot { alerts }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use netsentry_domain::connection::{Connection, ConnectionKey, Protocol};
    use netsentry_domain::shared::ByteCount;
    use std::cell::RefCell;
    use std::net::{IpAddr, SocketAddr};

    struct FakeSource(RefCell<Vec<Vec<Connection>>>);

    impl ConnectionSource for FakeSource {
        fn list_connections(&self) -> Result<Vec<Connection>, AppError> {
            Ok(self.0.borrow_mut().remove(0))
        }
    }

    struct NoThreat;
    impl ThreatIntel for NoThreat {
        fn lookup(&self, _ip: IpAddr) -> Option<String> {
            None
        }
    }

    struct BlockOne(IpAddr);
    impl ThreatIntel for BlockOne {
        fn lookup(&self, ip: IpAddr) -> Option<String> {
            (ip == self.0).then(|| "testlist".to_string())
        }
    }

    fn conn(local: &str, remote: &str, state: ConnectionState) -> Connection {
        Connection {
            key: ConnectionKey {
                protocol: Protocol::Tcp,
                local: local.parse::<SocketAddr>().unwrap(),
                remote: remote.parse::<SocketAddr>().unwrap(),
            },
            state,
            owner: None,
            remote_hostname: None,
            bytes_in: ByteCount::default(),
            bytes_out: ByteCount::default(),
        }
    }

    #[test]
    fn flags_new_listening_port_after_baseline() {
        let source = FakeSource(RefCell::new(vec![
            vec![conn("0.0.0.0:22", "0.0.0.0:0", ConnectionState::Listen)],
            vec![
                conn("0.0.0.0:22", "0.0.0.0:0", ConnectionState::Listen),
                conn("0.0.0.0:8080", "0.0.0.0:0", ConnectionState::Listen),
            ],
        ]));
        let mut uc = DetectExposure::new(source, NoThreat);

        assert!(uc.tick().unwrap().alerts.is_empty());
        let second = uc.tick().unwrap();
        assert_eq!(second.alerts.len(), 1);
        assert_eq!(second.alerts[0].title, "listening port opened");
    }

    #[test]
    fn flags_suspicious_destination_once() {
        let source = FakeSource(RefCell::new(vec![
            vec![conn(
                "192.168.0.10:51000",
                "5.5.5.5:4444",
                ConnectionState::Established,
            )],
            vec![conn(
                "192.168.0.10:51000",
                "5.5.5.5:4444",
                ConnectionState::Established,
            )],
        ]));
        let mut uc = DetectExposure::new(source, NoThreat);

        let first = uc.tick().unwrap();
        assert_eq!(first.alerts.len(), 1);
        assert_eq!(first.alerts[0].title, "suspicious destination");
        let second = uc.tick().unwrap();
        assert_eq!(second.alerts.len(), 1);
    }

    #[test]
    fn flags_malicious_endpoint_from_threat_list() {
        let bad: IpAddr = "203.0.113.7".parse().unwrap();
        let source = FakeSource(RefCell::new(vec![vec![conn(
            "192.168.0.10:51000",
            "203.0.113.7:443",
            ConnectionState::Established,
        )]]));
        let mut uc = DetectExposure::new(source, BlockOne(bad));

        let snapshot = uc.tick().unwrap();
        assert_eq!(snapshot.alerts.len(), 1);
        assert_eq!(snapshot.alerts[0].title, "malicious endpoint");
        assert_eq!(snapshot.alerts[0].severity, Severity::High);
    }
}
