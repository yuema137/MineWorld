# PR P6 follow-up — an unconfirmed `leave` is never silent, and its seat is re-taken on time

## DRAFT — 2026-12-06 (authored by the implementer; reviewed by the red team with the code)

```text
Scope authority:        the coordinator's instruction of 2026-12-06 (fix steps 1 and 2 of the defect found by the
                        #708 probe; step 3 recorded as a follow-up; design note first; one PR)
Binding parents:        pr-s10-p6-lm-controller.md (DESIGN FROZEN 2026-10-14) §5.8 (handback), §5.10 (resume-secret
                        persistence), §5.16 (shutdown leave); pr-s10-p3-python-sdk.md (the SDK's `ResumingSeat`)
Implementation base:    origin/main @ c6a1cd3e
Branch / worktree:      fix/unconfirmed-leave, /Users/yuema137/mineworld-worktrees/fix-unconfirmed-leave
Issue:                  #709 (the probe evidence)
Lifecycle:              DRAFT. Implemented in the same branch on the coordinator's instruction; the SDK return-value
                        change is logged by the coordinator for the operator's milestone review (additive; it repairs
                        a silent failure)
```

**Effort:** `mvp0` · **Parent PR:** [`pr-s10-p6-lm-controller.md`](pr-s10-p6-lm-controller.md)

## 1. Outcome

When a seat's give-back (`leave`) is not confirmed by the server's `closing`, the client knows it, says so, and
keeps the resume secret of a seat it may still hold. The LM seat runner then re-takes its own held seat at the end
of the handback period instead of being refused `seat_occupied` and sleeping `seat_retry_s`.

## 2. The defect (evidence: #709, the probe kept as `test_controller_unconfirmed_leave.py`)

- `ResumingSeat._stop` (`sdk/python/src/mineworld_sdk/resuming.py`) calls `SeatSession.leave()` and swallows
  `MineWorldError` and `TRANSPORT_FAILURES` (which include `TimeoutError`: no `closing` within `LEAVE_PATIENCE`),
  then closes the socket. The server, never having read `leave`, **holds** the seat for `hold_seconds`
  (`PROTOCOL.md` §4.2; default 30). `ResumingSeat.leave()` returns `None` either way.
- `SeatRunner._serve` (`controller/seat.py`) then deletes the resume secret and waits `handback_s` (10). Its rejoin
  without a secret is refused `seat_occupied` (the seat is held), which is in `SEAT_CHANGED`: the runner deletes
  the secret again and sleeps `seat_retry_s` (60).
- Measured against a real server with `--hold 30`: a confirmed handback rejoins at 10 s; an unconfirmed one first
  rejoins at **70.3 s**. For 30 s nobody drives the person (held, so the in-server controller does not run), then
  30 s of idle hosting. Nothing is logged.

## 3. The two changes

**Change 1 — the SDK says whether the give-back was confirmed.** `ResumingSeat.leave()` returns a `LeaveOutcome`:

```text
"confirmed"      the server answered `closing` to this connection's `leave`: the seat is the world's again
"unconfirmed"    a live connection's `leave` got no `closing` (a refused frame, a transport failure, no answer
                 within LEAVE_PATIENCE), or there was no live connection to say it on: the server may hold the seat
                 for `hold_seconds`, and the welcome's `resume` can still re-take it
"already_ended"  the seat had ended before (lost, left, detached): there was nothing to give back
```

`ResumingSeat.__aexit__` (the context manager) keeps its best-effort `leave` and cannot return a value; its
docstring says so and points to `leave()` for callers that must know. `detach()` is unchanged.

**Change 2 — every caller acts on `"unconfirmed"`.**

