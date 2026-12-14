# Handoff — LT-a (per-place occupancy)

Continuation aid only. The authority is `pr-lt-a-occupancy.md` (§3–§6, §8, §11); this file never overrides it.

| Field | Value |
| --- | --- |
| PROJECT / PR | MineWorld research-use, LT-a: per-place occupancy, `place-full` at the door, residents admitted (C0–C4) |
| PRIMARY DESIGN DOC | `.structured-coding/plans/research-use/pr-lt-a-occupancy.md` (DESIGN FROZEN r2, 2026-12-13, #835) |
| RELATED / BINDING DOCS | `pr-large-towns.md` (FROZEN r4: §4.4, §7.5 P-11, §10.3, §10.5, §14.1); `CLAUDE.md`; `docs/CORE_CONCEPTS.md`; `docs/ENGINEERING_RULES.md`; `docs/ENGINEERING_STANDARDS.md`; `docs/MODULE_SPEC.md`; ARC-39, ARC-340, ARC-25, ARC-307, ARC-370, ARC-333; `pr-home-pack.md` §8 |
| Worktree / branch | `/Users/yuema137/mineworld-worktrees/impl-lt-a`, `impl/lt-a-occupancy` |
| Implementation base | `origin/main @ ee648196e` |
| Current HEAD | see `git log -1` |
| Approved scope | design §1.3; nothing in §1.4 |
| Frozen invariants | design §4 I-a-1 … I-a-7; parent I-LT-1, I-LT-6, I-LT-7, I-LT-9 |
| Sequence | C0 → C1 → C2 → C3 → C4 |
| Validation budget | crate-scoped local tests; real-binary/parity runs through `cast-slots/with-slot.sh`, ≤ ~15 min each, ≤ ~1 h total; no local full-workspace run; spend $0 |
| Stop conditions | design §8 material-deviation stop; READY FOR OPERATOR REVIEW — DO NOT MERGE |

## Endpoint authority

| Endpoint | Decision | Source |
| --- | --- | --- |
| implementation + local validation | authorized | design §8; coordinator kickoff 2026-12-13 |
| semantic commits | authorized | design §8 |
| branch push, PR create/update | authorized, own branch only, never force-push, never push `main` | CLAUDE.md §3.4 operator grant 2026-11-27; kickoff |
| CI repair | authorized; GitHub CI does not gate merging (operator 2026-12-13, relayed in kickoff) | kickoff |
| merge | never by this session; the primary merges on local relevant tests + red team + its own mutant | operator 2026-12-13, relayed |

## Coordination

- Parallel lanes, not written: RP-a (`impl/rp-a-walking-speed`, removes `walk-step`, bumps movement to 4), LT-c
  (`impl/lt-c-larkfield`, writes `body.occupancy: ibc`), CC-d (`impl/cc-d-speaking-time`).
- Shared-file conflicts with RP-a: `systems/movement/src/system.rs` (walk-step), `MovementSystem::VERSION`.

## Checkpoint

- [x] C0 `8174bba8f` · [x] C1 `2c8e1aecc` · [x] C2 `7542db834` · [x] C3 `683f684ff` · [x] C4 (this commit)
- Not ready for operator review: DEV-a-1 (over-occupancy refusal) and DEV-a-2 (3D door hold) await rulings;
  DEV-a-6 (baselines re-record) awaits the RP-a/LT-a order.
- Evidence: `/Users/yuema137/mineworld-worktrees/_evidence/lt-a-parity/`; base worktree for parity
  `/Users/yuema137/mineworld-worktrees/_parity-lt-a-base` (detached at `ee648196e`, removable).

## Open decisions (raised to the coordinator)

- DEV-a-1: over-occupancy refusal timing (recommend A, a generation-2 genesis fact).
- DEV-a-2: 3D client crosses a doorway before the answer (recommend A, a separate 3D PR).

## Next action

On the operator's rulings: DEV-a-1 (A: a generation-2 genesis check fact, or B: fold the authored population into
`held`), DEV-a-2 (A: a separate 3D client PR); then the baselines re-record (DEV-a-6), then READY FOR OPERATOR
REVIEW.
