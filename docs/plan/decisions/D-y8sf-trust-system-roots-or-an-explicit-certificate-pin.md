---
id: D-y8sf
title: Trust system roots or an explicit certificate pin, nothing else
status: accepted
date: 2026-11-01
decided_by: agent
supersedes: []
superseded_by: []
related: [D-k11c]
---

# D-y8sf: Trust system roots or an explicit certificate pin, nothing else

## Context

Inferred from the existing code (first commit, 2026-11-01).
Many Home Assistant instances use self-signed certificates on the local network.
Apps commonly offer an "ignore certificate errors" switch, which turns any network attacker into a token thief.

## Options

### System roots plus an "ignore errors" option

- Pro: works everywhere with one click.
- Con: silently accepts man-in-the-middle certificates forever.

### System roots plus an explicit SHA-256 pin of one certificate the user trusted (chosen)

- Pro: self-signed setups work; only that exact certificate is accepted; the user sees the fingerprint before trusting.
- Con: a renewed self-signed certificate needs trusting again.

## Decision

Build the rustls configuration from the system roots and, optionally, one `sha256:<hex>` pin stored in `connection.tls_pin` (`crates/hd-ha/src/tls.rs::build`).
There is no option to ignore certificate errors, HTTP redirects are disabled, and plain `http://` is accepted only for local hosts (`crates/hd-core/src/server.rs::is_local_host`).

## Consequences

- When verification fails, the UI shows the presented certificate's fingerprint and asks the user to compare it (`crates/hd-ui/src/connect.rs::ask_trust`).
- Never add an "ignore certificate errors" option; propose a superseding decision instead.
