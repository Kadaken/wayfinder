#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p dist
fixture="$(mktemp -d "$PWD/dist/uninstall-summary.XXXXXX")"
trap 'rm -rf -- "$fixture"' EXIT
output="$(HOME="$fixture" bash packaging/install.sh --uninstall --dry-run --destdir "$fixture/target")"
if ! grep -F 'Shared desktop state, including mimeapps.list, refreshed caches and empty directories' <<<"$output"; then
    echo "uninstall summary omitted shared desktop state" >&2
    exit 1
fi
