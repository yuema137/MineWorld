# MineWorld paid-API spend ledger (project-wide)

**Authority (2026-11-29):** this tracked file is the one authoritative ledger. It replaces
`/Users/yuema137/mineworld-worktrees/_planning/SPEND_LEDGER.md`, which now only points here. Lanes append
their rows to this file **through their own PRs** (the row lands with the PR that spent the money), or, when a
lane has no PR open or the spend must be recorded before its PR merges, **through the coordinator**, who
appends it on a coordinator docs PR. When two open PRs both append rows, the later one to merge rebases and
recomputes the running total.

**Audience:** every lane agent and the coordinator. This is the one shared running total for the operator's
**US$100.00 total** budget for paid calls ("我给你100美元的budget，不需要限制在8美元", 2026-11-29, and "总的不超过100就行"
for the OpenAI trial). Owner: the coordinator. Every lane appends to it; per-lane detail stays in the owning
design's ledger (linked per row).

## Rules

1. **Before** a paid call or batch, read the running total below (on `origin/main`, plus any rows in open PRs
   not yet merged). Refuse the call if `running total + worst-case cost of this call or batch > 100.00`, and ask
   the operator.
2. **After** each call or batch, append one row (date, lane/PR, provider and model, calls, cost, new running
   total, detail link). A live-metered lane (e.g. the LM trial) updates its row with the current figure from its
   meter, at least at the end of each session.
3. Failed calls that cost nothing are recorded in the lane's own ledger; here only if they cost money.
4. Keys are sourced from `~/.config/mineworld/secrets.env` only inside the calling command; never read, printed,
   copied or committed.

## Ledger

| Date | Lane / PR | Provider · model | Calls | Cost (USD) | Running total (USD) | Detail |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-11-29 | S33-h #601 (Lakeside 2D sprites, round 1) | OpenAI Images · `gpt-image-2.5-flare` | 20 (+22 refused, $0) | 1.54 | 1.54 | `pr-s33h-2d-parity.md` §15 on `mvp0/pr-s33h`; sidecars `presentation/mineworld-default/2D/candidates/lakeside/` |
| 2026-11-29 | OpenAI LM trial (luna NPCs), metered | OpenAI · `gpt-5.6-luna` | 1 160 (as of 2026-11-29 late PT) | 0.52 | 2.06 | `~/mineworld-worktrees/trial-luna/trial/spend.py` (live meter; re-read it and update this row) |

**Running total: US$2.06 of US$100.00** (last updated 2026-11-29 by the S33-h lane; moved into the repository
unchanged by the coordinator, 2026-11-29).
