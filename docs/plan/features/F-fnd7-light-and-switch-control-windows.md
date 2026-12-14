---
id: F-fnd7
title: Light and switch control windows
summary: Clicking a light or switch entry opens a window with live power, brightness, color temperature and color controls.
status: done
priority: must
milestone: v0-1
depends_on: [F-eed1, F-70wn]
decisions: [D-xl7h, D-1gli, D-7kv5]
---

# F-fnd7: Light and switch control windows

## Description

Lights need more than on/off; a small window gives sliders and a color picker while the tray stays light.

## Acceptance criteria

- [x] AC1: When the user clicks a light or switch entry, the daemon shall start `hassdash4linux-ui --entity <id>` and the window shall show a power switch with the live state.
- [x] AC2: The system shall show the brightness, color temperature and color rows only when the light's `supported_color_modes` allow them, with the color temperature range from `min_color_temp_kelvin`/`max_color_temp_kelvin`.
- [x] AC3: While the user drags a slider, the system shall send at most one call every 150 ms, and shall ignore state updates for that control for 1.5 s.
- [x] AC4: If the UI is asked to open an entity that is not a configured device entry, then the system shall refuse and show the main window instead.
- [x] AC5: While the entity is unavailable, the system shall show a banner and make the controls insensitive.

## Out of scope

- Groups of lights, effects, transitions.

## Evidence

- AC1: `crates/hd-daemon/src/app.rs::activate`, `crates/hd-ui/src/entity/mod.rs::open`. Manual check (Broadway smoke test, 2026-12-14).
- AC2: `crates/hd-ui/src/entity/light.rs::Light`, `crates/hd-core/src/control.rs::LightCaps`, `crates/hd-core/src/control.rs::lights`.
- AC3: `crates/hd-ui/src/entity/mod.rs::Device::change`, `crates/hd-ui/src/entity/mod.rs::Device::recently_changed`. No test yet.
- AC4: `crates/hd-ui/src/ui.rs::handle_args`. No test yet.
- AC5: `crates/hd-ui/src/entity/mod.rs::Device::show`. No test yet.

## History

- 2026-11-01: Implemented (initial commit); documented 2026-12-14.
- 2026-12-14: Window code moved to `crates/hd-ui/src/entity/` with the device controls (F-36h9, F-u54q).
