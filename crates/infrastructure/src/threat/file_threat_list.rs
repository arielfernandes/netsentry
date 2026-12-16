use std::net::IpAddr;
use std::path::Path;

use netsentry_application::ports::ThreatIntel;

enum Net {
    V4 { net: u32, mask: u32 },
    V6 { net: u128, mask: u128 },
}

impl Net {
    fn contains(&self, ip: IpAddr) -> bool {
        match (self, ip) {
            (Net::V4 { net, mask }, IpAddr::V4(v4)) => (u32::from(v4) & mask) == *net,
            (Net::V6 { net, mask }, IpAddr::V6(v6)) => (u128::from(v6) & mask) == *net,
            _ => false,
        }
    }
}

pub struct FileThreatList {
    label: String,
    nets: Vec<Net>,
}

impl FileThreatList {
    pub fn load(path: &Path, label: impl Into<String>) -> Self {
        let nets = std::fs::read_to_string(path)
            .map(|text| text.lines().filter_map(parse_net).collect())
            .unwrap_or_default();
        Self {
            label: label.into(),
            nets,
        }
    }

    pub fn len(&self) -> usize {
        self.nets.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nets.is_empty()
    }
}

impl ThreatIntel for FileThreatList {
    fn lookup(&self, ip: IpAddr) -> Option<String> {
        self.nets
            .iter()
            .any(|net| net.contains(ip))
            .then(|| self.label.clone())
    }
}

fn parse_net(line: &str) -> Option<Net> {
    let line = line.split('#').next().unwrap_or("").trim();
    if line.is_empty() {
        return None;
    }
    let token = line.split_whitespace().next()?;
    let (addr, prefix) = match token.split_once('/') {
        Some((addr, bits)) => (addr, Some(bits.parse::<u8>().ok()?)),
        None => (token, None),
    };
    match addr.parse::<IpAddr>().ok()? {
        IpAddr::V4(v4) => {
            let bits = prefix.unwrap_or(32);
            if bits > 32 {
                return None;
            }
            let mask = if bits == 0 {
                0
            } else {
                u32::MAX << (32 - bits)
            };
            Some(Net::V4 {
                net: u32::from(v4) & mask,
                mask,
            })
        }
        IpAddr::V6(v6) => {
            let bits = prefix.unwrap_or(128);
            if bits > 128 {
                return None;
            }
            let mask = if bits == 0 {
                0
            } else {
                u128::MAX << (128 - bits)
            };
            Some(Net::V6 {
                net: u128::from(v6) & mask,
                mask,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(lines: &[&str]) -> FileThreatList {
        FileThreatList {
            label: "test".into(),
            nets: lines.iter().filter_map(|l| parse_net(l)).collect(),
        }
    }

    #[test]
    fn matches_exact_ip() {
        let l = list(&["203.0.113.7", "# comment", ""]);
        assert_eq!(l.len(), 1);
        assert_eq!(
            l.lookup("203.0.113.7".parse().unwrap()),
            Some("test".to_string())
        );
        assert_eq!(l.lookup("203.0.113.8".parse().unwrap()), None);
    }

    #[test]
    fn matches_cidr_range() {
        let l = list(&["10.0.0.0/8", "2001:db8::/32  extra column"]);
        assert!(l.lookup("10.5.6.7".parse().unwrap()).is_some());
        assert!(l.lookup("11.0.0.1".parse().unwrap()).is_none());
        assert!(l.lookup("2001:db8::1".parse().unwrap()).is_some());
        assert!(l.lookup("2001:dead::1".parse().unwrap()).is_none());
    }
}
