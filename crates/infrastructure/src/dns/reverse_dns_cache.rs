use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread;

type Cache = Arc<Mutex<HashMap<IpAddr, Option<String>>>>;

pub struct ReverseDnsCache {
    cache: Cache,
    queue: Sender<IpAddr>,
}

impl Default for ReverseDnsCache {
    fn default() -> Self {
        Self::new()
    }
}

impl ReverseDnsCache {
    pub fn new() -> Self {
        let cache: Cache = Arc::new(Mutex::new(HashMap::new()));
        let (queue, rx) = mpsc::channel::<IpAddr>();
        let worker = Arc::clone(&cache);

        thread::spawn(move || {
            while let Ok(ip) = rx.recv() {
                let name = resolve(ip);
                if let Ok(mut map) = worker.lock() {
                    map.insert(ip, name);
                }
            }
        });

        Self { cache, queue }
    }

    pub fn lookup(&self, ip: IpAddr) -> Option<String> {
        if !is_resolvable(ip) {
            return None;
        }
        let Ok(mut map) = self.cache.lock() else {
            return None;
        };
        if let Some(entry) = map.get(&ip) {
            return entry.clone();
        }
        map.insert(ip, None);
        let _ = self.queue.send(ip);
        None
    }
}

fn resolve(ip: IpAddr) -> Option<String> {
    dns_lookup::lookup_addr(&ip)
        .ok()
        .filter(|name| name.parse::<IpAddr>().is_err())
}

fn is_resolvable(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => !v4.is_loopback() && !v4.is_unspecified() && !v4.is_broadcast(),
        IpAddr::V6(v6) => !v6.is_loopback() && !v6.is_unspecified(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    #[test]
    fn skips_loopback_and_unspecified() {
        let cache = ReverseDnsCache::new();
        assert_eq!(cache.lookup(IpAddr::V4(Ipv4Addr::LOCALHOST)), None);
        assert_eq!(cache.lookup(IpAddr::V4(Ipv4Addr::UNSPECIFIED)), None);
    }

    #[test]
    fn first_lookup_of_public_ip_is_pending() {
        let cache = ReverseDnsCache::new();
        assert_eq!(cache.lookup(IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8))), None);
    }
}
