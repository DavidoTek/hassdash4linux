---
id: F-u7rs
title: AppImage releases from tags
summary: Pushing a version tag builds the x86_64 and aarch64 AppImages and prepares a draft GitHub release with the changelog as notes.
status: done
priority: must
milestone: hardening
depends_on: [F-jsr5]
decisions: [D-k6sz, D-xqu7]
---

# F-u7rs: AppImage releases from tags

## Description

The maintainer releases by pushing a tag; users download the AppImage for their architecture from the GitHub release page.
Building on GitHub instead of a developer machine makes releases repeatable and adds aarch64.

## Acceptance criteria

- [x] AC1: When a tag `vX.Y.Z` is pushed, the release workflow shall build `hassdash4linux-X.Y.Z-x86_64.AppImage` and `hassdash4linux-X.Y.Z-aarch64.AppImage` with `nix build .#appimage`.
- [x] AC2: If the tag does not match `workspace.package.version` in `Cargo.toml`, a `<release>` entry in the metainfo and a `## [X.Y.Z]` section in `CHANGELOG.md`, then the workflow shall fail before building.
- [x] AC3: When both AppImages are built, the workflow shall create a draft GitHub release for the tag with the AppImages, a `SHA256SUMS` file and the `CHANGELOG.md` section of that version as notes.
- [x] AC4: The workflow shall pin every third-party action by commit SHA, and only the job that creates the release shall have write access to the repository.

## Out of scope

- Publishing the release: the maintainer reviews the draft and publishes it by hand (D-xqu7).
- Flatpak bundles in the release (F-d5p4 covers Flathub).
- Signing the AppImages.

## Notes

Release builds restore no caches, so a release never builds from a store that a pull request could have written; the slim GTK makes a release take about 20-30 minutes per architecture.

## Evidence

- AC1: `.github/workflows/release.yml` job `appimage` (matrix `ubuntu-24.04`, `ubuntu-24.04-arm`); `nix eval .#packages.aarch64-linux.appimage.name` gives `hassdash4linux-0.1.0-aarch64.AppImage`.
- AC2: `build-aux/release-check.sh`, job `check`; checked by hand with `v0.1.0` (passes), `v0.2.0` and `0.1.0` (fail).
- AC3: `.github/workflows/release.yml` job `release` (`gh release create --draft --verify-tag --notes-file`).
- AC4: `.github/workflows/release.yml`; `permissions: contents: write` only on job `release`; `actionlint` passes.

## History

- 2026-12-14: Planned and done; the first real tag is still to be run.
