# AGENTS.md — working on hassdash4linux

hassdash4linux: a Home Assistant tray app for Linux desktops, written in Rust (app ID `net.davidotek.hassdash4linux`, GPL-3.0-or-later).
Product brief: [docs/plan/product.md](docs/plan/product.md). User docs: `README.md`. Repository: <https://github.com/DavidoTek/hassdash4linux>.

## Commands

GTK and libadwaita headers come from the flake's dev shell; `hd-core`, `hd-ha` and `hd-daemon` also build outside it.

```sh
nix develop                          # toolchain + GTK/libadwaita + cargo-deny, librsvg, appstream …
cargo build --workspace
cargo test --workspace               # unit tests (incl. translation completeness)
cargo test -p hd-core control::tests::climate   # a single test
cargo fmt && cargo clippy --workspace --all-targets -- -D warnings
cargo deny check                     # advisories, licenses, bans, sources (deny.toml)
nix build                            # package (runs the tests in the sandbox)
nix build .#appimage                 # AppImage (first build compiles GTK, ~20 min)
nix flake check                      # package, clippy, NixOS VM test of the module
XDG_CONFIG_HOME=<tmp dir> target/debug/hassdash4linux   # run against a test instance
```

Nix flakes only see files tracked by git: `git add` new files before `nix build`.

Live test against a throwaway Home Assistant (run it after touching `hd-ha` or an allowlist; never point it at a real instance; use a fresh instance per run):

```sh
testing/run-ha.sh                    # Docker/Podman on 127.0.0.1:8123 with demo entities
HD_TEST_HA_URL=http://127.0.0.1:8123 cargo test -p hd-ha --test live_ha -- --ignored --nocapture
testing/run-ha.sh stop
```

Manual tests put secrets into the real keyring under `server = http://127.0.0.1:8123`; disconnecting in the UI removes them.
Inspect the tray menu: `gdbus call --session --dest org.kde.StatusNotifierItem-<pid>-1 --object-path /MenuBar --method com.canonical.dbusmenu.GetLayout -- 0 -1 '[]'`.

## Stack and structure

Two binaries from one Cargo workspace: the always-running tray daemon `hassdash4linux` (`crates/hd-daemon`, no GTK) and the on-demand GTK4/libadwaita UI `hassdash4linux-ui` (`crates/hd-ui`), sharing `crates/hd-core` (config, allowlists, secrets, URL policy, i18n) and `crates/hd-ha` (Home Assistant client).
Details: [tech stack](docs/plan/tech-stack.md), [architecture](docs/plan/architecture/README.md), [communication with Home Assistant](docs/plan/architecture/home-assistant.md), [packaging](docs/plan/architecture/packaging.md).

## Project docs

`docs/plan/` is the living plan and the source of truth for intent; [docs/plan/README.md](docs/plan/README.md) has the map and the conventions.
Read what your task touches:

- Working on a feature: its file in `docs/plan/features/` and the decisions it lists.
- What to do next: `docs/plan/roadmap.md`, first unfinished milestone, first feature not `done`.
- Structural changes or new files: `docs/plan/architecture/` (where code goes, dependency rules).
- Adding a dependency: "Libraries: use or build?" in `docs/plan/coding-standards.md`, then `docs/plan/tech-stack.md`.
- Auth, TLS, secrets, service calls, notifications or anything parsing Home Assistant data: `docs/plan/security.md`.
- Unfamiliar domain words: `docs/plan/glossary.md`.

## Invariants — do not break these

Security (details and threats: [docs/plan/security.md](docs/plan/security.md)):

1. **Services come from the allowlist only.** `hd_core::entry::action_service` (tray actions) and `hd_core::control::service_call` (device windows and tray submenus) are the only places that decide which Home Assistant service is called. The config never contains service names; `Entry` and `Config` use `deny_unknown_fields`. Device changes are typed `Command`s checked against the entity's current attributes.
1. **No remote code execution.** Notifications never run commands; `command_*` and other special messages are ignored (`push.rs`).
1. **Home Assistant content is untrusted plain text.** `use_markup(false)` on GTK rows and toasts, never markup; escape `_` in DBusMenu labels; escape markup in notification bodies and the SNI tooltip; cap lengths; open URLs only on click and only `http(s)` or Home Assistant-relative paths.
1. **TLS**: system roots or an explicit SHA-256 pin chosen by the user; never an "ignore certificate errors" option; HTTP redirects stay disabled; plain `http://` only for local hosts (`server.rs`).
1. **Secrets** stay in the keyring, wrapped in `Zeroizing`; never log tokens, the webhook ID or URLs that contain it; keep the server URL in the lookup attributes.
1. **Minimal D-Bus API**: `ReloadConfig`, `ShowSettings`, `Quit`, all without arguments; no methods that could control Home Assistant.
1. **Non-admin only**: only WebSocket/REST APIs that work for non-admin users; the live test enforces this.
1. `#![forbid(unsafe_code)]` in every crate.

