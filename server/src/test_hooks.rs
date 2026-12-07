//! Observation points for this crate's own tests, compiled only with the `test-hooks` feature, which only
//! `server/Cargo.toml`'s dev-dependency on this crate enables. No production build has them.
//!
//! The backfill's stall bound is per send (`PROTOCOL.md` §5.5, pr-ca13 §4, Q2b): a connection is released
//! `lagged` S after the start of a send that never completes. How much an operating system's socket
//! buffers take before a send stalls is the platform's, not the server's — Windows' loopback took two
//! ~600 KB frames over 1.4 s where macOS and Linux stalled on the first (run 47761400575) — so F-5 measures
//! the release from the instant the stalled send began, which only the server knows.

use std::sync::Mutex;
use std::time::Instant;

static STALLS: Mutex<Vec<Instant>> = Mutex::new(Vec::new());

/// When each backfill send that exceeded the stall bound began, in the order they stalled.
pub fn backfill_stalls() -> Vec<Instant> {
    STALLS
        .lock()
        .map_or_else(|_| Vec::new(), |stalls| stalls.clone())
}

/// A backfill send that began at `began` stalled.
pub(crate) fn stalled(began: Instant) {
    if let Ok(mut stalls) = STALLS.lock() {
        stalls.push(began);
    }
}
