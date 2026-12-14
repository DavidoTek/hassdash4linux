---
id: F-0cqb
title: Internal and external URL failover
summary: The app switches between a home-network URL and a remote URL automatically.
status: planned
priority: could
milestone: url-failover
depends_on: [F-eed1, F-omor]
decisions: [D-y8sf, D-ulz6]
---

# F-0cqb: Internal and external URL failover

## Description

Laptops move between home and elsewhere; today the user must pick one URL.

## Acceptance criteria

- [ ] AC1: The system shall let the user add a second URL, with the same TLS and local-`http` rules as the first.
- [ ] AC2: When the preferred URL is unreachable, the system shall try the other one before backing off.
- [ ] AC3: The system shall keep each URL's certificate pin separately and never send a token to a URL the user did not enter.

## Out of scope

- Discovery of URLs from Home Assistant's own settings without user confirmation.

## Notes

Assumption: secrets stay keyed by the primary URL, and the second URL is an alias of the same instance; confirm with a decision before implementing.

## Evidence

None yet.

## History

- 2026-12-14: Planned (from the known gaps in AGENTS.md).
