# Packaging

How the three install types are built and where they differ at runtime (D-k6sz).
Commands are in `AGENTS.md`; autostart per install type is F-2f9r.

## Nix (`nix/`, `flake.nix`)

- `nix/package.nix` builds both binaries and runs the tests in the sandbox; only the UI is wrapped with `wrapGApp`, the daemon stays unwrapped (no GTK in its environment).
- `nix/module.nix` (NixOS) and `nix/hm-module.nix` (home-manager) provide `programs.hassdash4linux.{enable,package,autostart}`.
- Autostart there is a systemd user unit; the app detects it through systemd's `GetUnitFileState` and shows its "Start on login" switch read-only (`crates/hd-core/src/autostart.rs::method`).
- `nix flake check` builds the package, runs clippy and a NixOS VM test of the module.
- Flakes only see files tracked by git: `git add` new files before `nix build`.

## AppImage (`nix/appimage.nix`)

- Built with ralismark/nix-appimage; its AppRun uses a user-namespace chroot, so the host needs unprivileged user namespaces and `fusermount3` (or `APPIMAGE_EXTRACT_AND_RUN=1`).
- GTK is rebuilt without GStreamer, tracker, CUPS and Broadway: about 78 MB instead of 372 MB with the full closure.
- When `$APPIMAGE` is set, the daemon starts the UI with `GSK_RENDERER=cairo`, because the bundled Mesa cannot drive proprietary GPU drivers (`crates/hd-daemon/src/app.rs::spawn_ui`).
- Autostart writes a desktop file that points to `$APPIMAGE` and repairs it at startup when the AppImage moved (`crates/hd-core/src/autostart.rs::refresh_appimage_entry`).
- The AppImage runtime process adds about 10 MB RSS next to the daemon.

## Flatpak (`build-aux/flatpak/`)

- Built on the GNOME 51 runtime from `net.davidotek.hassdash4linux.yml`.
- Cargo dependencies are vendored from `cargo-sources.json`; run `build-aux/flatpak/gen-cargo-sources.py` after every `Cargo.lock` change (a small dependency-free replacement for flatpak-cargo-generator).
- The tray registers with its unique bus name (`disable_dbus_name`), because the D-Bus proxy cannot allow `org.kde.StatusNotifierItem-<pid>-<n>` names (D-zmkl).
- Secrets go through the secret portal (`oo7` file backend).
- Autostart goes through the Background portal; its state cannot be queried, so the last requested state is kept in `preferences.flatpak_autostart`.

## Releases

- Release steps are in `AGENTS.md` (section Releases).
- Push a tag `vX.Y.Z`: `.github/workflows/release.yml` checks the versions with `build-aux/release-check.sh`, builds the x86_64 and aarch64 AppImages and creates a draft GitHub release with the changelog section as notes (F-u7rs, D-xqu7); review and publish it by hand.
- AppImage and Flatpak have only been tested on x86_64 with GNOME so far; the aarch64 AppImage is built but untested (roadmap `hardening`).
