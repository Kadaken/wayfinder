#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p dist
fixture="$(mktemp -d "$PWD/dist/payload-test.XXXXXX")"
trap 'rm -rf -- "$fixture"' EXIT
archive="$fixture/wayfinder-linux-x64.tar.gz"
printf 'fixture bytes' >"$archive"
digest="$(sha256sum "$archive" | cut -d' ' -f1)"
printf '{"size":13,"sha256":"%s"}\n' "$digest" >"$fixture/manifest.json"
printf '%s  %s\n' "$digest" "$(basename "$archive")" >"$fixture/checksums"
check() {
    if [[ -f scripts/check-release-payload.py ]]; then
        python3 scripts/check-release-payload.py "$archive" "$fixture/manifest.json" "$fixture/checksums"
    fi
}
check
printf 'changed' >>"$archive"
if check; then echo "a changed payload passed"; exit 1; fi
printf 'fixture bytes' >"$archive"
printf '%s  other-file\n' "$digest" >"$fixture/checksums"
if check; then echo "a mismatched checksum name passed"; exit 1; fi
