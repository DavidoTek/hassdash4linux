---
id: F-jsr5
title: CI on pull requests
summary: Every pull request is checked automatically by formatting, lint, test, dependency and Nix checks.
status: in-progress
priority: must
milestone: hardening
depends_on: []
decisions: [D-s1pr, D-k6sz, D-091c]
---

# F-jsr5: CI on pull requests

## Description

Contributors and agents need fast, reliable feedback before review; today all checks run only locally.

## Acceptance criteria

- [x] AC1: When a pull request is opened or updated, CI shall run `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`, and fail on any error.
- [x] AC2: When a pull request is opened or updated, CI shall run `cargo deny check` and `nix flake check`.
- [ ] AC3: When a pull request changes `Cargo.lock` or `build-aux/flatpak/`, CI shall build the Flatpak.
- [x] AC4: The workflow shall pin every third-party action by commit SHA.

## Out of scope

- Running the live test against Home Assistant in CI (it needs Docker and takes minutes; could follow).

## Notes

Assumption: GitHub Actions on github.com, matching the repository URL.

## Evidence

- AC1: `.github/workflows/ci.yml` job `lint-test` (runs on pull requests and pushes to `main`; also checks that `hd-daemon` has no GTK dependency, that `cargo-sources.json` matches `Cargo.lock`, and the desktop file and metainfo).
- AC2: `.github/workflows/ci.yml` jobs `lint-test` (`cargo deny check`) and `flake-check` (`nix flake check` with KVM).
- AC3: not yet; CI only checks that `build-aux/flatpak/cargo-sources.json` matches `Cargo.lock` (job `lint-test`). The Flatpak build job is postponed.
- AC4: every `uses:` in `.github/workflows/` names a commit SHA; `actionlint` passes.

## History

- 2026-12-14: Planned (from the known gaps in AGENTS.md).
- 2026-12-14: AC1, AC2 and AC4 done; the Flatpak build (AC3) is postponed. Making the checks required for merging is a branch protection setting on GitHub.
