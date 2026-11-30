#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
case "${1:-}" in
    history)
        history() {
            if [[ -f scripts/check-release-history.sh ]]; then
                bash scripts/check-release-history.sh "$@"
            fi
        }
        commit="$(git rev-parse HEAD)"
        history "$commit^" "$commit"
        if history "$commit^^" "$commit"; then
            echo "a two-commit release was accepted"
            exit 1
        fi
        ;;
    assets)
        mkdir -p dist
        receipt="$(mktemp "$PWD/dist/asset-receipt.XXXXXX")"
        trap 'rm -f "$receipt"' EXIT
        archive=wayfinder-fixture-x86_64-linux.tar.gz
        assets() {
            if [[ -f scripts/check-release-assets.py ]]; then
                python3 scripts/check-release-assets.py "$archive" "$receipt"
            fi
        }
        printf '{"assets":[{"name":"%s"},{"name":"SHA256SUMS.txt"}]}\n' "$archive" >"$receipt"
        assets
        printf '{"assets":[{"name":"%s"},{"name":"SHA256SUMS"}]}\n' "$archive" >"$receipt"
        if assets; then
            echo "a checksum asset with the historical name was accepted"
            exit 1
        fi
        ;;
    *) exit 2 ;;
esac
