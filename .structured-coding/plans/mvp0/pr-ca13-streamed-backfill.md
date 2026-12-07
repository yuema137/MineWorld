# CA-13: a joining client is welcomed at once, and its `perceived` backfill is streamed

## Status and authority

**DESIGN FROZEN 2026-12-06.** Operator ruling, 2026-12-06 evening, relayed by the primary coordinator.
- On the list item "#723 streamed backfill, all five questions as recommended", the operator answered:
  "我觉得这些可以都按建议" ("I think all of these can go as recommended").
- Every question in §10 is therefore answered as recommended (answers recorded there).
- Frozen text: r3 as confirmed freezable by red team rt2, plus the conditional welcome bound below.
- Implementation runs in a fresh execution session, dispatched by the coordinator after this design is on
  `main`, under the §15 execution contract.
- The welcome bound stays conditional on the pre-C1 Windows measurement.

- It changes frozen networking semantics: `server/PROTOCOL.md` §4.1, §5.5, §5.6 and §5.8.
- It adds an acceptance criterion to step-12's CA-13.
- Both were operator decisions, now taken (§10).

```text
Requested by:  primary coordinator, 2026-12-06, after the CA-13 investigation (lane report of the same day)
Base:          origin/main e840a4fa9
Branch:        docs/pr-ca13-streamed-backfill @ /Users/yuema137/mineworld-worktrees/docs-ca13 (one session)
Owning plan:   .structured-coding/plans/mvp0/step-12-server.md (S11-C: §5.8, CA-13, R-SC2, QS11C-8)
Evidence logs: /Users/yuema137/mineworld-worktrees/inv-ca13-logs/ (ca13.log, ca13d.sh, make-*.log, win-1202.log)
Review r1:     red team rt2, /Users/yuema137/mineworld-worktrees/_reviews/723-20261206.md — "freezable after
               fixes", R1–R6 + nits; coordinator agreed with all six. r2 applies them; r3 applies the r2 re-check F1–F4 (§13).
Decided:       Q5 (the PerceivedHistory seam) — coordinator, 2026-12-06: approved (§3.4).
               Q1′, Q2, Q2b, Q3′, Q4 — operator, 2026-12-06 evening: as recommended (§10).
```

**Pre-freeze condition (coordinator, 2026-12-06).** Before the 2 s bound of §6 is fixed, take one Windows
measurement: the cold open of the 74 MB 300-day save and the decode of its first fact, on the CI Windows
runner. This is the work that runs before the welcome (§3.1), and it is where Windows Defender's first
scan of the file lands. At the freeze this condition became the pre-C1 gate below and in §14.

**The 2 s welcome bound is conditional (coordinator, 2026-12-06).** The Windows measurement is taken before
C1, as one Windows CI run on the base with no implementation.
- If the cold open plus first-fact decode of the 74 MB save takes **at most 0.5 s**, the 2 s bound of §6.1
  stands.
- If it takes **more than 0.5 s**, the welcome bound goes back to the operator as a **deviation**, with that
  measurement, before any commit asserts it (C5, the CA-13 clauses).

No commit asserts a welcome bound until one of those two outcomes is recorded in §14.

## 1. Outcome

A client that joins a hosted world with `perceived { since: null }` receives `welcome` and `clock` within a
fixed bound, whatever the length of the world's history. Its `perceived` backfill then arrives as a stream
of frames, with no long silence before the first frame or between frames. Today it arrives only after the
server has read and rendered the whole backfill in memory.

The frames, their order and their content stay exactly what they are today. The world thread is
unaffected, as it is today. A slow or stalled reader can no longer hold the save's read transaction
without bound (§4).

The design removes the cause of the intermittent nightly failure of CA-13. In
`perceived::a_resume_of_a_long_save_does_not_stall_the_world`, `Client::frame()` in
`tools/cli/tests/support/mod.rs` panics with `a frame arrives: Elapsed(())` after `PATIENCE` (20 s). That
happened on 11-23 macOS, 11-28/11-30/12-02 Windows (run 46837570854) and 11-29 on all three. Until this PR
lands, CA-13 is a known intermittent red on slow runners, and this is its cause.

**Scope of the latency promise.** It covers a join with `since: null`. A resume whose cursor is near the head
is welcomed at once too, but its first `perceived` frame still waits for the full read after `clock`
(§10 Q4). That is stated in §5.8's text (§5.1). The snapshot-seeded read (QS11C-8) is the follow-up for it.

## 2. Problem and the truth established

### 2.1 Mechanism (audited at e840a4fa9)

**`server/src/session/join.rs::join`**
- After the seat is granted (`host.join_perceiving`), `read_backfill(..).await` runs **before** the welcome.
- An `Err` leaves the seat and answers `cursor_unavailable` ("nothing is granted").

**`server/src/protocol/fact.rs::read_backfill`**
- One `spawn_blocking` task calls `PerceivedHistory::perceived(observer, since, through)`. The trait is in
  `server/src/perception.rs`, at about line 161.
- It returns a `Vec<EventEnvelope>` holding **every** admitted fact.
- `backfill_frames` renders all of them and cuts them into a `Vec<ServerFrame>` of at most 256 events per
  frame.

**`tools/cli/src/history.rs::SavedHistory::perceived`**
- Streams the save from genesis (`with_saved_facts` → `FactCursor`, one sealed block at a time, `ARC-89`)
  through presence's audience rule (`presence/src/audience.rs::perceived_by`), then collects into the `Vec`.
- The audience rule applies whereabouts from the first fact, so the fold always starts at genesis, even
  for a recent `since`.

**`persistence` `FactCursor` (`cursor.rs`)**
- Holds **one SQLite read transaction for its whole life** (I-SRB-5).

**`server/src/session.rs::greet`**
- Sends `welcome`, `clock`, then every backfill frame. Only after that does `stream` start (live
  `perceived`, observations, deltas, incoming frames).
- `greet` reads no incoming frame. It does not watch the connection's release, a world stop or a server
  stop.

**`server/src/runtime/delivery.rs::learn_one`**
- From the join on, live facts this observer admits go to `perceiving.pending`.
- Past `perceived_backlog` (4 096, `host/config.rs`), the connection is `lag`ged: it is released with
  `lagged` and departs `Departure::Dropped`, so its seat is held.

**`tools/cli/tests/support/mod.rs`**
- `Client::frame()` waits at most `PATIENCE` = 20 s for each frame.

So a joining client receives **nothing**, not even the welcome, for the whole duration of the backfill read.
That duration is linear in the length of the save. The world thread does not wait, because the read runs
on a blocking task, and CA-13's tick bound holds. Only the joining connection stalls.

### 2.2 What CA-13 promises and what fails

CA-13 (step-12 §17, line ≈2874) promises three things:
- the backfill completes without `lagged`;
- the world thread's p99 tick is at most 50 ms (CP-B4 as ruled on D-SB12);
- the backfill wall time and fact count are recorded.

M-CA13 moves the history read onto the world thread, and must then fail the tick bound. CA-13 sets **no
bound on when the first frame arrives**.

The failing assertion is the harness's per-frame `PATIENCE`, on the first frame. Raising `PATIENCE` would
hide a latency that grows without bound with the age of the world. That is R-SC2 materialising, so it is
not done.

### 2.3 Measurements

**Setup.** macOS (Apple Silicon), local, idle heavy-job slot.
- Saves made with `mineworld run worlds/market-town --headless --seed 7 --days D --save`.
- CA-13 run on each save with `MINEWORLD_CA13_SAVE`, `--ignored --nocapture`.

| Save | Facts in save | Save size | Made in | Facts backfilled | Backfill (release) | Backfill (test profile) | World tick p99 (cpu / wall) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 100 days | 355 353 | 35 MB | 57.5 s | 114 249 | 1.7 s | 1.9 s | 1.4 / 1.5 ms |
| 200 days | 709 472 | 54 MB | 116.3 s | 228 022 | 3.3 s | not run | 2.9 / 3.0 ms |
| 300 days | 1 065 035 | 74 MB | 176.9 s | 342 932 | 5.0 s | 5.9 s | 1.6 / 1.7 ms |

- **What "backfill" measures.** CA-13's own figure: from sending `join` to the first `observation`. It covers
  the read, rendering and sending every frame.
- **Scaling.** Linear: about 4.7 µs per fact in the save, or about 15 µs per backfilled fact. About a third of
  all facts are admitted for the wanderer.
- **World thread.** Unaffected: tick p99 stays at or under 3 ms during the backfill.
- **Test profile.** This is what the nightly runs (`cargo test`, "optimized + debuginfo").
- **Comparison with S11-C.** S11-C recorded 374 857 facts in the save and 156 622 backfilled in 3.5 s (step-12
  line ≈3464). Today's 300-day save holds 2.8× as many facts.

**CI, nightly 46837570854 (12-02, same save recipe).** The nightly does not pass `--nocapture`, so no `CA-13:`
line is printed. These are whole-test durations:

| Runner | CA-13 test duration | Result |
| --- | ---: | --- |
| Linux | 28.1 s | pass |
| macOS | 47.1 s | pass (local whole test: 15.6 s, so ≈3× slower) |
| Windows | 35.2 s, then `a frame arrives: Elapsed(())` | fail: at least 20 s without a first frame |

- **The planning factor.** The Windows runner took at least 20 s where this machine takes 5.9 s, a factor of
  3.4× or more. This document uses **4×** as the slowest-runner factor.
- **Recent nightlies.** The 12-03/04/05 nightlies skipped the stability jobs (gate).
- **Not measured yet.** Peak RSS, on the base or on any head.

## 3. Design

### 3.1 Before the welcome: only work that does not depend on the history's length

1. **Today's checks, unchanged.** These are the join checks of §4.1 and `perceived_start` on the world
   thread. It decides cheaply, as today, three cases: a cursor newer than the head; a history-less world
   asked for an older cursor; and `since == head`.
2. **The failed-read latch** (§3.5). If the history's latch is set, its probe runs. If the probe fails, the
   join is refused `cursor_unavailable` and nothing is granted.