Resources:

- `hd-daemon` must not depend on GTK/glib: `cargo tree -p hd-daemon | grep -i gtk` prints nothing.
- Idle targets: below 20 MB RSS and ~0 % CPU (measured about 9.7 MB RSS, 1 CPU tick per 90 s while connected); no busy loops or polling — the daemon wakes only for WebSocket messages and the 30 s ping.

## Conventions

Full list: [docs/plan/coding-standards.md](docs/plan/coding-standards.md). The ones that bite most often:

- Every user-visible string goes through `hd_core::i18n::tr("…")` or `trf("… {name} …", &[("name", v)])`; add the German entry to `po/de.po` in the same commit (`cargo test -p hd-core` fails otherwise).
- GTK code never calls `hd-ha` directly: `glib::spawn_future_local(async { … rt::on_tokio(async move { … }).await … })`.
- One WebSocket `Session` per process; reconnect logic lives in the consumer (`connection_task`, `HaLink::session`).
- Errors shown to users are `HaError`'s translated `Display`.
- After a `Cargo.lock` change, run `build-aux/flatpak/gen-cargo-sources.py`.
- Icons: edit `data/icons/*.svg`, run `data/icons/render.sh`; never Home Assistant's logo or brand colours.
- Commits: Conventional Commits on a branch; docs change in the same commit as the code.

## Workflow

1. Understand the task from the docs above. If it adds user-visible behavior that no feature file describes, create one (status `planned`) before coding.
1. Ask when needed (see below) instead of building on a guess.
1. Set the feature to `in-progress` and implement it following `docs/plan/coding-standards.md` and the dependency rules in `docs/plan/architecture/README.md`.
1. Verify: tests, clippy and `cargo deny` pass, every acceptance criterion you implemented has a test or a documented manual check, and the live test passes if you touched `hd-ha` or an allowlist.
1. Update the docs in the same commit as the code (definition of done).

## Definition of done

- Tests and linters pass.
- The feature file has its criteria ticked, Evidence listing the code and the test for each criterion (`path::symbol`, no line numbers), an updated status, and a dated History line.
- Every significant choice you made is a decision file (`decided_by: agent`, or `human` if a human chose).
- `tech-stack.md`, `architecture/`, `security.md` and `glossary.md` are updated where the change affects them; `roadmap.md` if scope or order changed.
- `CHANGELOG.md` has an `[Unreleased]` entry for user-visible changes, citing the feature ID.
- No document contradicts the code.

## Releases

1. Bump `workspace.package.version` in `Cargo.toml` (then `cargo build` to update `Cargo.lock`, and run `build-aux/flatpak/gen-cargo-sources.py`).
1. In `CHANGELOG.md`, add a `## [X.Y.Z] - YYYY-MM-DD` header below `## [Unreleased]`, so the unreleased entries become that version's section.
1. Add a `<release version="X.Y.Z" date="YYYY-MM-DD">` entry to `data/net.davidotek.hassdash4linux.metainfo.xml`.
1. Check with `build-aux/release-check.sh vX.Y.Z`, which prints the release notes; commit to `main` (through a pull request).
1. Tag and push: `git tag -a vX.Y.Z -m "hassdash4linux X.Y.Z" && git push origin vX.Y.Z`.
1. `.github/workflows/release.yml` builds the x86_64 and aarch64 AppImages and creates a **draft** GitHub release with the changelog section as notes (F-u7rs, D-xqu7); review it and publish it by hand.

## When to ask a human

Stop and ask, with options and a recommendation, when:

- requirements are ambiguous, or acceptance criteria conflict with each other or with the code;
- the change would contradict an accepted decision (propose a superseding decision instead);
- it touches authentication, TLS, secrets, the allowlists (a new service, `Command` or domain), the D-Bus API, or notification handling;
- it needs a dependency that `coding-standards.md` says requires approval, or changes the architecture;
- scope grows beyond the feature, or a milestone's plan would change;
- tests still fail after several honest attempts.

Record answers that will matter again as a decision with `decided_by: human`.

## Doc conventions (summary)

- IDs are `F-xxxx` (features) and `D-xxxx` (decisions), `xxxx` being 4 random `[a-z0-9]` characters; check that a new ID is unused, and never renumber or reuse one.
- One sentence per line; `1.` for every ordered-list item; `###` entries sorted alphabetically, new ones inserted in sorted position.
- Accepted decisions are immutable: supersede them with a new decision.
- Full conventions: [docs/plan/README.md](docs/plan/README.md).
