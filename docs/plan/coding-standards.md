# Coding standards

## Style

- The formatter and linter configurations are the source of truth for formatting and style; run them before every commit (commands in `AGENTS.md`).
- Formatting is `cargo fmt` with the default rustfmt config; clippy runs with `-D warnings` on all targets.
- Every crate starts with a `//!` module comment saying what it is for, and `#![forbid(unsafe_code)]`.
- Comments explain why (a constraint, a Home Assistant quirk, a security reason), not what the next line does.
- Names follow the [glossary](glossary.md): "entry", "device entry", "quick controls", "companion device".
- New code goes into the crate the [dependency rules](architecture/README.md#dependency-rules) allow; device window code goes into `crates/hd-ui/src/entity/<domain>.rs`.
- Every user-visible string goes through `hd_core::i18n::tr("…")`, or `trf("… {name} …", &[("name", v)])` for placeholders; the English text is the message ID and `po/de.po` needs the entry in the same commit (D-x8su).
- GTK code reaches the network only through `glib::spawn_future_local(async { … rt::on_tokio(async move { … }).await … })`.
- Each process has one `Session`; use `Session::call` and `Session::subscribe`, and drop a `Subscription` to unsubscribe.
- Icons: edit the SVGs in `data/icons/` and run `data/icons/render.sh`; tray icons are amber (connected), grey (disconnected) and red (error); never Home Assistant's logo or brand colours.

## Error handling

- Library code returns `Result<_, hd_ha::HaError>` (Home Assistant) or the module's own error type (`ConfigError`, `SecretError`, `AutostartError`); no panics on data from the network.
- Errors shown to users are `HaError`'s translated `Display`, in a toast, a status row or the tray status line.
- `HaError::is_transient` decides the reaction: transient errors are retried with backoff by the consumer (`connection_task`, `HaLink::session`); `Auth` errors stop reconnecting and ask the user to log in again.
- Invalid data from Home Assistant is skipped or clamped, not fatal (`EntityCache::apply` ignores garbage; `control::service_call` returns `None`).
- `unwrap`/`expect` only where a failure is a programming error (for example the UI state before `startup`).

## Logging

- `tracing` macros; `tracing-subscriber` writes to stderr; `RUST_LOG` filters (default `info`).
- `info` for lifecycle (connected, reloading, running a service), `warn` for recoverable failures, `error` for states that need the user.
- Never log tokens, the webhook ID or secret, URLs that contain the webhook ID, or notification contents.

## Libraries: use or build?

Mature libraries have already paid for the edge cases and security pitfalls in their domain; hand-written code has not.
Unnecessary dependencies cost upgrades and supply-chain risk.
These rules balance the two.

### Always use a vetted library

Never implement these yourself.
Use the library named here or in `tech-stack.md`; if none is named, propose one (and ask, see below).

- Cryptography: `crypto_secretbox` (webhook payloads), `ring` (SHA-256), `rustls` (TLS). No custom algorithms, modes or protocols.
- Random tokens, IDs and nonces: `crates/hd-core/src/rand.rs` (OS CSPRNG via `ring`).
- OAuth: the flow in `crates/hd-ha/src/auth.rs` follows RFC 6749, RFC 7636 (PKCE) and RFC 8252 (loopback); change it only with a security review.
- Parsing: `serde_json` (JSON), `toml` (config), `url` (URLs), `base64`.
- Secrets storage: `oo7`.
- HTTP and WebSocket: `reqwest`, `tokio-tungstenite`.
- D-Bus: `zbus`; tray: `ksni`.

### Prefer the standard library

When the standard library covers the need well (collections, paths, simple string handling), use it instead of a third-party package.

### Write it yourself when

- It is the project's core domain logic (allowlists, entity formatting, menu building).
- It is small (roughly under 50 lines), well understood, and a dependency would cost more than it saves (for example the `.po` compiler in `crates/hd-core/build.rs`, constant-time comparison in `auth.rs`).
- No maintained library fits; record a decision explaining why.

### Adding a dependency

Before adding one, check: maintained (a release within about a year, issues answered), widely used, license compatible with GPL-3.0-or-later and allowed by `deny.toml`, no open security advisories, and a modest transitive footprint.
Record it in `tech-stack.md` in the same commit, run `cargo deny check`, and run `build-aux/flatpak/gen-cargo-sources.py` after the `Cargo.lock` change.
Ask a human first if it is a new framework or runtime service, replaces an existing technology, is security-relevant, has a copyleft or unclear license, or adds GTK/glib to `hd-daemon` (never allowed).
Some dependencies stay a minor version behind on purpose (gtk4-rs 0.10, libadwaita-rs 0.8, reqwest 0.12, oo7 0.5); upgrade them deliberately and re-run the live test.

## Testing

- Every acceptance criterion has at least one automated test, or a documented manual check where automation is impractical; the feature's Evidence names it.
- A bug fix starts with a failing test that reproduces the bug.
- Unit tests cover domain logic; integration tests cover boundaries (database, file system, HTTP, external APIs); a few end-to-end tests cover the critical flows.
- Tests are deterministic and isolated: no real network, a fixed clock and random seed, no shared mutable state between tests.
- Test behavior through public interfaces, not private internals, so that refactoring doesn't break tests.
- Coverage is a signal, not a target.
- Unit tests live in a `#[cfg(test)] mod tests` at the bottom of the file they test, named after the behaviour (`menus_only_offer_allowed_commands`).
- Allowlist code (`entry.rs`, `control.rs`) needs a test for every accepted and every refused case it adds.
- Run one test with `cargo test -p <crate> <test_name>`, for example `cargo test -p hd-core control::tests::climate`.
- The live test `crates/hd-ha/tests/live_ha.rs` is `#[ignore]` and talks to a throwaway Home Assistant from `testing/run-ha.sh` (demo integration) as the non-admin user `tray`; run it after touching `hd-ha` or any allowlist, against a fresh instance (re-runs on the same instance can time out because states no longer change); never point it at a real instance.
- GTK windows have no automated UI tests; check them by hand (`XDG_CONFIG_HOME=<tmp dir> target/debug/hassdash4linux` against the test instance), or headless with `GDK_BACKEND=broadway`.
- The tray menu can be inspected and clicked over D-Bus: `com.canonical.dbusmenu.GetLayout` and `Event` on `org.kde.StatusNotifierItem-<pid>-1` `/MenuBar`.

## Commits

- [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) (`feat:`, `fix:`, `docs:`, optional scope such as `fix(ui):`); one logical change per commit, and every commit builds.
- Work happens on a branch (`feat/<slug>`, `fix/<slug>`), merged into `main`.
- Documentation changes go in the same commit as the code they describe.
- Releases: bump `workspace.package.version` in `Cargo.toml` and add a `<release>` entry to `data/net.davidotek.hassdash4linux.metainfo.xml` and a section to `CHANGELOG.md`.
