"""Verify the archive already staged for release against the manifest and checksums."""

import argparse
import hashlib
import json
from pathlib import Path
import sys


def check(archive, manifest, checksums):
    expected = json.loads(manifest.read_text())
    with archive.open("rb") as source:
        digest = hashlib.file_digest(source, "sha256").hexdigest()
        size = source.tell()
    if size != expected["size"] or digest != expected["sha256"].lower():
        return "staged archive size or SHA-256 does not match the manifest"

    matches = []
    for line in checksums.read_text().splitlines():
        checksum, sep, name = line.partition(" ")
        if sep and name.lstrip(" *") == archive.name:
            matches.append(checksum.lower())
    if matches != [digest]:
        return "staged checksum file must have exactly one matching archive digest"
    return None


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("archive", type=Path)
parser.add_argument("manifest", type=Path)
parser.add_argument("checksums", type=Path)
args = parser.parse_args()
try:
    failure = check(args.archive, args.manifest, args.checksums)
except (OSError, ValueError, KeyError, TypeError, AttributeError) as exc:
    sys.exit(f"cannot check the release payload: {exc}")
if failure:
    sys.exit(failure)
print("staged archive size and SHA-256 match the manifest and checksum file")
