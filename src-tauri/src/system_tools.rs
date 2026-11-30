use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;

// These are system directories. The caller's PATH can include a checkout or
// other user-writable directories ahead of them.
const SEARCH_PATH: &str = "/usr/bin:/usr/sbin:/bin:/sbin";

pub fn command(program: impl AsRef<OsStr>) -> Command {
    let mut command = Command::new(program);
    command.env("PATH", SEARCH_PATH);
    command
}

pub fn available(program: &str) -> bool {
    SEARCH_PATH.split(':').any(|directory| Path::new(directory).join(program).is_file())
}
