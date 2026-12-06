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
| `SeatRunner._serve` (handback, §5.8) | keeps the resume secret, counts `unconfirmed_leaves`; the rejoin after `handback_s` passes the secret (§5.10's read at join), re-takes the held seat (`took_over: "held"`) and serves it — the handback period has passed, so it does **not** leave again (a second `leave` would only start a second handback; this replaces "re-take and leave again" proposed in the #708 report) |
| `SeatRunner._hosted_here` (F-P6-3's guard) | a later fallback on the re-taken seat may hand back again: the guard reads `took_over: "hosted"` or a `"held"` welcome after an earlier `"hosted"` one in this runner's life (otherwise one unconfirmed leave would end handbacks for the rest of the run). A process restarted inside the hold knows no earlier welcome and stands, as before (AP6-9) |
| `SeatRunner._leave_on_stop` (shutdown, §5.16) | keeps the resume secret and counts `unconfirmed_leaves`; the next start re-takes the held seat inside the hold, as after a kill (F-P6-4) |
| `mineworld_agent` `Handle.stop(give_back=True)` and the `leave` tool | keeps the handle's state file (its resume secret and cursor), so the agent's next `join` re-takes the held seat; the `leave` tool's result gains `confirmed: false`, and its description says what that means |

## 4. Invariants

- **I-UL-1** A failed `leave` is never silent: every caller either reports it (`LeaveResult.confirmed`) or counts
  it (`unconfirmed_leaves`, written with the runner's counters).
- **I-UL-2** No client deletes the resume secret of a seat it may still hold: only a `"confirmed"` or
  `"already_ended"` leave deletes it.
- **I-UL-3** The wire protocol, the server and its hold are unchanged: nothing here sends a new frame or relies on
  a new server behaviour; the re-take is §4.2's existing `resume`.
- **I-UL-4** A world with no LM seat, and the confirmed path, are unchanged: a confirmed handback deletes the
  secret and rejoins as before.

## 5. Acceptance

- **AC-UL-1** (`cognition/lm-controller/tests/test_controller_unconfirmed_leave.py`, real server, `--hold 30`,
  `handback_s` 10, `seat_retry_s` 60, the SDK's `leave` made unconfirmed): after the handback the runner has
  re-taken the seat (the resume secret written again, a welcome `took_over: "held"`) within `handback_s` plus 5 s —
  never after `seat_retry_s`; `unconfirmed_leaves` is 1 in the runner's counters.
- **AC-UL-2** The same test with the leave confirmed: the secret is deleted at the handback and the rejoin is as
  before (within `handback_s` plus 5 s), `unconfirmed_leaves` 0.
- **AC-UL-3** SDK (`sdk/python/tests`): `leave()` is `"confirmed"` against a server that answers `closing`,
  `"unconfirmed"` when the answer does not come or the socket fails, `"already_ended"` on an ended seat.
- **AC-UL-4** Agent (`clients/agent/tests`): an unconfirmed `leave` keeps the state file and answers
  `confirmed: false`; a confirmed one deletes it and answers `confirmed: true`.
- Mutations: the runner deleting the secret regardless → AC-UL-1 fails; `leave()` reporting `"confirmed"` always →
  AC-UL-3 and AC-UL-4 fail.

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
