use std::collections::HashSet;

use netsentry_domain::shared::MacAddress;

use crate::AppError;
use crate::dto::{DeviceView, DevicesSnapshot};
use crate::marks::DeviceMarks;
use crate::ports::DeviceScanner;

pub struct MonitorDevices<S: DeviceScanner> {
    scanner: S,
    marks: DeviceMarks,
    known: HashSet<MacAddress>,
    baseline_done: bool,
}

impl<S: DeviceScanner> MonitorDevices<S> {
    pub fn new(scanner: S, marks: DeviceMarks) -> Self {
        Self {
            scanner,
            marks,
            known: HashSet::new(),
            baseline_done: false,
        }
    }

    pub fn tick(&mut self) -> Result<DevicesSnapshot, AppError> {
        let devices = self.scanner.scan()?;
        let marks = self.marks.lock().ok().map(|guard| guard.clone());

        let mut views: Vec<DeviceView> = devices
            .into_iter()
            .map(|d| {
                let is_new = self.baseline_done && !self.known.contains(&d.mac);
                let mark = marks.as_ref().and_then(|m| m.get(&d.mac));
                let name = mark
                    .and_then(|m| m.alias.clone())
                    .unwrap_or_else(|| d.display_name().to_string());
                let trust = mark.map(|m| m.trust).unwrap_or(d.trust);
                DeviceView {
                    name,
                    mac: d.mac,
                    ip: d.ip,
                    vendor: d.vendor,
                    trust,
                    is_new,
                }
            })
            .collect();

        for view in &views {
            self.known.insert(view.mac);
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
