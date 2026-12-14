# Roadmap

Milestones in delivery order.
Each lists its goal, its exit criteria, and its features in implementation order.
Feature status lives in the feature files.

## v0-1: Initial release

Goal: a usable tray client for actions, sensors, lights, switches and notifications, installable three ways.

Exit criteria:

- All features of this milestone are `done`.
- Version 0.1.0 is tagged and listed in `data/net.davidotek.hassdash4linux.metainfo.xml`.

Setup:

- [x] Cargo workspace with `hd-core`, `hd-ha`, `hd-daemon`, `hd-ui` (D-s1pr).
- [x] `cargo fmt`, clippy with `-D warnings`, `cargo deny` (`deny.toml`).
- [x] Unit tests and the live test against a throwaway Home Assistant (`testing/run-ha.sh`).
- [x] Nix flake with dev shell, package, AppImage and NixOS VM test.

Features:

1. F-eed1 Connect and log in
1. F-70wn Manage tray entries
1. F-zswo Run actions from the tray
1. F-yde4 Sensor values in the tray menu
1. F-fnd7 Light and switch control windows
1. F-omor Connection status and recovery
1. F-bvn6 Companion device registration
1. F-t8ut Desktop notifications from Home Assistant
1. F-as54 Disconnect
1. F-2f9r Start on login
1. F-n9uw German translation
1. F-7flf Install packages

## device-controls: Fan, climate and tray quick controls

Goal: control fans and thermostats, and change devices from the tray without opening a window.

Exit criteria:

- All features of this milestone are `done`.
- The live test controls a fan, a thermostat and a thermostat range as the non-admin user.
- Version bumped and a `<release>` entry added to the metainfo before tagging.

Features:

1. F-36h9 Fan control window
1. F-u54q Climate control window
1. F-uu6k Tray quick-control submenus

## hardening: CI and release hardening

Goal: automated checks on every change and a release that is tested beyond x86_64 GNOME.

Exit criteria:

- F-jsr5 is `done` and required for merging.
- Tray menu, left click (`MENU_ON_ACTIVATE`) and device submenus checked by hand on KDE Plasma.
- AppImage and Flatpak checked by hand on aarch64.
- zbus upgraded to 6 once ksni and oo7 support it, and the RUSTSEC ignores in `deny.toml` removed.

Features:

1. F-jsr5 CI on pull requests
1. F-u7rs AppImage releases from tags
1. F-d5p4 Flathub submission

## domains: More entity domains

Goal: control the next most common device types through the same allowlist.

Exit criteria:

- F-6y53 is `done`, with a live-test step per new domain.

Features:

1. F-6y53 More entity domains

## desktop-sensors: Desktop sensors

Goal: let automations react to the computer's state, strictly opt-in.

Exit criteria:

- F-c4mw is `done` and the daemon stays below 20 MB RSS idle with all sensors enabled.

Features:

1. F-c4mw Desktop sensors

## url-failover: Internal and external URL

Goal: laptops keep working when they leave the home network.

Exit criteria:

- F-0cqb is `done`, with an accepted decision on how secrets and pins work for two URLs.

Features:

1. F-0cqb Internal and external URL failover
