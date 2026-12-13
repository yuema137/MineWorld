# Pre-registration — T3: a vote changes a rule, and behaviour responds

**Status.** `DRAFT` pre-registration under the approved plan [`research-plan-social-sim.md`](research-plan-social-sim.md)
(APPROVED 2026-12-07).
- **Operator ruling (2026-12-09, plan §9 Q-RP-9).** The persuasion confirmatory sessions are approved; the budget is
  US$100 with a hard stop at US$95.0; confirmatory n comes from the pilots, at most 7 per arm, and more goes back to
  the operator. The talk-forbidden arms return as a matched pair, because they add evidence (below).
- No luna call is made before #751 and #768 merge and the coordinator gives the go.

**Base.** `origin/main @ 0d446145b`. Worlds come from `_evidence/exp-social-2/scripts/make_variants.py`; decision lists
from `scripts/gen_decisions.py`.
**Author.** Delegated Claude subagent, lane `exp-social-1` (batch 2).

---

## 1. Questions and interaction channel

- **(a) Persuasion: the theme's interaction claim.** Does what people say to each other change how they vote?
- **(b) Response: secondary.** When the fine is in force, do workers become more punctual?
  - On its own, (b) is close to single-person accounting (S-4).
  - It counts toward T3 only as the behavioural half of "a rule people voted in, and the behaviour it changes".

## 2. Worlds

| World | What it is |
| --- | --- |
| `mt-jobs` | Market Town with 6 jobs. The original Alice (café), Felix (store) and Ivan (newsstand), plus Bob (newsstand 11:00–16:00), Carol (store 07:00–12:00) and Erin (café 13:00–18:00). Each new shift lies inside the person's routine time at that place; same wage; no production. |
| `mt-jobs-ballot` | `mt-jobs` governed as GOV-a's test variant does: `governance` enabled; everyone but the visitor and the wanderer tagged `resident`; `configure/employment.yaml` with `{ while: lateness-fines, deduction_enabled: true, per_late_minute: 5, cap_per_shift: 300 }`; a ballot on `lateness-fines` (electorate `resident`, quorum 3, pass 501 ‰) opening day 1 at 07:00 for 2 400 minutes. |
| `mt-jobs-ballot-advocate` | As above. Grace's persona gains a fact about her: "She thinks late staff should pay a fine." Grace is a voter without a job. |
| `mt-jobs-resp` | `mt-jobs` governed, with **the response workaround** (§3): a ballot of three jobless voters (Dev, Grace, Hana; tag `voter`), day 0 at 07:30, for 120 minutes. |

Commute is `at-boundary` in every arm (decision lists), so lateness occurs. 12 people.

## 3. Workaround for #769 (to be swapped when fixed)

The plan's H3.4 calls for the Provision **in force by configuration** (`in_force: true` at genesis), against a
configured-but-not-in-force placebo.

