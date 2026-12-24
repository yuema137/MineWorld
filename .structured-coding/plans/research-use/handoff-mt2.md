# Handoff — PR MT-2 (`drive` and thinking occasions)

Continuation aid only; the authority is [`pr-mt2-drive-occasions.md`](pr-mt2-drive-occasions.md) (DESIGN FROZEN r2).

| Field | Value |
| --- | --- |
| PROJECT / PR | MineWorld · MT-2: the `drive` controller and thinking occasions |
| Primary design | `.structured-coding/plans/research-use/pr-mt2-drive-occasions.md` (§11 ledger is live) |
| Binding docs | `CLAUDE.md`; `docs/ENGINEERING_RULES.md` §23 (E-4 amended); `motivation.md` §§4.2–4.5, §7; `mt-conversation.md`; `pr-mt1-traits-social.md` §7 |
| Worktree / branch | `/Users/yuema137/mineworld-worktrees/impl-mt2`, `impl/mt2-drive-occasions` |
| Base | `origin/main @ cc136fb04` (2026-12-22; MT-1 #860, MC-0 #855, LT-a #851 merged) |
| Approved scope | design §2.3; C1–C7 done, AC-MT2-9 open |
| Frozen invariants | I-MT2-1 … I-MT2-8 (design §2.5) |
| Endpoint authority | implementation + local validation, semantic commits, branch push, PR create/update: authorized (coordinator dispatch 2026-12-22, operator merge/publication grant 2026-11-27 in `CLAUDE.md` §3.4). Merge: never by this session (primary merges after red team + mutant). Spending: none until AC-MT2-9 (one Haiku session ≤ US$0.10) |
| Validation budget | package-scoped tests via `/Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh`, one package per command; no local full workspace (R-LOAD-1); GitHub CI does not gate |
| Parallel lanes (do not write there) | RP-a `impl/rp-a-walking-speed` (run loop, walks); CC-d #862 (reply instant → `occasion_instant`); FR-1 #861 (wordings; touches `sdk/rust/src/installed.rs`, `worldpack/src/load.rs`, `systems/economy`, `systems/needs/src/system.rs`) |
| Stop conditions | design §9: RP-a not merged when C4 starts; a golden moves; a class (iii) owner in a bundled/research world; exactness needs a kernel change; `drive` refusals not zero without changing an owner's offer; legacy behaviour would change |

## Current checkpoint (2026-12-22, milestone 1: C1–C3 and C7 implemented)

- **Commits** on the base: C1 `docs: occasions…`, C2 `fix(motivation)…`, C3 `feat(presence,systems)…`, C7
  `feat(attributes,cli)…`, then the ledger commit. Local branch `backup/mt2-wip-20261222` keeps the old WIP history;
  it is never pushed.
- **Evidence, audit and findings:** design §11 (ledger, §11.1 findings, §11.2 validation and mutants) and the two audit
  tables in `docs/decisions/ARC-398.md`. The owner audit is complete: 34 files, no class (iii).
- **PR:** draft #871. The red team reviews head `9e53a0c2e` (C1–C3, C7).
- **On top of that head, local only. Do not push** until #845 is on main (it carries RP-a's diff):
  `mt2/m1-reviewed` (local branch) = milestone 1 + `origin/main @ e2a54383c` + `conversation`'s provider; then the
  merges of RP-a `580b6a0db` and `4c7ff6cfb`; then C4 and C5.
- **C4** (`tools/cli/src/run/{occasions,schedule,consult}.rs`, `cognition/decision/src/model.rs`): the occasion loop,
  the latency rule as corrected (F-MT2-21), `--lattice`, resume, the report's `occasions` lines. Tests are in the crate
  (`run/occasion_tests.rs`) because no installed model is `Perceived` before `drive`.
- **C5**: the server's hosted seats (`HostedController::notices_changes`, `HostedWorld::changing`), external seats'
  steps at channel instants, `think_every_minutes` 0, `schedule`'s provider (F-MT2-25).
- **C3's rest**: `movement` needs no provider (F-MT2-20); T-17 is the evidence.

- **F-MT2-9 is ruled** (2026-12-22) and built: `d3d1afcdf` (`sent-invitations`, group-activity `SystemVersion` 4) and
  `7ad32fd3c` (2D panel, agent adapter, LM prompt; the 3D client shows no invitations).
- **C6 is done** on top of `6f576bf3d`: tags on ways (F-MT2-36), `stay` (F-MT2-37), T-3, T-16, the town run
  (`evidence/mt-2/town-run.md`).
- **The operator's rulings of 2026-12-23 are built** (design D-MT2-8, third amendment): saying no (F-MT2-43), `approach`
  (F-MT2-44), overcome by sleep as the answer for people without a home (F-MT2-45, world data only), `people: present`
  removed, and the morning livelock (F-MT2-46).

## Waiting on

1. **RP-a #845** on main, to push: then merge `origin/main` and check that the tree difference is only MT-2's.
2. Nothing on F-MT2-43 to F-MT2-45: ruled and built.
3. **The red team's reading** of F-MT2-21 and of `mineworld_persistence::world_before` (F-MT2-39).
4. Golden order: #862 and #859 (merged), #845, #861, then MT-2.

## Next actions (exact)

0. `test_milestone_d_100_days.py` fails here (§11.2, last addendum): run it on main, and again after main's #878 is merged.
1. After #845: merge main, re-record `decisions`' golden once (only the new `occasions` lines differ), run
   `scripts/ci_impact.py`'s selection, push, read CI, update the PR body (it still calls F-MT2-9 open).
2. AC-MT2-9 last: one Haiku session, at most US$0.10, with `consult_minutes` and a call budget. Nothing has been spent.

## Notes for whoever resumes

- Helper scripts: `/Users/yuema137/mineworld-worktrees/_scratch/mt2/` (`pkgs.sh test|clippy PKG…`, `mutants.py [ID…]`). Never run a
  cargo job in this worktree while `mutants.py` runs: it edits sources in place and restores them.
- C4: a `Perceived` seat's occasion (b) stays `fact.at + 1` for a line too; the line's end reaches it as (c)
  (F-MT2-17). C6: T-13 must exempt `speaking.until` (F-MT2-18).
- C6: `drive` cannot see that its Person is eating (F-MT2-14), and may read bands only, never an intensity.
