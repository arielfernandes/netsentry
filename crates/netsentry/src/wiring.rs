use std::collections::HashSet;
use std::net::{IpAddr, SocketAddr};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use netsentry_application::AppError;
use netsentry_application::dto::{
    AlertsSnapshot, CaptureSnapshot, ConnectionsSnapshot, DevicesSnapshot, HealthSnapshot,
    HistorySnapshot, NetInfo, ScanSnapshot, ScanStatus, TrafficSnapshot,
};
use netsentry_application::marks::DeviceMarks;
use netsentry_application::ports::GatewaySource;
use netsentry_application::use_cases::{
    DetectExposure, MonitorConnections, MonitorDevices, MonitorSecurity, MonitorTraffic, ScanTarget,
};
use netsentry_domain::connection::ConnectionState;
use netsentry_domain::device::TrustLevel;
use netsentry_domain::shared::MacAddress;
use netsentry_infrastructure::capture::AfPacketCapture;
use netsentry_infrastructure::discovery::SsdpDiscovery;
use netsentry_infrastructure::dns::ReverseDnsCache;
use netsentry_infrastructure::geoip::MaxmindGeoLocator;
use netsentry_infrastructure::health::HealthMonitor;
use netsentry_infrastructure::linux::{
    ProcfsConnectionSource, ProcfsDeviceScanner, ProcfsGatewaySource, ProcfsProcessResolver,
    SysfsTrafficSource,
};
use netsentry_infrastructure::linux::{oui, read_resolvers};
use netsentry_infrastructure::persistence::{
    ConnectionHistory, ConnectionRecord, JsonKnownDeviceStore,
};
use netsentry_infrastructure::scanner::{
    ServiceWatch, SubnetSweeper, TcpConnectScanner, is_tls_port, probe_cert, service_banner,
};
use netsentry_infrastructure::threat::FileThreatList;
use netsentry_tui::DataProvider;

use crate::config::{self, Config};

const HISTORY_LIMIT: u32 = 300;
const TLS_PROBE_TIMEOUT: Duration = Duration::from_millis(2500);

pub struct Services {
    monitor_traffic: MonitorTraffic<SysfsTrafficSource>,
    monitor_connections: MonitorConnections<ProcfsConnectionSource, ProcfsProcessResolver>,
    monitor_devices: MonitorDevices<ProcfsDeviceScanner>,
    monitor_security: MonitorSecurity<ProcfsDeviceScanner, ProcfsGatewaySource>,
    detect_exposure: DetectExposure<ProcfsConnectionSource, FileThreatList>,
    service_watch: ServiceWatch,
    reverse_dns: ReverseDnsCache,
    geoip: MaxmindGeoLocator,
    health: HealthMonitor,
    ssdp: SsdpDiscovery,
    marks: DeviceMarks,
    device_store: JsonKnownDeviceStore,
    history: ConnectionHistory,
    prev_endpoints: HashSet<String>,
    capture: AfPacketCapture,
    scan: ScanSnapshot,
    scan_rx: Option<Receiver<ScanSnapshot>>,
}

impl DataProvider for Services {
    fn traffic(&mut self, now: Instant) -> Result<TrafficSnapshot, AppError> {
        self.monitor_traffic.tick(now)
    }

    fn connections(&mut self) -> Result<ConnectionsSnapshot, AppError> {
        let mut snapshot = self.monitor_connections.tick()?;
        let mut present = Vec::new();
        let mut current_keys = HashSet::new();
        for connection in &mut snapshot.connections {
            connection.remote_hostname = self.reverse_dns.lookup(connection.remote.ip());
            connection.country = self.geoip.country(connection.remote.ip());
            if connection.state == ConnectionState::Established
                && !connection.remote.ip().is_loopback()
                && !connection.remote.ip().is_unspecified()
            {
                let process = connection
                    .process
                    .clone()
                    .unwrap_or_else(|| "unknown".to_string());
                let ip = connection.remote.ip().to_string();
                let port = connection.remote.port();
                current_keys.insert(format!("{process}|{ip}|{port}"));
                present.push(ConnectionRecord {
                    process,
                    remote_ip: ip,
                    remote_port: port,
                    country: connection.country.clone(),
                });
            }
        }
        let new_contacts: Vec<ConnectionRecord> = present
            .iter()
            .filter(|r| {
                !self
                    .prev_endpoints
                    .contains(&format!("{}|{}|{}", r.process, r.remote_ip, r.remote_port))
            })
            .map(|r| ConnectionRecord {
                process: r.process.clone(),
                remote_ip: r.remote_ip.clone(),
                remote_port: r.remote_port,
                country: r.country.clone(),
            })
            .collect();
        self.history.record(&present, &new_contacts);
        self.prev_endpoints = current_keys;
        Ok(snapshot)
    }

