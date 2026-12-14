---
id: D-jbei
title: Receive notifications over the mobile_app local push channel
status: accepted
date: 2026-11-01
decided_by: agent
supersedes: []
superseded_by: []
related: [D-ykih, D-acj0]
---

# D-jbei: Receive notifications over the mobile_app local push channel

## Context

Inferred from the existing code (first commit, 2026-11-01).
Users want `notify.<device>` in Home Assistant to reach their desktop, including action buttons, like the phone apps.
The official apps use cloud push or a local WebSocket channel; hassdash4linux has a WebSocket session anyway (D-ykih).

## Options

### A custom integration or HTTP endpoint on the desktop

- Pro: full control.
- Con: users must install an integration; an inbound port on the desktop.

### Register as a `mobile_app` device and subscribe to `mobile_app/push_notification_channel` (chosen)

- Pro: no integration to install; `notify.mobile_app_<name>` appears automatically; notifications arrive over the existing outbound connection.
- Con: notifications only arrive while the daemon runs; registration state can go stale when the device is deleted in Home Assistant.

## Decision

Register through `/api/mobile_app/registrations` with a random device ID (never `/etc/machine-id`), store the webhook ID and secret in the keyring, and subscribe to the push channel with `support_confirm: true`, confirming each message within 10 s.
Webhook calls (registration updates, notification actions) are encrypted with `crypto_secretbox` (`crates/hd-ha/src/mobile_app.rs::encrypt`).

## Consequences

- A deleted device shows up as `not_found` on the channel or HTTP 410 on a webhook; the daemon then drops the registration and shows a hint, and the user can register again with the same device ID.
- Sending desktop sensors to Home Assistant can reuse this registration (F-c4mw).
