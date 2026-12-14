---
id: F-yde4
title: Sensor values in the tray menu
summary: The tray menu shows live values of chosen sensors and binary sensors.
status: done
priority: must
milestone: v0-1
depends_on: [F-eed1, F-70wn]
decisions: [D-ykih]
---

# F-yde4: Sensor values in the tray menu

## Description

Users glance at values such as the outside temperature or whether a door is open without opening Home Assistant.

## Acceptance criteria

- [x] AC1: The system shall show a sensor entry as `<name>: <value> <unit>`, with the `display_precision` from the entity registry when it is available.
- [x] AC2: The system shall word binary sensors by device class, for example `Open`/`Closed` for doors and `Detected`/`Clear` for motion.
- [x] AC3: While the daemon is disconnected, the system shall show `…` as the value; for an unavailable entity it shall show `—`.
- [x] AC4: When a value changes in Home Assistant, the system shall update the menu from the `subscribe_entities` stream, without polling.
- [x] AC5: The system shall use the UI language's decimal separator (a comma for German).

## Out of scope

- Charts or history.
- Clickable sensor entries.

## Evidence

- AC1: `crates/hd-ha/src/format.rs::sensor_value`, `crates/hd-daemon/src/app.rs::load_precision`, `crates/hd-ha/src/format.rs::sensors`.
- AC2: `crates/hd-ha/src/format.rs::binary_sensor_value`, `crates/hd-ha/src/format.rs::sensors`.
- AC3: `crates/hd-daemon/src/app.rs::menu_lines`, `crates/hd-ha/src/format.rs::sensors` (unavailable case).
- AC4: `crates/hd-daemon/src/app.rs::connection_task`, `crates/hd-ha/src/entities.rs::EntityCache::apply`, `crates/hd-ha/src/entities.rs::add_change_remove`, `crates/hd-ha/tests/live_ha.rs::live`.
- AC5: `crates/hd-ha/src/format.rs::number`, `crates/hd-ha/src/format.rs::sensors`.

## History

- 2026-11-01: Implemented (initial commit); documented 2026-12-14.
