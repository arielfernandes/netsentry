# Architecture

NetSentry follows **Clean Architecture** with **DDD-style bounded contexts**.
Each layer is a separate Cargo crate, so the **compiler enforces** the
dependency rule: an inner crate simply cannot import an outer one.

## Layers

```mermaid
flowchart TD
    bin["netsentry (bin) - composition root"]
    tui["tui - presentation (ratatui)"]
    infra["infrastructure - adapters (sysfs, pcap, sqlite, nftables)"]
    app["application - use cases + ports"]
    domain["domain - entities, value objects, rules"]

    bin --> tui
    bin --> infra
    tui --> app
    infra --> app
    app --> domain
    tui --> domain
    infra --> domain
```

| Crate                      | Path                     | Knows about               | Must NOT know about        |
|----------------------------|--------------------------|---------------------------|----------------------------|
| `netsentry-domain`         | `crates/domain`          | nothing (std only)        | I/O, Linux, terminal, DB   |
| `netsentry-application`    | `crates/application`     | domain                    | concrete tech (pcap, tui)  |
| `netsentry-infrastructure` | `crates/infrastructure`  | domain, application ports | the TUI                    |
| `netsentry-tui`            | `crates/tui`             | domain, application DTOs  | infrastructure             |
| `netsentry`                | `crates/netsentry`       | everything (wiring only)  | business logic             |

## Bounded contexts (domain)

| Context      | Folder                         | Core types                                   |
|--------------|--------------------------------|----------------------------------------------|
| Traffic      | `domain/src/traffic/`          | `InterfaceName`, `TrafficSample`, `TrafficRate`, `TrafficHistory` |
| Connection   | `domain/src/connection/`       | `Connection`, `ConnectionKey`, `Protocol`    |
| Process      | `domain/src/process/`          | `Process`, `ProcessId`                       |
| Device       | `domain/src/device/`           | `Device`, `TrustLevel`                       |
| Security     | `domain/src/security/`         | `Alert`, `AlertKind`, `Severity`             |
| Health       | `domain/src/health/`           | `LatencySample`, `LinkQuality`               |
| Shared kernel| `domain/src/shared/`           | `ByteCount`, `Bandwidth`, `MacAddress`, `DomainError` |

## Data flow (one tick)

```mermaid
sequenceDiagram
    participant TUI as tui::app (event loop)
    participant W as netsentry::wiring (DataProvider)
    participant UC as MonitorTraffic (use case)
    participant P as SysfsTrafficSource (adapter)
    participant D as domain (TrafficRate/History)

    TUI->>W: traffic(now)
    W->>UC: tick(now)
    UC->>P: read_counters()
    P-->>UC: Vec<(InterfaceName, InterfaceCounters)>
    UC->>D: TrafficRate::between / history.push
    UC-->>TUI: TrafficSnapshot (DTO)
    TUI->>TUI: render widgets
```

## "Where do I put...?"

| I want to add...                         | Goes in                                                   |
|------------------------------------------|-----------------------------------------------------------|
| A new concept/rule (e.g. "quota exceeded")| `domain/src/<context>/`                                  |
| A new data source abstraction            | `application/src/ports/<name>.rs` (trait)                 |
| A new feature/flow                       | `application/src/use_cases/<verb_noun>.rs`                |
| Data shaped for the screen               | `application/src/dto/`                                    |
| Code that touches Linux/pcap/DB/network  | `infrastructure/src/<technology>/`                        |
| A new panel                              | `tui/src/widgets/<panel>.rs` + register in `layout.rs`    |
| Colors                                   | `tui/src/theme.rs`                                        |
| Connecting an adapter to a use case      | `netsentry/src/wiring.rs`                                 |

## Adding a feature: checklist

1. Model it in `domain` (+ unit tests).
2. Declare the port trait in `application/ports` if new data is needed.
3. Write the use case in `application/use_cases` (test it with an in-memory fake port).
4. Implement the adapter in `infrastructure`.
5. Add a DTO + widget in `tui`.
6. Wire it in `netsentry/src/wiring.rs`.
