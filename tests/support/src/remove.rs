//! Removing a scratch tree on every platform (`DEP-29`).
//!
//! `std::fs::remove_dir_all` alone leaves a tree behind on Windows in two cases a guide run meets: a file a
//! scanner or a just-exited child still holds open for a moment (a sharing violation), and a read-only file
//! on a volume where the delete cannot ignore the attribute (Git marks its object files read-only). A tree
//! that is left behind fills the runner's disk and turns `scripts/check_scratch.py left` red, so removal
//! retries with a short backoff and, on Windows, clears read-only attributes between attempts.

use std::io;
use std::path::Path;
use std::time::Duration;

/// Where a failed removal records why: `<container>/<name>.remove-error`, beside the tree it names, so the
/// reason outlives the test runner's output capture (`scripts/check_scratch.py left` prints it).
pub fn error_record(container: &Path, name: &str) -> std::path::PathBuf {
    container.join(format!("{name}.remove-error"))
}

/// Attempts before removal gives up. The waits between them add up to a little under three seconds.
const ATTEMPTS: u32 = 8;

/// Removes `path` and everything under it. A path that does not exist is already removed. The last
/// error is returned when every attempt fails.
pub fn remove_tree(path: &Path) -> io::Result<()> {
    let mut attempt = 1;
    loop {
        match std::fs::remove_dir_all(path) {
            Ok(()) => return Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) if attempt == ATTEMPTS => return Err(named(path, error)),
            Err(_) => {
                clear_read_only(path);
                std::thread::sleep(Duration::from_millis(100 * u64::from(attempt)));
                attempt += 1;
            }
        }
    }
}

/// The final error, with the entries that would not go: `remove_dir_all`'s own error names no path, and
/// "Access is denied" alone cannot tell a file a live process holds from a read-only one (run 46243385432).
/// Walks the tree removing what it can, depth first, and names the first few entries that stay, each with
/// its own error and whether it is read-only.
fn named(path: &Path, error: io::Error) -> io::Error {
    let mut stuck = Vec::new();
    remove_walk(path, &mut stuck);
    if stuck.is_empty() {
        return error;
    }
    io::Error::new(
        error.kind(),
        format!(
            "{error}; entries that stay: {}{}",
            stuck.join("; "),
            holders(path)
        ),
    )
}

/// The live processes whose program or command line names `path`: on Windows a running program's file
/// cannot be deleted ("Access is denied"), and a child the test left running is the likeliest holder.
#[cfg(windows)]
fn holders(path: &Path) -> String {
    let pattern = path.display().to_string().replace('\'', "''");
    let query = format!(
        "Get-CimInstance Win32_Process | Where-Object {{ $_.ExecutablePath -like '{pattern}*' -or \
         $_.CommandLine -like '*{pattern}*' }} | ForEach-Object {{ '{{0}} {{1}} parent={{2}}: {{3}}' -f \
         $_.ProcessId, $_.Name, $_.ParentProcessId, $_.CommandLine }}"
    );
    match std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &query])
        .output()
    {
        Ok(output) => {
            let text = String::from_utf8_lossy(&output.stdout);
            let lines: Vec<&str> = text
                .lines()
                .filter(|line| !line.trim().is_empty())
                .collect();
            if lines.is_empty() {
                "; no live process names the tree".to_owned()
            } else {
                format!("; live processes that name the tree: {}", lines.join(" | "))
            }
        }
        Err(error) => format!("; processes could not be listed: {error}"),
    }
}

/// Elsewhere an open or running file does not stop its removal.
#[cfg(not(windows))]
fn holders(_path: &Path) -> String {
    String::new()
}

/// How many stuck entries `named` reports.
const NAMED: usize = 5;

fn remove_walk(path: &Path, stuck: &mut Vec<String>) {
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            let child = entry.path();
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                remove_walk(&child, stuck);
            } else if let Err(error) = std::fs::remove_file(&child)
                && stuck.len() < NAMED
            {
                let read_only =
                    std::fs::symlink_metadata(&child).is_ok_and(|m| m.permissions().readonly());
                stuck.push(format!(
                    "{} ({error}{})",
                    child.display(),
                    if read_only { ", read-only" } else { "" }
                ));
            }
        }
    }
    if let Err(error) = std::fs::remove_dir(path)
        && error.kind() != io::ErrorKind::NotFound
        && stuck.is_empty()
    {
        stuck.push(format!("{} ({error})", path.display()));
    }
}

/// Clears the read-only attribute of every file under `path`, ignoring what cannot be read.
#[cfg(windows)]
fn clear_read_only(path: &Path) {
    let Ok(entries) = std::fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            clear_read_only(&entry.path());
        } else if let Ok(metadata) = entry.metadata() {
            let mut permissions = metadata.permissions();
            if permissions.readonly() {
                // On Windows this clears one attribute bit; the unix world-writable concern of the lint does
                // not apply.
                #[allow(clippy::permissions_set_readonly_false)]
                permissions.set_readonly(false);
                let _ = std::fs::set_permissions(entry.path(), permissions);
            }
        }
    }
}

/// On other systems a read-only file in a writable directory is removed like any other.
#[cfg(not(windows))]
fn clear_read_only(_path: &Path) {}