3. **Open the history** on a blocking task. For `SavedHistory`, that means opening the save and decoding its
   first fact. A history that cannot be opened or read is refused `cursor_unavailable`: the seat is left and
   nothing is granted, exactly as today.

**Why only the open, not the first chunk (the coordinator's r0 sketch).**
- The fold starts at genesis whatever `since` is (§2.1, confirmed by rt2).
- So the first chunk of a near-head resume costs nearly the whole fold.
- Reading it before the welcome would leave every reconnect exactly as slow as today.
- The open plus one decoded fact proves the history readable now, which is the purpose of the pre-welcome
  read.

**The cost.** A history that opens but fails later is no longer refused before the welcome. §3.5 and §5 (a)
define that case.

### 3.2 After the welcome: the reader, the channel, and the session's loop

`greet` sends `welcome` and `clock` as today.

**The reader.** The backfill is produced by a reader on a blocking task.
- It folds the history and renders each admitted fact with `wire_fact`. Unrenderable facts are skipped and
  logged, as today.
- It cuts the rendered facts into frames of at most 256 events, in ascending `EventId`. The rules are those
  `backfill_frames` applies today:
  - a frame's `through` is its last event's id;
  - the last frame's `through` is the head;
  - one empty frame with `through = head` is sent when no fact is owed.
- It holds back one frame until it knows whether that frame is the last. So the frames on the wire are
  **byte-identical** to today's (F-1).
- It hands frames to the session through a **bounded channel of 4 frames** (`blocking_send`). While the
  channel is full, the reader blocks.
- At most **capacity + 2 = 6 frames** exist at once: 4 in the channel, 1 being filled, 1 held back (F-7).

**The session.** The backfill is not sent from `greet` in a closed loop. It becomes the **first source of
`stream`'s select loop**:
- **Backfill frames.** While the backfill channel is open, `stream` takes its frames and sends them in order.
  Live `perceived` facts and observation or delta frames are **gated**: they wait in `pending` exactly as
  they do today until the backfill's last frame has been sent. That keeps §5.8's order rule and the 4 096
  bound (I-CA13-5, F-8).
- **The connection's release.** It is watched as it is today: `lagged` past 4 096 pending, `kicked`,
  `superseded`, `taken_over`. On a release, the session drops the backfill receiver, which ends the reader
  (§4), and closes with the release's reason.
- **World stop and server stop.** These end the stream exactly as today, and the backfill receiver is dropped
  with it.
- **Incoming frames.** They are read and answered throughout, by the same handlers as today:
  - keepalive pings are answered;
  - `leave` closes `left`;
  - a `submit` is dispatched, and its `result` may be sent between backfill frames. §5.8's order rule binds
    only `observation` and `delta`. A result's facts were recorded after the head, so they come in the live
    stream after the backfill.
- **The stall deadline** (§4).

**Gated live facts and the 4 096 bound.** The bound applies exactly as today, counted from the join (§10 Q2).

### 3.3 The end of a read

The reader stops when the session has dropped the receiver (the client left, was released, or the server
stopped), and it notices that in two places:
- **At a sink call.** The sink returns `ControlFlow::Break(())` when its `blocking_send` fails.
- **During the fold, between sink calls.** A near-head resume makes no sink call for the whole fold (≈24 s at
  4×). So the reader also checks a shared **cancel flag** (`AtomicBool`) on every folded fact, admitted or
  not. The session sets the flag whenever it drops the receiver. The flag's check costs one relaxed load per
  fact.

Either way the reader returns `Ok(Stopped)` and closes its cursor, ending the transaction.

`perceived` distinguishes three outcomes:

| Result | Meaning |
| --- | --- |
| `Ok(Completed)` | Every fact through `through` was offered. |
| `Ok(Stopped)` | The consumer broke off. Nothing is wrong with the history. |
| `Err(HistoryUnavailable)` | The read failed. The latch is set (§3.5) and the connection is closed `lagged` (§5 (a)). |

A stop is never confused with a complete read.

### 3.4 The `PerceivedHistory` seam (Q5: approved by the coordinator, 2026-12-06)

Defined in `server/src/perception.rs`. It changes from returning a `Vec` to pushing into a sink:

```rust
pub enum ReadEnd { Completed, Stopped }

fn perceived(
    &self,
    observer: EntityId,
    since: Option<EventId>,
    through: EventId,
    each: &mut dyn FnMut(EventEnvelope) -> ControlFlow<()>,
) -> Result<ReadEnd, HistoryUnavailable>;

/// Opens the history and decodes its first fact, then lets go of it (§3.1 step 3). Also the latch's
/// probe of a failed position (§3.5) when `at` is given.
fn verify(&self, at: Option<EventId>) -> Result<(), HistoryUnavailable>;
```

**Implementers.** It has two, both in this repository: `tools/cli/src/history.rs::SavedHistory` and
`server/tests/facts.rs::TableHistory`. It is held as `Arc<dyn PerceivedHistory>` in `host.rs`,
`host/handles.rs` and `runtime.rs`, and re-exported in `lib.rs`.

**Status of the change.**
- No pack or out-of-tree code implements it.
- Ownership does not move: the server owns delivery, and the CLI composes the history.
- No stable public contract exists yet (CLAUDE.md §4.12).
- Coordinator ruling: approved, and no decision record is needed.

`SavedHistory` already streams, so its change is to stop collecting.

### 3.5 The failed-read latch (§5 (a), R1)

**Where it lives.** The host keeps one latch per hosted history, beside the `Arc<dyn PerceivedHistory>`. It
records the `EventId` (or block) at which a read failed, and the error's text.

**Setting it.** A reader that returns `Err` after the welcome sets it.

**What it does.** While it is set, a join that asks for a backfill from this history first runs
`verify(Some(failed_at))` before the welcome, on a blocking task. This re-reads the sealed block that holds
the failed position, so it costs one block's decode, not a fold.
- If the probe fails, the join is refused `cursor_unavailable` with
  `detail: "the history could not be read at <id>: <cause>"`. Nothing is granted, and the connection stays,
  as §5.5 already says.
- If the probe succeeds, the join is **admitted, but the latch is not cleared**. This covers a transient
  failure, such as a Windows file lock or an I/O hiccup. A probe that passes is not proof: failures that span
  rows or blocks are not reproduced by re-reading one block. Examples are the cursor's `skipped` gap between
  blocks, a journal/fact mismatch, live-tail paging, and a single fact's decode error.
- **Sticky.** If a read fails again while the latch is set, the latch becomes **sticky**. Every later
  backfill join is refused `cursor_unavailable` **without a probe** and without a welcome, until restart.

**What clears it.**
1. A read of this history that returns `Ok(Completed)`.
2. A process restart, because the latch is not persisted.

A passing probe never clears it. So a history whose full read always fails costs **at most two full reads
per process**: the first failure, and one admitted retry after a passing probe. After that it is refused
before the welcome (F-2d).

**What it does not touch.** A join with `since == head` asks for no backfill and is served as today. So a
client can always be seated for the live stream alone.

**Why the loop cannot occur with today's clients.** There are at most two full reads per history per process
while the failure lasts, as above:
- **Godot** (`clients/protocol/mineworld/world_client.gd`). On `closing lagged` while seated, with reconnect on,
  it resumes (`_schedule_reconnect`, 1 s). The rejoin hits the latch. It is refused `cursor_unavailable`
  before any welcome, so the backoff that a welcome would reset is never reset. A refusal while reconnecting other than
  `invalid_resume` ends the connection there (`_refused_while_reconnecting` → `disconnect_from_world`).
- **Python SDK** (`sdk/python/src/mineworld_sdk/reconnect.py`). `lagged` is in `_RETRIED_CLOSINGS`, with the first
  retry immediate. The retry hits the latch and gets `cursor_unavailable`, which is in `_FINAL_REFUSALS`, so
  the seat is lost with that reason and the SDK stops.
- **Tests F-2b, F-2c and F-2d.**

## 4. Bounding a slow or stalled client (R2)

**What a held read costs.** The reader holds, for as long as it runs:
- a blocking-pool thread;
- an open handle on the save. On Windows, that handle prevents moving or replacing the save (step-12 §17.14,
  R-S13-W1);
- one SQLite **read transaction** (`FactCursor`, I-SRB-5). In WAL mode, an open read transaction pins the WAL
  at its snapshot. A checkpoint cannot move past that snapshot, so the WAL grows with every commit the world
  makes until the reader ends.

**Today and after.**
- Today the read is not client-paced; it collects as fast as the disk allows. A stalled client pins memory,
  not the transaction.
- With a bounded channel, the reader runs only as fast as the client reads. A stalled client would hold all
  of the above **without bound**.

**The backfill stall deadline.**
- **The rule.** Every send of a backfill frame, **including the first**, is bounded by **S** seconds. A client
  that reads nothing at all can block the first frame's send for good: `welcome` and `clock` fit in the
  socket buffer, but a 256-event frame may not. So the bound is on the send, not on "time since a frame was
  sent". The send is not awaited inline. It is one branch of `stream`'s select, raced against the deadline,
  the connection's release, world stop and server stop. If the deadline wins, the connection is released
  `lagged`. The session sends `refused lagged` with
  `detail: "the backfill stalled"`, then `closing lagged`, and the connection departs `Departure::Dropped`
  (seat held). The session drops the receiver; the reader's next `blocking_send` fails, its sink breaks, and
  it closes the cursor, which ends the transaction.
- **Why `lagged`.** It fits exactly what the stall is: the connection "fell further behind than the server
  holds for it". The client's action is the same: rejoin with `resume` and its cursor, losing nothing.
- **Recommended S = 10 s** (the operator sets it; §10 Q2b). The longest wait a healthy reader causes is the
  fold before its first fact:
  - for `since: null`, milliseconds;
  - for a near-head resume (Q4), the whole fold: 5.9 s here at 300 days, about 24 s at 4×.

  **The deadline therefore times sends only, never the reader's work.** While the reader folds toward its
  first fact, no send is pending and no deadline runs. That fold is the server's own work, bounded by the
  history's length, not by the client. The gap between two frames on a healthy
  path is about 4 ms here and about 16 ms at 4× (§2.3). So 10 s is more than 600× the worst healthy gap at
  4×, and the transaction a stalled client can hold is bounded by the read time plus 10 s.
- **Server stop, in this order.**
  1. Set every reader's cancel flag and drop every backfill receiver.
  2. Then join the readers.
  3. Then close the save.

  The reverse order deadlocks: a reader blocked in `blocking_send` on a full channel would never return. With
  this order, a reader in a sink call fails its send at once, and a reader in the fold stops at its next
  folded fact (§3.3). So a stop waits about one fact's fold, not the rest of the read, and a Windows stop never
  leaves a handle on the save (F-6).

## 5. Contract points and the exact `PROTOCOL.md` delta

### (a) A history read that fails after the welcome: §10 Q1′

**Recommended (option (i)): `lagged`, plus the server-side latch of §3.5.** No wire change. The server sends
`refused { code: "lagged", detail: "the history could not be read: <cause>" }`, then
`closing { reason: "lagged" }`, and the connection departs `Departure::Dropped`.

Why:
- `lagged`'s client action is right: rejoin with `resume` and the last cursor processed. Every frame sent
  was in order, and its `through` is a valid cursor.
- The latch turns a permanent failure into one `cursor_unavailable` before the next welcome. That is a
  refusal today's clients treat as final. A transient failure clears on the probe.
- No client change is needed, and no new wire value is added.

**Alternatives for the operator:**
- **(ii) A new `closing.reason` `history_unavailable`.** Today's clients do not retry on it. It is precise, but
  it is a new wire value every client must learn, and an older client treats it as an unknown close.
- **(iii) `lagged` with a cap on failures per `resume`.** It needs per-resume state on the server, and the
  first N cycles still fold the whole history each time. The latch reaches the same end after one cycle.

### (b) Live facts during the stream: §10 Q2

**Recommended: keep the 4 096 rule unchanged, and prove it with a CA-13 clause.** Do not suspend it until the
backfill drains.

**Why.**
- The pending queue is not lengthened beyond today's, because today's send is client-paced too (rt2).
- Suspending the rule removes the only memory bound per connection, exactly while the read is slowest.
- It contradicts §5.8 "the world does not wait for a client".

**The rate, for market-town.**
- About 3 550 facts per world day for all observers together.
- At the hosted `time_scale: 12`, one world day takes 2 wall hours: about 0.5 facts per wall second, so more
  than 2 hours to fill 4 096.
- A large rescale (`POST /admin/clock`) raises the rate in proportion.
- Fast-forward is solo-only, and a solo advance refuses joins.

**The proof.** CA-13's peak-pending clause (§6).

### 5.1 `server/PROTOCOL.md` wording delta (complete)

**§4.1 handshake table, row 5 (`perceived`).** Current:

> 5  perceived  a cursor this    from S11-C, only when the join carries perceived (§5.8): refused
>               world can serve  cursor_unavailable; nothing is granted, the connection stays, and
>                                may join again. Before control, so that a refused cursor never
>                                displaces or resumes anybody

Proposed (the `check` column changes; the action is unchanged):

> 5  perceived  a cursor this    from S11-C, only when the join carries perceived (§5.8): refused
>               world can serve, cursor_unavailable; nothing is granted, the connection stays, and
>               from a history   may join again. Before control, so that a refused cursor never
>               that opens       displaces or resumes anybody. A history that opens but fails part-way
>                                is found only after the welcome (§5.8)

**§4.1 handshake table, the "all pass" row.** Current:

> all pass                    welcome, then (§5.8) the perceived backfill, then the observation
>                             stream

Proposed:

> all pass                    welcome, then (§5.8) the perceived backfill, sent as it is read, then the
>                             observation stream; a backfill that cannot be read to the end, or that the
>                             client stops reading, ends lagged (§5.5)

**§5.5, the `cursor_unavailable` row.** Replace "or one whose history could not be read just now (`detail`
says which)" with:

