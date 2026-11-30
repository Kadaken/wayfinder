#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p dist
fixture="$(mktemp -d "$PWD/dist/release-date.XXXXXX")"
trap 'rm -rf -- "$fixture"' EXIT
version="$(sed -n 's/^version = "\(.*\)"/\1/p' src-tauri/Cargo.toml | head -1)"
commit="$(git rev-parse "refs/tags/v$version^{commit}")"
expected="$(TZ=UTC git show -s --format=%cd --date=format-local:%Y-%m-%d "$commit")"
name="wayfinder-$version-fixture-linux"
mkdir -p "$fixture/$name" "$fixture/bin"
printf 'build_commit=%s\nclean_tree_files=0\n' "$commit" >"$fixture/$name/RELEASE-PROVENANCE"
printf '#!/bin/sh\nprintf "2099-01-01\\n"\n' >"$fixture/bin/date"
chmod 700 "$fixture/bin/date"
tar -C "$fixture" -czf "$fixture/archive.tar.gz" "$name"
PATH="$fixture/bin:$PATH" bash scripts/make-update-manifest.sh \
    --tarball "$fixture/archive.tar.gz" --out "$fixture/out" >/dev/null
actual="$(python3 -c 'import json,sys; print(json.load(sys.stdin)["date"])' <"$fixture/out/wayfinder-update.json")"
if [[ "$actual" != "$expected" ]]; then
    echo "manifest date came from packaging day: $actual; expected $expected" >&2
    exit 1
fi
echo "manifest uses the UTC date of the recorded release commit: $actual"
