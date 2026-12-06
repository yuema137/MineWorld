# CA-13: a joining client is welcomed at once, and its `perceived` backfill is streamed

## Status and authority

**DRAFT. Not frozen.** No implementation may start from this document until the operator approves a
`DESIGN FROZEN` header. Two of its points change frozen networking semantics (`server/PROTOCOL.md` §5.5,
§5.8, §5.6) and one adds an acceptance criterion to step-12's CA-13. Both are operator decisions (§9).

```text
Requested by:  primary coordinator, 2026-12-06, after the CA-13 investigation (lane report of the same day)
Base:          origin/main e840a4fa9
Branch:        docs/pr-ca13-streamed-backfill @ /Users/yuema137/mineworld-worktrees/docs-ca13 (one session)
Owning plan:   .structured-coding/plans/mvp0/step-12-server.md (S11-C: §5.8, CA-13, R-SC2, QS11C-8)
Evidence logs: /Users/yuema137/mineworld-worktrees/inv-ca13-logs/ (ca13.log, ca13d.sh, make-*.log, win-1202.log)
```

## 1. Outcome

A client that joins a hosted world receives `welcome` and `clock` within a fixed bound, whatever the length
of the world's history. Its `perceived` backfill then arrives as a stream of frames. Today it arrives only
after the server has read and rendered the whole backfill in memory. The frames, their order and their
content stay exactly what they are today. The world thread is unaffected, as it is today.

This removes the cause of the intermittent nightly failure of CA-13
(`perceived::a_resume_of_a_long_save_does_not_stall_the_world` panicking with
`tools/cli/tests/support/mod.rs:699: a frame arrives: Elapsed(())`). It failed on 11-23 macOS, on
11-28/11-30/12-02 Windows (run 46837570854) and on 11-29 on all three platforms. Until this PR lands, CA-13 stays a
known intermittent red on slow runners, and this is its cause.

## 2. Problem and the truth established

### 2.1 Mechanism (audited at e840a4fa9)

| Seam | What it does today |
| --- | --- |
| `server/src/session/join.rs::join` | After the seat is granted (`host.join_perceiving`), `read_backfill(..).await` runs **before** the welcome. An `Err` leaves the seat and answers `cursor_unavailable` ("nothing is granted"). |
| `server/src/protocol/fact.rs::read_backfill` | One `spawn_blocking` task calls `PerceivedHistory::perceived(observer, since, through)`, which returns a `Vec<EventEnvelope>` of **every** admitted fact. `backfill_frames` renders them all and cuts them into `Vec<ServerFrame>` of at most 256 events. |
| `tools/cli/src/history.rs::SavedHistory::perceived` | Streams the save from genesis (`with_saved_facts`, one sealed block at a time, `ARC-89`) through presence's audience rule (`perceived_by`), then collects it into the `Vec`. The audience rule needs whereabouts from the first fact, so the fold always starts at genesis, even for a recent `since`. |
| `server/src/session.rs::greet` | Sends `welcome`, `clock`, then every backfill frame; `stream` (live `perceived`, observations, deltas) starts after that. |
| `server/src/runtime/delivery.rs::learn_one` | From the join on, live facts this observer admits go to `perceiving.pending`. Past `perceived_backlog` (4 096, `host/config.rs`), the connection is `lagged`. |
| `tools/cli/tests/support/mod.rs` | `Client::frame()` waits at most `PATIENCE` = 20 s for each frame. |

So a joining client receives **nothing**, not even the welcome, for the whole duration of the backfill read.
That duration is linear in the length of the save. The world thread does not wait: the read runs on a
blocking task, and CA-13's tick bound holds. Only the joining connection stalls.

### 2.2 What CA-13 promises and what fails

CA-13 (step-12 §17, line ≈2874) promises three things:
- the backfill completes without `lagged`;
- the world thread's p99 tick is at or under 50 ms (CP-B4 as ruled on D-SB12);
- the backfill wall time and fact count are recorded.

M-CA13 moves the history read onto the world thread, which must break the tick bound. CA-13 sets **no
bound on when the first frame arrives**. The failing assertion is the harness's per-frame `PATIENCE`, and it
trips on the first frame. Raising `PATIENCE` would hide a latency that grows without bound with the age of
the world, which is risk R-SC2 materialising. It is not done.

### 2.3 Measurements

macOS (Apple Silicon), local, with an idle heavy-job slot. Saves were made with `mineworld run
worlds/market-town --headless --seed 7 --days D --save`. CA-13 was run on each save with
`MINEWORLD_CA13_SAVE`, `--ignored --nocapture`.

