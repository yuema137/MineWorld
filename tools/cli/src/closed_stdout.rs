//! A one-shot command whose reader stops early ends quietly.
//!
//! `mineworld inspect SAVE | head` closes the pipe after ten lines. Every `println!` after that fails with a
//! broken pipe, and `println!` panics on a failed write: the person saw `failed printing to stdout: Broken
//! pipe` and exit status 101, as if the command had broken. Conventional command-line tools die silently of
//! `SIGPIPE` instead. Rust ignores `SIGPIPE`, so this module gives the same outcome at the one boundary every
//! line of output crosses: a panic hook that recognises exactly the panic `println!` raises for a closed
//! standard output and exits with [`EXIT`], printing nothing. Any other panic reaches the previous hook
//! unchanged.
//!
//! The exit runs no destructor, and none is needed. A save is never finished by a `Drop`. Every revision is
//! committed in its own SQLite transaction before the command prints again
//! (`mineworld_persistence::PersistentWorld`'s commit; `SqliteBackend::commit`). A WAL save keeps every
//! committed transaction when the process ends (`Durability::ProcessCrash`). The WAL checkpoint that closing
//! the connection would run is replayed by the next open. Files the other commands write are written whole
//! (`std::fs::write`), not through a buffered writer. So a run cut short leaves the save at its last committed
//! revision: it replays, and the same command resumes it (`tests/closed_stdout.rs`).
//!
//! `server` does not install it. A server's work is its world and its sockets, and a panic on one of its
//! threads must not end the process before the world is stopped and saved.

use std::any::Any;
use std::io;

/// The status of a command whose reader closed early: 128 + `SIGPIPE` (13), what a shell reports for a
/// conventional tool killed by the signal.
pub const EXIT: i32 = 141;

/// The operating-system errors a write to a pipe with no reader returns (`io::ErrorKind::BrokenPipe`).
#[cfg(unix)]
const CLOSED_PIPE: &[i32] = &[32]; // EPIPE
#[cfg(windows)]
const CLOSED_PIPE: &[i32] = &[109, 232]; // ERROR_BROKEN_PIPE, ERROR_NO_DATA
#[cfg(not(any(unix, windows)))]
const CLOSED_PIPE: &[i32] = &[];

/// From now on, the panic `println!` raises for a closed standard output exits with [`EXIT`] and prints
/// nothing.
pub fn exit_quietly_when_the_reader_closes() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if is_closed_stdout(info.payload()) {
            std::process::exit(EXIT);
        }
        previous(info);
    }));
}

/// Whether a panic's payload is the one `println!` raises when standard output's reader has gone: its
/// message, `failed printing to stdout: <error>`, with one of the broken-pipe errors formatted as std
/// formats them.
fn is_closed_stdout(payload: &(dyn Any + Send)) -> bool {
    let message = payload
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| payload.downcast_ref::<&str>().copied());
    message.is_some_and(|message| {
        CLOSED_PIPE.iter().any(|&code| {
            message
                == format!(
                    "failed printing to stdout: {}",
                    io::Error::from_raw_os_error(code)
                )
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The codes this module names are the platform's broken-pipe errors, so the message it matches is
    /// the one a closed pipe produces, and another failure (a full disk) is not mistaken for it.
    #[test]
    fn only_a_broken_pipe_on_stdout_is_recognised() {
        assert!(!CLOSED_PIPE.is_empty());
        for &code in CLOSED_PIPE {
            let error = io::Error::from_raw_os_error(code);
            assert_eq!(error.kind(), io::ErrorKind::BrokenPipe, "os error {code}");
            let stdout = format!("failed printing to stdout: {error}");
            assert!(is_closed_stdout(&stdout));
            let stderr = format!("failed printing to stderr: {error}");
            assert!(!is_closed_stdout(&stderr));
        }
        let full = format!(
            "failed printing to stdout: {}",
            io::Error::new(io::ErrorKind::StorageFull, "no space left on device")
        );
        assert!(!is_closed_stdout(&full));
    }
}
