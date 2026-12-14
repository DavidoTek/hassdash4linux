---
id: D-ykih
title: Use the WebSocket API with subscribe_entities for live state
status: accepted
date: 2026-11-01
decided_by: agent
supersedes: []
superseded_by: []
related: [D-s9kx]
---

# D-ykih: Use the WebSocket API with subscribe_entities for live state

## Context

Inferred from the existing code (first commit, 2026-11-01).
The tray shows live values (sensors, device states) and must stay near 0 % CPU when idle.
Home Assistant offers a REST API (poll) and a WebSocket API (push).

## Options

### REST polling of `/api/states/<id>`

- Pro: simple, stateless.
- Con: either stale values or constant wake-ups; one request per entity.

### One WebSocket session with `subscribe_entities` (chosen)

- Pro: push updates for exactly the configured entities in a compressed format; one connection also carries service calls and the notification channel.
- Con: needs a session actor, heartbeats and reconnect logic.

## Decision

Each process keeps one WebSocket `Session` (`crates/hd-ha/src/ws.rs::Session`).
The daemon subscribes to the configured entities with `subscribe_entities`; the actor sends a ping every 30 s and closes the session if no pong arrives within 10 s.
Reconnects back off from 1 s to 60 s with jitter (`crates/hd-daemon/src/app.rs::connection_task`).

## Consequences

- The daemon wakes only for WebSocket messages and the 30 s ping.
- REST is still used where WebSocket cannot be: login, token refresh and `mobile_app` webhooks.
- Revisit if Home Assistant deprecates `subscribe_entities`.
