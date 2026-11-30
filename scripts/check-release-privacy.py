"""Check all staged files for caller-supplied private strings, including PNG metadata."""

import argparse
from pathlib import Path
import struct
import sys
import zlib


def png_text(data):
    if not data.startswith(b"\x89PNG\r\n\x1a\n"):
        return
    offset = 8
    while offset + 12 <= len(data):
        size, kind = struct.unpack_from(">I4s", data, offset)
        chunk = data[offset + 8:offset + 8 + size]
        offset += size + 12
        if kind == b"IEND":
            return
        if kind == b"zTXt":
            yield chunk.split(b"\0", 1)[0]
            zipped = chunk.split(b"\0", 1)[1][1:]
        elif kind == b"iTXt":
            name, rest = chunk.split(b"\0", 1)
            yield name
            _, _, payload = rest[2:].split(b"\0", 2)
            if rest[0] == 0:
                yield payload
                continue
            zipped = payload
        else:
            continue
        inflater = zlib.decompressobj()
        text = inflater.decompress(zipped, 1024 * 1024)
        if not inflater.eof:
            raise ValueError("incomplete or oversized compressed PNG metadata")
        yield text


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("stage", type=Path)
parser.add_argument("probes", type=Path, help="one private search string per line")
args = parser.parse_args()
try:
    probes = [s.strip().casefold() for s in args.probes.read_text().splitlines() if s.strip()]
    if not probes:
        sys.exit("no private search strings supplied")
    needles = [probe.encode(codec) for probe in probes for codec in ("utf-8", "utf-16-le", "utf-16-be")]
    failed = False
    for path in sorted(args.stage.rglob("*")):
        label = str(path.relative_to(args.stage)).casefold()
        if path.is_symlink():
            sys.exit("refusing to package a staged symbolic link")
        if any(probe in label for probe in probes):
            print("private identifier matched in a staged filename", file=sys.stderr)
            failed = True
        if not path.is_file():
            continue
        data = path.read_bytes()
        if any(needle in block.lower() for block in (data, *png_text(data)) for needle in needles):
            print(f"private identifier matched in staged file {path.name!r}" if not any(
                probe in label for probe in probes
            ) else "private identifier matched in staged file contents", file=sys.stderr)
            failed = True
    if failed:
        sys.exit(1)
except (OSError, ValueError, IndexError, struct.error, zlib.error) as exc:
    sys.exit(f"could not scan staged output ({type(exc).__name__})")
print("staged files and PNG metadata passed the privacy scan")
