#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p dist
stage="$(mktemp -d "$PWD/dist/notices-test.XXXXXX")"
trap 'rm -rf -- "$stage"' EXIT
python3 - <<'PY'
import pathlib
import tomllib

lock = tomllib.loads(pathlib.Path("src-tauri/Cargo.lock").read_text())
notice = pathlib.Path("THIRD-PARTY-NOTICES.md").read_text()
missing = [f'{p["name"]} {p["version"]}' for p in lock["package"] if "source" in p
           and f'| {p["name"]} | {p["version"]} |' not in notice]
assert not missing, "missing notices for " + ", ".join(missing)
PY
python3 scripts/third-party-notices.py --stage "$stage/third-party-licenses"
for name in LICENSE LICENSE-BoringSSL LICENSE-other-bits; do
    test -s "$stage"/third-party-licenses/ring-*/"$name"
done
tar -czf "$stage/notices.tar.gz" -C "$stage" third-party-licenses
tar -tzf "$stage/notices.tar.gz" | awk '/ring-[^/]+\/LICENSE($|-BoringSSL$|-other-bits$)/ {print}'
