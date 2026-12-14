---
id: D-xqu7
title: Publish AppImage releases as drafts with the changelog as notes
status: accepted
date: 2026-12-14
decided_by: human
supersedes: []
superseded_by: []
related: [D-k6sz, D-091c]
---

# D-xqu7: Publish AppImage releases as drafts with the changelog as notes

## Context

AppImages were built by hand on one x86_64 machine.
The roadmap's `hardening` milestone wants releases beyond x86_64, and GitHub offers arm64 Linux runners.

## Options

### Publish the release immediately on tag push

- Pro: no manual step.
- Con: a broken build or wrong notes are public at once.

### Create a draft release that the maintainer publishes (chosen)

- Pro: the maintainer can try the AppImages and edit the notes first.
- Con: one manual click per release.

## Decision

A `vX.Y.Z` tag builds x86_64 and aarch64 AppImages (`.github/workflows/release.yml`) and creates a draft release.
The notes are the `## [X.Y.Z]` section of `CHANGELOG.md`, not GitHub's generated notes, so `CHANGELOG.md` stays the single source of user-visible history.

## Consequences

- `CHANGELOG.md` must have the version section before tagging; `build-aux/release-check.sh` enforces it.
- aarch64 AppImages are built but untested by hand until the `hardening` milestone checks them.
