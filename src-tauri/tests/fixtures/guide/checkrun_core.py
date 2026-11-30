# SPDX-License-Identifier: GPL-3.0-or-later
"""Test fixture for the attached Guide card."""

from datetime import datetime
import hashlib
import json
import os
from pathlib import Path
import re
import secrets
import stat
import subprocess
import tempfile
import time


STEP = re.compile(r"^\s*(\d+)\.\s+(.*)$")


def parse(text):
    """Return (duration, [ {n, do, works, broken} ], tail)."""
    duration, steps, tail = "", [], ""
    current = None
    for line in text.splitlines():
        stripped = line.strip()
        if not stripped:
            continue
        m = STEP.match(stripped)
        if m:
            do = m.group(2)
            # A check keeps the same name for its whole life, so a reworded
            # step is still recognised as one he has already answered. It is
            # written at the end of the line and never shown to him.
            tag = ""
            tm = re.search(r"\s*\[#([a-z0-9][a-z0-9-]*)\]\s*$", do)
            if tm:
                tag, do = tm.group(1), do[:tm.start()].rstrip()
            current = {"n": m.group(1), "do": do, "tag": tag,
                       "hops": [], "works": "", "broken": ""}
            steps.append(current)
        elif current and stripped.startswith("- ") and not current["works"]:
            # A step is a list, one hop a line, the doing word on the left and
            # the thing it is done to on the right. Locked 25 September 2026: a
            # single sentence made him read the whole line before he knew where
            # to look. Written in the checklist as "- Click: the terminal icon".
            current["hops"].append(stripped[2:].strip())
        elif stripped.lower().startswith("works:") and current:
            current["works"] = stripped.split(":", 1)[1].strip()
        elif stripped.lower().startswith("broken:") and current:
            current["broken"] = stripped.split(":", 1)[1].strip()
        elif not steps and not duration:
            duration = stripped
        elif steps:
            tail = stripped
    return duration, steps, tail


def way_back(path):
    """The script that puts the app back where the test starts, if the crew
    wrote one.

    Added 25 September 2026: fixture owner clicked out of the folder he was testing in
    and had no way back to it. Every checklist now ships a way back beside it,
    named `<checklist stem>_START.sh`, and the button that runs it sits at the
    top of the window where it cannot scroll away.

    The script says in plain words where it puts him, on its own line:

        # Back to: the Test Files folder, with the window narrow.

    Returns (script path or None, that sentence or "").
    """
    script = path.with_name(path.stem + "_START.sh")
    if not script.exists():
        return None, ""
    says = ""
    try:
        for line in script.read_text().splitlines()[:20]:
            low = line.strip().lower()
            if low.startswith("# back to:"):
                says = line.split(":", 1)[1].strip()
                break
    except OSError:
        pass
    return script, says


def way_back_error(path):
    """Why this checklist may not open, or "" when its way back is in order.

    Added 25 September 2026 (round 87): a checklist opened with its way-back
    button greyed out and the owner was stranded. A checklist now refuses to
    open at all unless `<checklist stem>_START.sh` sits beside it and is
    executable, so the crew finds out before any window is shown.
    """
    script = Path(path).with_name(Path(path).stem + "_START.sh")
    if not script.is_file():
        return ("checkrun refused: no way back. Create the executable %s "
                "beside the checklist." % script.name)
    if not os.access(script, os.X_OK):
        return ("checkrun refused: %s is not executable. Run chmod +x on it."
                % script.name)
    return ""


BACK_RECEIPT_SCHEMA = "checkrun-back/1"


BACK_TIMEOUT = 20.0


def run_way_back(script, nonce=None, timeout=BACK_TIMEOUT):
    """Run one Back companion and accept only its nonce-bound proof.

    The companion receives ``CHECKRUN_BACK_NONCE`` and must print exactly one
    JSON object: ``{"schema":"checkrun-back/1","nonce":"...",
    "restored":true}``.  A process exit alone never means the start was
    restored.
    """
    nonce = nonce or secrets.token_hex(16)
    env = os.environ.copy()
    env["CHECKRUN_BACK_NONCE"] = nonce
    try:
        done = subprocess.run(
            ["bash", str(script)], stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
            timeout=timeout, env=env, start_new_session=True,
        )
    except subprocess.TimeoutExpired:
        return {"ok": False,
                "error": "The way back took too long and was stopped."}
    except OSError as e:
        return {"ok": False, "error": "The way back would not run: %s." % e}
    if done.returncode != 0:
        errors = done.stderr.splitlines()
        prefix = "CHECKRUN_BACK_ERROR: "
        if len(errors) == 1 and errors[0].startswith(prefix) \
                and 0 < len(errors[0][len(prefix):]) <= 300:
            return {"ok": False, "error": errors[0][len(prefix):]}
        return {"ok": False,
                "error": "The way back failed with exit code %d." % done.returncode}
    lines = done.stdout.splitlines()
    if len(lines) != 1:
        return {"ok": False,
                "error": "The way back did not prove that the start was restored."}
    try:
        receipt = json.loads(lines[0])
    except (TypeError, ValueError):
        receipt = None
    expected = {"schema": BACK_RECEIPT_SCHEMA, "nonce": nonce,
                "restored": True}
    if receipt != expected:
        return {"ok": False,
                "error": "The way back did not prove that the start was restored."}
    return {"ok": True, "back_receipt": receipt}


