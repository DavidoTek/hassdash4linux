---
id: F-omor
title: Connection status and recovery
summary: The tray shows the connection state and recovers from network loss, suspend and expired logins.
status: done
priority: must
milestone: v0-1
depends_on: [F-eed1]
decisions: [D-ykih, D-zmkl]
---

# F-omor: Connection status and recovery

## Description

A permanently running tray app must heal itself after network changes and tell the user clearly when it can't.

## Acceptance criteria

- [x] AC1: The system shall show an amber tray icon while connected, grey while connecting or disconnected, and red on errors (invalid config, keyring failure, rejected login), with a status line at the top of the menu.
- [x] AC2: When the connection drops, the system shall reconnect with exponential backoff from 1 s to 60 s plus up to 25 % jitter.
- [x] AC3: If no `pong` arrives within 10 s of a ping (sent every 30 s), then the system shall close the session and reconnect.
- [x] AC4: If Home Assistant rejects the login, then the system shall stop reconnecting, show the red state, and the main window shall offer `Log in again` with the address pre-filled, keeping the entries and device ID.
- [x] AC5: When the computer resumes from suspend, the system shall reconnect immediately.
- [x] AC6: If no tray host is available within 20 s of startup and none was seen before, then the system shall open the settings window with a hint about the missing tray support.
- [x] AC7: When the user starts hassdash4linux while it is running, the system shall show the settings instead of starting a second daemon.

## Out of scope

- Offline caching of states.

## Notes

Resume detection uses logind on the system bus; it is skipped when the system bus is unavailable (for example in some sandboxes).

## Evidence

- AC1: `crates/hd-daemon/src/app.rs::refresh_tray`, `crates/hd-daemon/src/icons.rs::tray`, `crates/hd-daemon/src/icons.rs::icons_decode`.
- AC2: `crates/hd-daemon/src/app.rs::connection_task`, `crates/hd-daemon/src/app.rs::jitter`. No test yet.
- AC3: `crates/hd-ha/src/ws.rs::Session`. No test yet.
- AC4: `crates/hd-daemon/src/app.rs::handle_session`, `crates/hd-ui/src/entries.rs::connect`. No test yet.
- AC5: `crates/hd-daemon/src/dbus.rs::watch_sleep`. No test yet.
- AC6: `crates/hd-daemon/src/app.rs::run`. Manual check (screen lock on GNOME, fixed in c44cab5).
- AC7: `crates/hd-daemon/src/dbus.rs::start`. No test yet.

## History

- 2026-11-01: Implemented (initial commit); documented 2026-12-14.
- 2026-11-10: No longer shows the missing-tray hint after a screen lock on GNOME.
