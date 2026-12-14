---
id: D-9ls2
title: Offer quick controls as opt-in DBusMenu submenus
status: accepted
date: 2026-12-14
decided_by: agent
supersedes: []
superseded_by: []
related: [D-zmkl, D-7kv5]
---

# D-9ls2: Offer quick controls as opt-in DBusMenu submenus

## Context

Users asked for quick device control from the tray, like a popover with sliders.
SNI gives no reliable icon position, Wayland does not let clients place windows, and GNOME's AppIndicator extension renders only DBusMenu.
DBusMenu supports submenus, check items and radio groups, but no sliders.

## Options

### A popover window near the tray icon

- Pro: sliders and color pickers.
- Con: cannot be positioned on Wayland or GNOME; would need GTK in the daemon (D-xl7h).

### Always show device entries as submenus

- Pro: discoverable.
- Con: changes the existing one-click behaviour (open the window) for everyone.

### Per-entry opt-in submenus with fixed steps (chosen)

- Pro: works on every SNI host; keeps the one-click window for entries that don't opt in.
- Con: values come in steps (brightness 10/25/50/75/100 %, fan speeds, ±1 temperature step).

## Decision

An entity entry with `tray_controls = true` becomes a submenu that starts with "Open controls…", followed by quick controls built in `crates/hd-daemon/src/quick.rs::items`.
The user turns it on per entry in the entry dialog; the default stays off.
Proposed in the implementation plan on 2026-12-14; the user approved the implementation without changing this default.

## Consequences

- Unavailable or disconnected devices fall back to the plain entry that opens the window.
- Radio groups show the current value only when it matches a step.
- Revisit if a portable way to show sliders from the tray appears.
