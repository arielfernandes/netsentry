use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const MULTICAST: &str = "239.255.255.250:1900";
const INTERVAL: Duration = Duration::from_secs(30);
const COLLECT: Duration = Duration::from_secs(3);

type NameMap = Arc<Mutex<HashMap<IpAddr, String>>>;

pub struct SsdpDiscovery {
    names: NameMap,
}

impl Default for SsdpDiscovery {
    fn default() -> Self {
        Self::new()
    }
}

impl SsdpDiscovery {
    pub fn new() -> Self {
        let names: NameMap = Arc::new(Mutex::new(HashMap::new()));
        let shared = Arc::clone(&names);
        thread::spawn(move || {
            loop {
                let _ = probe(&shared);
                thread::sleep(INTERVAL);
            }
        });
        Self { names }
    }

    pub fn names(&self) -> HashMap<IpAddr, String> {
        self.names
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }
}

fn probe(shared: &NameMap) -> std::io::Result<()> {
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.set_read_timeout(Some(Duration::from_millis(400)))?;
    let message = "M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 2\r\nST: ssdp:all\r\n\r\n";
    socket.send_to(message.as_bytes(), MULTICAST)?;

    let deadline = Instant::now() + COLLECT;
    let mut buffer = [0u8; 2048];
    let mut locations: HashMap<IpAddr, String> = HashMap::new();
    while Instant::now() < deadline {
        if let Ok((read, source)) = socket.recv_from(&mut buffer)
            && let Some(location) = header(&buffer[..read], "LOCATION")
        {
            locations.entry(source.ip()).or_insert(location);
        }
    }

    for (ip, location) in locations {
        if let Some(name) = fetch_friendly_name(&location)
            && let Ok(mut guard) = shared.lock()
        {
            guard.insert(ip, name);
        }
    }
    Ok(())
}

fn header(bytes: &[u8], name: &str) -> Option<String> {
    let text = String::from_utf8_lossy(bytes);
    for line in text.lines() {
        if let Some((key, value)) = line.split_once(':')
            && key.trim().eq_ignore_ascii_case(name)
        {
            return Some(value.trim().to_string());
        }
    }
    None
}

fn fetch_friendly_name(url: &str) -> Option<String> {
    let (authority, path) = parse_url(url)?;
    let addr: SocketAddr = authority.to_socket_addrs().ok()?.next()?;
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(600)).ok()?;
    stream
        .set_read_timeout(Some(Duration::from_millis(900)))
        .ok()?;
    stream
        .set_write_timeout(Some(Duration::from_millis(600)))
        .ok()?;
    let request = format!(
        "GET {path} HTTP/1.1\r\nHost: {authority}\r\nConnection: close\r\nUser-Agent: netsentry\r\n\r\n"
    );
    stream.write_all(request.as_bytes()).ok()?;
    let mut raw = Vec::new();
    stream.take(65536).read_to_end(&mut raw).ok()?;
    extract_tag(&String::from_utf8_lossy(&raw), "friendlyName")
}

fn parse_url(url: &str) -> Option<(String, String)> {
    let rest = url.strip_prefix("http://")?;
    let (authority, path) = match rest.split_once('/') {
        Some((authority, path)) => (authority.to_string(), format!("/{path}")),
        None => (rest.to_string(), "/".to_string()),
    };
    let authority = if authority.contains(':') {
        authority
    } else {
        format!("{authority}:80")
    };
    Some((authority, path))
}

fn extract_tag(text: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = text.find(&open)? + open.len();
    let end = text[start..].find(&close)? + start;
    let value = text[start..end].trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_location_header_case_insensitively() {
        let response = b"HTTP/1.1 200 OK\r\nLocation: http://192.168.0.1:1900/desc.xml\r\nServer: test\r\n\r\n";
        assert_eq!(
            header(response, "LOCATION"),
            Some("http://192.168.0.1:1900/desc.xml".to_string())
        );
    }

    #[test]
    fn splits_url_into_authority_and_path() {
        assert_eq!(
            parse_url("http://192.168.0.1:1900/desc.xml"),
            Some(("192.168.0.1:1900".to_string(), "/desc.xml".to_string()))
        );
        assert_eq!(
            parse_url("http://192.168.0.5/root"),
            Some(("192.168.0.5:80".to_string(), "/root".to_string()))
        );
    }

    #[test]
    fn extracts_friendly_name_from_xml() {
        let xml = "<root><device><friendlyName>Living Room TV</friendlyName></device></root>";
        assert_eq!(
            extract_tag(xml, "friendlyName"),
            Some("Living Room TV".to_string())
        );
    }
}
