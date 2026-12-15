# Roadmap

## Phase 0 — Foundation ✅
- Cargo workspace with one crate per layer, docs, ADRs, conventions.

## Phase 1 — Bandwidth ✅
- `SysfsTrafficSource` adapter, `MonitorTraffic` use case.
- Braille chart (download/upload), interfaces table, keyboard navigation.

## Phase 2 — Connections & Processes
- `ProcfsConnectionSource`: `/proc/net/{tcp,tcp6,udp,udp6}` + socket inode → PID mapping.
- `ProcfsProcessResolver`: name, user, cmdline.
- `PcapCapture`: per-flow byte accounting; DNS response + TLS ClientHello SNI sniffing → hostnames.
- `MaxMindGeoResolver`: country / city / ASN, offline.
- Panels: Processes (bandwidth per app), Connections (domain, country, protocol, rate).
- Async runtime (tokio) and background workers feeding the UI via channels.

## Phase 3 — LAN Radar
- Read kernel neighbor table (`/proc/net/arp` / netlink).
- Active ARP sweep of the subnet, mDNS / NetBIOS name discovery.
- MAC OUI → vendor database.
- Panel: devices (online/offline, vendor, alias, trust level).

## Phase 4 — Persistence & History
- SQLite (`rusqlite`): traffic per hour/day/month, per process; known devices; alerts.
- Config file loading (`config/default.toml` + `~/.config/netsentry/config.toml`).
- History view (daily/monthly usage).

## Phase 5 — Security
- Alerts: new device, ARP spoofing (gateway MAC changed), port scan, unusual upload.
- Threat intel blocklists (offline), Tor exit nodes.
- Listening ports audit.
- Actions: block IP/port via nftables, kill process, export pcap.
- Desktop notifications.

## Phase 6 — Internet Health
- Continuous ping to gateway and public DNS; latency, jitter, loss; Wi-Fi signal (dBm).

## Future
- Run on a router/Raspberry Pi gateway to see all LAN traffic.
- Pull stats from router via SNMP/NetFlow.
- Themes, mouse support, configurable layout.
