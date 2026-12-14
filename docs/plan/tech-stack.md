# Tech stack

What we use, what for, and why.
Exact versions live in the manifest and lockfile.
Adding, replacing, or removing a technology updates this file in the same commit; see "Libraries: use or build?" in [coding-standards.md](coding-standards.md) first.

## Language and runtime

### Rust (edition 2024, minimum 1.88)

- Use: all code, in one Cargo workspace of four crates.
- Why: D-s1pr.
- Docs: https://doc.rust-lang.org/

### tokio 1

- Use: async runtime for networking, timers, processes and signals in both binaries; the UI runs it on a background thread.
- Why: the de-facto async runtime; required by zbus, ksni, reqwest and tokio-tungstenite as configured.
- Docs: https://docs.rs/tokio
- Notes: the UI must reach it through `crates/hd-ui/src/rt.rs::on_tokio` (D-1gli).

## Frameworks and libraries

### gtk4-rs 0.10 and libadwaita-rs 0.8 (GTK ≥ 4.14, libadwaita ≥ 1.5)

- Use: the settings and device windows in `hd-ui` only.
- Why: D-1gli.
- Docs: https://gtk-rs.org/ and https://world.pages.gitlab.gnome.org/Rust/libadwaita-rs/
- Notes: kept a minor version behind on purpose; upgrade deliberately and test the UI by hand.

### ksni 0.3

- Use: the StatusNotifierItem tray icon and its DBusMenu.
- Why: D-zmkl.
- Docs: https://docs.rs/ksni

### oo7 0.5

- Use: the Secret Service keyring and the Flatpak secret portal.
- Why: D-ulz6; pure Rust, no libsecret.
- Docs: https://docs.rs/oo7

### reqwest 0.12

- Use: REST calls (login, token refresh, `mobile_app` webhooks) with redirects disabled and an 8 MiB body limit.
- Why: mature HTTP client that accepts our own rustls configuration.
- Docs: https://docs.rs/reqwest

### rustls 0.23 with ring, tokio-rustls and rustls-native-certs

- Use: TLS for REST and WebSocket, system roots plus an optional certificate pin.
- Why: D-y8sf; memory-safe TLS without OpenSSL.
- Docs: https://docs.rs/rustls

### serde, serde_json and toml

- Use: Home Assistant JSON messages and the `config.toml` file.
- Why: standard serialization in Rust.
- Docs: https://serde.rs/

### tokio-tungstenite 0.28

- Use: the WebSocket connection to Home Assistant.
- Why: D-ykih; works on tokio with our rustls stream.
- Docs: https://docs.rs/tokio-tungstenite

### tracing and tracing-subscriber

- Use: logging to stderr in both binaries, filtered with `RUST_LOG`.
- Why: standard structured logging for async Rust.
- Docs: https://docs.rs/tracing

### url

- Use: parsing, normalising and joining server and notification URLs.
- Why: WHATWG-compliant URL parsing; never parse URLs by hand.
- Docs: https://docs.rs/url

### zbus 5

- Use: the daemon's D-Bus service, desktop notifications, logind sleep signals, autostart portal and systemd queries.
- Why: pure-Rust D-Bus on tokio; also used by ksni and oo7.
- Docs: https://docs.rs/zbus
- Notes: upgrade to zbus 6 once ksni and oo7 support it (roadmap `hardening`).

## Cryptography and secrets

### crypto_secretbox 0.1

- Use: XSalsa20-Poly1305 encryption of `mobile_app` webhook payloads.
- Why: the scheme Home Assistant uses (libsodium `crypto_secretbox`), in pure Rust.
- Docs: https://docs.rs/crypto_secretbox

### ring 0.17

- Use: the OS random generator (tokens, PKCE verifier, device ID) and SHA-256 (certificate fingerprints, PKCE challenge).
- Why: vetted primitives; already the rustls crypto provider.
- Docs: https://docs.rs/ring

### zeroize

- Use: wiping tokens and secrets from memory when they are dropped (`Zeroizing`).
- Why: D-ulz6.
- Docs: https://docs.rs/zeroize

## Testing

### cargo test

- Use: unit tests in every crate and the ignored live test `crates/hd-ha/tests/live_ha.rs`.
- Why: built in; fast and deterministic.
- Docs: https://doc.rust-lang.org/cargo/commands/cargo-test.html

### Home Assistant container (Docker or Podman)

- Use: a throwaway instance with the demo integration for the live test (`testing/run-ha.sh`).
- Why: verifies every API call against a real server as a non-admin user (D-s9kx).
- Docs: https://www.home-assistant.io/installation/linux

## Tooling

### cargo-deny

- Use: advisories, licenses, bans and sources (`deny.toml`).
- Why: supply-chain checks for a credential-handling app.
- Docs: https://embarkstudios.github.io/cargo-deny/

### clippy and rustfmt

- Use: lint with `-D warnings`; default rustfmt formatting.
- Why: catch mistakes early; no style debates.
- Docs: https://doc.rust-lang.org/clippy/

### librsvg (`rsvg-convert`)

- Use: rendering the SVG icons in `data/icons/` to PNG (`data/icons/render.sh`).
- Why: the tray needs embedded pixmaps (D-zmkl).
- Docs: https://gitlab.gnome.org/GNOME/librsvg

## Infrastructure and deployment

### Flatpak (GNOME 51 runtime)

- Use: Flatpak package from `build-aux/flatpak/`.
- Why: D-k6sz.
- Docs: https://docs.flatpak.org/

### Nix flake and nix-appimage

- Use: dev shell, Nix package, NixOS and home-manager modules, NixOS VM test, and the AppImage (ralismark/nix-appimage).
- Why: D-k6sz; reproducible builds and one place for all packaging.
- Docs: https://nixos.org/manual/nix/stable/ and https://github.com/ralismark/nix-appimage
