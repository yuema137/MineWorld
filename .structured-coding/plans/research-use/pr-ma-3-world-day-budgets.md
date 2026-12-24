# PR MA-3: world-day budgets, and a headless run that waits for its language-model seats

**Review:** red team `_reviews/685-20261206.md`: r1 FREEZE-AFTER-FIXES; H1, H2, M1, M2 and M3 fixed in r2 (§§4.3, 4.4, 4.7,
header, A-3/A-4/A-4b, §9); r2 re-check: MA-3a freezable, MA-3b freezable, no residual blockers.
**Lifecycle:** `DESIGN FROZEN 2026-12-06` (operator approved in the primary session, "三件事都按照你的建议": every question of
§9.1 and §9.2 answered as recommended, including the reversal of QS24-12 under `--cognition`). Scope, invariants and
acceptance are frozen; the execution contract (§10), progress, evidence and bounded discoveries stay writable. MA-3a is
implemented first, in a fresh session; MA-3b follows in its own fresh session.
**Parent:** [`memory-architecture.md`](memory-architecture.md) §8, stage MA-3, first memory step by the operator's ruling of
2026-12-06 (that document's §9.1; PR #680). Gap G-11: headless full-speed runs starve LM seats into the fallback.
**Audit base:** `origin/main @ bcd6db2a0`. Worktree `/Users/yuema137/mineworld-worktrees/plan-ma-3`, branch
`docs/pr-ma-3-world-day-budgets`.
**Binding:** `ARC-27` (headless pacing), `ARC-56` (controller as protocol client), `ARC-57` (budgets on wall time, read
in full with its notes of 2026-10-14 and 2026-11-27), `ARC-58` (cassettes), `ARC-67` (two time domains), `ARC-69`
(pause, scale, host journal), `ARC-72`/`ARC-73` (the consult), `ARC-84` (decision lists), QS24-12 (`run` hosts no
out-of-process model), INV-1, INV-4, INV-13, `MODULE_SPEC.md` §5.

**Plain statement of size.** The world-day budget is a small, cognition-only change. Making a headless run **wait** for
a model is not: it needs a **host-loop change in `mineworld run`** and an **additive transport contract** (lockstep frames
between `run` and a cognition process). It touches no kernel, System Pack, `server/` or `contracts/` code, and changes
nothing in the existing WebSocket protocol. It **does** change shared surfaces, named here so that no reader takes
"no contract change" too broadly (red team M3): a new published Python SDK module `mineworld_sdk.wire.lockstep`; new
lockstep frame types in `tools/cli`; `run.rs` newly coupled to the server crate's wire encoders (`wire_fact`, the
`Observation` encoding; the CLI already depends on them through `mineworld perceived`); and a **reversal of QS24-12**
("`run` hosts no out-of-process model") under `--cognition`, which the new ARC names. Hence two PRs: **MA-3a** (about 3 commits, roughly 350 lines with tests) and **MA-3b**
(about 6 commits, roughly 900 lines of Rust and 700 of Python with tests, plus one new ARC).

---

## 1. Audit: how a model drives a seat today

| Host | What happens to an `lm` seat | Source |
| --- | --- | --- |
| `mineworld run` (headless) | It **runs the end of its fallback chain**. The header says `alice: lm → rule (run hosts no out-of-process model)`. The loop is synchronous on one thread: for each consult instant, `advance_to(t)`, `observe`, `SeatModel::decide` (a pure function of parameters, seed and Observation), `ActionIntent::allocate`, `dispatch`. Seat `k` is consulted at `genesis + k + m·PACE` (900 s) and at stride rounds (`RUN_STEP` 30 s) while walking. Its output is a function of pack, seed, age and code (step-08 I-2). | `tools/cli/src/run.rs` (module doc, `Consult::run`); `tools/cli/src/decisions.rs` `RUN_HOSTS_NONE`; `pr-dl-a-decision-list.md` §5.6; trial-a Check 9 |
| `mineworld server --town` | The in-server fallback drives the seat until the cognition process joins over WebSocket and **takes the seat over** (S11-B). The process absorbs the `perceived` stream into its memory home, detects triggers (T1 spoken to, T3 a remembered person arrives, `complaint`, `upcoming`), runs one consult at a time, and submits. On a fallback, a budget refusal, a disconnect or an open breaker it **hands the seat back** (`leave`, then rejoins after `handback_s`). It walks only after a `go`, one `walk-step` per **wall** second (SDK pacer). | `cognition/lm-controller/src/mineworld_cognition/controller/seat.py` module doc; README "The LM controller"; trial-a Check 10 |
| `server --solo --time-scale N` | Fast-forward up to 3 600 world seconds per wall second, single-player only (`ARC-69` item 5). **The world does not wait.** A 10 s reply is 10 world hours at 3 600×. The pacer walks one step per wall second, and the budgets allow 20 calls per wall hour. Hosted delivery is timing-dependent (`try_send`; step-08 §2.3), so a run is not reproducible. | `tools/cli/src/serve.rs` `DAY_LENGTH_SCALE`; `ARC-69` |

**Budgets** (`budget.py`, `gateway.py`; `ARC-57`): per seat, `calls_per_wall_hour` (20) and `tokens_per_wall_day`
(30 000); per process, `max_in_flight` (2) and `call_timeout_s` (20). They are checked before the call and charged
after it, and read only an injected wall `Clock`. "No budget code reads simulated time." The context bound is on
simulated time and belongs to memory. One exception exists: `lm-summarise` has its own `calls_per_sim_day` (default 4)
inside the policy (`forgetting/lm_summarise.py`).

**Consult timing** (`controller/deadline.py`; `ARC-57` note 2026-11-27): `consult_deadline_s` is wall seconds from a
trigger's receipt to the submit, measured on a monotonic wall clock. `greet_cooldown_s` is compared against world
time (`triggers.py`, `now_at`). `consult()` is a pure function of its input and its `deps` (`ask`, `submit`, `sleep`),
with seeded jitter (`controller/consult.py`).

**Reusable pieces for MA-3b:**
- `perceived_by` (`mineworld_presence::audience`) and `wire_fact` (`mineworld_server`): the server's `perceived` frame
  and `mineworld perceived --json` use the same functions (`tools/cli/src/perceived.rs`).
- `observe` with the pack's providers (`run.rs`).
- `WorldInstanceId::allocate` for a saved run (`run.rs` l. 341).
- Cassettes keyed by request content (`record.py`, `ARC-58`). A miss is an exception, never a fallback, and failures
  are never recorded.

**Consequence (G-11).** No host today gives a model seat both full speed and fidelity. `run` is fast and
reproducible but cannot host the model. `server` hosts it, but on wall time, so at research speed the seat either
falls behind the world or is budget-starved into the fallback.

## 2. Goals and non-goals

**Goals.**
1. **MA-3a:** a per-seat ceiling in model **calls and tokens per world day**, beside the wall ceilings, optional, and
   deterministic under replay.
2. **MA-3b:** `mineworld run --cognition …` hosts the world's `lm` seats through an out-of-process cognition
   process **in lockstep**. World time does not advance while a consult is in flight. The world's **history** (fact
   log and journal) is a function of the pack, seed, age, code and **the model's answers**, and is independent of
   their latency.
3. Replay at two levels. (a) `mineworld replay` of the save re-executes the journal with **no** cognition process and
   no model (unchanged). (b) Re-running with cognition in `replay` mode from the run's cassettes reproduces the same
   **fact log and journal** (§4.7). It does not reproduce the same save file: the manifest's world instance id differs.

**Non-goals.** No change to the server, the WebSocket protocol, hosted pacing, the hosted defaults or the 2D/3D
clients. No parallel consults across seats (§9.2 Q-MA3b-4). No kernel or System Pack change. No new memory feature.
No model call in CI.

## 3. Design A (MA-3a): world-day ceilings

- `BudgetPolicy` gains `calls_per_world_day: int | None` and `tokens_per_world_day: int | None`, both **unset** by
  default. Unset means the world-day check does not exist, so every existing configuration, ledger and cassette
  behaves byte-identically.
- **World day** = `world_at // 86 400`. This is the day memory already uses (`compress/summarize.py` `DAY_S`). It is
  a calendar bucket, not a rolling window, so a run and its replay draw the same boundaries.
- `ModelGateway.complete` gains a keyword `world_at: int | None`, the consult's world instant from the trigger's
  Observation or fact. Cognition only knows world time through an Observation (INV-13). A world-day ceiling with
  `world_at = None` refuses the call by name (`world_time_unknown`) and never guesses.
