#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p dist
fixture="$(mktemp -d "$PWD/dist/privacy-test.XXXXXX")"
trap 'rm -rf -- "$fixture"' EXIT
mkdir "$fixture/stage"
printf 'fixture-account-identifier\n' >"$fixture/probes"
check() {
    if [[ -f scripts/check-release-privacy.py ]]; then
        python3 scripts/check-release-privacy.py "$fixture/stage" "$fixture/probes"
    fi
}
printf 'ordinary non-private content\n' >"$fixture/stage/doc.txt"
check
printf 'Fixture-Account-Identifier\n' >>"$fixture/stage/doc.txt"
if check; then echo "private identifier in staged text was accepted"; exit 1; fi
printf 'ordinary non-private content\n' >"$fixture/stage/doc.txt"
python3 - "$fixture/stage/asset.png" <<'PY'
import pathlib
import struct
import sys
import zlib

def chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

pathlib.Path(sys.argv[1]).write_bytes(
    b"\x89PNG\r\n\x1a\n" + chunk(b"zTXt", b"Author\0\0" + zlib.compress(b"fixture-account-identifier"))
    + chunk(b"IEND", b"")
)
PY
if check; then echo "private metadata was accepted"; exit 1; fi