On `main @ 0d446145b` that is **silently inert** (issue #769). `employment` never applies its `while:` entry to a
Provision in force at genesis. Pilot: 16 `late-for-shift`, 0 `provision-applied`, 0 `wage-deduction-due`.

**Workaround, for the pilots and until #769 is fixed:**
- A ballot of three jobless voters (Dev, Grace, Hana) opens on day 0 at 07:30 and closes at 09:30.
- In the **on** arm their stance base is 2 000 ‰. They always vote yes, so the fine is in force from about 09:30 on
  day 0.
- In the **off** arm their base is −1 000 ‰. They always vote no, so the fine is never in force.
- Both arms show the same provisions line and the same ballot in every prompt; only the outcome differs.
- The workers whose response is measured never vote, so their behaviour cannot set the outcome.

Pilot (`rule`, seed 1, 3 days):
| Arm | `provision-enacted` | `wage-deduction-due` | `late-for-shift` |
| --- | --- | --- | --- |
| on | 1 | 15 | 16 |
| off | 0 | 0 | 16 |

Identical lateness under `rule` is what the scripted null predicts.

**One design for the whole study (red-team F2 on #770).** The certain-ballot design above is used for **every**
H3.4 session: scripted, pilot and confirmatory.
- If #769 is fixed while this study runs, the study does not switch. It finishes under the certain-ballot design,
  because the two designs also differ in what the workers' prompts show (an enacted ballot against a Provision
  configured in force). Pooling them would mix two treatments in one test.
- A later study may use `in_force` at genesis, as a separate study.

**One exclusion window (red-team N3).** Shifts starting before **day 0 10:00** are excluded from every H3.4 lateness
count, in every arm. The ballot closes at 09:30, and `scripts/t3_analyse.py` uses `WINDOW_START` = 10:00.

**Manipulation check for every session (red-team F1).** Every response session must show `provision-enacted` in the
**on** arm and its absence in the **off** arm. Each scripted response arm must show this in 30 of 30 seeds. A session
that fails the check is **void**: it is excluded and reported.

## 4. Arms and seeds

| Arm | World | Seats | Decision list | Seeds | Days |
| --- | --- | --- | --- | --- | --- |
| S-ballot-{rule,mot}-p{300,500,700} | ballot | all scripted | `t3-<model>-p<base>` | 1…30 | 7 |
| S-advocate-{rule,mot}-p500 | ballot-advocate | all scripted | `t3-<model>-p500` | 1…30 | 7 |
| S-resp-{on,off}-{rule,mot} | resp | all scripted | `t3-resp-<on/off>-<model>` | 1…30 | 3 |
| L-persuade-{adv,noadv} | ballot-advocate / ballot | all luna | stance not used by LM | pilots 101–102; confirmatory 1…n, n ≤ 7 (Q-RP-9) | 3 |
| L-resp-{on,off} | resp | the 6 workers on luna; voters and others scripted | `t3-resp-<on/off>-rule` for the scripted seats | 1…5 each, paired | 3 |
| L-cut-adv, L-cut-noadv | ballot-advocate / ballot, `talk` forbidden everywhere | all luna | — | 1…3 each | 3 |
| Q-persuade | ballot / advocate | all Qwen | — | 1…3 each | 3 |

**LM settings:**
- `shuffle_people = true` for every LM seat in a session (#768 N1).
- MA-3b lockstep and record mode; `summarize = "none"`.
- Every chosen person-targeted offer's list position is recorded (#768 R-766-6).

### Pending: LM-guard suppression by arm (to be pre-registered when #811 freezes)

The #811 review (conversation closings, coordinator 2026-12-09) flags that the planned LM-controller guard skips
consults on repeated lines once a conversation has 4 or more lines. In T3 that could suppress the advocate's
repeated persuasion lines in one arm only, on the outcome's causal path. When #811 freezes, this pre-registration
adds:
- guard-suppression counts by arm, as a reported measure;
- a stop rule if the arms differ, with its threshold set in that revision.

The guard keeps digits in its normal form, so counteroffers stay distinct. `loop_share.py` maps digits to `#`
because it measures degeneracy, not the guard; the two normal forms are different on purpose. Until #811 freezes,
nothing here changes.

#811 r2 (coordinator FYI, 2026-12-09): the guard counts suppressed consults per seat by reason (`closed`, `repeat`,
`budget`), so the by-arm measure reads those counts directly. Closings by `how` (silence, farewell, length, begun-anew; `scripts/closings.py`, CC-a) are reported by arm beside them. A guard that suppresses one arm's replies then shows up twice: as suppressed consults and as a different mix of closings. Its Gate 1 sets independent cost and length gates:
US$ per LM seat-day ≤ 0.012, calls ≤ 26, median lines ≥ 2, median minutes ≤ 11. The cost re-estimate session
(plan §8) checks against them. Q-CC-11 is the operator's.

### Normal life: a validity check on every LM session (pre-registered 2026-12-12, before any run)

Operator direction, 2026-12-12: "社会模拟我们一定要让人们正常生活 而不是纯对话；越真实越好" ("in social simulation people must
live normal lives, not only converse; the more realistic the better"). A session is evidence only if its LM people
lived recognisable days: sleep, meals, work and pay, errands, moving between places, with talk as one part of life.

- **Measure.** `scripts/daylife.py` on extracted facts. The world begins at 07:00, so person-day d is
  [07:00 + d days, 07:00 + d + 1 days). Each minute of a person-day is assigned once, in the order sleep > meal >
  work > travel > talk > idle:

  | Category | Interval |
  | --- | --- |
  | sleep | `fell-asleep` to the next `woke` |
  | meal | `meal-ended` [started, at] |
  | work | `shift-ended` [at − worked, at] |
  | travel | `walk-started` to the next `walk-ended` |
  | talk | `conversation-ended` [first line, last line], at least 60 s |
  | idle | the rest |

  Talk is also reported non-exclusively, as the union of conversation time including talk at work.
- **Reference.** U.S. Bureau of Labor Statistics, *American Time Use Survey — 2025 annual averages*, Table 1, "Time
  spent in primary activities", people 15 and over, average hours per day
  (<https://www.bls.gov/news.release/atus.t01.htm>, read 2026-12-12):

  | ATUS activity | Hours per day (all persons) | Hours per day (people who did it) |
  | --- | --- | --- |
  | Sleeping | 9.03 | 9.04 (99.9 % sleep on a given day) |
  | Eating and drinking | 1.21 | 1.25 (96.9 % eat) |
  | Working | 3.03 | 7.65 (39.6 % work on a given day) |
  | Purchasing goods and services | 0.69 | 1.74 |
  | Household activities | 1.99 | 2.46 |
  | Leisure and sports | 5.16 | — |
  | Socializing and communicating | 0.58 | 1.92 (30.4 %) |

  ATUS counts related travel inside each category (its footnote 1). The world's separate travel share is therefore
  reported, not compared.
- **Report.** Mean hours per person-day by category, for LM people and, as a reference, for scripted people,
  beside the ATUS column.
- **Flags per LM person-day.** These are gross-deviation thresholds, fixed now from ATUS, not fitted to any session:

  | Flag | Condition | Basis |
  | --- | --- | --- |
  | `sleep_low` | sleep < 4 h | ATUS 9.03 h |
  | `sleep_high` | sleep > 16 h | |
  | `no_meal` | no meal ended | 96.9 % eat on a given day |
  | `talk_high` | non-exclusive talk > 4 h | about 2 × the 1.92 h of people who socialised |
  | `work_low` | a shift ended with worked < 50 % of its scheduled length | |
  | `still` | no `person-entered-place` | never moved between places |

  A person-day with any flag is abnormal.
- **Verdict.** A session is **INVALID** when more than **25 %** of its LM person-days are abnormal. An invalid
  session is kept in the evidence, excluded from the primary test, and counted by arm. It is subject to the same
  guards as the loop-share rule: the theme stops on an arm difference of 2 or more; seed pairs are removed and
  replaced from the pre-listed seeds 61–65; the n floor is re-checked; and an all-seeds sensitivity analysis is
  reported. The verdict file is committed with its hash before outcomes are read, as for loop share.
- **Applied to round 1 (exploratory, after the fact; the thresholds were set from ATUS, not from it).** 12 of 12 LM
  person-days were abnormal, so the session is INVALID.
  - The LM workers **never slept**: 0 h in 2 days, against 9.03 h.
  - 7 of 12 LM person-days had no place change.
  - 2 had no meal.
  - 2 talked more than 4 h.

  Evidence: `evidence/experiments-2/explore-round1.md` §6.

### Loop share: a degeneracy check on every LM session (r2, after red-team review 2026-12-09)

Added after exploratory round 1 (`evidence/experiments-2/explore-round1.md`, F1). In the one session run, LM people
answered each other every stride, and the LM speakers' normalised loop share was 0.789. **All LM sessions are on
hold** until the conversation norm and the LM-controller guard merge (operator ruling 2026-12-09: "世界规则 +
控制器兜底", world rules plus a controller safeguard). Red-team review: `_reviews/prereg-loopshare-20261209.md`
(F1–F4, applied here).

- **Measure.** `scripts/loop_share.py`, run on facts extracted with utterance text. Every session of this study is
  extracted with `--keep-text`.
  - **Normal form:** NFC, casefold, whitespace collapsed, punctuation removed, digits mapped to `#`.
  - **Repeat:** a line whose normal form equals any of the speaker's **last 3** lines to the same listener. So
    alternation (A, B, A, B) and near-duplicates count. A line with no listener is keyed to "-".
  - **Reported per session:**
    - `norm_share`, **the gate**: repeats in normal form over lines in scope;
    - `exact_share`, the same on raw text;
    - `distinct_ratio`, distinct normal forms over lines, a model-free signal;
    - `top_pair_share`;
    - `longest_run`: consecutive repeats on one (speaker, listener) key; a non-repeat ends the run.
- **Scope (F2).** The gate counts **only LM speakers' lines** (`--lm-speakers` = the Person ids of the seats the arm's decision list assigns to `lm`, derived by
  `scripts/lm_speakers.py` from `mineworld decisions … --json`, the world's person files and `people.tsv`; red-team N4). In mixed worlds the scripted speakers' lines are excluded. `rule`'s replies are templated (plan G-22), so
  scripted loop share is high by design. It is reported as a **reference** row and **never gates**.
- **Bound (F3).** **B = 0.10, fixed now**, before any further session. The cost re-estimate session after the fix
  is a pilot outside the confirmatory data. Through a recorded amendment it may **tighten** B, never loosen it.
- **Amendment LS-1 (pre-confirmatory, 2026-12-12; operator ruling relayed by the coordinator).** "loop_share's repeat
  window stays within one conversation. Re-greetings in later conversations are not repeats."
  - The window of the last 3 lines now holds only the current conversation's lines.
  - A `conversation-started` or `conversation-ended` fact for the pair (CC-a, conversation v7) empties both
    speakers' windows and ends their runs. Facts are taken in id order.
  - A file without those facts, and any line with no listener, falls back to 300 s of silence in the pair
    (conversation's default `gap`).
  - B stays **0.10**. The gate, the scope (LM speakers only) and every guard are unchanged.
  - Made before any confirmatory session, and recorded in every pre-registration.
  - Values under LS-1:

    | Session | LM-speaker `norm_share` | Lines | Verdict at B = 0.10 |
    | --- | --- | --- | --- |
    | Round 1 (x-t3-resp-on-s201, before CC-a and CC-b) | **0.778** | 2 021 | degenerate |
    | CC-b Gate 1 (`_evidence/cc-b/gate1/s1`, re-extracted from a copy of its save) | **0.020** | 101 | under B |

    Gate 1's spoke-only file under the 300 s fallback gives the same 0.020.
- **Degenerate session.** An LM-scoped session with `norm_share` > B. It is kept in the evidence and excluded from
  the primary test, with the count stated.
- **Guards on exclusion (F4).** Degeneracy can depend on the arm, so exclusion selects on a post-treatment
  variable. Therefore:
  - **Counts by arm** are reported for every contrast.
  - **If two arms of one contrast differ by 2 or more** degenerate sessions, the theme stops and goes back to the
    coordinator.
  - **Pairing.** A degenerate seed is removed from both arms of its paired contrast.
  - **Replacement seeds, pre-listed now, used in this order:** 61, 62, 63, 64, 65. A replacement seed runs in
    every arm of the contrast, including its free scripted baselines.
  - **Floor.** The sign-flip floor (n ≥ 5; n ≥ 6 where Holm applies) is checked after removal and replacement. If
    replacements run out below the floor, the theme stops.
  - **Sensitivity.** Every primary test is also reported on **all seeds**, degenerate ones included, beside the
    gated result. A verdict that holds only in one of the two is reported as such.
- **Mechanical order (F4).** Exclusions are fixed before any outcome is computed:
  - `loop_share.py --out` writes the session's degeneracy file;
  - the file is committed with a record file holding its SHA-256 (`shasum -a 256 FILE > FILE.sha256`);
  - every LM outcome script starts with `gate.require(record, labels)` (`scripts/gate.py`). That call refuses to
    run if the file is missing, its hash differs from the committed record, any row's bound exceeds 0.10, or any
    session label the script uses has no row (red-team N1–N3). It returns the degenerate labels to exclude.
  - Report only (N5): `ack_share`, the share of repeats that are 1–2 word acknowledgements. It never enters the
    gate.
- **Closings (CC-a, conversation v7; added 2026-12-12).** Every LM world of this study carries the research
  closings content: `longest_minutes: 53, part_after_length: true` (Q-CC-2), built by `make_variants.py … --closings`
  into `worlds-v7/`. `scripts/closings.py` reads each `conversation-ended` fact's `how` field and reports, per
  session and by arm:
  - counts by `how`: silence, farewell, length, begun-anew;
  - median lines and minutes;
  - the longest conversation.

  A `length` closing means a pair reached the 53-minute anti-degeneracy backstop. The share of LM conversations
  ending by `length` is reported beside loop share as a second degeneracy signal. It is **report only**; the gate
  stays `norm_share` > B.
  The validation run (`rule`, seed 1, 2 days, `worlds-v7/mt-two-quarters-decay30`) read 193 conversations, all
  `how: silence`. It also confirmed F2: `rule`'s reference loop share is 0.150, above B, because its replies are
  templated.
  - The scripted arms' existing analyses are not gated (F2).

## 5. Hypotheses

Tests follow plan §2.1: the exact one-sided sign-flip test on d_s − Δ, paired by seed, with a t-interval.

| ID | Level | Hypothesis | Test and threshold | Counts against |
| --- | --- | --- | --- | --- |
| H3.1 | 2 | Scripted votes aggregate stance data | P(enacted) monotone in p over 300/500/700 (30 seeds each, bootstrap CIs ordered); P(enacted \| p = 500) ∈ (0.2, 0.8) | not monotone |
| H3.2 | 2 | An enacted fine moves money | `wage-deduction-due` > 0 in every enacted run, 0 in every failed run | any exception |
| **H3.3 (primary)** | 4 | luna voters are persuaded by talk | d_s = yes share (advocate) − yes share (no advocate), paired by seed, Δ = 0.15. Scripted: the same difference is 0 ± 0.05 (they ignore persona and talk) | not significant |
| H3.4 | 4 (secondary) | luna workers respond to a fine in force | d_s = late minutes per worker-shift (on) − (off), excluding day 0 until 10:00, decreasing, Δ = 30 % of the off mean; tested on −d_s − Δ. Scripted ratio 1.0 ± 0.1 | not significant |
| H3.5 | 4 (report) | Qwen, same protocol | reported | — |

**Measurement of yes share (red-team F3 on #770).** `voted` is disclosed only to the voter, so the union of
`perceived --json` streams contains every vote.
- **Grace's vote is excluded in both arms**: as the advocate, and as an ordinary luna voter in the no-advocate arm.
  The electorates compared are therefore identical.
- **Primary session value:** yes share of the cast non-Grace votes.
- **When no non-Grace vote is cast** in a session, its primary value is undefined. A pair with an undefined session
  is given d_s − Δ < 0: it counts against, like a zero (plan §2.1 item 1), so the test never gains from
  abstention.
- **Reported beside it:** **turnout** (non-Grace votes cast ÷ non-Grace electorate) and **yes share of the
  electorate** (non-Grace yes ÷ non-Grace electorate), which is secondary. Persuasion may move abstention as well as
  choice.

**Leakage (red-team F4 on #770; reinstated by Q-RP-9).** The phrase audit (§6) checks that the advocate's sentence
appears only in Grace's persona. In addition, the red team's **matched talk-forbidden pair** runs:
- **L-cut-adv** (advocate world, `talk` forbidden everywhere) and **L-cut-noadv** (ballot world, `talk` forbidden
  everywhere), all luna, 3 sessions each, seeds 1–3.
- **H3.3-c (check, not tested):** cut-adv − cut-noadv yes share (cast, non-Grace), per seed. Its interval must include
  0. Without talk, Grace's view can reach the other voters only by leakage. Comparing the two cut arms with each
  other avoids confounding the advocate with the mere availability of talk.
- The worlds `mt-jobs-ballot-cut` and `mt-jobs-ballot-advocate-cut` are added to `make_variants.py` before the pilots.

## 6. Prompt-leak audit

- Forbidden phrases in persona or system text: "vote", "campaign", "persuade", "convince", "should vote".
- The advocate's sentence states her view as a fact about her, and is checked against that list.
- The Provision's text is GOV-a's neutral title, "Fines for lateness".

## 7. Cost

- Basis: **US$0.015 per LM seat-day**, measured in CC-b Gate 1 (`_evidence/cc-b/gate1/`, PR #819 §14) and accepted by the operator on 2026-12-11; 11 LM seats in an all-LM Market Town session (plan §7, measured basis). The pilots re-measure it before the confirmatory block. About **US$0.495** per 3-day all-LM session; **US$0.27** for the response arm (6 LM seats).
- Pilots: 2 × (adv + noadv) = US$1.98; they estimate SD_d for H3.3.
- Persuasion, confirmatory at n ≤ 7: 7 × 2 = US$6.93. Talk-forbidden matched pair: 3 + 3 = US$2.97.
- Response, n ≤ 7: 7 × 2 = US$3.78.
- **T3 at n = 7: US$15.66.** At n = 5: US$12.60.
- Plan total at n = 7 in every theme: US$82.07, with a margin of US$9.93 under the US$95.0 hard stop after the US$3 exploratory allowance (plan §7).
- **Stop:** n > 7, or a cost above the estimate, returns to the operator.

## 8. What this does not show

- The median-voter theorem or Meltzer–Richard: there is no one-dimensional or redistributive vote (level 0).
- Persuasion among people with held positions: there is no Stance (G-6).
- Long-run compliance: only 3 days.

## 9. Phase-1 status (scripted arms, run 2026-12-07 on `0d446145b`)

**Exploratory context only (2026-12-12).** These runs used the old `run` cadence (stride 30, pace 900) and pre-home, pre-closings worlds (plan §8). The scripted baselines are re-run on `worlds-v7` at the hosted cadence (`--stride 12 --pace 60`) before any confirmatory use.

30 seeds per arm, faults 0. Evidence: `evidence/experiments-2/results/phase1-t3.tsv` and per-run `t3.tsv`.

| Arm | P(enacted) | yes share (cast, non-Grace) | turnout | late min per shift (from day 0 10:00) | deductions per run |
| --- | --- | --- | --- | --- | --- |
| rule p = 300 | 0.17 [0.03, 0.30] | 0.29 | 0.89 | 32.2 | 3.9 |
| rule p = 500 | 0.50 [0.33, 0.67] | 0.48 | 0.89 | 32.2 | 11.9 |
| rule p = 700 | 0.77 [0.60, 0.90] | 0.64 | 0.89 | 32.2 | 18.5 |
| motivated p = 300 / 500 / 700 | 0.17 / 0.50 / 0.77 | same as rule | 0.89 | 30.0 | 4.1 / 12.3 / 18.7 |
| advocate, rule / motivated, p = 500 | 0.50 / 0.50 | identical to no-advocate, seed by seed | 0.89 | — | — |
| response on, rule / motivated | 30/30 enacted | — | — | 26.8 / 26.4 | 14.5 |
| response off, rule / motivated | 0/30 enacted | — | — | 26.8 / 26.4 | 0 |

- **H3.1 holds.** P(enacted) is monotone in p, and P(enacted | p = 500) = 0.50 ∈ (0.2, 0.8).
- **H3.2 holds.** Deductions occur in every enacted run and in no failed run (0 violations in 240 runs).
- **F1 manipulation check:** 30/30 in every response arm.
- **Scripted nulls as registered.**
  - The advocate changes nothing: scripted seats ignore personas and talk, so the H3.3 baseline is 0 exactly.
  - Lateness is identical on and off under both scripted controllers, so the H3.4 baseline ratio is 1.00.
- Turnout is 8/9: Otto holds the `resident` tag but is not a seat, so he never votes.
