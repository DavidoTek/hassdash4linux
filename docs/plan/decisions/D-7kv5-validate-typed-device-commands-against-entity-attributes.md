---
id: D-7kv5
title: Validate typed device commands against the entity's attributes
status: accepted
date: 2026-12-14
decided_by: agent
supersedes: []
superseded_by: []
related: [D-54ub, D-9ls2]
---

# D-7kv5: Validate typed device commands against the entity's attributes

## Context

Fan and climate controls need payloads with values (speed, preset, HVAC mode, temperature), not just a service name.
Values come from sliders, spin buttons and tray items, and preset names come from Home Assistant itself.
The earlier check (`entity_service_allowed(domain, service)`) did not look at payloads at all.

## Options

### Allowlist of (domain, service) pairs; callers build the payload

- Pro: small change.
- Con: payload keys and values are unchecked; each caller can send anything to an allowed service.

### A typed `Command` enum turned into a call by one function that checks each value against the entity's current attributes (chosen)

- Pro: one reviewable place fixes service names, payload keys and value ranges; the UI and the daemon share it.
- Con: every new control needs a `Command` variant, a capability check and tests.

## Decision

Use `crates/hd-core/src/control.rs::service_call` for every device change.
It returns a call only if the entity's domain supports the command and the value fits what the entity reports: supported feature bits, color modes, its own `preset_modes`, HVAC modes from the fixed `HVAC_MODES` list that the entity lists, and temperatures rounded to `target_temp_step` and clamped to `min_temp`/`max_temp`.

## Consequences

- The daemon re-checks a tray click against the current state, so a stale menu cannot send an outdated value.
- Fan presets are not offered when the PRESET_MODE bit is missing, even if `preset_modes` is listed (Home Assistant would refuse the call).
- Adding a domain or control means a `Command` variant, a capability struct, unit tests and a live-test step.
