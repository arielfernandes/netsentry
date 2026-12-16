use std::time::Instant;

use netsentry_application::AppError;
use netsentry_application::dto::{
    AlertsSnapshot, ConnectionsSnapshot, DevicesSnapshot, TrafficSnapshot,
};
use netsentry_application::use_cases::{
    MonitorConnections, MonitorDevices, MonitorSecurity, MonitorTraffic,
};
use netsentry_infrastructure::linux::{
    ProcfsConnectionSource, ProcfsDeviceScanner, ProcfsGatewaySource, ProcfsProcessResolver,
    SysfsTrafficSource,
};
use netsentry_tui::DataProvider;

use crate::config::Config;

pub struct Services {
    monitor_traffic: MonitorTraffic<SysfsTrafficSource>,
    monitor_connections: MonitorConnections<ProcfsConnectionSource, ProcfsProcessResolver>,
    monitor_devices: MonitorDevices<ProcfsDeviceScanner>,
    monitor_security: MonitorSecurity<ProcfsDeviceScanner, ProcfsGatewaySource>,
}

impl DataProvider for Services {
    fn traffic(&mut self, now: Instant) -> Result<TrafficSnapshot, AppError> {
        self.monitor_traffic.tick(now)
    }

    fn connections(&mut self) -> Result<ConnectionsSnapshot, AppError> {
        self.monitor_connections.tick()
    }

    fn devices(&mut self) -> Result<DevicesSnapshot, AppError> {
        self.monitor_devices.tick()
    }

    fn alerts(&mut self) -> Result<AlertsSnapshot, AppError> {
        self.monitor_security.tick()
    }
}

pub fn build(config: &Config) -> Services {
    let monitor_traffic =
        MonitorTraffic::new(SysfsTrafficSource::new(), config.general.history_size)
            .ignoring(config.traffic.ignored_interfaces.clone());

    let monitor_connections =
        MonitorConnections::new(ProcfsConnectionSource::new(), ProcfsProcessResolver::new());

    let monitor_devices = MonitorDevices::new(ProcfsDeviceScanner::new());

    let monitor_security =
        MonitorSecurity::new(ProcfsDeviceScanner::new(), ProcfsGatewaySource::new());

    Services {
        monitor_traffic,
        monitor_connections,
        monitor_devices,
        monitor_security,
    }
}