- **Order** (amends `ARC-57`'s 2026-11-27 order by one step): key material → wall pre-check → **world-day
  pre-check** → timeout starts → slot → recorder → backend → charge. A charge records `world_day` beside the wall
  time.
- **Ledger.** `SqliteLedger` gains a column `world_day` and the key (world instance, seat). Seats of different
  worlds no longer share a world-day window. The wall windows keep their key. Schema: the ledger is refused by
  name and recreated if old, as memory homes are (never migrated), because a ledger holds no world truth.
- **Refusal** is `Refused(BudgetRefusal("calls_per_world_day", …))`. In hosted mode it behaves like today's
  refusals: the consult ends `budget` and the seat is handed back. Whether it is refused depends only on world days
  and earlier charges, so it is reproducible from the same request sequence.
- **`lm-summarise`'s `calls_per_sim_day`** stays the policy's own parameter (a parameter of retention, not a cost
  ceiling). Its calls also count toward the seat's world-day ceiling when one is set. This is recorded in the ARC
  note.
- **ARC-57 note (dated).** "World-day ceilings exist beside the wall ceilings and are off by default. They read only
  the world instant the caller passes, which comes from an Observation, never from a host clock or a time scale. The
  wall ceilings still bound what cognition may spend per hour of the operator's day." This keeps `ARC-57`'s reason
  (cost grows with `time_scale`) intact. A hosted world that sets only world-day ceilings at scale N still has its
  wall ceilings.

## 4. Design B (MA-3b): `run` in lockstep with a cognition process

### 4.1 Alternatives considered

| Option | Verdict |
| --- | --- |
| (a) Cognition pauses the hosted clock around each consult through `POST /admin/clock` | **Declined.** Racy: the world has already advanced between the delivery of the perceived facts and the pause, and seats contend for one clock. Hosted delivery stays timing-dependent, so not reproducible. Acceptable only as an informal stopgap, and not built. |
| (b) A `--lockstep` pacing mode in `server --solo` with a new barrier frame in the WebSocket protocol | **Declined for MA-3.** It changes the public protocol and the hosted host loop, the very path the game uses. Determinism in the server needs synchronous delivery, which is `run`'s design, not the server's (step-08 §2.3). |
| (c) Run the model in process inside `run`, as a `SeatModel` | **Declined.** `SeatModel` is a pure function (`mineworld-decision`). A Python model process inside the Rust run breaks the language split and the purity contract. |
| (d) **`run` spawns one cognition child and exchanges lockstep frames over its stdio** | **Chosen.** `run` keeps sole ownership of world time. The child is the same cognition package with a new seat adapter. Nothing in the server or the protocol changes. |

### 4.2 Protocol: lockstep frames (additive contract)

The transport is one JSON object per line, UTF-8, LF, over the child's stdin and stdout. stderr is passed through.
The payloads reuse the existing wire encodings unchanged: `Observation` (as the server sends it), `PerceivedEvent`
(`wire_fact`), `ActionRequest`, and the action answer (`Accepted` or the refusal). Frames:

```text
run → cog   hello    {version, world_instance, seats:[{seat, entity}], since:{seat: cursor|null}}
cog → run   ready    {version, cursors:{seat: cursor|null}}             cursors from the memory home (resume)
cog → run   fatal    {seat, reason}                                     unrecoverable; the child then exits
run → cog   step     {seat, at, observation, perceived:[PerceivedEvent…], through}
cog → run   submit   {seat, request: ActionRequest}                     0 … `max_submits` per step
run → cog   answer   {seat, result, perceived:[…], through}             the dispatched result at the same `at`, and what
                                                                          the advance and the dispatch let the seat perceive
cog → run   done     {seat, handback}                                   finished; handback: run the fallback now
run → cog   bye      {}                                                 end of run; the child exits 0
```

- One step is in flight at a time, so the exchange is strictly alternating and needs no ids.
- `run` refuses an out-of-turn frame, an unknown seat or a version mismatch by name, and stops.
- The frame types live in the composition root (`tools/cli/src/lockstep/frames.rs`), not in `contracts/`. They are a
  host-to-controller transport like the server's protocol module. The Python mirror is a **new published SDK module**,
  `mineworld_sdk.wire.lockstep`, versioned by `hello.version`.
- `max_submits` per step is 4 (a consult submits once; the margin covers a `go` plus its first `walk-step`). A fifth
  submit is refused and stops the run, by name.
- A golden-frames test on both sides pins the encoding.
- **Recorded in a new ARC** ("headless lockstep hosting of out-of-process controllers"). The ARC states by name that
  it **reverses QS24-12** for `run` under `--cognition`: the `lm` seat's chain then starts at the external model, and
  the header and the `mineworld decisions` listing say so. Without the flag QS24-12 stands.

### 4.3 Host loop (`tools/cli/src/run.rs`)

- New flags:
  - `--cognition -- CMD ARGS…` gives the child command exactly. `run` never discovers Python; the operator or the
    launcher supplies the command.
  - `--cognition` **requires `--save`**, so that the run has a world instance, and the memory home and ledger have a
    key and can resume.
- Without `--cognition`, nothing changes: the `lm → rule` header, fingerprints, Check 9.
- With it, every seat whose resolved chain starts at an external model is an **external seat**. The header clause
  becomes `alice: lm (lockstep cognition)`.
- The external seat stays out of `SeatModel` and is a separate branch of the loop. At each of its instants it does
  the following:
  - Instants are on the stride lattice: every `stride` (30 world s by default), not only every `PACE`, so a reply
    comes within 30 world seconds (§9.2 Q-MA3b-1).
  - `advance_to(t)`, then `observe`.
  - It collects the facts this seat perceived since its last `through`, by `perceived_by` over the facts fired, in
    log order, and sends `step`.
  - For each `submit`: **`advance_to(t)` again, then** allocate an `ActionIntent` at `t` (journaled first, as today),
    dispatch it, and send `answer` with the result and the facts perceived since the last `through` (red team H2).
    The kernel refuses a dispatch while scheduled work is due at or before its instant (`ScheduledWorkDue`,
    `kernel/src/dispatch.rs`, `World::dispatch` doc). A first submit's resolution may schedule work due at `t` (a
    Process waking at `now`, a zero-length activity), so the second submit would otherwise fail with a kernel error,
    not a domain refusal. Advancing to the same `t` fires that work and does not move the clock. This is what the
    hosted host and `run`'s existing `Consult::run` already do: advance, then dispatch.
  - On `done` it moves to the next instant.
- **Deterministic order at an instant.** Seat `k`'s instants are `genesis + k + n·stride` for every seat, whether a
  rule seat (consulted on lattice rounds, and on stride rounds while walking) or an external seat (consulted every
  stride round). Since `run` admits at most `stride − 1` seats (`ARC-341`), **no two seats ever share an instant**.
  Within one round, seats are taken in roster order, as today. A fallback consult after a handback runs at the
  handing-back seat's own instant, after its `done`. The order is therefore a function of the roster and the stride
  alone.
- **World time does not move between `step` and `done`.** The loop is single-threaded; `advance_to` is only ever
  called with the same `t` until `done`. This is the "pause". It is not host pacing state, it is not journaled, and no fact
  or System sees it: `run` has no wall clock to pause (`ARC-67` item 4).
- **Fallback in the same instant.** If cognition ends a step with `done{handback: true}` (the consult fell back, or a
  world-day ceiling refused it), `run` consults the seat's fallback `SeatModel` at the same instant, exactly as for a
  rule seat. That makes the decision deterministic: it is a function of the recorded outcome.
- **Resume.** `hello.since` gives the save's view of each seat's cursor. `ready.cursors` gives the home's. `run`
  sends the perceived facts after the home's cursor (`perceived_by` over the saved log), as the server's `perceived`
  join does from `since`. A home cursor ahead of the save is refused by name.

### 4.4 Cognition side (`cognition/lm-controller`)

- `python -m mineworld_cognition --lockstep --config FILE` reads frames on stdin and writes frames on stdout. Nothing
  else may write to stdout, so logs go to stderr.
- `LockstepSeat` reuses the parts that already exist: ingestion into the memory home, `triggers.detect`, `consult()`
  with lockstep `deps`, the decision log, retention passes, and the world-day ceilings of §3.
  - `submit` is the frame round trip.
  - `sleep` is a real wall sleep. It never touches world time.
  - The `upcoming` trigger reads the step's `at`.
  - A `go` drives the SDK pacer **one `walk-step` per step frame** instead of one per wall second. Walking is the
    controller's decision either way (INV-1). Only the cadence differs, and cadence is notional in `run` (`ARC-67`).
