use std::net::{IpAddr, SocketAddr, TcpStream};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use netsentry_application::AppError;
use netsentry_application::ports::PortScanner;

const WORKERS: usize = 64;

pub struct TcpConnectScanner;

impl Default for TcpConnectScanner {
    fn default() -> Self {
        Self::new()
    }
}

impl TcpConnectScanner {
    pub fn new() -> Self {
        Self
    }
}

impl PortScanner for TcpConnectScanner {
    fn scan(&self, ip: IpAddr, ports: &[u16], timeout: Duration) -> Result<Vec<u16>, AppError> {
        let open = Mutex::new(Vec::new());
        let chunk = ports.len().div_ceil(WORKERS).max(1);

        thread::scope(|scope| {
            for group in ports.chunks(chunk) {
                let open = &open;
                scope.spawn(move || {
                    for &port in group {
                        let addr = SocketAddr::new(ip, port);
                        if TcpStream::connect_timeout(&addr, timeout).is_ok()
                            && let Ok(mut guard) = open.lock()
                        {
                            guard.push(port);
                        }
                    }
                });
            }
        });

        Ok(open.into_inner().unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{Ipv4Addr, TcpListener};

    #[test]
    fn finds_open_port_on_localhost() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let open_port = listener.local_addr().unwrap().port();
        let closed_port = {
            let probe = TcpListener::bind("127.0.0.1:0").unwrap();
            probe.local_addr().unwrap().port()
        };

        let scanner = TcpConnectScanner::new();
        let result = scanner
            .scan(
                IpAddr::V4(Ipv4Addr::LOCALHOST),
                &[open_port, closed_port],
                Duration::from_millis(200),
            )
            .unwrap();

        assert!(result.contains(&open_port));
        assert!(!result.contains(&closed_port));
    }
}
