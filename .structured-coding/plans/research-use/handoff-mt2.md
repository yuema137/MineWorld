# Handoff — PR MT-2 (`drive` and thinking occasions)

Continuation aid only; the authority is [`pr-mt2-drive-occasions.md`](pr-mt2-drive-occasions.md) (DESIGN FROZEN r2).

| Field | Value |
| --- | --- |
| PROJECT / PR | MineWorld · MT-2: the `drive` controller and thinking occasions |
| Primary design | `.structured-coding/plans/research-use/pr-mt2-drive-occasions.md` (§11 ledger is live) |
| Binding docs | `CLAUDE.md`; `docs/ENGINEERING_RULES.md` §23 (E-4 amended); `motivation.md` §§4.2–4.5, §7; `mt-conversation.md`; `pr-mt1-traits-social.md` §7 |
| Worktree / branch | `/Users/yuema137/mineworld-worktrees/impl-mt2`, `impl/mt2-drive-occasions` |
| Base | `origin/main @ cc136fb04` (2026-12-22; MT-1 #860, MC-0 #855, LT-a #851 merged) |
| Approved scope | design §2.3; now: C1, C2, C3 (except `movement`'s provider, which waits on RP-a), C7. C4–C6 wait for RP-a #845 |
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
- **On top of that head, local until the coordinator sends the red-team findings (do not push before):** the merge of
  `origin/main @ e2a54383c` (CC-d #862), then `conversation`'s provider (`systems/conversation/src/occasion.rs`), with
  findings F-MT2-15 … 19 and its nine mutants in design §11.

## Waiting on

1. **RP-a #845** for C4–C6 and `movement::next_reach_change` (T-17). Poll `gh pr view 845 --json state`.
2. **The red team on #871** at `9e53a0c2e`, after #861's review; nothing is pushed before its findings arrive.
3. **An operator decision on F-MT2-9** before C6: `invite` changes nothing its inviter sees. The coordinator is
   asking the operator; implement neither option until then.
4. Golden order: #862 (merged), #859, #845, #861, then MT-2. C1–C3 and C7 move no golden.

## Next actions (exact)

1. Answer the red team on C1–C3 and C7.
2. When #845 is on main: merge `origin/main`; expect conflicts in `sdk/rust/src/installed.rs`, `worldpack/src/load.rs`
   and `systems/economy` if #861 is in too; add `movement`'s provider and its name to the occasions line.
3. C4 (`tools/cli/src/run/{occasions,schedule,consult}.rs`, `cognition/decision`), then C5, then C6, as the design
   orders. `WorldPack::occasion_providers()` and `mineworld_presence::occasion::next_occasion` are the host's entry points.
4. AC-MT2-9 last: one Haiku session, at most US$0.10. Nothing has been spent.

## Notes for whoever resumes

- Helper scripts: `/Users/yuema137/mineworld-worktrees/_scratch/mt2/` (`pkgs.sh test|clippy PKG…`, `mutants.py [ID…]`). Never run a
  cargo job in this worktree while `mutants.py` runs: it edits sources in place and restores them.
- C4: a `Perceived` seat's occasion (b) stays `fact.at + 1` for a line too; the line's end reaches it as (c)
  (F-MT2-17). C6: T-13 must exempt `speaking.until` (F-MT2-18).
- C6: `drive` cannot see that its Person is eating (F-MT2-14), and may read bands only, never an intensity.