def format_error(path):
    """Why this checklist may not open, or "" when every step is in the list
    format.

    Added 27 September 2026. The locked format is in
    `~/agent-docs/Agent crew - test checklist format.md`: the numbered line is
    the OUTCOME, then one hop a line as "Doing word: the thing". Cards kept
    drifting back into paragraphs and reaching him anyway, because nothing
    checked. Now the window refuses to open and the crew is told which step and
    why, before he ever sees it.
    """
    try:
        _, steps, _ = parse(Path(path).read_text())
    except OSError as e:
        return "checkrun refused: could not read the checklist: %s" % e

    bad = []
    for step in steps:
        n, do, hops = step["n"], step["do"], step.get("hops", [])
        if not hops:
            bad.append("step %s has no hops. Put the route on its own lines as "
                       "\"Doing word: the thing\", and leave the numbered line "
                       "saying only the outcome." % n)
            continue
        if len(hops) > 4:
            bad.append("step %s has %d hops. Four is the limit; more than that "
                       "is two steps." % (n, len(hops)))
        for hop in hops:
            if ":" not in hop:
                bad.append("step %s hop %r is not \"Doing word: the thing\"." % (n, hop))
            low = hop.lower()
            if "do not" in low or "don't" in low or low.startswith("avoid"):
                bad.append("step %s hop %r tells him what NOT to do. A hop says "
                           "the one thing to DO." % (n, hop))
        low = do.lower()
        if ", then " in low or low.count(" then ") or len(do) > 90:
            bad.append("step %s numbered line is a route, not an outcome: %r" % (n, do))
    if not bad:
        return ""
    return ("checkrun refused: %s is not in the locked list format.\n  - %s\n"
            "The format is in ~/agent-docs/Agent crew - test checklist format.md. "
            "Rewrite the card, then open it again."
            % (Path(path).name, "\n  - ".join(bad)))


LOCAL_TAG = "take-me-back-start"


VERDICTS = ("Worked", "Broken", "Skipped")


SCHEMA = "checkrun-card/1"


def hop_rows(step):
    """Hops as [VERB, rest] pairs, the same split head_html draws."""
    rows = []
    for hop in step.get("hops", []):
        verb, _, rest = hop.partition(":")
        if not rest:
            verb, rest = "DO", hop
        rows.append([verb.strip().upper(), rest.strip()])
    return rows


def copy_phrases(step):
    return re.findall(r"[“\"]([^”\"]+)[”\"]", step["do"])


def parse_progress(text, steps):
    """{n: {"verdict": str|None, "notes": str}} from a Save-for-later file."""
    known = {s["n"] for s in steps}
    out, current = {}, None
    for line in text.splitlines():
        m = re.match(r"^(\d+)\.\s+([A-Z]+)\s+—", line)
        if m:
            current = m.group(1) if m.group(1) in known else None
            if current:
                v = m.group(2).capitalize()
                out[current] = {"verdict": v if v in VERDICTS else None,
                                "notes": ""}
            continue
        if current and line.startswith("     "):
            old = out[current]["notes"]
            out[current]["notes"] = (old + "\n" if old else "") + line[5:]
    return out


