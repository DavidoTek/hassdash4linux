---
id: D-s9kx
title: Use only APIs available to non-admin users
status: accepted
date: 2026-11-01
decided_by: agent
supersedes: []
superseded_by: []
related: [D-k11c, D-ykih]
---

# D-s9kx: Use only APIs available to non-admin users

## Context

Inferred from the existing code (first commit, 2026-11-01).
A desktop tray app holds a long-lived credential on a machine that may be shared or compromised.
An administrator token can change the configuration, install integrations and read every secret in Home Assistant.

## Options

### Require or allow an administrator account

- Pro: access to admin-only registries and config APIs.
- Con: a stolen token controls the whole instance.

### Work fully with a dedicated non-admin user (chosen)

- Pro: a stolen token can do at most what the user can do; the README tells users to create such a user.
- Con: some registry data (areas, devices) may be missing; features must avoid admin-only APIs.

## Decision

Every WebSocket and REST call shall work for a non-admin user.
The live test (`crates/hd-ha/tests/live_ha.rs::live`) logs in as the non-admin user `tray` and exercises every call the app makes.

## Consequences

- Admin-only APIs fail in the live test, which keeps this rule enforced.
- Optional registry data degrades gracefully when not permitted.
