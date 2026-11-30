# Changelog

Dates are the day the work landed. Versions follow
[semantic versioning](https://semver.org): until 1.0 the interface may still
change between releases.

## 0.9.43 — 30 November 2026

### Security
- File dialogs close when the app that opened them disconnects. The portal also limits the number of requests it can queue (D-525).
- Wayfinder looks in system directories when it launches tools for files, previews and updates (D-518).
- Settings and diagnostics use private permissions. Wayfinder keeps a limited set of recent crash reports (D-517).
- Wayfinder stops oversized update downloads and removes incomplete archives (D-514).
- A large settings file or archive listing cannot make Wayfinder read without a limit (D-507).
- Wayfinder keeps readable settings and asks before turning on daily update checks (D-506).
- The Wayfinder privacy notes list local data, update traffic and preview helper access (D-502).
- The security notes explain how updates are signed and what the release audit checked (D-490).

### Fixed
- Screen readers can name the pane toggles even when a theme icon is missing (D-523).
- Drive refresh is shared across windows, and unchanged snapshots stay on disk untouched (D-519).
- Updates keep your file chooser choice and reopen Wayfinder with the log location if installation fails (D-516).
- Wayfinder limits the memory and disk space used for finding originals (D-515).
- Wayfinder follows the desktop appearance and grows its text when GTK text size increases (D-513).
- The installer tries to decode a PNG so it can tell you if the image loader works (D-512).
- Undo restores trashed files when the desktop uses a custom data directory (D-508).
- Crash messages include the bug report link even when the report cannot be saved (D-504).

### Website and install notes
- Public download counts show totals and hide groups with too few downloads to report (D-522).
- The download page explains Linux requirements, which apps can use the file chooser, and what data stays on your computer (D-521).
- The download button uses a plain label when the version feed is unavailable (D-520).
- The uninstall instructions say which desktop files and caches can stay behind (D-489).
- The README explains Trash, overwrite and permanent deletion before the download links (D-487).
- The README shows how to unpack either archive name (D-486).
- The README lists the GStreamer libraries and glibc version Wayfinder needs (D-485).

### Release checks and tests
- The Guide GTK test uses a Python fixture from the checkout and can run from an empty home (D-526).
- The GTK tests cover the update signature refusal and restoring a file from a drive’s Trash (D-524).
- The release checks require SHA256SUMS.txt and one new commit after the last published release (D-511).
- Release checks scan staged files and image metadata for private identifiers and check the full release history for secrets (D-510).
- The release audit compares the tag with the commit recorded in the archive (D-509).
- Release checks compare the archive with the signed update manifest and checksum file (D-505).
- The contributor test command builds the program needed for its startup check (D-503).
- The changelog and update manifest use the release commit date in UTC (D-501).
- The release checks include the Wayfinder version in Cargo.lock (D-500).
- The Linux archive includes the licence and notice files for its dependencies (D-499).
- The verification record lists the other installation and update paths still to test (D-498).
- The verification record lists the desktop, accessibility and capacity checks still to run (D-497).
- The verification record states the limits of parser, helper and history checks (D-496).
- The verification record lists the disk, drive and transfer cases still to test (D-495).
- The verification record lists the file chooser cases still to test (D-494).
- The verification record says how far the private report form was checked (D-493).
- The verification record distinguishes GitHub asset metadata from archives that were downloaded (D-492).
- The verification record states which build facts the archive can prove (D-491).
- The picker code documents both signals and when it is safe to send them (D-488).

## 0.9.42 — 28 November 2026

### Security
- The file dialog never hands a program a file you did not pick. A file whose name has a line break in it is refused with a message, and names with spaces at either end are passed exactly; before, such a name could reach the program as a second path (D-484).

### Fixed
- `install.sh --no-portal` also removes the Qt setting `--kde-apps` wrote, so KDE apps stop using the file-dialog theme once the Wayfinder dialog is gone. A setting it did not write is kept (D-473).
- A batch rename that worked but could not record its Undo is reported as done, not as "Operation failed" (D-474).
- A rename typed in the row keeps saying why Undo is missing, instead of a plain "Renamed" (D-475).
- Pasting a folder over a file of the same name counts as a file clash, so Overwrite's warning says the file is lost (D-476).
- Restore works inside a drive's own Trash, including items whose Trash record names a path relative to the drive (D-477).
- Empty Trash without the desktop's trash service empties every local Trash, the drives' as well as the home one (D-478).
- `install.sh --kde-apps` never writes or removes through a link at its Qt settings path (D-479).
- An Undo or Redo of a move that worked but could not record its opposite step says it was done and why the next step is missing (D-480).
- The installer checks the libraries both programs need before copying anything. On a machine without GTK 4 or libadwaita it says Wayfinder cannot start there, names the packages to install, installs nothing and exits 1; `--check` reports the same (D-481).
- README and SECURITY.md say beta, as the site does (D-482).

### Tests
- New tests: the status keeps the missing-Undo reason after a copy refreshes the folder, the Guide screenshot name uses only the checked step number, `--no-portal` removes a chooser line with no saved choice, and both transfer-report limits are pinned (D-483).

## 0.9.41 — 27 November 2026

### Security
- Updates are signed. Wayfinder fetches `wayfinder-update.json.sig` beside the update file and checks its Ed25519 signature over the exact bytes before reading any field. The signing key never touches the web host, so someone who takes over the host cannot push an update. Both the main and the backup public key are built in.
- A missing, malformed or wrong signature means no update is offered. The daily check logs why; a check you ask for from the menu says so in a plain note.

## 0.9.40 — 26 November 2026

### Fixed
- Wayfinder no longer crashes when the desktop session's message bus closes under it (D-458).
- The installer says plainly when it cannot reach the desktop session to restart the file dialog service, instead of printing a raw systemctl error (D-459).
- A copy that fails because the disk is full names the real folder, not Wayfinder's temporary one (D-460).
- A copy or move that finished but could not record its Undo now still says it finished, refreshes the folder and says why Undo is missing; before, nothing happened on screen (D-461).
- A rename that worked but could not record its Undo is reported as done, not as "Operation failed" (D-462).
- A program asking the Wayfinder file dialog to save with the "multiple" option set can save under a new name again (D-463).
- The optional test Guide shows a step number from its session file as plain text and never uses it in a file path (D-464).
- `install.sh --dry-run` only says it would record your previous folder app when the real install would (D-465).
- When files and folders clash together, Overwrite's warning names the files' loss as well as the folders' (D-466).
- `install.sh --no-portal` now also removes a leftover Wayfinder file-dialog setting when the dialog's own files are already gone, so other programs' Open and Save boxes keep working (D-467).
- `install.sh --kde-apps` never overwrites a settings file of the same name that it did not write (D-468).
- One transfer report has a size limit: at most 5,000 items and 500 folder lists, then a line saying how many more were checked (D-469).
- The file dialog service refuses a request named outside the portal's request path at once; before, the asking program waited for its own time limit (D-471).
- The file dialog only accepts a Save into a folder, or onto a file, that you are allowed to write (D-472).

### Tests
- New tests pin the 3-second "not answering" limit, check the extraction destination before every entry, and check that `--no-portal` leaves the file dialog out of the dependency report (D-470).

## 0.9.39 — 26 November 2026

### Fixed
- Overwrite now warns that it permanently deletes the existing files when file names clash.
- Changing how long Trash keeps items asks before permanently deleting anything and says how many items will go.
- The status line says when an item reached Trash and Wayfinder cannot undo the move.
- Added a test that Delete asks before removing items from a drive's Trash for good.
- Added tests that thumbnail generation, startup logging and transfer reports remove the oldest entries first.
- Outside archive tools run only when Linux can restrict where they write. The built-in ZIP reader still works without that restriction.
- Archives containing hard links are refused before any files are moved into the destination.
- Wayfinder refuses to move extracted files into a destination folder that changed during extraction.
- Tests now cover HTTPS for update requests, refusal of manifest redirects, and rejection of downloads that end on another site.
- Uninstall lists the settings, backup and codec packages it keeps.
- Wayfinder checks each update redirect before contacting the next site and follows at most three redirects.
- Installing with `--no-portal` removes an earlier Wayfinder file dialog and restores your previous chooser.
- `install.sh --dry-run` now lists the folder-default step a real install performs.
- Detail text stays readable when hovering over the active sidebar row or a Home tile.
- Ctrl+L and other window shortcuts work when a title bar button has focus.
- The thumbnail cache clears out its oldest files during long sessions to keep disk use in check.
- The file dialog refuses a batch save when a proposed file name is already a symbolic link.
- If a folder listing stalls, Wayfinder says the location is not answering after 3 seconds and lets you open another folder.

## 0.9.38 — 25 November 2026

### Fixed
- Typing a folder on a network drive that stopped answering no longer freezes the window. Wayfinder waits 3 seconds, then says "That location is not answering." Other folder checks that could hang on such a drive also left the main window.
- The Overwrite choice for folders now says plainly that it replaces the whole folder and that files only in the old folder are deleted. It used to say it merges.
- Permission errors name the side that failed: "No permission to read" for the file being copied, "No permission to write" for the place it goes.
- Delete inside a USB drive's trash folder deletes for good, as it already did in your own Trash. It used to send the file to the trash again.
- Undoing a move never overwrites a file that now has the same name, including a broken shortcut link, and works for moves between drives.
- The update download only accepts files from kadaken.com. It used to follow a redirect to any secure site.
- `install.sh --check` only reports what is missing; with `--with-codecs` it no longer installs anything.
- On a new account, the installer creates `~/.config` so Wayfinder becomes the folder opener, and says so if that still fails.
- Uninstall gives back the file-dialog choice you had before Wayfinder, such as the KDE one.
- After you type an address and press Enter, the keyboard lands on the file list, and Escape in the address bar returns to the files.
- Drive details on a highlighted sidebar row are easier to read.
- Archives that try to write outside their own folder, or carry links that point outside it, are refused. The extract tools can only write inside a private staging folder.
- A network share and the duplicate finder now use the exact folder they checked, so a folder swapped for a link in between is not followed.
- A file dialog reading its done marker never hangs on a special file and reads at most 16 bytes. A file dialog given a wrong-typed "multiple" or "directory" option now refuses it.

### Changed
- The thumbnail cache is capped at 512 MB; the oldest thumbnails go first.
- The startup log is capped in size.
- Transfer reports keep the newest 200; older ones are removed.
- Empty Trash works on systems without a trash service by emptying your own Trash folder directly.

## 0.9.37 — 25 November 2026

### Fixed
- Saving or opening a file from another app (for example Claude Desktop) no longer freezes after you press Replace or Save. The app gets its answer as soon as you choose, and the Wayfinder dialog closes at once, even when a slow network drive such as a Google Drive folder has stopped answering. Before, the app that asked waited until that drive answered, which could take minutes.

## 0.9.36 — 25 November 2026

### Changed
- Wayfinder no longer starts muted every time. Sound starts the way you left it: muted stays muted, unmuted stays unmuted, at the same volume. Unmuting at volume 0 turns the volume up to full, and an unmute always reaches the speakers, even when the system had remembered a volume of 0 for Wayfinder.

### Added
- Windows shortcuts (.lnk) preview as text: where the shortcut points, its working folder, arguments, comment, and the target's size and date.
- Outlook messages (.msg) preview as From, To, Cc, Date, Subject, the attachment names and the message text.
- Windows metafile pictures (.wmf, .emf) preview through LibreOffice, the same way documents do.

### Fixed
- Five file-dialog tests that failed when the machine was busy: one no longer hits "Text file busy" when it starts its helper program, and the others wait longer for a real file picker to answer. A picker that never answers still fails them.

## 0.9.35 — 23 November 2026

### Changed
- Wayfinder starts muted every time. Unmuting lasts until Wayfinder closes; the volume level is kept. Videos and songs still play only when Play is pressed.

### Added
- The sidebar's Network heading can list folders, such as the folder another computer sends files to. Right-click a folder and choose Add to Network; Remove from Network takes it off.

### Fixed
- Video thumbnails no longer open the sound output. Each thumbnail used to open it in the background, although a thumbnail never plays sound.

## 0.9.34 — 22 November 2026

### Fixed
- The Ask for an update bar could not be clicked in a narrow preview pane: its two buttons sat side by side, the pane scrolled sideways, and the scroll bar lay over both buttons. The buttons now stack and their text shortens to fit.
- The background duplicate scan (Show original) stays on each folder's own drive. It used to walk into a drive mounted inside a scanned folder, and read errors on a failing disk mounted that way for checking.

## 0.9.33 — 22 November 2026

### Added
- **Ask for an update**: when the preview pane cannot show a file type, a bar under it offers to request support. Yes adds one line (type, `file` description, the sample file) to the Markdown file named by the config key `preview_requests_file`; Not now does nothing. Each type is asked about once (`preview_requests_asked`). Off while `preview_requests_file` is empty, which is the default.

### Fixed
- When the folder on screen disappears (a USB drive unplugged, or the folder deleted elsewhere), Wayfinder moves to the nearest folder that still exists, or home when the drive is gone, and says why. It used to keep listing the gone files, and their preview said "No such file or directory".

## 0.9.32 — 22 November 2026

### Added
- **Show original** in a file's right-click menu. It is greyed out when no original is known; otherwise it opens a new window at the original's folder with the original selected.
- Originals come from hand lists (config key `originals_lists`) and from byte-identical copies found by a background index (`duplicate_index_roots`, off until you list folders; `duplicate_index_skip` names folders and files it must never open). Of two identical files the older one counts as the original.

### Fixed
- A video file cut out of the middle of an MPEG stream (a .mpg that starts part-way through a picture) no longer leaves the preview pane blank; it now says the video cannot be played.
- Mute and volume are now one setting for every video and song in Wayfinder, kept across restarts. Muting one video used to leave the next video or song silent while its controls said unmuted, so each file needed mute pressed twice.

## 0.9.31 — 22 November 2026

### Fixed
- Every icon-only button (toolbar, title bar, tabs, audio player, sidebar arrows, menu tools) now has a name a screen reader can speak.
- Secondary text (sidebar headings, empty-folder text, menu shortcut labels) is lighter and now meets the 4.5:1 contrast minimum.

## 0.9.30 — 22 November 2026

### Fixed
- Compress to zip no longer runs a command hidden in a file name such as `-TT=...`: names are now passed to zip as paths, never as options.
- Extract Here refuses an archive or folder path that is not absolute, so a name starting with `-` can never be read by tar, 7z or unar as an option.
- Picture previews through ImageMagick now run with no network and with memory and time limits.
- The permanent-delete box now says plainly: "N items will be deleted without using Trash. This cannot be undone."
- The install check lists optional helper programs (LibreOffice, Ghostscript, poppler, ImageMagick, zip, unar and others) and what each one enables, without making them required.
- Uninstalling no longer replaces a symlinked ~/.config/mimeapps.list with a plain file; the file it points to is edited.
- Clicking a file's right-hand end no longer throws the list up or down by a page or to the other end: the scrollbar's empty track no longer reacts to a press, only its slider drags
- A failed paste says why in plain words (no permission, read-only drive, drive disconnected, disk full) with the folder, instead of the copy tool's raw text, an internal temporary file name and "os error" codes (D-405).
- Clearing the search box after a search run with Enter shows the folder again; before, the results stayed until F5. A search that finishes after the box was cleared or the folder changed is dropped (D-402).
- List, Details and Compact views now show a picture from the video for video files (mp4, avi, mov, webm, wmv, mkv, mpg, flv) when "Thumbnails in Details, List and Compact" is on, as Icons view already did; a video that cannot be read keeps its file icon. The frame is scaled to the tile or row size while decoding (less memory), and a file GStreamer cannot read gets its frame from ffmpeg when it is installed.
- AVI videos whose picture format this computer cannot decode (for example UT Video) now play in the preview, by converting them, instead of leaving a blank pane.
- Preview opens HEIC tile grids, truncated PNG, RLE8/RLE4 BMP and picture-type .MOV, and gives a clear quick message for MP4 without moov and files with no picture or video data (D-404).
- Startup and every sidebar refresh no longer wait on slow drives: whether a pin, recent or drive row accepts drops is no longer checked on the window's thread (a slow cloud or USB mount held the window for about 40 seconds).

- Browsing a big folder of pictures in Icons view (or Details view) no longer makes memory grow without limit: every file row or tile that scrolled past used to stay in memory with its thumbnail.
- Phone videos named `.3gpp`, `.3gpp2` or `.3gp2` are treated as video again, so they get a player and a thumbnail.
- A copy that fails on thousands of files (for example a drive unplugged mid-copy) no longer freezes the window: the error shows its first lines and says how many more there were.
- Document previews no longer fill the disk: the converted-PDF and drawn-page caches each keep at most 512 MB and drop the oldest first.
- Document previews made by LibreOffice or Ghostscript run with no network access, so a document cannot reach out to the internet while it is previewed. This needs unprivileged user namespaces (on by default in Fedora, Ubuntu and Arch); where they are off, the preview still runs, with network.
- Uninstalling gives folders back to the app that opened them before Wayfinder, instead of leaving a default that points at nothing.

### Changed

- Internal: removed dead code and fixed every clippy warning (no behaviour change).

## 0.9.29 — 21 November 2026

### Fixed

- Changing a setting no longer freezes the window when a pinned folder is on a slow or busy drive; pins for deleted items are now cleaned up in the background at startup.
- The file dialog is no longer killed after two minutes while you are still browsing, and installing an update replaces the dialog program and the portal together with the main program.
- Selecting a video no longer builds its preview player the instant you click: it waits until the selection has stayed on the file for a quarter of a second, so clicking past videos in the file dialog does no player work.
- Clicking a file row that is partly cut off at the bottom of the list no longer moves the list.

### Added

- The PS2 hard drive shows as one "PS2 HDD" row in the sidebar, and opening it
  shows its folders.
- Unmount and Eject for plugged-in drives that are mounted read-write. Both
  refuse while a transfer is running ("Wait for the transfer to finish before
  ejecting."), and Eject never powers off a drive that did not fully unmount.
  Internal drives and read-only drives do not offer them.
- A file in the wrong format can be renamed to its real extension, one file or
  the whole folder, and Undo puts the names back. Files whose extension lies
  are now previewed by what they hold.
- Samsung .smsbackup files read as a conversation.
- Videos the system player cannot decode are converted and play in the pane.
- Icon view shows real thumbnails past the first 60 tiles.
- Dragging near the edge scrolls the list by itself.
- The sidebar toggle sits in the corner under the command bar, and its arrow
  points the way the sidebar will go.

### Fixed

- A click on a row never scrolls the list or grid.
- A click inside the rename box no longer ends the rename.
- Deleting a row keeps the list in place instead of blanking it.
- A stalled or corrupt video can no longer hold up thumbnails.
- A window narrower than the saved size no longer squeezes the preview to a
  sliver, and a window wider than one monitor keeps its size.
- The address crumbs stay pinned to the right end, and a long path in the
  status line never widens the window.
- A file-chooser filter name or a typed save name containing control or
  direction-override characters is refused.
- Holding an arrow key through images keeps the preview showing pictures
  instead of going blank.

### Changed

- Removed personal paths from tests and source.

## 0.9.28 — 16 November 2026

### Fixed

- The window no longer freezes while the sidebar reads a drive. The folders
  behind a drive row, and the arrow that says whether a folder has children,
  were read on the same thread that draws the window. On a local disk that is
  invisible; on a mounted Google Drive each read is a network request, and the
  window stopped answering until they all came back -- once for 21 minutes 59
  seconds. Both reads now run on a worker and are remembered, so the window
  stays usable and the rows fill in as the answers arrive.

## 0.9.27 — 16 November 2026

### Fixed

- An update check asks for the version list itself instead of accepting a
  cached copy. A check made in the minute after a release went out could be
  told there was nothing new.

## 0.9.26 — 16 November 2026

### Fixed

- The sidebar icons are the intended drawings again. 0.9.25 shrank the wrong
  set of source images and shipped the older artwork.

## 0.9.25 — 16 November 2026

### Fixed

- Sidebar rows are their natural height. A row stretched to fill the space
  above the drive list, so the places at the top were taller than they should
  have been, and every row collapsed once the drives appeared.
- The sidebar icons are packaged at the size they are drawn at, so the
  graphics card no longer shrinks them and softens every edge.

## 0.9.24 — 16 November 2026

### Added

- Sound files play in the preview pane. Selecting a song now shows its name,
  its details and a transport -- play and pause, a scrubber you can drag, and
  elapsed and total time -- instead of a text summary with no way to hear it.
  It loads paused, so arrowing down a folder of music does not play a burst of
  every track on the way past, and moving to any other file silences it.
- 46 sound formats are recognised, up from 13. Anything GStreamer can decode
  is offered: the MPEG family, FLAC, ALAC, APE, WavPack, WAV and AIFF and CAF,
  the Ogg family, DSD, Musepack, AC-3 and DTS, AMR and the handheld formats.
  A file that will not decode says so in the pane instead of offering a Play
  button that does nothing.
- **Wayfinder can tell you a new version exists, and install it.** There was no
  mechanism of any kind for this before. Wayfinder is handed out as a tarball
  people unpack into their home directory, so `dnf` has never heard of it and
  it cannot appear in a system update — which meant the download on the site
  sat at 0.9.11 while 0.9.23 was current and nobody who had installed it could
  find out. It now asks the site once a day, and if there is something newer it
  says so once, with Not now, Skip this version and Update and restart. The
  update is downloaded, checked against its size and its sha256, and only then
  unpacked; the install runs from a helper after Wayfinder has closed, because
  `install` cannot write a binary that is still running, and Wayfinder reopens
  on the new version. The manifest may only name a download on kadaken.com, so
  a tampered manifest cannot redirect the download somewhere else. Off switch:
  `update_check` in `~/.config/wayfinder/native-config.json`. There is also
  **Check for Updates...** in the options menu, which always answers, whether
  or not there is anything new.

  This only helps from 0.9.24 onward: an older copy has nothing in it to
  check, so that one upgrade still has to be done by hand.

## 0.9.23 — 16 November 2026

### Fixed

- **Deleting from a mounted drive said it failed when it had worked.** Trash is
  per filesystem: an item on another volume goes to that volume's own
  `.Trash-1000`, never to the home Trash. Wayfinder listed only the home Trash
  before and after the move, found no new entry, and reported the delete as
  failed — so the same folder was moved to Trash more than once by anyone who
  retried. The Trash is now resolved on the item's own filesystem, and Undo
  reads the Trash from the receipt instead of assuming the home one. Affected
  every external drive, every network mount and every FUSE mount, including
  rclone-mounted cloud storage.

## 0.9.22 — 14 November 2026

### Added

- **A front door for anyone who wants to help.** `CONTRIBUTING.md` says how to
  build it, how to run the tests, what the quickest useful contributions are
  and that forking it is what the licence is for. `SECURITY.md` says where a
  security report goes — a private advisory, never a public issue — what is in
  scope, and what has honestly not been checked yet.

### Changed

- **A shipped binary no longer names the machine it was built on.** Panic
  strings and `track_caller` paths from dependencies carried the build user's
  home folder: 151 copies of it in `wayfinder-native` and 112 in
  `wayfinder-portal`, readable with `strings` by anyone who downloaded the
  archive. Every release build now goes through `--remap-path-prefix`, and the
  packaging script refuses to build an archive whose binaries still carry a
  build path, so this cannot come back quietly.
- **Every image in this repository carries no metadata.** The five concept-art
  sheets shipped with the C2PA content-credential block their generator had
  written into them, and three icons carried creation timestamps. All of it is
  gone; the pixels were checked byte for byte before and after, and are
  identical.

### Fixed

- **A test run no longer reads the home folder of whoever runs it.** One grid
  test mirrored a real `~/Downloads` to reproduce the bug it covers. It is
  opt-in now, behind `WAYFINDER_D267_REAL_DOWNLOADS`, and reads `$HOME` rather
  than a hard-coded path.
- **A dependency could set a vector's length past its own capacity.** `rustix`
  1.1.5 marked unwritten bytes as initialized when its extended-attribute
  functions were given a zero-length buffer, which is undefined behaviour
  reachable from safe code (RUSTSEC-2026-0486). Updated to 1.1.6.
  `cargo audit` now reports no vulnerabilities at all.
- **Links pointed at a repository that had been renamed.** A crash report, the
  README, the flatpak manifest and the AppStream data all named the old
  account. The flatpak manifest also still asked for tag `v0.1.0`.
- **Test fixtures named one particular machine.** Paths and project names from
  the author's own disk were used as test data. They are neutral names now,
  which changes nothing about how the code behaves.

## 0.9.21 — 14 November 2026

### Changed

- **New sidebar icon set.** All thirteen packaged sidebar icons redrawn and cut
  at 256x256 instead of 30x30. The old ones were drawn at the slot size, which
  is why their edges looked rough. No icon carries a plate, a background or a
  coloured rim.

## 0.9.20 — 14 November 2026

### Added

- **Selecting a folder shows what is inside it.** The preview pane used to show
  two lines for a folder — the word *Folder* and its path. It now lists the
  contents: a header that opens the folder itself, then one clickable row per
  child, folders first, capped at 200 rows with a "+N more" line. A row opens
  what it names, exactly as double-clicking it in the file list would.

### Fixed

- **The folder preview is drawn from Wayfinder's own parts**, not stock GTK
  symbolic icons: Wayfinder's icon art, the file list's row padding, name font,
  hover colour and row divider.
- **A slow preview can no longer paint over a newer one.** Every preview takes
  the next generation number and a late arrival is dropped.

## 0.9.18 — 13 November 2026

### Fixed

- **Icons view lays out as a grid again.** A filename with no spaces cannot be
  broken by the default word wrap, so its label asked for its full natural
  width — 337px for one real file — and a homogeneous FlowBox handed that width
  to every column. Two tiles no longer fit a picker pane, so Icons view
  collapsed to one very wide tile per row. The picture decides the column width
  now and the name never can.
- **Tiles are picture-sized.** A square tile of 150pt at normal zoom, 90–360pt
  over the Ctrl+scroll range, with the thumbnail decoded at twice the tile and
  capped at 384px. Up to 16 columns in a wide window, was 8.

## 0.9.17 — 12 November 2026

### Fixed

- **A run of selected rows is one block of colour.** A selected row drew a pale
  outline as well as the row divider, so two selected rows together read as cut
  by a double line. The outline is gone and the divider is transparent under a
  selection.

## 0.9.16 — 11 November 2026

### Added

- **`wayfinder --select /path/to/file`** opens that file's folder with the file
  highlighted. It used to work only when the path was the very first argument
  and nothing said so, so callers passed the folder instead. The path may now
  sit anywhere among the arguments, and `--help` prints the whole command line.

## 0.9.15 — 11 November 2026

### Fixed

- **The selection survives a change of view.** Each view kept its own selection
  and switching cleared the other's without carrying it over, so anything
  selected was lost the moment the view changed — including the file Wayfinder
  had been opened at. More than one selected file is kept.

## 0.9.14 — 10 November 2026

### Fixed

- **A thumbnail falls back the way the preview does.** The preview pane learnt
  in 0.9.13 to try the outside decoder when gdk-pixbuf refuses a file; the
  thumbnail queue chose by file extension alone, so a PNG or WEBP gdk-pixbuf
  would not read kept a plain file icon for good and said nothing.
- **Every refusal is written down.** What no decoder on the machine could read
  is appended to `$XDG_STATE_HOME/wayfinder/media-failures.log` with the time,
  the stage and the decoder's own message. The log keeps its newest half once
  it passes 256 KB.

## 0.9.13 — 9 November 2026

### Fixed

- **Every picture previews, or the pane says why.** The preview pane decoded
  through one reader that handles PNG, JPEG and TIFF only, on the main thread,
  at full size, and showed an empty pane with no words when that failed. It now
  reads the header first, decodes scaled down and never up, falls back to the
  outside transcoder AVIF and HEIC already used, and when nothing on the machine
  can read the file it says so.
- **A pasted address finds its folder.** The address bar sent its text straight
  to the lister, which needs an absolute folder path, so a relative fragment, a
  `file://` URI, a quoted paste, a `~` path or a file's own path did nothing and
  said nothing. The text is cleaned and resolved — absolute, then the folder on
  screen, then its parents nearest first, then home and the sidebar's folders,
  then a bounded widest-first walk. A file settles to its folder. Nothing found
  says which text could not be found.

## 0.9.11 — 8 November 2026

### Added

- **Thumbnails in list rows.** Details and Compact draw real thumbnails for
  still images. Off by default, remembered once set, and the queue drops jobs
  for rows that have scrolled away.

### Fixed

- **Search no longer walks into what it cannot finish.** Enter in the search box
  ran a recursive walk that descended into a 4TB cloud FUSE mount and never came
  back, so searching from `/` appeared to do nothing. The walk reads the mount
  table and skips `fuse.<helper>` mounts and the kernel filesystems, with a 25
  second deadline. An ordinary NTFS disk is *not* skipped: the kernel mounts
  those as `fuseblk`, and an earlier attempt at this fix would have dropped two
  real hard drives out of every search.
- **A truncated search says so** in the status bar. Showing fewer results than
  exist, silently, reads as "the file is not on this computer".

## 0.9.7 — 7 November 2026

### Added

- **Compact view is a real view**: 16px icon, one line, no padding.
- **Home is a tree.** Desktop, Documents, Downloads, Pictures, Music and Videos
  sit under Home with a twisty; Root and Trash stay at the top level. Any
  sidebar folder opens into its subfolders at any depth, and every mounted
  device has a tree too. The arrow opens the branch, the name opens the folder.
- **Quick access and Recent files tiles** above the listing on Home. Recent is
  kept in config, newest first, no repeats.
- **AVIF, HEIC and JPEG-XL previews and thumbnails.** None had a gdk-pixbuf
  loader, so they decoded to nothing; ffmpeg decodes them once into a cached
  PNG. `heif`, `avifs` and `jxl` were not treated as images at all.
- **The installer says what it needs.** `install.sh` reports every codec and
  helper Wayfinder leans on before it copies anything, says what each missing
  one costs and gives the one command that fixes it. `--with-codecs` installs
  them, `--check` only reports. The flatpak carries ffmpeg-full, so a download
  needs nothing installed by hand.

### Fixed

- **Vault content never appears in any Recent list**, and an old config is
  scrubbed of it on every read.
- **Every sidebar folder accepts a drop**, so dragging a file onto Videos or a
  favourite works.
- **A second portal exits cleanly** instead of queueing for a name it will never
  get; 13 stale processes had piled up.
- **Recent rows drew a red broken-image square** — they asked for an icon asset
  that has never existed.
- **The sidebar is one fixed width** and cannot be dragged or collapsed by
  accident, and its names are no longer cut to twelve characters.

## 0.9.6 — 6 November 2026

### Added

- **Split view.** **F3**, or **Options -> Split View**, puts a second folder
  beside the first in the same window. The second pane is a whole pane: its own
  tabs, its own history, its own selection, sort, view mode and preview. Drag
  between the two to copy or move. F3 in either pane closes the split.

### Fixed

- **The Size column lines up with its heading.** Size was the only column whose
  values sat right while its heading sat left, so the three headings read as if
  they belonged to different columns. Heading and values are now left in every
  column.

## 0.9.5 — 6 November 2026

### Added

- **Ask on drag and drop.** Off by default, switched on in Setup or the options
  menu. With it on, a drop with no key held asks **Copy**, **Move**, **Link** or
  **Cancel** once for the whole drop, instead of the action being decided for
  you. Holding Ctrl or Shift still answers without a prompt, so the Explorer
  habit is untouched. The modifier is recorded when the drag is negotiated, not
  read again at release, so letting go of the key mid-drag cannot change the
  action that was already settled.
- **Link** as a drop action. One symbolic link per item, pointing at the
  original. Nothing is ever overwritten: a taken name is numbered "name (2)".
  All or nothing — if one link cannot be made, every link that call already made
  is removed, so a half-linked folder is never left behind. Undo removes exactly
  the links it created.
- **First-run setup.** On first launch Wayfinder asks once about the settings
  people change first: ask-on-drop, hidden files, searching inside file
  contents, and whether to empty the Trash automatically. One window with every
  option visible and what it does written next to it; Skip changes nothing.
  Reopenable any time from the options menu as **Setup...**. It never appears in
  a file dialog, because a file dialog belongs to another program.

## 0.9.4 — 6 November 2026

### Changed
- **There is always somewhere to right-click for a new folder.** A folder whose
  rows filled the window left no empty space: every pixel belonged to a file, so
  the background menu could not be reached. The list now keeps a strip of its
  own down the left side and below the last row, and a right-click there opens
  New / Paste / Properties as before.
- **Size and Type no longer run together.** Size is right-aligned, so its
  heading ended flush against the divider Type starts after and the two words
  read as one. Both the heading and the values beneath it now hold a 10px
  inset, and the column is 10px wider to pay for it.

- **The Save box is ready to type.** The suggested name was highlighted but
  nothing held the keyboard, so the first keystroke went to the file list and
  the name sat there until it was clicked. A Save picker now opens with the
  name box focused and the stem selected: type to replace it, or press Save to
  keep it. The extension is never selected, so typing cannot eat it.

### Fixed
- **Every pane divider drew two lines.** The theme painted the separator's own
  7px box on top of the 1px rule, leaving a paler hairline 3px away, so the
  boundaries either side of the file list looked ragged. One crisp line each
  now, in the border colour rather than near-black.

## 0.9.3 — 5 November 2026

### Fixed
- **Selecting a large text file froze the window.** The preview read 256 KB
  and put all of it in one label; the toolkit lays out and measures every
  character of that before the window can draw again, so a multi-megabyte
  .txt locked the app up for seconds. The read is unchanged -- it is what
  tells text from binary -- but what is shown is now capped at 300 lines and
  16 KB, with the truncation said on screen.

## 0.9.2 — 5 November 2026

### Changed
- **The toolbar stopped looking like a toy.** Every button sat in its own
  filled, bordered box, and any toggle that was switched on was painted a
  block of saturated blue. Buttons are now invisible until the pointer is over
  them, and an active toggle is a quiet 20% accent tint with an accent glyph,
  the way a native file manager's toolbar reads. Accent is spent on one thing
  at a time instead of on every control that happens to be on.

## 0.9.1 — 5 November 2026

Two things a file dialog has to do, which it could not do before.

### Added
- **Choosing a folder works.** `OpenFile` with `directory=true` is honored
  instead of refused: the picker opens in folder mode, only folders can be
  selected, and the answer is checked to be a real directory before the app
  sees it. Apps that ask for a folder -- "choose download location", an
  importer pointed at a directory -- got a flat failure before this.
- **`SaveFiles` is exported.** An app that hands over a list of file names and
  asks where to put them now gets a folder picker and one `file://` URI per
  name, in request order, inside the folder chosen. The portal names the
  targets; it never creates them. Every name is checked to be one plain name,
  so a request can never write outside the chosen folder, duplicates are
  refused, and the list is capped at 256 names.

### Changed
- `directory=true` on a `SaveFile` is refused outright: a Save names a file.
- **A request from outside always opens a new window.** The browser's "open
  downloads folder", "show in folder" and a launcher with `%U` used to be
  routed into the window already on screen, which moved that window to
  another folder and lost the place you were in. Each such request now gets
  its own window; the window you are working in is never touched.

## 0.9.0 — 4 November 2026

First public release.

### Added
- The source is open: **GPL-3.0-or-later**, with per-file licence headers and
  `THIRD-PARTY-NOTICES.md` listing every dependency and system library.
- `packaging/install.sh`, an installer and uninstaller that works for one user
  (`~/.local`) or for everyone (`--system`), with `--prefix`, `--destdir`,
  `--no-portal` and `--dry-run`. No path is hard-coded any more: the real
  install prefix is written into the desktop entries and the D-Bus service
  files, which need absolute paths because D-Bus activation does not search
  `PATH`.
- Registration on **every desktop**, not only KDE. The portal declaration no
  longer carries `UseIn=KDE`; which backend serves the file dialog is set in
  `~/.config/xdg-desktop-portal/portals.conf`, which the installer writes.
- A **crash report**. A fault now writes the version, the time, the message,
  the place and a backtrace to `$XDG_STATE_HOME/wayfinder/`, and names that
  file on standard error, instead of the window vanishing silently.
- `--version` on both binaries.
- A flatpak manifest for the file manager, rewritten for the GNOME 50 runtime.
  It is written, not yet built: it needs a two-gigabyte SDK download, and a
  flatpak cannot be the system file dialog in any case.

### Changed
- Internal working notes moved out of the source tree.

### Known gaps
- The flatpak manifest has not been through a real `flatpak-builder` run.
- Choosing a folder (rather than a file) in the file dialog is refused, and
  `SaveFiles` is not implemented.
- Search results can go stale after files change on disk.
- No dependency CVE scan has been run, and no deliberate hostile-app run
  against the file dialog.

## 0.1.0 — 21 June 2026

Private first build, never published: core file management, the preview pane,
tabbed browsing, audio playback and rubber-band multi-select.
