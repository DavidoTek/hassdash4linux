---
id: D-1gli
title: Use GTK4 and libadwaita for the windows
status: accepted
date: 2026-11-01
decided_by: agent
supersedes: []
superseded_by: []
related: [D-xl7h]
---

# D-1gli: Use GTK4 and libadwaita for the windows

## Context

Inferred from the existing code (first commit, 2026-11-01).
The windows are small settings and control screens that should look native on GNOME and acceptable elsewhere.

## Options

### Qt 6

- Pro: native look on KDE Plasma.
- Con: Rust bindings are less mature; a second toolkit for GNOME users.

### GTK4 with libadwaita via gtk4-rs (chosen)

- Pro: mature Rust bindings, adaptive widgets (preference rows, toasts, navigation views) that fit settings screens, Flatpak GNOME runtime available.
- Con: looks GNOME-styled on other desktops; large dependency closure for the AppImage.

## Decision

Use GTK 4.14+ and libadwaita 1.5+ (crates `gtk4` 0.10 and `libadwaita` 0.8).
Network work runs on a background tokio runtime, and GTK code awaits it through `crates/hd-ui/src/rt.rs::on_tokio`.

## Consequences

- GTK code never calls `hd-ha` directly on the GTK main loop.
- The AppImage rebuilds GTK without GStreamer, tracker, CUPS and Broadway to stay near 78 MB (D-k6sz).
- Upgrading gtk4-rs or libadwaita-rs is a deliberate step with a manual UI check.
