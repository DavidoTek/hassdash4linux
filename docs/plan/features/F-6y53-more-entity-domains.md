---
id: F-6y53
title: More entity domains
summary: Covers, media players and input booleans get controls, and fans and climate devices get their remaining modes.
status: planned
priority: should
milestone: domains
depends_on: [F-uu6k]
decisions: [D-7kv5]
---

# F-6y53: More entity domains

## Description

Users asked for broader device categories; every new control follows the same allowlist pattern.

## Acceptance criteria

- [ ] AC1: The system shall offer cover entities with open, close, stop and, when supported, a position slider.
- [ ] AC2: The system shall offer media player entities with play/pause, next/previous and volume, as supported.
- [ ] AC3: The system shall offer input_boolean entities with a power switch.
- [ ] AC4: The fan window shall offer direction when DIRECTION is supported.
- [ ] AC5: The climate window shall offer fan, preset and swing modes when the entity supports them.
- [ ] AC6: Every new command shall go through `crates/hd-core/src/control.rs::service_call` with unit tests and a live-test step.

## Out of scope

- Locks and alarm panels (security-sensitive; would need their own decision).
- Media browsing.

## Notes

Split into one feature per domain when work starts.

## Evidence

None yet.

## History

- 2026-12-14: Planned (from the known gaps in AGENTS.md).