> or one whose history could not be opened just now, or failed to be read for an earlier connection and
> still fails at the same place (`detail` says which; a history that fails after the welcome is `lagged`)

**§5.5, the `lagged` row.** Current:

> From S11-C: this connection's `perceived` stream fell further behind than the server holds for it.
> Followed by `closing { reason: "lagged" }`; the client rejoins with its `resume` and its last `perceived`
> cursor, and loses nothing.

Proposed:

> From S11-C: this connection's `perceived` stream fell further behind than the server holds for it —
> its live facts overflowed (§5.8 Flow), one frame of its backfill could not be sent within 10 seconds, or its backfill could not
> be read to the end (`detail` says which). Followed by `closing { reason: "lagged" }`; the client rejoins
> with its `resume` and its last `perceived` cursor, and loses nothing. A history that keeps failing is
> refused `cursor_unavailable` on that rejoin, before anything is granted.

The figure 10 is Q2b's S, as decided.

**§5.6 `closing` table, the `lagged` row.** Current:

> the connection's `perceived` stream overflowed (§5.8); preceded by `refused { code: "lagged" }`

Proposed:

> the connection's `perceived` stream overflowed, its backfill stalled, or its backfill could not be read to
> the end (§5.8); preceded by `refused { code: "lagged" }`

**§5.8, the bullet *The head*.** Append to the current last sentence ("…and only then the live stream and the
observation stream."):

> The backfill follows the `welcome` and the `clock` and is sent as it is read: a client is welcomed
> without waiting for its history. Its first backfill frame may still wait while the server reads up to
> its cursor — the history is judged from the world's first fact, so a cursor near the head waits for
> nearly the whole read. A history that cannot be opened is answered `cursor_unavailable` before anything
> is granted; one that fails part-way, or a backfill the client stops reading, ends with
> `refused { code: "lagged" }` and `closing { reason: "lagged" }`, after frames whose `through` is a
> valid cursor (§5.5).

`docs/NETWORKING.md` has no `lagged`, backfill or `cursor_unavailable` text (rt2 grep), so nothing changes
there.

## 6. Acceptance

### 6.1 The CA-13 amendment

The added clauses are in bold:

> A 300-day market-town save, hosted with --town; a client joins with perceived {since: null}: **the
> `welcome` and the `clock` arrive within 2 s of the `join`; no more than 2 s pass from the `clock` to the
> first backfill frame, or between consecutive backfill frames;** the backfill completes without lagged;
> **the connection's pending live facts never exceed half of `perceived_backlog` while it runs;** and the
> world thread's p99 tick in the shutdown line is ≤ 50 ms. Backfill wall time, fact count, **time to
> welcome, time from `clock` to the first backfill frame, the longest gap between backfill frames, the
> peak pending depth, and the server's peak RSS (base and head)** recorded. **These latency bounds are for
> `since: null`; a resume near the head waits for the read after the `clock` (§5.8, QS11C-8).**

### 6.2 Why N = 2 s

**After this PR, the work before the welcome does not depend on the history's length.** It is:
- the join checks;
- one world-thread command (tick p99 ≤ 3 ms, measured);
- opening the save and decoding one fact.

That takes milliseconds here. It is subject to the pre-freeze Windows cold-open measurement (Status).

**The gaps after the welcome, for `since: null`.**
- From `clock` to the first frame: the fold up to the first 256 admitted facts, a few ms here.
- Between frames: about 256 × 15 µs ≈ 4 ms here, about 16 ms at 4×.

**What the current code does against 2 s.**
- It passes the welcome clause at 100 days here (1.9 s, under 2 s), so the bound is not decisive at short
  saves on a fast machine.
- On CA-13's 300-day save it fails decisively: 5.9 s here, more than 20 s at 4×.
- The mutations below run on the 300-day save.

**Unchanged.** `PATIENCE` stays at 20 s and is not the assertion. The clauses assert their bounds directly,
with their own messages.

### 6.3 Mutations

- **M-CA13 (unchanged).** The history read moves onto the world thread, so the tick bound fails.
- **M-CA13b.** The whole backfill is read before the welcome (today's code), so the welcome clause fails at
  300 days.
- **M-CA13c.** "Welcome, then collect everything, then send from memory": the clock-to-first-frame clause
  fails at 300 days, and F-7 fails deterministically.
- **M-CA13d.** The latch is removed, so F-2b fails: it sees a second welcome and a second full read.
- **M-CA13d2.** A passing probe clears the latch, so F-2d fails: a third full read and a second welcome.
- **M-CA13f.** The cancel flag is not checked during the fold, so F-6's near-head stop exceeds its bound.
- **M-CA13e.** The stall deadline is removed, so F-5 fails.

### 6.4 New server tests

These go in `server/tests/facts.rs`, with the in-test `TableHistory`. They are integration-level and
deterministic.

**F-1 (golden, I-CA13-1).** The frames are byte-equal to a **committed golden file captured on the base**,
before any behaviour change (C1, §11). The cases:
- 0 admitted facts: one empty frame, `through = head`;
- exactly 256 × k admitted, for k = 1 and 3;
- 256 × k + 1 admitted;
- an unrenderable tail: the last admitted facts are skipped, including the case where every admitted fact
  is unrenderable;
- `since` in the middle of a frame;
- `since: null` against a mid-history cursor.

**F-2 (transient failure).** The history fails after k facts, once. The test checks:
- `refused lagged` and `closing lagged` arrive after frames whose last `through` is a valid cursor;
- the latch probe succeeds on the rejoin with `resume` and that cursor;
- the rejoin receives exactly the remaining facts.

**F-2b (permanent failure, Godot retry rule).** The history always fails at fact k.
- The test client follows `world_client.gd`'s rule: resume on `lagged` after 1 s, and stop on
  `cursor_unavailable`.
- Assert exactly **one** welcome, **one** `lagged`, then `cursor_unavailable` with nothing granted.
- Assert exactly **two** reads of the history: the failing read and one probe of the failing block.
- Then quiet for 5 s: no further join.

**F-2c (permanent failure, SDK retry rule).** As F-2b, with an immediate retry on `lagged`
(`reconnect.py`). It drives the real SDK through its reconnect loop; the Python test lives under
`sdk/python/tests`. The SDK reports seat loss `cursor_unavailable`.

**F-3 (cannot be opened).** A history that cannot be opened is still `cursor_unavailable`, with nothing granted
(I-CA13-2).

**F-4 (client disconnects).** A client that disconnects mid-backfill stops the reader: `ReadEnd::Stopped`, the
cursor closed. The seat is held, as for any dropped socket.

**F-2d (the probe passes, the read always fails).** The test history's `verify` always succeeds, but its full
read always fails at fact k. Clients use the SDK's immediate retry. Assert:
- at most **two** full reads;
- two welcomes, each followed by `lagged`;
- then `cursor_unavailable` with no welcome, no probe and no third read;
- quiet afterwards.

**F-5 (stalled client).** A client sends `join` and then reads **nothing at all**, so it never drains even the
welcome. The test uses frames larger than the socket's send buffer: a small `SO_SNDBUF` on the server
socket in the test, or large rendered events. That makes the first backfill frame's send block. Assert that
the connection is released `lagged` within S + 1 s of the welcome.
The test history's read handle is closed (its transaction counter returns to 0).

**F-6 (server stop mid-backfill).** Run it twice: once while frames are streaming (the reader blocked in
`blocking_send` on a full channel), and once during a **near-head fold** (a resume with `since` near the
head, the test history slowed per fact, and no sink call yet). In both cases the stop returns within 1 s
plus one fact's fold.
- `server/tests`: every reader ends and the handle is released before the stop returns.
- Through the binary (`tools/cli/tests/perceived.rs`, every platform including Windows): a graceful stop
  mid-backfill, then the save directory is renamed. On Windows the rename fails if a handle remains.

**F-7 (bounded production).** A consumer that never reads after the welcome leaves the reader blocked. At most
capacity + 2 = 6 frames have been produced (counted by the test history's sink calls ÷ 256).

**F-8 (I-CA13-5, the live interleave).** The world commits live facts while the backfill streams; the test
history's read is slowed by a gate the test controls. Assert:
- every live fact arrives after the last backfill frame (the one with `through = head`), with ids > head;
- no fact is duplicated or lost across the backfill/live boundary;
- no `observation` or `delta` frame precedes a backfill frame.

## 7. What each client sees (R6)

**Python SDK** (`sdk/python/src/mineworld_sdk/session.py`, `JOIN_PATIENCE = 10 s`).
- It waits for the answer to `join`. Today a 300-day join is welcomed after the full read, so it fails at
  4× (more than 20 s).
- After this PR the welcome comes at once. **This improves.**

**Agent player** (`clients/agent/src/mineworld_agent/player.py`, `JOIN_PATIENCE = 15 s`, waiting in
`handle.first_observation`).
- After the SDK's join returns, the agent waits up to 15 s for the first `observation`. Observations wait
  behind the backfill (§5.8 Flow).
- Today the full read happens inside the SDK's 10 s welcome wait. After this PR it happens inside the agent's
  15 s observation wait.
- For `since: null`, the read must finish within 15 s instead of 10 s: a small improvement, but the agent
  still gives up its seat on a slow machine at 300 days (≈24 s at 4×). A near-head resume, which is the
  agent's normal reconnect with a stored cursor, waits the whole fold after the clock in both cases.
- So the agent's fixed 15 s wait is the defect that streaming exposes. Any fixed number fails for a long
  enough history.

**Proposed fix, inside this PR (C4, §11).** `first_observation` waits on **progress**, not a fixed total:
- it gives up only when **no frame of any kind** has arrived for 15 s;
- every `perceived` backfill frame resets the wait;
- it gives up at once on a seat loss, as today.

This is an agent-side change, with no wire change and no server change. Test: an agent joining against a
server whose test history streams slowly (frames every 1 s for 30 s) keeps its seat and gets its first
observation.

**What the progress-based wait fixes, and what it does not.**
- **Fixed: a fresh join** (`since: null`). Backfill frames arrive every few milliseconds, so the wait never
  runs out, however long the history is.
- **Not fixed: the agent's normal reconnect**, a resume with its stored cursor, near the head. That resume gets
  **no frame at all** between `clock` and its first backfill frame for the whole fold: 5.9 s here at 300 days,
  about 24 s at 4×. So on a slow machine the agent still gives up its seat at 15 s.
- This is **Q4's limit, not a regression**. The agent is not worse than today in absolute terms: today the
  same read sits inside the SDK's 10 s welcome wait (rt2 concurs). The fix is Q4's follow-up, the
  snapshot-seeded read (QS11C-8). The CA-13 text and §5.8 say so.

**Changing the order instead** (sending observations before the backfill ends) is rejected: it breaks §5.8's
order rule ("never sees the world change before it has been told the facts that changed it").

**Godot clients (2D, 3D).** No post-welcome patience was found (rt2). On the wire they are unchanged, except
that a failed read now ends in `cursor_unavailable` after one resume (§3.5) instead of looping.

**`tools/cli/tests/support` (`Client::frame()`).** Unchanged. `PATIENCE` is not raised.

## 8. Invariants

- **I-CA13-1.** The order and content of `perceived` frames are unchanged, byte for byte: chunking, `through`
  values, the empty end frame, skipped unrenderable facts (F-1).
- **I-CA13-2.** `cursor_unavailable` before any grant is unchanged for invalid cursors and for histories that
  cannot be opened (F-3). It is extended to latched histories whose probe fails (F-2b, F-2c).
- **I-CA13-3.** Replay and resume cursors are unchanged. Every `through` sent is a valid cursor, and a rejoin
  from any of them receives exactly the later facts (F-2; CA-12 and the existing resume tests in
  `tools/cli/tests/perceived.rs`).
- **I-CA13-4.** The world thread never reads history, and its p99 tick is unchanged (CA-13, M-CA13).
- **I-CA13-5.** §5.8's order rule is unchanged: every backfill frame precedes the live stream and any
  observation or delta (F-8).
- **I-CA13-6.** No new wire value: no new frame kind, field, refusal code or closing reason. Only the meanings
  in §5.1 change.
- **I-CA13-7.** Resources are bounded. A reader produces at most capacity + 2 frames ahead of the socket (F-7).
  It holds its read transaction no longer than the read plus the stall deadline (F-5), and never past a
  server stop (F-6).

## 9. Memory bound

- **Today.** A joining connection holds every admitted envelope, then every rendered fact, then every frame of
  its backfill at once: O(admitted facts), 342 932 at 300 days, per concurrent joiner.
- **After.**
  - At most 6 frames: ≤ 1 536 rendered facts per joining connection.
  - The audience fold's own state, which is O(world), not O(history).
  - The save is read one sealed block at a time, as today (`ARC-89`).
- **Evidence.** CA-13 records the server's peak RSS during the backfill on **both the base and the head**. It is
  recorded, not asserted, because RSS is platform-noisy. F-7 is the deterministic proof.

## 10. Operator questions and answers

1. **Q1′, point (a).** How does a read that fails after the welcome end, given that a permanent failure would
   make plain `lagged` loop forever on today's clients (Godot resumes on `lagged` every 1 s with its backoff
   reset by each welcome; the SDK retries `lagged` immediately; every cycle is a full fold)?
   - **(i) `lagged` plus the server latch of §3.5.** No wire change. Recommended by rt2, the coordinator and
     this design.
   - (ii) A new non-retried `closing.reason` `history_unavailable`.
   - (iii) `lagged` with a cap on failures per `resume`.

   **Answer (operator, 2026-12-06): (i), `lagged` plus the server latch of §3.5.**
2. **Q2, point (b).** Keep the 4 096-fact `perceived_backlog` rule during the streamed backfill, proven by the
   CA-13 peak-pending clause (recommended), or suspend it until the backfill drains?
   - **Q2b.** What bounds a slow or stalled client while it holds a read transaction? Proposed: a backfill
     stall deadline S on every send of a backfill frame, including the first. The server's own read time
     before a frame exists is not counted against the client. When it expires, the client is released
     `lagged` and the read ends. Recommended **S = 10 s** (§4).

   **Answer (operator, 2026-12-06): keep the 4 096 bound, proven by the CA-13 peak-pending clause; S = 10 s
   on every send, including the first.**
3. **Q3′.** The CA-13 clauses of §6.1 with N = 2 s, for `since: null`, including clock-to-first-frame. The bound
   is fixed only after the pre-freeze Windows cold-open measurement.

   **Answer (operator, 2026-12-06): as recommended. The 2 s bounds stand, conditional on the pre-C1 Windows
   measurement (Status); a measurement over 0.5 s returns the welcome bound to the operator as a
   deviation.**
4. **Q4.** Accept that a near-head resume still waits for the whole read after the `clock`, recorded in §5.8's
   text, with the snapshot-seeded read (QS11C-8) as a measured follow-up PR? Recommended: yes.

   **Answer (operator, 2026-12-06): yes.** The limit is stated in §5.8's text. QS11C-8 is the follow-up.
5. **Q5.** Approve the `PerceivedHistory` seam change (`Vec` → sink, plus `verify`, §3.4)? **Decided by the
   coordinator on 2026-12-06: approved; no decision record needed.** Listed so that the operator sees it.

The agent player's progress-based join wait (§7, C4) is part of this design, not a separate question: no wire
or server change, and it is subject to the freeze like the rest.

## 11. Commit plan

Each commit tracks implementation, deterministic validation and LLM logic review as separate items.

**C1. Seam and golden, no behaviour change.**
- `PerceivedHistory` becomes the sink form plus `verify`.
- `read_backfill` collects through the sink into the same `Vec`, so behaviour is identical.
- The F-1 golden is captured on the **base commit**, before the trait edit, through today's
  `backfill_frames`, and committed in C1. C1's F-1 then reproduces it through the new sink form. So the golden
  is proven against the untouched code, not against code that has already been edited.
- Validation: `cargo test -p mineworld-server`; `-p mineworld-cli --test perceived` (non-ignored).

**C2. The `PROTOCOL.md` wording delta, as its own commit.**
- Exactly the §5.1 text: §4.1 row 5 and the "all pass" row; §5.5 `cursor_unavailable` and `lagged`; §5.6 `lagged`;
  §5.8 *The head*. The figure 10 s is the ruled S.
- The step-12 §17 CA-13 ledger row amended to §6.1's text.
- No code. It lands before C3 so that the behaviour commit implements text already on the branch.
- Validation: read against §5.1 word for word; `git diff --stat` touches only `server/PROTOCOL.md` and
  step-12.

**C3. Streamed backfill (server).**
- §3.1–§3.3: the open before the welcome, the reader with its cancel flag, the bounded channel, and the
  backfill as `stream`'s first source with live delivery gated.
- §3.5 latch (sticky on a second failure; cleared only by `Completed` or restart).
- §4: the per-send stall deadline raced in the select, and the shutdown order.
- Tests: F-1 (the golden, unchanged from C1), F-2, F-2b, F-2d, F-3..F-8.
- Mutations M-CA13c (F-7), M-CA13d, M-CA13d2, M-CA13e and M-CA13f, applied and reverted.

**C4. Clients.**
- The agent's progress-based join wait (§7) and its test.
- F-2c through the real SDK.
- Validation: the agent and SDK Python tests for the touched modules.

**C5. CA-13.**
- The §6.1 clauses in `tools/cli/tests/perceived.rs`.
- The shutdown line's peak pending depth.
- Peak RSS recorded.
- F-6 through the binary.
- Validation: CA-13 on 100- and 300-day saves, once each, through `cast-slots/with-slot.sh`. M-CA13 and M-CA13b
  on 300 days.
- Remote: the nightly stability jobs on all three platforms, recorded separately.

**Validation budget.**
- CA-13: at most 4 local runs.
- Save creation: about 3 minutes each at 300 days; saves deleted afterwards.
- Plus the pre-C1 Windows cold-open measurement (one CI dispatch, §14).

## 12. Alternatives rejected

- **Snapshot-seeded fold (QS11C-8).**
  - It is a constant factor at best. The facts after the snapshot are still folded, and a `since: null`
    backfill still renders every admitted fact.
  - The welcome would still wait for the read.
  - It remains the follow-up for Q4: a complement, not a substitute.
- **Bounded backfill with client paging.**
  - It changes the wire: a new request, or a new meaning of `since` plus an end marker.
  - Every client (2D, 3D, MCP adapter, cognition) would have to implement it.
  - §5.8 is already a cursor-resumable stream.
- **Raising `PATIENCE`.** It hides an unbounded latency (§2.2).
- **A faster whole read before the welcome.** A constant factor; the latency is still linear in the history.
- **Observations before the backfill ends.** It breaks §5.8's order rule (§7).
- **Suspending the 4 096 bound during the backfill.** Unbounded memory (§5 (b)).

## 13. r2 and r3 changes (rt2 review and re-check, 2026-12-06)

| Finding | Where addressed |
| --- | --- |
| R1 `lagged` loop on a permanently unreadable history | §3.5 latch (clears on a successful probe or a restart), §5 (a), Q1′, F-2b/F-2c, M-CA13d |
| R2 stalled client holds transaction/thread/handle; `greet` blind to release, stop and incoming frames | §3.2 (backfill as `stream`'s first source), §4 stall deadline, F-5, F-6, I-CA13-7, M-CA13e, Q2b |
| R3 collect-after-welcome passes; the 1.9 s claim | §6.1 clock-to-first-frame clause, F-7, M-CA13c; §6.2 corrected; `since: null` scope stated |
| R4 I-CA13-5 untested; golden edge cases | F-8; F-1 cases named; golden committed in C1 on unchanged behaviour |
| R5 §4.1 table rows | §5.1 (row 5, "all pass"); the §5.6 row names all meanings |
| R6 clients | §7; the agent's progress-based wait (C4) |
| r2 re-check F1 the probe clears the latch | §3.5: a passing probe admits but does not clear; a second failure makes the latch sticky; at most 2 full reads per process; F-2d, M-CA13d2 |
| r2 re-check F2 a first send that blocks | §4: S bounds every send, including the first, raced in the select; F-5 with a small send buffer; §5.5 wording |
| r2 re-check F3 no sink call during the fold | §3.3 cancel flag per folded fact; §4 shutdown order; F-6 near-head stop; M-CA13f |
| r2 re-check F4 near-head reconnect of the agent | §7: fixed for a fresh join, not for a near-head resume (Q4's limit) |
| Nits | `Client::frame()` cited by symbol; `server/src/perception.rs`; `ControlFlow::Break` → `ReadEnd::Stopped` (§3.3); base RSS recorded; C1 split |

One correction to R6 as stated in the review: the agent's 15 s wait does not get worse in absolute terms. Today the read
sits inside the SDK's 10 s wait; afterwards it sits inside the agent's 15 s wait. It is still a fixed bound that a
long enough history breaks. So it is fixed here (§7) rather than left as found.

## 14. Pre-C1 gate: the Windows cold-open measurement

**Status: PASS, recorded 2026-12-06.** The 2 s welcome bound of §6.1 stands.

**Procedure** (base `origin/main` with no implementation; one Windows CI run):
1. On the Windows runner, make the 300-day market-town save with the stability job's recipe:
   `mineworld run worlds/market-town --headless --seed 7 --days 300 --save <S>`, about 74 MB.
2. Without touching `<S>` in between, run a **measurement-only** ignored test twice, each in a new
   process. The first run is the cold open, with Windows Defender's first scan by a reading process; the
   second is the warm open.
   - The test lives on a throwaway branch (`measure/ca13-cold-open`) that is never merged and changes no
     product code.
   - Suggested home: `persistence/tests/cold_open.rs`, reading the save path from an environment variable.
   - It times `SqliteBackend::open(<S>, Durability::ProcessCrash)` plus the first row of `facts_after(None)`,
     decoded as `tools/cli/src/history.rs::Decoded` does. That is exactly §3.1 step 3.
3. Record both wall times, the save's size and its fact count.

**Why not an existing command.** No CLI command does only this:
- `mineworld inspect` checks that every fact has a cause, so it reads the whole log.
- `mineworld perceived` folds from genesis.

Both are O(history), and would measure the wrong thing.

**Reading the result.**
- At or under 0.5 s: **PASS**, and the 2 s bound stands.
- Over 0.5 s: **FAIL**, and the welcome bound returns to the operator as a deviation, with the figures,
  before any commit asserts it.

**Result: PASS.** Recorded 2026-12-06 from GitHub Actions run 47703798729 (job 146253577894,
`cold-open (windows-2025)`).
- The branch `measure/ca13-cold-open`, head 431c9b9e, was test commit 8af293fcb on main a7559b9d7 plus the
  CI lane's one-job workflow `measure-ca13.yml`. The branch has since been deleted.
- The save: 1 065 035 facts, 74 452 992 bytes, made on the runner in 556 s. It is the same save as the local
  300-day save (fingerprint f7294ed19faeee94).

| Run | `wall_ms` (open + first fact decoded) |
| --- | ---: |
| Cold: first process after the save was written | **9.6** |
| Warm: a second, new process | 9.0 |

- 9.6 ms is about 2 % of the 0.5 s threshold.
- **Caveat:** the first open came right after the save was written, so the OS file cache may still have held
  it. It is a first-process open, not a cold-disk read. The work does not grow with the log.
- The same test locally (macOS, 30-day save) gave 5.1 ms and 2.7 ms.

- "Cold" here means the first open by a new process after the runner wrote the file. That is fair for
  CA-13, where the server opens a save the same job just made. It understates a cold start after a reboot,
  which is not measured.
- Evidence kept: the measurement test's source (`persistence/tests/cold_open.rs` on
  `measure/ca13-cold-open`) is copied with the run id into
  `/Users/yuema137/mineworld-worktrees/inv-ca13-logs/` before the branch is deleted.

## 15. Execution contract (for a cold start)

**Owner and checkout.**
- One fresh implementation session, dispatched by the coordinator after this design is on `main`.
- Its own worktree under `/Users/yuema137/mineworld-worktrees/`, on a branch from `origin/main` at dispatch
  (suggested name `mvp0/pr-ca13-streamed-backfill`).
- Before editing, confirm no other session holds that worktree.

**Read first, in full.**
- This document, §§1–14.
- `server/PROTOCOL.md` §4.1, §5.5, §5.6, §5.8.
- step-12 §17 CA-13 and R-SC2.
- `docs/ENGINEERING_RULES.md`, `docs/ENGINEERING_STANDARDS.md`.

**Paths it may change.**
- `server/src/perception.rs`, `server/src/protocol/fact.rs`, `server/src/session.rs`, `server/src/session/join.rs`.
- The host and runtime files that hold the history and the latch: `server/src/host.rs`,
  `server/src/host/handles.rs`, `server/src/runtime.rs`, `server/src/runtime/delivery.rs`; a new
  `server/src/session/backfill.rs` if the reader and its channel need a home.
- `server/tests/facts.rs`, plus a new golden file under `server/tests/`.
- `tools/cli/src/history.rs`, `tools/cli/tests/perceived.rs`, `tools/cli/tests/support/` (no `PATIENCE`
  change).
- `clients/agent/src/mineworld_agent/handle.py`, `player.py` and their tests; `sdk/python/tests` (F-2c).
- `server/PROTOCOL.md` (C2 only), the step-12 §17 CA-13 row, this ledger.

Anything else is a bounded discovery to record, or a deviation to bring back.

**Commits.** C1 → C5 in §11's order, each semantic, with `Co-Authored-By: Claude Opus 5.5
<noreply@anthropic.com>`.
- C1 captures the golden on unchanged behaviour.
- C2 is the `PROTOCOL.md` wording delta alone.
- No commit asserts the welcome bound before §14's result is recorded as PASS, or the operator rules on a
  deviation.

**Each commit has three separate checklist items:** implementation, deterministic validation, and LLM logic
review, each with evidence. `N/A` only with the audited reason.

**Validation.**
- Server and CLI tests of the touched crates only (not the full workspace; R-LOAD-1).
- The CA-13 budget of §11.
- Heavy jobs only through `/Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh`.
- Mutations applied and reverted, each recorded with its failing test.
- Local and remote results recorded separately. CI relevant-per-PR; no `milestone` label.

**Stop and return to the coordinator** on any change to:
- a wire value (frame kind, field, refusal code, closing reason);
- §5.1's text beyond the ruled figure;
- the 4 096 bound or S;
- ownership (the server owns delivery; the CLI composes the history);
- scope beyond §11.

The same applies if the Windows measurement or C5 shows the 2 s bounds cannot hold.

**Never.** Raise `PATIENCE`; push `main`; force-push; merge; tag; spend.

**Done means.**
- C1–C5 green locally.
- CA-13 recorded on 100 and 300 days with all §6.1 figures.
- Mutations caught.
- PR opened with evidence, then READY FOR OPERATOR REVIEW, not merged.

## 16. What was not run for this design

- Windows and Linux locally.
- The pre-freeze Windows cold-open measurement.
- Any mutation.
- Peak RSS.
- Any implementation.
- WAL growth under a stalled reader: reasoned from SQLite's WAL rules, not measured.
- Nightly 47687140210 (the CI lane reports it).

## 17. Execution ledger (live)

```text
Session:       fresh implementation session, dispatched by the primary coordinator 2026-12-06
Worktree:      /Users/yuema137/mineworld-worktrees/impl-ca13 (this session alone)
Branch:        mvp0/pr-ca13-streamed-backfill-impl, from origin/main f47b1ad64 (design merged at a3ba82575)
Target dir:    /Users/yuema137/mineworld-worktrees/_targets/impl-ca13 (deleted at the end)
Evidence:      /Users/yuema137/mineworld-worktrees/_evidence/ca13-impl/
Endpoint:      implement, validate, commit, push the branch, open the PR ready for review (coordinator's
               dispatch, CLAUDE.md §3.4 grants); merge: never (operator only).
```

### 17.1 Bounded discoveries and deviations

**D-1. The read's stop flag is a parameter of `perceived` (seam detail, §3.3 vs §3.4).**
- Previous assumption: §3.4's signature (`each` only) carries the stop; §3.3 also requires a cancel flag
  checked "on every folded fact, admitted or not".
- Audit: the fold is inside the history (`SavedHistory` runs `perceived_by` over the save); `each` is called
  only for admitted facts, so nothing outside the history can see a folded-but-not-admitted fact.
- Decision: `perceived(&self, observer, since, through, stop: &AtomicBool, each)`; the history reads `stop`
  (one relaxed load) per folded fact. Both implementers are in this repository (§3.4), ownership does not
  move, and §3.3's behaviour is exactly what the flag implements. No other seam change.
- Validation: F-6's near-head stop and M-CA13f (C3).

**D-2. `HistoryUnavailable` carries the failed position.**
- §3.5's latch records "the `EventId` (or block) at which a read failed", and `verify(Some(at))` probes it.
  Only the history knows the failed fact (the reader sees admitted facts only). `HistoryUnavailable` changes
  from `HistoryUnavailable(pub String)` to `{ cause, at: Option<EventId> }` with `new`, `at`, `cause`,
  `position`; its `Display` is the cause, so every `detail` text built from it is unchanged.
- `SavedHistory` reports the id of the row whose decode failed, or the fact after the last decoded one when
  the row itself could not be read.

**D-3. F-1's "unrenderable" cases cannot be constructed.**
- Audit: `wire_fact` fails only if `serde_json::to_value(EventEnvelope)` or the read-back through the
  contract's `TryFrom<EventEnvelopeFields>` fails. Every constructor of an envelope's parts validates
  (`EventTypeId::from_static`/`SystemId::from_static` are compile-time checked, `PlaceId::new` checks the
  type, the opaque ids round-trip any `u64`, `EventEnvelope::new` takes the event type from the record), and
  `EventEnvelope` has no constructor that lets the halves disagree. So no test can hand the server an
  envelope that `wire_fact` refuses.
- Consequence: the skip of an unrenderable fact stays the same `filter_map` before chunking. For the chunker,
  "every admitted fact is unrenderable" is "no rendered fact", which F-1 pins as the "nothing learned" case
  (one empty frame, `through` = head). Recorded rather than faked with a test-only renderer.

### 17.2 Commit ledger

**C1. Seam and golden, no behaviour change.**
- [x] Implementation.
  - `server/src/perception.rs`: `PerceivedHistory::perceived` pushes into `each` and returns
    `Result<ReadEnd, HistoryUnavailable>`; `verify(at)`; `ReadEnd { Completed, Stopped }`;
    `HistoryUnavailable { cause, at }` (D-1, D-2). `ReadEnd` re-exported from `lib.rs`.
  - `server/src/protocol/fact.rs::read_backfill`: collects through the sink into the same `Vec`, with a stop
    flag that is never set, then today's `backfill_frames`. Behaviour identical.
  - `tools/cli/src/history.rs`: `SavedHistory::perceived` streams into the sink (stop flag read per folded
    fact); `verify` opens the save and decodes the fact `at` (or the first) through `facts_after(at - 1)`;
    `Decoded` keeps the failed fact's id. `with_saved_facts` (used by `mineworld perceived`) is unchanged.
  - `server/tests/facts.rs`: `TableHistory` in the sink form (`offer`, `read_all` helpers); CA-5 reads
    through `read_all`; F-1 `the_backfill_frames_are_the_golden_frames` with `GoldenHistory` and the
    golden world (800 genesis facts; seats learning 0, 256, 768, 257 of them).
  - `server/tests/backfill_frames.golden` (562 319 bytes, sha256
    `ebe7bc6440f71665a609a0652937801500c8aa9bfe093f36bac48feb2ae6df4f`): 7 cases, 11 frames.
- [x] Validation.
  - Golden captured on the **unchanged base** f47b1ad64 (only `server/tests/facts.rs` edited), through
    today's `read_backfill`/`backfill_frames` over a real socket:
    `MINEWORLD_WRITE_BACKFILL_GOLDEN=1 cargo test -p mineworld-server --test facts the_backfill_frames_are_the_golden_frames`;
    then the comparing run twice on the base: PASS, PASS (deterministic).
  - After the seam edit: `cargo test -p mineworld-server`: every target PASS (lib 94, facts 7 including F-1
    byte-equal to the base golden, the other socket tests unchanged).
  - `cargo test -p mineworld-cli --test perceived`: 3 passed, CA-13 ignored as before (41 s).
  - `cargo clippy -p mineworld-server -p mineworld-cli --all-targets -- -D warnings`: clean. `cargo fmt`: clean.
- [x] Review.
  - Every implementer (2) and caller (`read_backfill`, CA-5) audited; `with_saved_facts`'s other caller
    (`tools/cli/src/perceived.rs`) keeps its error type. `Display` of `HistoryUnavailable` is the cause, so
    the `cursor_unavailable` detail text is unchanged.
  - `SavedHistory`: a sink `Break` returns `Stopped` before the decode error is consulted, which is right (the
    consumer left; the history is not judged). A `take_while` ended by the flag is `Stopped`, never `Completed`.
  - `verify(Some(1))` reads from the first fact (`checked_sub` then `> 0`), so the probe of fact 1 is the
    same as the open.

**C2. The `PROTOCOL.md` wording delta.** Commit 8baf729e6.
- [x] Implementation: §4.1 row 5 and the "all pass" row; §5.5 `cursor_unavailable` and `lagged` (S = 10 s);
  §5.6 `lagged`; §5.8 *The head*, appended — exactly the §5.1 text. The step-12 §17 CA-13 row carries the §6.1
  text, marked as amended by this PR and the operator's ruling.
- [x] Validation: `git show --stat 8baf729e6`: `server/PROTOCOL.md` and `step-12-server.md` only; the diff read
  against §5.1 phrase by phrase (no wire value, no other row touched). No Chinese mirror of `PROTOCOL.md`
  exists (`ls server/`).
- [x] Review: the four meanings of `lagged` in §5.5/§5.6 are the ones C3 sends (overflow: unchanged text;
  stall: "the backfill stalled"; read failure: "the history could not be read: …"); `cursor_unavailable`'s new
  meanings are the open failure (cause as before) and the latched probe ("… could not be read at <id>: …").

**C3. Streamed backfill (server).**
- [x] Implementation.
  - `server/src/protocol/fact.rs`: `read_backfill` and the collect-then-chunk `backfill_frames` are replaced by
    `BackfillFrames`, a streaming chunker: `push(fact)` renders (skipping and logging an unrenderable fact, as
    before) and hands back the previous frame once it is full **and** another fact follows; `finish()` is the
    last frame, `through` = head, empty when nothing was rendered. Byte-identical by construction; F-1 proves it.
  - `server/src/session/backfill.rs` (new, 313 lines): `Backfills` (one per host): the latch
    (`Clear`/`Failed`/`Sticky`), the running readers (a `watch` of their stops) and `stopping`.
    `open()` (§3.1 steps 2–3: sticky → refused unprobed; latched → `verify(Some(at))`; else `verify(None)`; on a
    blocking task). `start()` spawns the reader on the blocking pool with a channel of `CHANNEL_FRAMES` = 4;
    the reader folds through the sink into `BackfillFrames` and hands each frame over with `hand_over`, which
    waits on the channel or the reader's stop (`Notify` + flag; the history reads the same flag per folded
    fact, D-1). A panic in the history is caught and treated as a failed read. `ended()` updates the latch
    (Completed clears; a failure sets, or makes sticky when already set; Stopped leaves it) **before** the
    session can hear the outcome, then deregisters. `stop()` raises every stop and waits for every reader.
    `Streaming` (the session's end): `next()` frames in order, `ended()` the outcome; dropping it stops the reader.
  - `server/src/session/join.rs`: after the seat is granted, a join owed a backfill runs `Backfills::open`
    (refusal → `leave(Left)` and `cursor_unavailable`, as today) and starts the reader before the welcome is sent.
  - `server/src/session.rs`: `greet` sends welcome and clock only. `stream` takes the backfill as its first
    source: while it runs, the observation channel and the clock are not polled (they queue exactly as they
    did when the backfill was sent before `stream`), `released` and incoming frames are, and every send is
    `send_bounded`: raced with `released` and bounded by `STALL` = 10 s. New `Ending::Lagged(detail)`:
    `host.lagged(seated)` then `refused lagged` + `closing lagged`, the epilogue itself bounded by `STALL`.
    A reader stopped under the session (only a server stop does that) ends `world_stopped`.
  - `server/src/host.rs`: `WorldHost` owns `Arc<Backfills>`; `backfills()`, `lagged(seated)` (new
    `Command::Lag`, handled in `runtime.rs` by the existing `lag`, made `pub(super)` in `runtime/delivery.rs`);
    `shutdown()` stops and waits for every reader **before** it stops the world (§4 order).
  - `server/src/session/tests.rs`: the greeting fixture loses its `backfill` field (bounded: the type changed).
  - Tests: `server/tests/backfill.rs` (F-2, F-2b, F-2d, F-3, F-4, F-5, F-6 ×2, F-8),
    `server/tests/backfill/scripted.rs` (the scripted history and world), `server/tests/backfill/golden.rs`
    (F-1, moved from `facts.rs` unchanged in substance), `server/src/session/backfill/tests.rs` (F-7).
- [x] Validation (local, macOS, base 8baf729e6 + this diff).
  - `cargo test -p mineworld-server`: every target PASS — lib 95 (incl. F-7), `backfill` 10 (F-1 byte-equal to
    the C1 golden, which this commit does not touch; F-2..F-8), `facts` 6, all other socket targets unchanged.
  - Figures: F-7 read 1 281 facts (5.00 frames) ahead of a session that reads nothing (bound 1 536); F-5
    released 10.03 s after the join (bound 11 s), the read held open until then and closed after; F-6 stop
    3 ms while streaming and 0 ms during a near-head fold.
  - `cargo test -p mineworld-cli --test perceived --test facts --test server_command --test save_retention`:
    3 + 2 + 10 + 1 passed (CA-13 and one retention test ignored as before).
  - `cargo clippy -p mineworld-server -p mineworld-cli --all-targets -- -D warnings`: clean; `cargo fmt`: clean.
  - Mutations, each applied to the final C3 code, run alone, and reverted (`_evidence/ca13-impl/mutants/`,
    `c3-final.txt`); every one FAILED its test:

    | Mutant | Change | Killed by | How |
    | --- | --- | --- | --- |
    | M-CA13c | the reader collects every frame, then sends from memory | F-7 | "ran 5 120 facts ahead … (bound 1 536)" |
    | M-CA13d | a failure never sets the latch | F-2b | a second welcome instead of `cursor_unavailable` |
    | M-CA13d2 | a passing probe clears the latch | F-2d | a third welcome instead of the sticky refusal |
    | M-CA13e | no stall deadline on a backfill send | F-5 | "released 20.0 s after the join; the bound is 10 s + 1 s" |
    | M-CA13f | the history is handed a stop flag nobody sets | F-6 near-head | "the stop took 3.94 s" |
    | M-g | observations not gated during the backfill | F-8 | an observation and a live fact before the backfill's frames |
    | M-h | `shutdown` does not stop the readers first | F-6 streaming | a reader still open when the stop returned |
    | M-i | dropping the session's end does not stop the reader | F-4 | the reader never stopped (the test gate gives up at 20 s so it fails, not hangs) |
    | M-j | no open before the welcome | F-3 | a welcome instead of `cursor_unavailable` |
    | M-k | the last frame's `through` is its last fact, not the head | F-1 | the golden differs at line 3 |

    M-CA13 and M-CA13b are C5's (the binary, 300 days).
- [x] Review.
  - Order (I-CA13-5): the observation channel is the only path for live facts, observations and deltas, and it
    is not polled until `Ended::Completed` has been read, which follows the last frame's send. A `result` may go
    between backfill frames (§3.2); its facts are live and queue. F-8 and M-g.
  - The latch is updated before the reader's `JoinHandle` completes, so a client told `lagged` can never rejoin
    ahead of the latch (the SDK retries at once).
  - Every send during a backfill is bounded (not only backfill frames): a stalled client that also submitted
    would otherwise hold the read behind a `result` send. Recorded as D-5.
  - Server stop: the readers are stopped and joined before `Command::Shutdown`, so a stalled or folding reader
    never holds a handle on the save while the world closes it (F-6, M-h).
  - Debt: `stream` grew from 71 to 85 lines (the select gained one branch and the gating); `backfilled` and
    `send_bounded` were extracted to keep it there. New files are within the size triggers (largest new source
    file 313 lines; test files 643, 324, 162). `facts.rs` shrank by the moved F-1. No new dependency.

### 17.3 Further discoveries (C3)

**D-4. Test layout.** F-1 moved from `server/tests/facts.rs` (where C1 committed it) to
`server/tests/backfill/golden.rs`, and the new socket tests went into `server/tests/backfill.rs` with the scripted
history in `server/tests/backfill/scripted.rs` (`#[path]` modules of one test binary), instead of growing
`facts.rs` past 1 500 lines. F-7 is a unit test in `server/src/session/backfill/tests.rs`: through a socket the OS
buffers would absorb several frames, so "at most capacity + 2 frames produced" is only observable at the channel.

**D-5. Every send while a backfill runs is bounded by S, not only backfill frames.** §4 bounds the backfill's
sends; a `result`, a refusal of a malformed frame, or the `lagged` epilogue sent to a client that stopped reading
would otherwise block the session — and with it the reader on its full channel — without bound. Same S, same
`lagged` ("the backfill stalled"). No frame, order or reason changes.

**D-6. A reader stopped while its session still reads it ends the connection `world_stopped`.** Only the server's
stop does that (the session's own drop is the other way to stop a reader, and then nobody reads). The world stops
right after, and `world_stopped` is what the client would be told a moment later anyway.

**C4. Clients.**
- [x] Implementation.
  - `clients/agent/src/mineworld_agent/handle.py`: `first_observation(patience)` waits on the observation signal
    **or** a new progress event, set (and replaced) by `_progressed()` on every `perceived` batch `_drain` takes;
    it raises `TimeoutError` only after `patience` seconds with neither. A seat loss still ends it at once.
    `player.py`: `JOIN_PATIENCE`'s docstring says what it now bounds (15 s unchanged).
  - `clients/agent/tests/test_join_patience.py` (new): a scripted socket welcomes at once, then sends backfill
    frames at a set pace, then the first observation. With `JOIN_PATIENCE` lowered to 1 s: eight frames 0.4 s
    apart (3.2 s in all) keep the join, which returns after the observation; one frame and then 2 s of silence
    gives up `not_connected`, as before.
  - `sdk/python/tests/test_resuming.py`: F-2c `test_a_history_that_keeps_failing_ends_the_seat_after_one_lagged_retry`
    — the real `ResumingSeat` through its reconnect loop against a scripted server that answers as C3's server
    does: frames, `refused lagged` ("the history could not be read: …"), `closing lagged`; the immediate retry
    (resume and the committed cursor) is refused `cursor_unavailable` ("… could not be read at 13: …"). The seat
    is lost `cursor_unavailable` after exactly two attempts, the retry undelayed.
  - No SDK source change: its table already retries `lagged` at once and ends on `cursor_unavailable`.
- [x] Validation (local, macOS).
  - `uv run --locked pytest` in `sdk/python`: `test_resuming.py test_perceived.py test_real_resume.py
    test_real_server.py`: 56 passed (the real ones against this branch's binary, `MINEWORLD_BIN`).
  - In `clients/agent`: `test_join_patience.py test_leave_unconfirmed.py test_restart.py test_two_handles.py`:
    9 passed (`test_restart`/`test_two_handles` against this branch's binary).
  - `uv run --locked ruff check`, `ruff format --check`, `pyright` over `clients/agent sdk/python`: clean.
  - Mutations (reverted after each): the old fixed `asyncio.timeout(patience)` wait → FAILED
    `test_a_backfill_that_keeps_arriving_keeps_the_join_waiting` ("not_connected: no observation arrived");
    `cursor_unavailable` removed from the SDK's final refusals → FAILED F-2c (a third attempt).
- [x] Review.
  - The agent's wait now has no total bound while frames keep coming; a server that streams forever without an
    observation is not a case §5.8 allows (the backfill ends at the head), and a seat loss still ends the wait.
  - Not fixed, as §7 records: a near-head resume gets no frame between the `clock` and its first backfill frame
    for the whole fold (Q4's limit; QS11C-8).
  - The progress event is separate from `_observed`, so `wait(view_changed)` and the other `signal()` users are
    not woken by backfill batches.

**C5. CA-13.**
- [x] Implementation.
  - `server/src/runtime.rs`, `runtime/delivery.rs`: `perceived_peak`, the most `perceived` facts any one
    connection had waiting, updated where a live fact is queued; printed on the graceful stop as
    `[world] perceived backlog peak N of B`, after the ticks line. `docs/MODULE_SPEC.md`'s `server` row names the
    new line (D-7).
  - `tools/cli/tests/perceived.rs`: CA-13 asserts §6.1's clauses — welcome and clock ≤ 2 s after the join, the
    first backfill frame ≤ 2 s after the clock, every gap between backfill frames ≤ 2 s, at least two frames
    (no vacuous gap), the peak pending ≤ half of `perceived_backlog`, and the tick budget as before — and
    records the backfill's size and time, the frame count and the server's peak RSS (`ps` from outside every
    100 ms; "not measured here" where there is no `ps`). The latencies are printed before the stop so that a
    run of a server without the backlog line (the base) still records them.
  - `a_stop_mid_backfill_lets_go_of_the_save` (F-6 through the binary, not ignored, every platform): a 10-day
    market-town save; a client with a 4 KiB receive buffer reads its welcome and nothing more; Ctrl-C; the
    client then holds fewer backfill facts than `mineworld perceived` exports (the stop was mid-backfill), and
    the save directory is renamed away and back (on Windows a handle left open refuses it).
  - `tools/cli/tests/support/mod.rs`: `Server::pid()`. `PATIENCE` unchanged.
- [x] Validation (local, macOS arm64, saves made with this branch's binary under `cast-slots/with-slot.sh`:
  100 days 84 s, 200 days 170 s, 300 days 269 s; `_evidence/ca13-impl/ca13-*.log`).

  | Run (300-day unless noted) | Welcome | Clock | Clock → first frame | Longest gap | Frames | Backfill | Peak pending | Peak RSS | Tick cpu p99 / wall p99 | Result |
  | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
  | head, 100 days | 2 ms | 2 ms | 5 ms | 5 ms | 447 | 114 249 facts, 1.3 s | 4 of 4 096 | 45 MiB | 3.1 / 3.2 ms | PASS |
  | head, 200 days | 2 ms | 2 ms | 5 ms | 6 ms | 891 | 228 022 facts, 2.7 s | 0 of 4 096 | 46 MiB | 4.6 / 4.6 ms | PASS (peak clause INCONCLUSIVE: no live fact during the backfill) |
  | head, 300 days | 6 ms | 6 ms | 7 ms | 13 ms | 1 340 | 342 932 facts, 4.0 s | 2 of 4 096 | 44 MiB | 1.4 / 1.5 ms | PASS |
  | base f47b1ad64 source (= M-CA13b), 300 days | **5 311 ms** | 5 311 ms | 1 ms | 2 ms | 1 340 | 342 935 facts, 6.5 s | (no line) | **2 659 MiB** | 2.0 / 4.5 ms | FAIL |
  | M-CA13 (history folded on the world thread), 300 days | **3 465 ms** | 3 465 ms | 8 ms | 10 ms | 1 341 | 342 942 facts, 8.5 s | 6 of 4 096 | 47 MiB | 3.0 / 3.0 ms | FAIL |

  - Peak RSS per joiner: 44–46 MiB for the whole server on the head, flat from 100 to 300 days; 2 659 MiB on the
    base at 300 days (every admitted envelope, rendered fact and frame held at once, §9).
  - M-CA13b was run as the base's own server and CLI source with this branch's test (`ca13-base.sh`): its welcome
    came 5.3 s after the join, over the 2 s bound; the test failed at the next step, the base printing no
    backlog line, so the welcome assertion itself did not get to fire. Its measurement is the evidence.
  - **Finding F-C5-1: M-CA13 is no longer caught by the tick bound, and never was by the tick statistic.**
    Folding the history inside the world thread's `Join` command blocks the thread for ~3.4 s, but the tick
    histogram times only sweeps (`Command::Sweep`), and sweeps are `try_send`-skipped while the thread is
    blocked, so no tick records the stall (longest tick 8 ms). CA-13's new welcome clause catches it (3.5 s).
    The claim "M-CA13 → the p99 tick bound fails" (step-12 CA-13) does not hold as measured; the welcome
    clause is what pins I-CA13-4 now. Reported to the coordinator; no frozen text changed.
  - `cargo test -p mineworld-cli --test perceived` (non-ignored): F-6 through the binary PASS — "stopped in 6 ms
    with 768 of 11 562 backfilled facts sent", the rename away and back succeeded (meaningful on Windows only:
    elsewhere a rename succeeds with handles open; the server-level F-6 and M-h own the order).
  - `cargo clippy -p mineworld-server -p mineworld-cli --all-targets -- -D warnings`, `cargo fmt`: clean.
  - CA-13 local runs: 5 (100, 200, 300 on the head; base; M-CA13) against §11's budget of 4: the 200-day run
    was asked for by the coordinator's dispatch.
- [x] Review.
  - A zero peak (200 days) is recorded as INCONCLUSIVE for that clause, not PASS; 100 and 300 days saw live facts
    queued during the backfill (4 and 2).
  - The RSS sampler reads `ps`; on Windows it prints "not measured here" (recorded, not asserted, §9).
  - Remote: the nightly stability jobs on all three platforms are not run by this PR's CI; recorded as not run.

**D-7. `docs/MODULE_SPEC.md` gains one clause** (outside §15's path list): the operator-visible shutdown output
it documents now has the `[world] perceived backlog peak N of B` line that §6.1 asks CA-13 to read.

### 17.4 Not run

- Linux and Windows locally; the nightly stability jobs (CA-13 on CI) — remote, after merge or by dispatch.
- The Godot 2D/3D clients' own tests (no wire change; CI selects them by impact).
- The full workspace suite (R-LOAD-1; CI on the exact head is the gate).
- M-CA13b as an in-branch mutant with the welcome assertion firing (the base run measures it instead).
- Peak RSS on Windows.

### 17.5 Remote CI on 1c62ea840 (PR #742, run 47721847846) — STOPPED, returned to the coordinator

- 48 pass, 11 skipped, 1 job failed: `test-windows (8/8)`, one test —
  `backfill::a_client_that_reads_nothing_is_released_lagged_within_the_stall_bound` (F-5):
  "released 12.04 s after the join; the bound is 10 s + 1 s". On macOS CI it passed at 10.1 s; every other
  backfill test passed on Windows (F-6 streaming 0.67 s, near-head 0.53 s, F-1, F-2, F-2b, F-2d, F-3, F-4, F-8);
  F-6 through the binary passed on Linux and macOS.
- Reading: the deadline is per send (Q2b), so the release is S after the start of the first send that never
  completes. F-5 assumes that send is the **first** frame's, which holds where a small `SO_SNDBUF`/`SO_RCVBUF`
  stops the first 512 KiB frame at once (macOS, local and CI). On Windows the release came ~2 s later, i.e. some
  of the backfill was still accepted by the loopback socket for ~2 s before a send stalled — Winsock
  buffering of a small-buffer socket that this session cannot verify without a Windows machine.
- Not done: widening the 1 s margin (forbidden: a test that only passes by widening a bound), or a speculative
  Windows-only test change. Options for the coordinator: (a) make the first frame unabsorbable on Windows (larger
  first-frame payloads; costs render time before the first send, which also counts against "S + 1 s of the
  welcome"); (b) state F-5's bound per stalled send, observed through a server-side hook, which would need a
  test seam in the server; (c) a Windows run with diagnostics (bytes accepted per send) before choosing.

### 17.6 F-5 measured per stalled send (coordinator decision, 2026-12-07: (c), then (b))

- **(c) Diagnostics.** Scratch branch `scratch/ca13-f5-diag` (5937ea885, never merged), run 47761400575:
  `send_bounded` logged each send's start, size and outcome. macOS and Linux: the first 598 984-byte frame
  stalled at once (release 10.03 s after the join). **Windows: the first frame was taken in 1 ms, the second
  (599 084 bytes) in 1 435 ms, the third began 1.46 s after the join and stalled; release 10.02 s after it
  began, 11.48 s after the join.** So Windows' loopback took ~1.2 MB over ~1.4 s before a send stalled, and
  the server released exactly S after the stalled send began. Confirms §17.5's reading.
- **(b) Fix, test side only, no production surface.** `server/src/test_hooks.rs` (compiled only with the new
  `test-hooks` feature; `server/Cargo.toml` enables it solely through a dev-dependency on the crate itself, so
  `cargo tree -p mineworld-cli -e features -i mineworld-server` shows no `test-hooks`) records the instant each
  stalled backfill send began; `send_bounded` calls it under `#[cfg(feature = "test-hooks")]`. F-5 asserts
  exactly one stalled send, `release − stall_start ∈ [S, S + 1 s]` (the frozen Q2b quantity), and, stated not
  tuned, `join → release ≤ S + 1 s + (stall_start − join)`.
  - Local: "the stalled send began 5 ms after the join; released 10023 ms after it began". `cargo test -p
    mineworld-server` all PASS; clippy clean.
  - M-CA13e (no stall deadline) still killed: "one stalled send, not 0; released 20.0 s after the join".
  - Paths outside §15's list (bounded): `server/Cargo.toml` (the feature and the self dev-dependency),
    `server/src/test_hooks.rs`, `server/src/lib.rs` (the `#[cfg]` module).
- **F-C5-1** filed as issue #747.

### 17.7 F-5 pins the release reason and the held seat (coordinator's surviving mutant, 2026-12-07)

- Finding: the coordinator's mutant on c3b14fbfd — the stall arm of `send_bounded` returning `Ending::Gone`
  instead of `Ending::Lagged` — passed every server test. F-5's doc said "released `lagged` — its seat held" but
  asserted neither distinctly: `Gone` also holds the seat (`leave(Dropped)`), so the `seat_occupied` check alone
  could not tell them apart, and nothing read the closing.
- Fix (test only): after the release, the stalled client reads again — inside the server's bounded epilogue —
  and must see its welcome, the frames already sent, then `refused { code: lagged, detail: "the backfill stalled" }`
  and `closing { reason: lagged }`. A plain join to the seat is refused `seat_occupied`, and a join with the
  welcome's `resume` is welcomed `took_over: held` (§5.5: the client rejoins with its resume and loses nothing).
- Mutants (each run alone, reverted): stall → `Ending::Gone`: FAILED (the socket ends
  `ResetWithoutClosingHandshake`, no refusal); `host.lagged(seated)` → `host.leave(seated, Departure::Left)` (no
  hold): FAILED (the plain join is welcomed). M-CA13e still FAILED (§17.6). Backfill binary 10/10 PASS; clippy clean.
- No red-team finding had reached the PR when this was committed.

### 17.8 Red team on c3b14fbfd: PASS-WITH-NITS (`_reviews/742-20261207.md`), N1 and N2 folded in

- 219dc8f27 (§17.7) was already pushed when the review arrived, so N1/N2 are one follow-up commit (no force-push).
- **N2.** `test_hooks` records `(WorldInstanceId, Instant)`; `backfill_stalls(instance)` returns one world's stalls.
  The hook moved from `send_bounded` to its call site in `stream`, which knows the world (`seated.world().instance`),
  and records only a backfill send that ended `lagged` (only a stall does). F-5 reads its host's instance from
  `/status`. Mutants: stall → `Gone`: FAILED ("one stalled send, not 0"); M-CA13e: FAILED (released 20.0 s).
- **N1.** `scripts/check_test_hooks.py` (in `fast`, with `--self-test`): `cargo tree --locked -p mineworld-cli
  -e features,normal -i mineworld-server` must name `mineworld-server` and not `feature "test-hooks"`. Local: PASS;
  self-test 4 cases PASS. No `compile_error!` (it would break `cargo test --release`).
- Local: `cargo test -p mineworld-server` all PASS; clippy (server, cli, all targets) clean; fmt clean.
