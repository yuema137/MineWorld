# PR LT-e: round-snapshot lockstep — 30–100 LM people consulted concurrently and reproducibly

## DESIGN FROZEN

**Design revision:** r2, 2026-12-13. That is r1 (head `68c309a83`), which the red team passed with nits
(`_reviews/838-20261213.md`: "Verdict: PASS-WITH-NITS. One required amendment, R1"), with R1, N1–N4 and the case-E
test folded in. The changes are listed below.

**Approved by / evidence:** the operator, 2026-12-13, relayed by the coordinator: "全部照建议，审过即定稿"
("everything as recommended; finalise once reviewed"). Every question of §11 was answered as recommended:

| Question | Ruling |
| --- | --- |
| Q-LTe-1 | (A) Retries go to a separate wall-clock file, `transport.jsonl`. It is excluded from P-6/P-6b's identity set and read by the meter, and P-6b's text is read accordingly |
| Q-LTe-2 | (A) F-LTe-3 is fixed in both modes: failed attempts are charged to the wall windows only (red team N4) |
| Q-LTe-3 | (A) Case E is refused by name, and a graceful Ctrl-C makes it unreachable for an operator stop |
| Q-LTe-4 | (A) Supersession is checked at dispatch, against the facts the `act` frame delivers |
| Q-LTe-5 | (A) At a shared instant, in-process consults run first, then external acts in π_n order |
| Q-LTe-6 | (A) Implementation starts after RP-a and RP-b1 merge (LDL and CC-b already prerequisites) |
| Q-LTe-7 | (A) `max_parallel_consults` defaults to 8. H4's values come from the D-LTe-13 rule, with the tier read at H4-0 and written into the manifest |
| Q-LTe-8 | (A) A non-retryable transport failure is `fatal` in round mode |
| Q-LTe-9 | One Opus implementer in one worktree. The red team reviews e1 before e2 starts |