| Save | Facts in save | Save size | Made in | Facts backfilled | Backfill (release) | Backfill (test profile) | World tick p99 (cpu / wall) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 100 days | 355 353 | 35 MB | 57.5 s | 114 249 | 1.7 s | 1.9 s | 1.4 / 1.5 ms |
| 200 days | 709 472 | 54 MB | 116.3 s | 228 022 | 3.3 s | — | 2.9 / 3.0 ms |
| 300 days | 1 065 035 | 74 MB | 176.9 s | 342 932 | 5.0 s | 5.9 s | 1.6 / 1.7 ms |

- "Backfill" is CA-13's own figure: the time from sending `join` to the first `observation`. It covers the
  read, rendering, and sending every frame.
- Scaling is linear: about 4.7 µs per fact in the save, or about 15 µs per backfilled fact. About a third of
  all facts are admitted for the wanderer.
- The world thread is unaffected: tick p99 stays at or under 3 ms during the backfill.
- The test profile is what the nightly runs (`cargo test`, "optimized + debuginfo"). The 200-day test-profile
  run was not made.
- S11-C recorded 374 857 facts in the save and 156 622 backfilled in 3.5 s (step-12 line ≈3464). Today's
  300-day save holds 2.8× as many facts, so the margin that S11-C observed is gone.

CI, nightly 46837570854 (12-02, same save recipe). The nightly does not pass `--nocapture`, so no `CA-13:`
line is printed; the figures are whole-test durations.

| Runner | CA-13 test duration | Result |
| --- | ---: | --- |
| Linux | 28.1 s | pass |
| macOS | 47.1 s | pass (local whole test: 15.6 s, so this runner is ≈3× slower) |
| Windows | 35.2 s, then `a frame arrives: Elapsed(())` | fail: ≥ 20 s without the first frame |

The Windows runner therefore took at least 20 s where this machine takes 5.9 s, about 3.4× or more. This
document uses **4×** as the planning factor for the slowest CI runner. The 12-03, 12-04 and 12-05 nightlies
skipped every stability job (gate), so CA-13 has not run on CI since 12-02. Nightly 47687140210 (12-06)
reruns it; the CI lane reports that result.

## 3. Design

### 3.1 What happens before the welcome

Only work bounded independently of the history's length:

1. The checks that exist today, unchanged:
   - the join checks of §4.1;
   - `perceived_start` on the world thread: a cursor newer than the head, a history-less world asked for an
     older cursor, and `since == head` are decided there, cheaply, and answered as today.
2. **Open the history** on a blocking task. For `SavedHistory` that means opening the save and decoding its
   first fact. A history that cannot be opened or read is answered `cursor_unavailable`, with the seat
   left and nothing granted, exactly as today.

**Deviation from the coordinator's sketch ("first chunk before the welcome"), with the reason.** The fold
starts at genesis whatever `since` is (§2.1). The first chunk of a resume whose cursor is near the head
therefore costs nearly the whole fold, about 5 s at 300 days here and over 20 s on the Windows runner.
Reading it before the welcome would leave every resume, which is the common reconnect case, exactly as slow
as today. Opening the history and decoding one fact proves that it is readable now, which is the purpose
the pre-welcome read serves. Everything else moves after the welcome. The cost is that more read failures
happen after the welcome, and §4 (a) defines them.

### 3.2 What happens after the welcome

`greet` sends `welcome` and `clock` as today. The backfill is then produced by a reader on a blocking
task and handed over through a **bounded channel**:

- The reader folds the history and renders each admitted fact with `wire_fact`. Facts whose rendering fails
  are skipped and logged, as today.
- It cuts the rendered facts into frames of at most 256 events, in ascending `EventId`, with the rules
  `backfill_frames` uses today:
  - a frame's `through` is its last event's id;
  - the last frame's `through` is the head;
  - one empty frame with `through = head` is sent when no fact is owed.
- The reader must not know where the end is before it reaches it. It therefore holds back one frame until it
  knows whether that frame is the last. The frames on the wire are therefore **byte-identical** to today's,
  because the chunking runs over rendered facts exactly as today.
- The session task sends each frame as it arrives, then enters `stream` exactly as today.
- Channel capacity: **4 frames** (≤ 1 024 events). The reader blocks when the channel is full, so it never
  runs ahead of the socket by more than that.
- If the connection goes, the receiver is dropped. The reader's next send fails, and the reader stops and
  closes its read handle. Nothing is left running.

`PerceivedHistory` changes from returning a `Vec` to pushing into a sink. The shape below is a sketch; the
frozen design fixes the signature:

