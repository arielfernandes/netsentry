use std::collections::HashSet;

use netsentry_domain::shared::MacAddress;

use crate::AppError;
use crate::dto::{DeviceView, DevicesSnapshot};
use crate::ports::DeviceScanner;

pub struct MonitorDevices<S: DeviceScanner> {
    scanner: S,
    known: HashSet<MacAddress>,
    baseline_done: bool,
}

impl<S: DeviceScanner> MonitorDevices<S> {
    pub fn new(scanner: S) -> Self {
        Self {
            scanner,
            known: HashSet::new(),
            baseline_done: false,
        }
    }

    pub fn tick(&mut self) -> Result<DevicesSnapshot, AppError> {
        let devices = self.scanner.scan()?;

        let mut views: Vec<DeviceView> = devices
            .into_iter()
            .map(|d| {
                let is_new = self.baseline_done && !self.known.contains(&d.mac);
                DeviceView {
                    name: d.display_name().to_string(),
                    mac: d.mac,
                    ip: d.ip,
                    vendor: d.vendor,
                    trust: d.trust,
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
        let mut uc = MonitorDevices::new(scanner);

        let first = uc.tick().unwrap();
        assert!(!first.devices[0].is_new);

        let second = uc.tick().unwrap();
        assert_eq!(second.devices.len(), 2);
        assert!(!second.devices[0].is_new);
        assert!(second.devices[1].is_new);
    }
}
