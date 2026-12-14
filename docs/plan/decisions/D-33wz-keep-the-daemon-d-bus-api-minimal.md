---
id: D-33wz
title: Keep the daemon's D-Bus API to three methods without arguments
status: accepted
date: 2026-11-01
decided_by: agent
supersedes: []
superseded_by: []
related: [D-xl7h, D-k11c]
---

# D-33wz: Keep the daemon's D-Bus API to three methods without arguments

## Context

Inferred from the existing code (first commit, 2026-11-01).
The UI must tell the daemon to reload its configuration, and a second launch should show the settings.
Any D-Bus method that takes arguments is reachable by every process in the session.

## Options

### A rich API (call a service, open an entity window by ID)

- Pro: scripting and integrations.
- Con: any session process could control the home through it.

### Only `ReloadConfig`, `ShowSettings` and `Quit`, without arguments (chosen)

- Pro: nothing reachable over D-Bus can call Home Assistant services or choose what to call.
- Con: no scripting interface.

## Decision

Own the bus name `net.davidotek.hassdash4linux.Daemon` and expose exactly `ReloadConfig()`, `ShowSettings()` and `Quit()` (`crates/hd-core/src/ipc.rs::Daemon`).
Owning the name also makes the daemon single-instance.

## Consequences

- Do not add methods that could control Home Assistant; propose a superseding decision if scripting is ever needed.
- `ReloadConfig` reads the config file, which is already validated on load (D-mh3o).
