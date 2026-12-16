use std::fs;
use std::net::IpAddr;
use std::path::Path;
use std::str::FromStr;
use std::time::SystemTime;

use netsentry_application::AppError;
use netsentry_application::ports::DeviceScanner;
use netsentry_domain::device::{Device, TrustLevel};
use netsentry_domain::shared::MacAddress;

use super::oui;

pub struct ProcfsDeviceScanner {
    arp_path: String,
}

impl Default for ProcfsDeviceScanner {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcfsDeviceScanner {
    pub fn new() -> Self {
        Self {
            arp_path: "/proc/net/arp".into(),
        }
    }

    #[cfg(test)]
    fn with_path(path: impl Into<String>) -> Self {
        Self {
            arp_path: path.into(),
        }
    }
}

impl DeviceScanner for ProcfsDeviceScanner {
    fn scan(&self) -> Result<Vec<Device>, AppError> {
        let content = fs::read_to_string(Path::new(&self.arp_path))
            .map_err(|e| AppError::port("device_scanner", e))?;
        let now = SystemTime::now();

        let devices = content
            .lines()
            .skip(1)
            .filter_map(|line| parse_arp_line(line, now))
            .collect();
        Ok(devices)
    }
}

fn parse_arp_line(line: &str, now: SystemTime) -> Option<Device> {
    let mut fields = line.split_whitespace();
    let ip: IpAddr = fields.next()?.parse().ok()?;
    let _hw_type = fields.next()?;
    let flags = fields.next()?;
    let mac = MacAddress::from_str(fields.next()?).ok()?;

    if flags == "0x0" || mac.octets() == [0; 6] {
        return None;
    }

    Some(Device {
        mac,
        ip,
        hostname: None,
        vendor: oui::vendor_for(&mac),
        alias: None,
        trust: TrustLevel::Unknown,
        first_seen: now,
        last_seen: now,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    #[test]
    fn parses_a_complete_entry() {
        let now = SystemTime::now();
        let line = "192.168.0.1      0x1         0x2         a4:63:a1:3f:d7:11     *        wlp2s0";
        let device = parse_arp_line(line, now).unwrap();
        assert_eq!(device.ip, IpAddr::V4(Ipv4Addr::new(192, 168, 0, 1)));
        assert_eq!(device.mac.to_string(), "a4:63:a1:3f:d7:11");
        assert_eq!(device.trust, TrustLevel::Unknown);
    }

    #[test]
    fn skips_incomplete_entries() {
        let now = SystemTime::now();
        let line = "192.168.0.9      0x1         0x0         00:00:00:00:00:00     *        wlp2s0";
        assert!(parse_arp_line(line, now).is_none());
    }

    #[test]
    fn reads_devices_from_fixture() {
        let dir = std::env::temp_dir().join(format!("netsentry_arp_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("arp");
        fs::write(
            &path,
            "IP address       HW type     Flags       HW address            Mask     Device\n\
             192.168.0.1      0x1         0x2         a4:63:a1:3f:d7:11     *        wlp2s0\n\
             192.168.0.50     0x1         0x2         de:ad:be:ef:00:11     *        wlp2s0\n\
             192.168.0.99     0x1         0x0         00:00:00:00:00:00     *        wlp2s0\n",
        )
        .unwrap();

        let scanner = ProcfsDeviceScanner::with_path(path.to_string_lossy().into_owned());
        let devices = scanner.scan().unwrap();

        assert_eq!(devices.len(), 2);
        fs::remove_dir_all(&dir).ok();
    }
}
