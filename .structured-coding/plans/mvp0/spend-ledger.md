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
| 2026-12-06 | B2 fact recalls (mvp0/pr-dialogue-b2-impl): the §6 live gate on luna (pre-approval US$20, stop at US$5) | OpenAI · `gpt-5.6-luna` | 9 (warm-up 1 + 7 answered, 2 of them content re-asks + 1 charged without usage) | 0.0045 (upper bound) | 2.1979 | `pr-dialogue-b2-fact-recalls.md` §12; cassettes in `dialogue-memory-evidence/live-gate-20261206-b2-luna/` |
| 2026-12-07 | B2 fact recalls: the §6 live gate on luna, rerun at `4811dc209` after the operator's 2026-12-07 rulings (FAIL on turn 7, recorded) | OpenAI · `gpt-5.6-luna` | 9 (warm-up 1 + 7 answered + 1 without usage) | 0.0046 (upper bound) | 2.2025 | `pr-dialogue-b2-fact-recalls.md` §12; `dialogue-memory-evidence/live-gate-20261207-b2-luna/` |
| 2026-12-07 | B2 fact recalls: re-ask probe of that turn 7 (4 + 4 draws) | OpenAI · `gpt-5.6-luna` | 8 (17 284 in, 1 202 out tokens, measured) | 0.0049 | 2.2074 | `dialogue-memory-evidence/reask-probe-20261207/` |
| 2026-12-07 | B2 fact recalls: the §6 live gate on the local Qwen 9B pin `9c36a8f31547` at `98fa02548`: **(e) FAIL, recorded as a Qwen 9B model limitation, not blocking (operator ruling 2026-12-07)**. (a)–(d) hold; turn 7's place fact "bag moved to the theatre" is `value_missing` against the correction line ("moved" is not in it; §2 fail-closed inflection); its re-ask was unaffordable: warm-up 1 + ledger 9 = 10 = cap, content re-asks per turn 1, 1, 0, 0, 0 | Ollama (local) · `qwen3.5:9b-q4_K_M-mwgate` | 10 | 0 | 2.2074 | `dialogue-memory-evidence/live-gate-20261207-b2-qwen/`; `pr-dialogue-b2-fact-recalls.md` §12 |
| 2026-12-07 | B2 fact recalls: the §6 live gate on luna at `3ff9d976c` (PASS) | OpenAI · `gpt-5.6-luna` | 9 (warm-up 1 + 7 answered + 1 without usage) | 0.0044 (upper bound) | 2.2118 | `dialogue-memory-evidence/live-gate-20261207-b2-luna-2/` |
| 2026-12-08 | B2 fact recalls: red team 774-771 N3, one fresh 8-minute luna session (Market Town, trial-A check 10 setup; not the gate's conversation) | OpenAI · `gpt-5.6-luna` | 13 (23 466 in, 1 360 out tokens, measured) | 0.0063 | 2.2181 | `dialogue-memory-evidence/luna-session-20261208-n3/` |
| 2026-12-08 | MVP-0A dry run, check 10 on luna, two sessions (10 + 5 min), on `be60c2bec` (docs/mvp0a-checklist-fixes) | OpenAI · `gpt-5.6-luna` | 42 (74 872 in, 3 408 out tokens) | 0.0191 | 2.2372 | `_evidence/mvp0a-dryrun-20261208/trial/luna/`; cost from the recorded cassettes at US$0.20 / US$1.20 per 1M |
| 2026-12-08 | MVP-0A dry run, check 10 on luna re-run from the corrected checklist (G-1, one `[budgets]` table) | OpenAI · `gpt-5.6-luna` | 43 (76 900 in, 3 804 out tokens) | 0.0199 | 2.2571 | `_evidence/mvp0a-dryrun-20261208/trial/luna-rerun/`; cost as above |
| 2026-12-11 | CC-b Gate 1 (research-use, #819; Q-CC-9 allowance US$1.00 from the experiments-2 exploratory allowance): live check + session s1 | OpenAI · `gpt-5.6-luna` | 207 (357 149 in, 17 159 out tokens): live check 6, s1 201 | 0.0920 | 2.3491 | `research-use/pr-conversation-closings.md` §14.6; `_evidence/cc-b/gate1/` (cassettes), meter `gate1/spend.py` at US$0.20 / US$1.20 per 1M |
| 2026-12-11 | #812 F4 root-cause probe (#820; allowance US$0.05, coordinator 2026-12-11) | OpenAI · `gpt-5.6-luna` | 102 (173 916 in, 5 223 out tokens) | 0.0411 | 2.3902 | `research-use/evidence/f4-812/probe-summary.txt`; answers in `_evidence/f4-812/` (the local Qwen re-check cost nothing) |
| 2026-12-13 | LDL Gate 1 (research-use, pr-lm-daily-life §9; allowance US$1.00, §13): live check (Alice, 1 day, cap 6) + session gate-s1 (6 workers, 2 days, cap 65) | OpenAI · `gpt-5.6-luna` | 835 (1 776 687 in, 98 318 out tokens): live check 12, gate-s1 823 | 0.4733 | 2.8635 | `research-use/pr-lm-daily-life.md` §14.5; `_evidence/lm-daily-life/gate/` (cassettes), meter `evidence/lm-daily-life/spend.py` at US$0.20 / US$1.20 per 1M |
| 2026-12-13 | LDL isolation session (operator ruling 2026-12-13 "照建议：先合并，再分离重跑": about US$0.5, hard stop US$0.90): all 11 seats on luna, arm A rhythm 60 (hard-stopped at day 1 09:05), arm B rhythm off (2 days), one aborted start | OpenAI · `gpt-5.6-luna` | 1 689 (3 375 124 in, 156 900 out tokens) | 0.8633 | 3.7268 | `research-use/pr-lm-daily-life.md` §14.6; `_evidence/lm-daily-life/iso/` (cassettes); same meter |
| 2026-12-14 | FR-1 Gate 1 (research-use, #861; allowance US$1.00, pr-fr-worded-facts §9.3): session 1 (stopped at day 1 10:54 by a defect, D-12) + session 2 (6 seats, 1 day) | OpenAI · `gpt-5.6-luna` | 468 (896 937 in, 42 957 out tokens): session 1 84, session 2 384 | 0.2309 | 3.9577 | `research-use/pr-fr-worded-facts.md` §15.8–15.9; `_evidence/fact-rendering/gate/` (cassettes) at US$0.20 / US$1.20 per 1M |
| 2026-12-22 | FR-1 re-Gate after N2 (one session, hard stop US$0.75, coordinator 2026-12-22): 6 seats, 1 day | OpenAI · `gpt-5.6-luna` | 455 (931 335 in, 44 497 out tokens) | 0.2397 | 4.1974 | `research-use/pr-fr-worded-facts.md` §15.11; `_evidence/fact-rendering/gate/fr1-gate-s201-n2/`; same prices |

**Running total: US$4.1974 of US$100.00** (2026-12-22 by FR-1 #861: main's US$3.7268 plus its two rows, US$0.4706; a lane merging after it adds its own rows to this figure). Before it, US$3.7268 (2026-12-13 by LDL: main's US$2.3902 plus its Gate 1 row, US$0.4733, and its
isolation row, US$0.8633; a lane merging after it adds its own rows to this figure). Before it, 2026-12-13 by #820, merged after #819: main's US$2.3491 plus
#812's probe row, US$0.0411. Before it, 2026-12-12 by CC-b #819: main's US$2.2571 plus its Gate 1 row, US$0.0920. Before it, 2026-12-11 by the merge of main into the B2 fact-recalls lane: its six rows, US$0.0247, then main's two MVP-0A dry-run rows, US$0.0390; before them, the experiments-1 lane,
#743, reconciling with #718). The running totals continue from the exact sum before them, US$2.0886 (1.54 + 0.5250 +
0.0236), not from the rounded 2.09.

**Luna running total (test LM `gpt-5.6-luna`): US$2.6574 of the pre-approved US$20.00** (2026-12-22: FR-1's US$0.4706 added to US$2.1868) (2026-12-13: LDL's Gate 1 US$0.4733 and isolation US$0.8633 added to US$0.8502) (2026-12-13: #812's probe US$0.0411 added to US$0.8091) (2026-12-12: CC-b Gate 1's US$0.0920 added to main's US$0.7171) (2026-12-08: the MVP-0A dry
run's check 10 US$0.0191 and its re-run from the corrected text US$0.0199, measured; the N3 session
US$0.0063; 2026-12-07: the B2 rows
below the first B2 gate add US$0.0139: the 4811dc209 gate 12 832 + 944 tokens answered, the probe 17 284 + 1 202, the
3ff9d976c gate 12 586 + 836, each gate with its warm-up 591 + 25 and one unreported call bounded at 2 000 + 256) — the 2026-11-29 trial
US$0.5250, the 2026-12-06 MVP-0A check 10 US$0.0236, the #565 gate on luna US$0.0031, the attribution-rule check
US$0.0019 (7 756 input + 307 output tokens, measured), the A/B probes US$0.0068 (A: 7 860 + 402; B: 16 583 +
1 192 tokens, measured) the experiments-1 sessions US$0.0930 (345 605 input + 19 904 output tokens, measured) and the B2 luna gate US$0.0045
(7 answered calls 12 830 input + 865 output, warm-up 591 + 25, measured from the cassettes; the one ledger call with
no recorded usage bounded at 2 000 + 256: ≤ 15 421 input + 1 146 output tokens = US$0.0031 + US$0.0014). It is part of the US$100.00 total above, not in addition to it.

Note (B2, red team 774-771 N6; no spend): the Milestone D recording re-recorded in `ee8fdf258` (scripted stub over
loopback, $0) shows the 3D consult's world `at` 25289 → 25287 and changed `latency_ms` values. Both come from the
recording run's wall-clock pacing (the real server runs on wall time, so each run's world instants and latencies
differ by a few seconds or milliseconds), not from the new prompt sentence; the answers, quotes and recalls are the
same.

Cost of the #565 gate row, from the cassettes' recorded usage at the prices the trial recorded
(`https://developers.openai.com/api/docs/pricing`, read 2026-11-29: US$0.20 per 1M input tokens, US$1.20 per 1M
output tokens): 5 answered calls 8 403 input + 453 output tokens; warm-up 550 + 25; the preempted call's usage is
not reported, so it is bounded at 2 000 input + 256 output (the request size and the output cap). Total ≤ 10 953
input + 734 output tokens = US$0.0022 + US$0.0009 = **US$0.0031**.

## Claude platform credit (Haiku): separate cap

**Authority (operator, 2026-12-12):** there is US$200 of Claude platform credit. Claude Haiku 5.5 (`claude-haiku-5-5`)
is the replication arm of the social-simulation experiments, and luna stays primary. The operator ruled "haiku那边你可以随便用":
**hard stop at US$190.00 cumulative**, and no per-run approval. Confirmatory runs still follow their pre-registration and gates.

This cap is **separate** from the US$100.00 total above and from luna's plan stop. Haiku rows are never added to the
running total above.

The rules above apply with US$190.00 in place of 100.00. Every Haiku call or batch gets a row here.

Prices are US$0.10 per 1M input tokens and US$0.50 per 1M output tokens for prompts of 100K tokens or fewer, and
US$0.50 / US$2.50 above that, decided per call. Cache reads are 0.1× and 5-minute cache writes 1.25× of the input
rate (claude-api reference, cached 2026-11-03). Design: `research-use/pr-haiku-backend.md` §5 D-H-7.

| Date | Lane / PR | Provider · model | Calls | Cost (USD) | Haiku running total (USD) | Detail |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-12 | Haiku backend design smoke check (docs/pr-design-haiku-backend) | Anthropic · `claude-haiku-5-5` | 14 (10 structured-output and thinking checks, 2 of them an accidental repeat; 4 prompt-caching checks) | 0.0024 (0.002394) | 0.0024 | `research-use/evidence/haiku-smoke-20261212/results.md`; token counts and cost per call measured from each response's usage |
| 2026-12-13 | HB-a C4: the §6 live dialogue gate on Haiku at `ba9765670` (#829; machine checks PASS) | Anthropic · `claude-haiku-5-5` | 9 (warm-up 1 + ledger 8: 6 recorded with usage, 2 sent without a recorded answer) | 0.0031 (upper bound; the 6 recorded calls measure US$0.001987 with cache reads and writes priced, the warm-up is priced uncached at 1 160 + 33 tokens, and each unrecorded call at the run's largest call) | 0.0055 | `dialogue-memory-evidence/live-gate-20261213-haiku/` |

**Haiku running total: US$0.0055 of the US$190.00 hard stop** (US$200.00 credit). Last updated 2026-12-13 by HB-a
(#829, C4).
