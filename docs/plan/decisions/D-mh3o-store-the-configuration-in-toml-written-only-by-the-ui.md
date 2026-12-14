---
id: D-mh3o
title: Store the configuration in TOML, written only by the UI
status: accepted
date: 2026-11-01
decided_by: agent
supersedes: []
superseded_by: []
related: [D-xl7h, D-ulz6]
---

# D-mh3o: Store the configuration in TOML, written only by the UI

## Context

Inferred from the existing code (first commit, 2026-11-01).
Two processes read the configuration; races or partial writes must not corrupt it.
Users may want to read or edit it by hand.

## Options

### Both processes write, or a database

- Pro: the daemon could persist runtime state.
- Con: write races; harder to edit by hand.

### One TOML file, written only by the UI, atomically with mode 0600; the daemon only reads it (chosen)

- Pro: no races; readable and diffable; validated on every load.
- Con: runtime findings (a deleted registration) are only shown in the tray, not persisted.

## Decision

Keep `~/.config/hassdash4linux/config.toml` with schema `version = 1`, validated on load (`crates/hd-core/src/config.rs::Config`), written by `crates/hd-core/src/config.rs::Config::save_to` through a temporary file and rename, then signalled with `ReloadConfig()`.
The file never contains secrets (D-ulz6) or service names (D-54ub).

## Consequences

- An invalid file puts the tray in an error state and the UI offers to fix it, instead of crashing.
- `Config::validate` rejects any `version` other than 1, so a schema change needs a new version and explicit migration code.
