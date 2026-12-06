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
| 2026-12-06 | #565 dialogue gate on luna (operator ruling 2026-12-06: acceptance on both models; task allowance US$3) | OpenAI · `gpt-5.6-luna` | 7 (warm-up 1 + 5 answered + 1 preempted in flight) | 0.0031 (upper bound) | 2.0631 | `pr-playable-dialogue-memory.md` §11.28 on `mvp0/pr-dialogue-b-followup`; cassettes in `dialogue-memory-evidence/live-gate-20261206-luna/` |
| 2026-12-06 | #565 follow-up: attribution-rule check on luna (turn-7 replay ×4, allowance US$0.01) | OpenAI · `gpt-5.6-luna` | 4 | 0.0019 | 2.0650 | `pr-playable-dialogue-memory.md` §11.29; answers in `dialogue-memory-evidence/attribution-probe-20261206/` |

| 2026-12-06 | #565 follow-up: attribution probes A (wording 2) and B (fact + quote schema), turn-7 replay (allowance US$0.05) | OpenAI · `gpt-5.6-luna` | 12 (A 4, B 8 incl. 4 re-asks) | 0.0068 | 2.0718 | `pr-playable-dialogue-memory.md` §11.30; answers in `dialogue-memory-evidence/attribution-probe-ab-20261206/` |

**Running total: US$2.0718 of US$100.00** (last updated 2026-12-06 by the dialogue PR-B follow-up lane).

**Luna running total (operator's luna pre-approval, US$20.00, 2026-12-06): US$0.5318** — the 2026-11-29 trial
US$0.52 + the 2026-12-06 #565 gate US$0.0031 + the attribution-rule check US$0.0019 (7 756 input + 307 output
tokens, measured) + the A/B probes US$0.0068 (A: 7 860 + 402; B: 16 583 + 1 192 tokens, measured).

Cost of the 2026-12-06 row, from the cassettes' recorded usage at the prices the trial recorded
(`https://developers.openai.com/api/docs/pricing`, read 2026-11-29: US$0.20 per 1M input tokens, US$1.20 per 1M
output tokens): 5 answered calls 8 403 input + 453 output tokens; warm-up 550 + 25; the preempted call's usage is
not reported, so it is bounded at 2 000 input + 256 output (the request size and the output cap). Total ≤ 10 953
input + 734 output tokens = US$0.0022 + US$0.0009 = **US$0.0031**.
