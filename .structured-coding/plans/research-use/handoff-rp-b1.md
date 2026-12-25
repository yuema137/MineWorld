# Handoff — RP-b1 (cadence only changes granularity; reply consults at +1 s)

Continuation aid only. The authority is the PR design; this file never overrides it.

| Item | Value |
| --- | --- |
| Project / PR | MineWorld RP-b1: initiative chances become world-time rates; reply consults one world second after an addressed line |
| Primary design | `.structured-coding/plans/research-use/pr-research-parity.md` (§5.1–5.3, §5.4 RP-b1 paragraph, §5.6 b1–b5, §7.2–7.4, §13) |
| Related / binding | `CLAUDE.md`; `docs/decisions/ARC-27.md`, `ARC-341.md`; `pr-ma-3-world-day-budgets.md` (Q-MA3b-1); draft CC-d `pr-cc-d-speaking-time.md` (#834, not implemented here) |
| Branch / worktree | `impl/rp-b1-cadence` at `/Users/yuema137/mineworld-worktrees/impl-rp-b1` |
| Base | `origin/main @ ce6b9dec0` (#828 merged). Deviation from §13 ("after RP-a merges"): the coordinator dispatched RP-b1 in parallel with RP-a (2026-12-13); shared files are reported to the coordinator |
| Approved scope | b1–b5 of §5.6 only. Not RP-a (walking), not CC-d, not RP-b2 |
| Frozen invariants | INV-RP-2 (no rule reads the time scale), INV-RP-5 (replay; old saves refused by name), INV-RP-6 (expected initiatives per world hour = λ at any cadence with Σλ·Δt ≤ 1; refusal above), INV-RP-7 (each addressed line considered once, within one world second, both hosts), INV-RP-8 (headless, no model) |
| Endpoint authority | implementation, local validation, commits, branch push, PR creation: authorized (coordinator dispatch 2026-12-13 under the operator grants of 2026-11-27, `CLAUDE.md` §3.4). Merge: the primary only, never this session |
| Validation budget | crate-scoped tests through `cast-slots/with-slot.sh`; no full-workspace runs; spend $0 |
| CC-d seams | `addressed` → bool today; hosts turn it into a reply instant in **one** function; the resume look-back is **one** named function (coordinator, 2026-12-13, CC-d red team R4) |
| Stop conditions | §13 RP-b1 column: any invariant change; a rule reading the time scale; the server learning conversation vocabulary; invariance failing with reply consults on; a conflict needing RP-a's or #807's frozen designs to change |

## Current checkpoint (latest first)

- 2026-12-13 review round: the red team passed #852 with nits.
  - Done: C1 (`ConsultSchedule`; `run()` 92 lines, `run.rs` 781), N5 (the slot owns owed replies), C2 (7 mutants
    caught), and N1–N4, N6, N7 (ledger and ARC-392).
  - Merged with `origin/main` and re-validated.
  - C3 (re-validation after RP-a's rebase) is RP-a's duty: RP-b1 merges first.

- 2026-12-13 final: draft PR #852 is pushed at the head that contains this note. It holds b1, b2, b2-A (ruling A),
  b3, b3 follow-up (D-b-12-1), b4, b5 and the ledger. All local validation passes, and 4 mutants are caught (design
  §14.2). Context CLOSED / AWAITING the red team, the primary's mutant (`target/` kept), and the merge order with
  RP-a.

- 2026-12-13 late: b1 `3e4f2fa40`, b2 `b4fb3c920`, b3 `b03643418` committed. b4 is written, compiles clean, and is
  partly validated: server lib 97, cli bin 20, `reply_consults` (4 cuts including a shared instant) and `scheduled`
  all PASS. **STOPPED** on §13's invariance stop condition (`cadence_invariance` FAILS: 86 vs 57 conversations). This
  is sequential initiative masking, not a bug. Options A, B and C went to the coordinator (design §14.2 STOP block).
  Waiting for a ruling; b5 is held.

## Earlier checkpoint

- b1 written (decision crate, ARC-392, amendment notes), test run queued behind busy `cast-slots` (both slots held
  by other lanes for most of the session).
- b4 written ahead of b2/b3 while waiting (server `heard` seam, `HostedSlot` replies, runtime consult loop,
  `PacedSeat`, `run.rs` reply schedule + `run/replies.rs`, `serve.rs` cadence check), uncompiled.

## Next actions

1. Compile + test b1; commit b1 (decision crate + docs + trait stubs).
2. b2 rule rates (`paced.rs`, `social.rs`, `agenda.rs`, `offered.rs`, `rest.rs`; windows to `elapsed`).
3. b3 motivated gate (draw 6), windows to `elapsed` with `[t − elapsed, t)`.
4. Compile b4; tests: server slot tests, `run_restart` kill around a reply, hosted h+1 test.
5. b5 evidence: invariance 60 vs 900, ATUS report, goldens.

## Discoveries and deviations (to be copied into the design's §14 ledger)

- D-b-1 `Consult::period` kept (renamed from `pace`): condition rungs need the lattice look-ahead; `elapsed` alone
  would make a commute late after a 1 s reply consult. Price slots and answer windows read `elapsed`.
- D-b-2 `Draw::ppm` is percent-major so the 900 s fixed point is exact; the design's literal
  `below(1_000_000, n)` would not reproduce today's outcomes.
- D-b-3 rule's busiest draw is the agenda's 90 % (Δt_max 1 000 s), not draw 0's 85 % (1 058 s) as §5.1's example.
- D-b-4 rest band's seated hold (draw 16 while seated) stays a fixed 50 % thinning, unconverted; converting it
  would double-scale the initiatives below it.
- D-b-5 shared instants break `run`'s resume rule "a request at the head ⇒ resume at head + 1": resume is now a
  position `(instant, roster k)`; the consults after the head's seat at the head's instant are still owed.
- D-b-6 `motivated`'s reply window was `(t − pace, t]`; with reply consults it must be `[t − elapsed, t)` like rule's
  (ARC-27 note 2026-11-27), or a line from a later seat at the same instant is never answered.
- D-b-7 hosted: `HostedSlot` holds replies separately from the controller's chain (set of instants); the runtime
  re-reads the earliest due consult after each one so a reply consult runs at h+1 inside the same tick.
- D-b-8 `HostedController::heard` takes the observer and returns the reply instant (`Option<WorldTime>`), default
  `None`; the design named `heard(envelope)` with `PacedSeat` setting its next consult.
- D-b-9 hosted cadence bound is checked in `serve.rs` against the start scale (flag, else pack); a save's journal
  scale or a live rescale can exceed it, where chances saturate at 1.
- CC-d seams: `mineworld_decision::reply_instant` (the reply instant) and `reply_lookback` (resume look-back).
