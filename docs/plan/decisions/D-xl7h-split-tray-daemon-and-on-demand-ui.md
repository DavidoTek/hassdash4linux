---
id: D-xl7h
title: Split a GTK-free tray daemon from an on-demand UI process
status: accepted
date: 2026-11-01
decided_by: agent
supersedes: []
superseded_by: []
related: [D-zmkl, D-1gli, D-33wz]
---

# D-xl7h: Split a GTK-free tray daemon from an on-demand UI process

## Context

Inferred from the existing code (first commit, 2026-11-01).
The tray process runs for the whole desktop session, so its idle memory and CPU use matter more than anything else.
Initialising GTK costs 60–150 MB of memory that is never returned to the system.
Windows are needed rarely: for settings and for controlling a device.

## Options

### One process with GTK

- Pro: one binary, shared state, no IPC.
- Con: 60–150 MB resident for the whole session, even when no window is open.

### GTK-free daemon plus a UI process started on demand (chosen)

- Pro: the daemon idles at about 10 MB RSS; the UI's memory is returned when its last window closes.
- Con: two binaries, a small D-Bus interface, and the UI needs its own Home Assistant session.

## Decision

Use two binaries: `hassdash4linux` (tray, connection, notifications; no GTK or glib) and `hassdash4linux-ui` (GTK4 and libadwaita), which the daemon starts with `--settings` or `--entity <id>` and which exits when its last window closes.
The deciding reason is the idle footprint of the always-running process.

## Consequences

- The daemon must never depend on GTK or glib; `cargo tree -p hd-daemon | grep -i gtk` must print nothing.
- The UI talks to Home Assistant itself instead of through the daemon, so the daemon's D-Bus API stays minimal (D-33wz).
- The config file is the only shared state; the UI writes it and tells the daemon to reload (D-mh3o).
- Revisit if a toolkit appears that can show windows from the daemon for well under 20 MB.
