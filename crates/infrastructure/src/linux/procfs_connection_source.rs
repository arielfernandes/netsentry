use std::collections::HashMap;
use std::fs;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::Path;

use netsentry_application::AppError;
use netsentry_application::ports::ConnectionSource;
use netsentry_domain::connection::{Connection, ConnectionKey, ConnectionState, Protocol};
use netsentry_domain::process::ProcessId;
use netsentry_domain::shared::ByteCount;

pub struct ProcfsConnectionSource {
    proc_root: String,
}

impl Default for ProcfsConnectionSource {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcfsConnectionSource {
    pub fn new() -> Self {
        Self {
            proc_root: "/proc".into(),
        }
    }

    #[cfg(test)]
    fn with_root(root: impl Into<String>) -> Self {
        Self {
            proc_root: root.into(),
        }
    }
}

impl ConnectionSource for ProcfsConnectionSource {
    fn list_connections(&self) -> Result<Vec<Connection>, AppError> {
        let root = Path::new(&self.proc_root);
        let inode_owner = inode_to_pid(root);

        let sources = [
            ("net/tcp", Protocol::Tcp, false),
            ("net/tcp6", Protocol::Tcp, true),
            ("net/udp", Protocol::Udp, false),
            ("net/udp6", Protocol::Udp, true),
        ];

        let mut connections = Vec::new();
        for (relative, protocol, is_v6) in sources {
            let path = root.join(relative);
            let Ok(content) = fs::read_to_string(&path) else {
                continue;
            };
            for line in content.lines().skip(1) {
                if let Some(row) = parse_row(line, protocol, is_v6) {
                    connections.push(Connection {
                        key: row.key,
                        state: row.state,
                        owner: inode_owner.get(&row.inode).copied(),
                        remote_hostname: None,
                        bytes_in: ByteCount::ZERO,
                        bytes_out: ByteCount::ZERO,
                    });
                }
            }
        }
        Ok(connections)
    }
}

struct Row {
    key: ConnectionKey,
    state: ConnectionState,
    inode: u64,
}

fn parse_row(line: &str, protocol: Protocol, is_v6: bool) -> Option<Row> {
    let mut fields = line.split_whitespace();
    let _slot = fields.next()?;
    let local = parse_endpoint(fields.next()?, is_v6)?;
    let remote = parse_endpoint(fields.next()?, is_v6)?;
    let state_hex = fields.next()?;
    let inode = fields.nth(5)?.parse::<u64>().ok()?;

    let state = match protocol {
        Protocol::Udp => ConnectionState::Stateless,
        _ => tcp_state_from_hex(state_hex),
    };

    Some(Row {
        key: ConnectionKey {
            protocol,
            local,
            remote,
        },
        state,
        inode,
    })
}

fn parse_endpoint(field: &str, is_v6: bool) -> Option<SocketAddr> {
    let (addr_hex, port_hex) = field.split_once(':')?;
    let port = u16::from_str_radix(port_hex, 16).ok()?;
    let ip = if is_v6 {
        IpAddr::V6(parse_ipv6_hex(addr_hex)?)
    } else {
        IpAddr::V4(parse_ipv4_hex(addr_hex)?)
    };
    Some(SocketAddr::new(ip, port))
}

fn parse_ipv4_hex(hex: &str) -> Option<Ipv4Addr> {
    if hex.len() != 8 {
        return None;
    }
    let raw = u32::from_str_radix(hex, 16).ok()?;
    Some(Ipv4Addr::from(raw.swap_bytes()))
}

fn parse_ipv6_hex(hex: &str) -> Option<Ipv6Addr> {
    if hex.len() != 32 {
        return None;
    }
    let mut bytes = [0u8; 16];
    for word in 0..4 {
        let chunk = &hex[word * 8..word * 8 + 8];
        let raw = u32::from_str_radix(chunk, 16).ok()?;
        bytes[word * 4..word * 4 + 4].copy_from_slice(&raw.to_le_bytes());
    }
    Some(Ipv6Addr::from(bytes))
}

fn tcp_state_from_hex(hex: &str) -> ConnectionState {
    match hex {
        "01" => ConnectionState::Established,
        "02" => ConnectionState::SynSent,
        "06" => ConnectionState::TimeWait,
        "0A" => ConnectionState::Listen,
        "0B" => ConnectionState::Closing,
        _ => ConnectionState::Closed,
    }
}

fn inode_to_pid(proc_root: &Path) -> HashMap<u64, ProcessId> {
    let mut map = HashMap::new();
    let Ok(entries) = fs::read_dir(proc_root) else {
        return map;
    };
    for entry in entries.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|n| n.parse::<u32>().ok())
        else {
            continue;
        };
        let fd_dir = entry.path().join("fd");
        let Ok(fds) = fs::read_dir(&fd_dir) else {
            continue;
        };
        for fd in fds.flatten() {
            if let Ok(target) = fs::read_link(fd.path())
                && let Some(inode) = socket_inode(&target.to_string_lossy())
            {
                map.entry(inode).or_insert(ProcessId(pid));
            }
        }
    }
    map
}

