use std::collections::{HashMap, HashSet};
use std::net::IpAddr;
use std::time::{Duration, SystemTime};

use netsentry_domain::shared::MacAddress;

use crate::AppError;
use crate::dto::{DeviceView, DevicesSnapshot};
use crate::marks::DeviceMarks;
use crate::ports::DeviceScanner;

const RETENTION: Duration = Duration::from_secs(600);

struct Seen {
    ip: IpAddr,
    vendor: Option<String>,
    display: String,
    first_seen: SystemTime,
    last_seen: SystemTime,
}

pub struct MonitorDevices<S: DeviceScanner> {
    scanner: S,
    marks: DeviceMarks,
    history: HashMap<MacAddress, Seen>,
    known: HashSet<MacAddress>,
    baseline_done: bool,
}

impl<S: DeviceScanner> MonitorDevices<S> {
    pub fn new(scanner: S, marks: DeviceMarks) -> Self {
        Self {
            scanner,
            marks,
            history: HashMap::new(),
            known: HashSet::new(),
            baseline_done: false,
        }
    }

    pub fn tick(&mut self) -> Result<DevicesSnapshot, AppError> {
        let devices = self.scanner.scan()?;
        let marks = self.marks.lock().ok().map(|guard| guard.clone());
        let now = SystemTime::now();

        let present: HashSet<MacAddress> = devices.iter().map(|d| d.mac).collect();
        for d in &devices {
            let entry = self.history.entry(d.mac).or_insert(Seen {
                ip: d.ip,
                vendor: d.vendor.clone(),
                display: d.display_name().to_string(),
                first_seen: now,
                last_seen: now,
            });
            entry.ip = d.ip;
            entry.vendor = d.vendor.clone();
            entry.display = d.display_name().to_string();
            entry.last_seen = now;
        }

        self.history.retain(|mac, seen| {
            present.contains(mac)
                || now
                    .duration_since(seen.last_seen)
                    .map(|age| age < RETENTION)
                    .unwrap_or(true)
        });

        let mut views: Vec<DeviceView> = self
            .history
            .iter()
            .map(|(mac, seen)| {
                let is_new = self.baseline_done && !self.known.contains(mac);
                let mark = marks.as_ref().and_then(|m| m.get(mac));
                let name = mark
                    .and_then(|m| m.alias.clone())
                    .unwrap_or_else(|| seen.display.clone());
                let trust = mark.map(|m| m.trust).unwrap_or_default();
                DeviceView {
                    name,
                    mac: *mac,
                    ip: seen.ip,
                    vendor: seen.vendor.clone(),
                    trust,
                    is_new,
                    online: present.contains(mac),
                    first_seen: seen.first_seen,
                }
            })
            .collect();

        for mac in &present {
            self.known.insert(*mac);
        }
        self.baseline_done = true;

        views.sort_by_key(|d| d.ip);
        Ok(DevicesSnapshot { devices: views })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use netsentry_domain::device::{Device, TrustLevel};
    use std::cell::RefCell;
    use std::net::{IpAddr, Ipv4Addr};
    use std::time::SystemTime;

    struct FakeScanner(RefCell<Vec<Vec<Device>>>);

    impl DeviceScanner for FakeScanner {
        fn scan(&self) -> Result<Vec<Device>, AppError> {
            Ok(self.0.borrow_mut().remove(0))
        }
    }

    fn device(last_octet: u8, mac: &str) -> Device {
        let now = SystemTime::now();
        Device {
            mac: mac.parse().unwrap(),
            ip: IpAddr::V4(Ipv4Addr::new(192, 168, 0, last_octet)),
            hostname: None,
            vendor: None,
            alias: None,
            trust: TrustLevel::Unknown,
            first_seen: now,
            last_seen: now,
        }
    }

    #[test]
    fn flags_new_devices_only_on_first_sight() {
        let scanner = FakeScanner(RefCell::new(vec![
            vec![device(1, "a4:63:a1:3f:d7:11")],
            vec![
                device(1, "a4:63:a1:3f:d7:11"),
                device(50, "de:ad:be:ef:00:11"),
            ],
        ]));
        let mut uc = MonitorDevices::new(scanner, DeviceMarks::default());

        let first = uc.tick().unwrap();
        assert!(!first.devices[0].is_new);

        let second = uc.tick().unwrap();
        assert_eq!(second.devices.len(), 2);
        assert!(!second.devices[0].is_new);
        assert!(second.devices[1].is_new);
    }

    #[test]
    fn applies_stored_mark() {
        let scanner = FakeScanner(RefCell::new(vec![vec![device(1, "a4:63:a1:3f:d7:11")]]));
        let marks = DeviceMarks::default();
        marks.lock().unwrap().insert(
            "a4:63:a1:3f:d7:11".parse().unwrap(),
            crate::marks::DeviceMark {
                alias: Some("router".to_string()),
                trust: TrustLevel::Trusted,
            },
        );
        let mut uc = MonitorDevices::new(scanner, marks);

        let snapshot = uc.tick().unwrap();
        assert_eq!(snapshot.devices[0].name, "router");
        assert_eq!(snapshot.devices[0].trust, TrustLevel::Trusted);
    }
}
