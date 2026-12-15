# ADR 0001 — Rust + ratatui

- **Status:** accepted
- **Date:** 2026-12-15

## Context
We need a fast, low-overhead, btop-style TUI that captures packets, reads kernel
data and runs continuously. Both Rust and Go were evaluated on the target machine
(Arch Linux, Rust 1.100, Go 1.27, libpcap 1.11):

- Rust probe: `ratatui` + `pcap` + `procfs` compiled and listed 12 capture devices.
- Go probe: `bubbletea` + `lipgloss` + `gopacket/pcap` compiled and listed 12 devices.

## Decision
Use **Rust** with **ratatui**.

## Reasons
- Braille charts and widgets identical in spirit to btop.
- Minimal CPU/RAM while capturing packets at high rates (no GC).
- Cargo workspaces allow one crate per layer → the compiler enforces Clean Architecture.
- Strong ecosystem: `pcap`, `etherparse`, `procfs`, `rusqlite`, `maxminddb`, `tokio`.

## Consequences
- Slower compile times and steeper learning curve than Go.
- Go remains a viable alternative if the project is ever ported.
