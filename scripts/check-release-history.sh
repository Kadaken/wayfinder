#!/usr/bin/env bash
set -euo pipefail
previous="$(git rev-parse --verify "${1:?supply the last published tag}^{commit}")"
build="$(git rev-parse --verify "${2:-HEAD}^{commit}")"
if ! git rev-list --first-parent "$build" | grep -Fx -- "$previous" >/dev/null; then
    echo "the last published tag is outside the release's first-parent chain" >&2
    exit 1
fi
count="$(git rev-list --first-parent --count "$previous..$build")"
if [[ "$count" != 1 ]]; then
    echo "release requires one first-parent commit after the last published tag; found $count" >&2
    exit 1
fi
echo "one release commit follows the last published tag"
