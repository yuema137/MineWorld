# Handoff — PR MT-2 (`drive` and thinking occasions)

Continuation aid only; the authority is [`pr-mt2-drive-occasions.md`](pr-mt2-drive-occasions.md) (DESIGN FROZEN r2).

| Field | Value |
| --- | --- |
| PROJECT / PR | MineWorld · MT-2: the `drive` controller and thinking occasions |
| Primary design | `.structured-coding/plans/research-use/pr-mt2-drive-occasions.md` (§11 ledger is live) |
| Binding docs | `CLAUDE.md`; `docs/ENGINEERING_RULES.md` §23 (E-4 amended); `motivation.md` §§4.2–4.5, §7; `mt-conversation.md`; `pr-mt1-traits-social.md` §7 |
| Worktree / branch | `/Users/yuema137/mineworld-worktrees/impl-mt2`, `impl/mt2-drive-occasions` |
| Base | `origin/main @ dc0273b48` (2026-12-24, merged in) |
| Approved scope | design §2.3; C1–C7 done, AC-MT2-9 open |
| Frozen invariants | I-MT2-1 … I-MT2-8 (design §2.5) |
| Endpoint authority | implementation + local validation, semantic commits, branch push, PR create/update: authorized (coordinator dispatch 2026-12-22, operator merge/publication grant 2026-11-27 in `CLAUDE.md` §3.4). Merge: never by this session (primary merges after red team + mutant). Spending: none until AC-MT2-9 (one Haiku session ≤ US$0.10) |
| Validation budget | package-scoped tests via `/Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh`, one package per command; no local full workspace (R-LOAD-1); GitHub CI does not gate |
| Parallel lanes (do not write there) | RP-a `impl/rp-a-walking-speed` (run loop, walks); CC-d #862 (reply instant → `occasion_instant`); FR-1 #861 (wordings; touches `sdk/rust/src/installed.rs`, `worldpack/src/load.rs`, `systems/economy`, `systems/needs/src/system.rs`) |
| Stop conditions | design §9: RP-a not merged when C4 starts; a golden moves; a class (iii) owner in a bundled/research world; exactness needs a kernel change; `drive` refusals not zero without changing an owner's offer; legacy behaviour would change |

## Current checkpoint (2026-12-24)

- **C1 to C7 are built**, with the operator's rulings of 2026-12-22 and 2026-12-23 (design D-MT2-8, third amendment).
- **RP-a (#845) and FR-1 (#861) are on main**, and main is merged up to `dc0273b48` (`0e1e0da09`). The `decisions`
  golden was re-recorded once: eleven new `occasions` lines, nothing else.
- **Town run**: `evidence/mt-2/town-run.md`, the second run; it replaces the first.
- **Validation, mutants and failures by name:** design §11.2, last addendum.
- **PR:** #871, draft. Red-team items are listed in its description.

## Open

1. F-MT2-49 (each refusal takes 30 from the inviter's regard) and F-MT2-50 (`drive` does not prefer filling food): not
   this PR's to decide.
2. The red team's reading of F-MT2-21, F-MT2-39, F-MT2-46, F-MT2-47, F-MT2-48 and F-MT2-51.

## Next actions (exact)

1. Red-team review of #871, then the coordinator's mutant and merge.
2. AC-MT2-9 last: one Haiku session, at most US$0.10, with `consult_minutes` and a call budget. Nothing has been spent.

## Notes for whoever resumes

- Helper scripts: `/Users/yuema137/mineworld-worktrees/_scratch/mt2/` (`pkgs.sh test|clippy PKG…`, `mutants.py [ID…]`). Never run a
  cargo job in this worktree while `mutants.py` runs: it edits sources in place and restores them.
- C4: a `Perceived` seat's occasion (b) stays `fact.at + 1` for a line too; the line's end reaches it as (c)
  (F-MT2-17). C6: T-13 must exempt `speaking.until` (F-MT2-18).
- C6: `drive` cannot see that its Person is eating (F-MT2-14), and may read bands only, never an intensity.
