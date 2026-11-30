#!/usr/bin/env bash
# The private HOME also holds temporary Cargo targets for portal picker tests.
set -euo pipefail
here="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
scratch="$(mktemp -d "${1:?pass an absolute scratch parent}/r232.XXXXXX")"
trap 'rmdir -- "$scratch"' EXIT
WF_RUN232_SCRATCH_ROOT="$scratch" "$here/run232.sh" -- bash -eu -c '
  scratch="$WF_RUN232_SCRATCH_ROOT"
  case "$HOME" in
    "$scratch"/wf-home232-??????) ;;
    *) echo "private runner HOME is outside the requested scratch root" >&2; exit 1 ;;
  esac
  [[ "$DBUS_SESSION_BUS_ADDRESS" == "unix:path=$HOME/bus" ]]
'
echo "private runner HOME and bus stayed in the requested scratch root"
