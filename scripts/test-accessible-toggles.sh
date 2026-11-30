#!/usr/bin/env bash
# Run only as the command inside scripts/run232.sh.
set -euo pipefail
[[ "${DBUS_SESSION_BUS_ADDRESS:-}" == "unix:path=$HOME/bus" ]] || exit 97
export GTK_A11Y=atspi WF_TEST_ATSPI_TOGGLES=1
/usr/libexec/at-spi-bus-launcher --launch-immediately &
launcher=$!
registry=""
cleanup() {
    if [[ -n "$registry" ]]; then
        kill -TERM "$registry" 2>/dev/null || :
        wait "$registry" 2>/dev/null || :
    fi
    kill -TERM "$launcher" 2>/dev/null || :
    wait "$launcher" 2>/dev/null || :
}
trap cleanup EXIT
timeout 10s bash -c '
  until gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus \
    --method org.a11y.Bus.GetAddress >/dev/null 2>&1; do sleep .1; done
'
reply="$(gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus --method org.a11y.Bus.GetAddress)"
address="$(cut -d"'" -f2 <<<"$reply")"
[[ "$address" == unix:* ]]
DBUS_SESSION_BUS_ADDRESS="$address" AT_SPI_BUS_ADDRESS="$address" /usr/libexec/at-spi2-registryd &
registry=$!
export AT_SPI_BUS_ADDRESS="$address"
timeout 10s bash -c '
  until gdbus call --address "$AT_SPI_BUS_ADDRESS" --dest org.a11y.atspi.Registry \
    --object-path /org/a11y/atspi/registry --method org.freedesktop.DBus.Peer.Ping >/dev/null 2>&1; do
    sleep .1
  done
'
cargo test --release --manifest-path src-tauri/Cargo.toml --bin wayfinder-native \
    audit_mutation_0943_fallback_toggle -- --nocapture