```rust
fn perceived(
    &self,
    observer: EntityId,
    since: Option<EventId>,
    through: EventId,
    each: &mut dyn FnMut(EventEnvelope) -> ControlFlow<()>,
) -> Result<(), HistoryUnavailable>;
```

`SavedHistory` already streams, so its change is to stop collecting. `server/tests/facts.rs`'s test history
changes the same way. This is a Rust seam between `mineworld-server` and its composition root (`tools/cli`),
not a wire contract. It is listed in §6 so that the freeze approves it explicitly.

### 3.3 What does not change

- The live delivery, the `pending` queue and its 4 096 bound (§4 (b)).
- The rule that observation frames wait while perceived facts are pending.
- The head noted at the join, `resume`, seat holds, and the world thread.

## 4. The two contract points

### (a) A history read that fails after the welcome

The welcome has been sent, so `cursor_unavailable`'s promise ("nothing is granted; the connection stays")
can no longer be kept. A defined close is needed.

**Recommended:** reuse `lagged` unchanged on the wire. The server sends
`refused { code: "lagged", detail: "the history could not be read: <cause>" }`, then
`closing { reason: "lagged" }`, and releases the connection exactly as a lagged connection is released today
(`Delivery::lag`: the subscription departs `Departure::Dropped`, so the seat is held and `resume` stays valid).

Why `lagged`:
- Its defined client action is exactly right: rejoin with `resume` and the last `perceived` cursor processed.
  Nothing is lost, because every frame sent so far was in order and its `through` is a valid cursor.
- Every client that handles `lagged` handles this correctly with no change.
- No new refusal code and no new `closing.reason` is added.

`detail` is developer-only (§5.6), so it is the honest place to say that the cause was the read, not the
reader. A rejoin re-reads; a history that stays unreadable is then answered `cursor_unavailable` before
anything is granted (§3.1 step 2), so a client does not loop silently.

Rejected alternatives:
- A new `closing.reason` such as `history_unavailable`: it is more precise, but it is a new wire value every
  client must learn, with the same client action.
- `refused cursor_unavailable` after the welcome: it contradicts that code's "nothing is granted".

**Exact wording delta, `server/PROTOCOL.md`:**

§5.5, the `lagged` row. Current:

> | `lagged` | From S11-C: this connection's `perceived` stream fell further behind than the server holds for it. Followed by `closing { reason: "lagged" }`; the client rejoins with its `resume` and its last `perceived` cursor, and loses nothing. |

Proposed:

> | `lagged` | From S11-C: this connection's `perceived` stream fell further behind than the server holds for it, or — from CA-13's streamed backfill — its backfill could not be read to the end after the welcome (`detail` says which). Followed by `closing { reason: "lagged" }`; the client rejoins with its `resume` and its last `perceived` cursor, and loses nothing. |

§5.5, the `cursor_unavailable` row: replace "or one whose history could not be read just now" with "or one
whose history could not be opened just now (a history that fails later, after the welcome, is `lagged`)".

§5.8, the bullet **The head.** Current last sentence:

> If `since` is `null` or older than the head, the server first sends the **backfill** — the facts in `(since, head]` this observer learned, in frames of at most 256 events, the last with `through` equal to the head — and only then the live stream and the observation stream.

Proposed:

> If `since` is `null` or older than the head, the server first sends the **backfill** — the facts in `(since, head]` this observer learned, in frames of at most 256 events, the last with `through` equal to the head — and only then the live stream and the observation stream. The backfill follows the `welcome` and the `clock` and is sent as it is read: a client is welcomed without waiting for its history. A history that cannot be opened is answered `cursor_unavailable` before anything is granted; one that fails part-way is ended with `refused { code: "lagged" }` and `closing { reason: "lagged" }`, after frames whose `through` is a valid cursor (§5.5).

§5.6's `closing` table: in the `lagged` row's meaning, add "or its backfill could not be read to the end".

### (b) Live facts that arrive while the backfill streams

Pending live facts already accumulate from the join on, and that is unchanged. **Today** the overflow
window is the whole read plus sending. **After this PR** it is the same read, overlapped with sending, so the
window does not grow; it shrinks by the time the read and the send overlap. The question is whether the
4 096-fact bound can overflow during that window on a slow disk.

Rate arithmetic for market-town:
- 1 065 035 facts / 300 days ≈ 3 550 facts per world day, for all observers together.
- At the hosted `time_scale: 12` (`worlds/market-town/world.yaml`), one world day takes 2 wall hours,
  about 0.5 facts per wall second.
- Filling 4 096 pending facts therefore takes more than 2 wall hours.
- At 300 days the slowest CI backfill is ≈ 25 s.
- A large rescale (`POST /admin/clock`) raises the rate in proportion. Fast-forward is solo-only (409
  `fast_forward_solo_only`), and a solo advance refuses joins (`advance_in_progress`).

