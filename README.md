# NetSentry

> A btop-style terminal dashboard to monitor and secure your network.

NetSentry shows what is entering and leaving your machine, who is on your LAN,
how much bandwidth is consumed, and raises alerts on suspicious activity.

## Status

| Phase | Scope                                              | Status  |
|-------|----------------------------------------------------|---------|
| 0     | Architecture, workspace, walking skeleton          | ✅ done |
| 1     | Live bandwidth per interface (Braille charts)      | ✅ done |
| 2     | Connections, processes, DNS/SNI domains, GeoIP     | ⏳      |
| 3     | LAN device radar (ARP, mDNS, vendor lookup)        | ⏳      |
| 4     | Persistence (SQLite) + historical usage            | ⏳      |
| 5     | Security: alerts, ARP spoofing, port scan, blocking| ⏳      |
| 6     | Internet health (latency, jitter, loss)            | ⏳      |

See [docs/ROADMAP.md](docs/ROADMAP.md) for details.

## Quick start

```bash
cargo run --release
```

Keys: `↑/↓` or `j/k` select interface · `q` quit.

## Permissions

Phase 1 needs **no root** (reads `/sys/class/net`). Later phases need capabilities
instead of running as root:

```bash
cargo build --release
sudo setcap cap_net_raw,cap_net_admin=eip target/release/netsentry
```

- `CAP_NET_RAW`   — packet capture (pcap), ARP scanning
- `CAP_NET_ADMIN` — firewall rules (nftables)

## Requirements

- Linux, Rust ≥ 1.88 (edition 2024, let-chains)
- `libpcap` (Phase 2+): `sudo pacman -S libpcap`

## Documentation

- [Architecture](docs/ARCHITECTURE.md) — layers, dependency rule, where things go
- [Conventions](docs/CONVENTIONS.md) — naming, file layout, testing
- [Roadmap](docs/ROADMAP.md)
- [ADRs](docs/adr/) — architectural decisions and why
