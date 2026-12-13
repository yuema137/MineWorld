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

## Checkpoint (2026-12-13, after the network outage resume)

- [x] a1 docs (`1f4fad955`) · [x] a2 movement (`91930dd2d`)
- [~] a3 hosts + cognition Rust: implemented in the working tree; cognition crates PASS; CLI targeted tests re-running
  (`run_restart` late-walk world fixed: walker idles in a field 1.4 km from the shop door).
- [~] a4 Python: implemented; sdk 172 PASS, agent 364 PASS (after golden regen + pacing assertions), lm targeted:
  `test_leave_early` script rule fixed; `test_lockstep_closings` polite-loop FAILS (6 encounters, 5 suppressed repeats)
  — open finding, not yet diagnosed.
- [~] a5 clients: 2D walker/people/app, 3D figures/link/player/player_seat/intents, protocol rev2_check/demo/ADOPTION
  implemented; gdparse 2D/3D/protocol PASS. NOT done: the stub-driven 2D client tests (`tools/cli/tests/client_2d.rs`
  stub `godot2d/mod.rs` still models `walk-step`), client_3d_market, ac13, request_rate_2d, protocol evidence
  regeneration (`clients/protocol/run.sh`), the drawn-speed probe check.
- [~] a6: `time_scale` 12 → 1 (market-town, social-cafe), alice.yaml comments, trial-a step text; measurements
  queued (`/Users/yuema137/mineworld-worktrees/_evidence/rp-a/measure.sh`, base build in `impl-rp-a-base`).
  NOT done: golden re-recordings (§4.10), the remaining behavioural CLI tests.

## Coordination

- RP-b1 shares `tools/cli/src/run.rs` and `tools/cli/src/hosted.rs`: whichever merges second rebases (coordinator).
- LDL edits `lockstep.py`/`seat.py`: RP-a removes `_stride`, the pacer, `_walking` there.

## Next action

Commit a3 when `scratchpad/cli2.txt` is green; commit a4; then a5/a6 remainder as above.