- **Wall time must not change a decision.** Three rules in lockstep:
  1. **No consult deadline.** `Expiry` is unbounded. A wall deadline would turn latency into a different outcome.
  2. **Wall ceilings wait instead of refusing.** A `calls_per_wall_hour` or `tokens_per_wall_day` pre-check refusal
     sleeps until the window frees, then retries. They still bound spending per operator hour; they just no longer
     decide what the seat does.
  3. **A transport failure or timeout is retried** with back-off up to `lockstep_attempts` (default 3). After that
     the child reports `fatal` and exits, and `run` stops with a named error. The save is consistent (journal
     first), so the run resumes later. The retry lives in a lockstep backend wrapper **below** the consult. It resends
     the identical `CompletionRequest` (same cassette key), so `consult()` never sees a `Failed`, and its own
     retryable-failure path, whose re-ask could differ, never runs in lockstep.
  4. **Every memory pass is keyed on world time** (red team M1). This already holds: `absorb` runs the daily pass at
     each day's first fact and the size pass after the fact that crosses the trigger, both functions of the facts and
     never of frames or a clock (`memory/retention/absorb.py`; `memory/` reads no wall clock). Lockstep feeds
     `absorb` only from `step` and `answer` frames. Two assisted paths need explicit rules:
     - **`lm-summarise`** falls back to `consolidate` when its call fails, which is a wall-dependent outcome. In
       lockstep its gateway uses the same retry-then-`fatal` wrapper, so it never falls back on a failure.
     - **`embellish`** (optional prose) has no world-time trigger of its own. It is **refused** under `--lockstep` in
       MA-3b, by name.
- **Model-side determinism and what the cassette holds** (red team M2). `RecordingBackend.complete` (`record.py`)
  writes every `Completion` the backend returns, **before** any validation. An invalid, malformed or truncated answer
  is a `Completion`, so it is recorded, and on replay its validation and layered fallback recur exactly. It returns
  a `BackendFailure` **without** recording it, and a cancelled call (a timeout) is not recorded either. In lockstep
  neither can end a consult: rule 3 retries the same request and finally stops the run. So a finished lockstep run's
  cassette holds exactly the completions its consults consumed, in order. A retried failure followed by a success
  replays as the success alone, under the same key. **No cassette format change is needed.**
  - The fix the red team asks for is rule 3, not recording failures. Recording failures would make replay reproduce
    a wall-time accident, while rule 3 keeps failures out of the world's history altogether.
  - A run in which `fatal` happened is not a finished run. Its save resumes from the journal, and a later record
    session continues the cassette.
  - Requests are a function of the memory home and the frames, and both are deterministic. So the run is
    reproducible from the cassette. A cassette miss stops the run, as today.

### 4.5 What stays unchanged for the hosted game

- The server, the `/ws` protocol, take-over and handback, `--hold`, time scale and pause, and `ARC-69`'s journal.
- `SeatRunner`, the WebSocket client path, the pacer's wall cadence, `consult_deadline_s`, the wall ceilings and their
  defaults, and the 2D and 3D clients.
- World-day ceilings are off unless configured. If a hosted operator sets them, they behave as today's refusals
  (handback).
- `run` without `--cognition`: byte-identical output, fingerprint and header. `mineworld replay`: unchanged.

### 4.6 `ARC-67` respected

| Domain | Lockstep `run` |
| --- | --- |
| Calendar time (`WorldTime`) | It advances only in `run`'s loop. Every fact, the step's `at`, memory days and world-day ceilings use it. |
| Embodied / wall time | The model's latency, wall sleeps and wall ceilings. None of it reaches a fact, a component, a System or the save. `run` has no scale and no host journal. |
| Host pacing | None. The wait is the loop blocking, not a pacing state. |

### 4.7 What "identical" means: history, not the save file (red team H1)

`run --save` creates the save with `WorldInstanceId::allocate()` (`tools/cli/src/run.rs`; `server/src/protocol/
summary.rs`). That id is derived from wall time and the process id, and the manifest stores it. Two runs of the same
world, seed and answers therefore make **different save files with identical histories**.

**Choice: claim identical history, and add no `--instance` flag.**
- The instance id's only required property is that two worlds never collide. It keys the memory home
  (`<store>/<instance>/`), the resume secrets and (after MA-3a) the budget ledger.
- An `--instance` flag that let a replay reuse the recorded run's id would make the replay **resume** the recorded
  run's memory home and charge its ledger, instead of rebuilding them. That defeats the replay, and it breaks the
  no-collision property that hosting relies on.
- The research question, "did the same world happen?", is answered by the history: the fact log and the journal.
  That is what `scripts/ci_parity.py` already compares (`facts`, `journal`, `sealed` table digests), and what the
  run's `history … fingerprint` line prints. A run manifest for research (RU-1 in `overall.md`) records the instance
  id beside the cassette and the fingerprint, so that a reader can pair them.

### 4.8 Cost and speed (computed, not measured)

