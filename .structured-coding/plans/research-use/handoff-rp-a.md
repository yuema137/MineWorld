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

## Checkpoint

- [ ] a1 docs · [ ] a2 movement · [ ] a3 hosts · [ ] a4 Python · [ ] a5 clients · [ ] a6 content/goldens/measurements

## Discoveries and deviations (summary; full record in the design §4.12)

(none yet)

## Next action

a1: write ARC-391 and the amendment notes.
