//! A command whose reader has gone ends quietly (`mineworld … | head`), as conventional tools do.
//!
//! The pipe's read end is closed before the command starts, so its very first line meets a closed pipe on
//! every platform, with no race against the reader.

use std::process::{Command, Stdio};

const PACK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/social-cafe");

#[test]
fn a_closed_reader_ends_the_command_quietly() {
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);

    let output = Command::new(env!("CARGO_BIN_EXE_mineworld"))
        .args(["validate", PACK])
        .stdout(Stdio::from(writer))
        .stderr(Stdio::piped())
        .output()
        .expect("the mineworld binary runs");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(141),
        "a closed reader ends the command with 128 + SIGPIPE; stderr: {stderr}"
    );
    assert!(stderr.is_empty(), "nothing is printed: {stderr}");
}

/// The control: with a reader, the same command succeeds, so the status above is the closed pipe's.
#[test]
fn the_same_command_with_a_reader_succeeds() {
    let output = Command::new(env!("CARGO_BIN_EXE_mineworld"))
        .args(["validate", PACK])
        .output()
        .expect("the mineworld binary runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!output.stdout.is_empty());
}
