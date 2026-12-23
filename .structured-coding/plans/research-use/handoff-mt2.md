# Handoff — PR MT-2 (`drive` and thinking occasions)

Continuation aid only; the authority is [`pr-mt2-drive-occasions.md`](pr-mt2-drive-occasions.md) (DESIGN FROZEN r2).

| Field | Value |
| --- | --- |
| PROJECT / PR | MineWorld · MT-2: the `drive` controller and thinking occasions |
| Primary design | `.structured-coding/plans/research-use/pr-mt2-drive-occasions.md` (§11 ledger is live) |
| Binding docs | `CLAUDE.md`; `docs/ENGINEERING_RULES.md` §23 (E-4 amended); `motivation.md` §§4.2–4.5, §7; `mt-conversation.md`; `pr-mt1-traits-social.md` §7 |
| Worktree / branch | `/Users/yuema137/mineworld-worktrees/impl-mt2`, `impl/mt2-drive-occasions` |
| Base | `origin/main @ cc136fb04` (2026-12-22; MT-1 #860, MC-0 #855, LT-a #851 merged) |
| Approved scope | design §2.3; now: C1, C2, C3 (except `movement` and `conversation` providers, which wait on RP-a / CC-d), C7. C4–C6 wait for RP-a #845 |
| Frozen invariants | I-MT2-1 … I-MT2-8 (design §2.5) |
| Endpoint authority | implementation + local validation, semantic commits, branch push, PR create/update: authorized (coordinator dispatch 2026-12-22, operator merge/publication grant 2026-11-27 in `CLAUDE.md` §3.4). Merge: never by this session (primary merges after red team + mutant). Spending: none until AC-MT2-9 (one Haiku session ≤ US$0.10) |
| Validation budget | package-scoped tests via `/Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh`, one package per command; no local full workspace (R-LOAD-1); GitHub CI does not gate |
| Parallel lanes (do not write there) | RP-a `impl/rp-a-walking-speed` (run loop, walks); CC-d #862 (reply instant → `occasion_instant`); FR-1 #861 (wordings; touches `sdk/rust/src/installed.rs`, `worldpack/src/load.rs`, `systems/economy`, `systems/needs/src/system.rs`) |
| Stop conditions | design §9: RP-a not merged when C4 starts; a golden moves; a class (iii) owner in a bundled/research world; exactness needs a kernel change; `drive` refusals not zero without changing an owner's offer; legacy behaviour would change |

## Current checkpoint

- C1 docs: ARC-398, MODULE_SPEC (§3.1 occasions line, `motivation` record form, `shop-stock.open`, §5.1 occasions and
  `drive`), notes on ARC-341/383/392, INDEX regenerated. Committing.

## Next actions

1. C2 `motivation`: absent component keeps derived motives; provider adapter with horizon; skip-ahead; `form`/`input`;
   T-2 tolerance constant; T-7/T-18/T-19.
2. C3: `OccasionProvider` in presence; `occasions:` line in `installed!`; `WorldPack::occasion_providers`; providers in
   motivation, needs, economy (+ `shop-stock.open`), group-activity, sleep (if needed), schedule; audit tables; lint.
3. C7: strict sources.
4. Poll `gh pr view 845 --json state`; when merged, rebase and continue with C4–C6.
