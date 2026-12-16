use std::collections::{HashMap, HashSet};
use std::net::IpAddr;
use std::time::SystemTime;

use netsentry_domain::security::{Alert, AlertKind, Severity};
use netsentry_domain::shared::MacAddress;

use crate::AppError;
use crate::dto::{AlertView, AlertsSnapshot};
use crate::ports::{DeviceScanner, GatewaySource};

const ABSORB_WINDOW: u8 = 4;

pub struct MonitorSecurity<D: DeviceScanner, G: GatewaySource> {
    scanner: D,
    gateway: G,
    known_macs: HashSet<MacAddress>,
    gateway_mac: Option<MacAddress>,
    bindings: HashMap<IpAddr, MacAddress>,
    baseline_done: bool,
    absorb_ticks: u8,
    alerts: Vec<Alert>,
    seen: HashSet<String>,
}

impl<D: DeviceScanner, G: GatewaySource> MonitorSecurity<D, G> {
    pub fn new(scanner: D, gateway: G) -> Self {
        Self {
            scanner,
            gateway,
            known_macs: HashSet::new(),
            gateway_mac: None,
            bindings: HashMap::new(),
            baseline_done: false,
            absorb_ticks: 0,
            alerts: Vec::new(),
            seen: HashSet::new(),
        }
    }

    pub fn absorb_discovered(&mut self) {
        self.absorb_ticks = ABSORB_WINDOW;
    }

    pub fn clear(&mut self) {
        self.alerts.clear();
        self.seen.clear();
    }

    pub fn tick(&mut self) -> Result<AlertsSnapshot, AppError> {
        let devices = self.scanner.scan()?;
        let by_ip: HashMap<IpAddr, MacAddress> = devices.iter().map(|d| (d.ip, d.mac)).collect();
        let gateway_ip = self.gateway.default_gateway()?;

        if self.baseline_done {
            if self.absorb_ticks > 0 {
                if self.has_unknown(&devices, gateway_ip) {
                    self.absorb_ticks = ABSORB_WINDOW;
                } else {
                    self.absorb_ticks -= 1;
                }
            } else {
                self.check_new_devices(&devices, gateway_ip);
            }
            self.check_arp_spoofing(gateway_ip, &by_ip);
            self.check_mac_changes(&devices, gateway_ip);
        }

        for device in &devices {
            self.known_macs.insert(device.mac);
            self.bindings.insert(device.ip, device.mac);
        }
        if let Some(ip) = gateway_ip
            && let Some(mac) = by_ip.get(&ip)
        {
            self.gateway_mac.get_or_insert(*mac);
        }
        self.baseline_done = true;

        Ok(self.snapshot())
    }

    fn has_unknown(
        &self,
        devices: &[netsentry_domain::device::Device],
        gateway_ip: Option<IpAddr>,
    ) -> bool {
        devices
            .iter()
            .any(|d| !self.known_macs.contains(&d.mac) && Some(d.ip) != gateway_ip)
    }

    fn check_new_devices(
        &mut self,
        devices: &[netsentry_domain::device::Device],
        gateway_ip: Option<IpAddr>,
    ) {
        for device in devices {
            if self.known_macs.contains(&device.mac)
                || Some(device.ip) == gateway_ip
                || self.bindings.contains_key(&device.ip)
            {
                continue;
            }
            self.raise(
                format!("new-device:{}", device.mac),
                Alert {
                    kind: AlertKind::NewDeviceOnNetwork {
                        mac: device.mac,
                        ip: device.ip,
                    },
                    severity: Severity::Medium,
                    raised_at: SystemTime::now(),
                    acknowledged: false,
                },
            );
        }
    }

    fn check_mac_changes(
        &mut self,
        devices: &[netsentry_domain::device::Device],
        gateway_ip: Option<IpAddr>,
    ) {
        for device in devices {
            if Some(device.ip) == gateway_ip {
                continue;
            }
            if let Some(previous) = self.bindings.get(&device.ip).copied()
                && previous != device.mac
            {
                self.raise(
                    format!("mac-change:{}:{}", device.ip, device.mac),
                    Alert {
                        kind: AlertKind::MacChanged {
                            ip: device.ip,
                            previous,
                            current: device.mac,
                        },
                        severity: Severity::Medium,
                        raised_at: SystemTime::now(),
                        acknowledged: false,
                    },
                );
            }
        }
    }

    fn check_arp_spoofing(
        &mut self,
        gateway_ip: Option<IpAddr>,
        by_ip: &HashMap<IpAddr, MacAddress>,
    ) {
        let (Some(ip), Some(expected)) = (gateway_ip, self.gateway_mac) else {
            return;
        };
        let Some(observed) = by_ip.get(&ip) else {
            return;
        };
        if *observed != expected {
            self.raise(
                format!("arp-spoof:{ip}:{observed}"),
                Alert {
                    kind: AlertKind::ArpSpoofing {
                        ip,
                        expected,
                        observed: *observed,
                    },
                    severity: Severity::Critical,
                    raised_at: SystemTime::now(),
                    acknowledged: false,
                },
            );
        }
    }

    fn raise(&mut self, signature: String, alert: Alert) {
        if self.seen.insert(signature) {
            self.alerts.push(alert);
        }
    }

    fn snapshot(&self) -> AlertsSnapshot {
        let mut alerts: Vec<AlertView> = self.alerts.iter().map(describe).collect();
        alerts.sort_by_key(|a| std::cmp::Reverse(a.severity));
        AlertsSnapshot { alerts }
    }
}