| Caller | What it does with an unconfirmed `leave` |
| --- | --- |
| `SeatRunner._serve` (handback, §5.8) and `_join_and_serve` (D1, ruled 2026-12-06) | keeps the resume secret and counts `unconfirmed_leaves`. The rejoin after `handback_s` passes the secret (§5.10's read at join); **only when the welcome says `took_over: "held"`** does the runner give the re-taken seat back once more: during the first period the seat was held for the runner, so the person's fallback never drove, and the point of a handback is that it does. A confirmed second `leave` is a real handback: the runner waits `handback_s` again while the fallback drives. **Bound: one retry per handback.** An unconfirmed second `leave` keeps the secret, is counted and said (one stderr line), and the runner re-takes and serves the seat — never a loop. (This replaces "no second leave" of this note's first draft.) **`held` versus `hosted` (#715 review F3):** a re-take welcomed `hosted` means the first `leave` did reach the server and only its `closing` was lost: the handback happened, the stale secret is refused `invalid_resume`, the SDK joins without it, and the runner serves the seat at once with the new secret — a second `leave` would only idle the seat one more period. |
| `SeatRunner._hosted_here` (F-P6-3's guard) | a later fallback on the re-taken seat may hand back again: the guard reads `took_over: "hosted"` or a `"held"` welcome after an earlier `"hosted"` one in this runner's life (otherwise one unconfirmed leave would end handbacks for the rest of the run). A process restarted inside the hold knows no earlier welcome and stands, as before (AP6-9) |
| `SeatRunner._leave_on_stop` (shutdown, §5.16) | keeps the resume secret and counts `unconfirmed_leaves`; the next start re-takes the held seat inside the hold, as after a kill (F-P6-4) |
| `mineworld_agent` `Handle.stop(give_back=True)` — the `leave` tool, the idle release, a join that saw no observation, `Player.close` (#715 review R1) | keeps the handle's state file (its resume secret and cursor), so the agent's next `join` re-takes the held seat; on every path writes one stderr line and counts `Player.unconfirmed_leaves`; the `leave` tool's result also gains `confirmed: false` |

## 4. Invariants

- **I-UL-1** A failed `leave` is never silent: every caller reports it (`LeaveResult.confirmed`, a stderr line) and
  counts it (`unconfirmed_leaves` in the runner's counters, `Player.unconfirmed_leaves` in the agent).
- **I-UL-2** No client deletes the resume secret of a seat it may still hold: only a `"confirmed"` or
  `"already_ended"` leave deletes it.
- **I-UL-3** The wire protocol, the server and its hold are unchanged: nothing here sends a new frame or relies on
  a new server behaviour; the re-take is §4.2's existing `resume`.
- **I-UL-4** A world with no LM seat, and the confirmed path, are unchanged: a confirmed handback deletes the
  secret and rejoins as before.

## 5. Acceptance

- **AC-UL-1** (`cognition/lm-controller/tests/test_controller_unconfirmed_leave.py`, real server, `--hold 30`,
  `handback_s` 10, `seat_retry_s` 60; the SDK's first `leave` unanswered): the person's in-server controller
  **drives** (a request by her, which the runner never sends for a refused consult) within two handback periods plus 5 s,
  and the runner consults again only after it, at least two periods after the handback — never at `seat_retry_s`;
  `unconfirmed_leaves` 1. **Twice unconfirmed:** no loop — the runner consults again about one period after the
  handback, its re-taken seat hands back again (the third, answered, `leave` deletes the secret), `unconfirmed_leaves` 2.
- **AC-UL-1/2 measurement, revised 2026-12-07 (#755).** The test now measures what each criterion is about: the
  runner's own steps, not fixed windows of world time.
  - **Recorded:** when each `leave` is sent, when each of the runner's connections begins to open, and when each
    consult calls the model.
  - **"Drives within two periods plus 5 s"** is now checked as: the fallback has driven by the runner's next consult,
    read from the save at that consult. That next consult comes on a second line from the visitor, said once the
    runner serves the seat again.
  - **"Only after it, at least two periods after"** is now checked as: exactly the mode's leaves before the next
    consult, and each rejoin's open starting one `handback_s` after its leave ended: never sooner, and never later than
    the event loop's measured stalls in between plus a sample and a clock tick per synchronous stretch; more than 1 s
    of stalls there is INCONCLUSIVE, never a wider bound (#756 reviews R1, R2).
  - **Accepted detection limits** (red team, #756 at 34532f41e):
    - An over-wait that does not block the event loop goes unnoticed up to the per-stretch allowance,
      3 × (`SAMPLE_S` + one clock tick). That is about 60 ms on Linux and macOS, and about 107 ms on Windows
      (15.6 ms tick).
    - An over-wait that blocks the loop is counted as stall and forgiven up to the cap (`STALLS_CAP_S`, 1.0 s).
      A handback up to about 1.1 s too long therefore goes undetected, but only when the runner itself blocks the
      loop. More stall than the cap fails as INCONCLUSIVE.
    - The breaker-cooldown wait (`SeatRunner._handback_wait` with an open breaker) is excluded: the test asserts
      `breaker_trips == 0`. #759 tracks a test for that path.
  - **Why:** the windows-2025 shard overran both fixed windows. One run was 25.375 s against 25 s, after a stalled
    connection open; another was 29.17 s against 29 s, because the next consult waits for a world trigger (run
    47830976708).
  - **Mutations still caught:** the second leave never sent, the secret deleted regardless, and a second leave after a
    `hosted` re-take.
- **AC-UL-2** The same test with the leave confirmed: the fallback drives during the period and the runner consults
  again after it, `unconfirmed_leaves` 0. A unit case pins the give-back rule: only `"unconfirmed"` keeps the secret.
- **AC-UL-3** SDK (`sdk/python/tests`): `leave()` is `"confirmed"` against a server that answers `closing`,
  `"unconfirmed"` when the answer does not come or the socket fails, `"already_ended"` on an ended seat.
- **AC-UL-4** Agent (`clients/agent/tests`): an unconfirmed `leave` keeps the state file and answers
  `confirmed: false`; a confirmed one deletes it and answers `confirmed: true`; the idle release, a join that saw no
  observation and `Player.close` each say an unconfirmed leave on stderr, count it and keep the state file.
- Mutations: the runner deleting the secret regardless → AC-UL-1 fails; `leave()` reporting `"confirmed"` always →
  AC-UL-3 and AC-UL-4 fail; the second `leave` never sent → AC-UL-1 fails (the runner consults at about 11 s);
  `already_ended` treated as unconfirmed → the unit case fails; a re-taken seat that can never hand back → the
  twice-unconfirmed case fails.

## 6. Contract impact

- **SDK:** `ResumingSeat.leave()` returns `LeaveOutcome` instead of `None` (additive: a caller that ignored `None`
  still runs). `LeaveOutcome` is exported. Logged by the coordinator for the operator's milestone review.
- **Runner counters:** `Counters` gains `unconfirmed_leaves` (an integer, default 0); a log written before reads
  as 0.
- **Agent MCP:** the `leave` tool's `LeaveResult` gains `confirmed` (boolean, true when the server confirmed).
  Additive.
- **Unchanged:** the wire protocol (`PROTOCOL.md`), the server, `hold_seconds`, the decision-log record kinds.

## 7. Not in this PR — step 3, a possible follow-up

A rejoin refused `seat_occupied` right after the runner's **own** handback could wait the welcome's `hold_seconds`
instead of `seat_retry_s`. With changes 1 and 2 the runner keeps its secret whenever its leave was unconfirmed, so
that path no longer arises from its own give-back; what remains is another client holding the seat, for which
`seat_retry_s` is the documented wait (§5.8). Worth doing only if a refused rejoin after a *confirmed* handback is
ever observed (it would mean the server did not release a seat it confirmed); none has been.

## 8. Evidence ledger

Local, macOS arm64, each run through `cast-slots/with-slot.sh` (CAST_PRIORITY=1); the real-server tests used a debug
`mineworld` built from main 99b8a904 (this PR changes no server code):

```text
ruff check, ruff format --check, pyright (cognition/lm-controller, sdk/python, clients/agent)   PASS
sdk/python/tests -m "not real_server"                                                       PASS 154 passed
clients/agent -m "not real_server"                                                          PASS 321 passed, 1 skipped
clients/agent/tests/test_leave_unconfirmed.py (real server, AC-UL-4), 3 runs               PASS 2 passed each
cognition/lm-controller/tests -m "not real_binary"                                          PASS 865 passed, 3 skipped
cognition/lm-controller/tests/test_controller_unconfirmed_leave.py (AC-UL-1/2), 3 runs     PASS 2 passed each (about 20 s)
cognition/lm-controller/tests/test_controller_server.py (the confirmed handback path)      PASS 5 passed
M-A: the runner deletes the secret regardless -> AC-UL-1 FAILS: "no consult within 15 s of the handback"
M-B: leave() always "confirmed" -> SDK 2 FAILED (AC-UL-3), agent unconfirmed case FAILED (AC-UL-4)
```

Discovered while testing (bounded, fixed here): the agent's unconfirmed case first failed `protocol_violation` — a kept
state file on a world with no save carries no cursor, and `player.join` refused `cursor_unavailable` for any saved
state. It now falls back to the unstreamed join (D-c-19) whenever the saved state has no cursor: there is no position
to lose. A saved cursor is still final, as before. The `leave` tool's new field regenerates
`docs/reference/agent-tools.json` and `agent-tools.md` with the adapter's own commands.

### #715 review (R1, R2, D1 ruled option (b)), 2026-12-06

```text
D1  the re-taken seat is given back once more (one retry per handback); AC-UL-1 now shows the fallback drives
R1  the agent's idle release, join-without-observation and Player.close say and count an unconfirmed leave
R2  unit case for the give-back rule; the twice-unconfirmed case pins a re-taken seat's own handback

test_controller_unconfirmed_leave.py (confirmed, unconfirmed, unconfirmed-twice), 3 runs   PASS 3 passed each
  e.g. unconfirmed: the fallback drove 10.9 s after the handback, the runner consulted again at 20.0 s
clients/agent/tests/test_leave_unconfirmed.py (5 cases incl. the 3 paths), 2 runs          PASS 5 passed each
test_controller_seat.py + test_controller_log.py                                          PASS 36 passed
test_controller_server.py                                                                 PASS 5 passed
M-D1 the second leave never sent -> FAILS: "back before the handback period ended" (back 10.96 s, 2 periods)
M3   _hosted_here "hosted" only  -> FAILS: "the re-taken seat's own handback"
M2   already_ended as unconfirmed -> the unit case FAILS
```

Not done, recorded: the red team's nit "a leave sent whose `closing` is dropped leaves a stale secret; the rejoin gets
`invalid_resume`, retries without it and joins `hosted`" — the SDK's row 7 already does this (`test_row_7_…`); no
runner-level test pins it here.

### #715 re-check (F1, F2, F3 all required), 2026-12-06

```text
F3  the retry leave only when the re-take's welcome is `held`; a `hosted` re-take (the first leave arrived, its
    closing was lost) is served at once with the new secret
F2  in `unconfirmed`, no secret while the fallback drives (the confirmed retry deleted it)
F1  "the fallback drove" requires the request to come before the runner's next consult (it sends nothing for a
    refused consult), so the re-taken seat's own handback no longer satisfies it
new mode `closing-dropped`: the first leave reaches the server, its closing is lost -> one handback period, no
    second leave, no stale secret left after the rejoin, unconfirmed_leaves 1

test_controller_unconfirmed_leave.py (4 modes), 3 runs                       PASS 4 passed each
test_controller_seat.py + test_controller_log.py + test_controller_server.py PASS 41 passed
clients/agent/tests/test_leave_unconfirmed.py                                PASS 5 passed
M-B  the retry's give-back deletes no secret -> FAILS "a secret was left while the fallback drove"
M-F3 the retry regardless of `held`          -> [closing-dropped] FAILS (back two periods after the handback)
M-A  the retry never sent                    -> [unconfirmed] FAILS ("consults_when_it_drove": 2)
```
