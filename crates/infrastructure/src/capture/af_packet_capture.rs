use std::collections::HashMap;
use std::net::{Ipv4Addr, Ipv6Addr};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

use netsentry_application::dto::{CaptureEvent, CaptureSnapshot};
use pnet_datalink::{Channel, Config, NetworkInterface};

const MAX_EVENTS: usize = 500;
const SNAPSHOT_LIMIT: usize = 200;

struct State {
    available: bool,
    reason: Option<String>,
    events: HashMap<(String, String, String), (u64, Instant)>,
}

pub struct AfPacketCapture {
    state: Arc<Mutex<State>>,
}

impl AfPacketCapture {
    pub fn new() -> Self {
        let state = Arc::new(Mutex::new(State {
            available: false,
            reason: None,
            events: HashMap::new(),
        }));
        let worker = Arc::clone(&state);
        thread::spawn(move || run(worker));
        Self { state }
    }

    pub fn snapshot(&self) -> CaptureSnapshot {
        let Ok(state) = self.state.lock() else {
            return CaptureSnapshot::default();
        };
        let mut events: Vec<(CaptureEvent, Instant)> = state
            .events
            .iter()
            .map(|((source, kind, host), (hits, last))| {
                (
                    CaptureEvent {
                        source: source.clone(),
                        kind: kind.clone(),
                        host: host.clone(),
                        hits: *hits,
                    },
                    *last,
                )
            })
            .collect();
        events.sort_by_key(|(_, last)| std::cmp::Reverse(*last));
        events.truncate(SNAPSHOT_LIMIT);
        CaptureSnapshot {
            available: state.available,
            reason: state.reason.clone(),
            events: events.into_iter().map(|(e, _)| e).collect(),
        }
    }
}

impl Default for AfPacketCapture {
    fn default() -> Self {
        Self::new()
    }
}

fn run(state: Arc<Mutex<State>>) {
    let interfaces: Vec<NetworkInterface> = pnet_datalink::interfaces()
        .into_iter()
        .filter(|i| i.is_up() && !i.is_loopback() && !i.ips.is_empty())
        .collect();

    if interfaces.is_empty() {
        set_reason(&state, "no capturable network interface".to_string());
        return;
    }

    let mut opened = 0;
    let mut last_reason = String::from("packet capture unavailable");
    for interface in interfaces {
        match pnet_datalink::channel(&interface, Config::default()) {
            Ok(Channel::Ethernet(_, rx)) => {
                opened += 1;
                let worker = Arc::clone(&state);
                thread::spawn(move || capture_loop(worker, rx));
            }
            Ok(_) => {}
            Err(err) => {
                last_reason = reason_for(&err);
            }
        }
    }

    if opened == 0 {
        set_reason(&state, last_reason);
    } else if let Ok(mut s) = state.lock() {
        s.available = true;
    }
}

fn capture_loop(state: Arc<Mutex<State>>, mut rx: Box<dyn pnet_datalink::DataLinkReceiver>) {
    while let Ok(frame) = rx.next() {
        if let Some((source, kind, host)) = parse_frame(frame)
            && !host.is_empty()
        {
            record(&state, source, kind, host);
        }
    }
}

fn reason_for(err: &std::io::Error) -> String {
    if err.raw_os_error() == Some(1) {
        "needs cap_net_raw - run: sudo setcap cap_net_raw+ep <binary>".to_string()
    } else {
        format!("packet capture unavailable: {err}")
    }
}

fn set_reason(state: &Arc<Mutex<State>>, reason: String) {
    if let Ok(mut s) = state.lock() {
        s.reason = Some(reason);
    }
}

fn record(state: &Arc<Mutex<State>>, source: String, kind: String, host: String) {
    if let Ok(mut s) = state.lock() {
        let key = (source, kind, host);
        if !s.events.contains_key(&key) && s.events.len() >= MAX_EVENTS {
            return;
        }
        let entry = s.events.entry(key).or_insert((0, Instant::now()));
        entry.0 += 1;
        entry.1 = Instant::now();
    }
}

fn parse_frame(frame: &[u8]) -> Option<(String, String, String)> {
    let ethertype = u16::from_be_bytes([*frame.get(12)?, *frame.get(13)?]);
    let payload = frame.get(14..)?;
    match ethertype {
        0x0800 | 0x86DD => parse_packet(payload),
        _ => None,
    }
}

