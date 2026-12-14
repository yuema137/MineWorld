# Handoff — RP-a (walking speed is a world rule)

Continuation aid only. The authority is `pr-research-parity.md` (§4, §13); this file never overrides it.

| Field | Value |
| --- | --- |
| PROJECT / PR | MineWorld, RP-a: walking speed as a world rule (commits a1 … a6) |
| PRIMARY DESIGN DOC | `.structured-coding/plans/research-use/pr-research-parity.md` (DESIGN FROZEN r2, RP-a and RP-b1, 2026-12-13) |
| RELATED / BINDING DOCS | `CLAUDE.md`; `docs/CORE_CONCEPTS.md` §10, §17; `docs/ENGINEERING_RULES.md` §§5–6; `docs/ENGINEERING_STANDARDS.md`; ARC-26, ARC-61, ARC-67, ARC-75, ARC-281, ARC-333, ARC-341; step-19 §4; `pr-lm-daily-life.md` D-LDL-7 |
| Worktree / branch | `/Users/yuema137/mineworld-worktrees/impl-rp-a`, `impl/rp-a-walking-speed` |
| Implementation base | `origin/main @ ce6b9dec0` (#828 merged) |
| Current HEAD | see `git log -1` (updated at each milestone below) |
| Approved scope | §4 (a1–a6), with Q-RP-1 (B) `time_scale` 12 → 1 in a6 |
| Frozen invariants | INV-RP-1 … INV-RP-5, INV-RP-8 (§2) |
| Validation budget | crate-scoped local tests; heavy runs (Godot, 30-day measurements) through `cast-slots/with-slot.sh`; no local full-workspace run; spend $0 |
| Stop conditions | §13 "Stop and escalate" row |

## Endpoint authority

| Endpoint | Decision | Source |
| --- | --- | --- |
| implementation + local validation | authorized | §13 execution contract; coordinator kickoff 2026-12-13 |
| semantic commits | authorized | §13 |
| branch push, PR creation/update | authorized (never force-push, never push `main`) | CLAUDE.md §3.4 operator grants 2026-11-27; kickoff |
| CI repair | authorized; GitHub CI no longer blocks merging (operator 2026-12-13, relayed) | kickoff |
| merge | primary coordinator only (local relevant tests + red team + primary's mutant) | operator 2026-12-13, relayed in kickoff |

## Coordination

- LDL runs on `impl/ldl-daily-life`; RP-b1 on `impl/rp-b1-cadence`. Touch only RP-a's paths; record shared-file conflicts.

## Checkpoint (2026-12-13, head 99b4d1a6a + this handoff)

- [x] a1 `1f4fad955` · [x] a2 `91930dd2d` · [x] a3 `75429dee4` · [~] a4 `8e7dcc640`, `a8e9c5d77` · [~] a5 `70a59ee29`
  · [~] a6 `99b4d1a6a`
- Open before READY: (1) a4 `test_lockstep_closings` polite-loop relation FAIL (6 encounters, 5 suppressed repeats);
  (2) a5 stub-driven 2D client tests (`client_2d.rs` + `godot2d/mod.rs` stub still answers walk-step), client_2d_bodies,
  client_2d_sit, client_3d_market, ac13, request_rate_2d, protocol evidence (`clients/protocol/run.sh`), drawn-speed
  probe + M-a6; (3) a6 golden re-recordings (§4.10) and the behavioural CLI tests that read them (lateness,
  punctuality, motivated_town, lakeside_bodies, posture_life, sleep_until, food_energy, decision summaries),
  trial-a free checks; (4) full `mineworld-cli` package run by package through with-slot.
- `target/` kept for the primary's mutant. Base build: `/Users/yuema137/mineworld-worktrees/impl-rp-a-base` (detached
  ce6b9dec0) — remove after RP-a.

## Coordination

- RP-b1 shares `tools/cli/src/run.rs` and `tools/cli/src/hosted.rs`: whichever merges second rebases.
- LDL edits `lockstep.py`/`seat.py`; RP-a removed `_stride`, the pacer and `_walking` there (D-LDL-7 note).

## Coordinator directives (2026-12-13, after the draft PR #845)

- Merge order: RP-b1 (#852) lands first; then rebase/merge RP-a onto main. On the exact head re-run (red-team C3 on
  #852): reply_consults, run_restart, hosted_replies, cadence_invariance, the golden binaries, walk_parity.
  Re-record goldens once, naming both reasons (RP-b1 and RP-a).
- LT-a (#851) also bumps `MovementSystem` to 4 and touches `systems/movement/src/system.rs`; whichever lands
  second takes VERSION 5. LT-a made `turned_away` `pub(crate)` so `clock::stride` can call it.
- Remaining RP-a items, in order: `test_lockstep_closings` diagnosis; 2D stub migration (`tools/cli/tests/client_2d.rs`,
  `godot2d/mod.rs`); Godot client tests; protocol evidence (`clients/protocol/run.sh`) and M-a6; goldens (§4.10);
  trial-a free checks 1–9, 11.
- Status at this note: #852 and #851 both OPEN; RP-a head `0d2be8bde` not yet rebased.
