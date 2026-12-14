---
id: F-n9uw
title: German translation
summary: The whole UI, tray menu and notifications are available in German.
status: done
priority: should
milestone: v0-1
depends_on: []
decisions: [D-x8su]
---

# F-n9uw: German translation

## Description

The first users are German-speaking; the translation also proves that every string goes through the i18n layer.

## Acceptance criteria

- [x] AC1: When `LANGUAGE`, `LC_ALL`, `LC_MESSAGES` or `LANG` selects German, the system shall show every user-visible string in German.
- [x] AC2: If a source string or a placeholder has no German translation, then `cargo test -p hd-core` shall fail.
- [x] AC3: While the language is German, the system shall format decimals with a comma.

## Out of scope

- Plural forms.
- Other languages (adding `po/<lang>.po` is enough).

## Evidence

- AC1: `crates/hd-core/src/i18n.rs::language`, `po/de.po`.
- AC2: `crates/hd-core/src/i18n.rs::every_message_is_translated`, `crates/hd-core/src/i18n.rs::placeholders_match`.
- AC3: `crates/hd-ha/src/format.rs::number`, `crates/hd-ha/src/format.rs::sensors`.

## History

- 2026-11-01: Implemented (initial commit); documented 2026-12-14.