The wall time of a run is roughly the sum of consult latencies plus the existing run time. At about 10 s per call
(the 9B model in #565's gate 9), each seat-day costs about `calls_per_world_day × 10 s`. With a ceiling of 24 calls,
that is 4 min per seat-day, so 300 days of one seat is about 20 h. Commit B5 measures the real number of triggers
per seat-day on Market Town with a scripted backend. That number sets the recommended default (§9.1 Q-MA3a-2).

## 5. Commit plan

### PR MA-3a: world-day ceilings (cognition only)

**C-a1. Policy, ledger, gateway order.**
- Goal: the ceilings and their check (§3).
- Scope:
  - `budget.py`: `BudgetPolicy`, `BudgetRefusal` limits, `Window` per world day, both ledgers.
  - `gateway.py`: the `world_at` keyword and the order.
  - `config.py`: new fields, with descriptions.
  - `docs/reference/cognition-toml.md` regenerated.
  - Non-goal: wall behaviour.
- [x] Add the fields, unset by default; world-day window and charge columns; ledger key (instance, seat); recreate old
  ledgers aside, loudly (D-MA3a-2 as revised). (§11.2 C-a1)
- [x] Gateway: the world-day pre-check after the wall pre-check; `world_time_unknown`. (§11.2 C-a1)
- [x] `ARC-57` dated note; `docs/DECISIONS.md` index line: N/A, a dated note leaves the index unchanged
  (`docs/DECISIONS.md` §3; `scripts/check_decision_ids.py`: "index current"). (§11.2 C-a1)
- Validation:
  - Unit, on the gateway with a scripted backend:
    - the 3rd call of day d is refused with a ceiling of 2;
    - day d+1 is allowed;
    - tokens are reserved and then charged;
    - a refused call reaches neither the recorder nor the backend.
  - Negative: `world_at=None` with a ceiling set; an old ledger.
  - Parity: with ceilings unset, the existing `test_*budget*`, gateway and cassette suites pass unchanged.
- Acceptance:
  - The refusal names `calls_per_world_day`, what was spent and the ceiling.
  - Wall windows are unchanged.
  - Unset means no column is read.

**C-a2. The controller passes the world instant.**
- Scope: `controller/consult.py` (`ConsultInput.at`), `controller/seat.py`, `forgetting/lm_summarise.py` (passes the
  pass's `now`), the decision log's counters.
- [x] Thread `world_at` through every gateway call. Log `budget` outcomes with the limit name. (§11.2 C-a2)
- Validation:
  - A scripted-seat test: a hosted seat with `calls_per_world_day = 1` hands back on the second trigger of a world
    day and consults again the next day.
  - Record and replay of that test gives identical decision logs.
- Acceptance: the handback appears in the decision log as `budget` / `calls_per_world_day`.

**C-a3. Docs.** README "Budgets" paragraph; trial checklist note. N/A for code review beyond the docs.

### PR MA-3b: lockstep run hosting (after MA-3a)

**C-b1. ARC and frame contract.**
- [ ] New ARC.
- [ ] Rust frame types in `tools/cli/src/lockstep/frames.rs`; Python `mineworld_sdk/wire/lockstep.py`.
- [ ] Golden frame files shared by both test suites.
- Scope names the new published SDK module `mineworld_sdk/wire/lockstep.py` and its version constant.
- Validation: the golden round trip on both sides; unknown fields, a wrong version and an out-of-turn frame are
  refused.

**C-b2. Child supervision.**
- `tools/cli/src/lockstep/child.rs`:
  - spawn with piped stdin and stdout;
  - `hello`/`ready` with a bounded wall wait;
  - `bye`, then reap;
  - on a stop or a panic, kill and reap; Windows included.
- Validation: real-process tests with a tiny scripted child (Rust test helper or a Python stub run with `-I`):
  - a clean exit;
  - the child dies mid-step: `run` stops naming it and the save is consistent;
  - the child hangs at `hello`: the timeout is named;
  - stdout garbage: refused by name.

**C-b3. Host loop.**
- `run.rs`:
  - `--cognition`, which requires `--save`;
  - the external-seat branch at stride instants;
  - the perceived slice via `perceived_by`;
  - submit, dispatch, answer;
  - handback to the fallback at the same instant;
  - resume from the cursors;
  - the header clause.
- Watch `run.rs`'s size (690 lines): the lockstep branch goes in `lockstep/seat.rs`, so `run.rs` gains only the
  dispatch.
- Validation:
  - With a scripted child (deterministic answers): a 2-day Market Town run, saved; run twice and get identical
    fingerprints.
  - **Latency invariance:** the same child sleeping 0 s and 1 s per step, and stalling 0 s and 2 s before reading a
    `step`, gives identical history digests (A-3).
  - **Same-instant submits (A-4b):** a scripted child submits twice at one instant, where the first request
    schedules work due at that instant. Both dispatch, and the due work's facts precede the second submit's.
    Mutation: drop the per-submit `advance_to`, and the test must fail with `ScheduledWorkDue`.
  - Without `--cognition`, Check 9's output and the existing `run` fingerprints are unchanged.

**C-b4. Cognition lockstep entry.**
- `__main__.py --lockstep`; `controller/lockstep.py` (`LockstepSeat`); pacer per frame; the three wall rules of §4.4.
- Validation:
  - Unit: the wall ceiling waits (injected clock) rather than refusing.
  - Unit: a timeout is retried, then reported as `fatal`.
  - Unit: no deadline is applied.
  - Scripted-backend seat over a frame pipe: a T1 trigger becomes a submit of `talk`.
  - A scripted backend that fails twice, then completes, leaves exactly one cassette entry, and the consult's
    `attempts` show no `Failed`.
  - `--lockstep` with `embellish` configured is refused by name. `lm-summarise` with a failing backend stops
    (`fatal`) rather than falling back.
  - An invalid completion (fails validation) is recorded, and replay reproduces the same layered fallback.

**C-b5. End-to-end and replay.**
- `tools/cli/tests/lockstep_run.rs` and `cognition/lm-controller/tests/test_lockstep_*.py`, using the real binary and
  the real cognition package with a **scripted** backend in `record` mode, then `replay`.
- Measure triggers per seat-day.
- Validation:
  - (i) The `record` and `replay` runs have identical fingerprints and saves.
  - (ii) `mineworld replay` of the save reproduces with no child.
  - (iii) A resume (2 days then 1 day) equals 3 days at once, with the home resumed (`ARC-152` marker unchanged).
  - (iv) At least one `spoke` caused by an external-seat submit.
  - (v) Only perceived facts reach the child (the private-nonce probe of #565 C4).
  - (vi) A world-day ceiling of 1 hands back to `rule` at the same instant, deterministically.

**C-b6. Docs.**
- Cognition README "Headless research runs"; `docs/reference/cli.md` regenerated; a trial-a check "a model seat in a
  headless run".
- One bounded live run is optional and operator-approved only: local model, $0, at most 1 world day, one seat.

Every commit tracks implementation, deterministic validation and LLM logic review separately, with evidence. Each PR
runs `fast` plus its impact-selected tests (`scripts/ci_impact.py`); MA-3b touches `tools/cli`, so the CLI's
selected suites run.

## 6. Acceptance (whole stage)

| Id | Condition |
| --- | --- |
| A-1 | With world-day ceilings unset, every existing cognition test, cassette and decision log is byte-identical |
| A-2 | A ceiling of `n` refuses the (n+1)-th call of a world day and allows the next day, identically in record and replay |
| A-3 | A lockstep `run` with a scripted model gives an identical history (§4.7) regardless of per-call latency (0 s vs 1 s) **and** of the wall interval between steps (an injected stall of 0 s vs 2 s before the child reads a `step`), with byte-identical decision logs apart from wall-time fields |
| A-4 | Record, then replay from the cassette: an identical **fact log and journal** (the `history` fingerprint line, and the digests of the `facts`, `journal` and `sealed` tables as `scripts/ci_parity.py` computes them). The save **file** differs in the manifest's world instance id, which is excluded by design. `mineworld replay` of either save needs no cognition process |
| A-4b | Two submits at the same instant, where the first schedules work due at that instant, both dispatch (no `ScheduledWorkDue`), with the due work's facts before the second submit's facts |
| A-5 | An external seat acts as a model seat: at least one accepted `talk` is caused by a consult; its memory home cites only perceived facts |
| A-6 | Without `--cognition`, `run` output and fingerprints are unchanged; server and WebSocket tests are unchanged |
| A-7 | Child death, a hang, protocol garbage or a cassette miss stops `run` with a named error and a resumable save; never a silent fallback |
| A-8 | Resume: 2 + 1 days equals 3 days, with the memory home resumed, not rebuilt |

## 7. Failure and edge cases

| Case | Behaviour |
| --- | --- |
| `--cognition` without `--save`, or with no `lm` seat | refused before the world loads, by name |
| Child exits, hangs past `hello`, writes non-frames | stop; named; save consistent; resumable |
| Home cursor ahead of the save (a home from another branch of history) | refused by name; delete the home to rebuild from the perceived stream |
| Wall ceiling reached | wait (lockstep) / refuse and hand back (hosted, as today) |
| World-day ceiling reached | `done{handback}` → fallback at the same instant (lockstep) / handback (hosted) |
| Model timeout or transport failure | retry up to `lockstep_attempts`, then stop (lockstep) / unchanged (hosted) |
| Cassette miss in `replay` | stop (as today) |
| Seat count at or above the stride | refused by `run`'s existing seat cap (`ARC-341`) |
| Windows | stdio pipes and reaping are covered in C-b2's tests; no POSIX-only signal is used |

## 8. Verification commands (intended)

```sh
uv run pytest cognition/lm-controller/tests -k "budget or gateway or lockstep"     # MA-3a, MA-3b Python
cargo test -p mineworld-cli --test lockstep_run                                    # MA-3b end to end (scripted)
cargo test -p mineworld-cli --test run                                             # parity without --cognition
```

No live model, no hosted API and no 300-day run in CI or locally (R-LOAD-1). Counts and wall times are recorded at
each checkpoint.

## 9. Open questions

**Ruled 2026-12-06 (operator, primary session):** every question of §9.1 (Q-MA3a-1 to Q-MA3a-4) and §9.2 (Q-MA3b-1 to
Q-MA3b-10) is answered as recommended.

The two lists are separate so that MA-3a can freeze first (red team: MA-3a sound as written).

### 9.1 MA-3a (world-day ceilings)

| ID | Question | Recommendation |
| --- | --- | --- |
| Q-MA3a-1 | Split into MA-3a (budgets) and MA-3b (lockstep `run`), with MA-3a frozen and merged first? | **Yes.** MA-3a is small and useful in hosted runs too. MA-3b is a host-loop change and a new transport that deserves its own review. |
| Q-MA3a-2 | Default world-day ceilings? | **Unset by default.** The research example sets `calls_per_world_day = 48` and `tokens_per_world_day = 120 000`, revised after C-b5 measures triggers per seat-day. |
| Q-MA3a-3 | Do `lm-summarise`'s calls count toward the seat's world-day ceiling, beside its own `calls_per_sim_day`? | **Yes.** One ceiling per seat for cost; the policy's parameter stays a retention parameter. |
| Q-MA3a-4 | Is the ledger keyed by (world instance, seat), with an old ledger recreated rather than migrated? | **Yes.** A ledger holds no world truth; recreation matches memory homes (QS28-8). |

### 9.2 MA-3b (lockstep `run`)

| ID | Question | Recommendation |
| --- | --- | --- |
| Q-MA3b-1 | Step external seats at every stride instant (30 world s) or only at `PACE` (900 s)? | **Stride.** Replies come within 30 world seconds instead of 15 minutes. A step without a trigger costs one frame round trip and no model call. |
| Q-MA3b-2 | In lockstep, should a model failure after retries stop the run, or fall back for that instant? | **Stop.** A fallback that depends on wall-time luck makes the run irreproducible. A stop is resumable. |
| Q-MA3b-3 | In lockstep, should the wall ceilings wait instead of refusing? | **Wait.** They still cap spending per operator hour, and decisions stay independent of wall time. |
| Q-MA3b-4 | Consult several external seats in parallel? | **No, not in MA-3.** Seat instants never coincide (§4.3), and parallelism would need speculative execution. Revisit only with measurements. |
| Q-MA3b-5 | Where do the frame types live? | **`tools/cli/src/lockstep/frames.rs` plus the new published SDK module `mineworld_sdk.wire.lockstep`.** It is a host-to-controller transport, not world vocabulary, so not `contracts/`. |
| Q-MA3b-6 | Does `--cognition` require `--save`? | **Yes.** It needs a world instance for the home and the ledger, and research runs need the journal for replay anyway. |
| Q-MA3b-7 | Who supplies the child command: the operator (`--cognition -- CMD`) or a discovered runtime (#565's runtime manifest)? | **The operator, explicitly, in MA-3b.** Reusing #565's manifest discovery is a follow-up once #565 merges. |
| Q-MA3b-8 | Reproducibility claim (H1): identical history (fact log and journal), or an `--instance` flag for an identical save file? | **Identical history, no flag** (§4.7). A reused instance id would make a replay resume the recorded run's home and ledger, and would break the no-collision property. |
| Q-MA3b-9 | Accept the reversal of QS24-12 under `--cognition`, recorded by name in the new ARC? | **Yes.** Without the flag QS24-12 stands, and Check 9 is unchanged. |
| Q-MA3b-10 | Under `--lockstep`, refuse `embellish` and give `lm-summarise` the retry-then-stop rule instead of its fallback? | **Yes** (M1). Both otherwise let wall-time outcomes reach the memory home and so the prompts. |

**Note on Q-MA3b-1, 2026-12-13 (RP-b1, `ARC-392`).** The ruling stands for **external** lockstep seats: they are
stepped at every step instant (`--step`, default 30 world seconds, after `ARC-391`), trigger on lines themselves and get
no reply consults. **In-process** seats no longer wait for their next lattice consult to reply: a seat addressed by a
line is consulted one world second after it, in `run` and in the server (`pr-research-parity.md` §5.2).

## 10. Execution contract (to be filled at freeze)

```text
PROJECT / PR:      MineWorld research-use, MA-3a then MA-3b
BASE:              origin/main at freeze; MA-3b after MA-3a merges
OWNER / WORKTREE:  one implementer per PR, under /Users/yuema137/mineworld-worktrees/
SCOPE:             §§3–5; no server, protocol, kernel, System Pack or client change
SPENDING:          $0; no hosted API; an optional live run only with its own operator approval
STOP CONDITIONS:   any need to change the WebSocket protocol, the server host loop, SeatModel's purity, or
                   ARC-57's wall ceilings' meaning; a determinism failure of A-3 or A-4 that the design cannot fix
```

### 10.1 MA-3a execution contract (filled 2026-12-06, implementation session)

```text
PR:                MA-3a "language-model budgets per world day"; branch mvp0/pr-ma-3a-world-day-budgets
BASE:              origin/main 1d604a02e, plus this design (origin/docs/pr-ma-3-world-day-budgets 45e32a60, PR #685)
                   and #565 (origin/mvp0/pr-dialogue-b c242ca43) merged in, neither yet on main; merges after #565
OWNER / WORKTREE:  one implementation subagent; /Users/yuema137/mineworld-worktrees/impl-ma-3a (sole writer)
SCOPE:             §3 and C-a1..C-a3 only: cognition/lm-controller (budget, gateway, summary boundary, retention
                   host, assisted gateway, seat, config), docs/reference/cognition-toml* (regenerated), ARC-57
                   dated note, cognition README, trial-a note. MA-3b (lockstep run) is out of scope.
NOT TOUCHED:       kernel, System Packs, server/, contracts/, tools/cli, protocol, SDK, clients
VALIDATION:        affected pytest files only (R-LOAD-1), ruff and strict pyright on touched files; CI on the exact
                   head is the gate; no live model, no paid API, no milestone dispatch
SPENDING:          $0
PUBLICATION:       push the feature branch (no force-push, never main); open the PR; no merge
STOP CONDITIONS:   as §10, and any change to ARC-57's wall ceilings' meaning or to a hosted default
```

### 10.2 MA-3b execution contract (filled 2026-12-06, implementation session)

```text
PR:                MA-3b "lockstep run hosting"; branch research-use/pr-ma-3b-lockstep
PRIMARY DESIGN:    this document (§§4, 5 "PR MA-3b", 6, 7, 8, 9.2); ledger in §12
BINDING:           CLAUDE.md; docs/ENGINEERING_RULES.md; docs/ENGINEERING_STANDARDS.md; docs/NETWORKING.md;
                   server/PROTOCOL.md (unchanged; its encodings are reused); memory-architecture.md §8; red team
                   _reviews/685-20261206.md; ARC-27, ARC-56, ARC-57 (+ notes), ARC-58, ARC-67, ARC-69, ARC-72/73,
                   ARC-84, ARC-341, QS24-12, INV-1, INV-4, INV-13, MODULE_SPEC.md §5
BASE:              origin/main f7c075d7e (MA-3a merged as PR #691)
OWNER / WORKTREE:  one implementation subagent; /Users/yuema137/mineworld-worktrees/impl-ma-3b (sole writer);
                   evidence under /Users/yuema137/mineworld-worktrees/_evidence/ma-3b/; a per-lane
                   CARGO_TARGET_DIR, deleted at the end
REQUIRED READING:  this document in full; the structured-coding execute phase (SKILL.md, agent-workflow.md,
                   adaptation.md, implementation-working-rules.md, test-ci-gate-rules.md); the binding list above
ALLOWED PATHS:     tools/cli (src/run.rs, src/decisions.rs, src/main.rs, new src/lockstep/, tests/lockstep_*,
                   tests/support), cognition/decision (an additive header-clause helper only),
                   cognition/lm-controller (new controller/lockstep.py and its entry, gateway/budget lockstep
                   wait-and-retry, config field, tests, README), sdk/python (new mineworld_sdk/wire/lockstep.py
                   and its test), docs/decisions (one new ARC, index line), docs/reference (regenerated),
                   docs/MODULE_SPEC.md (the QS24-12 lines, amended by name), scripts/ci_layer.py and
                   scripts/ci_python_shard.py (registering the new Python-needing Rust test), trial-a check,
                   this document
NOT TOUCHED:       kernel, System Packs, server/, contracts/, the WebSocket protocol, hosted pacing and defaults,
                   SeatRunner's hosted behaviour, the 2D/3D clients
COMMIT RULES:      semantic commits C-b1..C-b6 (a planned commit may split; mapping recorded); each tracks
                   implementation, deterministic validation and LLM logic review separately with evidence;
                   `git commit -F file`; Co-Authored-By trailer; no force-push, no rebase of a pushed branch
VALIDATION:        affected crates' and members' tests only (R-LOAD-1), heavy jobs through
                   cast-slots/with-slot.sh; the whole tests directory of every Python member touched; cargo fmt,
                   clippy -D warnings on the touched crates; ruff, ruff format --check and strict pyright on
                   touched Python files; every acceptance criterion and named failure case shown by a test that
                   passes on the head and fails under a planted mutant; zero-count measurements are INCONCLUSIVE;
                   CI on the exact head is the gate; no live model, no paid API, no milestone label or dispatch
SPENDING:          $0. Any live model call (luna) needs the operator's explicit go-ahead with a cost estimate;
                   the optional local-model run of C-b6 is operator-approved only
ENDPOINT AUTHORITY: implementation + local validation: authorized (coordinator's dispatch, 2026-12-06)
                   semantic commits: authorized (same); branch push and PR creation: authorized (CLAUDE.md §3.4
                   operator grant 2026-11-27, delegated agents push their own branches and open PRs); CI repair to
                   review readiness: authorized (same); merge: never by this session (the primary merges)
POST-MERGE SYNC:   this session owns §12 (evidence, deviations, remaining issues); the coordinator owns parent
                   documents (memory-architecture.md, overall.md)
STOP CONDITIONS:   as §10; and a change to a frozen invariant, a public contract beyond §4.2's additive frames,
                   an ownership boundary, the kernel or scope; a test that passes only by widening a bound; any
                   need for a paid model call. Stop and report to the coordinator with evidence
DEFINITION OF DONE: C-b1..C-b6 implemented, validated and reviewed with evidence in §12; A-3, A-4, A-4b, A-5, A-6,
                   A-7, A-8 shown; the PR open, ready for review, CI on the exact head tracked; final report sent
```


## 11. MA-3a ledger (implementation, 2026-12-06)

### 11.1 Bounded discoveries and interpretations (resolved within the contract)

- **D-MA3a-1 · how the world instance reaches the gateway.** §3 keys the world-day window by (world instance, seat)
  but names only the `world_at` keyword. The gateway gains a second keyword, `world_instance`, beside `world_at`;
  both come from the caller (the seat's welcome; the memory home's identity for an assisted pass). Either absent with
  a world-day ceiling set is `world_time_unknown`. No other surface changes.
- **D-MA3a-2 · an old ledger is recreated loudly, not refused** (revised 2026-12-06 after red team 691,
  `_reviews/691-20261206.md`; coordinator's decision following the operator's ruled answer to Q-MA3a-4, "recreate,
  don't migrate"). The first implementation (596beb8f) refused every schema-1 ledger by name and asked the operator
  to delete it. The red team found that this applies whether or not world-day ceilings are set, so every hosted
  operator with an LM seat would have had to delete a file by hand after upgrading, contradicting "unset means
  unchanged" in practice while forcing the same spend reset anyway. Now: on opening a schema-1 ledger (the table
  with `user_version` 0, as every pre-MA-3a ledger is), `SqliteLedger` renames it to `<ledger>.schema1`, never
  deleting it; creates an empty schema-2 ledger at the configured path; and writes one line to standard error
  (`[cognition] budgets.ledger: …`) naming both files and saying that the spend history of the current wall windows
  was reset, once, by this upgrade. A second start finds schema 2 and does nothing. **If `<ledger>.schema1` already
  exists, it is never overwritten: the first free `<ledger>.schema1.<n>` (n = 2, 3, …) is used, and the upgrade is
  not refused.** A ledger of any other schema (a newer version's) is still refused by name (`UnsupportedLedger`, a
  `ConfigError`) and left untouched, so a downgrade never discards a newer ledger. ARC-57's dated note records the
  single, reported reset as the one exception to "a restart never resets the spend".
- **D-MA3a-3 · pruning.** The wall-age prune (`KEEP_S`, pr-fg-b §5.12) would forget a current world day's rows in a
  world paused or slow for more than two wall days, letting the seat spend that day again. Rows of the newest world day
  charged per (world instance, seat) are kept regardless of wall age; every other row prunes as before
  (`test_ledger_prune.py` unchanged and passing).
- **D-MA3a-4 · the consult's world instant.** C-a2 names `ConsultInput.at`; the seat already computes the consult's
  instant for recall (`max(observation.at, heard_at)`, D-P6-41) and now binds it, with the welcome's instance, into
  the consult's `ask`. `consult()` and `ConsultInput` stay unchanged (still a pure function of input and deps), so
  no decision-log field changes (A-1).
- **D-MA3a-5 · `embellish`** passes no world instant (it has no world-time trigger, §4.4); with a world-day ceiling
  set its calls are refused `world_time_unknown`, never guessed. It is off by default and not on any seat's path.
- **D-MA3a-6 · reservations** for world days are held per (seat, world instance, day), beside the per-seat wall
  reservations, so concurrent calls (hosted: a consult and a summary) cannot both pass a world-day pre-check only one
  fits.
- **D-MA3a-7 · DECISIONS index line.** C-a1 lists one; `docs/DECISIONS.md` §3 says a dated note leaves the index
  unchanged. The note is appended to `ARC-57.md` under the §2 rule 3 heading; the index check passes unchanged.
- Q-MA3a-2's "research example" with world-day ceilings has no file yet (no headless research configuration exists
  before MA-3b); it is left to MA-3b's C-b6 docs.

### 11.2 Commits

**C-a1 + C-a2 — world-day ceilings, threaded through every gateway call** (one commit: the keyword and its callers
change together).
- [x] Implementation: `budget.py` (`BudgetPolicy.calls_per_world_day`/`tokens_per_world_day`, `WorldDay`,
  `precheck_world_day`, `Ledger.world_day`, `SqliteLedger` schema 2 with `world_instance`/`world_day` and its prune,
  `UnsupportedLedger`, per-day reservations); `gateway.py` (keywords, order, charge with the day);
  `summary_boundary.py`; `memory/retention/assisted.py` + `host.py` (the pass's `now` and the home's instance);
  `controller/seat.py` (each consult's instant and instance); `config.py` (ledger description);
  `docs/reference/cognition-toml.md` + schema regenerated (`tools/reference.py`).
- [x] Deterministic validation (local, macOS, 2026-12-06): `tests/test_world_day_budget.py` 10 passed — third call of
  day D refused naming `calls_per_world_day`, spent 2, ceiling 2, reaching neither recorder (cassette 3 entries) nor
  backend; day D+1 allowed; tokens reserved then charged (240 charged, a concurrent over-reservation refused);
  `world_time_unknown` for a missing instant or instance, and no effect with ceilings unset; the same instants at wall
  steps 0 s, 3 600 s and 172 800 s give identical refusals; world instances do not share a day while wall windows
  still count both; a consult and summaries share the ceiling; the SQLite ledger keeps the day across a restart; the
  current day's rows outlive wall pruning; a schema-1 ledger is renamed to `.schema1` byte-identical, an empty
  schema-2 ledger replaces it, one line names both files and the reset, and a second start reports nothing and keeps
  the new spend; an existing `.schema1` (and `.schema1.2`) is never overwritten, the next free `.schema1.3` is used; a
  newer-schema ledger is refused by name and left untouched; a real `lm-summarise` 12-day stream charges every summary in its pass's world day and instance and
  a ceiling of 1 leaves exactly one call per charged day. `tests/test_controller_seat.py::
  test_a_world_day_ceiling_hands_a_hosted_seat_back_and_it_consults_again_the_next_world_day` passed: outcomes
  `chose, budget, chose`, failure `(budget, calls_per_world_day)`, `leave` sent, cassette 2 entries; record then
  replay give equal decision logs. Parity (A-1): test_budget, test_ledger_prune, test_assisted_host,
  test_lm_summarise(_replay), test_config_router, test_controller_* (except the two real-server files),
  test_record_replay, test_retention_host, test_home_cassettes, test_memory_summarizers, test_schema_fallback,
  test_supervised, test_milestone_d_replay, test_reference, test_structural_isolation: 288 passed, 1 skipped
  (pre-existing skip), unchanged. `test_controller_server.py` and `test_controller_resilience.py` need the built
  `mineworld` binary and were not run locally: INCONCLUSIVE locally, CI on the exact head decides. ruff check,
  ruff format --check and strict pyright on every touched file: clean. Goldens and adjacent suites
  (test_home_golden, test_retention_policies, test_retention_size, test_leave_early): 51 passed; test_ac10's
  8 tests errored with `FileNotFoundError` for the unbuilt `mineworld` binary (INCONCLUSIVE locally, CI decides).
- [x] Planted mutations (each applied alone, the two test files run, the source restored by the script):
  M1 world day computed from the wall clock — CAUGHT (7 failed); M2 the retention host builds the pass's gateway
  without the world instant — CAUGHT (1 failed); M3 the summary gateway drops the instant — CAUGHT (2 failed);
  M4 prune by wall age only — CAUGHT (1 failed); M5 the world-day reservation not held — CAUGHT (6 failed); M6 the
  seat consults without the instant — CAUGHT (1 failed); M7 the world-day refusal ignored — CAUGHT (8 failed).
  After the D-MA3a-2 revision (test_world_day_budget.py, 12 tests): M8 the old ledger deleted instead of renamed —
  CAUGHT (2 failed); M9 an earlier `.schema1` overwritten — CAUGHT (1 failed); M10 no report line — CAUGHT (2 failed).
  Coordinator's mutation on ce1552ee, `WORLD_DAY_S = 86400 * 2`, was caught by the token-reservation test alone, so the
  day boundary was weakly pinned. Added `test_the_world_day_boundary_is_at_86_400_world_seconds_for_both_ceilings`,
  parametrized over `calls_per_world_day = 1` and `tokens_per_world_day = 100`: world seconds 86 399 and 86 400 are
  both allowed and charged to days 0 and 1, and 86 401 is refused on day 1. Under the mutant, both parameters fail and so
  does the reservation test: 3 failed, 11 passed. Unmutated: 14 passed.
  Merge with #716 (the refusal notice and `budget_refusals`): `gateway.py` conflicted and was resolved so that a
  world-day refusal prints like a wall one (`world_day_notice`, once per seat and ceiling per world day;
  `world_time_unknown` once per seat), the line naming the world day, the world and the `[budgets]` key. New test
  `test_budget.py::test_a_world_day_refusal_is_said_once_per_seat_ceiling_and_world_day_with_its_key`; the seat
  test now asserts `budget_refusals == 1`. `BudgetPolicy`'s paid defaults unchanged (#716's pin passes). Mutations:
  M11 world-day refusal prints nothing — CAUGHT; M12 the notice repeated on every refusal — CAUGHT; M1 and M7
  re-run on the merged code — CAUGHT (10 and 11 failed). Touched suites: 170 passed.
- [x] LLM logic review (implementer's own pass; the red team reviews the PR): order matches §3 (wall pre-check
  first, then world day, then the timeout); unset ceilings return before any ledger read; the day is computed only
  from the caller's `world_at`; every charge path (completed, failed, timeout, cancellation) carries the day; every
  reservation is released with the day it was held under; the refusal is reproducible from the request sequence
  and the world instants. Technical debt and size: `budget.py` 236 → 437 lines (one concept: ceilings and their
  ledger; below the 500-line review trigger), no new function over 50 lines, no new coupling (memory already imported
  the gateway). `seat.py` 802 → 811 lines: it was already past the 800-line warning before this PR (existing debt);
  the growth is the per-consult `ask` closure that replaced the `_ask` method, and it is not split here. No kernel, server,
  protocol, SDK or client file touched.

**C-a3 — docs.**
- [x] Implementation: cognition README **Budgets** paragraph; trial-a Check 10 note (world-day ceilings off by default,
  how a refusal shows, an old ledger is set aside with one line); ARC-57 dated note (2026-12-06, MA-3a).
- [x] Validation: `python3 scripts/check_decision_ids.py` — "278 decision ids, all distinct; index current";
  `test_reference.py` passed against the regenerated reference.
- N/A LLM code review beyond the docs (§5 C-a3).

## 12. MA-3b ledger (implementation, 2026-12-06)

### 12.1 Bounded discoveries and interpretations (resolved within the contract)

- **D-MA3b-1 · `hello.stride`.** The prompt's walking estimate (`Situation.of(stride_s=…)`, `ways.estimate`) needs the
  world seconds between two of a seat's strides; hosted it is the time scale, in `run` it is `--stride`. `hello` carries
  it as `stride` (one field inside §4.2's own new frame; no existing contract changes).
- **D-MA3b-2 · `answer.result`.** §4.2 says "the action answer (Accepted or the refusal)". It is a tagged union reusing
  the server's frames: `{t: "result", action_id, result: ActionResult}` (the `result` frame without its token) or
  `{t: "refused", code: RefusalCode, detail}`. `run` refuses as the server does: an undecodable payload
  `malformed_frame`, an actor other than the seat's person `actor_not_observer`, a System fault `dispatch_failed`
  (counted in `faults`, as today).
- **D-MA3b-3 · what a seat holds between steps.** Beyond its memory home, a seat holds a waiting trigger, its greetings,
  how it last felt, its last `upcoming` ask and whether it walks. A new process would lose them and a resumed run could
  differ from an uninterrupted one (A-8). `LockstepSeat` writes them to `<store>/<seat>.lockstep.json` after every step
  and, as a checkpoint naming the step's instant, before each consult, keyed by world instance and home cursor.
  **Revised after red team 751 R1:** the first version set a mismatching file aside with one stderr line and resumed
  with nothing held, a silent history change on exactly the stop a resume is for. Now a home with a cursor whose file is
  missing, unreadable, of another world or of another cursor is refused by name (`SeatStateUnavailable`, a `fatal`), and
  so is a resume that does not step again the instant a consult was stopped at; a model failure before a consult (the
  designed `fatal`) resumes at that instant and consults the same trigger. `Greetings.snapshot/restored` and `Pending.peek/take_waiting` are additive helpers.
- **D-MA3b-4 · no breaker in lockstep.** The circuit breaker's state is wall time (cooldown); in lockstep it would let
  wall time decide a handback. Transport failures never reach the consult (rule 3), so the breaker is not kept there.
- **D-MA3b-5 · the walk.** The SDK `Pacer` is a wall-clock task loop; lockstep applies its rule directly: after an
  accepted `walk-to`, one `walk-step` per step while the step's observation shows the seat's own `walking` record, at
  the run's stride (the same cadence `run` gives a walking rule seat).
- **D-MA3b-6 · `embellish`.** Audited: `compress.model_summarizer.embellish` has no caller on any seat path and no
  configuration key enables it (`grep -rn embellish src/`), so there is nothing for `--lockstep` to refuse; the rule
  is recorded in ARC-383 and holds structurally. N/A as a code change.
- **D-MA3b-7 · H2 cannot arise with this kernel.** `WorldView::defer` refuses `at <= now` (`DeferralNotInTheFuture`),
  `start_process` and `reschedule_process` refuse an end `<= now` (`ProcessEndNotInTheFuture`). A dispatch at `t`
  therefore never leaves work due at or before `t`, and two submits at one instant cannot meet `ScheduledWorkDue`.
  The per-submit `advance_to(t)` is kept (it is what the hosted host does and costs nothing). A-4b is shown two ways:
  a unit test of `lockstep::step` with a recording host (advance to `t` before every submit, never to another instant;
  the mutation "drop the per-submit advance" fails it), and a real run in which two submits at one instant both
  dispatch. The design's mutation "must fail with `ScheduledWorkDue`" is not reproducible against the real kernel:
  reported to the coordinator, no frozen invariant touched.
- **D-MA3b-8 · the `decisions` listing.** QS24-12's listing text changes (`… unless run --cognition hosts it in
  lockstep`, as §4.2 asks); the run header without `--cognition` is unchanged. Trial-a Check 9's expected listing text
  is updated accordingly; its run header line is not.
- **D-MA3b-9 · shared consult inputs.** The hosted `SeatRunner._consult_once` input assembly moved, unchanged, into
  `controller/consult_inputs.prepare`, used by both seats, so the lockstep seat does not duplicate it.
- **D-MA3b-10 · the hello wait.** `HELLO_PATIENCE` is 120 s, overridable by `MINEWORLD_COGNITION_HELLO_S` (an operator
  with a slow model server; the hang test uses 3 s).

### 12.2 Commits

Mapping to the plan: C-b1..C-b3 landed as one commit (`40bdccb6f`: the frames, the child and the host loop only
compile together); C-b4 `74ddbf445`; C-b6 `bf6aec930`; C-b5 `1e8e5bc41` + `8a32b3194`. All local runs below are on
macOS (arm64), per-lane target `_targets/ma-3b`, through `cast-slots/with-slot.sh`; logs under
`_evidence/ma-3b/`. CI on the exact PR head is the gate; Linux and Windows are covered only there.

**C-b1..C-b3 — frames, supervision, host loop.**
- [x] Implementation: `tools/cli/src/lockstep/{frames,child,hearing,mod}.rs`, `tools/cli/src/run.rs` (flags, external
  seats, `Begun::advance_to/dispatch` feeding the hearing fold, handback at the same instant), `run/host.rs`
  (`lockstep::Host` for the run: advance, observe, actor check, allocate, dispatch), `decisions.rs` (listing text),
  `main.rs` (`--cognition` + `-- CMD`), `cognition/decision/src/resolve.rs` (`clause_with`, additive),
  `sdk/python/src/mineworld_sdk/wire/lockstep.py`, goldens `tools/cli/tests/lockstep_frames/`, ARC-383 + index,
  `scripts/ci_layer.py`/`ci_python_shard.py` (the ignored stub tests run in the `python` layer).
- [x] Validation: `cargo clippy -p mineworld-cli -p mineworld-decision --tests -D warnings` clean; unit
  `cargo test --bin mineworld lockstep` 5 passed (golden round trip, unknown field/kind, version, out of turn / other
  seat / fifth submit, step ordering); `cargo test -p mineworld-decision` 19 passed; `--test lockstep_run
  --include-ignored` 11 passed in 26 s (refusals ×3; clean run, header, 5 760 steps, two runs byte-identical; latency
  1 s + stall 2 s vs none identical (A-3, stub); two submits at one instant both dispatch, in order (A-4b); handback
  requests only at handed-back instants; the child is shown exactly `mineworld perceived`'s prefix; impostor refused
  `actor_not_observer` and nothing dispatched; home ahead of the save refused; dies / garbage / five submits / fatal /
  hello hang each named and the save resumes without the child (A-7)). SDK `test_lockstep_frames.py` 14 passed.
- [x] Mutations (each alone, `_evidence/ma-3b/rust-mutants.sh`, round2.log): RM1 drop per-submit advance — CAUGHT
  (unit); RM2 deliver every fact — CAUGHT; RM3 step external seats on the lattice only — CAUGHT; RM4 ignore handback
  — CAUGHT; RM5 no actor check — CAUGHT; RM6 submit cap unchecked — CAUGHT; RM7 home-ahead unchecked — CAUGHT; RM8
  advance past the step's instant — CAUGHT. Not run: a mutant that drops the hello timeout (it would hang the test).
- [x] Review: no kernel, server, contracts, protocol or System Pack file touched; the child proposes, `run` allocates
  and dispatches through the same authority path; `run.rs` 690 → 786 lines (the host moved to `run/host.rs` to stay
  under the 800 warning); no function over ~60 lines added. See D-MA3b-7 for H2.

**C-b4 — cognition lockstep entry.**
- [x] Implementation: `__main__.py --lockstep`, `controller/lockstep.py` (`LockstepSeat`), `controller/lockstep_host.py`
  (exchange, `StdioChannel`), `controller/consult_inputs.py` (shared with `SeatRunner`, unchanged behaviour),
  `gateway.py` (`Lockstep` rule in the shared `Budget`: wall ceilings wait, failures resent then `ModelUnavailable`),
  `config.py` (`lockstep_attempts`), `triggers.py` (`Pending.peek/take_waiting`, `Greetings.snapshot/restored`),
  reference regenerated.
- [x] Validation: `test_lockstep_gateway.py` 5 passed (wall ceiling waits; failure twice then completion: identical
  request ×3, one cassette entry; unavailable after attempts; world-day still refuses; no rule = unchanged);
  `test_lockstep_seat.py` 12 passed (hello/ready/bye and resumed cursor; world-day refusal hands back, a choice does
  not; no deadline with a model slower than `consult_deadline_s`; a model unavailable is `fatal`; version, unknown seat,
  malformed, out of turn, closed input each `fatal` by name; invalid answers recorded and replayed to the same
  fallback; the summarize gateway shares the rule; an answer's facts are absorbed). ruff, ruff format, strict pyright
  clean on every touched file. `test_reference.py` 9 passed.
- [x] Mutations: PM1 wall refusal returned — CAUGHT; PM2 failure not retried — CAUGHT (4); PM3 deadline applied —
  CAUGHT; PM4 budget not handed back — CAUGHT; PM5 turn unchecked — CAUGHT; PM6 version unchecked — CAUGHT; PM7 answer
  facts not absorbed — first SURVIVED, test added, then CAUGHT.
- [x] Review: hosted path unchanged (`SeatRunner` only calls the extracted `prepare` and `layer_policies`);
  `seat.py` 864 → 833 lines. New `lockstep.py` 512 lines (one concept; reviewed, not split).

**C-b5 — end to end, record and replay.**
- [x] Implementation: `tests/lockstep_cognition.py` (shipped entry + scripted model `replies`), `tests/test_lockstep_run.py`.
- [x] Validation (py-e2e-4.log, 4 passed in 153 s): (i)/A-4 record then replay — identical `facts`, `journal`,
  `sealed` tables and fingerprint; decision logs identical apart from `world_instance` (measured: the only differing
  field; no wall field exists in a decision record); (ii) `mineworld replay` of the save passes with no child;
  (iii)/A-8 2 + 1 days equals 3 days, home marker unchanged, decision logs equal; (iv)/A-5 an `acted` consult whose
  `said` events include a `spoke` fact caused by a request; (v) every fact in the home is in `mineworld perceived`
  for Alice; (vi) a world-day ceiling of 1 refuses `calls_per_world_day`, hands back, and two runs are identical;
  A-3 with real cognition: model delay 1 s/call + 2 s stall every 97th read vs none — identical history and decisions.
- [x] Mutations: PM8 the seat state not restored — CAUGHT by A-8 (decision logs differ at consult 25); PM9 budget not a
  handback — CAUGHT by (vi).
- **Measured speed** (scripted recorded cognition, debug binary, macOS, loaded machine): 2 world days in 10.0–10.8 s
  wall, 3 days in 15.7 s, i.e. about **11–12 world-days per wall minute** (§4.8 computed nothing for a zero-latency
  model; with ~10 s per real call its estimate is the consult time). **Triggers per seat-day measured**: Alice had 9
  consults on the first (partial) world day and 15 on the second: about 12–15 per seat-day on Market Town, under
  §9.1's research example of 48.

**R1 — red team 751 (seat state at the cursor), N1, N2.**
- [x] Implementation: `lockstep.py` (`SeatStateUnavailable`, pre-consult checkpoint with `checkpoint_at`, resume instant
  check, and on resume instants the stopped process already served are answered `done` unchanged, since `run` resumes
  from its save's last journaled instant); ARC-383 "Stopping and resuming" (N1: every model call is bounded and retried, only the child can hang; Ctrl-C
  or kill ends `run` and its child; the save resumes); `lockstep_cognition.py --fail-from N`.
- [x] Validation: `test_lockstep_seat.py` 16 passed (state file deleted, one step behind, unreadable: each `fatal` naming
  the cursor; a stop before a consult refused when resumed at another instant, and at the same instant consults the same
  trigger; a served instant bringing unabsorbed facts refused; served instants skipped). e2e (round5.log): 5 passed
  in 189 s, among them `test_a_model_that_fails_stops_the_run_and_the_resume_continues_the_same_history` (the model
  times out from its 5th call, the run stops `fatal` naming `ModelUnavailable`, the resume with a working model gives
  the same facts/journal/sealed tables and decision logs as an uninterrupted 2-day run).
- [x] Mutations: MR1 silent restore — CAUGHT (3); MR2 no pre-consult checkpoint — CAUGHT; MR3 resume instant unchecked
  — CAUGHT; MR4 a served instant with unabsorbed facts skipped — CAUGHT; MR5 served instants not skipped — CAUGHT;
  PM10 (the red team's: no state file written) — CAUGHT by both resume e2e tests, now as a named
  `SeatStateUnavailable` refusal instead of a silent divergence.
- **Q1 (red team 751, re-check):** the checkpoint is written after the instant's stride. Two gaps closed:
  (a) `run` resumed at `now + 1` when the save's head was a request, so a step stopped after its stride's `walk-step`
  (or any submit) was never stepped again and the resume was refused; now, when the head request is an external
  seat's, `run` steps that seat's instant again (`run.rs`, `head_actor`; no change without `--cognition`, and no two
  seats share an instant). (b) Stepping the checkpoint instant again skips the stride, which is journaled already.
  Tests: `test_a_stop_before_a_consult_on_a_walking_instant_takes_the_stride_once` (walk-step submitted, model fails;
  the resume sends no second walk-step and consults the trigger); `lockstep_run::a_step_stopped_after_a_submit_is_
  stepped_again_on_resume`. Mutants: MR6 stride re-run at the checkpoint — CAUGHT; RM9 head instant not stepped again —
  CAUGHT. Local: seat tests 17 passed; `lockstep_run --ignored` 12 passed; `--test run --test run_restart` 7 passed;
  e2e 5 passed (round6.log); clippy clean.
- **Coordinator's mutant (another world accepted):** dropping the world-instance comparison in `_restore` survived
  all lockstep tests. `test_a_home_whose_seat_state_is_not_at_its_cursor_is_refused_by_name` now has one case per
  refusal R1 names (deleted, one step behind, unreadable, another world at the same cursor), each requiring
  `SeatStateUnavailable: seat alice:` and the file's path in the reason. The mutant is CAUGHT (1 failed, 17 passed).
- N2 (debt, recorded): `run.rs` is 790 lines, at the 800-line warning. The next `run` feature moves the lockstep
  branch of the round loop out of `run.rs` (into `run/host.rs` or `lockstep/`) before adding to it.

**C-b6 — docs.**
- [x] README "Headless research runs"; MODULE_SPEC QS24-12 amended under `--cognition`; `docs/reference/cli.md`
  regenerated; trial-a Check 9 listing text and new Check 11 (English and its mirror).
- N/A code review beyond docs. The optional live local-model run was not made (operator approval only).
