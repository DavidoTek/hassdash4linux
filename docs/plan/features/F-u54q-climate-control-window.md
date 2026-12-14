---
id: F-u54q
title: Climate control window
summary: A climate entry opens a window with the current temperature, HVAC mode and target temperature or range.
status: done
priority: must
milestone: device-controls
depends_on: [F-fnd7]
decisions: [D-7kv5]
---

# F-u54q: Climate control window

## Description

Thermostats are a daily control; the window lets users change mode and target from the desktop.

## Acceptance criteria

- [x] AC1: The system shall offer `climate` entities in the device picker.
- [x] AC2: The system shall show the current temperature and the translated `hvac_action` when the entity reports them.
- [x] AC3: The system shall offer the HVAC modes the entity lists that are known to Home Assistant (`off`, `heat`, `cool`, `heat_cool`, `auto`, `dry`, `fan_only`), translated, and call `climate.set_hvac_mode`.
- [x] AC4: While the entity reports `temperature`, the system shall show one target spin row; while it reports `target_temp_low` and `target_temp_high`, it shall show a low/high pair instead, keeping low ≤ high.
- [x] AC5: The system shall limit targets to `min_temp`..`max_temp`, step by `target_temp_step` (else 0.5, or 1 for °F), and show the instance's temperature unit from `get_config`.
- [x] AC6: When the user changes a target, the system shall send `climate.set_temperature` once the value has been still for 700 ms.
- [x] AC7: When the user closes the window with a change still pending, the system shall send it and keep the process alive until the call finishes.

## Out of scope

- Climate fan, preset and swing modes (F-6y53).
- Humidity targets.

## Evidence

- AC1: `crates/hd-core/src/control.rs::CONTROL_DOMAINS`, `crates/hd-ui/src/picker.rs::PickerKind`.
- AC2: `crates/hd-ui/src/entity/climate.rs::Climate`, `crates/hd-ha/src/format.rs::hvac_action_label`. Manual check (Broadway smoke test, 2026-12-14).
- AC3: `crates/hd-core/src/control.rs::ClimateCaps`, `crates/hd-core/src/control.rs::climate`, `crates/hd-ha/tests/live_ha.rs::live` (climate step).
- AC4: `crates/hd-ui/src/entity/climate.rs::connect_range`, `crates/hd-ha/tests/live_ha.rs::live` (range step).
- AC5: `crates/hd-core/src/control.rs::ClimateCaps::snap`, `crates/hd-core/src/control.rs::ClimateCaps::ui_step`, `crates/hd-ha/src/ws.rs::Session::temperature_unit`, `crates/hd-core/src/control.rs::climate`.
- AC6: `crates/hd-ui/src/entity/mod.rs::Device::change_later`. No test yet.
- AC7: `crates/hd-ui/src/entity/mod.rs::Device::flush`, `crates/hd-ui/src/entity/mod.rs::Device::call`. No test yet.

## History

- 2026-12-14: Implemented.
