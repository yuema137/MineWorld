//! Removing a scratch tree on every platform (`DEP-29`).
//!
//! `std::fs::remove_dir_all` alone leaves a tree behind on Windows in cases a guide run meets: a file a
//! scanner or a just-exited child still holds open for a moment (a sharing violation), a read-only file or
//! directory (Git marks its object files read-only; WinINet's cache directory is read-only), and a symbolic
//! link to a directory that Git checked out (run 46355963321 named both). A tree that is left behind fills
//! the runner's disk and turns `scripts/check_scratch.py left` red, so removal retries with a short backoff,
//! on Windows clears read-only attributes between attempts, and last walks the tree entry by entry.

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
            Err(error) if attempt == ATTEMPTS => return walk_or_name(path, error),
            Err(_) => {
                clear_read_only(path);
                std::thread::sleep(Duration::from_millis(100 * u64::from(attempt)));
                attempt += 1;
            }
        }
    }
}

/// The last attempt: walk the tree removing entry by entry, depth first, each the way its kind needs (a
/// symbolic link to a directory goes as a directory on Windows, which `remove_dir_all` does not manage for
/// the links Git checks out in the guide's clone: run 46355963321). Nothing left is success; otherwise the
/// error names the first few entries that stay, each with its own error and whether it is read-only, since
/// "Access is denied" alone cannot tell a held file from a read-only one (run 46243385432).
fn walk_or_name(path: &Path, error: io::Error) -> io::Result<()> {
    let mut stuck = Vec::new();
    remove_walk(path, &mut stuck);
    if stuck.is_empty() && !path.exists() {
        return Ok(());
    }
    if stuck.is_empty() {
        return Err(error);
    }
    Err(io::Error::new(
        error.kind(),
        format!(
            "{error}; entries that stay: {}{}",
            stuck.join("; "),
            holders(path)
        ),
    ))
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

/// How many stuck entries `walk_or_name` reports.
const NAMED: usize = 5;

/// Removes a link or a file: a link to a directory is removed with `remove_dir` on Windows.
fn remove_entry(child: &Path, symlink: bool) -> io::Result<()> {
    match std::fs::remove_file(child) {
        Err(error) if symlink => std::fs::remove_dir(child).map_err(|_| error),
        other => other,
    }
}

fn remove_walk(path: &Path, stuck: &mut Vec<String>) {
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            let child = entry.path();
            let kind = entry.file_type().ok();
            let symlink = kind.is_some_and(|kind| kind.is_symlink());
            if kind.is_some_and(|kind| kind.is_dir()) {
                remove_walk(&child, stuck);
            } else if let Err(error) = remove_entry(&child, symlink)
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

/// Clears the read-only attribute of every entry under `path`, directories included (a read-only directory
/// cannot be removed on Windows: WinINet's `INetCache\Content.IE5`, which PowerShell makes in the guide's
/// home, stayed in run 46355963321), ignoring what cannot be read.
#[cfg(windows)]
fn clear_read_only(path: &Path) {
    let Ok(entries) = std::fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        // A link is left alone: its target may lie outside the tree being removed.
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            clear_read_only(&entry.path());
        }
        if let Ok(metadata) = entry.metadata() {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A link to a directory, or `None` (said, not passed) where the system refuses to make one: Windows
    /// needs the symbolic-link privilege or developer mode.
    fn link_dir(target: &Path, link: &Path) -> Option<()> {
        #[cfg(unix)]
        let made = std::os::unix::fs::symlink(target, link);
        #[cfg(windows)]
        let made = std::os::windows::fs::symlink_dir(target, link);
        match made {
            Ok(()) => Some(()),
            Err(error) => {
                eprintln!("SKIPPED: this system makes no directory link here: {error}");
                None
            }
        }
    }

    /// The last attempt's walk (#571 review): a link inside the tree to a folder outside it is removed as
    /// a link, and the folder it points at, with its contents, stays as it was. Read-only clearing skips
    /// the link, so nothing outside the tree is touched either.
    #[test]
    fn the_walk_removes_a_link_and_leaves_its_outside_target_intact() {
        let base =
            std::env::temp_dir().join(format!("mineworld-remove-walk-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let outside = base.join("outside");
        let tree = base.join("tree");
        std::fs::create_dir_all(outside.join("inner")).expect("outside is made");
        std::fs::write(outside.join("inner/keep.txt"), "keep").expect("a file outside");
        std::fs::create_dir_all(tree.join("sub")).expect("the tree is made");
        std::fs::write(tree.join("sub/file.txt"), "go").expect("a file inside");
        if link_dir(&outside, &tree.join("sub/link")).is_none() {
            let _ = std::fs::remove_dir_all(&base);
            return;
        }
        clear_read_only(&tree);

        let result = walk_or_name(&tree, io::Error::other("the earlier attempts failed"));

        assert!(result.is_ok(), "{result:?}");
        assert!(!tree.exists(), "the tree is gone");
        assert_eq!(
            std::fs::read_to_string(outside.join("inner/keep.txt")).expect("still there"),
            "keep",
            "the link's target and its contents stay"
        );
        std::fs::remove_dir_all(&base).expect("the fixture is removed");
    }
}
