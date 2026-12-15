use std::time::Instant;

use netsentry_application::AppError;
use netsentry_application::dto::TrafficSnapshot;
use netsentry_application::use_cases::MonitorTraffic;
use netsentry_infrastructure::linux::SysfsTrafficSource;
use netsentry_tui::DataProvider;

pub struct Services {
    monitor_traffic: MonitorTraffic<SysfsTrafficSource>,
}

impl DataProvider for Services {
    fn traffic(&mut self, now: Instant) -> Result<TrafficSnapshot, AppError> {
        self.monitor_traffic.tick(now)
    }
}

pub fn build(history_size: usize) -> Services {
    Services {
        monitor_traffic: MonitorTraffic::new(SysfsTrafficSource::new(), history_size)
            .ignoring(["lo"]),
    }
}
