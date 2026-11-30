// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kadaken

//! D-362: the parts of the preview pane that need no GTK -- which documents
//! the pane can render, running the outside tools (pdftoppm, soffice, gs,
//! magick, ffmpeg) with cancellation and a time limit, the cache folders, the
//! SWF header, and the BMP header check. The GTK side lives in native.rs.

use std::io::Read;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// What kind of document the pane renders as pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocKind {
    /// Already a PDF: pages are drawn directly.
    Pdf,
    /// LibreOffice converts it to a PDF first.
    Office,
    /// Ghostscript converts it to a PDF first.
    PostScript,
    /// LibreOffice converts it to a PDF first; the pane can also show source.
    Html,
}

/// Office, OpenDocument and other formats LibreOffice opens. `csv` stays a
/// text preview on purpose; `epub` is absent because LibreOffice cannot open
/// it here ("source file could not be loaded", checked 20 Nov 2026).
const OFFICE_EXT: [&str; 38] = [
    "doc", "docx", "dot", "dotx", "odt", "ott", "rtf", "wpd", "wps", "abw", "sxw", "stw",
    "xls", "xlsx", "xlt", "xltx", "ods", "ots", "sxc", "xlsm",
    "ppt", "pptx", "pot", "potx", "pps", "ppsx", "odp", "otp", "sxi",
    "odg", "otg", "odf", "pages", "key", "numbers", "vsd",
    // D-417: Windows and enhanced metafile pictures; LibreOffice renders them.
    "wmf", "emf",
];
const PS_EXT: [&str; 2] = ["ps", "eps"];
const HTML_EXT: [&str; 2] = ["htm", "html"];

fn ext_of(path: &str) -> String {
    Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .unwrap_or_default()
}

pub fn doc_kind(path: &str) -> Option<DocKind> {
    let ext = ext_of(path);
    let ext = ext.as_str();
    if ext == "pdf" {
        Some(DocKind::Pdf)
    } else if OFFICE_EXT.contains(&ext) {
        Some(DocKind::Office)
    } else if PS_EXT.contains(&ext) {
        Some(DocKind::PostScript)
    } else if HTML_EXT.contains(&ext) {
        Some(DocKind::Html)
    } else {
        None
    }
}

pub fn is_swf_path(path: &str) -> bool {
    ext_of(path) == "swf"
}

pub fn tool_in_path(name: &str) -> bool {
    crate::system_tools::available(name)
}

/// The sentence the pane shows when a tool a kind of preview needs is absent.
pub fn missing_tool_message(kind: DocKind) -> Option<String> {
    let need = |tools: &[&str], package: &str, what: &str| -> Option<String> {
        tools
            .iter()
            .any(|t| !tool_in_path(t))
            .then(|| format!("Install {package} to preview {what}."))
    };
    match kind {
        DocKind::Pdf => need(&["pdftoppm", "pdfinfo"], "poppler-utils", "PDFs"),
        DocKind::Office => need(&["soffice", "pdftoppm", "pdfinfo"], "libreoffice and poppler-utils", "documents"),
        DocKind::Html => need(&["soffice", "pdftoppm", "pdfinfo"], "libreoffice and poppler-utils", "web pages"),
        DocKind::PostScript => need(&["gs", "pdftoppm", "pdfinfo"], "ghostscript and poppler-utils", "PostScript files"),
    }
}

pub fn cache_dir(sub: &str) -> Option<PathBuf> {
    let home = std::env::var("HOME").ok()?;
    let dir = PathBuf::from(home).join(".cache").join("wayfinder").join(sub);
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

/// Path + size + modification time (+ extra), so an edited file is rendered
/// again and an unchanged one only once.
pub fn cache_key(path: &Path, extra: &str) -> Option<u64> {
    use std::hash::{Hash, Hasher};
    let meta = std::fs::metadata(path).ok()?;
    let stamp = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut h = std::collections::hash_map::DefaultHasher::new();
    path.hash(&mut h);
    meta.len().hash(&mut h);
    stamp.hash(&mut h);
    extra.hash(&mut h);
    Some(h.finish())
}

/// Runs `cmd` to the end, killing its whole process group when `cancel` is
/// set or `limit` passes. LibreOffice starts helper processes, so killing only
/// the one we spawned would leave them running.
pub fn run_cancellable(cmd: Command, cancel: &AtomicBool, limit: Duration) -> Result<(), String> {
    run_cancellable_with(cmd, cancel, limit, Stdio::null())
}

/// `run_cancellable` with the error output sent to `stderr` (a log file, so
/// the caller can say why the tool failed).
pub fn run_cancellable_with(mut cmd: Command, cancel: &AtomicBool, limit: Duration, stderr: Stdio) -> Result<(), String> {
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(stderr);
    cmd.process_group(0);
    let mut child = cmd.spawn().map_err(|e| format!("could not start: {e}"))?;
    let pid = child.id() as i32;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                return if status.success() { Ok(()) } else { Err(format!("exited with {status}")) };
            }
            Ok(None) => {}
            Err(e) => return Err(e.to_string()),
        }
        let stale = cancel.load(Ordering::Relaxed);
        if stale || started.elapsed() > limit {
            // SAFETY: kill(2) on the process group of the child spawned above (process_group(0) made it the leader); no memory is touched.
            unsafe {
                libc::kill(-pid, libc::SIGKILL);
            }
            let _ = child.wait();
            return Err(if stale { "cancelled".into() } else { "took too long".into() });
        }
        std::thread::sleep(Duration::from_millis(30));
    }
}

/// D-396 (S6): the network-off wrapper, if this machine allows one. A
/// document can point at remote images or links, and LibreOffice would fetch
/// them while drawing a preview. `unshare --user --map-current-user --net`
/// gives the converter an empty network namespace with no root needed. Probed
/// once; where user namespaces are off the converter runs as before.
fn offline_prefix() -> Option<&'static [&'static str]> {
    static OK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    const PREFIX: &[&str] = &["unshare", "--user", "--map-current-user", "--net", "--"];
    let ok = *OK.get_or_init(|| {
        crate::system_tools::command(PREFIX[0])
            .args(&PREFIX[1..])
            .arg("true")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    });
    ok.then_some(PREFIX)
}

/// `program` as a command with no network when that is possible.
fn offline_command(program: &str) -> Command {
    match offline_prefix() {
        Some(prefix) => {
            let mut cmd = crate::system_tools::command(prefix[0]);
            cmd.args(&prefix[1..]).arg(program);
            cmd
        }
        None => crate::system_tools::command(program),
    }
}

/// The PDF to draw for `source`: the file itself, or a cached conversion.
pub fn pdf_for(source: &Path, kind: DocKind, cancel: &AtomicBool) -> Result<PathBuf, String> {
    if kind == DocKind::Pdf {
        return Ok(source.to_path_buf());
    }
    let dir = cache_dir("doc-pdf").ok_or("no cache folder")?;
    let key = cache_key(source, "pdf1").ok_or("cannot read the file")?;
    let cached = dir.join(format!("{key:016x}.pdf"));
    if cached.is_file() {
        return Ok(cached);
    }
    let work = dir.join(format!("{key:016x}.work"));
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    let result = (|| {
        let produced = if kind == DocKind::PostScript {
            let out = work.join("out.pdf");
            let mut cmd = offline_command("gs");
            cmd.args(["-q", "-dBATCH", "-dNOPAUSE", "-dSAFER", "-sDEVICE=pdfwrite", "-dEPSCrop"])
                .arg(format!("-sOutputFile={}", out.display()))
                .arg(source);
            run_cancellable(cmd, cancel, Duration::from_secs(90))?;
            out
        } else {
            let profile = dir.join("lo-profile");
            let mut cmd = offline_command("soffice");
            cmd.arg("--headless")
                .arg(format!("-env:UserInstallation=file://{}", profile.display()))
                .arg("--convert-to")
                .arg(if kind == DocKind::Html { "pdf:writer_web_pdf_Export" } else { "pdf" })
                .arg("--outdir")
                .arg(&work)
                .arg(source);
            run_cancellable(cmd, cancel, Duration::from_secs(180))?;
            let stem = source.file_stem().ok_or("no file name")?;
            work.join(stem).with_extension("pdf")
        };
        if !produced.is_file() {
            return Err("the converter made no PDF".to_string());
        }
        std::fs::rename(&produced, &cached).map_err(|e| e.to_string())
    })();
    let _ = std::fs::remove_dir_all(&work);
    if result.is_ok() {
        prune_cache_dir(&dir, &cached, "pdf", DOC_CACHE_CAP);
    }
    result.map(|_| cached)
}

/// D-369: the most the converted-video cache may hold (2 GB). Past it the
/// oldest converted files are deleted until it fits again.
const VIDEO_PLAY_CACHE_CAP: u64 = 2 * 1024 * 1024 * 1024;

/// D-369: the converted copy of `source` if one is already cached.
pub fn video_play_cached(source: &Path) -> Option<PathBuf> {
    let dir = cache_dir("video-play")?;
    let key = cache_key(source, "play1")?;
    let cached = dir.join(format!("{key:016x}.webm"));
    cached.is_file().then_some(cached)
}

