# Conventions

## Language
- All code, comments, docs, commits and identifiers in **English**.

## Comments
- **No comments in code** (no `//`, `///`, `//!`, no `#` in TOML).
- Code must explain itself through names, small functions and types.
- Explanations live in `docs/` (architecture, ADRs, roadmap).

## Naming
| Item            | Style                     | Example                          |
|-----------------|---------------------------|----------------------------------|
| Crates          | `netsentry-<layer>`       | `netsentry-domain`               |
| Files / modules | `snake_case`              | `traffic_source.rs`              |
| Types / traits  | `PascalCase`              | `TrafficSource`, `MonitorTraffic`|
| Use cases       | verb + noun               | `MonitorTraffic`, `BlockEndpoint`|
| Ports           | noun describing role      | `DeviceScanner`, `GeoResolver`   |
| Adapters        | technology + port         | `SysfsTrafficSource`, `PcapCapture` |

## File layout
- **One main type per file**; `mod.rs` only declares modules and re-exports.
- Re-export public types from the module (`pub use`), keep internals private.
- Keep files small (< ~300 lines). Split when they grow.

## Errors
- `domain` → `DomainError` (invariant violations).
- `application` → `AppError` (wraps domain errors and port failures).
- Binary → `anyhow` only at the top level.
- No `unwrap()` outside tests.

## Testing
- Domain: plain unit tests next to the code (`#[cfg(test)] mod tests`).
- Use cases: test with **in-memory fake ports** — no real I/O.
- Adapters: test against fake directories/fixtures when possible.
- Run: `cargo test` · lint: `cargo clippy --all-targets` · format: `cargo fmt`.

## Commits
Conventional Commits: `feat(traffic): ...`, `fix(tui): ...`, `docs: ...`, `refactor(domain): ...`.
