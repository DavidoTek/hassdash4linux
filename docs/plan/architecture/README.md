# Architecture

## Overview

hassdash4linux is two native processes built from one Rust workspace (D-s1pr).
A GTK-free tray daemon runs for the whole session and holds one WebSocket session to Home Assistant; a GTK4/libadwaita UI process is started on demand for settings and device windows and exits with its last window (D-xl7h).
Shared policy (configuration, entry model, service allowlist, secrets, URL rules) lives in a library crate that both binaries use, so both apply the same rules.
How the app talks to Home Assistant is described in [home-assistant.md](home-assistant.md).
How it is built and packaged is in [packaging.md](packaging.md).

## Context

```mermaid
flowchart LR
    user([Desktop user])
    subgraph desktop[Linux desktop session]
        host[Tray host<br/>GNOME AppIndicator / KDE Plasma]
        notif[Notification server]
        keyring[(Secret Service<br/>keyring)]
        cfg[(config.toml)]
        daemon[hassdash4linux<br/>tray daemon]
        ui[hassdash4linux-ui<br/>windows]
        browser[Web browser]
    end
    ha[(Home Assistant)]
    user --> host
    user --> ui
    host <-- SNI / DBusMenu --> daemon
    daemon -- notifications --> notif
    daemon -- ReloadConfig / spawn --> ui
    ui -- ReloadConfig --> daemon
    daemon & ui --> keyring
    ui -- writes --> cfg
    daemon -- reads --> cfg
    daemon <-- WebSocket + REST/TLS --> ha
    ui <-- WebSocket + REST/TLS --> ha
    browser -- OAuth login --> ha
    browser -- loopback callback --> ui
```

## Components

### hd-core

- Responsibility: shared rules that both binaries must apply identically.
- Location: `crates/hd-core/`
- Depends on: nothing in the workspace.
- Exposes: `config::Config` (load, validate, atomic save), `entry::Entry` and `entry::action_service`, `control::service_call` with `Command` and the capability structs, `secrets::SecretStore`, `server::normalize`/`validate`/`is_local_host`, `autostart`, `ipc` (D-Bus names and proxy), `i18n::tr`/`trf`, `rand`.

### hd-daemon

- Responsibility: the always-running tray process.
- Location: `crates/hd-daemon/`
- Depends on: hd-core, hd-ha; never GTK or glib.
- Exposes: the binary `hassdash4linux`; the D-Bus service `net.davidotek.hassdash4linux.Daemon` with `ReloadConfig`, `ShowSettings`, `Quit` (D-33wz); the SNI tray item.
- Internals: `app.rs` is a single-threaded event loop (`App::run`) over control messages, session events and timers; `connection_task` keeps the session alive; `tray.rs` turns `MenuLine`s into ksni menu items; `quick.rs` builds device submenus; `notify.rs` and `push.rs` handle notifications; `dbus.rs` owns the bus name and watches logind.

### hd-ha

- Responsibility: talking to Home Assistant.
- Location: `crates/hd-ha/`
- Depends on: hd-core.
- Exposes: `Connector` (credentials, token refresh, `connect`), `Session`/`Subscription` (WebSocket actor), `auth` (OAuth login, refresh, revoke, `check_server`), `http::Http` (REST without redirects), `tls` (roots and pin), `mobile_app` (registration, encrypted webhooks), `EntityCache`/`EntityState`, `format` (plain-text state strings), `HaError`.
- Details: [home-assistant.md](home-assistant.md).

### hd-ui

- Responsibility: every window.
- Location: `crates/hd-ui/`
- Depends on: hd-core, hd-ha, GTK4, libadwaita.
- Exposes: the binary `hassdash4linux-ui` with `--settings [--no-tray-host]` and `--entity <entity_id>`.
  GtkApplication uniqueness forwards a second invocation to the running instance, which exits when its last window closes.
- Internals: `window.rs` (main window and navigation), `connect.rs` (login), `entries.rs` and `picker.rs` (entry list), `prefs.rs` (preferences, registration, disconnect), `entity/` (device windows: `mod.rs` shell, throttling and calls; `light.rs`, `fan.rs`, `climate.rs`), `rt.rs` (tokio bridge), `ui.rs` (shared state, `HaLink`).

## Folder structure

