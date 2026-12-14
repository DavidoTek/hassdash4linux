---
id: D-uelk
title: Log in with OAuth2 and PKCE over a loopback redirect
status: accepted
date: 2026-11-01
decided_by: agent
supersedes: []
superseded_by: []
related: [D-ulz6, D-s9kx]
---

# D-uelk: Log in with OAuth2 and PKCE over a loopback redirect

## Context

Inferred from the existing code (first commit, 2026-11-01).
Users must log in without typing their password into the app, and multi-factor authentication must keep working.
Home Assistant implements the OAuth2 authorization code flow and accepts client IDs that are URLs; redirect URIs must share the client ID's origin.

## Options

### Username and password in the app

- Pro: no browser.
- Con: the app sees the password; MFA flows would need reimplementing.

### Long-lived access token only

- Pro: trivial to implement.
- Con: users must create and paste a token; it never expires unless revoked.

### OAuth2 code flow with PKCE (S256) on `http://127.0.0.1:<random port>/`, plus long-lived tokens as an alternative (chosen)

- Pro: the browser handles the login and MFA; the app only gets a refresh token it can revoke.
- Con: a short-lived local HTTP listener and a state check are needed.

## Decision

The browser login uses client ID `http://127.0.0.1:<port>/`, redirect URI `http://127.0.0.1:<port>/callback`, a 32-character random `state` compared in constant time, and PKCE S256; the listener gives up after 300 s (`crates/hd-ha/src/auth.rs::oauth_login`).
Pasting a long-lived access token stays available for setups where the browser flow is impractical.

## Consequences

- The OAuth client ID changes with the port, so it is stored in the config and sent with every refresh.
- Disconnecting revokes the refresh token (`crates/hd-ha/src/auth.rs::revoke`).
- The loopback listener is a local entry point; it answers only the one callback with a matching `state`.
