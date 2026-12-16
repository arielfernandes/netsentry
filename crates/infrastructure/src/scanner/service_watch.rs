use std::collections::{HashMap, HashSet};
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use netsentry_application::dto::AlertView;
use netsentry_application::ports::{DeviceScanner, PortScanner};
use netsentry_domain::security::Severity;

use crate::linux::ProcfsDeviceScanner;
use crate::scanner::TcpConnectScanner;

const INTERVAL: Duration = Duration::from_secs(60);
const PROBE_TIMEOUT: Duration = Duration::from_millis(300);
const WATCH_PORTS: &[u16] = &[21, 22, 23, 80, 139, 445, 3389, 5900, 8080, 8443, 9100];

type Alerts = Arc<Mutex<Vec<AlertView>>>;

pub struct ServiceWatch {
    alerts: Alerts,
}

impl Default for ServiceWatch {
    fn default() -> Self {
        Self::new()
    }
}

impl ServiceWatch {
    pub fn new() -> Self {
        let alerts: Alerts = Arc::new(Mutex::new(Vec::new()));
        let shared = Arc::clone(&alerts);
        thread::spawn(move || run(&shared));
        Self { alerts }
    }

    pub fn alerts(&self) -> Vec<AlertView> {
        self.alerts
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    pub fn clear(&self) {
        if let Ok(mut guard) = self.alerts.lock() {
            guard.clear();
        }
    }
}

fn run(shared: &Alerts) {
    let devices = ProcfsDeviceScanner::new();
    let scanner = TcpConnectScanner::new();
    let mut baseline: HashMap<IpAddr, HashSet<u16>> = HashMap::new();
    let mut seen: HashSet<String> = HashSet::new();

    loop {
        if let Ok(list) = devices.scan() {
            for device in list {
                let Ok(found) = scanner.scan(device.ip, WATCH_PORTS, PROBE_TIMEOUT) else {
                    continue;
                };
                let open: HashSet<u16> = found.into_iter().collect();
                if let Some(previous) = baseline.get(&device.ip) {
                    for port in open.difference(previous) {
                        record(shared, &mut seen, device.ip, *port);
                    }
                }
                baseline.insert(device.ip, open);
            }
        }
        thread::sleep(INTERVAL);
    }
}

fn record(shared: &Alerts, seen: &mut HashSet<String>, ip: IpAddr, port: u16) {
    let key = format!("{ip}:{port}");
    if !seen.insert(key) {
        return;
    }
    if let Ok(mut guard) = shared.lock() {
        guard.push(AlertView {
            severity: Severity::Medium,
            title: "service opened on lan".to_string(),
            detail: format!("{ip}:{port} ({})", service_name(port)),
        });
    }
}

fn service_name(port: u16) -> &'static str {
    match port {
        21 => "ftp",
        22 => "ssh",
        23 => "telnet",
        80 => "http",
        139 => "netbios",
        445 => "smb",
        3389 => "rdp",
        5900 => "vnc",
        8080 => "http-alt",
        8443 => "https-alt",
        9100 => "printer",
        _ => "service",
    }
}
