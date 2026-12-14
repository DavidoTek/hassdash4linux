# Product

## Summary

hassdash4linux puts Home Assistant into the Linux system tray.
It runs actions with one click, shows live sensor values, controls lights, switches, fans and thermostats, and shows Home Assistant notifications on the desktop.
It is built for Home Assistant users on Linux desktops who want their most frequent actions available from any application, without opening a browser tab.

## Problem

Home Assistant's own clients are a web UI and phone apps; on a Linux desktop the only option is a browser tab.
Opening a tab to switch a light or check a temperature takes several steps, and the desktop gets no notifications.
Existing tray tools either need an administrator token, run arbitrary service calls from a config file, or execute commands sent by Home Assistant.

## Users

### Desktop Home Assistant user

- Needs: one-click actions, glanceable values, quick device control and notifications while working at the computer.
- Context: GNOME, KDE Plasma or another desktop with StatusNotifierItem support; uses the computer daily; configures entries once in a settings window.

### Home Assistant administrator

- Needs: a client that works with a dedicated non-admin user and cannot be turned into a remote shell.
- Context: often the same person as the desktop user; writes the automations that send notifications.

## Goals

- A configured action runs within 2 clicks of the tray icon (open menu, click entry).
- The tray daemon idles below 20 MB RSS and near 0 % CPU (measured: about 9.7 MB RSS, 1 CPU tick per 90 s while connected).
- Every feature works with a non-admin Home Assistant user (D-s9kx).
- Nothing Home Assistant sends can run code on the desktop or call a service the user did not configure (D-k11c).
- Installs on mutable, immutable and Nix-based distributions without building from source (D-k6sz).

## Non-goals

- A full Home Assistant dashboard or a replacement for the web UI.
- Editing automations, scripts or the Home Assistant configuration.
- Administrator features or admin-only APIs (D-s9kx).
- Running commands on the computer on Home Assistant's request (D-acj0).
- A scripting or D-Bus API that controls Home Assistant (D-33wz).
- Windows and macOS.
- Several Home Assistant instances at the same time.

## Constraints

- License GPL-3.0-or-later (`Cargo.toml`).
- Linux desktops with a StatusNotifierItem host; GNOME needs the AppIndicator extension (D-zmkl).
- The tray daemon must not load GTK (D-xl7h).
- Rust 1.88 or newer, GTK 4.14 or newer, libadwaita 1.5 or newer (`Cargo.toml`, D-1gli).
- Do not use Home Assistant's logo or brand colours (trademark).

## Assumptions

- Assumption: most users run a single Home Assistant instance reachable over one URL; failover is planned (F-0cqb).
- Assumption: GNOME and KDE Plasma are the main desktops; KDE Plasma still needs a manual check (roadmap `hardening`).
- Assumption: the later milestones are wanted in the order `hardening`, `domains`, `desktop-sensors`, `url-failover`.
