---
id: D-zmkl
title: Use ksni for the tray icon and menu
status: accepted
date: 2026-11-01
decided_by: agent
supersedes: []
superseded_by: []
related: [D-xl7h, D-9ls2]
---

# D-zmkl: Use ksni for the tray icon and menu

## Context

Inferred from the existing code (first commit, 2026-11-01).
Linux desktops show tray icons through the StatusNotifierItem (SNI) D-Bus protocol with a DBusMenu menu; GNOME needs the AppIndicator extension for it.
The daemon must not load GTK (D-xl7h), which rules out libappindicator and GtkStatusIcon.

## Options

### libayatana-appindicator

- Pro: widely used.
- Con: needs GTK in the process.

### ksni, a pure-Rust SNI and DBusMenu implementation (chosen)

- Pro: no GTK; runs on the same tokio runtime and zbus connection model as the rest of the daemon; supports submenus, check and radio items.
- Con: smaller project; behaviour across tray hosts must be tested by hand.

## Decision

Use ksni 0.3 with the tokio backend.
Tray icons are embedded PNG pixmaps rather than theme icon names, because AppImage and Flatpak cannot rely on the host icon theme.

## Consequences

- The menu is rebuilt from daemon state on every change; ksni sends the diff to the host.
- Inside Flatpak the item registers under its unique bus name (`disable_dbus_name`), because the D-Bus proxy cannot allow `org.kde.StatusNotifierItem-<pid>` names.
- Tray hosts differ (GNOME AppIndicator, KDE Plasma); menus need a manual check on each.
