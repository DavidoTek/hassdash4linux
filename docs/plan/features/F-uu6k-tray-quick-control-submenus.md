---
id: F-uu6k
title: Tray quick-control submenus
summary: Device entries can show a submenu with quick controls instead of opening the window.
status: done
priority: should
milestone: device-controls
depends_on: [F-fnd7, F-36h9, F-u54q]
decisions: [D-9ls2, D-7kv5]
---

# F-uu6k: Tray quick-control submenus

## Description

For the most common changes (on/off, a brightness or speed step, a mode) one menu click is faster than a window.

## Acceptance criteria

- [x] AC1: The system shall offer a "Controls in the tray menu" switch for device entries and store it as `tray_controls = true`; other entry kinds shall reject the field.
- [x] AC2: While `tray_controls` is on and the device is available and connected, the system shall show the entry as a submenu that starts with "Open controls…".
- [x] AC3: For lights, the submenu shall offer power, brightness steps 10/25/50/75/100 %, and a Color submenu with warm/neutral/cool white and 8 color presets as far as the light supports them.
- [x] AC4: For fans, it shall offer power, the fan's speed steps (or 25/50/75/100 %), presets and oscillation as supported; for switches, power.
- [x] AC5: For climate devices, it shall show current and target temperature, Warmer/Cooler items one step away within the limits, and the HVAC modes as a radio group.
- [x] AC6: When the user clicks a quick control, the daemon shall check the entry and the command against the entity's current attributes again before calling a service.
- [x] AC7: While the device is unavailable or the daemon is disconnected, the system shall show the plain entry that opens the window.

## Out of scope

- Sliders or popovers (D-9ls2).

## Evidence

- AC1: `crates/hd-core/src/entry.rs::Entry::has_tray_controls`, `crates/hd-ui/src/entries.rs::edit`, `crates/hd-core/src/entry.rs::domains_per_kind`.
- AC2: `crates/hd-daemon/src/app.rs::menu_lines`, `crates/hd-daemon/src/tray.rs::device_submenu_sends_commands`.
- AC3: `crates/hd-daemon/src/quick.rs::items`, `crates/hd-daemon/src/quick.rs::menus_only_offer_allowed_commands`.
- AC4: `crates/hd-daemon/src/quick.rs::fan_steps_follow_the_device`, `crates/hd-daemon/src/quick.rs::menus_only_offer_allowed_commands`.
- AC5: `crates/hd-daemon/src/quick.rs::items`, `crates/hd-daemon/src/quick.rs::menus_only_offer_allowed_commands`.
- AC6: `crates/hd-daemon/src/app.rs::quick`, `crates/hd-daemon/src/tray.rs::device_submenu_sends_commands`. Manual check over D-Bus against the test instance (2026-12-14).
- AC7: `crates/hd-daemon/src/app.rs::menu_lines`. No test yet.

## History

- 2026-12-14: Implemented.
