---
id: F-36h9
title: Fan control window
summary: A fan entry opens a window with power, speed, preset and oscillation controls.
status: done
priority: must
milestone: device-controls
depends_on: [F-fnd7]
decisions: [D-7kv5]
---

# F-36h9: Fan control window

## Description

Fans were the most requested device type after lights; users want to change speed without opening Home Assistant.

## Acceptance criteria

- [x] AC1: The system shall offer `fan` entities in the device picker.
- [x] AC2: When the fan supports SET_SPEED, the system shall show a speed slider in the fan's own steps (`percentage_step`), labelled in percent and sent with `fan.set_percentage`.
- [x] AC3: When the fan supports PRESET_MODE, the system shall show a preset dropdown with the fan's `preset_modes`; otherwise it shall show none, even if presets are listed.
- [x] AC4: When the fan supports OSCILLATE, the system shall show an oscillation switch.
- [x] AC5: While the fan is off, the system shall make speed, preset and oscillation insensitive.
- [x] AC6: If a command's value is outside what the fan reports (speed over 100, unknown preset, missing feature), then the system shall not send it.

## Out of scope

- Fan direction (F-6y53).

## Evidence

- AC1: `crates/hd-core/src/control.rs::CONTROL_DOMAINS`, `crates/hd-ui/src/picker.rs::PickerKind`.
- AC2: `crates/hd-ui/src/entity/fan.rs::Fan`, `crates/hd-ui/src/entity/fan.rs::speed_steps`, `crates/hd-ha/tests/live_ha.rs::live` (fan step).
- AC3: `crates/hd-core/src/control.rs::FanCaps`, `crates/hd-core/src/control.rs::fans`.
- AC4: `crates/hd-ui/src/entity/fan.rs::Fan`, `crates/hd-core/src/control.rs::fans`.
- AC5: `crates/hd-ui/src/entity/fan.rs::Fan`. Manual check (Broadway smoke test, 2026-12-14).
- AC6: `crates/hd-core/src/control.rs::service_call`, `crates/hd-core/src/control.rs::fans`.

## History

- 2026-12-14: Implemented.
