//! Observation points for this crate's own tests, compiled only with the `test-hooks` feature, which only
//! `server/Cargo.toml`'s dev-dependency on this crate enables. No production build has them
//! (`scripts/check_test_hooks.py` holds `mineworld-cli`'s normal build to that).
//!
//! The backfill's stall bound is per send (`PROTOCOL.md` §5.5, pr-ca13 §4, Q2b): a connection is released
//! `lagged` S after the start of a send that never completes. How much an operating system's socket
//! buffers take before a send stalls is the platform's, not the server's — Windows' loopback took two
//! ~600 KB frames over 1.4 s where macOS and Linux stalled on the first (run 47761400575) — so F-5 measures
//! the release from the instant the stalled send began, which only the server knows.
//!
//! One list serves every test in a process, and tests run in parallel: each record names the world it was
//! hosting, so a test reads only its own host's stalls (red team N2 on #742).

use std::sync::Mutex;
use std::time::Instant;

use crate::protocol::WorldInstanceId;

static STALLS: Mutex<Vec<(WorldInstanceId, Instant)>> = Mutex::new(Vec::new());

/// When each backfill send to a connection of the world `instance` that exceeded the stall bound began, in
/// the order they stalled.
pub fn backfill_stalls(instance: WorldInstanceId) -> Vec<Instant> {
    STALLS.lock().map_or_else(
        |_| Vec::new(),
        |stalls| {
            stalls
                .iter()
                .filter(|(world, _)| *world == instance)
                .map(|(_, began)| *began)
                .collect()
        },
    )
}

/// A backfill send to a connection of the world `instance`, begun at `began`, stalled.
pub(crate) fn stalled(instance: WorldInstanceId, began: Instant) {
    if let Ok(mut stalls) = STALLS.lock() {
        stalls.push((instance, began));
    }
}
