---
id: F-t8ut
title: Desktop notifications from Home Assistant
summary: Notifications sent to `notify.mobile_app_<device>` appear on the desktop, with action buttons and links.
status: done
priority: must
milestone: v0-1
depends_on: [F-bvn6]
decisions: [D-jbei, D-acj0]
---

# F-t8ut: Desktop notifications from Home Assistant

## Description

Automations can reach the user at their computer the same way they reach a phone, without any code running on the desktop on Home Assistant's behalf.

## Acceptance criteria

- [x] AC1: When Home Assistant sends a notification over the push channel, the system shall show it as a desktop notification, with the title capped at 256 and the message at 4096 characters.
- [x] AC2: The system shall show up to 3 action buttons; when the user clicks one, the system shall fire `mobile_app_notification_action` with the action key and tag through the encrypted webhook.
- [x] AC3: When a notification has the same `tag` as a shown one, the system shall replace it; `message: clear_notification` with a tag shall close it.
- [x] AC4: When the user clicks a notification or a URI action, the system shall open only an `http(s)` URL or a path relative to the Home Assistant URL, and only then.
- [x] AC5: If the message is a command (`command_*` or another special message), then the system shall ignore it.
- [x] AC6: If more than 10 notifications arrive within 10 s, then the system shall drop the extra ones.
- [x] AC7: The system shall confirm each push message so Home Assistant keeps the channel open.

## Out of scope

- Commands that act on the computer (D-acj0).
- Notification images, sounds and persistent history.

## Evidence

- AC1: `crates/hd-daemon/src/push.rs::parse`, `crates/hd-daemon/src/notify.rs::Notifier::show_ha`, `crates/hd-daemon/src/push.rs::simple`, `crates/hd-daemon/src/push.rs::sanitises_text`, `crates/hd-ha/tests/live_ha.rs::live`.
- AC2: `crates/hd-daemon/src/app.rs::notification_action`, `crates/hd-ha/src/mobile_app.rs::fire_event`, `crates/hd-daemon/src/push.rs::data_fields`, `crates/hd-ha/tests/live_ha.rs::live` (webhook event step).
- AC3: `crates/hd-daemon/src/notify.rs::Notifier::clear_tag`, `crates/hd-daemon/src/push.rs::commands_and_clear`.
- AC4: `crates/hd-daemon/src/push.rs::resolve_url`, `crates/hd-daemon/src/notify.rs::open_url`, `crates/hd-daemon/src/push.rs::urls`.
- AC5: `crates/hd-daemon/src/push.rs::parse`, `crates/hd-daemon/src/push.rs::commands_and_clear`.
- AC6: `crates/hd-daemon/src/notify.rs::Notifier::allow`. No test yet.
- AC7: `crates/hd-daemon/src/app.rs::connection_task`, `crates/hd-ha/tests/live_ha.rs::live` (push received and confirmed).

## History

- 2026-11-01: Implemented (initial commit); documented 2026-12-14.
