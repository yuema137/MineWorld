# Handoff — 3D-UP-1 (layer 1: generic shells for undrawn places)

Continuation aid only; the authority is the PR design.

- **PROJECT / PR:** MineWorld 3D-UP-1 — R-1 (closed door → SHELL, door passable), R-2 (a seat that starts
  in an unanchored place), *known* / *placed* loading state, T-4 coverage audit.
- **PRIMARY DESIGN DOC:** `.structured-coding/plans/mvp0/pr-3d-undrawn-seat-place.md` (DESIGN FROZEN r2,
  #843, 2026-12-13), §8 execution contract.
- **RELATED / BINDING DOCS:** `CLAUDE.md`; `docs/ENGINEERING_RULES.md` (§§2–4, 7–12, 23);
  `docs/ENGINEERING_STANDARDS.md`; `clients/3d-spike/PRESENTATION.md`; `docs/decisions/ARC-52.md`;
  memories `always-far-field`, `no-interpenetration`.
- **Branch / worktree:** `impl/3d-undrawn-shell`, `/Users/yuema137/mineworld-worktrees/impl-3d-shell`.
- **Implementation base:** `origin/main` `a11ce4e4e` (2026-12-13).
- **Current HEAD:** see `git log`; working-tree fingerprint: `git status --short`.
- **Approved scope:** design §8 "3D-UP-1" affected paths. Layer 2 (authored hall) is NOT in this PR.
- **Frozen invariants:** I-1 … I-5 (design §4): no game rule in the client; no world content change; nothing
  guessed; far field drawn from inside a shell; every bundled world's 3D launch reaches a first view.
- **Endpoint authority:**
  - implementation + local validation: authorized (coordinator kickoff relaying the operator, 2026-12-13).
  - semantic commits: authorized (same).
  - branch push / PR create / update: authorized (CLAUDE.md §3.4 grant 2026-11-27; kickoff). Never force-push.
  - merge: not this session's. Merge gate (operator 2026-12-13): local relevant tests + red team + primary's mutant.
- **Validation budget:** local only, Godot/heavy jobs under `cast-slots/with-slot.sh`; $0 spend; no LM.
- **Stop conditions:** design §3/§8: a change to a frozen invariant, public contract, ownership boundary or
  scope goes back to the operator with evidence.
- **Build target dir:** `/Users/yuema137/mineworld-worktrees/_targets/impl-3d-shell` (delete at the end).
- **Evidence dir:** `/Users/yuema137/mineworld-worktrees/_evidence/3d-shell/`.

## Current checkpoint

Resumed after a network outage (coordinator, 2026-12-13). Nothing committed yet. Working tree holds R-1
(`slice_layout._bind_behind_door`), C1 (`scripts/places/shell_doors.gd`, `SliceShells.interior` /
`floor_material`), R-2 (`slice_layout._bind_unanchored`, to be split into commit 2), the T-2/T-3 probe
`scripts/slice/slice_probe_shell.gd` (`--slice-shell-door`), registered in `slice_main.gd`.

- CLI built at `_targets/impl-3d-shell/debug/mineworld`. Godot cache copied from the main checkout.
- Driver scripts: scratchpad `run3d.sh` (host a world and run the slice) and `mksave.sh` (a `--town` save).
- T-1 saves made: `_evidence/3d-shell/save-mt`, `save-sc` (visitor in apartments at 07:15, 80 s wall, seed 0).
- T-2 runs a–e: walking in PASSES (T-2/T-3 rows green). Walking out failed. Run e showed why: a drawn door
  step in front of the house door, walked onto from the street only, stops the body in the reveal. The fix is
  a threshold `Build.step` through the reveal, walked onto from the room (run f in progress).

## Exact next actions

1. Commit 1: R-1 + C1 (door passable) + T-2 probe.
2. Commit 2: R-2 + T-1 fixtures + T-1.
3. Commit 3: `is_known` / `is_placed` + M-5 variant.
4. Commit 4: T-4 audit table; docs (PRESENTATION.md, ARC-52 note); PR.
