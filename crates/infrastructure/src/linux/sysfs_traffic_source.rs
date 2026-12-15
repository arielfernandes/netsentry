use std::fs;
use std::path::{Path, PathBuf};

use netsentry_application::AppError;
use netsentry_application::ports::TrafficSource;
use netsentry_domain::shared::ByteCount;
use netsentry_domain::traffic::{InterfaceCounters, InterfaceName};

const PORT: &str = "sysfs-traffic";

pub struct SysfsTrafficSource {
    root: PathBuf,
}

impl SysfsTrafficSource {
    pub fn new() -> Self {
        Self::with_root("/sys/class/net")
    }

    pub fn with_root(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn read_counter(dir: &Path, file: &str) -> Result<ByteCount, AppError> {
        let path = dir.join("statistics").join(file);
        let raw = fs::read_to_string(&path)
            .map_err(|e| AppError::port(PORT, format!("{}: {e}", path.display())))?;
        raw.trim()
            .parse::<u64>()
            .map(ByteCount::new)
            .map_err(|e| AppError::port(PORT, format!("{}: {e}", path.display())))
    }
}

impl Default for SysfsTrafficSource {
    fn default() -> Self {
        Self::new()
    }
}

impl TrafficSource for SysfsTrafficSource {
    fn read_counters(&self) -> Result<Vec<(InterfaceName, InterfaceCounters)>, AppError> {
        let entries = fs::read_dir(&self.root).map_err(|e| AppError::port(PORT, e))?;
        let mut out = Vec::new();
        for entry in entries.flatten() {
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            let dir = entry.path();
            let (Ok(rx), Ok(tx)) = (
                Self::read_counter(&dir, "rx_bytes"),
                Self::read_counter(&dir, "tx_bytes"),
            ) else {
                continue;
            };
            out.push((InterfaceName::new(name)?, InterfaceCounters { rx, tx }));
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_fake_sysfs_tree() {
        let root = std::env::temp_dir().join(format!("netsentry-sysfs-{}", std::process::id()));
        let stats = root.join("eth0/statistics");
        fs::create_dir_all(&stats).unwrap();
        fs::write(stats.join("rx_bytes"), "1234\n").unwrap();
        fs::write(stats.join("tx_bytes"), "99\n").unwrap();

        let result = SysfsTrafficSource::with_root(&root)
            .read_counters()
            .unwrap();
        fs::remove_dir_all(&root).ok();

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].0.as_str(), "eth0");
        assert_eq!(result[0].1.rx, ByteCount::new(1234));
        assert_eq!(result[0].1.tx, ByteCount::new(99));
    }
}
