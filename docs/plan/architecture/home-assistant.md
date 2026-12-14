# Communication with Home Assistant

Every exchange between hassdash4linux and Home Assistant, in one place.
All of it lives in `crates/hd-ha/`; the security rules behind it are in [../security.md](../security.md).

## Transport

- Every connection goes to the one configured base URL (`connection.url`), normalised by `crates/hd-core/src/server.rs::normalize`.
- TLS uses the system roots, or exactly the pinned certificate in `connection.tls_pin` (D-y8sf); `http://` is accepted only for local hosts.
- REST (`crates/hd-ha/src/http.rs::Http`): redirects disabled, 10 s connect and 30 s request timeout, response bodies capped at 8 MiB, `User-Agent: hassdash4linux/<version>`.
- WebSocket (`crates/hd-ha/src/ws.rs::Session`): `wss://` or `ws://` on `/api/websocket`, 15 s connect timeout, messages capped at 32 MiB, 30 s request timeout, ping every 30 s and closed after 10 s without pong.
- Each process opens at most one WebSocket session; the daemon reconnects with backoff (1–60 s), the UI on demand through `crates/hd-ui/src/ui.rs::HaLink::session`.

## Authentication

### Browser login (OAuth2 + PKCE)

```mermaid
sequenceDiagram
    actor User
    participant UI as hassdash4linux-ui
    participant L as Loopback listener<br/>127.0.0.1:port
    participant B as Browser
    participant HA as Home Assistant
    UI->>HA: GET /auth/providers (is this Home Assistant?)
    UI->>L: bind random port
    UI->>B: open /auth/authorize?client_id=http://127.0.0.1:port/&redirect_uri=…/callback&state&code_challenge (S256)
    User->>B: log in (incl. MFA)
    B->>HA: login flow
    HA-->>B: redirect to /callback?code&state
    B->>L: GET /callback?code&state
    L->>L: constant-time state check, else HTTP 400 and keep waiting (max 300 s)
    UI->>HA: POST /auth/token grant_type=authorization_code, code, client_id, code_verifier
    HA-->>UI: access_token, refresh_token, expires_in
    UI->>UI: refresh token to keyring, client_id to config
```

- Code: `crates/hd-ha/src/auth.rs::oauth_login`, `crates/hd-ha/src/auth.rs::wait_for_code`.
- Refresh: `POST /auth/token` with `grant_type=refresh_token`, `client_id` and `refresh_token` (`crates/hd-ha/src/auth.rs::refresh`); access tokens are cached until 60 s before expiry (`crates/hd-ha/src/client.rs::Connector::access_token`).
- Revoke on disconnect: `POST /auth/revoke` with the refresh token, or `POST /auth/token` with `action=revoke` on older versions that answer 404 or 405 (`crates/hd-ha/src/auth.rs::revoke`).

### Long-lived access token

- The user pastes a token created in their Home Assistant profile; it is used directly as the bearer token and stored in the keyring.
- A rejected token (HTTP 401 or `auth_invalid`) becomes `HaError::Auth`, which stops reconnecting (F-omor).

### WebSocket handshake

1. Server sends `auth_required`.
1. Client sends `{"type": "auth", "access_token": …}`.
1. Server answers `auth_ok` with `ha_version`, or `auth_invalid`.

## WebSocket commands

Every command works for a non-admin user (D-s9kx); the live test checks this.

- `get_config`: location name at login; `unit_system.temperature` for climate entries (`crates/hd-ha/src/ws.rs::Session::temperature_unit`).
- `get_states`: entity lists for the pickers and names in the entry list (UI only).
- `subscribe_entities` with `entity_ids`: live state of the configured entries, in the compressed `a`/`c`/`r` format decoded by `crates/hd-ha/src/entities.rs::EntityCache::apply`.
- `unsubscribe_events`: sent when a `Subscription` is dropped.
- `call_service` with `domain`, `service`, `service_data` and `target.entity_id`: only with a `ServiceCall` from `action_service` or `control::service_call` (D-54ub, D-7kv5).
- `config/entity_registry/list_for_display`: `display_precision` of sensors (daemon) and entity areas in the pickers (UI).
- `config/area_registry/list`, `config/device_registry/list`: area names in the pickers; optional, treated as empty if not permitted.
- `mobile_app/push_notification_channel` with `webhook_id` and `support_confirm: true`: the notification subscription (D-jbei).
- `mobile_app/push_notification_confirm` with `webhook_id` and `confirm_id`: sent within 10 s of each push message.
- `ping`: heartbeat every 30 s.

