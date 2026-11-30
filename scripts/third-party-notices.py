#!/usr/bin/env python3
"""Regenerates the crate table in THIRD-PARTY-NOTICES.md from Cargo.lock.

The licence of each crate is read from the copy in the local cargo registry,
so nothing is guessed and nothing is fetched. Run it after any dependency
change:

    python3 scripts/third-party-notices.py

Only the crate table is rewritten; everything above it is left alone.

SPDX-License-Identifier: GPL-3.0-or-later
"""
import argparse
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tomllib

root = pathlib.Path(__file__).resolve().parent.parent

notices = root / "THIRD-PARTY-NOTICES.md"
registry = pathlib.Path(os.environ.get("CARGO_HOME", pathlib.Path.home() / ".cargo")) / "registry/src"
lock = tomllib.loads((root / "src-tauri/Cargo.lock").read_text())
crates = sorted((p["name"], p["version"]) for p in lock["package"] if "source" in p)

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--check", action="store_true", help="verify the committed inventory")
parser.add_argument("--stage", type=pathlib.Path, help="copy upstream notices for this Linux target")
parser.add_argument("--target", default=f"{os.uname().machine}-unknown-linux-gnu")
args = parser.parse_args()

# These target-specific packages may not be extracted on Linux. Their
# expressions are copied from their published Cargo manifests.
known = {"wasi": "Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT"}
rows = []
for name, version in crates:
    manifests = sorted(registry.glob(f"*/{name}-{version}/Cargo.toml"))
    if manifests:
        package = tomllib.loads(manifests[0].read_text())["package"]
        license_expression = package.get("license")
        if not license_expression and "license-file" in package:
            license_expression = "see the crate's own licence file"
    elif name.startswith("windows_") or name in ("windows-sys", "windows-targets"):
        license_expression = "MIT OR Apache-2.0"
    else:
        license_expression = known.get(name)
    if not license_expression:
        sys.exit(f"Could not determine licence for {name} {version}")
    rows.append(f"| {name} | {version} | {license_expression} |")

table = [
    f"## Rust crates in Cargo.lock ({len(rows)})",
    "",
    "The archive includes upstream licence and notice files for its Linux dependencies.",
    "",
    "| Crate | Version | Licence |",
    "| --- | --- | --- |",
    *rows,
    "",
]
text = notices.read_text()
head = text[:text.index("## Rust crates")]
expected = head + "\n".join(table)
if args.check or args.stage:
    if text != expected:
        sys.exit("THIRD-PARTY-NOTICES.md does not match the locked dependency inventory")
else:
    notices.write_text(expected)

if args.stage:
    command = [
        "cargo", "metadata", "--offline", "--locked", "--format-version", "1",
        "--manifest-path", str(root / "src-tauri/Cargo.toml"),
        "--filter-platform", args.target,
    ]
    graph = json.loads(subprocess.check_output(command))
    app = graph["resolve"]["root"]
    packages = {package["id"]: package for package in graph["packages"]}
    for node in graph["resolve"]["nodes"]:
        if node["id"] == app:
            continue
        package = packages[node["id"]]
        source = pathlib.Path(package["manifest_path"]).parent
        dest = args.stage / f'{package["name"]}-{package["version"]}'
        paths = {
            path for path in source.rglob("*")
            if path.is_file() and not path.is_symlink()
            and re.match(r"^(?:LICENSE|LICENCE|COPYING|COPYRIGHT|NOTICE)(?:[._-]|$)", path.name, re.I)
        }
        explicit = package.get("license_file")
        if explicit:
            paths.add(source / explicit)
        for path in paths:
            copy = dest / path.relative_to(source)
            copy.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, copy)
    # ring's parent notice refers to both additional licence files.
    for filename in ("LICENSE", "LICENSE-BoringSSL", "LICENSE-other-bits"):
        ring = next(package for package in packages.values() if package["name"] == "ring")
        if not (args.stage / f'ring-{ring["version"]}' / filename).is_file():
            sys.exit(f"Missing required ring file {filename}")

print(f"{len(rows)} locked crate licences {'verified' if args.check or args.stage else 'written'}")