def session_payload(path, guided=True, crew=None):
    """Everything an app-owned card needs, computed from the checklist and
    the fixture checklist's saved progress."""
    path = Path(path)
    raw = path.read_text()
    duration, steps, tail = parse(raw)
    script, says = way_back(path)
    notice = ""
    progress = path.with_name(path.stem + "_PROGRESS.md")
    saved = (parse_progress(progress.read_text(), steps)
             if progress.exists() else {})
    out_steps = []
    for s in steps:
        tag = s.get("tag", "")
        out_steps.append({
            "n": s["n"], "do": s["do"], "tag": tag,
            "hops": hop_rows(s), "works": s["works"], "broken": s["broken"],
            "copy": copy_phrases(s),
            "already": "",
        })
    return {
        "schema": SCHEMA,
        "title": "CHECKRUN " + path.stem,
        "checklist": {"path": str(path),
                      "sha256": hashlib.sha256(path.read_bytes()).hexdigest()},
        "duration": duration, "tail": tail, "guided": bool(guided),
        "local_tag": LOCAL_TAG,
        "way_back": {"available": script is not None,
                     "says": says or ("Puts the app back where step 1 "
                                      "begins." if script else
                                      "No way back was set up for this "
                                      "checklist. Tell the crew.")},
        "notice": notice,
        "steps": out_steps,
        "saved": saved,
        "answers_path": str(path.with_name(path.stem + "_ANSWERS.md")),
        "progress_path": str(progress),
        "shots_dir": str(path.with_name(path.stem + "_SHOTS")),
    }


def _atomic_text(path, text):
    """Whole-file write beside the target, moved into place; no temp left."""
    path = Path(path)
    fd, tmp = tempfile.mkstemp(dir=path.parent, prefix=path.name + ".tmp")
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


def answers_text(path, steps, results):
    """The canonical `_ANSWERS.md` body (format locked with the Qt card)."""
    by_n = {r["n"]: r for r in results}
    lines = ["Answers — %s" % Path(path).stem,
             datetime.now().strftime("%Y-%m-%d %H:%M"), ""]
    broken = []
    for s in steps:
        r = by_n[s["n"]]
        lines.append("%s. %s — %s" % (s["n"], r["verdict"].upper(), s["do"]))
        notes = (r.get("notes") or "").strip()
        if notes:
            lines.append("   Note:")
            for note_line in notes.splitlines():
                lines.append("     " + note_line)
        for shot in r.get("shots", []):
            lines.append("   screenshot: %s" % shot)
        if r["verdict"] == "Broken":
            broken.append(s["n"])
    lines += ["", "Broken steps: " + (", ".join(broken) if broken else "none")]
    return "\n".join(lines) + "\n", broken


def progress_text(path, steps, results):
    by_n = {r["n"]: r for r in results}
    lines = ["Progress — %s" % Path(path).stem,
             datetime.now().strftime("%Y-%m-%d %H:%M"), ""]
    done = 0
    for s in steps:
        r = by_n.get(s["n"], {})
        if r.get("verdict") in VERDICTS:
            done += 1
            verdict = r["verdict"].upper()
        else:
            verdict = "UNANSWERED"
        lines.append("%s. %s — %s" % (s["n"], verdict, s["do"]))
        notes = (r.get("notes") or "").strip()
        if notes:
            lines.append("   Note:")
            for note_line in notes.splitlines():
                lines.append("     " + note_line)
    return "\n".join(lines) + "\n", done


def validate_results(steps, results, allow_missing=False):
    """Reason the results are not acceptable, or "". Never invents a verdict."""
    if not isinstance(results, list):
        return "results is not a list"
    by_n = {}
    for r in results:
        if not isinstance(r, dict) or r.get("n") in by_n:
            return "malformed or duplicate result"
        by_n[r.get("n")] = r
    want = [s["n"] for s in steps]
    if set(by_n) - set(want):
        return "result for an unknown step"
    for n in want:
        r = by_n.get(n)
        if r is None:
            if not allow_missing:
                return "step %s has no result" % n
            continue
        if r.get("verdict") not in VERDICTS + ((None,) if allow_missing else ()):
            return "step %s has no verdict" % n
    return ""


def write_answers(path, results, crew=None, handoff=False):
    """Write the fixture answers to `<name>_ANSWERS.md`. Returns
    the reply dict {ok, answers_path, sha256, error}. Nothing is logged or
    handed off unless the answers file is on disk and reads back identical."""
    path = Path(path)
    _, steps, _ = parse(path.read_text())
    why = validate_results(steps, results)
    if why:
        return {"ok": False, "error": why}
    out = path.with_name(path.stem + "_ANSWERS.md")
    body, broken = answers_text(path, steps, results)
    try:
        _atomic_text(out, body)
        if out.read_text() != body:
            return {"ok": False, "error": "answers file did not read back"}
    except OSError as e:
        return {"ok": False, "error": "could not write answers: %s" % e}
    return {"ok": True, "answers_path": str(out),
            "sha256": hashlib.sha256(body.encode()).hexdigest(),
            "broken": broken}


