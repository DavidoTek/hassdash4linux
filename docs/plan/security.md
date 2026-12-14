# Security

## Profile

hassdash4linux is a single-user desktop client: a permanently running tray daemon and an on-demand UI, both talking outbound to one Home Assistant instance over the LAN or the internet.
It holds a credential that can control the user's home (lights, heating, scripts, automations) and receives content from Home Assistant, which in turn comes from integrations, automations and other users of that instance.
Threat model (D-k11c): everything Home Assistant and the network send is untrusted; the local desktop session (the user's other processes, the keyring) is trusted, with small local surfaces kept as defence in depth.
Rigor: moderate to high for the network boundary and for anything that leads to a service call or code execution; low for local attackers.

## Assets

### Control of the home

Integrity: the app must only call the services the user configured, with values the device reports as valid.
A wrong call can unlock nothing (no lock support) but can switch heating, lights or run scripts.

### Home Assistant credentials

The OAuth refresh token or long-lived access token (confidentiality): with it, an attacker can do everything the Home Assistant user can, remotely.

### Integrity of the desktop

Nothing Home Assistant sends may run code, open URLs or change files on the computer.

### Privacy of the device

The registration tells Home Assistant the device name, manufacturer, model and OS version; nothing else about the computer is sent.

### Webhook ID and secret

Confidentiality: the webhook ID lets anyone fire events and update the registration of the companion device without a token; the secret protects payloads.

## Trust boundaries and entry points

- Home Assistant REST responses: `/auth/*`, `/api/mobile_app/registrations`, `/api/webhook/<id>` (`crates/hd-ha/src/http.rs::Http`).
- Home Assistant WebSocket messages: command results, `subscribe_entities` events, push notifications (`crates/hd-ha/src/ws.rs::Session`).
- Entity attributes and names inside those messages, shown in the tray, windows and notifications, and used to build service calls.
- The network path to the server (TLS).
- The OAuth loopback listener on `127.0.0.1:<random port>` during a login (`crates/hd-ha/src/auth.rs::wait_for_code`).
- The configuration file `~/.config/hassdash4linux/config.toml` (local, trusted, but validated on every load).
- The session D-Bus: the daemon's three methods and DBusMenu events from the tray host (local, trusted).
- Command-line arguments of `hassdash4linux-ui` (`--entity <id>`; local, validated against the config).

## Threats and mitigations

### Code execution through notifications

- Risk: anyone who can call `notify.mobile_app_<device>` (any automation author or integration) runs commands on the desktop.
- Mitigation: commands are ignored and nothing is ever executed (D-acj0, `crates/hd-daemon/src/push.rs::parse`); URLs open only on click via `xdg-open` with the URL as a single argument (`crates/hd-daemon/src/notify.rs::open_url`).

### Credential leak through an edited or synced config

- Risk: tokens in a plain-text file end up in backups or dotfile repositories; changing the URL sends the token to another host.
- Mitigation: secrets only in the keyring, looked up by server URL (D-ulz6, `crates/hd-core/src/secrets.rs::SecretStore`); the config is written with mode 0600 (`crates/hd-core/src/config.rs::Config::save_to`).

### Credential theft on the network

- Risk: a man in the middle on the LAN or the internet captures the token.
- Mitigation: TLS with system roots or one explicitly pinned certificate, no "ignore errors" option (D-y8sf, `crates/hd-ha/src/tls.rs::build`); redirects disabled so credentials never follow a redirect (`crates/hd-ha/src/http.rs::Http`); `http://` only for local hosts (`crates/hd-core/src/server.rs::validate`).

### Denial of service by Home Assistant content

- Risk: huge messages, endless notifications or malformed data exhaust memory or bury the desktop.
- Mitigation: WebSocket messages capped at 32 MiB and REST bodies at 8 MiB, subscription buffers at 512 events, notification text capped (256/4096 characters, 3 actions), at most 10 notifications per 10 s (`crates/hd-daemon/src/notify.rs::Notifier::allow`), state strings capped (`crates/hd-ha/src/entities.rs::EntityState::from_full`).

### Local control over D-Bus

- Risk (outside the threat model, mitigated anyway): another session process controls the home through the daemon.
- Mitigation: the D-Bus API has three methods without arguments and none of them calls Home Assistant (D-33wz, `crates/hd-core/src/ipc.rs::Daemon`).

### Login callback hijacking

- Risk: another page or local process sends a forged callback to the loopback listener, or an intercepted code is replayed.
- Mitigation: listener bound to `127.0.0.1` only, random port, 32-character `state` compared in constant time, PKCE S256, 300 s limit (D-uelk, `crates/hd-ha/src/auth.rs::oauth_login`, tested by `crates/hd-ha/src/auth.rs::loopback_callback`).

### Markup or link injection in the UI

- Risk: entity names, states or notification text containing Pango or HTML markup render as links or hide content.
- Mitigation: plain text everywhere: `use_markup(false)` on GTK rows and toasts, markup escaped in notification bodies and the SNI tooltip (`crates/hd-daemon/src/push.rs::escape_markup`), `_` escaped in DBusMenu labels (`crates/hd-daemon/src/tray.rs::escape`), lengths capped (`crates/hd-core/src/lib.rs::truncate_chars`).

### Over-privileged token

- Risk: a stolen token from an admin account controls the whole instance, including its configuration.
- Mitigation: everything works with a non-admin user and the README tells users to create one (D-s9kx); disconnect revokes the refresh token (`crates/hd-ha/src/auth.rs::revoke`).

### Service calls the user did not configure

- Risk: a tampered config, a UI bug or crafted entity attributes make a click call another service or send out-of-range values.
- Mitigation: the config holds no service names and rejects unknown fields (D-54ub, `crates/hd-core/src/entry.rs::action_service`); device commands are typed and checked against the entity's attributes (D-7kv5, `crates/hd-core/src/control.rs::service_call`); a click on a stale menu is ignored (`crates/hd-daemon/src/app.rs::current_entry`); `--entity` opens only configured device entries (`crates/hd-ui/src/ui.rs::handle_args`).

### Vulnerable or malicious dependencies

- Risk: a compromised or vulnerable crate in a credential-handling app.
- Mitigation: `Cargo.lock` committed, `cargo deny check` for advisories, licenses and sources (`deny.toml`), `#![forbid(unsafe_code)]` in every crate, few dependencies; CI runs `cargo deny check` on every pull request and push to `main` (F-jsr5, D-091c).

### Webhook credential leak

- Risk: the webhook ID in a log or crash report lets others fire events as this device.
- Mitigation: webhook ID and secret only in the keyring, never logged, payloads encrypted (D-jbei, `crates/hd-ha/src/mobile_app.rs::webhook`).

## Mandatory controls

- Service calls come only from `crates/hd-core/src/entry.rs::action_service` and `crates/hd-core/src/control.rs::service_call`; the config never contains service names, and `Entry` and `Config` use `deny_unknown_fields`.
- Notifications never run commands; `command_*` and other special messages are ignored.
- Home Assistant content is untrusted plain text: no markup in GTK (`use_markup(false)`), escape `_` in DBusMenu labels, escape markup in notification bodies and the tooltip, cap lengths, open URLs only on click and only `http(s)` or Home Assistant-relative paths.
- TLS uses system roots or an explicit SHA-256 pin chosen by the user; never add an "ignore certificate errors" option; HTTP redirects stay disabled; plain `http://` only for local hosts.
- Secrets live only in the keyring, wrapped in `Zeroizing`; never log tokens, the webhook ID or URLs that contain it; keep the server URL in the lookup attributes.
- The D-Bus API stays `ReloadConfig`, `ShowSettings` and `Quit`, without arguments.
- Only APIs that work for non-admin users; the live test runs as a non-admin user.
- `#![forbid(unsafe_code)]` in every crate.
- Randomness for tokens, PKCE and device IDs comes from `crates/hd-core/src/rand.rs` (OS CSPRNG via `ring`); cryptography only through the libraries in [tech-stack.md](tech-stack.md).
- The lockfile is committed and `cargo deny check` passes.

## Changes that need human review

Changes to authentication, authorization, cryptography, secret handling, personal data processing, or this threat model need a human's approval before merging.
This includes any new service, `Command` variant or entity domain in the allowlists, any new D-Bus method, and any change to how notification content or URLs are handled.
