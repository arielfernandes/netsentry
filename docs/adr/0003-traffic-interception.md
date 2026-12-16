# ADR 0003 — Traffic interception via local MITM proxy + ARP redirection

- **Status:** accepted
- **Date:** 2026-12-15

## Context

NetSentry aims for total situational awareness of the operator's own network,
including the **content** of traffic, not just volume. Two technical facts shape
the design:

1. Modern HTTPS/TLS cannot be "broken" from the outside. Plaintext is only
   recoverable by terminating TLS at a proxy the endpoint trusts, i.e. a proxy
   presenting certificates signed by a CA installed on that endpoint.
2. On a switched LAN a host only sees its own traffic unless it is the gateway,
   has a mirror/SPAN port, or inserts itself into the path (ARP redirection).

## Decision

Implement interception as two cooperating, opt-in adapters behind application
ports, kept out of the default run:

- **`MitmProxy`** (adapter for a new `TlsInterceptor` port): generate a CA once
  with `rcgen`, store it under the data dir, and expose it for the operator to
  install on **their own** devices. The proxy terminates TLS with `rustls`,
  mints leaf certs per host on the fly, and records decrypted HTTP(S) request/
  response metadata (and bodies on demand).
- **`ArpRedirector`** (adapter for a new `PathInserter` port): for explicitly
  chosen LAN targets on a network the operator owns, answer ARP so their frames
  route through NetSentry, enabling capture/proxying without a mirror port. It
  restores the neighbor table on exit.

Both are **disabled by default**, require explicit per-target opt-in, and are
gated behind the `interception` Cargo feature.

## Why this shape

- It is the honest, well-understood technique (this is what mitmproxy and
  bettercap do); no magic "TLS break", so behaviour is predictable and legal to
  reason about on one's own network.
- Ports keep the TUI and use cases independent of `rustls`/`pcap`, so the
  heavy crates compile only when the feature is on.
- CA-based interception is self-limiting: it works on devices the operator
  controls and fails on others (cert pinning / no CA), which is the correct
  security boundary, not a bug to work around.

## Scope and non-goals

- **In scope:** the operator's own hosts and networks, or networks they are
  authorized to test (lab, consent).
- **Shared networks (tenants/guests):** metadata-level monitoring and threat
  detection/blocking apply to every device (legitimate network defence); TLS
  content interception applies **only to the operator's own devices**, never to
  other users' devices — decrypting third-party HTTPS content is interception of
  private communications and is out of scope.
- **Out of scope / will not build:** hiding NetSentry's presence, defeating cert
  pinning, HSTS bypass, or anything targeting hosts outside the operator's
  network. These are detection-evasion / third-party-attack features and are
  explicitly excluded.

## Consequences

- New optional dependencies: `pcap`, `etherparse`, `rustls`, `rcgen`,
  `tokio` (interception runs async, fed to the UI over channels).
- Installing the CA is a manual operator step, documented in the README.
- Running capture/redirect needs `CAP_NET_RAW`/`CAP_NET_ADMIN` (see README),
  never full root.
