---
id: F-2f9r
title: Start on login
summary: The tray starts automatically when the user logs in, with the right mechanism for each install type.
status: done
priority: should
milestone: v0-1
depends_on: []
decisions: [D-k6sz]
---

# F-2f9r: Start on login

## Description

A tray app is only useful if it is always there.

## Acceptance criteria

- [x] AC1: When the user enables Start on login in a Flatpak, the system shall request autostart through the Background portal and remember the state in `preferences.flatpak_autostart`.
- [x] AC2: When the user enables it in an AppImage, the system shall write `~/.config/autostart/net.davidotek.hassdash4linux.desktop` pointing to `$APPIMAGE`, and shall repair the path at startup when the AppImage moved.
- [x] AC3: While the Nix module's systemd user unit is installed, the system shall show the switch read-only with the unit's state.
- [x] AC4: For any other install, the system shall write a desktop file with `Exec=hassdash4linux`, quoting arguments per the desktop entry spec.

## Out of scope

- Starting before login or as a system service.

## Evidence

- AC1: `crates/hd-core/src/autostart.rs::request_background`, `crates/hd-core/src/autostart.rs::set_enabled`. No test yet.
- AC2: `crates/hd-core/src/autostart.rs::refresh_appimage_entry`, `crates/hd-core/src/autostart.rs::exec_for_appimage`, `crates/hd-core/src/autostart.rs::exec_quoting`.
- AC3: `crates/hd-core/src/autostart.rs::method`, `crates/hd-core/src/autostart.rs::unit_file_state`. Covered by the NixOS VM test in `flake.nix`.
- AC4: `crates/hd-core/src/autostart.rs::desktop_file_content`, `crates/hd-core/src/autostart.rs::desktop_content`.

## History

- 2026-11-01: Implemented (initial commit); documented 2026-12-14.
