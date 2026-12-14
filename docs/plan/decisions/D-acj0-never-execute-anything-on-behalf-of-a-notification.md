---
id: D-acj0
title: Never execute anything on behalf of a notification
status: accepted
date: 2026-11-01
decided_by: agent
supersedes: []
superseded_by: []
related: [D-jbei, D-k11c]
---

# D-acj0: Never execute anything on behalf of a notification

## Context

Inferred from the existing code (first commit, 2026-11-01).
The companion apps support notification commands (`command_*`) that act on the device, and arbitrary action URIs.
On a desktop, such commands would give anyone who can call `notify` in Home Assistant code execution on the user's computer.

## Options

### Support selected commands

- Pro: parity with the phone apps.
- Con: turns Home Assistant (and every automation author) into a remote shell.

### Ignore all commands; open only http(s) or Home Assistant-relative URLs, and only on click (chosen)

- Pro: notifications can never run programs.
- Con: fewer features than the phone apps.

## Decision

`crates/hd-daemon/src/push.rs::parse` ignores `command_*` and other special messages, caps title (256), body (4096) and actions (3), and resolves URLs through `crates/hd-daemon/src/push.rs::resolve_url`.
URLs are opened with `xdg-open` only when the user clicks (`crates/hd-daemon/src/notify.rs::open_url`).

## Consequences

- Notification bodies are markup-escaped when the server supports markup.
- At most 10 notifications per 10 s are shown, so a flood cannot bury the desktop.
