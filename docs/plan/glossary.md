# Glossary

Domain terms in alphabetical order.
Use exactly these terms in code, UI, and docs; `Avoid:` lists synonyms not to use.

### Action entry

An entry of kind `action` that runs an automation, scene, script, button or input_button when clicked (F-zswo).
Avoid: shortcut, command.

### Allowlist

The code that decides which Home Assistant service may be called: `action_service` for action entries and `control::service_call` for device controls (D-54ub, D-7kv5).
Avoid: whitelist, permission list.

### Capabilities

What an entity reports it can do, read from its attributes (`supported_features`, `supported_color_modes`, `preset_modes`, `hvac_modes`, temperature limits) into `LightCaps`, `FanCaps` or `ClimateCaps`.

### Command

A typed device change (`hd_core::control::Command`), such as `FanSpeed(67)` or `HvacMode("heat")`, before it becomes a service call.
Avoid: action (that word means an action entry or a notification button).

### Companion device

The `mobile_app` registration of this installation in Home Assistant, which provides `notify.mobile_app_<device>` and the webhook (F-bvn6).
Avoid: mobile app, integration.

### Daemon

The always-running tray process `hassdash4linux` (crate `hd-daemon`), without GTK.
Avoid: service, backend, tray app.

### Device entry

An entry of kind `entity` for a light, switch, fan or climate entity; clicking it opens its device window or, with tray controls, a submenu.
In code and config the kind is called `entity` (`EntryKind::Entity`).
Avoid: control entry.

### Device window

The window `hassdash4linux-ui --entity <id>` opens for one device entry (F-fnd7, F-36h9, F-u54q).
Avoid: entity dialog, popup.

### Entry

One line of the tray menu as configured by the user: an action entry, device entry, sensor entry or separator (`hd_core::entry::Entry`).
Avoid: item (that word means a DBusMenu item), widget.

### Live test

The ignored integration test `crates/hd-ha/tests/live_ha.rs` that runs against a throwaway Home Assistant as a non-admin user.

### Pin

The SHA-256 fingerprint (`sha256:<hex>`) of a server certificate the user trusted explicitly, stored as `connection.tls_pin` (D-y8sf).
Avoid: exception, ignore.

### Push channel

The WebSocket subscription `mobile_app/push_notification_channel` that delivers notifications to the daemon (D-jbei).

### Quick controls

The items of a device entry's tray submenu (power, steps, colors, modes), enabled per entry with `tray_controls = true` (F-uu6k).
Avoid: popover, mini controls.

### Sensor entry

An entry of kind `sensor` that shows a sensor or binary sensor value as a disabled menu line (F-yde4).

### Session

The authenticated WebSocket connection to Home Assistant (`hd_ha::Session`); each process has at most one.
Avoid: connection (when the WebSocket is meant), login.

### Tray host

The desktop component that displays StatusNotifierItems: GNOME's AppIndicator extension, KDE Plasma's system tray, or similar.
Avoid: systray, panel.

### UI process

The on-demand GTK process `hassdash4linux-ui` (crate `hd-ui`) that shows the main window and device windows.
Avoid: frontend, settings app.

### Webhook

The `mobile_app` endpoint `/api/webhook/<webhook_id>` the companion device uses for encrypted calls; the webhook ID is a credential.