**Implementation base:** `origin/main` with RP-a, RP-b1, CC-b (#819) and LDL merged. The exact commit is recorded in
the handoff.
**Execution contract:** §13.
**Lifecycle:** FROZEN.
- **Frozen:** scope (§1), D-LTe-1 … D-LTe-13, G-1 … G-9 (§5), the commit plan (§7), the tests and mutants (§8).
- **Writable:** progress, evidence and bounded discoveries, in §14.

**Revision r2 (2026-12-13), on the red-team review `_reviews/838-20261213.md`:**
- **R1 (required):** D-LTe-10's shared-instant resume is now a **required amendment to RP-b1's N1 rule**, not a note.
  - RP-b1's pending set becomes the addressed facts at S − 1, plus the addressed facts at S that are ordered before the
    head position.
  - A kill test runs between two acts at one shared instant, around an addressed line.
  - The amendment is recorded in both directions: here (§12 and e5) and in `pr-research-parity.md` §14.
  - The RP-b1 session has been told and may already cover it as its D-b-5. Whichever of RP-b1 and LT-e merges second
    implements it, if the other has not.
- **N1:** round mode refuses at start a process-wide world-day ceiling (D-LTe-11), with mutant M-LTe-7.
- **N2:** phase A cannot write to the memory home: the home is guarded read-only between the serialized absorb and
  `decided` (D-LTe-4), with mutant M-LTe-8.
- **N3:** a 500, 502 or 504 is priced like a timeout. Only 429, 529 and 503 are charged 0 (D-LTe-7).
- **N4:** F-LTe-3 is fixed in sequential mode too (Q-LTe-2 (A); e3).
- **Case E:** a forced-window test uses a fault hook between the host's commit and the child's WAL write (e5).

**Effort:** `research-use`, Step LT (`pr-large-towns.md`, DESIGN FROZEN r4, PR #827). This is the short PR design that
§4.8 of that step requires ("LT-e … gets a short PR design that implements the frozen decision … reviewed and frozen
before its implementation session"). It implements D-LT-8 (§4.8 rules 1–9) and nothing beyond it, except where §2 found
a defect the frozen rules depend on; each such point is an operator question in §11, never a silent change.

**Requested by:** the coordinator, 2026-12-13: experiment wall time is now the bottleneck, and 30–100 LM people must be
consulted concurrently and reproducibly.

**Base audited:** `origin/main @ ce6b9dec0` (after #828, the parity design freeze). Worktree
`/Users/yuema137/mineworld-worktrees/design-lt-e`, branch `docs/pr-design-lt-e-lockstep`.

**Binding documents (read in full for this design):**
- `pr-large-towns.md` §4.8 (rules 1–9), §7.3, §7.5 (P-3, P-6, P-6b, P-7, P-9), §10.4, §10.5 (M-9 … M-18, M-21), §14,
  §14.1 (I-LT-1 … I-LT-9).
- `pr-research-parity.md` (FROZEN: RP-a, RP-b1): §4.5 hosts (D-RP-5), §5.2 reply consults (D-RP-9), Q-RP-9 (`--stride`
  → `--step`, default 30, lockstep external seats only), §9 in-flight table (#819, #825 rows).
- `pr-conversation-closings.md` (CC-b, merged as #819), `pr-lm-daily-life.md` (LDL, design merged as #825; not yet
  implemented), `pr-haiku-backend.md` (#826, FROZEN; HB-a open as #829): D-H-5 (charging), D-H-7 (meter, US$190 stop).
- `docs/decisions/ARC-383.md` (lockstep), `ARC-341.md` (`--stride`, seat cap), `ARC-58` (cassettes), `ARC-57`
  (budgets).
- `CLAUDE.md`, `docs/ENGINEERING_STANDARDS.md`, the structured-coding PR-design and test/CI rules.

---

## 0. Short answer

1. **Mode.** `mineworld run --cognition --lockstep round` (default `sequential`, unchanged). Each round *n* of `--step`
   world seconds (30 by default, Q-RP-9) starts at `T_n = genesis + n·step`. The host sends one `round` frame with every
   external seat's observation and perceived facts at `T_n`. The child decides every seat concurrently on that
   snapshot (phase A), answers `decided`, and then the host dispatches seat by seat in a seeded permutation π_n at
   instants inside the round (phase B). Only the world-refusal re-ask is made in phase B, on the newest situation.
2. **Concurrency.** Phase A runs at most `max_parallel_consults` seats at once (default 8). A per-provider table
   (D-LTe-13) bounds it by the account's request and token limits. A 429 pauses that backend for every seat at once
   (honouring `Retry-After`), so 8 concurrent calls never become a retry storm. The round's wall time is the slowest
   seat's phase A, so C = 8 already gives ≥ 98 % of the gain of unbounded concurrency at Larkfield's call rates (D-LTe-12).
3. **Determinism.** History, the cassette, the decision and controller logs and every `lockstep.json` are a function of
   (pack, seed, flags, answers). Completion order cannot reach them: decisions wait for the whole round, shared state
   touched in phase A is either per seat or serialized in roster order, records are buffered and written in a canonical
   order, and π_n comes from `(seed, n)` alone through the repository's existing SplitMix64 mixer with its own salt.
   Transport failures are retried below the consult, uncounted by every world-facing budget, and never fall back.
4. **Replay and resume.** The cassette replays a round-mode run exactly. The resumable unit is the round, and a round
   write-ahead file (the "round WAL") makes resume re-dispatch stored decisions instead of re-asking the model. Every
   resume case is covered by name, including one that cannot be continued exactly (a kill inside a single SQLite commit
   window), which is refused by name. A graceful stop on Ctrl-C makes that case unreachable for an operator stop.
5. **Two defects found** that the frozen rules depend on, both raised (§2, §11) and both ruled:
   - **F-LTe-3:** today's lockstep charges every failed attempt to the per-seat **world-day** call ledger
     (`gateway.py` `_once`), so a transport failure can later cause a `budget` refusal and a handback. A wall-clock
     event then reaches history, against `ARC-383`'s own rule. LT-e fixes it in **both** modes (Q-LTe-2 (A)).
   - **F-LTe-8:** P-6b requires byte-identical controller logs across two runs with different failure seeds *and*
     "the retries counted in the controller log". Both cannot hold. The retries go to a separate wall-clock record
     file, `transport.jsonl`, that is excluded from P-6b's identity set and read by the meter (Q-LTe-1 (A), I-LT-9).
6. **Commits:** e1 decision record and frames v2 → e2 host round loop and π_n → e3 gateway transport rule, meter
   record, ledger fix → e4 child round driver and canonical files → e5 round WAL and resume → e6 integration tests,
   mode comparison and evidence. No paid model call anywhere (I-LT-9). The P-3/P-6/P-6b/P-9 runs at 100 seats are
   LT-f's; LT-e proves the same properties at 6–12 seats.

---

## 1. Scope

### 1.1 In scope (from §4.8 rules 1–9 and the §14 contract)
- The `--lockstep round|sequential` flag, `LOCKSTEP_VERSION` 2 frames, the round loop in `run`, π_n, the instants and
  the round-mode lift of the `ARC-341` seat cap.
- The child's round driver: phase A in parallel, phase B in π_n order, re-ask placement, canonical file order.
- The round-mode transport rule: uncounted retries, `transport_patience_s`, per-backend rate-limit pause, the retried
  timeout charge to the meter (N5, I-LT-9).
- Round resume (rule 7), including the re-proof over shared instants that rule 8 requires.
- The decision record `ARC-383` amendment and the `ARC-341` round-mode amendment.
- Tests and mutants M-9 … M-18 at integration scale, plus the new ones in §8.

### 1.2 Non-goals (unchanged)
- Sequential mode: no behaviour change, except the F-LTe-3 fix ruled under Q-LTe-2 (A). That fix is visible only under
  transport failures.
- Hosted seats (`SeatRunner`, the server, both clients): untouched. Round mode exists only in `run --cognition`.
- The kernel (I-LT-1), every System Pack, world content, goldens of existing worlds.
- Across-run parallelism (D-LT-8 option (a)) needs no code and is not part of this PR.
- Options (b)–(d) of §4.8 (speculation, Time Warp, locality lookahead) stay declined.
- Adaptive concurrency (AIMD on 429s) is declined as premature (D-LTe-13): a fixed cap plus a shared pause is enough at the
  measured call rates. It is revisited only if H4-0 records a 429 share above 5 %.
- Scale gates P-1 … P-11: LT-f's.

---

## 2. Audit (repository truth at `ce6b9dec0`)

| ID | Finding | Evidence | Consequence for LT-e |
| --- | --- | --- | --- |
| F-LTe-1 | One step is in flight at a time and frames carry no ids: `step` → `submit`* → `answer` → `done`. `Awaiting` enforces the turn | `tools/cli/src/lockstep/frames.rs` l.1–23, `mod.rs` `step()` l.245–290 | Round mode needs new frames (`round`, `decided`, `act`); `step()`'s submit loop is reused verbatim for `act` |
| F-LTe-2 | `run` interleaves every seat in one loop at `genesis + k + round·stride`, seat cap `stride − 1`; an external seat is stepped at every stride instant (Q-MA3b-1) | `tools/cli/src/run.rs` l.233–296, l.117–126 | RP-a rewrites this loop (rounds only for external seats, `--step`). LT-e's round loop must be written against RP-a's merged loop (Q-LTe-6) |
| F-LTe-3 | **Defect.** In lockstep a failed attempt is retried below the consult (`Lockstep`, `attempts` = `lockstep_attempts`, default 3), but `_once` charges the failure to the ledger **with its world day** (`charge(..., calls=answer.requests, day=day)`), and `precheck_world_day` counts those calls | `cognition/lm-controller/src/mineworld_cognition/gateway.py` l.150–175, l.240–247; `budget.py` l.512–537 | A transport failure can later refuse a call `calls_per_world_day` → `budget` → handback. That is a wall-clock event in history, against `ARC-383` ("wall time never changes a decision") and rule 5. Fixed in round mode; Q-LTe-2 for sequential |
| F-LTe-4 | In lockstep, after `lockstep_attempts` failures the gateway raises `ModelUnavailable` → `fatal`; backoff is `backoff_s × failures` with no jitter, no `Retry-After`, no shared pause | `gateway.py` l.84–100, l.160–175; `config.py` l.672–679 | Rule 5 replaces the count with `transport_patience_s` (wall time) and exponential backoff with jitter. A per-backend pause is added for 429s (D-LTe-13) |
| F-LTe-5 | The cassette recorder appends each completion **in completion order** and stamps `meta.recorded_at`, `meta.latency_ms` | `record.py` `RecordingBackend.complete` l.279–305 | Rule 6: a round-buffered recording mode (D-LTe-8) |
| F-LTe-6 | Replay serves the n-th call with a key the n-th entry of that key, in file order | `record.py` l.1–11, `ReplayBackend` l.223–243 | Order across *different* keys is free, so concurrent replay is exact, except for two seats issuing a byte-identical request in one round (D-LTe-9) |
| F-LTe-7 | `consult()` is "a pure function of its input and its dependencies": model calls via `deps.ask`, submits via `deps.submit`, situation refresh via `deps.newest()`. Content and attribution re-asks re-use the shown situation; a `build` semantic failure and a world refusal refresh from `deps.newest()` | `controller/consult.py` l.1–24, l.250–405 (refresh at l.323 and l.366 as #827 cites) | Phase A runs `consult()` unchanged until its **first submit**, which suspends it; phase B resumes it. Every re-ask before the first submit is phase A on the T_n situation, the world-refusal re-ask is phase B (§4.4) |
| F-LTe-8 | **Contradiction in the frozen gate wording.** P-6b: "facts, journal, cassette and logs byte-identical across both runs … the retries counted in the controller log but in no budget" with "a different failure seed each run" | `pr-large-towns.md` §7.5 P-6b | Two runs with different failure patterns have different retry counts, so a log that counts them cannot be byte-identical. Q-LTe-1 |
| F-LTe-9 | `sharing = "home"` puts every seat of a process in one SQLite memory home with one `asyncio.Lock`; an assisted retention pass awaits a model inside its transaction | `controller/homes.py` l.1–11 | Concurrent `absorb` across seats would commit rows in scheduling order. Phase A serializes absorption in roster order before any model call (D-LTe-4) |
| F-LTe-10 | Per-seat budgets: `precheck_world_day` and `Reservations.held_in` are keyed by seat; the in-flight limiter is process-wide FIFO (`max_in_flight`, default 2) | `budget.py` l.456–551 | A seat's phase A is sequential, so per-seat budget decisions are deterministic. `max_in_flight` must be ≥ `max_parallel_consults` or the parallelism silently collapses (D-LTe-13) |
| F-LTe-11 | The seat's between-steps state is `<store>/<seat>.lockstep.json`, written before the consult (`checkpoint_at`) and after the step (`served_through`); a mismatch is refused by name (`SeatStateUnavailable`) | `controller/lockstep.py` l.104–122, l.282–287, l.485–585 | Round mode keeps the per-seat file and adds a round WAL (D-LTe-10) |
| F-LTe-12 | Resume today: `start = head + 1` when the head was a request; if that request's actor is an external seat, `start −= 1` and the instant is stepped again. Exact only for a stop **before** the consult's submit (`checkpoint_at`); no two seats share an instant (`ARC-341`) | `run.rs` l.208–229, l.505–533 | Shared instants (rule 8) need a per-actor rule. D-LTe-10 re-proves resume |
| F-LTe-13 | A counter-based SplitMix64 finalizer already exists and is golden-tested: `mineworld_decision::mix`, `Draw::salted` | `cognition/decision/src/draw.rs` l.1–60 | π_n reuses `mix` with its own salt (reuse policy; no new PRNG) |
| F-LTe-14 | `run.rs` is 841 lines, `lockstep.py` 624, `config.py` 824 | `wc -l` | Already past the ~800 strong warning for `run.rs`. LT-e adds **no** lines to `run.rs` beyond a dispatch to a new `lockstep/round.rs`; the child's driver is a new `controller/lockstep_round.py` |
| F-LTe-15 | The meter is computed outside the code from cassette usage (`spend.py`, by `meta.model`); a failed attempt leaves no cassette entry | `pr-haiku-backend.md` F-7, D-H-7 | A retried timeout must leave a record the meter can read (N5, I-LT-9). §4.7 |

Notes on work in flight:
- **RP-a / RP-b1** (frozen, being implemented) remove `walk-step`, `_stride` and the pacer, rename `--stride` to
  `--step`, and keep external seats stepped at `--step`. LT-e assumes that tree. No walk-step submit exists in round
  mode.
- **LDL** (design merged, not implemented) adds triggers inside the child's step (`reached` re-anchored on the
  disclosed `walking` record, per the parity design §9). Triggers run in phase A per seat, unchanged. LT-e's §10.4
  acceptance runs on a tree with LDL merged (prerequisite in §14 of #827).
- **CC-b** (merged): the guard and its 4-line / 5-consult checkpoints are per seat and per consult, computed in phase A
  on the T_n situation. No change.
- **HB-a** (#829, open): the Anthropic adapter reports `retry_after_s` and `requests_sent`. LT-e uses both and does not
  touch the adapter.

---

## 3. Frozen inputs and how this design meets them

| Frozen item | This design |
| --- | --- |
| Rule 1 round frame | D-LTe-1, D-LTe-2 |
| Rule 2 phase A, `max_parallel_consults` default 8, padding/format re-asks on T_n, `decided` only after all phase-A calls | D-LTe-4, D-LTe-6 |
| Rule 3 π_n from (seed, n), SplitMix64 over `seed ⊕ n`, Fisher–Yates, no controller stream, instants `T_n + 1 + p` or shared | D-LTe-3, D-LTe-2 |
| Rule 4 phase B, ≤ 4 requests, refusal re-ask at t on the newest situation | D-LTe-5 |
| Rule 5 transport retries uncounted, never fall back, patience 1 800 s, retried timeouts charged to the meter | D-LTe-6, D-LTe-7 |
| Rule 6 canonical file order, masked fields | D-LTe-8 |
| Rule 7 resume by round, `round.lockstep.json` | D-LTe-10 |
| Rule 8 version bump, default `sequential`, cap lifted in round mode, resume re-proved over shared instants | D-LTe-1, D-LTe-2, D-LTe-10 |
| Rule 9 preregistration, mode never mixed | D-LTe-11 (mode recorded per session; a resume in another mode refused) |
| I-LT-5 determinism, no wall-clock event in history | §5 |
| I-LT-6 opt-in | `--lockstep` defaults to `sequential`; sequential goldens untouched (§8) |
| I-LT-8 | D-LTe-11 |
| I-LT-9 | D-LTe-7; no paid call in the PR |
| §4.7 (d) / §7.3: round length from the parity cadence | D-LTe-12 re-derives the table: under Q-RP-9 the step stays 30 s |

---

## 4. Design decisions

### D-LTe-1 — Protocol: `LOCKSTEP_VERSION` 2 and the round frames

`hello` gains `mode: "sequential" | "round"` and keeps `stride` renamed `step` by RP-a (whichever name RP-a lands; LT-e
does not rename it again). The child refuses a mode it does not serve by name. Sequential mode's frames are unchanged
in content; only the version number moves, so both sides are re-goldened once.

Round mode adds:

```text
run → cog   round    {n, at: T_n, order: [seat…] (π_n), seats: [{seat, observation, perceived, through}],
                      resume: null | {journaled: {seat: m}}}
cog → run   decided  {n, seats: [{seat, requests: u8}]}          after every listed seat's phase A
run → cog   act      {seat, at: t, observation, perceived, through}   phase B, in π_n order
cog → run   submit   {seat, request}                              0 … MAX_SUBMITS (4) per act, unchanged
run → cog   answer   {seat, result, perceived, through}            unchanged
cog → run   done     {seat, handback}                             unchanged
```

- `round.seats` lists **every** external seat (each is stepped every step, Q-MA3b-1), in roster order. Seats with no
  waiting trigger and no due act finish phase A at once and are answered `requests: 0`.
- `decided.seats[].requests` is the number of requests the seat will submit before its first answer can change its
  mind (its scheduled act, if due, plus its consult's built request). The host uses it only to skip `act` for seats
  with zero, and to cross-check: a seat that submits more than it declared before its first answer stops the run by
  name (`FrameError::Undeclared`).
- `order` is π_n, sent so the child records it in the WAL and refuses an `act` out of that order by name.
- `resume` is set only on the first round of a resumed invocation (D-LTe-10).
- `Awaiting` gains the round turn: after `round`, only `decided` or `fatal`; after `decided`, `act` for the next seat
  in `order` with `requests > 0`; inside an `act`, the existing submit/answer/done turn.
- The Python mirror `mineworld_sdk.wire.lockstep` gains the same models; `tools/cli/tests/lockstep_frames/` gains
  `round.json`, `round-resume.json`, `decided.json`, `act.json`, and the existing files move to version 2.

**Why not keep `step` per seat and add an id field?** The host would then have to multiplex N concurrent exchanges and
the child would choose when each seat's request arrives. Completion order would reach the host. One `round` and one
`decided` keep the host single-threaded and the barrier explicit.

### D-LTe-2 — The host's round loop and the instants

Written in a new `tools/cli/src/lockstep/round.rs`; `run.rs` only selects the loop by mode (F-LTe-14).

```text
for n in first_round..:
    T_n = genesis + n·step                      (T_n ≥ end → stop)
    run every in-process consult at instants ≤ T_n not yet run (RP-a/RP-b1's rules, roster order per instant)
    advance_to(T_n)                             the snapshot S_n = the world after everything at instants ≤ T_n
    send round{n, T_n, π_n, each external seat: observe(seat, T_n), hearing.take(k)}
    receive decided
    for p, seat in enumerate(π_n):
        t = instant(n, p, N)
        run every in-process consult at instants in (previous t, t] … at an instant shared with the act, before it
        if decided[seat].requests > 0 or a resume says it is partial:
            step(cognition, host, seat, t) with an `act` frame         (mod.rs's submit loop, unchanged)
            a handback runs the seat's fallback at t, as today (§4.3 of ARC-383)
    run in-process consults in (last t, T_{n+1})
```

**Instants (rule 3).** With N external seats and step S:
- `N < S`: `instant(n, p) = T_n + 1 + p` (frozen rule).
- `N ≥ S`: `instant(n, p) = T_n + 1 + ⌊p·(S − 1) / N⌋`. Positions are spread over the S − 1 seconds after T_n, so world
  Processes (a walk's per-second strides under RP-a) still interleave with acts. The map is non-decreasing in p, so
  π_n order is the dispatch order; seats at one instant act in π_n order.
- Every phase-B instant lies in `[T_n + 1, T_n + S − 1]`, strictly before T_{n+1}, so rounds never overlap.

**Seat cap (rule 8).** In round mode the `ARC-341` cap (external seats `< step`) is not applied: decisions do not
depend on the instant inside the round. Sequential mode keeps it. The in-process cap (`pace − 1`, RP-a) is unchanged.

**Tie order at a shared instant (Q-LTe-5).** In-process consults (roster order) run before external acts (π_n order)
at the same instant. This is a fixed, recorded order; it matters only for resume (D-LTe-10) and for mixed rule/LM worlds.

**What the host computes.** π_n, the instants and the `resume.journaled` counts. The child never needs the seed.

### D-LTe-3 — π_n: the existing mixer, its own salt

- `π_n = FisherYates(roster order of external seats, j_i = mix(mix(seed ⊕ LOCKSTEP_SALT, n), i) mod (i + 1))` for
  `i = N − 1 … 1`, where `mix` is `mineworld_decision::mix` (SplitMix64's finalizer, golden-tested since S7) and
  `LOCKSTEP_SALT` is a new 64-bit constant ("lockstep" in ASCII, `0x6c6f_636b_7374_6570`).
- This is rule 3's "SplitMix64 over seed ⊕ n driving a Fisher–Yates shuffle", counter-based so that no generator state
  needs persisting: π_n of any round is computable on resume from (seed, n) alone.
- It draws from no controller stream: `Draw::new` uses `RULE_SALT`, and no other caller uses `LOCKSTEP_SALT`. A test
  asserts that a rule seat's decisions over a 2-day run are byte-identical with and without round mode's π_n being
  computed (M-17).
- Modulo bias: `mod (i + 1)` over a 64-bit word has relative bias below 2⁻⁵⁷ for N ≤ 128; stated, not corrected.
- The independent oracle for the test (test rules §25): the expected π for 3 (seed, n, N) triples is computed by a
  short reference in the test file written from the published SplitMix64 finalizer constants and the textbook
  Fisher–Yates loop, not by calling the production function. Properties checked as well: a permutation; equal across
  two computations; different across consecutive n for N ≥ 4 (all of 1 000 rounds, seed 201); position frequencies per
  seat over 10 000 rounds within a χ² bound (p ≥ 0.01).

### D-LTe-4 — Phase A in the child: concurrent decisions on the T_n snapshot

New module `cognition/lm-controller/src/mineworld_cognition/controller/lockstep_round.py` (`RoundDriver`), beside
`lockstep.py`. `LockstepSeat` is split, not copied: its step body becomes three methods used by both modes:

| Method | Sequential `step()` | Round mode |
| --- | --- | --- |
| `take_in(frame)` — `_already_served`, absorb, `_last_line` | at the step | phase A, **serialized in roster order** before any model call |
| `offer(observation)` — scheduled band check, `detect`, guard, `upcoming`, `feeling`, greetings, checkpoint | at the step | phase A, per seat (no shared writes) |
| `decide()` — the waiting trigger's `consult()` up to its first submit | inline | phase A, concurrently, bounded by `max_parallel_consults` |

**Why absorption is serialized.** Under `sharing = "home"` every seat writes one SQLite home (F-LTe-9). Rows committed
in task-scheduling order would make row ids, and any retrieval tie broken by them, depend on completion order.
Absorbing in roster order before the first model call removes that path. It costs no wall time worth measuring: absorb
is local SQLite work. An assisted retention pass (a summarize-tier model call inside absorb) is also serialized; no
Larkfield configuration uses one, and a run that does is still correct, only slower.

**Phase A is read-only on the home (red team N2), enforced, not assumed.** Today retrieval only reads, and
`access`/`access_text`/`access_anchor` and `set_meta` are written only in absorb (`memory/home/view.py`). The guard makes
sure a future write at retrieval (a recency or access-count update) cannot quietly bring completion order back:
- Between the last serialized absorb and `decided`, the round driver puts each held home in a **read-only guard**:
  - `SeatHomes` gains `read_only(home)`, a context manager that sets SQLite's `PRAGMA query_only = ON` on the home's one
    connection and clears it at exit;
  - the home's write entry points (`hold`, `set_meta`, the retention host's transaction) assert that the guard is off.
- Any write attempted in phase A then raises `PhaseAWrite` (`sqlite3.OperationalError` from `query_only`, or the
  assertion), names the seat and the call site, and ends the run `fatal` with no `decided`.
- Phase B lifts the guard for the `act` absorb of each seat in π_n order.
- Mutant M-LTe-8 ("retrieval writes an access row") is caught by the phase-A guard test (e4).

**Suspension at the first submit (the "deferred submit").** `decide()` runs `consult()` with `deps.submit` bound to a
`DeferredSubmit`: the first call records the built request and awaits a future that phase B resolves. When every seat's
task has either finished (no request: `chose`, `budget`, `stale`, `fell_back` before any submit) or is suspended at its
first submit, phase A is over. `consult()` itself is not changed (F-LTe-7).
- **Re-asks in phase A.** Content re-asks (padding, format, truncation, a `refused` finish), the attribution re-ask
  (B2) and the `build` semantic re-ask all happen before the first submit, so they run in phase A. `deps.newest()` in
  phase A returns the T_n observation and the seat's home as absorbed through T_n: the "T_n situation" of rule 2.
  That is what makes M-18 detectable.
- **The scheduled band.** A due scheduled act is a phase-B request evaluated at t (the band is deterministic and
  model-free, and its window test `P ≤ t ≤ P + W` must read the dispatch instant). In phase A the band is only asked
  whether an act will be due, to count `decided.requests`. Its effects are perceived next round, which is the declared
  perception lag of rule 9.
- **Concurrency.** `asyncio.Semaphore(max_parallel_consults)` around each seat's `decide()`, acquired in roster order.
  The gateway's existing process-wide limiter (`max_in_flight`) bounds calls, including summaries (D-LTe-13).
- **The barrier.** The child sends `decided` only after `asyncio.gather` of all seats' phase-A tasks. An exception in
  one task (`CassetteMiss`, `ModelUnavailable` after patience, `ConfigError`) cancels the others and sends `fatal`; no
  `decided` is sent, so no act of the round reaches the world (D-LTe-10 case A).
- **The round WAL** is written before `decided` (D-LTe-10).

### D-LTe-5 — Phase B: dispatch in π_n order, refusal re-ask on the newest situation

For each seat with requests, in `order`, at its `act`:
1. Absorb the `act` frame's perceived facts (the world after every earlier act of the round, F-LTe-1's answer path).
2. Dispatch the due scheduled act, if any, exactly as `_scheduled` does today.
3. Resolve the suspended consult's `DeferredSubmit` with a real submit through the frame exchange. From here
   `consult()` continues as it would in sequential mode:
   - `deps.current()` (supersession) is evaluated now, against `_last_line` including facts absorbed in step 1
     (Q-LTe-4). It is deterministic: those facts are a function of S_n, π_n and earlier seats' decided acts.
   - A world refusal (`rejected` / `unavailable`) leads to the semantic re-ask, whose `deps.newest()` now returns the
     `act` observation at t and the home after step 1: the "newest situation at t" of rule 4. That re-ask's model call
     runs here, sequentially, and its request goes through the same act.
4. `done{handback}` as today. A handback runs the seat's fallback at t, in the host, as today.

`MAX_SUBMITS` (4) applies per act. The decision record gains, in round mode only, `round: {n, at: t, position: p}`; the
consult's `world_at` stays T_n for phase-A calls and is t for a phase-B re-ask. Sequential records are unchanged, so
their goldens hold.

### D-LTe-6 — Transport failures in round mode (rule 5)

The `Lockstep` gateway rule gains a round-mode variant (`RoundTransport`), selected when `hello.mode == "round"`:

| Outcome of an attempt | Round mode |
| --- | --- |
| `Completed` (incl. `finish = "refused"` or `"length"`, and any text that later fails validation) | An answer: returned, recorded, replayed (D-H-5) |
| `Refused` by a wall ceiling (`calls_per_wall_hour`, `tokens_per_wall_day`) | Wait `wall_wait_s`, ask again (unchanged) |
| `Refused` by a world-day ceiling | Returned: `budget` (a function of world days, unchanged) |
| `Failed`: 429, 529, 408/409/425, 5xx, timeout, `queue_timeout`, connection, malformed response | Retried with the **identical request**, below the consult, until success or `transport_patience_s` (default 1 800 s) of wall time has passed since the first failure of this call. Then `ModelUnavailable` → `fatal` → resumable stop |
| `Failed`: `unauthorized`, 400, any other non-retryable status | `fatal` at once, by name. In round mode a configuration error must stop the run, not become a `fell_back` that differs between a run with and without the error (sequential keeps `fell_back`, cause `transport`) |

- **Not counted.** A failed attempt is charged to the ledger's **wall** windows only (`day=None`), so it never touches
  `calls_per_world_day` or `tokens_per_world_day`. This fixes F-LTe-3, and the same one-line change applies to the
  sequential `Lockstep` rule too (Q-LTe-2 (A), red team N4). It never increments the consult's
  `calls`, any layer's count, or `max_calls`, because it never leaves the gateway.
- **Backoff.** `delay = min(ceiling_s, first_s · factor^(k−1)) · (1 + jitter·u)`, with `first_s = 1`, `factor = 2`,
  `ceiling_s = 60`, `jitter = 0.5`, and `u` from `random.Random()` (wall only; nothing records it). A `retry_after_s`
  from the response raises the delay to at least that value.
- **Per-backend pause (rate limits).** A 429 or 529 with or without `Retry-After` sets `paused_until` on that backend
  binding to `now + max(delay, retry_after)`. Every call to that binding waits until then before taking an in-flight
  slot. Eight concurrent seats therefore back off together instead of each hitting the limit again. A pause is wall
  time only.
- **Patience.** `transport_patience_s` is a new `[lockstep]` key (60 … 86 400, default 1 800). `lockstep_attempts`
  keeps governing sequential mode and is ignored in round mode, which the startup line states.
- **What reaches history:** nothing. The completion eventually consumed is the same request's answer, so the cassette
  entry, the consult and every record are the same as in a run without failures. P-6b and the e6 test prove it.

### D-LTe-7 — The meter record (N5, I-LT-9)

- Every retried **timeout** (the attempt reached the backend: `requests_sent` advanced, or the adapter keeps no count)
  appends one line to `<store>/transport.jsonl`:
  `{seat, binding, model, key, reason: "timeout", estimate_tokens_in, max_output_tokens, at_wall}`. The estimate is
  the existing `reservation(request)` input estimate plus `max_output_tokens`, as D-H-7 prices a call without usage.
- **A 500, 502 or 504 is priced like a timeout** (red team N3). The provider may have processed and billed it, and
  over-charging is the safe direction for a hard stop. Its line carries the same bounded estimate, with `reason` set to
  the status.
- Only a **429, 529 or 503** (reliably "not processed") appends a line with `charge: 0`: counted, not priced, so the
  operator still sees the storm.
- A connection error before any request left (`requests_sent` unchanged) is also charged 0. Any other retryable failure
  after the request left is priced like a timeout.
- `transport.jsonl` is a **wall-clock record**, like `meta.latency_ms`: written in completion order, never read by the
  run, excluded from P-6/P-6b's identity set (Q-LTe-1), and read by HB-b's `spend.py`, which adds one bounded estimate
  per `timeout` line to the session total before the US$190 check.
- The P-6b check becomes: meter total = Σ billed usage over cassette entries + Σ bounded estimates over the priced
  lines (timeouts, 500/502/504, and other failures after the request left).
- This PR spends nothing: tests inject failures into the scripted backend.

### D-LTe-8 — Canonical files (rule 6)

A `RoundBuffer` owned by the `RoundDriver` collects, for the current round, every record the child would append:
cassette entries (in `record` mode), decision-log rows, scope-defect and scheduled rows, pass reports, counters, and the
final per-seat `lockstep.json` contents. Each carries the sort key `(phase: A=0/B=1, roster index, ordinal within the
seat)`. After the round's last `done`, the buffer is sorted and appended, each file flushed, and the WAL marked
complete (D-LTe-10).

- **Cassette.** `RecordingBackend` gains a buffered mode: `complete()` returns the completion at once and hands the
  entry to the buffer instead of writing it. The entry's ordinal is the seat's call ordinal, assigned by the seat's
  gateway wrapper (a per-seat counter, not a global one). `meta.recorded_at` and `meta.latency_ms` keep their wall
  values; they are the only masked fields (P-6).
- **Per-seat state files.** Still written at the phase-A checkpoint for crash safety (an atomic replace, as today);
  their final content is written from the buffer at round end. Intermediate writes never change the final bytes.
- **What is not buffered:** `transport.jsonl` (wall record), stderr notices.
- **Why sort by roster index, not π_n.** Rule 6 says so, and it keeps a seat's rows in one place in every round
  regardless of π_n, which makes diffs between modes readable.

### D-LTe-9 — Replay

- Replay is order-free across keys (F-LTe-6), so phase A replays concurrently with exact results.
- **Identical keys across seats.** Two seats issuing a byte-identical request in one round would make "which seat gets
  the n-th entry" depend on completion order. A request embeds the seat's persona and own name, so this does not
  happen in a real pack, but it is not impossible by construction (two seats with identical persona files). The round
  driver keeps a per-round `key → seat` map; a second seat issuing a key the round has already seen from another seat
  stops the run by name (`IdenticalRequests`), with both seats named. A test builds such a pack and asserts the
  refusal.
- `replay` mode is the default for every test of this PR; no test makes a network call.

### D-LTe-10 — Resume (rule 7), re-proved over shared instants

**The round WAL.** `<store>/round.lockstep.json`, written atomically (write, fsync, rename):

```text
{version, world_instance, n, at: T_n, order: π_n, frame_digest: sha256(round frame),
 seats: {seat: {decided: [requests…], calls: [cassette entries of its phase-A calls, in ordinal order],
                answers: [answers received in phase B, in order], phase_b_calls: [entries], done: bool}},
 complete: bool}
```

- Written **before `decided`** with the phase-A outcome, then updated after each `answer` and each phase-B call is
  received and before the next frame is sent, and finally marked `complete` after the canonical append.
- Size: only seats with `requests > 0` or phase-A calls are listed; at λ ≈ 1.1 calls per round that is a few KB.

**Resume cases.** Let h be the save's head instant on resume, and n the round whose window `[T_n, T_n + S)` contains
h (or the round after the last complete WAL).

| Case | Journal | WAL | What happens | Exact? |
| --- | --- | --- | --- | --- |
| A. Killed before `decided` | no act of round n | absent, or round n − 1 complete, or round n without `decided` | Host re-runs round n from T_n. Seats' homes are at their phase-A checkpoint (as `checkpoint_at` today), so `take_in` absorbs nothing new. Phase A re-runs; a WAL with phase-A calls for round n serves those completions first (no re-pay); otherwise the model is asked again | Yes in `replay`; in `record`/live, the re-asked answers become history (the stopped run left no history for them) |
| B. Killed after `decided`, before the first act | no act of round n | round n, not complete | Host re-runs round n. The child serves every seat's phase A from the WAL (no model call; M-11) and answers the same `decided` | Yes |
| C. Killed in phase B between seats | acts of π_n[0..p) | answers for π_n[0..p) | Host sends `round{n, resume: {journaled: {seat: m}}}`, m = the seat's dispatched requests in round n's window, counted from the journal by actor. The child rebuilds every seat's consult by re-running it against the WAL (calls from `calls`/`phase_b_calls`, submits answered from `answers`, nothing sent to the host while WAL answers remain). The host then sends `act` only from position p; acts before p are not re-dispatched | Yes |
| D. Killed inside a seat's phase B, after its answer i was recorded in the WAL | i requests journaled | i answers | As C; that seat's consult continues from its i-th answer: the remaining decided requests, or its refusal re-ask (served from `phase_b_calls` if present, else asked) | Yes in `replay`; in live, a re-ask not yet received is asked again, as A |
| E. Killed between the host's SQLite commit of request i and the child's WAL write of answer i | i requests journaled | i − 1 answers | The answer to request i is not recoverable without re-dispatch. **Refused by name** (`RoundResumeUnavailable`, naming seat, round and request), with the same recovery text as `SeatStateUnavailable` | Refused |

**Why case E is the only gap, and why it is tiny.** The host commits request i and then sends its answer; the child
writes the answer to the WAL before sending anything else. Only the newest journal row can be ahead of the WAL, and
only during one SQLite commit plus one small fsync, with no model call in between (model calls happen after the WAL
write). An operator stop is made graceful (next bullet), so case E needs a crash (power, OOM, SIGKILL) inside that
window. Closing it fully would need the host to store the answer in the same transaction as the journal row, a
persistence change outside this step's scope (I-LT-1 forbids a kernel change; a persistence API change is a public
contract change). Under Q-LTe-3 (A) the operator accepted the refusal. A forced-window test proves it (e5): a
test-only fault hook between the host's commit and the child's WAL write ends both processes, and the resume must stop
with `RoundResumeUnavailable`.

**Graceful stop.** On SIGINT/SIGTERM the host sets a flag and stops at the next seat boundary in phase B, or before
the next `round`. It then sends `bye`; the child appends the canonical buffer for completed seats only if the round is
complete, else leaves the WAL (case C). A second signal stops at once.

**Shared instants (rule 8's re-proof).** Several external seats and in-process consults may share h. The host
reconstructs exactly which work at h is done:
1. The order at any instant is fixed (D-LTe-2): in-process consults in roster order, then external acts in π_n order.
2. Every external act's journal rows carry its seat's person as actor; m per seat is a count by actor inside round n's
   window, independent of how many seats share an instant.
3. The resumed host never re-dispatches a request it can count in the journal (C, D), and it never skips one it cannot
   (it sends `act` for every position ≥ the first seat with `m < decided.requests`).
4. In-process consults at instants inside round n with no journal row (they submitted nothing) are pure functions of
   the world at their instant and leave no state, so re-running them would be harmless. The host skips those at
   instants < h, and those at h ordered before the head actor's consult. It runs the rest.
5. **Required amendment to RP-b1's N1 rule (red team R1).**
   - With shared instants, resume can stop at S = h partway through an instant.
   - RP-b1's pending set, "the addressed facts at S − 1", then misses lines committed **at h itself** before the stop.
     Their replies are due at h + 1 ≥ S.
   - The pending set is therefore: the facts at instant S − 1 that `addressed` accepts, **plus the facts at instant S
     that `addressed` accepts and that were recorded by work ordered before the head position at S** (in the fixed
     order of rule 1).
   - Each such fact gives its in-process seat one reply consult at its line's instant + 1, merged with any lattice
     consult there, exactly as N1 states for S − 1.
   - **Test:** a kill between two external acts at one shared instant h, where the first act's line is addressed to an
     in-process seat. The resumed run must give that seat exactly one reply consult at h + 1, and the history must equal
     the uninterrupted run's.
   - **Ownership:** recorded in both designs (§12 here; `pr-research-parity.md` §14). The RP-b1 session has been told
     and may already cover it as its D-b-5. Whichever of RP-b1 and LT-e merges second implements it and its test, if
     the other has not; LT-e's e5 checks for it and adds it otherwise.

Hence resume at shared instants is exact in cases A–D. The fallback named by rule 8 (stride 120, cap kept) is not
needed. The e5 tests kill at every boundary of a 3-round, 6-seat run with forced shared instants (`--step 4`, so
N ≥ S) and compare with the uninterrupted run.

**Mode on resume.** The child writes `<store>/lockstep.session.json` `{mode, version, step}` at the first `hello`. A
later `hello` with another mode or step is refused by name (I-LT-8, rule 9 (a)).

### D-LTe-11 — Configuration, CLI and records

- `mineworld run --cognition --lockstep round|sequential` (default `sequential`). The run's header line adds
  `lockstep round (π_n seed 201, step 30, parallel 8)`. `round` without `--cognition` is refused by name.
- Cognition config `[lockstep]` table: `max_parallel_consults` (1 … 64, default 8), `transport_patience_s` (60 …
  86 400, default 1 800). The existing top-level `lockstep_attempts` stays for sequential mode.
- Startup check: in round mode, `budgets.max_in_flight < max_parallel_consults` is refused by name ("parallelism would
  silently collapse to max_in_flight"), so the configured concurrency is the real one.
- **Startup check (red team N1): only per-seat world-day ceilings in round mode.**
  - Today `calls_per_world_day` and `tokens_per_world_day` are per seat (F-LTe-10), so a `budget` outcome cannot depend
    on completion order.
  - The check makes that structural. `budget.py` gains `WORLD_DAY_SCOPES`, a table naming each world-day limit's scope:
    `seat` for the two existing limits.
  - Round mode refuses at start, by name, any configured world-day limit whose scope is not `seat`. That covers a
    process-wide or shared ceiling added later. With such a ceiling, *which* seat is refused would depend on which call
    completes first.
  - Mutant M-LTe-7 adds a process-wide `calls_per_world_day` (a scope `process` entry and a ledger sum across seats).
    The startup refusal test catches it, and so does e4's identity test with randomized latency, if the check is also
    removed.
- Decision record: `ARC-383` gains a dated amendment "round mode" (rules 1–9, the protocol, resume cases A–E); `ARC-341`
  gains "the external-seat cap does not apply in round mode". `Q-MA3b-4` is marked revisited with the §7.3
  measurements of #827.
- `lockstep.session.json` is what the prereg checker (M-21) reads for a session's mode.

### D-LTe-12 — Wall time, re-derived from the parity cadence (§4.7 (d), §7.3)

- Under Q-RP-9 external seats step every `--step` = 30 world seconds, so a round is 30 s and there are 2 880 rounds
  per world day. RP-a does not change the LM consult *triggers*' counts per day (LDL's D-LDL-8 counts `go`s, ≈ 3
  `reached` per seat-day), only how soon `reached` fires, so calls per LM seat-day stay 31.6 (LDL projection) to 33.5
  (CC-b Gate 1), upper bound 41.3. The §7.3 table therefore holds with the 30-s round, and is restated with the upper
  bound:

| Run | Calls/day | λ per round | R + F per world day | Round, 30 days, L = 1.0 / 1.7 s | Sequential, 30 days, L = 1.0 / 1.7 s |
| --- | --- | --- | --- | --- | --- |
| 30 people, 31.6/seat-day | 948 | 0.33 | 806 + 62 = 868 | 7.2 h / 12.3 h | 7.9 h / 13.4 h |
| 100 people, 31.6 | 3 160 | 1.10 | 1 919 + 205 = 2 124 | 17.7 h / 30.1 h | 26.3 h / 44.8 h |
| 100 people, 41.3 (upper) | 4 130 | 1.43 | 2 193 + 268 = 2 461 | 20.5 h / 34.9 h | 34.4 h / 58.5 h |

- **Two corrections to the §7.3 model, both measured by P-3:**
  - A round lasts as long as its **slowest** seat's phase A, not one mean call. With k calls, that is E[max of k
    latencies] plus any seat's sequential re-ask depth. At λ ≈ 1.1 most rounds hold 0–2 calls, so the effect is
    small at the median and grows with latency tail. P-3 reports p50/p90 round wall time against k.
  - With C concurrent seats, a burst round with k > C calls takes ⌈k / C⌉ waves. Meal and arrival triggers make burst
    rounds (up to N calls). At 100 seats and C = 8: 3 bursts a day × ≤ 13 waves ≈ 39 L-units against ≈ 2 124, so
    **C = 8 costs ≤ 2 %** against unbounded concurrency; C = 16 costs ≤ 1 %. Raising C buys almost nothing; the
    request limits of D-LTe-13 matter more.
- Across-run parallelism (D-LT-8 (a)) is unchanged and is still the largest gain for H4.

### D-LTe-13 — Concurrency limits per provider, and rate-limit handling

**Demand per process** (100 seats, 31.6 calls/seat-day, L = 1.7 s, from the table): ≈ 3 160 calls per ≈ 1.0 h of wall
per world day, so **≈ 52 requests/min average**; burst rounds reach C × 60 / L ≈ 280 requests/min at C = 8.
Tokens per call: luna ≈ 3 k input / ≈ 110 output (CC-b Gate 1); Haiku ≈ 1.75 × luna's input count (#826 §4).

| Provider (binding) | Limits that bind | `max_parallel_consults` rule | Recommended start | Handling |
| --- | --- | --- | --- | --- |
| OpenAI `gpt-5.6-luna` (`openai_compatible`) | requests/min and tokens/min of the account's tier | C ≤ ⌊0.8 × RPM_limit × L_p50 / (60 × P)⌋, P = concurrent processes | 8 (CC-b and experiments-1 ran luna at `max_in_flight` 2 without 429s at 6–12 seats; 8 is untested and P-3's latency injection does not test it) | 429 → shared pause, `Retry-After`, backoff; never a fallback |
| Anthropic `claude-haiku-5-5` (`anthropic_messages`, HB-a) | requests/min, input tokens/min, output tokens/min of the account's tier (Q-LT-11) | the same RPM rule, and C ≤ ⌊0.8 × ITPM_limit × L_p50 / (60 × P × input tokens per call)⌋ | **Tier-dependent.** If the tier allows ≥ ~1 200 RPM for 4 processes: 8. On a tier near 50 RPM (Q-LT-11's "Tier 1" case): C = 1 per process and 2 processes (the ruling already made) | 429 and 529 → shared pause; `Retry-After` honoured |
| Scripted / replay (tests, P-3, P-6) | none | any | 8 | injected failures exercise every path |

- **The limits are not hard-coded.** They are the account's, read by the operator from the provider console at H4-0
  (Q-LT-11) and written into the session's run manifest with C and P. The values quoted for any tier must come from
  the provider's current published rate-limit page on the day of H4-0, because they change; this design does not
  assert them. Whether cached input tokens count against Anthropic's input-token limit is to be confirmed on that page
  at the same time; the C rule above conservatively counts all input tokens.
- **Why a static cap.** At the demand above, the average is far below any tier that can run H4 at all, and bursts are
  short. A shared pause on 429 plus `Retry-After` spreads a burst without an adaptive controller. AIMD is declined as
  premature (§1.2) and revisited only on a measured 429 share above 5 % at H4-0.
- **Two processes, one key.** Pauses are per process. Concurrent processes on one key coordinate only through the
  provider's 429s; the C rule divides by P for that reason.

---

## 5. Determinism and replay guarantees

Let the inputs of round n be the save's history through T_n, the seed, the flags and the answers (completions) of the
round's calls.

- **G-1 (snapshot).** The `round` frame is a function of the history through T_n: observations are taken after
  `advance_to(T_n)` and after every in-process consult at instants ≤ T_n, and `hearing.take(k)` returns facts in their
  recorded order. Nothing after T_n is in a phase-A input (M-10: every first call's `through ≤` the round frame's
  newest fact).
- **G-2 (per-seat decisions).** A seat's phase A reads only its own home (absorbed in roster order, before any call),
  its own state, its own ledger rows and reservations, and the T_n observation. Calls within a seat are sequential.
  Its outcome is therefore a function of G-1's frame and its answers, whatever the other seats' completion order.
- **G-3 (barrier).** `decided` is sent after every seat's phase A, so no request reaches the world while any phase-A
  call is pending (M-9 dispatches in completion order and is caught by P-6-small).
- **G-4 (dispatch).** π_n and the instants are functions of (seed, n, N, step). Phase B is sequential in that order.
  The world at each act is a function of S_n, π_n and earlier seats' decided requests and their re-asks' answers.
- **G-5 (transport).** No failure outcome reaches a consult, a ledger world-day row, a budget, a record or a fact
  (D-LTe-6). Retries change wall time and `transport.jsonl` only.
- **G-6 (files).** Every appended record is ordered by (phase, roster index, ordinal); the per-seat files' final
  contents are written from the buffer. With `meta.recorded_at`, `meta.latency_ms` masked and `transport.jsonl`
  excluded, every file is byte-identical across runs with the same inputs.
- **G-7 (replay).** A round-mode cassette replayed in `replay` mode gives the same answers to the same keys, so G-1 …
  G-6 give the same history and files, with no backend call (P-7). Identical keys across seats are refused (D-LTe-9).
- **G-8 (resume).** Cases A–D of D-LTe-10 give the uninterrupted run's history and files in `replay`; case E is
  refused by name.
- **G-9 (sequential unchanged).** With `--lockstep sequential`, the host loop, frames' content, gateway rule (except
  the F-LTe-3 fix, Q-LTe-2 (A)), records and goldens are unchanged; only `LOCKSTEP_VERSION` moves. Without transport
  failures, the fix changes nothing.

What round mode deliberately changes, compared with sequential: the perception lag of rule 9 (≤ one step), the
first-mover order (π_n instead of roster offsets), and the instant of a dispatch inside the round. These are
semantics, not nondeterminism, and rule 9's preregistration handles them.

---

## 6. Interfaces touched

| Area | Files | Change |
| --- | --- | --- |
| Host | `tools/cli/src/lockstep/{frames.rs, mod.rs}`, new `tools/cli/src/lockstep/round.rs`, `tools/cli/src/run.rs` (mode switch only), `tools/cli/src/main.rs` (`--lockstep`) | frames v2, round loop, π_n, instants, resume counts, graceful stop |
| SDK mirror | `sdk/python/src/mineworld_sdk/wire/lockstep.py` | frames v2 models |
| Goldens | `tools/cli/tests/lockstep_frames/*.json` | version 2; new round frames |
| Child | `controller/lockstep.py` (split into `take_in`/`offer`/`decide`), new `controller/lockstep_round.py`, `controller/lockstep_host.py` (mode dispatch), `gateway.py` (`RoundTransport`, wall-only failure charge, shared pause), `record.py` (buffered recording), `config.py` (`[lockstep]` table) | §4 |
| Docs | `docs/decisions/ARC-383.md`, `ARC-341.md`, `cognition/lm-controller` reference docs naming lockstep frames | amendments |
| Not touched | kernel, contracts, persistence, every System Pack, the server, clients, `consult.py` | |

---

## 7. Commit plan

Each commit lists implementation, deterministic validation and LLM logic review as separate items (CLAUDE.md §3.1).

### e1 — decision record and frames v2

- **Goal.** Fix the contract before code: the round frames, both mirrors, their goldens, and the `ARC-383`/`ARC-341`
  amendments. Separate so the protocol is reviewed alone.
- **Scope.** `frames.rs`, `wire/lockstep.py`, `tests/lockstep_frames/`, the two decision records. Non-goal: no loop.
- [ ] Implementation: `Round`, `Decided`, `Act` frames; `hello.mode`; `Awaiting` round turns; `FrameError::Undeclared`,
  `OutOfOrder`; `LOCKSTEP_VERSION = 2`; Python models; goldens.
- [ ] Validation: Rust frame tests and Python `test_lockstep_frames` read the **same** golden files; every new turn's
  out-of-turn frame refused by name (negative tests: `act` before `decided`, `act` out of `order`, a fifth submit,
  `decided` naming an unknown seat); a version-1 `ready` refused.
- [ ] Review: no world vocabulary in frames; payloads remain the existing wire encodings.
- **Acceptance.** Both sides decode and re-encode every golden byte for byte; each refusal names the frame and the turn.
- **Boundary.** Docs and protocol only; sequential tests updated only for the version number.

### e2 — host: π_n, instants and the round loop

- **Goal.** `run --cognition --lockstep round` drives a child through rounds; sequential untouched.
- **Scope.** `lockstep/round.rs`, `run.rs` (≤ 10 lines: the mode switch), `main.rs`. Depends on e1 and on RP-a merged.
- [ ] π_n via `mineworld_decision::mix` and `LOCKSTEP_SALT`; `instant(n, p, N, S)`; the round loop of D-LTe-2 with the
  tie order; cap not applied in round mode; journal count by actor in a round window; graceful stop flag.
- [ ] Validation (Rust unit/integration with a scripted `Turns`):
  - π_n against the independent reference (D-LTe-3), permutation and frequency properties (M-16);
  - instants for N < S and N ≥ S, non-decreasing, inside `[T_n + 1, T_n + S − 1]`;
  - the `Recorder` host's call sequence for a 2-round, 3-seat script: `advance T_n`, one `round`, `decided`, acts in
    π_n order, each `advance t` before its submits (extends the existing `a_step_advances_only_to_its_instant…`);
  - sequential: `run.rs` tests and `tools/cli/tests/lockstep_run.rs` pass unchanged (G-9);
  - negative: `--lockstep round` without `--cognition` refused; `round` without `--save` refused (as today).
- [ ] Review: `run.rs` does not grow beyond the switch; no rule moved into the host; the host never reads a decision's
  content.
- **Acceptance.** The scripted host log equals the expected sequence written by hand in the test.

### e3 — gateway: round-mode transport, the meter record, the ledger fix

- **Goal.** Rule 5 and N5 below the consult.
- **Scope.** `gateway.py`, `config.py`, a new small `transport_log.py` (the `transport.jsonl` writer). Independent of
  e2.
- [ ] `RoundTransport`: patience, backoff with jitter, `Retry-After`, per-binding pause; non-retryable → `fatal`;
  failures charged with `day=None`; `transport.jsonl` lines for timeouts (bounded estimate) and for 429/5xx (`charge:
  0`); `[lockstep]` config keys and the `max_in_flight` startup check.
- [ ] Validation (pytest, fake clock):
  - a call failing 429 ×3, timeout ×2, then completing: returns the completion; `transport.jsonl` has 5 lines, 2 priced;
    ledger world-day calls = 1 (M-14's ledger half);
  - patience exhausted → `ModelUnavailable`; a 401 → `fatal` at once;
  - two concurrent seats, one gets 429 with `Retry-After: 7`: the other's next call waits ≥ 7 s on the fake clock;
  - sequential `Lockstep`: the same failing call leaves the world-day call count at 1 (the F-LTe-3 fix, Q-LTe-2 (A)).
    `test_lockstep_gateway.py`'s existing expectations hold otherwise; any assertion that relied on failures being
    charged to the world day is changed, with the ruling cited;
  - pricing: a 500, 502 and 504 each leave a priced line; a 429, 529 and 503 each leave a `charge: 0` line (N3);
  - N1: a policy carrying a world-day limit whose scope is not `seat` is refused in round mode (M-LTe-7).
- [ ] Review: no wall-time value reaches a returned outcome; the meter's file holds no URL, header or key (I-16).
- **Acceptance.** The listed counts and waits, observed, not configured.

### e4 — child: the round driver and canonical files

- **Goal.** Phase A in parallel, phase B in order, records canonical.
- **Scope.** `lockstep.py` split, `lockstep_round.py`, `lockstep_host.py`, `record.py` buffered mode. Depends on e1, e3.
- [ ] `take_in`/`offer`/`decide` split with sequential calling them in today's order; `DeferredSubmit`; roster-order
  absorption; semaphore; barrier; `RoundBuffer` and its sort; buffered cassette; decision record `round` field;
  identical-key guard.
- [ ] Validation (pytest with the scripted backend wrapped by a seeded `LatencyBackend` test helper):
  - 3 runs of a 6-seat, 20-round script with different latency seeds: decision logs, per-seat files and cassette
    byte-identical with the two meta fields masked (M-9, M-15 at small scale);
  - re-ask situations: a padding re-ask's request equals the first request plus the correction and contains no fact
    after T_n; a refusal re-ask's request contains a fact an earlier π_n seat caused in the same round (M-18);
  - `through ≤ T_n` for every first call of every seat (M-10);
  - the identical-key pack is refused by name;
  - N2: a test-only hook that writes an access row during retrieval in phase A ends the run `fatal` with `PhaseAWrite`,
    naming the seat, and sends no `decided` (M-LTe-8);
  - sequential: `test_lockstep_seat.py`, `test_lockstep_closings.py`, `test_lockstep_scheduled.py` unchanged.
- [ ] Review: `consult.py` unchanged; no shared mutable state written in phase A besides the serialized absorb;
  `lockstep.py` shrinks or stays ≤ 650 lines; the new module stays ≤ 500.
- **Acceptance.** File identity across the 3 runs; each mutant above fails its named test when planted.

### e5 — round WAL and resume

- **Goal.** Rule 7 and rule 8's re-proof.
- **Scope.** `lockstep_round.py` (WAL), `round.rs` (resume counts, `round.resume`), `lockstep.session.json`. Depends
  on e2, e4.
- [ ] WAL write points; resume cases A–E; session-mode file and its refusal.
- [ ] Validation: kill-and-resume tests (Rust integration driving the real child with a `replay` cassette, `--step 4`
  so 6 seats share instants): kill at (A) before `decided`, (B) after `decided`, (C) between two seats, (D) inside a
  seat after one answer; each resumed history, fact log, journal and files equal the uninterrupted run's; the `replay`
  cassette proves no re-ask (an extra call would be `exhausted`, M-11).
  - **Case E, forced window:** a test-only fault hook (a `cfg(test)` / environment-gated hook in `round.rs`, never
    compiled into a release build) kills the host and child right after the host's SQLite commit of a request, before
    the child's WAL write of its answer. The resume is refused with `RoundResumeUnavailable`, naming seat, round and
    request. A second variant truncates the WAL's last answer and gets the same refusal.
  - A resume with `--lockstep sequential` on a round store is refused by name.
  - **R1 kill test:** a mixed world, with external seats sharing instant h (`--step 4`) and one in-process seat. The
    first act at h says a line addressed to the in-process seat, and the run is killed after that act and before the
    next act at h. The resumed run gives the in-process seat exactly one reply consult at h + 1, and history equals the
    uninterrupted run's. If RP-b1 has already landed this rule (its D-b-5), the test is kept as LT-e's regression;
    otherwise e5 implements the pending-set amendment of D-LTe-10 rule 5 in `run`'s resume and records it in §14.
- [ ] Review: no path re-dispatches a journaled request; the WAL is written before each frame that depends on it.
- **Acceptance.** Four kill points identical, two refusals named.

### e6 — integration, mode comparison and evidence

- **Goal.** The real binary end to end; the rule-9 comparison; evidence for review.
- **Scope.** `cognition/lm-controller/tests/test_lockstep_round_run.py`, a small comparison script under
  `tools/research/` or the experiments lane's tooling (whichever owns P-9-style tabulation), §13 ledger.
- [ ] Validation (real `mineworld run --cognition`, scripted backend, no network):
  - 12 LM seats, Market Town, 2 days, `--lockstep round`, randomized latency, twice: fact log and journal identical;
    files identical with masking (P-6 at 12 seats);
  - the same with ≥ 10 % injected 429/5xx/timeouts, two failure seeds, then `replay`: identical; zero `fell_back`; the
    meter equation of D-LTe-7 holds (P-6b at 12 seats; M-14);
  - scripted baselines: an all-rule run is byte-identical with and without `--lockstep round` (rule 9: identical by
    construction; M-17);
  - mode comparison: a 6-seat replay pair (sequential and round) on one recorded cassette, measures of rule 9 (c)
    reported as differences, not gated;
  - roster fairness at 12 seats over 2 days: contested outcomes by roster position reported for both modes (P-9's
    table; the χ² gate is LT-f's at 100 seats).
- [ ] Review (red team): technical debt, module boundaries, sizes, robustness (§3.4 of CLAUDE.md).
- **Acceptance.** All identities hold on the exact head; the comparison table is in §13 with its command lines.

---

## 8. Tests, mutants and ownership

### 8.1 Mutants (frozen M-9 … M-18 mapped; new ones added)

| ID | Mutation | Caught by (this PR) |
| --- | --- | --- |
| M-9 | dispatch in completion order | e4 3-run identity with randomized latency; e6 P-6-small |
| M-10 | a round-n request includes a fact after T_n | e4 `through ≤ T_n` assertion |
| M-11 | resume re-asks the model instead of re-dispatching | e5 kill (B)/(C) with a `replay` cassette (`exhausted`) |
| M-14 | a transport failure counts toward `max_calls` / ends `fell_back` | e3 counts; e6 zero `fell_back` with injected failures |
| M-15 | records appended in completion order | e4 file identity |
| M-16 | π_n = identity | e2 π_n reference and frequency test |
| M-17 | π_n drawn from the controllers' stream | e6 all-rule identity with and without round mode |
| M-18 | a padding re-ask refreshes to the newest situation | e4 re-ask situation test |
| M-LTe-1 | failed attempts charged to the world-day ledger | e3 ledger world-day count = 1 |
| M-LTe-2 | absorption concurrent across seats (shared home) | e4 identity with `sharing = "home"` and randomized latency (row order differs → a recall differs) |
| M-LTe-3 | a resumed host re-dispatches a journaled request | e5 kill (C): duplicate act in the journal |
| M-LTe-4 | `transport.jsonl` omits timeouts | e3 line count and priced lines |
| M-LTe-5 | the 429 pause is per call, not per binding | e3 concurrent `Retry-After` wait |
| M-LTe-6 | resume in another mode accepted | e5 refusal |
| M-LTe-7 | a process-wide world-day ceiling accepted in round mode (N1) | e3 startup refusal; e4 identity with randomized latency |
| M-LTe-8 | retrieval writes an access row in phase A (N2) | e4 phase-A guard test (`PhaseAWrite`) |
| M-LTe-9 | a 500/502/504 charged 0 (N3) | e3 pricing test |
| M-LTe-10 | sequential lockstep charges failures to the world day (N4) | e3 sequential world-day count |
| M-LTe-11 | resume pending set omits addressed lines at S ordered before the head (R1) | e5 R1 kill test |
| M-LTe-12 | the WAL answer written after the next frame (case E window widened) | e5 forced-window test |

### 8.2 Ownership (test rules §26)

| Class | Owner |
| --- | --- |
| Static | `cargo fmt`, `clippy -D warnings`, ruff, pyright strict |
| Unit (deterministic) | π_n, instants, frames, `RoundTransport`, `RoundBuffer` sort, WAL cases — `tools/cli` unit tests and `cognition/lm-controller/tests` |
| Gate 1 (real LLM) | **none in this PR** (no paid call; I-LT-9). H4-0 belongs to the experiments lane |
| Gate 2 (real lifecycle, no LLM) | e5 and e6: the real `mineworld run --cognition` with a scripted/replay backend, kill and resume |
| CI impact | `tools/cli` lockstep and `cognition/lm-controller` lockstep shards (`scripts/ci_impact.py`). The frames change touches both languages, so both shards run. No full-suite fallback needed; the PR is not a milestone |

Local validation runs through `with-slot.sh` and stays within the shared heavy-job limits; CI on the exact head gates
(R-LOAD-1).

---

## 9. Failure and edge cases

| Case | Behaviour |
| --- | --- |
| A seat with no trigger and no due act | `requests: 0`; no `act` sent |
| A seat whose consult ends `budget`, `stale` or `fell_back` before any submit | `requests` counts only its due scheduled act; a handback is reported at its `act` (sent even with 0 requests when the phase-A outcome is a handback) |
| A seat whose handback runs its fallback | at t, in the host, exactly as sequential |
| A seat that submits more than declared before its first answer | run stops, `FrameError::Undeclared` |
| `act` out of π_n order or for an undeclared seat | refused by name |
| A cassette miss in phase A | `fatal` (no `decided`), resumable as case A |
| Two seats with an identical request in one round | `IdenticalRequests`, both named |
| `max_in_flight < max_parallel_consults` | refused at start |
| A round straddling midnight | phase-A calls use T_n's world day; a phase-B re-ask uses t's. Both deterministic |
| N = 1 | π_n is the identity; round mode degenerates to sequential with a T_n snapshot |
| N ≥ S | shared instants; resume per D-LTe-10 |
| A world with in-process seats too (mixed rule/LM) | their consults keep RP-a/RP-b1's instants; at a shared instant, in-process first |
| Ctrl-C | graceful stop at a seat boundary; a second Ctrl-C stops at once |

---

## 10. Risks

| Risk | Mitigation |
| --- | --- |
| RP-a's loop rewrite and LT-e's round loop conflict | LT-e starts after RP-a and RP-b1 merge (Q-LTe-6); the round loop lives in its own file |
| The real gain at 100 seats is below the Poisson floor | P-3 measures it with injected latency; across-run parallelism remains the main lever |
| Memory and CPU of 100 concurrent consult preparations | phase A prepares at most C at a time; P-3/P-4 measure RSS and preparation time |
| Provider tier lower than assumed | the C rule and the shared pause; Q-LT-11's 2-session fallback |
| The perception lag moves a measure the preregs treat as invariant | rule 9 (c) lists the movable measures; e6 reports the 6-seat comparison |

---

## 11. Operator questions (all ruled 2026-12-13 as recommended; see the header)

| ID | Question | Options | Recommendation |
| --- | --- | --- | --- |
| **Q-LTe-1** | P-6b's wording cannot hold (F-LTe-8): logs byte-identical across two failure seeds *and* retries counted in the controller log | (A) retries go to a separate wall-clock file `transport.jsonl`, excluded from the identity set like `meta.latency_ms`, read by the meter; P-6b's text amended to say so. (B) the controller log counts retries and P-6b masks that field | **(A).** It keeps the controller log a pure function of history, and gives the meter (N5) one place to read |
| **Q-LTe-2** | Today's sequential lockstep charges failed attempts to the world-day call ledger (F-LTe-3), so a transport failure can cause a later `budget` handback | (A) fix in both modes: failures charge wall windows only. (B) fix in round mode only (I-LT-6 strict) | **(A).** It is a defect against `ARC-383`'s own rule, visible only under failures; sequential results without failures do not change. The fix is one line in `_once` plus a test |
| **Q-LTe-3** | Resume case E (a crash inside one SQLite commit window) cannot continue exactly without a persistence change | (A) refuse by name, with graceful Ctrl-C making it unreachable for operator stops. (B) add a persistence API storing the answer with its journal row | **(A).** Closing it needs a public persistence contract change for a millisecond window; revisit only if it is ever observed |
| **Q-LTe-4** | The supersession check (`dropped` when the speaker said something newer) at dispatch time | (A) at t, against facts delivered with `act` (today's semantics, deterministic). (B) only against facts through T_n | **(A).** It stops a seat answering a line its speaker has already superseded in the same round; it is deterministic, and it matches sequential behaviour |
| **Q-LTe-5** | Order at an instant shared by in-process consults and external acts | (A) in-process first, then π_n. (B) external first | **(A).** In-process consults are host-internal and pure; putting them first keeps resume counting by actor simple. Either is deterministic |
| **Q-LTe-6** | Base of the implementation | (A) after RP-a and RP-b1 merge (and LDL, already a prerequisite). (B) now, rebasing later | **(A).** RP-a rewrites the same loop and removes `walk-step`/`_stride`; building on today's loop would be written twice |
| **Q-LTe-7** | `max_parallel_consults` default and H4 values | (A) default 8; H4 values from the D-LTe-13 rule with the tier read at H4-0 and written in the manifest. (B) default 16 | **(A).** D-LTe-12: 8 costs ≤ 2 % against unbounded concurrency; a higher value only raises burst request rates |
| **Q-LTe-8** | A non-retryable transport failure (401, 400) in round mode | (A) `fatal` (a configuration error stops the run). (B) `fell_back`, cause `transport`, as sequential | **(A).** A fallback would make history depend on a configuration accident, which rule 5's spirit forbids |
| **Q-LTe-9** | Implementation model (Q-LT-10 already rules Opus for LT-e) | — | Opus, one implementer, one worktree; the red team reviews e1 before e2 starts |

---

## 12. Notes for other designs (not changed here)

- **Parity (RP-b1, N1): required amendment (red team R1), recorded in both directions.**
  - The pending set gains the addressed facts at S ordered before the head position (D-LTe-10 rule 5), together with
    its kill test.
  - The rule for in-process consults at S is "position after the head at S" (D-LTe-10 rule 4).
  - `pr-research-parity.md` §14 carries the same entry. The RP-b1 session has been told and may cover it as D-b-5.
  - Whichever merges second implements it, if the other has not.
- **HB-b (`spend.py`).** Reads `transport.jsonl` per D-LTe-7 for the US$190 stop; the format is fixed in e3.
- **LT-f.** P-3/P-6/P-6b/P-9 at 100 seats reuse e6's harness with `--step 30` and N = 100.

---

## 13. Execution contract (filled at freeze, 2026-12-13)

```text
PROJECT / PR:            LT-e — round-snapshot lockstep (Step LT, pr-large-towns.md §4.8)
PRIMARY DESIGN DOC:      .structured-coding/plans/research-use/pr-lt-e-lockstep.md (this file), bound by
                         pr-large-towns.md §4.8, §7.5, §10.4, §10.5, §14.1
RELATED / BINDING DOCS:  pr-research-parity.md (RP-a, RP-b1, Q-RP-9), pr-lm-daily-life.md, pr-conversation-closings.md,
                         pr-haiku-backend.md (D-H-5, D-H-7), ARC-383, ARC-341, ARC-57, ARC-58, CLAUDE.md,
                         docs/ENGINEERING_STANDARDS.md
IMPLEMENTATION BASE:     origin/main with RP-a, RP-b1, CC-b (#819) and LDL merged (Q-LTe-6); exact commit recorded in
                         the handoff
APPROVED SCOPE:          §1.1 and §6; commits e1–e6 of §7; nothing in §1.2
FROZEN INVARIANTS:       I-LT-1 … I-LT-9; G-1 … G-9 of §5; sequential mode unchanged except the F-LTe-3 fix
                         (Q-LTe-2 (A)); the RP-b1 resume amendment of D-LTe-10 rule 5 (R1)
APPROVED SEQUENCE:       e1 → e2 → e3 (may run beside e2) → e4 → e5 → e6
VALIDATION BUDGET:       unit/integration/static unrestricted; real-binary runs through
                         /Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh, each ≤ ~30 min wall;
                         no paid model call (I-LT-9); scripted or replay backends only
ENDPOINT AUTHORITY:      implementation + local validation, semantic commits, own feature-branch push and PR,
                         CI repair: authorized once frozen (operator grants 2026-11-27, CLAUDE.md §3.4);
                         merge: never by the implementation session
POST-MERGE SYNC OWNER:   primary owns pr-large-towns.md §6/§15 status and overall.md; the implementer owns this
                         file's §14 ledger, evidence and deviations
NORMAL STOP CONDITION:   READY FOR OPERATOR REVIEW — DO NOT MERGE
STOP CONDITION:          e1–e6 complete with evidence; impact-selected CI green on the exact final head
MATERIAL-DEVIATION STOP: any change to §4.8 rules 1–9, to I-LT-*, to a public contract beyond D-LTe-1/D-LTe-11, to
                         persistence, or any paid call
MERGE AUTHORITY:         per CLAUDE.md §3.4
```

---

## 14. Ledger (live)

### 14.1 Evidence
- 2026-12-13: audit of `ce6b9dec0` (§2). No code was run; this is a design document.
- 2026-12-13: red-team review `_reviews/838-20261213.md` of r1 (`68c309a83`): PASS-WITH-NITS, with one required
  amendment (R1) and nits N1–N4 plus the case-E test. All are folded into r2.
- 2026-12-13: the operator ruled every question of §11 as recommended ("全部照建议，审过即定稿"). DESIGN FROZEN r2.
- RP-b1 cross-reference: no "D-b-5" text was found in any worktree under `/Users/yuema137/mineworld-worktrees/` at
  freeze. The coordinator reports that the RP-b1 session has been told. e5 checks which side landed it first.

### 14.2 Deviations
None. F-LTe-3 and F-LTe-8 were raised as Q-LTe-2 and Q-LTe-1 and ruled; neither was patched outside the ruling.
