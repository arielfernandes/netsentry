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
- Read kernel neighbor table (`/proc/net/arp` / netlink). ✅ (`ProcfsDeviceScanner`,
  `MonitorDevices`, new-device flag, LAN Devices panel — rootless)
- Active ARP sweep of the subnet, mDNS / NetBIOS name discovery.
- MAC OUI → vendor database.
- Panel: devices (online/offline, vendor, alias, trust level).

## Phase 4 — Persistence & History
- SQLite (`rusqlite`): traffic per hour/day/month, per process; known devices; alerts.
- Config file loading (`config/default.toml` + `~/.config/netsentry/config.toml`).
- History view (daily/monthly usage).

## Phase 5 — Security
- Alerts: new device ✅, ARP spoofing (gateway MAC changed) ✅ (`MonitorSecurity`),
  port scan, unusual upload.
- Listening-ports audit ✅ (Security view).
- TCP connect port scanner ✅ (`ScanTarget`, `TcpConnectScanner`, LAN view, `s` key).
- Threat intel blocklists (offline), Tor exit nodes.
- Listening ports audit.
- Actions: block IP/port via nftables, kill process, export pcap.
- Desktop notifications.

## Phase 6 — Internet Health
- Continuous ping to gateway and public DNS; latency, jitter, loss; Wi-Fi signal (dBm).

## Phase 7 — Full Visibility & Interception
Goal: see the plaintext of your own traffic and every flow crossing a network
you own. Scope and rules in [adr/0003-traffic-interception.md](adr/0003-traffic-interception.md)
and HANDOFF.md — own networks and own devices only.

- `PacketCapture` port + `PcapPassiveCapture` adapter: promiscuous capture on a
  chosen interface; per-flow 5-tuple accounting, DNS/SNI extraction.
- `ArpRedirector` adapter: put NetSentry in the path for chosen LAN hosts on a
  network you own (so their flows become visible without a mirror port). Off by
  default, explicit per-target opt-in, auto-restores the neighbor table on exit.
- `TlsInterceptor` port + `MitmProxy` adapter: local CA generated once, served to
  the operator to install on their own devices; transparent proxy that terminates
  TLS, logs the decrypted HTTP(S) request/response metadata (method, host, path,
  status, size) and, on demand, bodies. mitmproxy-style, in Rust (`rustls` + a
  generated CA via `rcgen`).
- Inspection panel: live request log per device/process, with filters; flag
  secrets seen in cleartext (tokens, basic-auth) so you can fix them.
- Export: pcap / HAR for offline analysis.

## Cross-cutting (done out of phase order)
- Theme system: 4 themes, `t` to cycle. ✅
- Config loading (`config/default.toml` + `~/.config/netsentry/config.toml`). ✅

## Future
- Run on a router/Raspberry Pi gateway to see all LAN traffic.
- Pull stats from router via SNMP/NetFlow.
- Mouse support, configurable layout.
