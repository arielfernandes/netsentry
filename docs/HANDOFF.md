# Handoff

This file lets any developer — human or machine — pick the project up cold.
Read it first, then [ARCHITECTURE.md](ARCHITECTURE.md), [CONVENTIONS.md](CONVENTIONS.md)
and [ROADMAP.md](ROADMAP.md). Obey the conventions strictly; they are enforced
by review and partly by the compiler.

## What NetSentry is

A btop-style terminal dashboard for a single Linux host that answers, live:
what is entering and leaving this machine, which process owns each connection,
who is on the LAN, how much bandwidth each uses, the health of the link, and —
on networks and devices the operator owns — the decrypted content of the
traffic. The goal is total, honest situational awareness of one's own network.

## Golden rules (do not break)

- **Clean Architecture, one crate per layer.** Dependencies point inward only:
  `domain` ← `application` ← {`infrastructure`, `tui`} ← `netsentry` (bin).
  The compiler enforces this; if you need a backward dependency, you are
  modelling it wrong.
- **No comments in any source file** (no `//`, `///`, `//!`, no `#` in TOML).
  Names, small functions and types carry the meaning. Explanations go in `docs/`.
- **English everywhere** (code, identifiers, commits, docs).
- **No `unwrap()`/`expect()` outside `#[cfg(test)]`.** Errors flow as
  `DomainError` → `AppError` → `anyhow` (only at the binary's top level).
- **One main type per file.** `mod.rs` only declares modules and re-exports.
- Conventional Commits (`feat(scope): ...`, `fix`, `docs`, `refactor`).
- Verify with: `cargo build`, `cargo test`, `cargo clippy --all-targets`,
  `cargo fmt --check`. All must be clean before a commit.

## Build / run / test

```bash
cargo run                      # debug TUI
cargo run --release            # fast TUI
cargo test                     # all crates
cargo clippy --all-targets     # lint (warnings denied in spirit)
cargo fmt                      # format
```

Keys: `1`–`6` switch view (overview, connections, processes, lan, security,
capture) · `↑/↓` or `j/k` select · `t` cycle theme · `q`/`Esc` quit.
In the LAN view: `s` port-scan the selected host (grabs HTTP/SSH/FTP/SMTP
banners) · `d` active subnet discovery · `f`/`b`/`u` mark trusted/blocked/unknown
· `a` edit alias (Enter saves, Esc cancels). In the Security view: `x` clears
alerts. Anywhere: `e` exports a markdown report to
`~/.config/netsentry/reports/`. Trust and alias persist in
`~/.config/netsentry/devices.json`. Drop a blocklist (IPs or CIDR, `#` comments)
at `~/.config/netsentry/blocklist.txt` to flag malicious endpoints.

## UI architecture: tabbed views

The screen is one header line, one tab bar, a per-view body, and a footer. The
view is chosen in `tui/src/view.rs` (`View` enum) and switched by number keys;
`tui/src/layout.rs` routes each view to its widgets. Add a panel by writing a
widget in `tui/src/widgets/`, using `widgets::panel::rounded`/`title` for the
btop-style rounded box with a numbered hotkey, then placing it in the relevant
view in `layout.rs`. Keep one dataset per `DataProvider` method and one snapshot
field per feature on `App`.

## Layout at a glance

```
crates/
  domain/          entities, value objects, rules (std only, no I/O)
  application/     use cases + ports (traits) + DTOs; knows only domain
  infrastructure/  adapters: sysfs, procfs, pcap, nftables, sqlite, geoip
  tui/             ratatui presentation; consumes DTOs via DataProvider
  netsentry/       composition root: wiring.rs + main.rs + config.rs
docs/              ARCHITECTURE, CONVENTIONS, ROADMAP, HANDOFF, adr/
config/default.toml
```

## Current state (keep this table honest)

| Area | State | Where |
|------|-------|-------|
| Workspace, docs, ADRs, CI-less verify loop | done | `docs/`, `Cargo.toml` |
| Bandwidth per interface (Braille chart, table, keys) | done | `traffic/`, `SysfsTrafficSource`, `MonitorTraffic` |
| Theme system (4 themes, `t` to cycle) | done | `tui/src/theme.rs` |
| Config file loading | done | `netsentry/src/config.rs` |
| Connections + owning process (rootless) | done | `ProcfsConnectionSource`, `ProcfsProcessResolver`, `MonitorConnections` |
| Reverse-DNS hostnames on connections (background, rootless) | done | `ReverseDnsCache` |
| Active LAN discovery (subnet sweep, `d` in LAN view, rootless) | done | `SubnetSweeper` |
| Internet health: TCP latency/jitter/loss (rootless) | done | `HealthMonitor`, overview |
| Processes view: connections grouped per process (rootless) | done | `tui/.../processes_table.rs`, View::Processes |
| LAN device radar (neighbor table, new-device flag, OUI vendor, rootless) | done | `ProcfsDeviceScanner`, `MonitorDevices`, `oui` |
| Full IEEE OUI vendors from the system file (fallback to built-in) | done | `oui::init`, `/usr/share/hwdata/oui.txt`, `[devices] oui_path` |
| Device trust + alias, persisted across runs (`f/b/u`, `a` in LAN) | done | `DeviceMarks`, `JsonKnownDeviceStore`, `~/.config/netsentry/devices.json` |
| Friendly device names over SSDP/UPnP (background, rootless) | done | `SsdpDiscovery`, overlaid in `Services::devices` |
| Security: ARP-spoofing + new-device alerts, listening-ports audit | done | `MonitorSecurity`, `ProcfsGatewaySource`, Security view |
| Security: new listening port + suspicious destination alerts | done | `DetectExposure` |
| Threat reputation (local blocklist, IPs + CIDR, v4/v6) | done | `FileThreatList`, `~/.config/netsentry/blocklist.txt`, `DetectExposure` |
| ARP watch: alert on any host's MAC change (not just gateway) | done | `MonitorSecurity::check_mac_changes`, `AlertKind::MacChanged` |
| Service watch: background re-scan, alert on newly opened LAN ports | done | `ServiceWatch` |
| TCP port scanner of LAN hosts (background, `s` in LAN view) | done | `ScanTarget`, `TcpConnectScanner` |
| Service banners (HTTP Server/title, SSH/FTP/SMTP greeting) in the scan | done | `service_banner`, `OpenPort::banner`, scan panel |
| Exposed-listener flag (0.0.0.0 vs loopback) in the audit | done | `listening_table` SCOPE column |
| Clear/ack alerts (`x` in Security) | done | `*::clear`, `Services::clear_alerts` |
| Export markdown network report (`e`) | done | `App::build_report`, `Services::export_report` |
| Network panel: gateway + DNS resolver audit (public vs local) | done | `read_resolvers`, `NetInfo`, `netinfo_panel` |
| UDP services included in the listening audit | done | `listening_table::is_service` |
| Filter connections and processes (`/`) | done | `App::matches_filter` |
| Per-device online/offline + first-seen tracking | done | `MonitorDevices` history, `DeviceView::online` |
| GeoIP country per connection (CC column) | done | `MaxmindGeoLocator`, `ConnectionView::country`; needs the DB-IP `.mmdb` (see note below) |
| Connection history in SQLite + History tab (7) | done | `ConnectionHistory`, `HistorySnapshot`, `history_table` |
| TLS certificate inspection on open HTTPS ports | done | `tls_probe::probe_cert`, shown in the scan panel banner |
| Beaconing detection (regular contact intervals) | done | `contacts` table + `beacon_period`, PATTERN column in History |
| DNS / mDNS / TLS-SNI sniffer (Capture tab, own host) | done | `AfPacketCapture` (pnet_datalink); needs `cap_net_raw` (graceful off-state otherwise) |
| mDNS device names on the LAN radar | done | `AfPacketCapture::names` (A/AAAA records), overlaid in `wiring::devices` after SSDP |
| nftables blocking of a device/endpoint | todo | Phase 5 (needs CAP_NET_ADMIN; works in docker with --cap-add NET_ADMIN) |
| Firewall actions (block a device/endpoint) | todo | Phase 5 (needs CAP_NET_ADMIN/nftables) |
| Full visibility + TLS interception | todo | Phase 7, see ADR 0003 |

The domain for every phase is already modelled (`connection`, `device`,
`security`, `health`, `process`), and the application ports
(`ConnectionSource`, `ProcessResolver`, `DeviceScanner`, `GeoResolver`,
`Firewall`) are declared. Most remaining work is writing adapters and use cases
against those ports, plus TUI panels.

## How to add a feature (the ritual)

1. Model it in `domain/src/<context>/` with unit tests.
2. If new external data is needed, declare a port trait in
   `application/src/ports/`.
3. Write the use case in `application/src/use_cases/<verb_noun>.rs`; test it
   with an in-memory fake port (see `monitor_traffic.rs` tests for the pattern).
4. Implement the adapter in `infrastructure/src/<technology>/`; test against
   fixture directories where possible.
5. Add a DTO in `application/src/dto/` and a widget in `tui/src/widgets/`,
   registered in `tui/src/layout.rs`.
6. Wire it in `netsentry/src/wiring.rs`.

## Security & authorization scope (read before Phase 5/7)

NetSentry's active and interception features are built for **networks and
devices the operator owns or is explicitly authorized to test**. Specifically:

- **TLS interception** (Phase 7) works only on devices where the operator has
  installed NetSentry's generated CA. It cannot silently decrypt third-party or
  cert-pinned traffic — that is HTTPS working as designed, and the tool does not
  try to defeat it.
- **ARP redirection** and active scanning touch other hosts on the LAN; run them
  only on a network you own or are authorized to test.
- Firewall/kill actions (Phase 5) change system state and require capabilities;
  they always prompt and are logged.

### Shared / multi-tenant networks

When other people (e.g. tenants) use the operator's connection, the operator has
a legitimate need to protect the network and limit their own liability, but the
other users are private third parties. The rule the project follows:

- **Allowed for all devices on an owned network:** metadata-level visibility —
  device radar, per-device bandwidth and quotas, flow destinations (DNS/SNI),
  GeoIP, protocol, volume — plus threat detection (port scan, new device,
  malicious endpoint, ARP spoofing) and firewall blocking/isolation.
- **Restricted to the operator's own devices:** TLS content interception
  (Phase 7). Decrypting third parties' HTTPS content is interception of private
  communications, is unlawful in most jurisdictions, and creates liability for
  the operator rather than protecting them. Do not build or wire it to target
  other people's devices.

The project deliberately contains **no** detection-evasion, no traffic that
hides NetSentry's presence, and nothing aimed at hosts outside the operator's
own network, nor at reading other users' content. Keep it that way.

## Next concrete steps (backlog)

The rootless, no-new-dependency queue is done (traffic, health, connections +
reverse DNS, processes, LAN radar with OUI/SSDP/discovery/scan+banner, trust +
alias persistence, online/offline + first-seen, alert centre incl. ARP/threat/
new-port/suspicious-dest/new-service, listening audit with TCP+UDP + exposed
flag, DNS/gateway audit, filter, report export) — plus the no-sudo dependency
queue (GeoIP, SQLite history, TLS cert inspection). What remains needs a
capability or a decision.

GeoIP data file (required for the CC column to populate): the app reads
`~/.config/netsentry/geoip-country.mmdb` and silently shows no country if it is
missing. Fetch the free, no-key DB-IP country-lite database (CC-BY licensed):
`curl -s https://download.db-ip.com/free/dbip-country-lite-$(date +%Y-%m).mmdb.gz
| gunzip > ~/.config/netsentry/geoip-country.mmdb`. The SQLite history lives at
`~/.config/netsentry/history.db` and is created on first run.

Capture tab (DNS/mDNS/SNI) is built but dormant until the process has
`CAP_NET_RAW`. Two ways to grant it:
- **No host sudo (preferred here):** `./scripts/capture.sh` runs the binary in an
  `archlinux` container with `--network host --cap-add NET_RAW`, mounting the host
  binary and `~/.config/netsentry`. The user is in the `docker` group, so no sudo.
  The archlinux image is used because the binary links the host's `libssl.so.4`.
- **On the host:** `sudo setcap cap_net_raw+ep ./target/debug/netsentry` (re-run
  after each rebuild; remove with `sudo setcap -r <binary>`). Note `sudo` via the
  the sandboxed `!` prompt cannot read a password — run it in a real terminal.

Without the capability the tab shows an off-state hint and the rest of the app is
unaffected. On a switched network it sees this host's own DNS/SNI plus broadcast/
multicast (mDNS, DHCP) — verified live: forward DNS for browsed domains and
`_googlecast._tcp.local` from the LAN Chromecasts — not other devices' unicast
traffic (that needs the router — see memory `router-monitoring`).

Needs setcap / sudo (Phase 5/7):
- nftables blocking — CAP_NET_ADMIN (works in docker with --cap-add NET_ADMIN,
  no host sudo). IMPORTANT and deferred by the user ("depois vemos"): on this host
  nftables can only filter the HOST's own traffic (output/input) because the host
  is not the gateway, so it CANNOT cut a tenant device off the internet — only
  self-protect (block the host from a malicious endpoint). Cutting tenant devices
  needs the inline/gateway box (see `router-monitoring`); the same `Firewall` port
  then extends to the forward chain. ARP-spoof cutoff (netcut-style) is explicitly
  OUT OF SCOPE: it is the attack NetSentry detects, and hostile on a shared net.
- TLS interception for the operator's OWN devices only — Phase 7.

Router / tenant-traffic visibility (deferred — see memory `router-monitoring`):
the gateway is a **locked ISP-managed router** (no SSH; ISP-managed via TR-069), so
the conntrack/dnsmasq-over-SSH collector is not possible on it. Three paths when
revisited: (A) scrape the ISP router web admin's connected-devices list (needs admin
password); (B) inline device — ISP router in bridge mode + own box (Pi/mini-PC/OpenWRT)
reading conntrack + dnsmasq (full visibility, costs hardware); (C) stay host-based.
