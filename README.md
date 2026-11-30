# Wayfinder

> Wayfinder is a Rust + GTK 4/libadwaita desktop application, and nothing
> else. The Tauri/Svelte/WebKit shell was removed on 13 August 2026: there is
> no JavaScript toolchain, no `package.json` and no library target. All work
> belongs in `src-tauri/src/native.rs` and `native_core.rs`.

**A fast, native file manager for Linux** — built for GTK 4/libadwaita, Wayland, and X11 without Electron or a webview in the primary app.

Wayfinder is a dark, keyboard-driven file manager with a docked preview pane, Windows-style timestamps, image thumbnails, USB hotplug, tabs, and full file operations.

---

## Screenshot

![Wayfinder](screenshots/screenshot-details.png)

---

## Install

Wayfinder is two programs from one source tree: the file manager, and the file
dialog that other programs open when they ask you to pick a file. The installer
sets up both.

**Beta.** Moving a file to Trash lets you restore it while it is still there.
Empty Trash and permanent deletion remove files for good. If you choose
Overwrite, the replaced file is also lost for good.

**A built archive, nothing to compile** — from
[kadaken.com](https://kadaken.com/#wayfinder) or the
[releases page](https://github.com/Kadaken/wayfinder/releases):

For the archive from kadaken.com:

```bash
tar xzf wayfinder-linux-x64.tar.gz
cd wayfinder-*-x86_64-linux/
./packaging/install.sh
```

For the versioned x86-64 archive from GitHub, run these in a directory
containing just the downloaded Wayfinder archive:

```bash
tar xzf wayfinder-*-x86_64-linux.tar.gz
cd wayfinder-*-x86_64-linux/
./packaging/install.sh
```

**Or from source**, which needs a Rust toolchain and the GTK4 development
packages listed under [Requirements](#requirements):

```bash
git clone https://github.com/Kadaken/wayfinder.git
cd wayfinder
./packaging/install.sh
```

That builds the release binaries if they are not already built, installs them
under `~/.local`, registers the desktop entries, the two D-Bus services and the
portal backend, writes the icons, and points
`~/.config/xdg-desktop-portal/portals.conf` at Wayfinder for file dialogs.
Nothing outside your home directory is touched.

Other ways to install:

| Command | What it does |
|---------|--------------|
| `./packaging/install.sh --system` | For every user, under `/usr/local`. Needs root. |
| `./packaging/install.sh --prefix /opt/wayfinder` | Somewhere else. |
| `./packaging/install.sh --destdir /tmp/stage` | Stage the tree without touching the live system, for distribution packagers. |
| `./packaging/install.sh --no-portal` | Installs the file manager. Removes an earlier Wayfinder file dialog from the same prefix and restores your previous chooser. |
| `./packaging/install.sh --dry-run` | Print every step, change nothing. |
| `./packaging/install.sh --uninstall` | Remove the Wayfinder programs and registrations. Your settings, shared desktop and MIME files, refreshed caches and empty directories may remain. |

If `~/.local/bin` is not in your `PATH`, the installer says so.

**The file dialog.** Programs that ask the desktop for a file get Wayfinder.
GTK programs reach it once `GTK_USE_PORTAL=1` is set, which most distributions
already do. KDE and other Qt programs draw their own dialog in the program
itself and never ask the desktop, so they keep showing the KDE dialog unless
you set `QT_QPA_PLATFORMTHEME=xdgdesktopportal`, which also makes those
programs take their theme from the portal instead of from Plasma.

Requires `xdg-desktop-portal` 1.17 or newer, which is where
`portals.conf` replaced the old per-desktop `UseIn=` restriction.

**Flatpak.** `flatpak/com.kadaken.wayfinder.yml` builds the file manager only:
a sandboxed program cannot be the system file dialog. The manifest has not been
through a real `flatpak-builder` run yet.

---

## Requirements

- Linux (Wayland or X11)
- `xdg-utils` — for opening files with default apps
- `gio` / `glib2` — for Trash support
- `udisks2` — for mounting and ejecting drives
- `gvfs-smb` — SMB/CIFS network share protocol support
- `gvfs-fuse` — the local filesystem bridge GVfs mounts (SMB and other network/virtual shares) onto; without it, mounted shares have no local path Wayfinder can browse
- A freedesktop icon theme (`breeze-icons`, `papirus-icon-theme`, etc.)
- GTK 4 and libadwaita runtime libraries — required by the native app
- The prebuilt Linux archive requires glibc 2.39 or later and the GStreamer
  1.0 runtime libraries `libgstreamer-1.0.so.0` and `libgstapp-1.0.so.0`.
  Additional GStreamer codec plugins enable more preview formats.

---

## Features

### Navigation

| Feature | Details |
|---------|---------|
| **Breadcrumb path bar** | Shows `Computer › home › folder` — click any segment to jump there |
| **Click to edit path** | Click the empty space to the right of the breadcrumbs to type a path directly |
| **Paste a path** | Right-click the path bar — if your clipboard has an absolute path (`/…`), navigates there instantly |
| **Back / Forward** | Full browser-style history per tab. `Backspace` = back, `Alt+←/→` = back/forward |
| **Up to parent** | `Alt+Up` or the ↑ toolbar button |
| **Home button** | ⌂ in the toolbar — jumps to your Home folder |
| **Desktop integration** | Opening a folder from the desktop shows that folder's contents in Wayfinder; opening a file shows and selects it in its parent folder |
| **Address bar edit** | `Ctrl+L` or double-click the path bar — type any path, press Enter |
| **Refresh** | `F5` or the ⟳ toolbar button |
| **Type-ahead** | Start typing a filename — selection jumps to the first match |
| **Arrow key nav** | `↑`/`↓` to move selection, `Enter` to open |

---

### Tabs

| Feature | Details |
|---------|---------|
| **Multiple tabs** | `Ctrl+T` opens a new tab at the current folder |
| **Close tab** | `Ctrl+W` or click the × on the tab |
| **Switch tabs** | Click any tab |
| **Drop onto tab** | Drag files and drop onto a tab to move/copy them there |
| **Per-tab history** | Each tab keeps its own back/forward history independently |

---

### File Views

| Feature | Details |
|---------|---------|
| **Details view** | Table with Name, Size, Type, Modified — click column headers to sort |
| **Icons / Grid view** | Large icon grid — zoom with `Ctrl+scroll` |
| **Image thumbnails** | In grid view, the first 60 images load in the background (two at a time). A file-type icon remains visible until each thumbnail is ready. |
| **Video pictures** | In grid view, each video shows a real frame pulled from the file (two at a time). The generic video icon remains visible until a frame is ready. |
| **Sort** | Click any column header to sort ascending; click again for descending |
| **Folders before files** | Folders stay above files regardless of sort direction. |
| **Choose columns** | Right-click the Details or Compact header to show or hide Size, Type and Modified. Name always stays. The choice is remembered. |
| **Search / Filter** | Type in the search box to live-filter the current folder |
| **Hidden files** | Toggle with the checkbox at the bottom of the sidebar |
| **Icon zoom** | `Ctrl+scroll` in the file area to scale icons from 60% to 240% |

### Performance and reliability

Wayfinder keeps directory work off the GTK interface thread. Opening a slow directory, including an rclone/FUSE mount, should leave the window usable while the listing loads. If a newer folder is opened before an older load finishes, the older result is ignored.

- A file that cannot provide size or modified-time metadata remains visible and is marked as unavailable instead of disappearing.
- Local folders refresh automatically after file changes. For cloud and network mounts that do not support Linux change notifications, use **F5** or the refresh button.
- Only the active Details or Grid presentation is built. Grid thumbnails are cancellable when you change folder or view.

---

### Preview Pane

| Feature | Details |
|---------|---------|
| **Always-on preview** | Right pane shows the selected file — no popups needed |
| **Image preview** | Renders images up to 60 MB with zoom support |
| **Preview zoom** | `Ctrl+scroll` inside the preview pane to zoom in/out |
| **Video preview** | Plays compatible video in the preview pane using GTK media controls |
| **Audio files** | Show file information in the preview pane; open them in the system's default music player for playback |
| **Text preview** | Text, code, Markdown, logs, JSON — shows content up to 256 KB |
| **Binary detection** | Files with binary content show a placeholder instead of garbled text |
| **File metadata** | Below the preview: name, type, size, modified date |
| **Toggle preview** | ▭ toolbar button or drag the splitter handle to resize |
| **Resizable pane** | Drag the splitter between the file list and preview |

Media opened from Wayfinder uses your desktop's default application. Playback volume is controlled by that player and its PipeWire/Plasma per-application volume, not by Wayfinder's file list.

---

### File Operations

| Operation | How |
|-----------|-----|
| **Open** | Double-click or `Enter` |
| **Open With** | Right-click → Open With → hover to see app list flyout |
| **Copy** | `Ctrl+C` or right-click → Copy |
| **Cut** | `Ctrl+X` or right-click → Cut |
| **Paste** | `Ctrl+V` or right-click → Paste (in destination folder) |
| **Rename** | `F2` or right-click → Rename |
| **Delete to Trash** | `Delete` key or right-click → Move to Trash |
| **Permanent delete** | Right-click → Delete permanently (with confirmation dialog) |
| **New folder** | Right-click empty area → New Folder |
| **New file** | Right-click empty area → New File |
| **Empty Trash** | Navigate to Trash → right-click → Empty Trash |
| **Select all** | `Ctrl+A` |
| **Multi-select** | `Ctrl+click` to toggle, `Shift+click` to range-select |
| **Compress to ZIP** | Right-click selection → Compress to ZIP |
| **Extract archive** | Right-click a ZIP/TAR/TGZ → Extract Here |
| **Properties** | Right-click → Properties — shows size, permissions, dates, item count |
| **Open Terminal Here** | Right-click → Open Terminal Here |

---

### ZIP Browsing

Double-clicking a `.zip` opens it as a read-only folder in place — no extraction, no temp copy of the whole archive. Browse nested folders, see breadcrumbs for the archive and each internal folder, and navigate Up back out to the real folder that holds it.

| Operation | What happens |
|-----------|--------------|
| **Open** (double-click a file inside) | Streams just that one file to a private cache folder and opens it with its normal app |
| **Copy Out** (`Ctrl+C`/`Ctrl+V`, drag, or right-click → Copy) | Streams the selected file(s) to a real destination folder; Undo/Redo works like any other copy |
| **New Folder / New File / Rename / Cut / Trash / Compress / Paste-into-ZIP** | Refused with "ZIP folders are read-only" — nothing inside a ZIP is ever written, renamed, or deleted |

A corrupt, truncated, or otherwise unsafe archive (bad entry names, a decompression-bomb-shaped entry, too many entries, an encrypted or unsupported member) is refused with one plain-language error and leaves you exactly where you were — it never half-opens or crashes. This is separate from **Extract archive** above, which still unpacks a whole archive onto disk when that's what you actually want.

---

### Drag & Drop

| Feature | Details |
|---------|---------|
| **Move** | Drag files onto a folder, sidebar place, or tab |
| **Copy** | Hold `Ctrl` while dropping — copies instead of moves |
| **Drop targets** | Works on folders in the file list, sidebar places, favorites, and tabs |
| **Visual feedback** | Drop targets highlight in blue while dragging over them |

---

### Sidebar

| Section | Details |
|---------|---------|
| **Favorites** | Pin any folder — right-click a place → Add to Favorites; right-click a favorite → Remove |
| **Places** | Home, Desktop, Documents, Downloads, Pictures, Music, Videos, Trash, Root — auto-detected at launch |
| **Devices** | All mounted drives and rclone/cloud mounts. Click to navigate; if unmounted, mounts on click |
| **Folders (Tree)** | Collapsible folder tree rooted at Home — click a folder row to expand and navigate |
| **Recent** | Last 12 folders visited, auto-tracked per session and saved across restarts |
| **Hidden files toggle** | Checkbox at the bottom of the sidebar |
| **Sidebar** | Favorites, places, devices, a Home-folder tree, and recents are available in one pane |

---

### Drives & USB

| Feature | Details |
|---------|---------|
| **USB hotplug** | Drives appear in the sidebar automatically when plugged in — no manual refresh |
| **Mount on click** | Unmounted drives are mounted when you click them |
| **Unmount** | Right-click a mounted drive → Unmount |
| **Eject (safe remove)** | Right-click a USB/removable drive → Eject — safe to remove |
| **Cloud / network mounts** | rclone mounts (Google Drive etc.) appear alongside local drives |

### Google Drive and other cloud mounts

Wayfinder treats an rclone-mounted Google Drive as a folder. You can browse, open, copy, move, rename, and delete items to the extent rclone and the account permissions allow.

- Sharing, permission changes, and creating Drive links are Google Drive web/app features; use Google Drive in a browser for those tasks.
- A Google server download-quota or permission error cannot be fixed by changing file managers. Wayfinder will keep the file entry visible where possible; retry after the account/link issue is resolved.
- Cloud mounts may cache directory data and may not emit change notifications. Refresh with **F5** after an upload, download, or remote change.

---

### Timestamps

Timestamps update live every minute — no refresh needed.

| Age | Display |
|-----|---------|
| < 2 minutes | **Just now** |
| 2–59 minutes | **5 min ago** |
| 1–12 hours | **3 hr ago** |
| Earlier today | **Today, 2:30 PM** |
| Yesterday | **Yesterday, 11:15 AM** |
| This week | **Mon, 9:45 AM** |
| This year | **Jun 3, 4:00 PM** |
| Older | **Jun 3, 2023, 4:00 PM** |

All times use a 12-hour clock tied to your system timezone.

---

### ⚙ Quick actions

The toolbar’s **⚙** menu provides the actions used most often while browsing:

| Action | What it does |
|--------|--------------|
| **New Folder / New File** | Creates an item in the current folder |
| **Refresh** | Reloads the current folder, useful for cloud/network mounts |
| **Show Hidden Files** | Toggles files whose names begin with `.` |
| **Rename / Copy / Cut / Paste / Move to Trash** | Performs the matching operation on the selection |
| **Undo** | Reverses the most recent supported operation |
| **Open Terminal Here** | Opens a terminal in the current folder |

The view mode, sort order, hidden-files preference, favorites, recents, and search-in-files preference persist across restarts.

---

### Keyboard Shortcuts — Full Reference

#### Navigation
| Key | Action |
|-----|--------|
| `Backspace` | Go back in history |
| `Alt+←` | Go back |
| `Alt+→` | Go forward |
| `Alt+Up` | Go up to parent folder |
| `Ctrl+L` | Focus address bar (type any path) |
| `F5` | Refresh current folder |
| `Enter` | Open selected file or folder |
| `↑` / `↓` | Move selection up / down |
| `Escape` | Deselect all / close menus and dialogs |

#### Tabs
| Key | Action |
|-----|--------|
| `Ctrl+T` | New tab (opens at current folder) |
| `Ctrl+W` | Close current tab |

#### File Operations
| Key | Action |
|-----|--------|
| `Ctrl+C` | Copy selection |
| `Ctrl+X` | Cut selection |
| `Ctrl+V` | Paste |
| `Ctrl+A` | Select all |
| `F2` | Rename selected file |
| `Delete` | Move to Trash |

#### View
| Key | Action |
|-----|--------|
| `Ctrl+scroll` (file pane) | Zoom file icons in/out |
| `Ctrl+scroll` (preview pane) | Zoom preview image in/out |

#### Type-ahead
Start typing any letter — the selection jumps to the first file whose name starts with what you typed. Clears after 800 ms of no input.

---

### File Type Icons

Wayfinder uses your system's freedesktop icon theme to show per-type icons. Recognized types include:

- **Audio**: mp3, wav, flac, ogg, m4a, aac, opus, wma, aiff, alac
- **Video**: mp4, mkv, webm, mov, avi, wmv, m4v, mpg, mpeg, 3gp, flv
- **Image**: png, jpg, gif, bmp, webp, tiff, svg, ico, avif, heic
- **Documents**: pdf, doc/docx, odt, rtf, xls/xlsx, ods, ppt/pptx, odp
- **Archives**: zip, tar, gz, tgz, bz2, xz, 7z, rar, zst, cab
- **Code**: py, js, ts, tsx, jsx, rs, c, cpp, h, java, go, sh, bash, html, css, json, xml
- **Fonts**: ttf, otf, woff, woff2
- **Disk images**: iso, img, dmg
- **Packages**: rpm, deb, AppImage

---

### Show original (duplicates)

Right-click a file and choose **Show original**. It is greyed out when no
original is known. When one is known, it opens a new window at the original's
folder with the original selected. Three keys in `native-config.json` control
where originals come from:

- `originals_lists`: list of paths to tab-separated files. First line
  `duplicate<TAB>original<TAB>how we know`, then one row per copy with full
  absolute paths. Rows whose original no longer exists are ignored.
- `duplicate_index_roots`: list of folders to index for byte-identical copies
  (same size and same blake2b hash). Default empty, which means the index is
  off and nothing is read. Only these folders are indexed. Of two identical
  files the one with the older modification time is the original.
- `duplicate_index_skip`: list of folders the index must never open. They are
  checked before opening, so a skipped folder is never listed or read. Trash
  folders are always skipped and symlinks are never followed.

The index runs in the background at low priority, keeps its results in
`wayfinder/duplicate-index.tsv` under your XDG cache folder, and writes
nowhere else.

### Persistence

The native configuration currently saves:

| What | Saved |
|------|-------|
| Favorites | Yes — survives restarts |
| Recent folders | Yes — last 12, survives restarts |
| Hidden-files preference | Yes |
| Chosen view and sort order | Yes |
| Search-in-files preference | Yes |

---

## Build from Source

The native GTK application is the primary Linux build.

On Fedora, install the development libraries once:

```bash
sudo dnf install gtk4-devel libadwaita-devel gdk-pixbuf2-devel
```

```bash
git clone https://github.com/Kadaken/wayfinder.git
cd wayfinder

# Test suite
scripts/run232.sh -- env -u WAYFINDER_HEADLESS_GTK_TEST \
  cargo test --release --manifest-path src-tauri/Cargo.toml --no-fail-fast -- --test-threads=1

# Optimized binary
cargo build --release --manifest-path src-tauri/Cargo.toml
# → src-tauri/target/release/wayfinder-native

# Optional user-local install (the only sanctioned way to replace the daily app)
scripts/install-daily.sh <change-label> src-tauri/target/release/wayfinder-native
```

`scripts/install-daily.sh` is a maintainer tool for replacing the author's own
daily binary; it refuses anything whose SHA-256 is not the approved pin and
keeps a verified rollback copy. Contributors do not need it.

The `--features native` flag is gone: GTK is no longer optional, because there
is no other shell to build. The old `npm run native:build` script is gone too —
use the `cargo` commands above.


---

## Help build it

Beta, and open about it. Bug reports, arguments about how it should behave and
rough patches are all welcome, and none of them need permission first:
[CONTRIBUTING.md](CONTRIBUTING.md) says where each one goes.

Found a security hole? **Do not open a public issue** — see
[SECURITY.md](SECURITY.md). The file dialog half of this program is a service
every app on your machine can talk to, so that is the part worth attacking,
and a deliberate attack on it has never been written.

## License

Wayfinder is free software: **GPL-3.0-or-later**. You may use, study, change
and share it, and anything you distribute that is built from this source must
come with the same freedoms and its source. The full text is in
[LICENSE](LICENSE).

Copyright (C) 2026 Kadaken.

The licences of every dependency and of the GTK, libadwaita and GStreamer
system libraries are listed in
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). Both files must travel with
any binary you hand to someone else.

Release history is in [CHANGELOG.md](CHANGELOG.md).