**Recommended: keep the 4 096 rule as it is, and prove it by measurement.** Do not suspend it until the
backfill drains. The reasons:
- Suspending it removes the only bound on a connection's memory, exactly while the read is slowest.
- It turns a lossless, defined `lagged` close into unbounded growth.
- That contradicts §5.8 "the world does not wait for a client", whose cost was deliberately chosen as a
  reconnect.

The proof becomes part of CA-13 (§5):
- record the connection's peak pending depth during the backfill. `Delivery::stream_depth` already reads it
  (pr-nightlife N2-I13), so the server's shutdown line reports it;
- assert that the peak stays at or under half the bound (2 048), the "half" mark that `stream_depth` already
  defines.

If an operator-chosen world runs fast enough that this ever fails, the answer is still `lagged` and a
lossless reconnect, not a gap.

## 5. Acceptance

**CA-13, amended.** The added clause is **in bold**:

> A 300-day market-town save, hosted with --town; a client joins with perceived {since: null}: **the
> `welcome` and the `clock` arrive within 2 s of the `join`, whatever the history's length, and no two
> consecutive frames of the backfill are more than 2 s apart;** the backfill completes without lagged, **the
> connection's pending live facts never exceed half of `perceived_backlog` while it runs;** and the world
> thread's p99 tick in the shutdown line is ≤ 50 ms. Backfill wall time, fact count, **time to welcome, the
> longest gap between backfill frames and the peak pending depth** recorded.

Why N = 2 s:
- After this PR, the work before the welcome is the join checks, one world-thread command (tick p99
  ≤ 3 ms measured), and opening the save to decode one fact. None of it depends on history length, and it
  takes milliseconds here.
- At the 4× slowest-runner factor (§2.3), with a cold disk cache, it stays well inside 2 s.
- The longest gap between frames, for `since: null`, is the fold between two groups of 256 admitted facts:
  ≈ 256 × 15 µs ≈ 4 ms here, ≈ 16 ms at 4×.
- 2 s is also the smallest round bound that the **current** code misses at every save length CA-13 uses:
  1.9 s at only 100 days here (≥ 7 s at 4×), and 5.9 s at 300 days. The mutation therefore fails decisively
  on every platform, not marginally.
- `PATIENCE` stays 20 s and is not the assertion. The new clause asserts the bound directly, with its own
  message.

**M-CA13b:** read the whole backfill before the welcome, as today. The welcome clause fails at 300 days on
every platform.

**M-CA13c:** an unbounded channel, or collecting the read into a `Vec` before sending. The
frame-gap clause holds, but the welcome clause fails. The memory check of §7 is reviewed by reading the
code, not by a test.

Unchanged and re-run: M-CA13 (history read on the world thread fails the tick bound).

New server-level tests (`server/tests/facts.rs`, with the in-test history), integration-level and
deterministic:
- **F-1:** for a fixed history and several `since` values, the frames are byte-equal to the frames
  `backfill_frames` produced on the base. A golden is captured on the base before the change.
- **F-2:** a history that fails after k facts gives `refused lagged` + `closing lagged`, after frames whose
  last `through` is a valid cursor. A rejoin with `resume` and that cursor receives exactly the remaining
  facts.
- **F-3:** a history that cannot be opened is still `cursor_unavailable`, with nothing granted.
- **F-4:** a client that disconnects mid-backfill stops the reader. The read handle is closed and the seat
  is held as for any dropped socket.

## 6. Invariants

- **I-CA13-1:** the order and content of `perceived` frames are unchanged, byte for byte. This covers
  chunking, `through` values, the empty end frame, and skipped unrenderable facts (F-1).
- **I-CA13-2:** `cursor_unavailable` before any grant is unchanged for invalid cursors (newer than the head;
  older than a history-less world serves) and for histories that cannot be opened (F-3).
- **I-CA13-3:** replay and resume cursors are unchanged. Every `through` sent is a valid cursor, and a
  rejoin from any of them receives exactly the later facts (F-2; CA-12 and the existing resume tests in `tools/cli/tests/perceived.rs`).
- **I-CA13-4:** the world thread never reads history. Its p99 tick is unchanged (CA-13, M-CA13).
- **I-CA13-5:** §5.8's order rule is unchanged: every backfill frame precedes the live stream and any
  observation or delta.
- **I-CA13-6:** the wire is unchanged except for the meaning delta in §4 (a). There are no new frame kinds,
  fields, refusal codes or closing reasons.
- **Seam change approved at freeze:** `PerceivedHistory::perceived` pushes to a sink instead of returning a
  `Vec` (§3.2).

