---
id: F-7flf
title: Install packages
summary: Users install hassdash4linux as an AppImage, a Flatpak or through the Nix flake.
status: done
priority: must
milestone: v0-1
depends_on: []
decisions: [D-k6sz]
---

# F-7flf: Install packages

## Description

The app must reach users on mutable, immutable and Nix-based distributions.

## Acceptance criteria

- [x] AC1: `nix build` shall produce both binaries, with only the UI wrapped by `wrapGApp`.
- [x] AC2: The flake shall provide `nixosModules.default` and `homeManagerModules.default` with `programs.hassdash4linux.{enable,package,autostart}`.
- [x] AC3: `nix build .#appimage` shall produce an AppImage of about 80 MB or less that runs without host GTK, setting `GSK_RENDERER=cairo` for the UI.
- [x] AC4: The Flatpak manifest shall build on the GNOME 51 runtime from vendored cargo sources.

## Out of scope

- Distribution packages (rpm, deb).
- Publishing to Flathub (F-d5p4).

## Evidence

- AC1: `nix/package.nix`, `flake.nix`.
- AC2: `nix/module.nix`, `nix/hm-module.nix`, `flake.nix` (NixOS VM test in `nix flake check`).
- AC3: `nix/appimage.nix`, `crates/hd-daemon/src/app.rs::spawn_ui`. Manual check on x86_64 GNOME.
- AC4: `build-aux/flatpak/net.davidotek.hassdash4linux.yml`, `build-aux/flatpak/gen-cargo-sources.py`. Manual check on x86_64 GNOME.

## History

- 2026-11-01: Implemented (initial commit); documented 2026-12-14.
