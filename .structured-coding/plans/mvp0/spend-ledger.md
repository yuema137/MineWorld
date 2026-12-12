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
| 2026-11-29 | OpenAI LM trial (luna NPCs), metered | OpenAI · `gpt-5.6-luna` | 1 166 (meter re-read 2026-12-06: US$0.5250) | 0.53 | 2.07 | `~/mineworld-worktrees/trial-luna/trial/spend.py` (live meter; re-read it and update this row) |
| 2026-12-06 | MVP-0A trial, check 10 on luna (docs/trial-a-final) | OpenAI · `gpt-5.6-luna` | 51 (92 718 in, 4 204 out tokens) | 0.02 (0.0236) | 2.09 | `trial-a-social-sim.md` check 10; metered by a copy of `trial-luna/trial/spend.py` with a US$2.00 hard stop |
| 2026-12-06 | #565 dialogue gate on luna (operator ruling 2026-12-06: acceptance on both models; task allowance US$3) | OpenAI · `gpt-5.6-luna` | 7 (warm-up 1 + 5 answered + 1 preempted in flight) | 0.0031 (upper bound) | 2.0917 | `pr-playable-dialogue-memory.md` §11.28; cassettes in `dialogue-memory-evidence/live-gate-20261206-luna/` |
| 2026-12-06 | #565 follow-up: attribution-rule check on luna (turn-7 replay ×4, allowance US$0.01) | OpenAI · `gpt-5.6-luna` | 4 | 0.0019 | 2.0936 | `pr-playable-dialogue-memory.md` §11.29; answers in `dialogue-memory-evidence/attribution-probe-20261206/` |
| 2026-12-06 | #565 follow-up: attribution probes A (wording 2) and B (fact + quote schema), turn-7 replay (allowance US$0.05) | OpenAI · `gpt-5.6-luna` | 12 (A 4, B 8 incl. 4 re-asks) | 0.0068 | 2.1004 | `pr-playable-dialogue-memory.md` §11.30; answers in `dialogue-memory-evidence/attribution-probe-ab-20261206/` |
| 2026-12-06 | Experiments 1, B1-DIFF-LM (research/experiments-1) | OpenAI · `gpt-5.6-luna` | 190 (345 605 in, 19 904 out tokens) | 0.0930 | 2.1934 | `research-use/experiments-1-findings.md` §3.10; lane meter `evidence/experiments-1/lm/spend.py`, US$1.00 stop per session, lane cap US$5 |
| 2026-12-08 | MVP-0A dry run, check 10 on luna, two sessions (10 + 5 min), on `be60c2bec` (docs/mvp0a-checklist-fixes) | OpenAI · `gpt-5.6-luna` | 42 (74 872 in, 3 408 out tokens) | 0.0191 | 2.2125 | `_evidence/mvp0a-dryrun-20261208/trial/luna/`; cost from the recorded cassettes at US$0.20 / US$1.20 per 1M |
| 2026-12-08 | MVP-0A dry run, check 10 on luna re-run from the corrected checklist (G-1, one `[budgets]` table) | OpenAI · `gpt-5.6-luna` | 43 (76 900 in, 3 804 out tokens) | 0.0199 | 2.2324 | `_evidence/mvp0a-dryrun-20261208/trial/luna-rerun/`; cost as above |
| 2026-12-09 | Research exp-social-1, **exploratory** phase 2c (plan §8), session x-t3-resp-on-s201 (T3 response, fine in force; 6 workers on luna, 2 days, lockstep, on `dbbe7f087`) | OpenAI · `gpt-5.6-luna` | 2 131 (3 848 009 in, 169 002 out tokens) | 0.9724 | 3.2048 | `_evidence/exp-social-2/explore/x-t3-resp-on-s201/`; metered by `explore/spend.py` (US$0.20 / US$1.20 per 1M), exploratory allowance US$3.00; findings `research-use/evidence/experiments-2/explore-round1.md` |

**Running total: US$3.2048 of US$100.00** (last updated 2026-12-09 by the research exp-social-1 lane, exploratory phase 2c; before it, 2026-12-08 by the MVP-0A dry-run lane; before that,
2026-12-06 by the experiments-1 lane, #743, reconciling with #718). The running totals of the last four rows continue from the exact sum before them, US$2.0886 (1.54 + 0.5250 +
0.0236), not from the rounded 2.09.

**Luna running total (test LM `gpt-5.6-luna`): US$1.6648** (the US$20 pre-approval is superseded by the operator's US$100 budget with a US$95.0 hard stop, plan §9 Q-RP-9; 2026-12-09 exploratory US$0.9724 added) — the 2026-11-29 trial
US$0.5250, the 2026-12-06 MVP-0A check 10 US$0.0236, the #565 gate on luna US$0.0031, the attribution-rule check
US$0.0019 (7 756 input + 307 output tokens, measured), the A/B probes US$0.0068 (A: 7 860 + 402; B: 16 583 +
1 192 tokens, measured), the experiments-1 sessions US$0.0930 (345 605 input + 19 904 output tokens, measured), and the 2026-12-08 MVP-0A dry
run's check 10 US$0.0191 plus its re-run from the corrected text US$0.0199 (measured). It is part of the US$100.00 total above, not in addition to it.

Cost of the #565 gate row, from the cassettes' recorded usage at the prices the trial recorded
(`https://developers.openai.com/api/docs/pricing`, read 2026-11-29: US$0.20 per 1M input tokens, US$1.20 per 1M
output tokens): 5 answered calls 8 403 input + 453 output tokens; warm-up 550 + 25; the preempted call's usage is
not reported, so it is bounded at 2 000 input + 256 output (the request size and the output cap). Total ≤ 10 953
input + 734 output tokens = US$0.0022 + US$0.0009 = **US$0.0031**.

**Exploratory running line (research phase 2c, plan §8): US$0.9724** — x-t3-resp-on-s201 US$0.9724 (2026-12-09). Allowance US$3.00 inside the US$95.0 stop.
