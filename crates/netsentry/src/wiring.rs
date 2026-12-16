use std::net::{IpAddr, SocketAddr};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Instant;

use netsentry_application::AppError;
use netsentry_application::dto::{
    AlertsSnapshot, ConnectionsSnapshot, DevicesSnapshot, HealthSnapshot, ScanSnapshot, ScanStatus,
    TrafficSnapshot,
};
use netsentry_application::ports::GatewaySource;
use netsentry_application::use_cases::{
    MonitorConnections, MonitorDevices, MonitorSecurity, MonitorTraffic, ScanTarget,
};
use netsentry_infrastructure::dns::ReverseDnsCache;
use netsentry_infrastructure::health::HealthMonitor;
use netsentry_infrastructure::linux::{
    ProcfsConnectionSource, ProcfsDeviceScanner, ProcfsGatewaySource, ProcfsProcessResolver,
    SysfsTrafficSource,
};
use netsentry_infrastructure::scanner::{SubnetSweeper, TcpConnectScanner};
use netsentry_tui::DataProvider;

use crate::config::Config;

pub struct Services {
    monitor_traffic: MonitorTraffic<SysfsTrafficSource>,
    monitor_connections: MonitorConnections<ProcfsConnectionSource, ProcfsProcessResolver>,
    monitor_devices: MonitorDevices<ProcfsDeviceScanner>,
    monitor_security: MonitorSecurity<ProcfsDeviceScanner, ProcfsGatewaySource>,
    reverse_dns: ReverseDnsCache,
    health: HealthMonitor,
    scan: ScanSnapshot,
    scan_rx: Option<Receiver<ScanSnapshot>>,
}

impl DataProvider for Services {
    fn traffic(&mut self, now: Instant) -> Result<TrafficSnapshot, AppError> {
        self.monitor_traffic.tick(now)
    }

    fn connections(&mut self) -> Result<ConnectionsSnapshot, AppError> {
        let mut snapshot = self.monitor_connections.tick()?;
        for connection in &mut snapshot.connections {
            connection.remote_hostname = self.reverse_dns.lookup(connection.remote.ip());
        }
        Ok(snapshot)
    }

    fn devices(&mut self) -> Result<DevicesSnapshot, AppError> {
        self.monitor_devices.tick()
    }

    fn alerts(&mut self) -> Result<AlertsSnapshot, AppError> {
        self.monitor_security.tick()
    }

    fn health(&mut self) -> HealthSnapshot {
        self.health.snapshot()
    }

    fn request_scan(&mut self, target: IpAddr) {
        self.scan = ScanSnapshot {
            target: Some(target),
            status: ScanStatus::Running,
            open: Vec::new(),
        };
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let result = ScanTarget::new(TcpConnectScanner::new())
                .run(target)
                .unwrap_or_else(|_| ScanSnapshot {
                    target: Some(target),
                    status: ScanStatus::Done,
                    open: Vec::new(),
                });
            let _ = tx.send(result);
        });
        self.scan_rx = Some(rx);
    }

    fn scan(&mut self) -> ScanSnapshot {
        if let Some(rx) = &self.scan_rx
            && let Ok(snapshot) = rx.try_recv()
        {
            self.scan = snapshot;
            self.scan_rx = None;
        }
        self.scan.clone()
    }

    fn request_discovery(&mut self) {
        self.monitor_security.absorb_discovered();
        thread::spawn(|| {
            let _ = SubnetSweeper::new().sweep();
        });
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

    let health = HealthMonitor::new(health_targets());

    Services {
        monitor_traffic,
        monitor_connections,
        monitor_devices,
        monitor_security,
        reverse_dns: ReverseDnsCache::new(),
        health,
        scan: ScanSnapshot::default(),
        scan_rx: None,
    }
}

fn health_targets() -> Vec<(String, SocketAddr)> {
    let mut targets = Vec::new();
    if let Ok(Some(gateway)) = ProcfsGatewaySource::new().default_gateway() {
        targets.push(("gateway".to_string(), SocketAddr::new(gateway, 80)));
    }
    targets.push((
        "cloudflare".to_string(),
        SocketAddr::new(IpAddr::from([1, 1, 1, 1]), 443),
    ));
    targets.push((
        "google-dns".to_string(),
        SocketAddr::new(IpAddr::from([8, 8, 8, 8]), 53),
    ));
    targets
}