/// D-369: GStreamer here cannot play every video (raw RGB in AVI, odd
/// containers), so ffmpeg makes a copy it can: VP9 video (+ Opus audio when
/// there is any) in WebM, even-sized, yuv420p, realtime settings so a short
/// clip takes about a second, never wider than 1280. Cached by path + size +
/// mtime; written as `.part` and renamed, so a half file is never played.
/// Killed (whole process group) when `cancel` is set. `Err` carries ffmpeg's
/// last error line.
pub fn video_play_copy(source: &Path, cancel: &AtomicBool) -> Result<PathBuf, String> {
    if let Some(hit) = video_play_cached(source) {
        return Ok(hit);
    }
    let dir = cache_dir("video-play").ok_or("no cache folder")?;
    let key = cache_key(source, "play1").ok_or("cannot read the file")?;
    let cached = dir.join(format!("{key:016x}.webm"));
    // ffmpeg picks the format from the extension, so the half file still ends .webm.
    let part = dir.join(format!("{key:016x}.part.webm"));
    let log = dir.join(format!("{key:016x}.log"));
    let _ = std::fs::remove_file(&part);
    let errfile = std::fs::File::create(&log).map_err(|e| e.to_string())?;
    let mut cmd = crate::system_tools::command("ffmpeg");
    cmd.args(["-nostdin", "-v", "error", "-y", "-i"])
        .arg(source)
        .args(["-map", "0:v:0", "-map", "0:a:0?", "-sn", "-dn"])
        .args(["-vf", "scale='min(1280,trunc(iw/2)*2)':-2", "-pix_fmt", "yuv420p"])
        .args(["-c:v", "libvpx-vp9", "-deadline", "realtime", "-cpu-used", "8", "-row-mt", "1"])
        .args(["-b:v", "0", "-crf", "34", "-c:a", "libopus", "-b:a", "96k", "-f", "webm"])
        .arg(&part);
    let result = run_cancellable_with(cmd, cancel, Duration::from_secs(1200), Stdio::from(errfile));
    let last_line = std::fs::read_to_string(&log)
        .ok()
        .and_then(|t| t.lines().rev().find(|l| !l.trim().is_empty()).map(|l| l.trim().to_string()));
    let _ = std::fs::remove_file(&log);
    if let Err(e) = result {
        let _ = std::fs::remove_file(&part);
        return Err(match (e.as_str(), last_line) {
            ("cancelled", _) => e,
            (_, Some(line)) => line,
            _ => e,
        });
    }
    if !part.is_file() {
        return Err(last_line.unwrap_or_else(|| "ffmpeg made no file".to_string()));
    }
    std::fs::rename(&part, &cached).map_err(|e| e.to_string())?;
    prune_video_play_cache(&dir, &cached);
    Ok(cached)
}

/// Deletes the oldest converted files until the folder is under the cap.
fn prune_video_play_cache(dir: &Path, keep: &Path) {
    prune_cache_dir(dir, keep, "webm", VIDEO_PLAY_CACHE_CAP);
}

/// D-395: the most each document preview cache may hold (converted PDFs, and
/// drawn pages). Before this both grew for ever.
pub const DOC_CACHE_CAP: u64 = 512 * 1024 * 1024;

/// D-369/D-395: deletes the oldest finished `.<ext>` files in `dir` until the
/// total is at most `cap`. `keep` (the file just made) is never deleted, and
/// half-written `.part.<ext>` files are left to their writer.
fn prune_cache_dir(dir: &Path, keep: &Path, ext: &str, cap: u64) {
    let part = format!(".part.{ext}");
    let mut files: Vec<(std::time::SystemTime, u64, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            let p = e.path();
            (m.is_file() && p.extension().is_some_and(|x| x == ext) && !p.to_string_lossy().ends_with(&part))
                .then(|| (m.modified().unwrap_or(std::time::UNIX_EPOCH), m.len(), p))
        })
        .collect();
    let mut total: u64 = files.iter().map(|f| f.1).sum();
    files.sort_by_key(|f| f.0);
    for (_, len, path) in files {
        if total <= cap {
            break;
        }
        if path != keep && std::fs::remove_file(&path).is_ok() {
            total = total.saturating_sub(len);
        }
    }
}

pub fn pdf_page_count(pdf: &Path) -> Result<u32, String> {
    let out = crate::system_tools::command("pdfinfo")
        .arg(pdf)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("pdfinfo: {e}"))?;
    if !out.status.success() {
        return Err("pdfinfo could not read this PDF".into());
    }
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .find_map(|l| l.strip_prefix("Pages:").and_then(|n| n.trim().parse::<u32>().ok()))
        .filter(|n| *n > 0)
        .ok_or_else(|| "the PDF has no pages".into())
}

/// One page as a cached PNG `width` pixels wide.
pub fn render_pdf_page(pdf: &Path, page: u32, width: i32, cancel: &AtomicBool) -> Result<PathBuf, String> {
    let dir = cache_dir("doc-pages").ok_or("no cache folder")?;
    render_pdf_page_in(&dir, pdf, page, width, cancel)
}

/// `render_pdf_page` with its cache folder given, so a test can use its own.
fn render_pdf_page_in(dir: &Path, pdf: &Path, page: u32, width: i32, cancel: &AtomicBool) -> Result<PathBuf, String> {
    let dir = dir.to_path_buf();
    let width = width.clamp(200, 2400);
    let key = cache_key(pdf, &format!("p{page}w{width}")).ok_or("cannot read the PDF")?;
    let cached = dir.join(format!("{key:016x}.png"));
    if cached.is_file() {
        return Ok(cached);
    }
    let prefix = dir.join(format!("{key:016x}.part"));
    let mut cmd = crate::system_tools::command("pdftoppm");
    cmd.args(["-png", "-singlefile", "-f"])
        .arg(page.to_string())
        .arg("-l")
        .arg(page.to_string())
        .arg("-scale-to-x")
        .arg(width.to_string())
        .arg("-scale-to-y")
        .arg("-1")
        .arg(pdf)
        .arg(&prefix);
    run_cancellable(cmd, cancel, Duration::from_secs(90))?;
    let made = prefix.with_extension("part.png");
    let made = if made.is_file() { made } else { PathBuf::from(format!("{}.png", prefix.display())) };
    if !made.is_file() {
        return Err("pdftoppm drew no page".into());
    }
    std::fs::rename(&made, &cached).map_err(|e| e.to_string())?;
    prune_cache_dir(&dir, &cached, "png", DOC_CACHE_CAP);
    Ok(cached)
}

/// ImageMagick's turn at a picture: first frame only, upright, scaled down to
/// `width` and never up, written as a PNG.
pub fn magick_to_png(source: &str, out: &Path, width: i32) -> bool {
    // D-409c: no network (as soffice and gs), and bounded memory and time.
    offline_command("magick")
        .args(["-limit", "memory", "256MiB", "-limit", "map", "512MiB", "-limit", "time", "20"])
        .arg(format!("{source}[0]"))
        .args(["-auto-orient", "-resize"])
        .arg(format!("{}x>", width.clamp(16, 1024)))
        .arg(format!("png:{}", out.display()))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
        && out.is_file()
}

/// A BMP the in-process loader cannot be trusted with: compressed (RLE) or a
/// negative height. gdk-pixbuf's BMP reader stalled on these (a BMP the old
/// Windows tools wrote, RLE8 with a top-down height), leaving the pane on
/// "Opening preview..." for good, so they go to ffmpeg/ImageMagick directly.
pub fn bmp_needs_converter(path: &str) -> bool {
    if ext_of(path) != "bmp" {
        return false;
    }
    let mut head = [0u8; 34];
    let Ok(mut f) = std::fs::File::open(path) else { return false };
    let n = f.read(&mut head).unwrap_or(0);
    bmp_header_is_unsafe(&head[..n])
}

pub fn bmp_header_is_unsafe(head: &[u8]) -> bool {
    if head.len() < 30 || &head[0..2] != b"BM" {
        return false;
    }
    let dib = u32::from_le_bytes([head[14], head[15], head[16], head[17]]);
    if dib == 12 {
        return false; // OS/2 core header: no compression, no negative height
    }
    let height = i32::from_le_bytes([head[22], head[23], head[24], head[25]]);
    let compression = if head.len() >= 34 {
        u32::from_le_bytes([head[30], head[31], head[32], head[33]])
    } else {
        0
    };
    height < 0 || compression == 1 || compression == 2
}

/// Seconds of video, from ffprobe.
pub fn video_duration_secs(path: &str) -> Option<f64> {
    let out = crate::system_tools::command("ffprobe")
        .args(["-v", "error", "-show_entries", "format=duration", "-of", "default=nw=1:nk=1"])
        .arg(path)
        .stdin(Stdio::null())
        .output()
        .ok()?;
    String::from_utf8_lossy(&out.stdout).trim().parse::<f64>().ok()
}

