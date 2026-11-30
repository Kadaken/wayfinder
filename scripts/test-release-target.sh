#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
version="$(sed -n 's/^version = "\(.*\)"/\1/p' src-tauri/Cargo.toml | head -1)"
tag="$(git rev-parse "refs/tags/v$version^{commit}")"
different="$(git rev-parse "$tag^")"
mkdir -p dist
receipt="$(mktemp "$PWD/dist/release-target.XXXXXX")"
trap 'rm -f "$receipt"' EXIT
for expected in PASS FAIL; do
    build_commit="$tag"
    [[ "$expected" == FAIL ]] && build_commit="$different"
    printf 'build_commit=%s\nclean_tree_files=0\n' "$build_commit" >"$receipt"
    line="$({ WAYFINDER_BUILD_RECEIPT="$receipt" timeout 8s bash scripts/audit-mechanical.sh || :; } | awk '$2=="S8.3"')"
    printf '%s\n' "$line"
    [[ "$line" == "$expected "* ]] || exit 1
done
