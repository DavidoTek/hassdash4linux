---
id: F-jsr5
title: CI on pull requests
summary: Every pull request is checked automatically by formatting, lint, test, dependency and Nix checks.
status: planned
priority: must
milestone: hardening
depends_on: []
decisions: [D-s1pr, D-k6sz]
---

# F-jsr5: CI on pull requests

## Description

Contributors and agents need fast, reliable feedback before review; today all checks run only locally.

## Acceptance criteria

- [ ] AC1: When a pull request is opened or updated, CI shall run `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`, and fail on any error.
- [ ] AC2: When a pull request is opened or updated, CI shall run `cargo deny check` and `nix flake check`.
- [ ] AC3: When a pull request changes `Cargo.lock` or `build-aux/flatpak/`, CI shall build the Flatpak.
- [ ] AC4: The workflow shall pin every third-party action by commit SHA.

## Out of scope

- Running the live test against Home Assistant in CI (it needs Docker and takes minutes; could follow).

## Notes

Assumption: GitHub Actions on github.com, matching the repository URL.

## Evidence

None yet.

## History

- 2026-12-14: Planned (from the known gaps in AGENTS.md).
