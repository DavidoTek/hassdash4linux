---
id: F-eed1
title: Connect and log in
summary: The user connects hassdash4linux to a Home Assistant instance with a browser login or a long-lived token.
status: done
priority: must
milestone: v0-1
depends_on: []
decisions: [D-uelk, D-ulz6, D-y8sf, D-s9kx]
---

# F-eed1: Connect and log in

## Description

A Home Assistant user connects the app once, ideally as a dedicated non-admin user.
The login must work with MFA and self-signed certificates without ever weakening TLS.

## Acceptance criteria

- [x] AC1: When the user enters an address without a scheme, the system shall use `http://` for local hosts and `https://` otherwise, and drop any trailing slash, query, fragment and credentials.
- [x] AC2: If the address uses `http://` for a host that is not local (`localhost`, a single label, `.local`, `.lan`, `.home.arpa`, `.internal`, `.localdomain`, `.localhost`, or a private or loopback IP), then the system shall reject it.
- [x] AC3: Before logging in, the system shall check with `GET /auth/providers` that the server is Home Assistant, and shall tell the user to finish onboarding if the server answers `onboarding_required`.
- [x] AC4: When the user chooses the browser login, the system shall open Home Assistant's authorize page and complete the OAuth2 code flow with PKCE S256 on a `127.0.0.1` loopback redirect within 300 s.
- [x] AC5: If a callback arrives with a wrong `state`, then the system shall answer it with HTTP 400 and keep waiting for the right one.
- [x] AC6: The system shall accept a pasted long-lived access token instead of the browser login.
- [x] AC7: When certificate verification fails, the system shall show the certificate's SHA-256 fingerprint and shall connect only after the user trusts it, pinning exactly that certificate.
- [x] AC8: The system shall store the refresh token or long-lived token only in the keyring, looked up by application, server URL and kind.

## Out of scope

- Logging in with username and password inside the app (D-uelk).
- Several Home Assistant instances at once.

## Evidence

- AC1: `crates/hd-core/src/server.rs::normalize`, `crates/hd-core/src/server.rs::canonical_form`.
- AC2: `crates/hd-core/src/server.rs::is_local_host`, `crates/hd-core/src/server.rs::defaults_and_policy`, `crates/hd-core/src/config.rs::rejects_bad_input`.
- AC3: `crates/hd-ha/src/auth.rs::check_server`, `crates/hd-ha/tests/live_ha.rs::live`.
- AC4: `crates/hd-ha/src/auth.rs::oauth_login`, `crates/hd-ha/tests/live_ha.rs::live` (simulated browser as user `tray`).
- AC5: `crates/hd-ha/src/auth.rs::wait_for_code`, `crates/hd-ha/src/auth.rs::loopback_callback`.
- AC6: `crates/hd-ui/src/connect.rs::flow`, `crates/hd-ha/tests/live_ha.rs::live` (long-lived token step).
- AC7: `crates/hd-ui/src/connect.rs::ask_trust`, `crates/hd-ha/src/tls.rs::build`, `crates/hd-core/src/config.rs::pins`. The dialog itself has no automated test; manual check with a self-signed instance.
- AC8: `crates/hd-core/src/secrets.rs::SecretStore`, `crates/hd-ha/src/client.rs::Connector::from_config`. No test yet.

## History

- 2026-11-01: Implemented (initial commit); documented 2026-12-14.
