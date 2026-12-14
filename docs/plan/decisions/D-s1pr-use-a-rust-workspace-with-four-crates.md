---
id: D-s1pr
title: Use a Rust workspace with four crates
status: accepted
date: 2026-11-01
decided_by: agent
supersedes: []
superseded_by: []
related: [D-xl7h]
---

# D-s1pr: Use a Rust workspace with four crates

## Context

Inferred from the existing code (first commit, 2026-11-01).
The app handles credentials and untrusted network data, runs permanently, and must stay small.
Shared logic (config, allowlist, Home Assistant client) is needed by both binaries.

## Options

### Python with PyGObject

- Pro: fast to write; GTK bindings are mature.
- Con: an interpreter in the always-running process costs 30+ MB; packaging an AppImage or Flatpak gets heavier; no static types by default.

### Rust workspace (chosen)

- Pro: small native binaries, memory safety without a garbage collector, strong types that catch mistakes at compile time, `#![forbid(unsafe_code)]` per crate.
- Con: longer compile times; GTK bindings (gtk4-rs) trail the C API slightly.

## Decision

Use Rust (edition 2024, minimum 1.88) in one Cargo workspace: `hd-core` (shared model and policy), `hd-ha` (Home Assistant client), `hd-daemon` and `hd-ui`.
Every crate has `#![forbid(unsafe_code)]`.

## Consequences

- Shared policy lives once in `hd-core`, so both binaries apply the same allowlist and validation.
- Compile times are long, especially the AppImage's rebuilt GTK.
- Revisit only if the memory or safety requirements change.
