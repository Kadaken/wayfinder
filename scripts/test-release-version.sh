#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
# The historical ledger may leave the full audit open. This test checks W5b.
output="$(bash scripts/audit-mechanical.sh || :)"
if ! grep -E '^PASS +S8\.1 +all 6 expected files' <<<"$output"; then
    grep -E '^[A-Z]+ +S8\.1 ' <<<"$output" >&2 || :
    exit 1
fi
