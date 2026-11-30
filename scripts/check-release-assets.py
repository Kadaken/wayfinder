"""Check the exact GitHub asset names from a staged list or release receipt."""

import argparse
import json
from pathlib import Path
import sys

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("archive", help="versioned archive filename")
parser.add_argument("receipt", type=Path, help="JSON from gh release view --json assets")
args = parser.parse_args()

try:
    names = [asset["name"] for asset in json.loads(args.receipt.read_text())["assets"]]
except (OSError, ValueError, TypeError, KeyError) as exc:
    sys.exit(f"cannot read asset names: {exc}")
for expected in (args.archive, "SHA256SUMS.txt"):
    if names.count(expected) != 1:
        sys.exit(f"expected exactly one GitHub release asset named {expected}")
print("GitHub release archive and SHA256SUMS.txt names match")
