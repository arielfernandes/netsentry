use std::collections::VecDeque;
use std::io::ErrorKind;
use std::net::{SocketAddr, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use netsentry_application::dto::{HealthSnapshot, HealthView};
use netsentry_domain::health::{LatencySample, LinkQuality};

const TIMEOUT: Duration = Duration::from_millis(800);
const INTERVAL: Duration = Duration::from_secs(1);
const WINDOW: usize = 30;

pub struct HealthMonitor {
    snapshot: Arc<Mutex<HealthSnapshot>>,
}

impl HealthMonitor {
    pub fn new(targets: Vec<(String, SocketAddr)>) -> Self {
        let snapshot = Arc::new(Mutex::new(HealthSnapshot::default()));
        let shared = Arc::clone(&snapshot);

        thread::spawn(move || {
            let mut histories: Vec<VecDeque<LatencySample>> =
                targets.iter().map(|_| VecDeque::new()).collect();

            loop {
                let mut views = Vec::with_capacity(targets.len());
                for (index, (label, addr)) in targets.iter().enumerate() {
                    let rtt = probe(*addr);
                    let history = &mut histories[index];
                    history.push_back(LatencySample {
                        target: addr.ip(),
                        round_trip: rtt,
                    });
                    while history.len() > WINDOW {
                        history.pop_front();
                    }

                    let samples: Vec<LatencySample> = history.iter().copied().collect();
                    let quality = LinkQuality::from_samples(&samples);
                    views.push(HealthView {
                        label: label.clone(),
                        target: addr.ip(),
                        last_ms: rtt.map(to_millis),
                        avg_ms: to_millis(quality.avg_latency),
                        jitter_ms: to_millis(quality.jitter),
                        loss_pct: quality.packet_loss_pct,
                    });
                }

                if let Ok(mut guard) = shared.lock() {
                    *guard = HealthSnapshot { targets: views };
                }
                thread::sleep(INTERVAL);
            }
        });

        Self { snapshot }
    }

    pub fn snapshot(&self) -> HealthSnapshot {
        self.snapshot
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }
}

fn probe(addr: SocketAddr) -> Option<Duration> {
    let start = Instant::now();
    match TcpStream::connect_timeout(&addr, TIMEOUT) {
        Ok(_) => Some(start.elapsed()),
        Err(e)
            if matches!(
                e.kind(),
                ErrorKind::ConnectionRefused | ErrorKind::ConnectionReset
            ) =>
        {
            Some(start.elapsed())
        }
        Err(_) => None,
    }
}

fn to_millis(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}
