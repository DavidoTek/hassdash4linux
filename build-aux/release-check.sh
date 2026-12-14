#!/usr/bin/env bash
# Checks that a release tag matches the version everywhere and prints the
# CHANGELOG.md section of that version (the GitHub release notes).
#
# Usage: build-aux/release-check.sh v1.2.3 > notes.md
set -euo pipefail

tag=${1:?usage: $0 vX.Y.Z}
version=${tag#v}
root=$(cd "$(dirname "$0")/.." && pwd)
fail() { echo "error: $*" >&2; exit 1; }

[[ $tag == v* && $version =~ ^[0-9]+\.[0-9]+\.[0-9]+([-+][0-9A-Za-z.-]+)?$ ]] \
  || fail "tag '$tag' is not of the form vX.Y.Z"

cargo_version=$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version *= *"\(.*\)"/\1/p' "$root/Cargo.toml")
[[ $cargo_version == "$version" ]] \
  || fail "Cargo.toml has version '$cargo_version', tag is '$tag'"

grep -qF "<release version=\"$version\"" "$root/data/net.davidotek.hassdash4linux.metainfo.xml" \
  || fail "no <release version=\"$version\"> in the metainfo"

notes=$(awk -v v="$version" '
  index($0, "## [" v "]") == 1 { found = 1; next }
  found && /^## \[/ { exit }
  found { print }
' "$root/CHANGELOG.md" | sed -e '/./,$!d')
[[ -n ${notes//[[:space:]]/} ]] || fail "no '## [$version]' section in CHANGELOG.md"

printf '%s\n' "$notes"
