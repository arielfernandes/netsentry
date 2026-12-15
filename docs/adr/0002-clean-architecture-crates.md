# ADR 0002 — Clean Architecture with a crate per layer

- **Status:** accepted
- **Date:** 2026-12-15

## Context
The project will grow across many features (traffic, connections, LAN, security).
We want every piece to have an obvious home and to prevent accidental coupling.

## Decision
- Layers: `domain` → `application` → `infrastructure` / `tui` → `netsentry` (bin).
- Each layer is its own crate; dependencies point inward only.
- Domain organized by bounded context (`traffic`, `connection`, `process`, `device`, `security`, `health`).
- Application defines **ports** (traits); infrastructure provides **adapters**.
- The TUI consumes only application DTOs through a `DataProvider` trait.
- The binary crate is the single **composition root** (`wiring.rs`).

## Consequences
- Violations become compile errors instead of code-review comments.
- Use cases are testable with in-memory fakes.
- Slight boilerplate (traits, DTOs). Pragmatic exceptions are allowed when
  documented in a new ADR.
