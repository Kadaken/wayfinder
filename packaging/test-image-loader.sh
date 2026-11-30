#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
. packaging/dependencies.sh
WF_DEPS=pixbuf
WF_OPTIONAL_DEPS=
WF_PIXBUF_PROBE=/nonexistent/wayfinder-native
report="$(wf_dep_report)" || :
if [[ "$report" != *"[unverified]"* ]]; then
    printf 'image-loader report needs an unverified state when the probe cannot run\n%s\n' "$report" >&2
    exit 1
fi
WF_PIXBUF_PROBE=/usr/bin/true
report="$(wf_dep_report)"
[[ "$report" == *"[ok]"* ]]
WF_PIXBUF_PROBE=/usr/bin/false
report="$(wf_dep_report)" && exit 1
[[ "$report" == *"[MISSING]"* ]]
printf 'image-loader report distinguished decode success, failure and unavailable probe\n'
