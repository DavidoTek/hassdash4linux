---
id: D-x8su
title: Compile .po translations into the binary
status: accepted
date: 2026-11-01
decided_by: agent
supersedes: []
superseded_by: []
related: [D-k6sz]
---

# D-x8su: Compile .po translations into the binary

## Context

Inferred from the existing code (first commit, 2026-11-01).
The app ships as AppImage, Flatpak and Nix package; locating installed `.mo` files differs between them.
Only a handful of languages and a few hundred strings are expected.

## Options

### gettext with installed `.mo` files

- Pro: standard tooling.
- Con: path handling per install type; a C dependency.

### A `build.rs` that compiles `po/*.po` into a lookup table, with `tr`/`trf` helpers (chosen)

- Pro: no runtime files; a unit test fails when a string or placeholder is missing.
- Con: no plural forms; translators edit `.po` files by hand.

## Decision

Wrap every user-visible string in `crates/hd-core/src/i18n.rs::tr` or `crates/hd-core/src/i18n.rs::trf`; the English text is the message ID.
`crates/hd-core/src/i18n.rs::every_message_is_translated` scans the sources and fails until every language has the string.

## Consequences

- A new language is a new `po/<lang>.po`.
- Revisit if plural forms or many languages become necessary.
