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

The session was resumed twice: once after a network outage and once after the account was logged in again
(coordinator, 2026-12-13).

Commits 1 to 3 are done:

| Commit | What it holds |
| --- | --- |
| `4656ecba0` | R-1 and C1, and the T-2 probe |
| `f9edd2696` | R-2, and T-1's fixtures and test |
| `498ab6e93` | C2 and M-5 |

Every mutant run so far was caught: M-1, M-2, M-3, M-4, M-5, M-6 and M-7. The evidence is in the design's §8.1.

Commit 4 (T-4) is in progress in the working tree:

- `tools/cli/tests/layout_coverage.rs`: the recorder, the completeness check and the ignored 3D audit.
- `tests/fixtures/observations/layout/`: the recorded observations (5 worlds) and their `SOURCE.md`.
- `clients/3d-spike/scripts/slice/slice_probe_layout_audit.gd`: `--slice-layout-audit`, registered in
  `slice_main.gd`.
- `clients/2d/scripts/harness/layout_audit.gd`: the 2D column.
- Docs: `PRESENTATION.md` §6.1, and notes on ARC-52 and ARC-177.

Run `t4-a` found two things:

1. The station hall did not bind as the seat's first place. Its anchor discloses several passages. The fix:
   `_bind_anchor` filters the passages to the one whose door sign names the street. Run `t4-b` checks it.
2. The 3D client refuses commute-town with `FAR_FIELD_MISSING`, so the 3D audit skips it, and says so.

## Exact next actions

1. Read `t4-b`. Then record the T-4 table and the commit-4 ledger in the design's §8.1, and commit.
2. Run the final checks:
   - the shell-door probe on Market Town and on the save;
   - `--layout` on market-town, for regression;
   - `cargo test` for `client_rules` and for `layout_coverage` (non-ignored);
   - `ci_gdparse`.
3. Push `impl/3d-undrawn-shell`, open the PR, and mark it READY FOR OPERATOR REVIEW.
4. Clean up `_targets/impl-3d-shell`, the copied `.godot`, and the large scratch saves.

Driver scripts are in the scratchpad: `run3d.sh`, `mksave.sh`, `t1.sh`, `up1_t4.sh` and `mut/`.
Never wait with `pgrep -f` on a pattern: the waiter's own command line matches it, so the wait never ends.
