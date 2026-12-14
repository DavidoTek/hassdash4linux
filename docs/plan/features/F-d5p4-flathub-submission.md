---
id: F-d5p4
title: Flathub submission
summary: hassdash4linux is published on Flathub.
status: planned
priority: should
milestone: hardening
depends_on: [F-jsr5]
decisions: [D-k6sz]
---

# F-d5p4: Flathub submission

## Description

Flathub is where most Flatpak users find apps.

## Acceptance criteria

- [ ] AC1: The metainfo shall include at least 2 screenshots of the main window and an entity window.
- [ ] AC2: The manifest and metainfo shall pass `flatpak-builder-lint` without errors.
- [ ] AC3: When the submission is accepted, the README shall link to the Flathub page.

## Out of scope

- Other app stores.

## Notes

Assumption: Flathub accepts the tray daemon with its D-Bus and Background portal permissions as they are.

## Evidence

None yet.

## History

- 2026-12-14: Planned.
