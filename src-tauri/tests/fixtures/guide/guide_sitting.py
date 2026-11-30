# SPDX-License-Identifier: GPL-3.0-or-later
"""Test fixture for the attached Guide card."""

import hashlib
import json
import os
from pathlib import Path
import stat
import secrets
import sys


def sitting_path(descriptor_path):
    p = Path(descriptor_path)
    return p.with_name(p.name + ".sitting")


def side_path(descriptor_path, ext):
    p = Path(descriptor_path)
    return p.with_name(p.name + "." + ext)


def _atomic_write(path, text):
    """Write `text` to `path` mode 0600 so a reader never sees a half file."""
    path = Path(path)
    tmp = path.with_name(path.name + ".tmp%d" % os.getpid())
    fd = os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    try:
        with os.fdopen(fd, "w") as f:
            f.write(text)
            f.flush()
            os.fsync(f.fileno())
        os.replace(tmp, path)
    except BaseException:
        try:
            os.unlink(tmp)
        except OSError:
            pass
        raise


def checklist_sha256(path):
    try:
        return hashlib.sha256(Path(path).read_bytes()).hexdigest()
    except OSError:
        return None


def file_sha256(path):
    return checklist_sha256(path)


def proc_exe_sha256(pid):
    try:
        with open("/proc/%s/exe" % pid, "rb") as f:
            return hashlib.sha256(f.read()).hexdigest()
    except OSError:
        return None


def proc_start_time(pid):
    try:
        text = Path("/proc/%s/stat" % pid).read_text()
    except OSError:
        return None
    rest = text.rsplit(")", 1)[-1].split()
    return rest[19] if len(rest) > 19 else None


def load_descriptor(path):
    """(descriptor, reason). Mode 0600, JSON, token and request_path present."""
    import stat
    path = Path(path)
    try:
        mode = stat.S_IMODE(path.stat().st_mode)
        if mode != 0o600:
            return None, "descriptor %s is mode %s, not 0600" % (path, oct(mode))
        data = json.loads(path.read_text())
    except (OSError, ValueError) as e:
        return None, "could not read descriptor %s: %s" % (path, e)
    if (not isinstance(data, dict) or not data.get("token")
            or not data.get("request_path")):
        return None, "descriptor %s is missing token/request_path" % path
    return data, ""


def _valid_transaction_object(transaction):
    """(ok, reason). The exact `_TRANSACTION_FIELDS` key set, nonempty
    strings for every field except `pid` (a positive, non-bool int).
    Named refusal only — never indexes `transaction` before this passes."""
    if not isinstance(transaction, dict) or set(transaction.keys()) != set(_TRANSACTION_FIELDS):
        return False, "transaction object has an unexpected field set"
    pid = transaction["pid"]
    if isinstance(pid, bool) or not isinstance(pid, int) or pid <= 0:
        return False, "transaction.pid malformed"
    for key in ("nonce", "application_id", "start_time", "exe", "exe_sha256"):
        v = transaction[key]
        if not isinstance(v, str) or not v:
            return False, "transaction.%s malformed" % key
    return True, ""


