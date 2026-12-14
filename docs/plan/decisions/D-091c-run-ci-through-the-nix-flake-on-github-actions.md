---
id: D-091c
title: Run CI through the Nix flake on GitHub Actions
status: accepted
date: 2026-12-14
decided_by: agent
supersedes: []
superseded_by: []
related: [D-k6sz, D-xqu7]
---

# D-091c: Run CI through the Nix flake on GitHub Actions

## Context

The repository lives on GitHub (F-jsr5).
Checks need Rust, GTK4 and libadwaita headers, `cargo-deny`, `appstreamcli` and, for `nix flake check`, KVM.
Local development already uses `nix develop`, so CI should not drift from it.

## Options

### Distribution packages and rustup on the runner

- Pro: no Nix install step; `Swatinem/rust-cache` and similar actions work directly.
- Con: Ubuntu's GTK and libadwaita lag behind; a second toolchain definition next to `flake.nix` that can drift.

### Every step inside `nix develop`, plus `nix flake check` (chosen)

- Pro: CI uses exactly the toolchain, headers and tools of the dev shell; the VM test and package build run as locally.
- Con: Nix install and store download on every run; mitigated by `nix-community/cache-nix-action` (no secrets needed, saved only from `main`).

## Decision

Install Nix with `cachix/install-nix-action` and run each check through `defaults.run.shell: nix develop --command bash …` in `.github/workflows/ci.yml`; run `nix flake check` with KVM enabled in a parallel job.
Building the Flatpak in CI (F-jsr5 AC3) is postponed; CI only checks that `build-aux/flatpak/cargo-sources.json` matches `Cargo.lock`.
Pin every action by commit SHA, give workflows `contents: read` by default, and check out without persisted credentials.

## Consequences

- Updating `flake.lock` updates CI's toolchain too.
- New advisories in `cargo deny` fail CI even without a code change; fix them with `cargo update` or a reasoned `deny.toml` ignore.
- Action updates need a new SHA; Dependabot or Renovate could automate that later.
- Revisit if a binary cache (Cachix) is needed because cache-nix-action's 10 GB repository limit is too small.