def save_progress(path, results):
    path = Path(path)
    _, steps, _ = parse(path.read_text())
    why = validate_results(steps, results, allow_missing=True)
    if why:
        return {"ok": False, "error": why}
    out = path.with_name(path.stem + "_PROGRESS.md")
    body, done = progress_text(path, steps, results)
    try:
        _atomic_text(out, body)
        if out.read_text() != body:
            return {"ok": False, "error": "progress file did not read back"}
    except OSError as e:
        return {"ok": False, "error": "could not save progress: %s" % e}
    return {"ok": True, "answers_path": str(out),
            "sha256": hashlib.sha256(body.encode()).hexdigest(), "done": done}


def serve_attached(descriptor_path, checklist, wait_app=20.0, overall=None,
                   handoff=False, poll=0.05, clock=None, sleep=None):
    """Give the verified app the session payload, then answer its requests with
    the canonical writers. Returns (exit code, message). 0 = submitted or saved.

    An open owner sitting has no elapsed expiry: once the app has verified this
    waits until Submit/Save succeeds, the sitting is refused/abandoned, the
    app's identity stops verifying, or the process is signalled. `overall` is
    only a finite test seam (None = unbounded, the production call), and
    `clock`/`sleep` are injected by tests; startup verification (`wait_app`)
    is always bounded.
    """
    import time
    import guide_sitting as gs
    descriptor_path, checklist = Path(descriptor_path), Path(checklist)
    end = time.monotonic() + wait_app
    while True:
        ok, why = gs.verify_descriptor(descriptor_path)
        if ok:
            break
        if time.monotonic() > end:
            return 2, "no verified guide app for this sitting: %s" % why
        time.sleep(poll)
    payload = session_payload(checklist, guided=True)
    ident = payload["checklist"]
    desc, _ = gs.load_descriptor(descriptor_path)
    session = gs.side_path(descriptor_path, "session")
    gs._atomic_write(session, json.dumps(payload))
    now = clock or time.monotonic
    pause = sleep or time.sleep
    seen = set()
    deadline = None if overall is None else now() + overall
    try:
        while deadline is None or now() < deadline:
            pause(poll)
            try:
                rec = json.loads(gs.sitting_path(descriptor_path).read_text())
            except (OSError, ValueError):
                rec = {}
            if rec.get("lifecycle") in ("refused", "abandoned") \
                    or rec.get("outcome") == "abandoned":
                return 4, "sitting %s: %s" % (rec["lifecycle"], rec.get("error", ""))
            ok, why = gs.verify_descriptor(descriptor_path, checklist=ident)
            if not ok:
                return 3, "sitting no longer verifies: %s" % why
            try:
                req = json.loads(gs.side_path(descriptor_path, "request").read_text())
            except (OSError, ValueError):
                continue
            nonce = req.get("nonce") if isinstance(req, dict) else None
            if not nonce or nonce in seen:
                continue
            seen.add(nonce)
            reply = handle_request(req, desc["token"], ident, handoff)
            reply["nonce"] = nonce
            gs._atomic_write(gs.side_path(descriptor_path, "reply"),
                             json.dumps(reply))
            if reply["ok"] and req.get("action") in ("submit", "save"):
                return 0, req["action"]
        return 5, "sitting timed out"
    finally:
        try:
            session.unlink()
        except OSError:
            pass


def handle_request(req, token, ident, handoff=False):
    if req.get("token") != token:
        return {"ok": False, "error": "request token does not match the sitting"}
    if req.get("checklist") != ident:
        return {"ok": False, "error": "request names a different checklist"}
    if hashlib.sha256(Path(ident["path"]).read_bytes()).hexdigest() != ident["sha256"]:
        return {"ok": False, "error": "checklist changed since the sitting opened"}
    action = req.get("action")
    if action == "submit":
        return write_answers(ident["path"], req.get("results"), handoff=handoff)
    if action == "save":
        return save_progress(ident["path"], req.get("results"))
    if action == "back":
        script, _ = way_back(Path(ident["path"]))
        if script is None:
            return {"ok": False, "error": "no way back for this checklist"}
        saved = save_progress(ident["path"], req.get("results"))
        if not saved["ok"]:
            return {"ok": False,
                    "error": ("The current answers could not be saved: %s. "
                              "This card and app are still open; nothing else changed."
                              % saved["error"])}
        result = run_way_back(script, req.get("nonce"))
        if not result["ok"] and result["error"] != (
                "Starting over is not available yet. Your answers are "
                "saved, and this card and the app are still open."):
            result["error"] += (" Your answers were saved; this card and app "
                                "are still open.")
        return result
    return {"ok": False, "error": "unknown action"}