def verify_descriptor(descriptor_path, request_path=None, checklist=None,
                      window_token=None, transaction=None):
    """(ok, reason). True only when: the descriptor is 0600 with the exact
    token and request_path; the ack has the same token, request_path and
    guide_marker; its pid is alive with the same start_time, executable path
    and re-hashed executable; the checklist (when given as {path, sha256}) is
    byte-identical to what the sitting opened; and (when given) the claiming
    window's token equals the descriptor's token.

    `transaction`, when given, is
    `{"nonce", "application_id", "pid", "start_time", "exe", "exe_sha256"}`
    — the caller's own independently re-verified replacement pidfd identity.
    It is validated by name (exact key set, typed/nonempty values) before
    any field of it is indexed, so a malformed caller object fails closed
    with `(False, reason)` rather than `KeyError`/`TypeError`. Once valid,
    it additionally requires: the descriptor's own nonce/application_id
    equal `transaction`'s; the ack's exact field set is exactly the ordinary
    seven fields plus `nonce`/`application_id` (no more, no fewer); the ack's
    nonce/application_id equal `transaction`'s; and the ack's
    pid/start_time/exe/exe_sha256 equal `transaction`'s own values, not just
    the live `/proc` re-check already done above for the ordinary case."""
    if transaction is not None:
        ok, why = _valid_transaction_object(transaction)
        if not ok:
            return False, why
    d, why = load_descriptor(descriptor_path)
    if d is None:
        return False, why
    if request_path is not None and str(request_path) != d["request_path"]:
        return False, "request_path does not match this sitting's descriptor"
    if window_token is not None and window_token != d["token"]:
        return False, "the window's token does not match the descriptor"
    try:
        ack = json.loads(side_path(descriptor_path, "ack").read_text())
    except (OSError, ValueError):
        return False, "no readable ack"
    if not isinstance(ack, dict):
        return False, "ack is not an object"
    if ack.get("token") != d["token"]:
        return False, "ack token does not match this sitting's descriptor"
    if ack.get("request_path") != d["request_path"]:
        return False, "ack request_path does not match the descriptor"
    if ack.get("guide_marker") is not True:
        return False, "ack is missing guide_marker"
    pid = ack.get("pid")
    if not isinstance(pid, int) or not Path("/proc/%d" % pid).is_dir():
        return False, "pid %s in the ack is not alive" % pid
    if proc_start_time(pid) != ack.get("start_time") or ack.get("start_time") is None:
        return False, "start_time mismatch: pid was reused since the ack"
    try:
        exe = os.readlink("/proc/%d/exe" % pid)
    except OSError:
        return False, "cannot read the live executable"
    if not ack.get("exe") or os.path.realpath(ack["exe"]) != os.path.realpath(exe):
        return False, "executable path mismatch"
    live = proc_exe_sha256(pid)
    if live is None or live != ack.get("exe_sha256"):
        return False, "exe hash mismatch: not the process that wrote the ack"
    if checklist is not None:
        if checklist_sha256(checklist["path"]) != checklist["sha256"] \
                or checklist["sha256"] is None:
            return False, "checklist identity changed"
    if transaction is not None:
        if (d.get("nonce") != transaction["nonce"]
                or d.get("application_id") != transaction["application_id"]):
            return False, "descriptor nonce/application_id does not match the transaction"
        expected_fields = {
            "token", "request_path", "pid", "start_time", "exe", "exe_sha256",
            "guide_marker", "nonce", "application_id"}
        if set(ack.keys()) != expected_fields:
            return False, "transaction ack has an unexpected field set"
        if (ack.get("nonce") != transaction["nonce"]
                or ack.get("application_id") != transaction["application_id"]):
            return False, "ack nonce/application_id does not match the transaction"
        for key in ("pid", "start_time", "exe_sha256"):
            if ack.get(key) != transaction[key]:
                return False, "ack %s does not match the launched replacement" % key
        if os.path.realpath(ack["exe"]) != os.path.realpath(transaction["exe"]):
            return False, "ack exe does not match the launched replacement"
    return True, ""


def main(argv):
    """`guide_sitting.py verify DESCRIPTOR [--request-path P] [--checklist P
    --sha S] [--window-token T]` — the one verifier, for non-Python apps."""
    import argparse
    ap = argparse.ArgumentParser()
    ap.add_argument("cmd", choices=["verify"])
    ap.add_argument("descriptor")
    ap.add_argument("--request-path")
    ap.add_argument("--checklist")
    ap.add_argument("--sha")
    ap.add_argument("--window-token")
    a = ap.parse_args(argv)
    cl = {"path": a.checklist, "sha256": a.sha} if a.checklist else None
    ok, why = verify_descriptor(a.descriptor, a.request_path, cl, a.window_token)
    print(json.dumps({"ok": ok, "reason": why}))
    return 0 if ok else 1

if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
