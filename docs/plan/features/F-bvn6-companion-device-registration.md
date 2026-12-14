---
id: F-bvn6
title: Companion device registration
summary: hassdash4linux registers itself as a mobile_app device so Home Assistant can send it notifications.
status: done
priority: should
milestone: v0-1
depends_on: [F-eed1]
decisions: [D-jbei, D-ulz6]
---

# F-bvn6: Companion device registration

## Description

The registration creates `notify.mobile_app_<device>` in Home Assistant and the encrypted webhook the app uses for events.

## Acceptance criteria

- [x] AC1: When the user connects with notifications enabled, the system shall register with `/api/mobile_app/registrations` using a random device ID and, by default, the short host name as device name.
- [x] AC2: The system shall store the webhook ID and secret only in the keyring and never log them or URLs that contain the webhook ID.
- [x] AC3: When the daemon starts, the system shall update the registration with the app version and OS through the encrypted webhook.
- [x] AC4: If Home Assistant answers the push channel with `not_found` or a webhook with HTTP 410, then the system shall drop the registration and show a hint; `Register again` in the preferences shall re-register with the same device ID.
- [x] AC5: The system shall encrypt webhook payloads with `crypto_secretbox` using the hex key and accept responses encrypted with the legacy key.

## Out of scope

- Renaming the device after registration (disconnect and connect again instead).
- Sending sensors (F-c4mw).

## Notes

After the device is deleted in Home Assistant, webhooks keep answering an empty HTTP 200 until Home Assistant restarts (then 410); the push channel's `not_found` is the reliable signal.

## Evidence

- AC1: `crates/hd-ha/src/mobile_app.rs::register`, `crates/hd-ha/src/mobile_app.rs::default_device_name`, `crates/hd-ui/src/prefs.rs::register_device`, `crates/hd-ha/tests/live_ha.rs::live`.
- AC2: `crates/hd-ha/src/client.rs::save_registration`. No test yet.
- AC3: `crates/hd-daemon/src/app.rs::refresh_registration`, `crates/hd-ha/src/mobile_app.rs::update_registration`, `crates/hd-ha/tests/live_ha.rs::live`.
- AC4: `crates/hd-daemon/src/app.rs::handle_control`, `crates/hd-ui/src/prefs.rs::register_device`. No test yet.
- AC5: `crates/hd-ha/src/mobile_app.rs::encrypt`, `crates/hd-ha/src/mobile_app.rs::roundtrip`, `crates/hd-ha/src/mobile_app.rs::pynacl_vector`, `crates/hd-ha/src/mobile_app.rs::legacy_key`.

## History

- 2026-11-01: Implemented (initial commit); documented 2026-12-14.
