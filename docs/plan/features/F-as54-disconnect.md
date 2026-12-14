---
id: F-as54
title: Disconnect
summary: The user disconnects hassdash4linux from Home Assistant and removes its credentials.
status: done
priority: should
milestone: v0-1
depends_on: [F-eed1]
decisions: [D-uelk, D-ulz6]
---

# F-as54: Disconnect

## Description

Users leaving a machine or switching instances need a clean way to revoke access.

## Acceptance criteria

- [x] AC1: When the user confirms Disconnect, the system shall revoke the refresh token in Home Assistant (best effort) and delete every secret stored for that server.
- [x] AC2: The system shall offer to also remove the tray entries, and shall keep the companion device ID so a later registration replaces the old device.
- [x] AC3: If revoking fails (for example offline), then the system shall still delete the local secrets and log a warning.

## Out of scope

- Deleting the companion device in Home Assistant (that needs an admin).

## Evidence

- AC1: `crates/hd-ui/src/prefs.rs::disconnect`, `crates/hd-ha/src/auth.rs::revoke`, `crates/hd-core/src/secrets.rs::SecretStore::delete_all`, `crates/hd-ha/tests/live_ha.rs::live` (revocation step).
- AC2: `crates/hd-ui/src/prefs.rs::confirm_disconnect`, `crates/hd-ui/src/prefs.rs::disconnect`. No test yet.
- AC3: `crates/hd-ui/src/prefs.rs::disconnect`. No test yet.

## History

- 2026-11-01: Implemented (initial commit); documented 2026-12-14.