### Services that can be called

- Tray actions (`crates/hd-core/src/entry.rs::action_service`): `automation.trigger` (`skip_condition`), `scene.turn_on`, `script.turn_on`, `button.press`, `input_button.press`.
- Device controls (`crates/hd-core/src/control.rs::service_call`):
  - `light.turn_on` (`brightness_pct`, `color_temp_kelvin`, `rgb_color`) and `light.turn_off`;
  - `switch.turn_on`, `switch.turn_off`;
  - `fan.turn_on`, `fan.turn_off`, `fan.set_percentage` (`percentage`), `fan.set_preset_mode` (`preset_mode`), `fan.oscillate` (`oscillating`);
  - `climate.set_hvac_mode` (`hvac_mode`), `climate.set_temperature` (`temperature`, or `target_temp_low` and `target_temp_high`).
- Nothing else; adding a service means changing one of these two functions (security review required).

## Companion device (`mobile_app`)

### Registration

- `POST /api/mobile_app/registrations` with the bearer token and `device_id` (random UUID from the config, never `/etc/machine-id`), `app_id` `net.davidotek.hassdash4linux`, `app_name`, `app_version`, `device_name`, `manufacturer`, `model`, `os_name: Linux`, `os_version`, `supports_encryption: true` and `app_data.push_websocket_channel: true` (`crates/hd-ha/src/mobile_app.rs::register`).
- The answer's `webhook_id` and `secret` go to the keyring (`crates/hd-ha/src/client.rs::save_registration`); `companion.registered = true` goes to the config.

### Webhooks

- `POST /api/webhook/<webhook_id>` without a bearer token; the webhook ID is the credential and is never logged.
- Payload `{"type": …, "encrypted": true, "encrypted_data": base64(nonce ‖ tag ‖ ciphertext)}` with XSalsa20-Poly1305 and the hex-decoded secret as key; responses are also tried with the legacy key (`crates/hd-ha/src/mobile_app.rs::webhook`).
- Types used: `update_registration` (app version and OS, at daemon start) and `fire_event` (`mobile_app_notification_action` with `action` and `tag` when a notification button is clicked).
- HTTP 410 means the device was deleted; the daemon then drops the registration (F-bvn6).

### Notifications

```mermaid
sequenceDiagram
    participant HA as Home Assistant
    participant D as Daemon
    participant N as Notification server
    actor User
    D->>HA: mobile_app/push_notification_channel (webhook_id, support_confirm)
    HA-->>D: event {message, title, data{tag, url, actions}, hass_confirm_id}
    D->>HA: mobile_app/push_notification_confirm (confirm_id)
    D->>D: push::parse: cap lengths, ignore command_*, resolve URLs (http(s) or HA-relative)
    D->>N: Notify (markup escaped, ≤ 3 actions, rate ≤ 10 per 10 s)
    User->>N: click action button
    N-->>D: ActionInvoked
    D->>HA: POST /api/webhook/<id> fire_event mobile_app_notification_action
```

- `message: clear_notification` with a `tag` closes the matching notification; a new notification with the same tag replaces the old one.
- The channel answers `not_found` when the device was deleted in Home Assistant; the daemon drops the registration and shows a hint in the tray.

## What Home Assistant can and cannot make the app do

- It can: change what the tray and windows show (as plain, length-capped text), show notifications, and offer URLs that open only when the user clicks.
- It cannot: run commands, open URLs by itself, change which services the app calls, change the server URL, or read anything from the computer beyond the registration fields above.
