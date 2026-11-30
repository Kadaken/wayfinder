// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kadaken

//! What a crash says. Without this, a panic in a desktop program started from
//! a launcher prints to a terminal nobody is looking at and the window simply
//! vanishes: the user has nothing to report and nothing to send. The hook here
//! writes one file per crash with the version, the time, the message, where it
//! happened and the backtrace, and names that file on standard error.
//!
//! Deliberately plain: no GTK, no glib, no extra crates, nothing that can
//! itself fail during a panic. Both binaries install it, and `portal_main.rs`
//! can use it without pulling in any of the user interface.

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// A date a person can read, from a count of seconds, in UTC. Written out by
/// hand because a crash reporter should not depend on a date crate that could
/// itself be the thing that broke. The algorithm is the standard civil-date
/// one: shift the epoch to 1 March so leap days land at the end of the year.
fn utc_stamp(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64;
    let secs_of_day = seconds % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02} UTC",
        secs_of_day / 3_600,
        (secs_of_day % 3_600) / 60,
        secs_of_day % 60
    )
}

/// Where crash reports go: `$XDG_STATE_HOME/wayfinder`, or
/// `~/.local/state/wayfinder` when that is unset.
pub fn report_dir() -> Option<PathBuf> {
    let base = match std::env::var_os("XDG_STATE_HOME") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => {
            let home = std::env::var_os("HOME")?;
            if home.is_empty() {
                return None;
            }
            PathBuf::from(home).join(".local/state")
        }
    };
    Some(base.join("wayfinder"))
}

const MAX_REPORT_BYTES: usize = 128 * 1024;
const MAX_REPORT_TOTAL: u64 = 512 * 1024;
const MAX_REPORTS: usize = 12;

fn prune_reports(dir: &std::path::Path, newest: &std::path::Path) -> std::io::Result<()> {
    let mut reports: Vec<_> = std::fs::read_dir(dir)?
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let path = entry.path();
            let name = entry.file_name();
            let name = name.to_str()?.strip_prefix("crash-wayfinder")?;
            let timestamp = name.strip_prefix("-portal").unwrap_or(name)
                .strip_prefix('-')?.strip_suffix(".log")?.parse::<u64>().ok()?;
            let meta = std::fs::symlink_metadata(&path).ok()?;
            meta.is_file().then_some((path, timestamp, meta.len()))
        })
        .collect();
    reports.sort_unstable_by_key(|(path, stamp, _)| std::cmp::Reverse((path == newest, *stamp)));
    let mut kept = 0;
    let mut bytes = 0u64;
    for (path, _, len) in reports {
        if kept < MAX_REPORTS && bytes.saturating_add(len) <= MAX_REPORT_TOTAL {
            kept += 1;
            bytes += len;
        } else {
            std::fs::remove_file(path)?;
        }
    }
    Ok(())
}

/// Installs the panic hook. `program` names which binary crashed, so a report
/// from the file dialog is not mistaken for one from the file manager.
pub fn install(program: &'static str) {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let message = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "a panic with no message".to_string()
        };
        let place = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "an unknown place".to_string());

        let mut report = String::new();
        let _ = writeln!(report, "Wayfinder crash report");
        let _ = writeln!(report, "program: {program}");
        let _ = writeln!(report, "version: {}", env!("CARGO_PKG_VERSION"));
        let _ = writeln!(report, "time: {}", utc_stamp(seconds));
        let _ = writeln!(report, "what happened: {message}");
        let _ = writeln!(report, "where: {place}");
        let _ = writeln!(report, "\nbacktrace:\n{}", std::backtrace::Backtrace::force_capture());

        // Writing the file is best effort. A crash must still be reported on
        // standard error even when the disk is full or the home is read-only.
        let written = report_dir().and_then(|dir| {
            crate::private_fs::directory(&dir).ok()?;
            let lock = crate::private_fs::file(&dir.join("crash.lock")).ok()?;
            lock.lock().ok()?;
            let path = dir.join(format!("crash-{program}-{seconds}.log"));
            let mut file = crate::private_fs::file(&path).ok()?;
            file.set_len(0).ok()?;
            let mut end = report.len().min(MAX_REPORT_BYTES);
            while !report.is_char_boundary(end) {
                end -= 1;
            }
            file.write_all(&report.as_bytes()[..end]).ok()?;
            if let Err(error) = prune_reports(&dir, &path) {
                eprintln!("Wayfinder could not prune old crash reports: {error}");
            }
            Some(path)
        });

        eprintln!("\nWayfinder stopped because of a fault it could not recover from.");
        eprintln!("  {message}");
        eprintln!("  in {place} (version {})", env!("CARGO_PKG_VERSION"));
        match written {
            Some(path) => eprintln!(
                "A full report is in {}.",
                path.display()
            ),
            None => eprintln!(
                "The report could not be saved, so it is printed here instead:\n{report}"
            ),
        }

        eprintln!("Report this fault at https://github.com/Kadaken/wayfinder/issues");

        // Still do whatever Rust would have done, so nothing that depends on
        // the standard message changes behaviour.
        previous(info);
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audit_mutation_0943_crash_reports_stay_private_and_bounded() {
        use std::os::unix::fs::PermissionsExt as _;
        let root = std::env::temp_dir().join(format!("wf-crash-retention-{}", std::process::id()));
        let files = root.join("wayfinder");
        std::fs::create_dir_all(&files).unwrap();
        for stamp in 1..=20 {
            std::fs::write(files.join(format!("crash-wayfinder-{stamp}.log")), vec![b'x'; 100_000]).unwrap();
        }
        let related = files.join("unrelated.txt");
        std::fs::write(&related, b"keep").unwrap();
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "crash::tests::crash_link_fixture"])
            .env("XDG_STATE_HOME", &root)
            .env("WF_TEST_CRASH_LINK", "retention")
            .output().unwrap();
        let reports: Vec<_> = std::fs::read_dir(&files).unwrap().filter_map(Result::ok)
            .filter(|e| e.file_name().to_string_lossy().ends_with(".log")).collect();
        let count = reports.len();
        let total: u64 = reports.iter().map(|file| file.metadata().unwrap().len()).sum();
        let newest = reports.iter().max_by_key(|e| e.file_name().len()).unwrap();
        let newest_mode = newest.metadata().unwrap().permissions().mode() & 0o777;
        let kept_related = related.exists();
        std::fs::remove_dir_all(root).unwrap();
        assert!(!output.status.success());
        assert!(count <= 12 && total <= 512 * 1024, "kept {count} reports using {total} bytes");
        assert_eq!(newest_mode, 0o600);
        assert!(kept_related);
    }

    #[test]
    fn crash_link_fixture() {
        if let Some(mode) = std::env::var_os("WF_TEST_CRASH_LINK") {
            install(if mode == "retention" { "wayfinder" } else { "test-crash-link" });
            panic!("synthetic crash");
        }
    }

    #[test]
    fn audit_mutation_0943_unwritable_crash_report_keeps_issue_link() {
        let path = std::env::temp_dir().join(format!("wf-crash-blocked-{}", std::process::id()));
        std::fs::write(&path, b"this path is a file").unwrap();
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "crash::tests::crash_link_fixture", "--nocapture"])
            .env("XDG_STATE_HOME", &path)
            .env("WF_TEST_CRASH_LINK", "1")
            .output()
            .unwrap();
        std::fs::remove_file(&path).unwrap();
        assert!(!output.status.success());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("The report could not be saved"));
        assert!(stderr.contains("https://github.com/Kadaken/wayfinder/issues"),
            "the stderr-only crash report must say where to send it");
    }
}