## 7. Memory bound

- **Today:** a joining connection holds every admitted envelope, then every rendered fact, then every frame
  of its backfill at once. That is O(admitted facts), 342 932 facts at 300 days, per concurrent joiner. Peak
  RSS was not measured in this investigation.
- **After:** at most the channel (4 frames × 256 events), the frame being filled (≤ 256), and the one frame
  held back. That is ≤ 1 536 rendered facts per joining connection, plus the audience fold's own state,
  which is O(world), not O(history). The save is read one sealed block at a time, as today (`ARC-89`).
- CA-13 records the server's peak RSS during the backfill on the base and on the head. It is recorded, not
  asserted, because RSS is platform-noisy.

## 8. Alternatives rejected

- **Snapshot-seeded fold (QS11C-8).** It speeds up the read by a constant factor at best: the facts after
  the snapshot are still folded, and a `since: null` backfill still renders every admitted fact. The
  welcome would still wait for the read, so the latency still grows with the age of the world. It remains a
  valid later optimisation for the fold before a near-head cursor (§9 Q4), and it is complementary, not a
  substitute.
- **Bounded backfill with client paging** (the server sends at most M facts and the client asks for the
  next page). It changes the wire: a new request, or a new meaning of `since` plus an end marker. Every
  client (2D, 3D, MCP adapter, cognition) would have to implement it. It buys nothing that server-side
  streaming over the existing reliable stream does not, because §5.8 is already a cursor-resumable stream.
- **Raising `PATIENCE`.** It hides an unbounded latency and is not done (§2.2).
- **Sending the whole backfill before the welcome but faster** (a parallel render). It is a constant factor
  again, and the latency is still linear in the history.

## 9. Open questions for the operator

1. **Q1, point (a):** after the welcome, end a history that fails to read with `refused lagged` +
   `closing lagged` (recommended, no new wire value), or add a distinct `closing.reason`
   `history_unavailable`?
2. **Q2, point (b):** keep the 4 096-fact `perceived_backlog` rule active during the streamed backfill and
   prove it with the CA-13 peak-depth clause (recommended), or suspend the rule until the backfill drains?
3. **Q3, CA-13:** add the criterion "welcome and clock within 2 s of the join, whatever the history's length;
   no backfill frame gap over 2 s; peak pending ≤ half the bound" (recommended, N = 2 s from §5)?
4. **Q4, out of scope here, recorded so it is not lost:** a resume whose cursor is near the head still waits
   the whole fold, ≈ 5 s here and ≈ 20 s or more at 4× for 300 days, between `clock` and its first
   `perceived` frame. CA-13 joins with `since: null` and does not exercise this. Address it later with:
   - the snapshot-seeded fold (QS11C-8, no wire change); or
   - empty `perceived` progress frames whose `through` advances during the fold. That is a §5.8 wording
     change, because today an empty frame is sent only at the end.

   Recommended: QS11C-8, measured first, as a follow-up PR.
5. **Q5:** approve the `PerceivedHistory` seam change (`Vec` → sink, §3.2)? It is internal to the server
   crate and its composition root, but it is a public Rust trait of `mineworld-server`.

## 10. Commit plan (for the frozen design; not authorised yet)

Each commit tracks implementation, deterministic validation and LLM logic review as separate items.

**C1:** `server`: stream the backfill after the welcome. `PerceivedHistory` becomes a sink, the history is
opened before the welcome, there is a bounded channel, the §4 (a) close, and F-1..F-4. Also the
`PROTOCOL.md` wording of §4 (a) and the §17 ledger row for CA-13.
- Validation: `cargo test -p mineworld-server`; `-p mineworld-cli --test perceived` (non-ignored).
- Mutations M-CA13b and M-CA13c, applied and reverted.

**C2:** `tools/cli/tests/perceived.rs`: the CA-13 clauses of §5 (time to welcome, longest frame gap, peak
pending from the shutdown line, RSS recorded), plus the server's shutdown-line field for the peak pending
depth.
- Validation: CA-13 on 100- and 300-day saves, once each, through `cast-slots/with-slot.sh`.
- Mutation: M-CA13 and M-CA13b on 300 days.
- Remote: the nightly stability jobs on all three platforms, recorded separately.

Validation budget: CA-13 at most 4 local runs; save creation ≈ 3 min each at 300 days, saves deleted
afterwards.

## 11. What was not run for this draft

- Windows and Linux locally.
- M-CA13 and any mutation.
- The 200-day save in the test profile.
- Peak RSS.
- Any implementation.
- Nightly 47687140210, which the CI lane reports.