pub fn clock(secs: f64) -> String {
    let s = secs.max(0.0).round() as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

/// What a Flash file's header says.
#[derive(Clone, Debug, PartialEq)]
pub struct SwfInfo {
    pub compression: &'static str,
    pub version: u8,
    pub width: f64,
    pub height: f64,
    pub frame_rate: f64,
    pub frames: u16,
}

/// Parses the SWF header. FWS is plain, CWS is zlib, ZWS is LZMA (decoded
/// with the `xz` tool when it is present).
pub fn parse_swf_header(data: &[u8]) -> Result<SwfInfo, String> {
    if data.len() < 8 {
        return Err("too short to be a Flash file".into());
    }
    let version = data[3];
    let (compression, body): (&'static str, Vec<u8>) = match &data[0..3] {
        b"FWS" => ("none", data[8..].to_vec()),
        b"CWS" => {
            let mut out = Vec::new();
            flate2::read::ZlibDecoder::new(&data[8..])
                .take(64)
                .read_to_end(&mut out)
                .map_err(|e| format!("zlib part unreadable: {e}"))?;
            ("zlib", out)
        }
        b"ZWS" => ("LZMA", lzma_head(data)?),
        _ => return Err("not a Flash file (no FWS, CWS or ZWS signature)".into()),
    };
    if body.is_empty() {
        return Err("the Flash header is empty".into());
    }
    let nbits = (body[0] >> 3) as usize;
    let rect_bytes = (5 + nbits * 4).div_ceil(8);
    if body.len() < rect_bytes + 4 {
        return Err("the Flash header is cut short".into());
    }
    let mut pos = 5usize;
    let mut take = |bits: usize| -> i64 {
        let mut v: i64 = 0;
        for _ in 0..bits {
            let bit = (body[pos / 8] >> (7 - pos % 8)) & 1;
            v = (v << 1) | bit as i64;
            pos += 1;
        }
        if bits > 0 && v & (1 << (bits - 1)) != 0 {
            v -= 1 << bits;
        }
        v
    };
    let (xmin, xmax, ymin, ymax) = (take(nbits), take(nbits), take(nbits), take(nbits));
    let rest = &body[rect_bytes..];
    Ok(SwfInfo {
        compression,
        version,
        width: (xmax - xmin) as f64 / 20.0,
        height: (ymax - ymin) as f64 / 20.0,
        frame_rate: rest[1] as f64 + rest[0] as f64 / 256.0,
        frames: u16::from_le_bytes([rest[2], rest[3]]),
    })
}

fn lzma_head(data: &[u8]) -> Result<Vec<u8>, String> {
    if data.len() < 17 || !tool_in_path("xz") {
        return Err("LZMA Flash header needs the xz tool".into());
    }
    // SWF: 8 bytes, 4 bytes packed length, 5 bytes properties, raw stream.
    // The .lzma file format wants the properties, then an 8-byte length.
    let mut lzma = data[12..17].to_vec();
    lzma.extend_from_slice(&[0xFF; 8]);
    lzma.extend_from_slice(&data[17..]);
    let mut child = crate::system_tools::command("xz")
        .args(["--format=lzma", "-dc"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut stdin = child.stdin.take().ok_or("no pipe")?;
    let feeder = std::thread::spawn(move || {
        use std::io::Write;
        let _ = stdin.write_all(&lzma);
    });
    let mut out = Vec::new();
    let _ = child.stdout.take().ok_or("no pipe")?.take(64).read_to_end(&mut out);
    let _ = child.kill();
    let _ = child.wait();
    let _ = feeder.join();
    Ok(out)
}

pub fn read_swf_info(path: &str) -> Result<SwfInfo, String> {
    let mut data = Vec::new();
    std::fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take(1 << 20)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    parse_swf_header(&data)
}

/// What the pane tells him when no decoder could read a picture.
pub fn image_failure_hint() -> String {
    if !tool_in_path("ffmpeg") && !tool_in_path("magick") {
        "Install ffmpeg or imagemagick to open more picture formats.".into()
    } else {
        "Tried gdk-pixbuf, ffmpeg and ImageMagick.".into()
    }
}

/// Whether Ruffle is installed as a Flatpak (user or system).
pub fn ruffle_installed() -> bool {
    crate::system_tools::command("flatpak")
        .args(["info", "rs.ruffle.Ruffle"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn swf_description(info: &Result<SwfInfo, String>) -> String {
    match info {
        Ok(i) => format!(
            "Flash file (SWF)\nVersion {}\nStage {:.0} x {:.0} pixels\n{:.1} frames per second\n{} frames\nCompression: {}",
            i.version, i.width, i.height, i.frame_rate, i.frames, i.compression
        ),
        Err(e) => format!("Flash file (SWF)\nThe header could not be read: {e}"),
    }
}

const ARCHIVE_EXT: [&str; 20] = [
    "zip", "rar", "7z", "tar", "gz", "tgz", "bz2", "tbz2", "xz", "txz", "zst", "lz", "lzma", "cab", "iso",
    "jar", "war", "apk", "rpm", "deb",
];

/// D-362: a file whose pane is a listing of what is inside it.
pub fn is_archive_path(path: &str) -> bool {
    ARCHIVE_EXT.contains(&ext_of(path).as_str())
}

/// Read a bounded listing from a child with a deadline. Stop the child
/// as soon as it has produced more than the preview can show.
fn capture_limited(program: &str, args: &[&str], secs: u32, max_lines: usize) -> Result<String, String> {
    use std::os::unix::process::CommandExt as _;

    const MAX_LISTING_BYTES: usize = 256 * 1024;
    let mut child = crate::system_tools::command("timeout")
        .args(["-k", "2", &secs.to_string(), program])
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .process_group(0)
        .spawn()
        .map_err(|e| format!("could not start {program}: {e}"))?;
    let mut output = child.stdout.take().expect("piped stdout");
    let mut bytes = Vec::new();
    let read = (|| -> std::io::Result<bool> {
        let mut buffer = [0u8; 8192];
        let mut lines = 0;
        loop {
            let count = output.read(&mut buffer)?;
            if count == 0 {
                return Ok(false);
            }
            for &byte in &buffer[..count] {
                if bytes.len() == MAX_LISTING_BYTES || lines == max_lines {
                    return Ok(true);
                }
                bytes.push(byte);
                lines += usize::from(byte == b'\n');
            }
        }
    })();
    if !matches!(read, Ok(false)) {
        // SAFETY: the still-unreaped child owns the group we created above,
        // including the listing tool started by timeout.
        unsafe { libc::kill(-(child.id() as libc::pid_t), libc::SIGKILL); }
    }
    drop(output);
    let status = child.wait().map_err(|e| format!("could not wait for {program}: {e}"))?;
    let truncated = read.map_err(|e| format!("could not read the output from {program}: {e}"))?;
    if status.code() == Some(124) {
        return Err(format!("{program} took longer than {secs} seconds"));
    }
    let text = String::from_utf8_lossy(&bytes);
    if !truncated && !status.success() && text.trim().is_empty() {
        return Err(format!("{program} could not read this file"));
    }
    let mut shown = text.lines().collect::<Vec<_>>().join("\n");
    if truncated {
        shown.push_str("\n... (listing truncated)");
    }
    Ok(shown)
}

/// What `file -b` says the content is, or why it cannot say.
pub fn file_description(path: &str) -> String {
    match capture_limited("file", &["-b", "--", path], 5, 3) {
        Ok(text) if !text.trim().is_empty() => text,
        Ok(_) => "unknown content".to_string(),
        Err(_) if !tool_in_path("file") => "Install file to see what this is.".to_string(),
        Err(why) => why,
    }
}

/// D-362: the words under the summary for a file with no picture, no text and
/// no player: the list of files inside an archive, or what the content is.
/// Slow (starts 7z or file); call it off the main thread.
pub fn describe_file(path: &str) -> String {
    if is_archive_path(path) {
        if !tool_in_path("7z") {
            return "Install 7zip to see what is inside this archive.".to_string();
        }
        return match capture_limited("7z", &["l", "-bd", "-y", "--", path], 20, 300) {
            Ok(list) => format!("Contents\n{}", list.trim_end()),
            Err(why) => format!("{}\nThe archive list is not available: {why}.", file_description(path)),
        };
    }
    format!("Content: {}", file_description(path))
}

// ---- D-418 / D-419: Windows shortcuts and Outlook messages, pure Rust ----

fn le16(d: &[u8], at: usize) -> Option<u16> {
    d.get(at..at.checked_add(2)?).map(|b| u16::from_le_bytes([b[0], b[1]]))
}

fn le32(d: &[u8], at: usize) -> Option<u32> {
    d.get(at..at.checked_add(4)?).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

fn le64(d: &[u8], at: usize) -> Option<u64> {
    let b = d.get(at..at.checked_add(8)?)?;
    let mut a = [0u8; 8];
    a.copy_from_slice(b);
    Some(u64::from_le_bytes(a))
}

fn read_limited(path: &str, cap: u64) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(cap).read_to_end(&mut buf))
        .map_err(|e| format!("cannot read the file: {e}"))?;
    Ok(buf)
}

fn utf16_lossy(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    String::from_utf16_lossy(&units).trim_end_matches('\0').to_string()
}

fn latin1(bytes: &[u8]) -> String {
    bytes.iter().take_while(|&&b| b != 0).map(|&b| b as char).collect()
}

/// A NUL-terminated string at `at` (ANSI as latin-1, or UTF-16LE).
fn cstr_at(d: &[u8], at: usize, wide: bool) -> Option<String> {
    let rest = d.get(at..)?;
    if wide {
        let end = rest.chunks_exact(2).position(|c| c == [0, 0]).map_or(rest.len() & !1, |i| i * 2);
        Some(utf16_lossy(&rest[..end]))
    } else {
        let end = rest.iter().position(|&b| b == 0).unwrap_or(rest.len());
        Some(latin1(&rest[..end]))
    }
}

/// D-419: a Windows FILETIME as "YYYY-MM-DD HH:MM" in UTC. None for zero or
/// a value outside years 1601..9999.
fn filetime_text(ft: u64) -> Option<String> {
    if ft == 0 {
        return None;
    }
    let secs = (ft / 10_000_000) as i64;
    let days = secs.div_euclid(86_400) - 134_774; // days from 1601-01-01 to 1970-01-01
    let rem = secs.rem_euclid(86_400);
    // civil-from-days (Howard Hinnant)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    if !(1601..=9999).contains(&y) {
        return None;
    }
    Some(format!("{y:04}-{m:02}-{d:02} {:02}:{:02}", rem / 3600, rem % 3600 / 60))
}

/// D-418: reads a Windows .lnk (MS-SHLLINK) and says where it points.
/// Every offset is bounds-checked; a damaged file is an Err, never a panic.
pub fn lnk_preview(path: &str) -> Result<String, String> {
    let d = read_limited(path, 1 << 20)?;
    if d.len() < 76 || le32(&d, 0) != Some(0x4C) {
        return Err("not a Windows shortcut (bad header)".into());
    }
    const CLSID: [u8; 16] = [0x01, 0x14, 0x02, 0, 0, 0, 0, 0, 0xC0, 0, 0, 0, 0, 0, 0, 0x46];
    if d[4..20] != CLSID {
        return Err("not a Windows shortcut (bad class id)".into());
    }
    let flags = le32(&d, 0x14).ok_or("truncated")?;
    let size = le32(&d, 0x34).ok_or("truncated")?;
    let written = le64(&d, 0x2C).ok_or("truncated")?;
    let mut pos = 76usize;
    if flags & 1 != 0 {
        let n = le16(&d, pos).ok_or("truncated target list")? as usize;
        pos = pos.checked_add(2 + n).filter(|&p| p <= d.len()).ok_or("truncated target list")?;
    }
    let mut target = String::new();
    if flags & 2 != 0 {
        let info = pos;
        let total = le32(&d, info).ok_or("truncated link info")? as usize;
        let end = info.checked_add(total).filter(|&e| e <= d.len() && total >= 0x1C).ok_or("truncated link info")?;
        let blob = &d[info..end];
        let head = le32(blob, 4).ok_or("truncated link info")? as usize;
        let lf = le32(blob, 8).ok_or("truncated link info")?;
        let uni = head >= 0x24;
        let mut base = String::new();
        if lf & 1 != 0 {
            let off = if uni { le32(blob, 0x1C) } else { None }.filter(|&o| o != 0).map(|o| (o as usize, true));
            let off = off.or_else(|| le32(blob, 0x10).map(|o| (o as usize, false)));
            if let Some((o, w)) = off {
                base = cstr_at(blob, o, w).unwrap_or_default();
            }
        }
        let mut suffix_ansi = le32(blob, 0x18).and_then(|o| cstr_at(blob, o as usize, false));
        if uni {
            if let Some(o) = le32(blob, 0x20).filter(|&o| o != 0) {
                suffix_ansi = cstr_at(blob, o as usize, true).or(suffix_ansi);
            }
        }
        let suffix = suffix_ansi.unwrap_or_default();
        if lf & 2 != 0 {
            if let Some(cn) = le32(blob, 0x14).map(|o| o as usize) {
                let cnrl = blob.get(cn..).unwrap_or(&[]);
                let name_off = le32(cnrl, 8).unwrap_or(0) as usize;
                let mut net = cstr_at(cnrl, name_off, false).unwrap_or_default();
                if name_off > 0x14 {
                    if let Some(o) = le32(cnrl, 20).filter(|&o| o != 0) {
                        net = cstr_at(cnrl, o as usize, true).unwrap_or(net);
                    }
                }
                if base.is_empty() {
                    base = net;
                }
            }
        }
        target = base;
        if !suffix.is_empty() {
            if !target.is_empty() && !target.ends_with('\\') {
                target.push('\\');
            }
            target.push_str(&suffix);
        }
        pos = end;
    }
    let wide = flags & 0x80 != 0;
    let mut strings: Vec<(u32, &str, Option<String>)> = Vec::new();
    for (bit, label) in [(4u32, "Comment"), (8, "Relative path"), (0x10, "Start in"), (0x20, "Arguments"), (0x40, "Icon")] {
        let mut val = None;
        if flags & bit != 0 {
            let Some(n) = le16(&d, pos) else { break };
            let bytes = n as usize * if wide { 2 } else { 1 };
            let Some(s) = d.get(pos + 2..pos + 2 + bytes) else { break };
            val = Some(if wide { utf16_lossy(s) } else { latin1(s) });
            pos += 2 + bytes;
        }
        strings.push((bit, label, val));
    }
    let mut out = String::from("Windows shortcut");
    let mut line = |label: &str, v: &str| {
        if !v.is_empty() {
            out.push_str(&format!("\n{label}: {v}"));
        }
    };
    line("Points to", &target);
    for want in ["Relative path", "Start in", "Arguments", "Comment"] {
        if let Some((_, _, Some(v))) = strings.iter().find(|(_, l, _)| *l == want) {
            line(want, v);
        }
    }
    if size > 0 {
        line("Target size", &crate::native_core::fmt_size(u64::from(size)));
    }
    if let Some(t) = filetime_text(written) {
        line("Target modified", &t);
    }
    Ok(out)
}

const CFB_END: u32 = 0xFFFF_FFFE;
const CFB_FREE: u32 = 0xFFFF_FFFF;

struct CfbEntry {
    name: String,
    kind: u8,
    left: u32,
    right: u32,
    child: u32,
    start: u32,
    size: u64,
}

struct Cfb {
    d: Vec<u8>,
    ss: usize,
    sectors: usize,
    fat: Vec<u32>,
    dir: Vec<CfbEntry>,
    minifat: Vec<u32>,
    mini: Vec<u8>,
    cutoff: u64,
}

impl Cfb {
    fn chain(d: &[u8], ss: usize, fat: &[u32], start: u32, limit: usize) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        let mut id = start;
        let mut steps = 0usize;
        while id != CFB_END {
            steps += 1;
            if steps > limit || id as usize >= fat.len().max(limit) {
                return Err("sector chain loops or runs past the file".into());
            }
            let at = (id as usize + 1) * ss;
            out.extend_from_slice(d.get(at..at + ss).ok_or("a sector lies beyond the end of the file")?);
            id = *fat.get(id as usize).ok_or("sector chain leaves the table")?;
            if id == CFB_FREE {
                return Err("sector chain reaches a free sector".into());
            }
        }
        Ok(out)
    }

    fn open(d: Vec<u8>) -> Result<Cfb, String> {
        if d.len() < 512 || d[..8] != [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1] {
            return Err("not an Outlook message (no OLE2 header)".into());
        }
        let shift = le16(&d, 0x1E).ok_or("truncated")?;
        let mshift = le16(&d, 0x20).ok_or("truncated")?;
        if !(shift == 9 || shift == 12) || mshift != 6 {
            return Err("unsupported sector size".into());
        }
        let ss = 1usize << shift;
        let sectors = d.len() / ss;
        let limit = sectors + 1;
        let nfat = le32(&d, 0x2C).ok_or("truncated")? as usize;
        let dir_start = le32(&d, 0x30).ok_or("truncated")?;
        let cutoff = u64::from(le32(&d, 0x38).ok_or("truncated")?);
        let mf_start = le32(&d, 0x3C).ok_or("truncated")?;
        let mut difat_at = le32(&d, 0x44).ok_or("truncated")?;
        if nfat > sectors {
            return Err("more table sectors than the file holds".into());
        }
        let mut fat_ids: Vec<u32> = Vec::new();
        for i in 0..109 {
            let v = le32(&d, 0x4C + i * 4).ok_or("truncated")?;
            if v != CFB_FREE && v != CFB_END {
                fat_ids.push(v);
            }
        }
        let mut hops = 0;
        while difat_at != CFB_END && difat_at != CFB_FREE {
            hops += 1;
            if hops > limit {
                return Err("the index chain loops".into());
            }
            let at = (difat_at as usize + 1) * ss;
            let sec = d.get(at..at + ss).ok_or("an index sector lies beyond the end of the file")?;
            for i in 0..ss / 4 - 1 {
                let v = le32(sec, i * 4).ok_or("truncated")?;
                if v != CFB_FREE && v != CFB_END {
                    fat_ids.push(v);
                }
            }
            difat_at = le32(sec, ss - 4).ok_or("truncated")?;
        }
        let mut fat = Vec::new();
        for id in fat_ids.iter().take(limit) {
            let at = (*id as usize + 1) * ss;
            let sec = d.get(at..at + ss).ok_or("a table sector lies beyond the end of the file")?;
            fat.extend(sec.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])));
        }
        let dir_bytes = Self::chain(&d, ss, &fat, dir_start, limit)?;
        let mut dir = Vec::new();
        for e in dir_bytes.chunks_exact(128) {
            let nlen = (le16(e, 64).unwrap_or(0) as usize).min(64);
            dir.push(CfbEntry {
                name: utf16_lossy(&e[..nlen.saturating_sub(2) & !1]),
                kind: e[66],
                left: le32(e, 68).unwrap_or(CFB_FREE),
                right: le32(e, 72).unwrap_or(CFB_FREE),
                child: le32(e, 76).unwrap_or(CFB_FREE),
                start: le32(e, 116).unwrap_or(CFB_END),
                size: le64(e, 120).unwrap_or(0),
            });
        }
        if dir.is_empty() || dir[0].kind != 5 {
            return Err("the message has no root entry".into());
        }
        let minifat = if mf_start == CFB_END || mf_start == CFB_FREE {
            Vec::new()
        } else {
            Self::chain(&d, ss, &fat, mf_start, limit)?
                .chunks_exact(4)
                .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
                .collect()
        };
        let mut mini = Vec::new();
        let (rs, rsize) = (dir[0].start, dir[0].size);
        if rs != CFB_END && rs != CFB_FREE && rsize > 0 {
            mini = Self::chain(&d, ss, &fat, rs, limit)?;
            mini.truncate(rsize.min(mini.len() as u64) as usize);
        }
        Ok(Cfb { d, ss, sectors, fat, dir, minifat, mini, cutoff })
    }

    /// Entry ids in the tree under `parent` (siblings only, loop-safe).
    fn children(&self, parent: usize) -> Vec<usize> {
        let mut out = Vec::new();
        let mut stack = vec![self.dir[parent].child];
        while let Some(id) = stack.pop() {
            let i = id as usize;
            if id == CFB_FREE || i >= self.dir.len() || out.contains(&i) || out.len() > self.dir.len() {
                continue;
            }
            out.push(i);
            stack.push(self.dir[i].left);
            stack.push(self.dir[i].right);
        }
        out
    }

    fn read(&self, i: usize) -> Result<Vec<u8>, String> {
        let e = &self.dir[i];
        if e.size > 64 << 20 {
            return Err("stream too large".into());
        }
        let size = e.size as usize;
        if e.size < self.cutoff {
            let mut out = Vec::new();
            let mut id = e.start;
            let mut steps = 0;
            while id != CFB_END && out.len() < size {
                steps += 1;
                if steps > self.minifat.len() + 1 {
                    return Err("small-stream chain loops".into());
                }
                let at = (id as usize) * 64;
                out.extend_from_slice(self.mini.get(at..at + 64).ok_or("small-stream sector out of range")?);
                id = *self.minifat.get(id as usize).ok_or("small-stream chain leaves the table")?;
            }
            out.truncate(size);
            Ok(out)
        } else {
            let mut out = Self::chain(&self.d, self.ss, &self.fat, e.start, self.sectors + 1)?;
            out.truncate(size);
            Ok(out)
        }
    }

    fn find(&self, parent: usize, name: &str) -> Option<usize> {
        self.children(parent).into_iter().find(|&i| self.dir[i].name.eq_ignore_ascii_case(name))
    }

    /// A text property of `parent`: tries UTF-16 (001F) then 8-bit (001E).
    fn text(&self, parent: usize, id: &str) -> Option<String> {
        if let Some(i) = self.find(parent, &format!("__substg1.0_{id}001F")) {
            return self.read(i).ok().map(|b| utf16_lossy(&b));
        }
        let i = self.find(parent, &format!("__substg1.0_{id}001E"))?;
        self.read(i).ok().map(|b| latin1(&b))
    }
}

