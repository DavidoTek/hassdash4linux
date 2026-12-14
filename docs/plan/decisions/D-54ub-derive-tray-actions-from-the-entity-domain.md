---
id: D-54ub
title: Derive tray actions from the entity domain, never from the config
status: accepted
date: 2026-11-01
decided_by: agent
supersedes: []
superseded_by: []
related: [D-7kv5, D-k11c]
---

# D-54ub: Derive tray actions from the entity domain, never from the config

## Context

Inferred from the existing code (first commit, 2026-11-01).
Tray entries run Home Assistant services when clicked.
If the config named the service, anyone who can edit the config file, or a bug in the UI, could make a click call any service the user may call, such as `homeassistant.restart` or `lock.unlock`.

## Options

### Store domain and service per entry

- Pro: flexible; any service could become a tray entry.
- Con: the config becomes a list of arbitrary service calls.

### Store only kind and entity ID; derive the service in code (chosen)

- Pro: the set of possible calls is fixed and reviewable in one function.
- Con: new entry types need a code change.

## Decision

An entry stores `kind`, `entity_id`, an optional `label` and per-kind flags; `Entry` uses `deny_unknown_fields`.
`crates/hd-core/src/entry.rs::action_service` maps the domain to the only service a click may call: `automation.trigger` (with `skip_condition`), `scene.turn_on`, `script.turn_on`, `button.press`, `input_button.press`.

## Consequences

- Adding a new action domain means editing `action_service` and its tests.
- Device windows and submenus follow the same principle through typed commands (D-7kv5).