fn parse_packet(data: &[u8]) -> Option<(String, String, String)> {
    let version = data.first()? >> 4;
    let (source, protocol, l4) = match version {
        4 => {
            let ihl = (data[0] & 0x0f) as usize * 4;
            let protocol = *data.get(9)?;
            let src = Ipv4Addr::new(
                *data.get(12)?,
                *data.get(13)?,
                *data.get(14)?,
                *data.get(15)?,
            );
            (src.to_string(), protocol, data.get(ihl..)?)
        }
        6 => {
            let protocol = *data.get(6)?;
            let raw: [u8; 16] = data.get(8..24)?.try_into().ok()?;
            (Ipv6Addr::from(raw).to_string(), protocol, data.get(40..)?)
        }
        _ => return None,
    };

    match protocol {
        17 => {
            let src_port = u16::from_be_bytes([*l4.first()?, *l4.get(1)?]);
            let dst_port = u16::from_be_bytes([*l4.get(2)?, *l4.get(3)?]);
            let payload = l4.get(8..)?;
            let kind = if src_port == 5353 || dst_port == 5353 {
                "mdns"
            } else if src_port == 53 || dst_port == 53 {
                "dns"
            } else {
                return None;
            };
            let host = parse_dns_question(payload)?;
            Some((source, kind.to_string(), host))
        }
        6 => {
            let dst_port = u16::from_be_bytes([*l4.get(2)?, *l4.get(3)?]);
            let src_port = u16::from_be_bytes([*l4.first()?, *l4.get(1)?]);
            if dst_port != 443 && src_port != 443 {
                return None;
            }
            let offset = (l4.get(12)? >> 4) as usize * 4;
            let payload = l4.get(offset..)?;
            let host = parse_sni(payload)?;
            Some((source, "sni".to_string(), host))
        }
        _ => None,
    }
}

fn parse_dns_question(payload: &[u8]) -> Option<String> {
    let qdcount = u16::from_be_bytes([*payload.get(4)?, *payload.get(5)?]);
    if qdcount == 0 {
        return None;
    }
    let mut off = 12;
    let mut labels = Vec::new();
    loop {
        let len = *payload.get(off)? as usize;
        if len == 0 {
            break;
        }
        if len & 0xC0 != 0 {
            return None;
        }
        off += 1;
        let label = payload.get(off..off + len)?;
        labels.push(String::from_utf8_lossy(label).to_string());
        off += len;
    }
    if labels.is_empty() {
        return None;
    }
    Some(labels.join("."))
}

fn parse_sni(payload: &[u8]) -> Option<String> {
    if *payload.first()? != 0x16 {
        return None;
    }
    let handshake = payload.get(5..)?;
    if *handshake.first()? != 0x01 {
        return None;
    }
    let mut cur = 4 + 2 + 32;
    let session_len = *handshake.get(cur)? as usize;
    cur += 1 + session_len;
    let cipher_len = u16::from_be_bytes([*handshake.get(cur)?, *handshake.get(cur + 1)?]) as usize;
    cur += 2 + cipher_len;
    let compression_len = *handshake.get(cur)? as usize;
    cur += 1 + compression_len;
    let _ext_total = u16::from_be_bytes([*handshake.get(cur)?, *handshake.get(cur + 1)?]) as usize;
    cur += 2;

    while cur + 4 <= handshake.len() {
        let ext_type = u16::from_be_bytes([*handshake.get(cur)?, *handshake.get(cur + 1)?]);
        let ext_len =
            u16::from_be_bytes([*handshake.get(cur + 2)?, *handshake.get(cur + 3)?]) as usize;
        let body = handshake.get(cur + 4..cur + 4 + ext_len)?;
        if ext_type == 0 {
            return parse_sni_extension(body);
        }
        cur += 4 + ext_len;
    }
    None
}

fn parse_sni_extension(body: &[u8]) -> Option<String> {
    let name_type = *body.get(2)?;
    if name_type != 0 {
        return None;
    }
    let name_len = u16::from_be_bytes([*body.get(3)?, *body.get(4)?]) as usize;
    let name = body.get(5..5 + name_len)?;
    Some(String::from_utf8_lossy(name).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_dns_question_name() {
        let mut dns = vec![
            0x12, 0x34, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ];
        for label in ["example", "com"] {
            dns.push(label.len() as u8);
            dns.extend_from_slice(label.as_bytes());
        }
        dns.push(0);
        assert_eq!(parse_dns_question(&dns).as_deref(), Some("example.com"));
    }

    #[test]
    fn extracts_sni_host_from_client_hello() {
        let host = b"api.example.com";
        let mut ext_body = vec![0x00, (host.len() + 3) as u8];
        ext_body.push(0x00);
        ext_body.extend_from_slice(&(host.len() as u16).to_be_bytes());
        ext_body.extend_from_slice(host);

        let mut handshake = vec![0x01, 0x00, 0x00, 0x00];
        handshake.extend_from_slice(&[0x03, 0x03]);
        handshake.extend_from_slice(&[0u8; 32]);
        handshake.push(0x00);
        handshake.extend_from_slice(&[0x00, 0x00]);
        handshake.extend_from_slice(&[0x01, 0x00]);
        let mut extensions = Vec::new();
        extensions.extend_from_slice(&[0x00, 0x00]);
        extensions.extend_from_slice(&(ext_body.len() as u16).to_be_bytes());
        extensions.extend_from_slice(&ext_body);
        handshake.extend_from_slice(&(extensions.len() as u16).to_be_bytes());
        handshake.extend_from_slice(&extensions);

        let mut record = vec![0x16, 0x03, 0x01];
        record.extend_from_slice(&(handshake.len() as u16).to_be_bytes());
        record.extend_from_slice(&handshake);

        assert_eq!(parse_sni(&record).as_deref(), Some("api.example.com"));
    }
}