```text
.
├── crates/
│   ├── hd-core/       # shared model and policy (config, allowlists, secrets, URLs, i18n)
│   ├── hd-ha/         # Home Assistant client; tests/live_ha.rs is the live test
│   ├── hd-daemon/     # tray daemon binary (no GTK)
│   └── hd-ui/         # GTK windows binary; src/entity/ holds the device windows
├── data/              # desktop file, metainfo, icons (SVG sources + rendered PNGs)
├── po/                # translations, compiled into the binary by hd-core/build.rs
├── nix/               # package, AppImage, NixOS and home-manager modules
├── build-aux/flatpak/ # Flatpak manifest and cargo source generator
├── testing/           # throwaway Home Assistant for the live test
└── docs/plan/         # this plan
```

## Dependency rules

1. `hd-daemon` shall not depend on GTK or glib; `cargo tree -p hd-daemon | grep -i gtk` prints nothing.
1. `hd-core` shall not depend on any other workspace crate, and `hd-ha` only on `hd-core`.
1. Only `hd_core::entry::action_service` and `hd_core::control::service_call` decide which Home Assistant service is called (D-54ub, D-7kv5); no other code builds `call_service` arguments from scratch.
1. Only `hd-ha` opens network connections to Home Assistant.
1. Only `hd-ui` writes `config.toml`; `hd-daemon` only reads it (D-mh3o).
1. GTK code shall not call `hd-ha` directly; it awaits `crates/hd-ui/src/rt.rs::on_tokio` from `glib::spawn_future_local`.
1. Every crate keeps `#![forbid(unsafe_code)]`.

## Key flows

### Click on a tray entry

```mermaid
sequenceDiagram
    actor User
    participant Host as Tray host
    participant D as Daemon (App)
    participant Core as hd-core allowlist
    participant HA as Home Assistant
    User->>Host: click entry
    Host->>D: DBusMenu Event(id, clicked)
    D->>D: Control::Activate / Quick {index, entry, command}
    D->>D: current_entry: entry at index unchanged?
    alt action entry
        D->>Core: action_service(entry)
    else quick control
        D->>Core: service_call(entity_id, command, current attributes)
    end
    Core-->>D: ServiceCall or None (refused)
    D->>HA: call_service over the WebSocket session
    HA-->>D: result, then state change via subscribe_entities
    D->>Host: menu update (ksni)
```

A plain device entry instead starts `hassdash4linux-ui --entity <id>`, which checks that the entity is a configured device entry before opening a window.

### Settings change

```mermaid
sequenceDiagram
    actor User
    participant UI as hassdash4linux-ui
    participant FS as config.toml
    participant D as Daemon
    participant HA as Home Assistant
    User->>UI: edit entries / preferences
    UI->>UI: Config::validate
    UI->>FS: write temp file (0600), rename
    UI->>D: ReloadConfig()
    D->>FS: Config::load (validates again)
    D->>HA: reconnect, subscribe_entities for the new entity list
```

The login and notification flows are in [home-assistant.md](home-assistant.md).

## Cross-cutting concerns

- Configuration: `~/.config/hassdash4linux/config.toml` (`XDG_CONFIG_HOME` respected), schema version 1, `deny_unknown_fields`, at most 100 entries (D-mh3o).
- Secrets: keyring only, keyed by application, server URL and kind, `Zeroizing` in memory (D-ulz6).
- Errors: `hd_ha::HaError` with a translated `Display` is what users see; `is_transient` decides between retrying and showing an action to the user.
- Logging: `tracing` to stderr, `RUST_LOG` filters; never tokens, webhook IDs or URLs that contain them.
- Concurrency: the daemon is one tokio task loop plus spawned tasks that report back over channels; the UI runs GTK on the main thread and tokio on a background runtime.
- Resources: the daemon wakes only for WebSocket messages and the 30 s ping; idle target below 20 MB RSS.
- Text from Home Assistant: plain text only, lengths capped, `_` escaped in DBusMenu, markup escaped in notifications and the tooltip, `use_markup(false)` on GTK rows and toasts.
- Translations: every user-visible string through `tr`/`trf` (D-x8su).

## Shared code and helpers

- Rules that both binaries must agree on go to `hd-core`; Home Assistant protocol code goes to `hd-ha`; formatting of states for display goes to `crates/hd-ha/src/format.rs`.
- Extract a helper when the second component needs the same logic, not before.
- `hd-core` must not grow GUI, tray or network code; `format.rs` returns plain strings only.
