---
id: F-c4mw
title: Desktop sensors
summary: The companion device reports chosen desktop sensors, such as battery level, to Home Assistant.
status: planned
priority: could
milestone: desktop-sensors
depends_on: [F-bvn6]
decisions: [D-jbei]
---

# F-c4mw: Desktop sensors

## Description

Automations could react to the computer's state (for example, on battery or in use), like they do for phones.

## Acceptance criteria

- [ ] AC1: The system shall let the user enable each desktop sensor individually; all shall be off by default.
- [ ] AC2: When a sensor is enabled, the system shall register it through the encrypted webhook (`register_sensor`) and report changes with `update_sensor_states`.
- [ ] AC3: The system shall report a sensor at most once every 60 s unless its value changes in a way that matters (for example charging starts).
- [ ] AC4: The daemon shall stay under 20 MB RSS idle with all sensors enabled.

## Out of scope

- Reporting anything without an explicit opt-in.
- Location.

## Notes

Assumption: first sensors are battery level and charging state; others (active app, idle time) need a privacy review first.

## Evidence

None yet.

## History

- 2026-12-14: Planned (from the known gaps in AGENTS.md).
