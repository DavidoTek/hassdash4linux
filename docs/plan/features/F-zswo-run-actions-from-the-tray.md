---
id: F-zswo
title: Run actions from the tray
summary: One click in the tray menu triggers an automation, scene, script or button.
status: done
priority: must
milestone: v0-1
depends_on: [F-eed1, F-70wn]
decisions: [D-54ub, D-zmkl]
---

# F-zswo: Run actions from the tray

## Description

The core use: frequent Home Assistant actions are one click away from any application, without opening a browser.

## Acceptance criteria

- [x] AC1: When the user clicks an automation entry, the system shall call `automation.trigger` with `skip_condition: true`, or `false` if the entry sets `skip_condition = false`.
- [x] AC2: When the user clicks a scene, script, button or input_button entry, the system shall call `scene.turn_on`, `script.turn_on`, `button.press` or `input_button.press` respectively, and no other service.
- [x] AC3: While an automation is disabled or an entity is unavailable or the daemon is disconnected, the system shall show its entry as disabled.
- [x] AC4: If a call fails and "notify on failure" is on, then the system shall show a desktop notification `Could not run <name>` with the error.
- [x] AC5: If the clicked menu is older than the configuration and the entry at that position changed, then the system shall ignore the click.
- [x] AC6: The system shall show labels literally in the menu, escaping `_` so DBusMenu does not treat it as a mnemonic.

## Out of scope

- Arbitrary service calls configured by the user (D-54ub).
- Keyboard shortcuts.

## Evidence

- AC1: `crates/hd-core/src/entry.rs::action_service`, `crates/hd-core/src/entry.rs::services`.
- AC2: `crates/hd-core/src/entry.rs::action_service`, `crates/hd-core/src/entry.rs::services`, `crates/hd-core/src/config.rs::rejects_bad_input`.
- AC3: `crates/hd-daemon/src/app.rs::menu_lines`. No test yet.
- AC4: `crates/hd-daemon/src/app.rs::call_service`, `crates/hd-daemon/src/app.rs::handle_control`. No test yet.
- AC5: `crates/hd-daemon/src/app.rs::current_entry`. No test yet.
- AC6: `crates/hd-daemon/src/tray.rs::escape`, `crates/hd-daemon/src/tray.rs::escapes_underscores`.

## History

- 2026-11-01: Implemented (initial commit); documented 2026-12-14.
