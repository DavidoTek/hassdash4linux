---
id: D-ulz6
title: Keep secrets in the keyring, keyed by server URL
status: accepted
date: 2026-11-01
decided_by: agent
supersedes: []
superseded_by: []
related: [D-uelk, D-mh3o]
---

# D-ulz6: Keep secrets in the keyring, keyed by server URL

## Context

Inferred from the existing code (first commit, 2026-11-01).
The app stores a refresh or long-lived token and the companion webhook ID and secret, each of which grants access to Home Assistant.
The config file is plain text and may be synced, backed up or edited by hand.

## Options

### Secrets in the config file with mode 0600

- Pro: simple, no keyring dependency.
- Con: plain text on disk and in backups; editing the server URL would send the old token to the new host.

### Secret Service keyring via oo7, looked up by application, server URL and kind (chosen)

- Pro: encrypted at rest; works on GNOME and KDE and through the Flatpak secret portal; the URL in the lookup means an edited URL finds no token.
- Con: needs a running keyring; errors must be shown clearly.

## Decision

Store every secret with the attributes `application`, `server` (the canonical URL) and `kind` (`crates/hd-core/src/secrets.rs::SecretStore`).
Secrets are held in `Zeroizing` buffers in memory and never logged.

## Consequences

- A tampered `connection.url` cannot leak a token to another host.
- A missing or locked keyring is a visible error state in the tray, not a silent fallback to plain text.
- Changing the server URL means logging in again.
