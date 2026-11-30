# Reporting a security problem

Wayfinder is beta software, and one half of it is a **portal backend**: a
service that any program on your machine can send requests to over D-Bus, and
that hands file paths back to whoever asked. That is the part worth attacking,
and the part I most want to hear about.

## How to report

**Please do not open a public issue for a security problem.**

1. [Open a private security advisory](https://github.com/Kadaken/wayfinder/security/advisories/new)
   — GitHub's own form, visible only to the maintainer.
2. Or email **support@kadaken.com** with `Wayfinder security` in the subject.

I will confirm I have read it, and tell you what I intend to do about it and
roughly when. If I disagree that something is a security problem, I will say so
and say why rather than leave you waiting.

## What is in scope

- Anything that makes the portal backend hand an app a path the person never
  chose, or a path outside the folder they were looking at.
- Anything that makes Wayfinder read, write, move or delete a file the person
  did not point it at — including through a symbolic link, a hard link, or a
  crafted archive entry.
- Anything a filename, an archive member name, a network share label or a
  D-Bus argument can do that it should not: shell injection, path traversal,
  a crash that is reachable from a hostile input.
- Anything that leaves the picker's answer file, or its folder, readable by
  another user.
- Anything that leaks a path out of a folder the person has told Wayfinder to
  keep out of recent lists.

## What is out of scope

- Crashes that need you to already be able to run code as that user.
- Bugs in GTK, GStreamer, zbus or any other dependency — report those upstream,
  but do tell me if Wayfinder's use of them is what makes the bug reachable.
- Missing hardening that no input can reach. Say it anyway, as an ordinary
  issue; it is just not an advisory.

## What I have and have not checked myself

As of 0.9.43: `cargo audit` reports no vulnerable dependency, and the refusals
above all have tests behind them. What follows is everything in the release
audit that is reasoned about but **not measured**. It is here, in the file that
ships, because a gap nobody wrote down is a gap nobody fixes. One item that
used to be on this list is now measured: two clean builds of the release
source produce byte-identical programs (checked again for 0.9.30).

1. **The hostile run at the file dialog covers one session's worth of input.**
   For 0.9.37 the release audit fired 85 hostile requests at the portal
   backend on a private bus: malformed byte arrays, a `current_name` of
   `../../.bashrc`, symlinks out of the chosen folder, absurd lengths, control
   characters and right-to-left overrides, wrong-typed options, and `Close()`
   while a request was open. Nothing crashed, and no path was handed back that
   the request or the picker did not name. Two weaknesses it found are fixed
   in 0.9.38 (wrong-typed options were read as "no"; the picker's done marker
   was read without a size limit). It was a fixed list, not a fuzzer: inputs outside
   that list have not been tried.
2. **Unsafe code per dependency is not counted.** The repository's own `unsafe`
   lines are counted by the audit script, but `cargo geiger` failed three times
   on crate sources that were never extracted, so the dependency tree's own
   count is unknown.
3. **Disk full and a volume unplugged mid-operation are not staged.** Both need
   a filesystem this audit cannot create without root. Permission denied and a
   folder of 100,000 entries are tested; these two are not.
4. **Contrast is computed, not measured.** The ratios come from the WCAG
   formula applied to the stylesheet's own colours, against the darkest
   background. They have not been measured on a screen, and lighter surfaces
   -- a hovered or selected row -- are not covered.
5. **Eject and unmount are tested with stand-in commands only.** The decision
   is tested: a failed unmount or a failed partition listing never powers the
   drive off, and both are refused while a transfer runs. The real `udisksctl`
   calls against a real USB drive are not part of any automated run.
6. **Previews hand files you did not make to outside tools.** LibreOffice,
   Ghostscript, ImageMagick, `pdftoppm`, 7-Zip, `unar`, `xz`, `ffmpeg`,
   GStreamer and Ruffle read the file to draw a preview or list an archive.
   Since 0.9.30, LibreOffice, Ghostscript and ImageMagick run with no network
   (a private network namespace via `unshare`), Ghostscript with `-dSAFER`,
   and ImageMagick with memory and time limits. None of them is otherwise
   sandboxed: each can still read any file you can. No hostile document,
   picture, archive or video has been fired at them.
7. **The no-network rule needs user namespaces.** Where unprivileged user
   namespaces are switched off, those previews still run, with network, and
   Wayfinder does not say so on screen.
8. **The PS2 drive row is proven on one machine only.** Reading a PS2-format
   hard drive was checked against one real drive. Other drives, and damaged
   ones, are not covered.
9. **Filenames that are not valid UTF-8 are not tested end to end.** Linux
   allows them; the program converts paths to text for display in hundreds of
   places. Whether every one of those survives the round trip is unknown.
10. **One command cannot run the whole suite.** Rust's test harness gives every
   test its own thread, and GTK refuses to start twice, so the GTK suite has to
   be run on its own. Both runs are reported in the release audit; a single
   `cargo test --bins` cannot pass by construction.

11. **Two previews are Wayfinder's own parsers.** Windows shortcuts (`.lnk`)
   and Outlook messages (`.msg`) are read by Wayfinder's own code, not an
   outside tool, so a damaged or hostile file reaches Wayfinder itself. Both
   read at most a fixed size (1 MiB and 64 MiB), check every offset, and turn a
   damaged file into an error message; damaged-file tests cover that. No
   hostile-file run or fuzzer has been fired at them.

12. **Archive extraction is locked, previews are not.** Since 0.9.38, Extract
   Here and Extract All run 7-Zip, `unar` or `tar` into a private staging
   folder that the tool can write to and nothing else (Landlock), then check
   every staged entry (no special files, no link leaving the folder) and move
   it into place without replacing anything. Since 0.9.39 an outside tool is
   not run at all where the kernel has no Landlock (the built-in ZIP reader
   still works), a hard link in the staged output is refused, and the
   destination is checked again before each entry is moved. Archive listing
   and previews are not locked at all.
13. **The updater verifies a signed manifest.** It fetches the manifest and
   detached Ed25519 signature over HTTPS from kadaken.com without redirects.
   Wayfinder checks the signature with the built-in public key before parsing
   the manifest. Archive downloads can follow up to three HTTPS redirects on
   kadaken.com. The downloaded archive must match the signed size and SHA-256
   before extraction. The updater uses any configured environment proxy.
14. **"No other connections" is read from the source, not measured.**
   Wayfinder's own code talks only to kadaken.com, for the update check. GIO,
   GStreamer, the apps a file is opened with, and Ruffle can make their own
   connections, and no run has recorded every connection the installed
   program makes.

## Release verification, 29 November 2026

This record covers the 28 November release. Two clean rebuilds matched the
shipped native and portal binaries. The audit reproduced clean-home test
failures, including the test that needed a separately built binary and the
Guide test that needed account-local helpers. It also confirmed problems
with updater install choices and logging, unbounded crash reports and
duplicate indexes, and the location of Trash receipts on custom XDG layouts.
The following entries give the boundaries of the checks.

- **Build provenance.** The original packager's tree status was not
  recorded. Rebuilding the shipped programs proves reproducibility from
  the tag. Future packaging must record the build commit and the result
  of checking the complete tree for changes.
- **Downloads.** GitHub published asset names and digests. Its archive URLs
  redirected to its asset CDN, outside the audit's allowed hosts. The audit
  verified the current archive downloaded directly from kadaken.com
  and compared local copies of the two preceding archives against GitHub's
  published digests. Fresh transfers of the GitHub archives and checksum
  file were not tested.
- **Reporting.** GitHub private reporting was enabled and the form led to
  sign-in. The public issue tracker was reachable. Authenticated private
  report delivery remains untested.
- **File chooser.** The private bus run verified ordinary OpenFile and
  Request.Close. An exact-release backend run with a fixture chooser
  completed 198 calls without crashing. A scripted chooser returned the
  two ordered URIs in the SaveFiles D-Bus test. End-to-end SaveFiles with
  the actual picker window, mediation through the desktop frontend,
  concurrent requests, the unrun portal tests and sustained hostile
  input remain open.
- **File operations.** Checks covered read-only and denied access, a
  removed location, the free-space preflight, 100,000 entries, a 30-level
  copy, cancellation and cross-device rollback. An earlier audit of the
  same binary kept keyboard interaction working in three simulated
  stale-mount trials. Physical unplug, eject, unmount, mid-write exhaustion,
  crash-atomic rollback and larger or deeper transfers remain open.
- **Parsers and boundaries.** Selected malformed inputs and length checks
  were exercised. Coverage is incomplete across parsers, filename
  encodings and lengths, control characters, descriptor binding and
  path races, FFI callers, provider memory ceilings, dependency versions,
  and which connections the helper processes and libraries can make.
  History probes found no confirmed personal identifier or credential,
  within the checks they ran.
- **Desktop and capacity.** The private X11 run sampled contrast, keyboard
  focus, controls and one minimum-window navigation path. The startup
  measurement used fresh user state and a warm OS disk cache. Native
  Wayland, other distributions, high DPI, spoken screen-reader use,
  a full minimum-window workflow, cold starts, longer sessions and
  saturation of preview, ZIP and update caches remain open.
- **Installation and settings.** The run verified a private user install
  with `--no-portal`, uninstall, local rollback and signed update
  verification. It did not exercise system-wide or package installs,
  chooser registration with a live desktop, all historical settings and
  provider formats, a complete official-to-official automatic install
  or proxy and split-network setups.

## Wayfinder privacy, 29 November 2026

Wayfinder saves settings and recent paths in
`$XDG_CONFIG_HOME/wayfinder/native-config.json` (default `~/.config/wayfinder`).
The recent-folder list holds up to 12 entries. Clear Recent in the app to
remove the list. Settings backups can retain the previous copy. Preview and
update files are local to `$XDG_CACHE_HOME/wayfinder` (default
`~/.cache/wayfinder`). Crash reports, which can contain local paths, go to
`$XDG_STATE_HOME/wayfinder` (default `~/.local/state/wayfinder`).
Wayfinder does not send crash reports. Review a report before sharing it.

Checking for updates sends the app name and version to kadaken.com. The
server receives the connection address and time. Installing an update
downloads its archive from the same site. The Options menu lets you check
manually. Setup controls automatic checks.

Some previews run a converter. Where a private network namespace is
unavailable, the converter can use the network. Remote links inside a
document can cause it to contact those external servers. Opening a file in
another app gives that app its usual access. You can leave the preview pane
closed for documents you do not want Wayfinder to preview.

## Supported versions

The newest release, and only the newest. There is no long-term branch yet.