fn socket_inode(link: &str) -> Option<u64> {
    let rest = link.strip_prefix("socket:[")?;
    rest.strip_suffix(']')?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ipv4_little_endian() {
        assert_eq!(
            parse_ipv4_hex("0100007F"),
            Some(Ipv4Addr::new(127, 0, 0, 1))
        );
        assert_eq!(parse_ipv4_hex("00000000"), Some(Ipv4Addr::UNSPECIFIED));
    }

    #[test]
    fn parses_ipv6_loopback() {
        let hex = "00000000000000000000000001000000";
        assert_eq!(parse_ipv6_hex(hex), Some(Ipv6Addr::LOCALHOST));
    }

    #[test]
    fn parses_a_tcp_row() {
        let line = "   1: 0100007F:0035 00000000:0000 0A 00000000:00000000 00:00000000 00000000   101        0 54321 1 0000";
        let row = parse_row(line, Protocol::Tcp, false).unwrap();
        assert_eq!(row.state, ConnectionState::Listen);
        assert_eq!(row.inode, 54321);
        assert_eq!(row.key.local.port(), 53);
        assert_eq!(row.key.local.ip(), IpAddr::V4(Ipv4Addr::LOCALHOST));
    }

    #[test]
    fn parses_an_established_row_with_remote() {
        let line = "   2: 0100007F:C9C2 5DB8D85D:01BB 01 00000000:00000000 02:000005DC 00000000  1000        0 99999 1 0000";
        let row = parse_row(line, Protocol::Tcp, false).unwrap();
        assert_eq!(row.state, ConnectionState::Established);
        assert_eq!(row.key.remote.port(), 443);
        assert_eq!(row.inode, 99999);
    }

    #[test]
    fn reads_socket_inode_from_link() {
        assert_eq!(socket_inode("socket:[12345]"), Some(12345));
        assert_eq!(socket_inode("/dev/null"), None);
    }

    #[test]
    fn reads_connections_from_fixture_root() {
        let dir = std::env::temp_dir().join(format!("netsentry_conn_{}", std::process::id()));
        let net = dir.join("net");
        fs::create_dir_all(&net).unwrap();
        fs::write(
            net.join("tcp"),
            "  sl  local_address rem_address   st\n   0: 0100007F:1F90 00000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 4242 1 0000\n",
        )
        .unwrap();
        fs::write(net.join("tcp6"), "  sl\n").unwrap();
        fs::write(net.join("udp"), "  sl\n").unwrap();
        fs::write(net.join("udp6"), "  sl\n").unwrap();

        let source = ProcfsConnectionSource::with_root(dir.to_string_lossy().into_owned());
        let connections = source.list_connections().unwrap();

        assert_eq!(connections.len(), 1);
        assert!(connections[0].is_listening());
        assert_eq!(connections[0].key.local.port(), 8080);

        fs::remove_dir_all(&dir).ok();
    }
}