    fn devices(&mut self) -> Result<DevicesSnapshot, AppError> {
        let mut snapshot = self.monitor_devices.tick()?;
        let ssdp_names = self.ssdp.names();
        let mdns_names = self.capture.names();
        if !ssdp_names.is_empty() || !mdns_names.is_empty() {
            let marks = self
                .marks
                .lock()
                .map(|guard| guard.clone())
                .unwrap_or_default();
            for view in &mut snapshot.devices {
                let has_alias = marks
                    .get(&view.mac)
                    .and_then(|mark| mark.alias.as_ref())
                    .is_some();
                if has_alias {
                    continue;
                }
                if let Some(name) = ssdp_names
                    .get(&view.ip)
                    .or_else(|| mdns_names.get(&view.ip))
                {
                    view.name = name.clone();
                }
            }
        }
        Ok(snapshot)
    }

    fn alerts(&mut self) -> Result<AlertsSnapshot, AppError> {
        let mut snapshot = self.monitor_security.tick()?;
        let exposure = self.detect_exposure.tick()?;
        snapshot.alerts.extend(exposure.alerts);
        snapshot.alerts.extend(self.service_watch.alerts());
        snapshot
            .alerts
            .sort_by_key(|a| std::cmp::Reverse(a.severity));
        Ok(snapshot)
    }

    fn health(&mut self) -> HealthSnapshot {
        self.health.snapshot()
    }

    fn net_info(&mut self) -> NetInfo {
        NetInfo {
            gateway: ProcfsGatewaySource::new().default_gateway().ok().flatten(),
            resolvers: read_resolvers(),
        }
    }

    fn history(&mut self) -> HistorySnapshot {
        self.history.snapshot(HISTORY_LIMIT)
    }

    fn capture(&mut self) -> CaptureSnapshot {
        self.capture.snapshot()
    }

    fn request_scan(&mut self, target: IpAddr) {
        self.scan = ScanSnapshot {
            target: Some(target),
            status: ScanStatus::Running,
            open: Vec::new(),
        };
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let mut result = ScanTarget::new(TcpConnectScanner::new())
                .run(target)
                .unwrap_or_else(|_| ScanSnapshot {
                    target: Some(target),
                    status: ScanStatus::Done,
                    open: Vec::new(),
                });
            for open in &mut result.open {
                open.banner = if is_tls_port(open.port) {
                    probe_cert(target, open.port, TLS_PROBE_TIMEOUT)
                        .or_else(|| service_banner(target, open.port, open.service))
                } else {
                    service_banner(target, open.port, open.service)
                };
            }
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

    fn set_device_trust(&mut self, mac: MacAddress, trust: TrustLevel) {
        let snapshot = match self.marks.lock() {
            Ok(mut guard) => {
                guard.entry(mac).or_default().trust = trust;
                guard.clone()
            }
            Err(_) => return,
        };
        let _ = self.device_store.save(&snapshot);
    }

    fn clear_alerts(&mut self) {
        self.monitor_security.clear();
        self.detect_exposure.clear();
        self.service_watch.clear();
    }

    fn export_report(&mut self, filename: &str, content: &str) -> Result<String, AppError> {
        let path = config::state_path("reports").join(filename);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| AppError::port("report", e))?;
        }
        std::fs::write(&path, content).map_err(|e| AppError::port("report", e))?;
        Ok(path.display().to_string())
    }

    fn set_device_alias(&mut self, mac: MacAddress, alias: Option<String>) {
        let snapshot = match self.marks.lock() {
            Ok(mut guard) => {
                guard.entry(mac).or_default().alias = alias;
                guard.clone()
            }
            Err(_) => return,
        };
        let _ = self.device_store.save(&snapshot);
    }
}

pub fn build(config: &Config) -> Services {
    oui::init(config.devices.oui_path.as_deref().map(std::path::Path::new));

    let monitor_traffic =
        MonitorTraffic::new(SysfsTrafficSource::new(), config.general.history_size)
            .ignoring(config.traffic.ignored_interfaces.clone());

    let monitor_connections =
        MonitorConnections::new(ProcfsConnectionSource::new(), ProcfsProcessResolver::new());

    let device_store = JsonKnownDeviceStore::new(config::state_path("devices.json"));
    let marks: DeviceMarks = Arc::new(Mutex::new(device_store.load()));

    let monitor_devices = MonitorDevices::new(ProcfsDeviceScanner::new(), Arc::clone(&marks));

    let monitor_security =
        MonitorSecurity::new(ProcfsDeviceScanner::new(), ProcfsGatewaySource::new());

    let blocklist = FileThreatList::load(&config::state_path("blocklist.txt"), "blocklist");
    let detect_exposure = DetectExposure::new(ProcfsConnectionSource::new(), blocklist);

    let service_watch = ServiceWatch::new();

    let health = HealthMonitor::new(health_targets());

    Services {
        monitor_traffic,
        monitor_connections,
        monitor_devices,
        monitor_security,
        detect_exposure,
        service_watch,
        reverse_dns: ReverseDnsCache::new(),
        geoip: MaxmindGeoLocator::open(&config::state_path("geoip-country.mmdb")),
        health,
        ssdp: SsdpDiscovery::new(),
        marks,
        device_store,
        history: ConnectionHistory::open(&config::state_path("history.db")),
        prev_endpoints: HashSet::new(),
        capture: AfPacketCapture::new(),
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