/// D-419: reads an Outlook .msg (a Compound File) and shows the headers,
/// attachment names and the plain-text body. Damaged files are an Err.
pub fn msg_preview(path: &str) -> Result<String, String> {
    let cfb = Cfb::open(read_limited(path, 64 << 20)?)?;
    let clean = |s: String| s.replace('\r', "").trim().to_string();
    let get = |id: &str| cfb.text(0, id).map(clean).filter(|s| !s.is_empty());
    let subject = get("0037");
    let name = get("0C1A");
    let email = get("5D01").or_else(|| get("0C1F"));
    let to = get("0E04");
    let cc = get("0E03");
    let body = cfb.text(0, "1000").map(|s| s.replace('\r', ""));
    let mut date = None;
    if let Some(p) = cfb.find(0, "__properties_version1.0") {
        let props = cfb.read(p)?;
        for want in [0x0039_0040u32, 0x0E06_0040] {
            for e in props.get(32..).unwrap_or(&[]).chunks_exact(16) {
                if le32(e, 0) == Some(want) {
                    date = le64(e, 8).and_then(filetime_text);
                    break;
                }
            }
            if date.is_some() {
                break;
            }
        }
    }
    let mut files = Vec::new();
    for i in cfb.children(0) {
        if cfb.dir[i].kind == 1 && cfb.dir[i].name.starts_with("__attach_version1.0_#") {
            let n = cfb.text(i, "3707").or_else(|| cfb.text(i, "3704")).map(clean).filter(|s| !s.is_empty());
            files.push(n.unwrap_or_else(|| "(unnamed)".into()));
        }
    }
    if subject.is_none() && name.is_none() && body.is_none() && files.is_empty() {
        return Err("this OLE2 file holds no message properties".into());
    }
    let mut out = String::from("Outlook message");
    let from = match (name, email) {
        (Some(n), Some(e)) if n != e => Some(format!("{n} <{e}>")),
        (Some(n), _) => Some(n),
        (None, e) => e,
    };
    for (label, v) in [("From", from), ("To", to), ("Cc", cc), ("Date", date.map(|d| format!("{d} UTC"))), ("Subject", subject)] {
        if let Some(v) = v {
            out.push_str(&format!("\n{label}: {v}"));
        }
    }
    if !files.is_empty() {
        out.push_str(&format!("\nAttachments: {}", files.join(", ")));
    }
    if let Some(b) = body {
        let b: String = b.trim().chars().take(20_000).collect();
        if !b.is_empty() {
            out.push_str("\n\n");
            out.push_str(&b);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    /// A one-page PDF with valid cross-reference offsets.
    fn tiny_pdf() -> Vec<u8> {
        let objs = [
            "<< /Type /Catalog /Pages 2 0 R >>",
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] >>",
        ];
        let mut out = b"%PDF-1.4\n".to_vec();
        let mut offsets = Vec::new();
        for (i, body) in objs.iter().enumerate() {
            offsets.push(out.len());
            out.extend_from_slice(format!("{} 0 obj\n{body}\nendobj\n", i + 1).as_bytes());
        }
        let xref = out.len();
        out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
        for o in offsets {
            out.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
        }
        out.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1).as_bytes());
        out
    }

    /// D-396 (S6): the document converters run with no network where the
    /// machine allows it. Checks the wrapper itself has no route out: inside
    /// it, only the loopback device exists.
    #[test]
    fn private_tool_path_fixture() {
        if std::env::var_os("WF_TEST_TOOL_PATH").is_some() {
            let result = file_description("/nonexistent-wayfinder-fixture");
            assert!(!result.contains("fake helper was used"), "internal tools must ignore writable PATH entries");
        }
    }

    #[test]
    fn audit_mutation_0943_internal_listing_tool_uses_the_system_path() {
        use std::os::unix::fs::PermissionsExt as _;
        let fake = std::env::temp_dir().join(format!("wf-helper-path-{}", std::process::id()));
        std::fs::create_dir_all(&fake).unwrap();
        let helper = fake.join("file");
        std::fs::write(&helper, "#!/bin/sh\nprintf 'fake helper was used\\n'\n").unwrap();
        std::fs::set_permissions(&helper, std::fs::Permissions::from_mode(0o700)).unwrap();
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["private_tool_path_fixture", "--nocapture"])
            .env("WF_TEST_TOOL_PATH", "1")
            .env("PATH", format!("{}:/usr/bin:/bin", fake.display()))
            .output().unwrap();
        std::fs::remove_dir_all(fake).unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    }

    #[test]
    fn audit_mutation_0943_archive_listing_bounds_even_a_single_long_line() {
        let printed = capture_limited("printf", &["%01000000d", "0"], 5, 3).unwrap();
        assert!(printed.len() < 300_000, "listing consumed {} bytes from a single line", printed.len());
        assert!(printed.ends_with("... (listing truncated)"));
    }

    #[test]
    fn converters_run_without_network_d396() {
        let Some(_) = offline_prefix() else {
            eprintln!("user namespaces off here; skipped");
            return;
        };
        let out = offline_command("sh").arg("-c").arg("cat /proc/net/dev").output().unwrap();
        assert!(out.status.success());
        let text = String::from_utf8_lossy(&out.stdout);
        let devices: Vec<&str> = text.lines().skip(2).filter_map(|l| l.split(':').next()).map(str::trim).collect();
        assert_eq!(devices, ["lo"], "{text}");
    }

    /// D-395: the drawn-page cache grew for ever. Three old 300 MB pages
    /// (sparse, so the test writes almost nothing) sit in the cache; drawing
    /// one more page must bring it back under the cap, oldest first, and keep
    /// the page just drawn.
    #[test]
    fn page_cache_stays_under_its_cap_d395() {
        if Command::new("pdftoppm").arg("-v").output().is_err() {
            eprintln!("pdftoppm missing; skipped");
            return;
        }
        let root = std::env::temp_dir().join(format!("wf-d395-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let cache = root.join("doc-pages");
        std::fs::create_dir_all(&cache).unwrap();
        let old = std::time::SystemTime::now() - Duration::from_secs(3600);
        for i in 0..3 {
            let f = std::fs::File::create(cache.join(format!("old{i}.png"))).unwrap();
            f.set_len(300 * 1024 * 1024).unwrap();
            f.set_modified(old + Duration::from_secs(i)).unwrap();
        }
        let pdf = root.join("a.pdf");
        std::fs::write(&pdf, tiny_pdf()).unwrap();
        let drawn = render_pdf_page_in(&cache, &pdf, 1, 200, &AtomicBool::new(false)).unwrap();
        let total: u64 = std::fs::read_dir(&cache).unwrap().flatten().filter_map(|e| e.metadata().ok()).map(|m| m.len()).sum();
        let left: Vec<String> = std::fs::read_dir(&cache).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        let _ = std::fs::remove_dir_all(&root);
        assert!(drawn.exists() || left.iter().any(|n| drawn.ends_with(n)), "the page just drawn is kept: {left:?}");
        assert!(total <= DOC_CACHE_CAP, "cache holds {total} bytes, cap {DOC_CACHE_CAP}: {left:?}");
        assert!(!left.contains(&"old0.png".to_string()), "oldest goes first: {left:?}");
        assert!(left.contains(&"old2.png".to_string()), "newest old page stays: {left:?}");
    }

    /// A 550x400 pixel stage (11000 x 8000 twips), 24 fps, 12 frames.
    fn swf_body() -> Vec<u8> {
        let nbits = 15u32;
        let mut bits: Vec<bool> = Vec::new();
        let mut put = |value: u32, count: u32| {
            for i in (0..count).rev() {
                bits.push((value >> i) & 1 == 1);
            }
        };
        put(nbits, 5);
        for v in [0u32, 11000, 0, 8000] {
            put(v, nbits);
        }
        let mut body: Vec<u8> = bits
            .chunks(8)
            .map(|c| c.iter().enumerate().fold(0u8, |b, (i, on)| b | ((*on as u8) << (7 - i))))
            .collect();
        body.extend_from_slice(&[0, 24]); // 24.0 frames per second, 8.8 fixed point
        body.extend_from_slice(&12u16.to_le_bytes());
        body
    }

    fn swf(signature: &[u8; 3], compress: bool) -> Vec<u8> {
        let body = swf_body();
        let mut out = signature.to_vec();
        out.push(9);
        out.extend_from_slice(&((body.len() + 8) as u32).to_le_bytes());
        if compress {
            let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
            z.write_all(&body).unwrap();
            out.extend_from_slice(&z.finish().unwrap());
        } else {
            out.extend_from_slice(&body);
        }
        out
    }

    #[test]
    fn swf_header_parses_plain_and_zlib_files_d362() {
        for (sig, compress, name) in [(b"FWS", false, "none"), (b"CWS", true, "zlib")] {
            let info = parse_swf_header(&swf(sig, compress)).unwrap();
            assert_eq!(
                info,
                SwfInfo { compression: name, version: 9, width: 550.0, height: 400.0, frame_rate: 24.0, frames: 12 }
            );
        }
        assert!(parse_swf_header(b"GIF89a..").is_err());
        assert!(parse_swf_header(b"FWS").is_err());
        assert!(swf_description(&parse_swf_header(&swf(b"FWS", false))).contains("Stage 550 x 400 pixels"));
    }

    #[test]
    fn lzma_swf_header_parses_when_xz_is_present_d362() {
        if !tool_in_path("xz") {
            return;
        }
        // Compress the body with xz in .lzma format, then rewrap it as SWF's
        // ZWS layout: 8 bytes, 4 bytes packed length, 5 bytes props, raw stream.
        let body = swf_body();
        let mut child = Command::new("xz")
            .args(["--format=lzma", "-zc"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(&body).unwrap();
        let lzma = child.wait_with_output().unwrap().stdout;
        let mut out = b"ZWS".to_vec();
        out.push(13);
        out.extend_from_slice(&((body.len() + 8) as u32).to_le_bytes());
        out.extend_from_slice(&((lzma.len() - 13) as u32).to_le_bytes());
        out.extend_from_slice(&lzma[0..5]);
        out.extend_from_slice(&lzma[13..]);
        let info = parse_swf_header(&out).unwrap();
        assert_eq!((info.width, info.height, info.frames, info.compression), (550.0, 400.0, 12, "LZMA"));
    }

    fn bmp_head(height: i32, compression: u32) -> Vec<u8> {
        let mut h = b"BM".to_vec();
        h.extend_from_slice(&[0u8; 12]);
        h.extend_from_slice(&40u32.to_le_bytes());
        h.extend_from_slice(&32i32.to_le_bytes());
        h.extend_from_slice(&height.to_le_bytes());
        h.extend_from_slice(&1u16.to_le_bytes());
        h.extend_from_slice(&8u16.to_le_bytes());
        h.extend_from_slice(&compression.to_le_bytes());
        h
    }

    #[test]
    fn only_risky_bmp_headers_go_to_the_outside_decoders_d362() {
        assert!(bmp_header_is_unsafe(&bmp_head(8, 1)), "RLE8");
        assert!(bmp_header_is_unsafe(&bmp_head(8, 2)), "RLE4");
        assert!(bmp_header_is_unsafe(&bmp_head(-8192, 0)), "top-down");
        assert!(!bmp_header_is_unsafe(&bmp_head(8, 0)), "plain 24-bit stays in process");
        assert!(!bmp_header_is_unsafe(b"not a bitmap at all, just text....."));
    }

    #[test]
    fn documents_are_told_apart_by_extension_d362() {
        assert_eq!(doc_kind("/a/b.PDF"), Some(DocKind::Pdf));
        assert_eq!(doc_kind("/a/b.docx"), Some(DocKind::Office));
        assert_eq!(doc_kind("/a/b.eps"), Some(DocKind::PostScript));
        assert_eq!(doc_kind("/a/b.html"), Some(DocKind::Html));
        assert_eq!(doc_kind("/a/b.csv"), None, "csv stays a text preview");
        assert!(is_swf_path("/a/game.SWF"));
    }

    fn d362_scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("wf-d362-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn utf16_bytes(text: &str, big: bool, bom: bool) -> Vec<u8> {
        let mut out = Vec::new();
        if bom {
            out.extend_from_slice(if big { &[0xfe, 0xff] } else { &[0xff, 0xfe] });
        }
        for u in text.encode_utf16() {
            out.extend_from_slice(&if big { u.to_be_bytes() } else { u.to_le_bytes() });
        }
        out
    }

    #[test]
    fn utf16_text_with_a_bom_is_shown_d362() {
        let reg = "Windows Registry Editor Version 5.00\r\n[HKEY_CURRENT_USER\\Test]\r\n\"A\"=\"\u{e9}t\u{e9}\"\r\n";
        for big in [false, true] {
            let got = crate::native_core::decode_text_bytes(&utf16_bytes(reg, big, true), false);
            assert_eq!(got.as_deref(), Some(reg));
        }
        // A real file goes through read_text_preview, the function the pane calls.
        let dir = d362_scratch("reg");
        let file = dir.join("settings.REG");
        std::fs::write(&file, utf16_bytes(reg, false, true)).unwrap();
        let shown = crate::native_core::read_text_preview(file.to_str().unwrap()).unwrap();
        assert!(shown.contains("Registry Editor") && shown.contains("\u{e9}t\u{e9}"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn utf16_text_without_a_bom_is_shown_d362() {
        let ini = "[Section]\r\nName=Value\r\nOther=Thing\r\n";
        for big in [false, true] {
            let got = crate::native_core::decode_text_bytes(&utf16_bytes(ini, big, false), false);
            assert_eq!(got.as_deref(), Some(ini));
        }
    }

    #[test]
    fn eight_bit_text_keeps_its_letters_and_data_stays_binary_d362() {
        // Windows-1252: e acute, euro sign, curly quote.
        let got = crate::native_core::decode_text_bytes(b"caf\xe9 \x80 \x93x\x94\n", false).unwrap();
        assert_eq!(got, "caf\u{e9} \u{20ac} \u{201c}x\u{201d}\n");
        // Valid UTF-8 and a UTF-8 BOM are unchanged.
        assert_eq!(crate::native_core::decode_text_bytes("\u{feff}h\u{e9}".as_bytes(), false).as_deref(), Some("h\u{e9}"));
        // A character split by the 256 KB cut is not an error.
        let mut cut = "ab".as_bytes().to_vec();
        cut.push(0xc3);
        assert_eq!(crate::native_core::decode_text_bytes(&cut, true).as_deref(), Some("ab"));
        // Zeros that are not UTF-16, and control-byte soup, stay binary.
        let mut data = vec![0u8; 64];
        data[10] = 7;
        assert!(crate::native_core::decode_text_bytes(&data, false).is_none());
        let soup: Vec<u8> = (1u8..32).cycle().take(300).collect();
        assert!(crate::native_core::decode_text_bytes(&soup, false).is_none());
    }

    #[test]
    fn upper_case_extensions_pick_the_same_viewer_d362() {
        assert_eq!(doc_kind("/x/SLIDES.PPT"), Some(DocKind::Office));
        assert_eq!(doc_kind("/x/Page.HTML"), Some(DocKind::Html));
        assert_eq!(doc_kind("/x/Report.PDF"), Some(DocKind::Pdf));
        assert!(is_swf_path("/x/GAME.SWF"));
        assert!(is_archive_path("/x/BACKUP.ZIP"));
        assert!(crate::native_core::is_image_path("/x/PHOTO.JPG"));
        assert!(crate::native_core::is_image_path("/x/Old.BMP"));
        assert!(crate::native_core::is_audio_path("/x/SONG.RMI"));
        assert!(crate::native_core::is_audio_path("/x/Tune.MID"));
    }

    #[test]
    fn midi_inside_a_riff_wrapper_has_a_length_d362() {
        let mut smf = b"MThd".to_vec();
        smf.extend_from_slice(&6u32.to_be_bytes());
        smf.extend_from_slice(&[0, 0, 0, 1, 0x01, 0xe0]); // format 0, one track, 480 ticks
        let track: Vec<u8> = vec![0, 0xff, 0x51, 3, 0x07, 0xa1, 0x20, 0x8f, 0x00, 0xff, 0x2f, 0];
        smf.extend_from_slice(b"MTrk");
        smf.extend_from_slice(&(track.len() as u32).to_be_bytes());
        smf.extend_from_slice(&track);
        assert_eq!(crate::native_core::midi_duration_from_bytes(&smf), Some(2.0));
        let mut rmi = b"RIFF".to_vec();
        rmi.extend_from_slice(&((smf.len() + 12) as u32).to_le_bytes());
        rmi.extend_from_slice(b"RMID");
        rmi.extend_from_slice(b"data");
        rmi.extend_from_slice(&(smf.len() as u32).to_le_bytes());
        rmi.extend_from_slice(&smf);
        assert_eq!(crate::native_core::midi_duration_from_bytes(&rmi), Some(2.0));
    }

    #[test]
    fn archive_listing_names_the_files_inside_d362() {
        if !tool_in_path("7z") {
            return;
        }
        let dir = d362_scratch("arc");
        std::fs::write(dir.join("inside-one.txt"), "hello").unwrap();
        std::fs::write(dir.join("inside-two.txt"), "world").unwrap();
        let archive = dir.join("pack.7z");
        let made = Command::new("7z")
            .args(["a", "-bd", "-y"])
            .arg(&archive)
            .arg(dir.join("inside-one.txt"))
            .arg(dir.join("inside-two.txt"))
            .stdout(Stdio::null())
            .status()
            .unwrap();
        assert!(made.success());
        let said = describe_file(archive.to_str().unwrap());
        assert!(said.starts_with("Contents") && said.contains("inside-one.txt") && said.contains("inside-two.txt"), "{said}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn unreadable_binary_says_what_it_is_d362() {
        let dir = d362_scratch("bin");
        let file = dir.join("carved.bin");
        let mut bytes = vec![0u8; 2048];
        bytes[..4].copy_from_slice(b"\x7fELF");
        std::fs::write(&file, &bytes).unwrap();
        let said = describe_file(file.to_str().unwrap());
        assert!(said.starts_with("Content: "), "{said}");
        assert!(said.len() > "Content: ".len());
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Coverage harness (not run by default): prints, for each path in the
    /// file named by WAYFINDER_COVERAGE_LIST, which viewer the pane picks and
    /// whether it produced content. Run with `--ignored`.
    #[test]
    #[ignore]
    fn coverage_paths_d362() {
        let Ok(list) = std::env::var("WAYFINDER_COVERAGE_LIST") else { return };
        for path in std::fs::read_to_string(list).unwrap().lines() {
            let kind = if crate::native_core::is_image_path(path) {
                "image"
            } else if crate::native_core::is_audio_path(path) {
                "audio"
            } else if crate::native_core::is_video_path(path) {
                "video"
            } else if doc_kind(path).is_some() {
                "doc"
            } else if is_swf_path(path) {
                "swf"
            } else if is_archive_path(path) {
                "archive"
            } else {
                match crate::native_core::read_text_preview(path) {
                    Ok(_) => "text",
                    Err(e) => e.leak(),
                }
            };
            println!("{kind}\t{path}");
        }
    }

    /// D-417: metafile pictures go through LibreOffice.
    #[test]
    fn metafiles_are_office_d417() {
        assert_eq!(doc_kind("x.wmf"), Some(DocKind::Office));
        assert_eq!(doc_kind("X.EMF"), Some(DocKind::Office));
    }

    fn d418_scratch(name: &str) -> PathBuf {
        let dir = crate::native_core::scratch_root().join(format!("wf-d418-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir.join(name)
    }

    fn u16le(s: &str) -> Vec<u8> {
        s.encode_utf16().flat_map(|u| u.to_le_bytes()).collect()
    }

    fn lnk_bytes() -> Vec<u8> {
        let mut h = vec![0u8; 76];
        h[0] = 0x4C;
        h[4..20].copy_from_slice(&[0x01, 0x14, 0x02, 0, 0, 0, 0, 0, 0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
        // IDList + LinkInfo + Name + Relative + Arguments, Unicode
        let flags: u32 = 1 | 2 | 4 | 8 | 0x20 | 0x80;
        h[0x14..0x18].copy_from_slice(&flags.to_le_bytes());
        h[0x34..0x38].copy_from_slice(&1_258_291u32.to_le_bytes());
        // 2005-04-26 04:14 UTC
        let ft: u64 = (1_114_488_840u64 + 11_644_473_600) * 10_000_000;
        h[0x2C..0x34].copy_from_slice(&ft.to_le_bytes());
        h.extend_from_slice(&[4, 0, 1, 2, 3, 4]); // IDList of 4 bytes
        let base = b"C:\\Program Files\\App\\app.exe\0";
        let mut info = vec![0u8; 0x1C];
        let off = info.len() as u32;
        info[0x08..0x0C].copy_from_slice(&1u32.to_le_bytes());
        info[0x10..0x14].copy_from_slice(&off.to_le_bytes());
        info.extend_from_slice(base);
        let sfx = info.len() as u32;
        info[0x18..0x1C].copy_from_slice(&sfx.to_le_bytes());
        info.push(0);
        info[0x04..0x08].copy_from_slice(&0x1Cu32.to_le_bytes());
        let total = info.len() as u32;
        info[0..4].copy_from_slice(&total.to_le_bytes());
        h.extend(info);
        for s in ["Runs the app", "..\\app.exe", "-x -y"] {
            h.extend_from_slice(&(s.chars().count() as u16).to_le_bytes());
            h.extend(u16le(s));
        }
        h
    }

    #[test]
    fn lnk_reads_target_d418() {
        let p = d418_scratch("a.lnk");
        std::fs::write(&p, lnk_bytes()).unwrap();
        let text = lnk_preview(p.to_str().unwrap()).unwrap();
        eprintln!("{text}");
        assert!(text.starts_with("Windows shortcut"));
        assert!(text.contains("Points to: C:\\Program Files\\App\\app.exe"));
        assert!(text.contains("Relative path: ..\\app.exe"));
        assert!(text.contains("Arguments: -x -y"));
        assert!(text.contains("Comment: Runs the app"));
        assert!(text.contains("Target modified: 2005-04-26 04:14"), "{text}");
        assert!(text.contains("Target size: "));
    }

    #[test]
    fn lnk_damage_is_an_error_d418() {
        let full = lnk_bytes();
        for cut in (0..full.len()).step_by(3) {
            let p = d418_scratch("cut.lnk");
            std::fs::write(&p, &full[..cut]).unwrap();
            let r = lnk_preview(p.to_str().unwrap());
            if cut < 76 {
                assert!(r.is_err(), "cut {cut}");
            }
        }
        let p = d418_scratch("junk.lnk");
        std::fs::write(&p, (0..500u32).map(|i| (i * 31 % 251) as u8).collect::<Vec<_>>()).unwrap();
        assert!(lnk_preview(p.to_str().unwrap()).is_err());
    }

    /// A minimal CFB: every stream in the mini stream, one attachment storage.
    fn msg_bytes(loop_fat: bool) -> Vec<u8> {
        let streams: Vec<(&str, Vec<u8>)> = vec![
            ("__substg1.0_0037001F", u16le("Quarterly report")),
            ("__substg1.0_0C1A001F", u16le("Ann Lee")),
            ("__substg1.0_5D01001F", u16le("ann@example.com")),
            ("__substg1.0_1000001E", b"Hello there,\r\nsee attached.".to_vec()),
            ("__properties_version1.0", {
                let mut p = vec![0u8; 32];
                p.extend_from_slice(&0x0039_0040u32.to_le_bytes());
                p.extend_from_slice(&0u32.to_le_bytes());
                p.extend_from_slice(&((1_078_136_520u64 + 11_644_473_600) * 10_000_000).to_le_bytes());
                p
            }),
            ("__substg1.0_3707001F", u16le("report.xls")),
        ];
        // entries: 0 root, 1..=5 top streams, 6 attach storage, 7 attach stream
        let mut mini = Vec::new();
        let mut places = Vec::new();
        for (_, data) in &streams {
            places.push((mini.len() / 64, data.len()));
            mini.extend_from_slice(data);
            mini.resize(mini.len().div_ceil(64) * 64, 0);
        }
        let nmini = mini.len() / 64;
        let msec = mini.len().div_ceil(512);
        mini.resize(msec * 512, 0);
        let ndir = 2usize; // 8 entries = 2 sectors
        let mf_sector = 1 + ndir;
        let first_mini = mf_sector + 1;
        let total = first_mini + msec;
        let mut fat = vec![CFB_FREE; 128];
        fat[0] = 0xFFFF_FFFD;
        fat[1] = 2;
        fat[2] = CFB_END;
        fat[mf_sector] = CFB_END;
        for i in 0..msec {
            fat[first_mini + i] = if i + 1 == msec { CFB_END } else { (first_mini + i + 1) as u32 };
        }
        if loop_fat {
            fat[2] = 1;
        }
        let mut minifat = vec![CFB_FREE; 128];
        for (i, v) in minifat.iter_mut().enumerate().take(nmini) {
            *v = if i + 1 == nmini { CFB_END } else { (i + 1) as u32 };
        }
        // each stream's own chain: rebuild per stream
        let mut k = 0;
        for (_, data) in &streams {
            let n = data.len().div_ceil(64);
            for j in 0..n {
                minifat[k + j] = if j + 1 == n { CFB_END } else { (k + j + 1) as u32 };
            }
            k += n;
        }
        let entry = |name: &str, kind: u8, l: u32, r: u32, c: u32, start: u32, size: u64| {
            let mut e = vec![0u8; 128];
            let n = u16le(name);
            e[..n.len()].copy_from_slice(&n);
            e[64..66].copy_from_slice(&((n.len() + 2) as u16).to_le_bytes());
            e[66] = kind;
            e[68..72].copy_from_slice(&l.to_le_bytes());
            e[72..76].copy_from_slice(&r.to_le_bytes());
            e[76..80].copy_from_slice(&c.to_le_bytes());
            e[116..120].copy_from_slice(&start.to_le_bytes());
            e[120..128].copy_from_slice(&size.to_le_bytes());
            e
        };
        let mut dir = Vec::new();
        dir.extend(entry("Root Entry", 5, CFB_FREE, CFB_FREE, 1, first_mini as u32, mini.len() as u64));
        for i in 0..5 {
            let right = if i < 4 { (i + 2) as u32 } else { 6 };
            dir.extend(entry(streams[i].0, 2, CFB_FREE, right, CFB_FREE, places[i].0 as u32, places[i].1 as u64));
        }
        dir.extend(entry("__attach_version1.0_#00000000", 1, CFB_FREE, CFB_FREE, 7, 0, 0));
        dir.extend(entry(streams[5].0, 2, CFB_FREE, CFB_FREE, CFB_FREE, places[5].0 as u32, places[5].1 as u64));
        dir.resize(ndir * 512, 0);
        let mut h = vec![0u8; 512];
        h[..8].copy_from_slice(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]);
        h[0x1E..0x20].copy_from_slice(&9u16.to_le_bytes());
        h[0x20..0x22].copy_from_slice(&6u16.to_le_bytes());
        h[0x2C..0x30].copy_from_slice(&1u32.to_le_bytes());
        h[0x30..0x34].copy_from_slice(&1u32.to_le_bytes());
        h[0x38..0x3C].copy_from_slice(&4096u32.to_le_bytes());
        h[0x3C..0x40].copy_from_slice(&(mf_sector as u32).to_le_bytes());
        h[0x40..0x44].copy_from_slice(&1u32.to_le_bytes());
        h[0x44..0x48].copy_from_slice(&CFB_END.to_le_bytes());
        for i in 0..109 {
            let v = if i == 0 { 0 } else { CFB_FREE };
            h[0x4C + i * 4..0x50 + i * 4].copy_from_slice(&v.to_le_bytes());
        }
        let mut out = h;
        out.extend(fat.iter().flat_map(|v| v.to_le_bytes()));
        out.extend(dir);
        out.extend(minifat.iter().flat_map(|v| v.to_le_bytes()));
        out.extend(mini);
        assert_eq!(out.len(), (total + 1) * 512);
        out
    }

    #[test]
    fn msg_reads_headers_d419() {
        let p = d418_scratch("a.msg");
        std::fs::write(&p, msg_bytes(false)).unwrap();
        let text = msg_preview(p.to_str().unwrap()).unwrap();
        eprintln!("{text}");
        assert!(text.starts_with("Outlook message"));
        assert!(text.contains("From: Ann Lee <ann@example.com>"));
        assert!(text.contains("Subject: Quarterly report"));
        assert!(text.contains("Attachments: report.xls"));
        assert!(text.contains("Date: 2004-03-01 10:22 UTC"), "{text}");
        assert!(text.contains("Hello there,\nsee attached."));
    }

    #[test]
    fn msg_damage_is_an_error_d419() {
        let p = d418_scratch("loop.msg");
        std::fs::write(&p, msg_bytes(true)).unwrap();
        assert!(msg_preview(p.to_str().unwrap()).is_err());
        let full = msg_bytes(false);
        for cut in [0usize, 7, 100, 511, 600, 1500] {
            std::fs::write(&p, &full[..cut]).unwrap();
            let _ = msg_preview(p.to_str().unwrap());
        }
        std::fs::write(&p, &full[..511]).unwrap();
        assert!(msg_preview(p.to_str().unwrap()).is_err());
        std::fs::write(&p, (0..4000u32).map(|i| (i * 37 % 253) as u8).collect::<Vec<_>>()).unwrap();
        assert!(msg_preview(p.to_str().unwrap()).is_err());
    }

}

/// D-404: the rows of a cut-off PNG that still decode, as 8-bit RGBA.
/// `(pixels, width, rows)`; `None` when no whole row survives or the file is a
/// kind this reader does not handle (interlaced, 16-bit, unknown colour type).
/// gdk-pixbuf, ffmpeg and ImageMagick all refuse a PNG whose data stops early;
/// the top of the picture is still there. Reads at most 64 MB.
pub fn partial_png_rgba(path: &str) -> Option<(Vec<u8>, u32, u32)> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path).ok()?.take(64 * 1024 * 1024).read_to_end(&mut bytes).ok()?;
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return None;
    }
    let (mut width, mut height, mut depth, mut color, mut interlace) = (0usize, 0usize, 0u8, 0u8, 1u8);
    let mut palette: Vec<u8> = Vec::new();
    let mut alpha_table: Vec<u8> = Vec::new();
    let mut idat: Vec<u8> = Vec::new();
    let mut pos = 8usize;
    while pos + 8 <= bytes.len() {
        let len = u32::from_be_bytes(bytes[pos..pos + 4].try_into().ok()?) as usize;
        let kind = &bytes[pos + 4..pos + 8];
        let body_start = pos + 8;
        // A chunk cut short still gives the data it has: that is the point.
        let body_end = body_start.saturating_add(len).min(bytes.len());
        let body = &bytes[body_start..body_end];
        match kind {
            b"IHDR" if body.len() >= 13 => {
                width = u32::from_be_bytes(body[0..4].try_into().ok()?) as usize;
                height = u32::from_be_bytes(body[4..8].try_into().ok()?) as usize;
                depth = body[8];
                color = body[9];
                interlace = body[12];
            }
            b"PLTE" => palette = body.to_vec(),
            b"tRNS" => alpha_table = body.to_vec(),
            b"IDAT" => idat.extend_from_slice(body),
            b"IEND" => break,
            _ => {}
        }
        pos = body_end.saturating_add(4);
    }
    if width == 0 || height == 0 || width > 16384 || height > 16384 || depth != 8 || interlace != 0 {
        return None;
    }
    let channels = match color {
        0 | 3 => 1usize,
        2 => 3,
        4 => 2,
        6 => 4,
        _ => return None,
    };
    if color == 3 && palette.len() < 3 {
        return None;
    }
    let row_len = width * channels;
    let mut raw = Vec::new();
    // The decoder stops at the cut; what it produced before that is kept.
    let _ = flate2::read::ZlibDecoder::new(&idat[..]).take((row_len as u64 + 1) * height as u64).read_to_end(&mut raw);
    let rows = (raw.len() / (row_len + 1)).min(height);
    if rows == 0 {
        return None;
    }
    let mut prev = vec![0u8; row_len];
    let mut cur = vec![0u8; row_len];
    let mut out = Vec::with_capacity(rows * width * 4);
    for r in 0..rows {
        let line = &raw[r * (row_len + 1)..(r + 1) * (row_len + 1)];
        let filter = line[0];
        for i in 0..row_len {
            let x = line[i + 1];
            let a = if i >= channels { cur[i - channels] } else { 0 };
            let b = prev[i];
            let c = if i >= channels { prev[i - channels] } else { 0 };
            cur[i] = match filter {
                0 => x,
                1 => x.wrapping_add(a),
                2 => x.wrapping_add(b),
                3 => x.wrapping_add(((a as u16 + b as u16) / 2) as u8),
                4 => {
                    let (pa, pb, pc) = (
                        (b as i32 - c as i32).abs(),
                        (a as i32 - c as i32).abs(),
                        (a as i32 + b as i32 - 2 * c as i32).abs(),
                    );
                    let pred = if pa <= pb && pa <= pc { a } else if pb <= pc { b } else { c };
                    x.wrapping_add(pred)
                }
                _ => return None,
            };
        }
        for px in cur.chunks(channels) {
            match color {
                0 => out.extend_from_slice(&[px[0], px[0], px[0], 255]),
                2 => out.extend_from_slice(&[px[0], px[1], px[2], 255]),
                3 => {
                    let i = px[0] as usize;
                    let rgb = palette.get(i * 3..i * 3 + 3).unwrap_or(&[0, 0, 0]);
                    out.extend_from_slice(&[rgb[0], rgb[1], rgb[2], alpha_table.get(i).copied().unwrap_or(255)]);
                }
                4 => out.extend_from_slice(&[px[0], px[0], px[0], px[1]]),
                _ => out.extend_from_slice(&[px[0], px[1], px[2], px[3]]),
            }
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    Some((out, width as u32, rows as u32))
}

/// D-404: an 8-bit or 4-bit run-length (RLE8/RLE4) BMP decoded by hand, as
/// RGBA `(pixels, width, height)`. Handles bottom-up and top-down rows.
/// Pillow, ffmpeg and ImageMagick refuse these (the top-down ones), and
/// gdk-pixbuf refuses the top-down ones. `None` for any other BMP and for
/// headers that do not add up. A file that ends early keeps the rows it has
/// (the rest is palette entry 0). Reads at most 64 MB.
pub fn rle_bmp_rgba(path: &str) -> Option<(Vec<u8>, u32, u32)> {
    use std::io::Read;
    let mut d = Vec::new();
    std::fs::File::open(path).ok()?.take(64 * 1024 * 1024).read_to_end(&mut d).ok()?;
    if d.len() < 54 || &d[0..2] != b"BM" {
        return None;
    }
    let u32_at = |i: usize| u32::from_le_bytes([d[i], d[i + 1], d[i + 2], d[i + 3]]);
    let off = u32_at(10) as usize;
    let hs = u32_at(14) as usize;
    let (w, h) = (u32_at(18) as i32, u32_at(22) as i32);
    let bpp = u16::from_le_bytes([d[28], d[29]]);
    let comp = u32_at(30);
    let four = comp == 2;
    if hs < 40 || !((comp == 1 && bpp == 8) || (comp == 2 && bpp == 4)) || w <= 0 || h == 0 || w > 16384 || h.unsigned_abs() > 16384 {
        return None;
    }
    let (w, rows) = (w as usize, h.unsigned_abs() as usize);
    let ncol = match u32_at(46) as usize {
        0 => 1usize << bpp,
        n => n.min(1 << bpp),
    };
    let pal_at = 14 + hs;
    if pal_at + 4 * ncol > d.len() || off > d.len() {
        return None;
    }
    let colour = |v: u8| -> [u8; 4] {
        let i = (v as usize).min(ncol - 1);
        let p = &d[pal_at + 4 * i..pal_at + 4 * i + 4];
        [p[2], p[1], p[0], 255]
    };
    let mut idx = vec![0u8; w * rows];
    let (mut x, mut y, mut i) = (0usize, 0usize, off);
    let mut put = |x: usize, y: usize, v: u8| {
        if x < w && y < rows {
            idx[y * w + x] = v;
        }
    };
    while i + 1 < d.len() && y < rows {
        let (n, c) = (d[i] as usize, d[i + 1]);
        i += 2;
        if n > 0 {
            for k in 0..n {
                let v = if four { if k % 2 == 0 { c >> 4 } else { c & 15 } } else { c };
                put(x, y, v);
                x += 1;
            }
        } else {
            match c {
                0 => {
                    x = 0;
                    y += 1;
                }
                1 => break,
                2 => {
                    if i + 1 >= d.len() {
                        break;
                    }
                    x += d[i] as usize;
                    y += d[i + 1] as usize;
                    i += 2;
                }
                count => {
                    let count = count as usize;
                    let nb = if four { count.div_ceil(2) } else { count };
                    for k in 0..count {
                        let Some(&b) = d.get(i + if four { k / 2 } else { k }) else { break };
                        let v = if four { if k % 2 == 0 { b >> 4 } else { b & 15 } } else { b };
                        put(x, y, v);
                        x += 1;
                    }
                    i += nb + (nb & 1);
                }
            }
        }
    }
    let mut out = Vec::with_capacity(w * rows * 4);
    for r in 0..rows {
        let src = if h > 0 { rows - 1 - r } else { r };
        for c in 0..w {
            out.extend_from_slice(&colour(idx[src * w + c]));
        }
    }
    Some((out, w as u32, rows as u32))
}
