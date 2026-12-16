use std::net::IpAddr;
use std::time::Duration;

use crate::AppError;
use crate::dto::{OpenPort, ScanSnapshot, ScanStatus};
use crate::ports::PortScanner;

pub const TOP_PORTS: &[u16] = &[
    21, 22, 23, 25, 53, 80, 110, 111, 135, 139, 143, 161, 389, 443, 445, 465, 514, 515, 548, 554,
    587, 631, 636, 873, 993, 995, 1080, 1433, 1521, 1723, 1883, 2049, 2082, 2375, 3000, 3306, 3389,
    5000, 5060, 5353, 5432, 5900, 6379, 8008, 8009, 8080, 8443, 8888, 9000, 9100, 9200, 11211,
    27017, 32400,
];

const TIMEOUT: Duration = Duration::from_millis(400);

pub struct ScanTarget<S: PortScanner> {
    scanner: S,
}

impl<S: PortScanner> ScanTarget<S> {
    pub fn new(scanner: S) -> Self {
        Self { scanner }
    }

    pub fn run(&self, target: IpAddr) -> Result<ScanSnapshot, AppError> {
        let mut open_ports = self.scanner.scan(target, TOP_PORTS, TIMEOUT)?;
        open_ports.sort_unstable();

        let open = open_ports
            .into_iter()
            .map(|port| OpenPort {
                port,
                service: service_name(port),
                risky: is_risky(port),
                banner: None,
            })
            .collect();

        Ok(ScanSnapshot {
            target: Some(target),
            status: ScanStatus::Done,
            open,
        })
    }
}

pub fn service_name(port: u16) -> &'static str {
    match port {
        21 => "ftp",
        22 => "ssh",
        23 => "telnet",
        25 => "smtp",
        53 => "dns",
        80 | 8008 | 8080 | 8888 => "http",
        110 => "pop3",
        111 => "rpcbind",
        135 => "msrpc",
        139 | 445 => "smb",
        143 => "imap",
        161 => "snmp",
        389 => "ldap",
        443 | 8443 => "https",
        465 | 587 => "smtp-tls",
        514 => "syslog",
        515 | 9100 => "printer",
        548 => "afp",
        554 => "rtsp",
        631 => "ipp",
        636 => "ldaps",
        873 => "rsync",
        993 => "imaps",
        995 => "pop3s",
        1080 => "socks",
        1433 => "mssql",
        1521 => "oracle",
        1723 => "pptp",
        1883 => "mqtt",
        2049 => "nfs",
        2375 => "docker",
        3000 => "dev-http",
        3306 => "mysql",
        3389 => "rdp",
        5000 => "upnp",
        5060 => "sip",
        5353 => "mdns",
        5432 => "postgres",
        5900 => "vnc",
        6379 => "redis",
        8009 => "chromecast",
        9000 => "php-fpm",
        9200 => "elasticsearch",
        11211 => "memcached",
        27017 => "mongodb",
        32400 => "plex",
        _ => "unknown",
    }
}

fn is_risky(port: u16) -> bool {
    matches!(
        port,
        21 | 23
            | 111
            | 135
            | 139
            | 445
            | 1433
            | 2375
            | 3306
            | 3389
            | 5432
            | 5900
            | 6379
            | 9200
            | 11211
            | 27017
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeScanner(Vec<u16>);

    impl PortScanner for FakeScanner {
        fn scan(
            &self,
            _ip: IpAddr,
            _ports: &[u16],
            _timeout: Duration,
        ) -> Result<Vec<u16>, AppError> {
            Ok(self.0.clone())
        }
    }

    #[test]
    fn maps_open_ports_to_services_sorted() {
        let uc = ScanTarget::new(FakeScanner(vec![445, 22, 80]));
        let snapshot = uc.run("192.168.0.50".parse().unwrap()).unwrap();

        assert_eq!(snapshot.status, ScanStatus::Done);
        assert_eq!(snapshot.open.len(), 3);
        assert_eq!(snapshot.open[0].port, 22);
        assert_eq!(snapshot.open[0].service, "ssh");
        let smb = snapshot.open.iter().find(|p| p.port == 445).unwrap();
        assert!(smb.risky);
    }

    #[test]
    fn names_common_and_unknown_ports() {
        assert_eq!(service_name(443), "https");
        assert_eq!(service_name(12345), "unknown");
        assert!(is_risky(23));
        assert!(!is_risky(443));
    }
}
