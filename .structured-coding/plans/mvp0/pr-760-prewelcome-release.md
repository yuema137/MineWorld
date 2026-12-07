# #760: a connection never welcomed is released, not held

## Status and authority

- **Ruled by the operator, 2026-12-07** ("按照你的建议就可以"), relayed by the primary coordinator: a connection
  whose join was granted but which never received its welcome is released, not held.
- `server/PROTOCOL.md` §4.2 was frozen (S11-B). This document and the §4.2 amendment beside it in the same commit
  are the record of that change, written before the code.
- Issue: #760. Evidence: run 47891683017 (jobs 146883307649, 146883307183); the earlier timeline in #760 (run
  47881562575, job 146847372653).
- Base: `origin/main` 223819ec7 (#742 merged). Branch `fix/760-prewelcome-release`, worktree
  `/Users/yuema137/mineworld-worktrees/impl-760`.

## 1. Problem

`session.rs::run` treats every connection that ends without `leave` as `Ending::Gone` and calls
`host.leave(seated, Departure::Dropped)`, so its seat is **held** for `--hold`. That includes a connection whose
client gave up before its welcome arrived (the SDK's `JOIN_PATIENCE`, then a close). No `resume` was ever delivered
to anyone, so nothing can end that hold but its timeout. Meanwhile the seat is driven by nobody: its in-server
fallback stops, and the rightful runner's next join is refused `seat_occupied` and waits `seat_retry_s` (60 s). A
player's line to that Person goes unanswered for the hold plus the retry, about 70 s in #760.

#742 removed the slow-welcome trigger #760 probably hit (the backfill is no longer read before the welcome), but
any other late welcome reproduces the orphaned hold.

## 2. The rule (as ruled)

**A seat is held only for a connection that was welcomed.**

- **Never welcomed** = the server observed the client gone **before its welcome was written**, by either of:
  1. the client's close frame, or the end of its socket, had already arrived when the welcome was about to be
     written (checked without waiting, reading only what has arrived: a ping or pong is consumed, a text frame is
     left for the stream);
  2. writing the welcome failed.

  Such a connection ends exactly as one that sent `leave`: `Departure::Left`. Its seat returns to its default at
  once — a hosted seat's controller is built afresh and drives again. No `closing` frame is sent (nobody reads it),
  and the session is never listed on the admin surface.
  The seat's history therefore shows a join followed at once by a leave for that connection: it was granted
  (check 6 of §4.1, before the history's open) and then given back. A reader of the history should expect such
  a pair wherever a client gave up before its welcome (red team N3 on #767).
- **Welcomed** = the welcome was written. A connection that then ends without `leave` is `Departure::Dropped`, and
  its seat is held for `--hold`, unchanged.

**Limit, stated.** The server cannot know whether a written welcome was read: a client whose close crosses its
welcome in flight is treated as welcomed, and its seat is held. #760's case is not that race: the client gave up
`JOIN_PATIENCE` (10 s) before the welcome, so its close has long arrived.

**Unchanged.** No wire value changes: no frame, field, refusal code or closing reason. `leave`, `lagged`,
`kicked`, takeover and resume behave as before. A hold still starts only from a connection holding a `resume`.

## 3. Implementation

- `server/src/session.rs`: the incoming half becomes `Peekable` (so the check reads without consuming a text
  frame); `run` checks `gone_before_welcome` before `greet`, and `greet` reports whether the welcome was written.
  A never-welcomed connection: `host.leave(seated, Departure::Left)`, no listing, no closing. Its backfill reader,
  if any, stops when its `Streaming` is dropped (#742).
- No change to the world thread or the seat table: `Departure::Left` already returns a seat to its default.

## 4. Acceptance

- **P-1 (pre-welcome drop releases).** A world whose seat `bob` is hosted by an in-server controller that counts
  its decisions. A client joins `bob` with a backfill whose history's open is held at a gate (so the welcome cannot
  be written yet), then closes its socket. The gate opens. Then: the hosted controller is built afresh and decides
  again (the fallback drives), and an immediate join to `bob` with the invite is welcomed `took_over: hosted`.
- **P-2 (post-welcome drop still holds).** A client joins `bob`, reads its welcome, and drops its socket without
  `leave`: a plain join to `bob` is refused `seat_occupied`, and a join with the welcome's `resume` is welcomed
  `took_over: held`.
- **Mutant M-760:** a never-welcomed connection keeps ending `Departure::Dropped` (held). P-1 must fail.
- Existing server tests unchanged and green; clippy and fmt clean.

## 5. Ledger

- [x] Design and `PROTOCOL.md` §4.2 amendment (this commit): the `held` state and "Leaving and dropping".
- [x] Implementation, P-1, P-2.
  - `server/src/session.rs`: `Incoming` is `Peekable<SplitStream<WebSocket>>`; `gone_before_welcome` (non-blocking
    `peek().now_or_never()`, pings and pongs consumed, a text frame left); `greet` returns `Greeted::{Welcomed,
    NotWelcomed, GoneAfterWelcome}`; `run` ends a never-welcomed connection with `host.leave(seated,
    Departure::Left)` and returns: no listing, no closing. `session/tests.rs`: the two `greet` unit tests read the
    new outcome (a failed welcome write is `NotWelcomed`).
  - Tests in `server/tests/backfill.rs` (the scripted history gains `hold_open`/`open_gate`, and an optional hosted
    `bob` whose `Counting` controller counts its consults, in `backfill/scripted.rs`):
    `a_connection_gone_before_its_welcome_releases_the_seat` (P-1) and
    `a_welcomed_connection_that_drops_still_holds_its_seat` (P-2). Both PASS.
  - Local: `cargo test -p mineworld-server` all PASS (backfill 12); clippy `-D warnings` and fmt clean.
- [x] M-760 planted and killed.
  - Both never-welcomed branches → `Departure::Dropped`: P-1 FAILED ("released, not held: the fallback drives
    bob again"); P-2 still PASS.
  - Finding: only the pre-welcome check catches #760's case. Skipping it (`if false && gone_before_welcome(..)`)
    also fails P-1: writing the welcome to a socket whose client has already closed succeeds (the bytes are
    buffered), so the write-failure path alone would not release. That path is pinned by the `greet` unit test.