fn describe(alert: &Alert) -> AlertView {
    let (title, detail) = match &alert.kind {
        AlertKind::NewDeviceOnNetwork { mac, ip } => {
            ("new device".to_string(), format!("{ip} ({mac})"))
        }
        AlertKind::ArpSpoofing {
            ip,
            expected,
            observed,
        } => (
            "ARP spoofing".to_string(),
            format!("{ip}: gateway MAC {expected} -> {observed}"),
        ),
        AlertKind::MacChanged {
            ip,
            previous,
            current,
        } => (
            "mac changed".to_string(),
            format!("{ip}: {previous} -> {current}"),
        ),
        AlertKind::PortScan {
            source,
            ports_probed,
        } => (
            "port scan".to_string(),
            format!("{source} probed {ports_probed} ports"),
        ),
        AlertKind::MaliciousEndpoint { ip, list } => {
            ("malicious endpoint".to_string(), format!("{ip} ({list})"))
        }
        AlertKind::UnusualUpload { process } => ("unusual upload".to_string(), process.clone()),
    };
    AlertView {
        severity: alert.severity,
        title,
        detail,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use netsentry_domain::device::{Device, TrustLevel};
    use std::cell::RefCell;
    use std::net::Ipv4Addr;

    struct FakeScanner(RefCell<Vec<Vec<Device>>>);
    struct FixedGateway(IpAddr);

    impl DeviceScanner for FakeScanner {
        fn scan(&self) -> Result<Vec<Device>, AppError> {
            Ok(self.0.borrow_mut().remove(0))
        }
    }

    impl GatewaySource for FixedGateway {
        fn default_gateway(&self) -> Result<Option<IpAddr>, AppError> {
            Ok(Some(self.0))
        }
    }

    fn device(ip: &str, mac: &str) -> Device {
        let now = SystemTime::now();
        Device {
            mac: mac.parse().unwrap(),
            ip: ip.parse().unwrap(),
            hostname: None,
            vendor: None,
            alias: None,
            trust: TrustLevel::Unknown,
            first_seen: now,
            last_seen: now,
        }
    }

    fn gw() -> IpAddr {
        IpAddr::V4(Ipv4Addr::new(192, 168, 0, 1))
    }

    #[test]
    fn raises_arp_spoofing_when_gateway_mac_changes() {
        let scanner = FakeScanner(RefCell::new(vec![
            vec![device("192.168.0.1", "aa:aa:aa:aa:aa:aa")],
            vec![device("192.168.0.1", "bb:bb:bb:bb:bb:bb")],
        ]));
        let mut uc = MonitorSecurity::new(scanner, FixedGateway(gw()));

        assert!(uc.tick().unwrap().alerts.is_empty());
        let snapshot = uc.tick().unwrap();

        assert_eq!(snapshot.alerts.len(), 1);
        assert_eq!(snapshot.alerts[0].severity, Severity::Critical);
        assert_eq!(snapshot.alerts[0].title, "ARP spoofing");
    }

    #[test]
    fn raises_new_device_once() {
        let intruder = vec![
            device("192.168.0.1", "aa:aa:aa:aa:aa:aa"),
            device("192.168.0.50", "cc:cc:cc:cc:cc:cc"),
        ];
        let scanner = FakeScanner(RefCell::new(vec![
            vec![device("192.168.0.1", "aa:aa:aa:aa:aa:aa")],
            intruder.clone(),
            intruder,
        ]));
        let mut uc = MonitorSecurity::new(scanner, FixedGateway(gw()));

        uc.tick().unwrap();
        let second = uc.tick().unwrap();
        let third = uc.tick().unwrap();

        assert_eq!(second.alerts.len(), 1);
        assert_eq!(second.alerts[0].title, "new device");
        assert_eq!(third.alerts.len(), 1);
    }

    #[test]
    fn raises_mac_changed_for_non_gateway_host() {
        let scanner = FakeScanner(RefCell::new(vec![
            vec![
                device("192.168.0.1", "aa:aa:aa:aa:aa:aa"),
                device("192.168.0.50", "cc:cc:cc:cc:cc:cc"),
            ],
            vec![
                device("192.168.0.1", "aa:aa:aa:aa:aa:aa"),
                device("192.168.0.50", "dd:dd:dd:dd:dd:dd"),
            ],
        ]));
        let mut uc = MonitorSecurity::new(scanner, FixedGateway(gw()));

        uc.tick().unwrap();
        let second = uc.tick().unwrap();

        assert_eq!(second.alerts.len(), 1);
        assert_eq!(second.alerts[0].title, "mac changed");
    }

    #[test]
    fn absorb_discovered_suppresses_new_device_alert() {
        let discovered = vec![
            device("192.168.0.1", "aa:aa:aa:aa:aa:aa"),
            device("192.168.0.50", "cc:cc:cc:cc:cc:cc"),
        ];
        let scanner = FakeScanner(RefCell::new(vec![
            vec![device("192.168.0.1", "aa:aa:aa:aa:aa:aa")],
            discovered.clone(),
            discovered,
        ]));
        let mut uc = MonitorSecurity::new(scanner, FixedGateway(gw()));

        uc.tick().unwrap();
        uc.absorb_discovered();
        let during = uc.tick().unwrap();
        let after = uc.tick().unwrap();

        assert!(during.alerts.is_empty());
        assert!(after.alerts.is_empty());
    }
}
