---
id: F-70wn
title: Manage tray entries
summary: The user adds, orders, labels and removes the entries of the tray menu in the settings window.
status: done
priority: must
milestone: v0-1
depends_on: [F-eed1]
decisions: [D-54ub, D-mh3o]
---

# F-70wn: Manage tray entries

## Description

The settings window is where users decide what the tray shows; it writes the configuration the daemon reads.

## Acceptance criteria

- [x] AC1: When the user opens a picker, the system shall list the instance's entities of the allowed domains, searchable by name, area and entity ID, and mark entities already in the menu.
- [x] AC2: The system shall let the user move entries up and down, add separators, and remove an entry with a 5 s Undo.
- [x] AC3: The system shall let the user override an entry's label with up to 100 characters and no control characters.
- [x] AC4: If the configuration contains unknown fields, more than 100 entries, or an entity whose domain is not allowed for its kind, then the system shall reject the whole file.
- [x] AC5: When the user changes an entry, the system shall write `config.toml` atomically with mode 0600 and call `ReloadConfig()` on the daemon.

## Out of scope

- Importing or exporting entry lists.
- Several menus or profiles.

## Evidence

- AC1: `crates/hd-ui/src/picker.rs::build_items`, `crates/hd-ui/src/picker.rs::PickerKind`. No test yet.
- AC2: `crates/hd-ui/src/entries.rs::move_entry`, `crates/hd-ui/src/entries.rs::remove_entry`. No test yet.
- AC3: `crates/hd-core/src/entry.rs::Entry::validate`, `crates/hd-ui/src/entries.rs::edit`. No test of the label limits yet.
- AC4: `crates/hd-core/src/config.rs::Config::validate`, `crates/hd-core/src/config.rs::rejects_bad_input`, `crates/hd-core/src/entry.rs::domains_per_kind`.
- AC5: `crates/hd-core/src/config.rs::Config::save_to`, `crates/hd-ui/src/ui.rs::Ui::update_config`, `crates/hd-core/src/config.rs::roundtrip`, `crates/hd-core/src/config.rs::stale_tmp_file_does_not_block_saving`.

## History

- 2026-11-01: Implemented (initial commit); documented 2026-12-14.
