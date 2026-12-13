# Pre-registration — T6: people adapting their days to what happened to them

**Status.** `DRAFT`, red-team PASS after F1 (the exposure-safe primary D_adapt) and F2 (symmetric feasibility), 2026-12-09.
A pre-registration under the approved plan [`research-plan-social-sim.md`](research-plan-social-sim.md)
(APPROVED 2026-12-07). The operator approved T6 on 2026-12-09 (plan §9 Q-RP-9: budget US$100, hard stop US$95.0,
confirmatory n from the pilots, at most 7 per arm). It is to be red-teamed and frozen before the T6 pilots. No luna
call is made before #768 merges and the coordinator gives the go.
**Theme.** T6 of the plan (§4): a stretch target, level 4.
**Base.** `origin/main @ 0d446145b` (MA-3b #751 for lockstep LM runs). Worlds come from
`_evidence/exp-social-2/scripts/make_variants.py`.
**Author.** Delegated Claude subagent, lane `exp-social-1` (batch 2).

---

## 1. Question and interaction channel

Do people change their days because of what happened to them? In particular, do they go back to places where they
had good encounters, and away from places where they had bad ones?

The channel is between people:
- an encounter is two people's acts: an invitation, and its acceptance or decline;
- one person's changed itinerary changes whom the others meet, so the schedule itself becomes endogenous.

A scripted resident follows its authored routine, so its itinerary does not respond to encounters.

## 2. What `main` allows, and the perturbation the plan proposed

- The plan (§4 T6) proposed a perturbation on day 7: talk forbidden at the café, or the café's production halved.
- **This is not possible on `main` without code.** The Interaction List and entity data are genesis facts, and
  editing them at resume is refused as drift (MODULE_SPEC §4.2).
- A mid-run rule change exists only through a Provision, and **only `employment` answers Provisions** (`while:`
  entries, GOV-a). A talk ban or a production change by Provision would need `conversation` or `employment` to
  declare such entries. That is a new gap, **G-20**: only employment answers Provisions; owner each pack's
  Interaction List section.
- T6 therefore uses **no exogenous perturbation**. It measures adaptation to the encounters each person actually
  had in days 1–7.
- The stated limit: encounter valence is not randomly assigned. §8 lists what that does not show.

## 3. Setting

| Item | Value |
| --- | --- |
| World | `mt-two-quarters-decay30`: two homes, a 30-day half-life on relation values (as T1) |
| People | 12 (11 seats) |
| Duration | 14 world days. Days 1–7 are the exposure period; days 8–14 the response period. |
| LM | luna for **all 11 seats** (Q-RP-9 undoes the 6-seat trim); Qwen reported. MA-3b lockstep and record mode; `summarize = "none"`; `shuffle_people = true` for every seat in every LM session (#768). |
| Scripted | `rule`, and `motivated` after #689. Their 14-day runs on this world (seeds 1–30) already exist from T1 phase 1 and are the scripted baselines; the LM seeds are paired with seeds 1…n of those runs. Those runs used the old cadence (stride 30, pace 900) and the pre-home, pre-closings world, so they are exploratory context only (plan §8, 2026-12-12); the baselines are re-run on `worlds-v7` at `--stride 12 --pace 60` before any confirmatory use. |

## 4. Arms and seeds

| Arm | Seats | Seeds | Role |
| --- | --- | --- | --- |
| L-luna | all luna | pilots 101–102; confirmatory 1…n (5 ≤ n ≤ 7) | primary |
| L-nomem | all luna, with no recall of earlier encounters (G-14) | 1…n, paired | placebo, if G-14 allows |
| S-rule, S-mot | all scripted | 1…30 (n of them paired) | baselines (T1 phase-1 runs) |
| L-qwen | all Qwen | 1…3 | reported |

**G-14 (a no-memory policy) is still to be confirmed.** The LM controller exposes `recall_episodes` 0…8 and memory
scope stacks (`decisions.yaml` `memory:`). Whether these remove both the recalled episodes and the L3 "People I know"
lines is checked before the pilots:
- If they can, L-nomem runs.
- If they cannot, L-nomem is **invalid and not run**. The claim then rests on the scripted contrast, reported as
  "level 4 without a memory placebo".

## 5. Outcomes (on facts, one script in every arm)

- **Time share.** For each person p and each non-home place X (café, park, store, station, workplace, street), the
  share of p's waking time in X during days 1–7 and during days 8–14. It comes from the `person-entered-place`
  timeline; sleep is cut from `fell-asleep` to `woke`.
- **Encounter valence** V(p, X), from facts in days 1–7 at place X:
  - +1 for each `invitation-accepted` in which p is the inviter or the invitee;
  - +1 for each `group-activity-ended` with p as a member;
  - −1 for each `invitation-declined` in which p is either party.
- **Session value (primary; red-team F1).** Only cells **visited in days 1–7** (share(days 1–7) > 0) are used, because
  V grows with early exposure, and Δshare(p, X) = share(days 8–14) − share(days 1–7) regresses to the mean against
  that same early share. The session value is **D_adapt = mean Δshare over cells with V > 0, minus mean Δshare over
  cells with V < 0**. Visited cells with V = 0 are reported as the reference.
- **Descriptive only:** Spearman ρ(V, Δshare) over all cells, and the partial Spearman ρ of V and share(days 8–14)
  given share(days 1–7).
- **Secondary.**
  - Itinerary drift: mean absolute Δshare.
  - Each person's place-entropy change.
  - Talk volume.
  - Whom people meet in days 8–14 against days 1–7 (pair Jaccard).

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

## 6. Hypotheses

Tests follow plan §2.1.
- **LM contrasts:** the exact one-sided sign-flip test on d_s − Δ (H0: mean ≤ Δ), paired by seed. Zeros count
  against. Each contrast is reported with a t-interval.
- **Scripted arms:** 30 seeds with bootstrap intervals.

| ID | Level | Hypothesis | Test and threshold | Counts against |
| --- | --- | --- | --- | --- |
| H6.1 | 2 | Scripted itineraries do not follow encounters | judged on **fresh seeds 31–60** (red-team F-T6-3): `rule`'s mean D_adapt over those 30 seeds lies inside the band **[−0.039, +0.061]**, fixed now from seeds 1–30 (§6.1). `motivated` reported | `rule`'s mean outside the band |
| **H6.2 (primary)** | 4 | luna people go back where encounters were good, and away where they were bad | d_s = D_adapt(L-luna) − max(D_adapt(S-rule), D_adapt(S-mot)) for the same seed; **Δ = 0.01** (1 percentage point of waking time, about 10 minutes a day; anchored to the scripted spread in §6.1) | not significant |
| H6.2-m | 4 (check) | The adaptation needs memory | d_s = D_adapt(L-luna) − D_adapt(L-nomem), paired, Δ = 0.01, reported with its test (not a second primary). If L-nomem is invalid, it is not run | an effect without memory, reported as a threat to H6.2 |
| H6.3 | — (descriptive) | Adaptation changes whom the others meet | the pair-Jaccard (days 1–7 against days 8–14), luna against scripted | — |
| H6.4 | 4 (report) | Qwen, same protocol | reported; a Qwen-only shortfall is a model limitation | — |

**Pilot feasibility rule (red-team F2).** Each pilot session must have at least **20 person–place cells with V ≠ 0**,
and, among cells visited in days 1–7, at least **5 with V > 0 and at least 5 with V < 0**. A difference of means
needs both sides. If a pilot misses, H6.2 is dropped before any confirmatory session and reported as "not feasible
at this setting": too few encounters to adapt to.

### 6.1 Anchoring Δ and the H6.1 band in measured spread (red-team T6-1, T6-2, 2026-12-09)

D_adapt was computed before the freeze with T6's own script (`scripts/t6_analyse.py`). It ran over T1 phase-1's 14-day
runs on this world, seeds 1–30 per arm, which are T6's scripted baselines. Evidence:
`evidence/experiments-2/results/t6-scripted-dadapt.tsv`.

| Arm | seeds with both signs | mean D_adapt | SD over seeds | 95 % seed range | mean cells with V > 0 / V < 0 |
| --- | --- | --- | --- | --- | --- |
| `rule` | 21 / 30 | −0.0009 [−0.0085, 0.0072] | 0.0186 | [−0.031, +0.049] | 26.4 / 1.4 |
| `motivated` | 29 / 30 | +0.0043 [−0.0016, 0.0088] | 0.0146 | [−0.010, +0.019] | 10.6 / 3.5 |

- **The H6.1 band** is `rule`'s 95 % seed range widened by 1.25: [−0.039, +0.061]. `rule`'s routines repeat
  weekly, and its mean is about 0, as expected. Because the band comes from seeds 1–30, H6.1 is judged on
  **fresh seeds 31–60**, so that it is not true by construction (red-team F-T6-3).
- **H6.1 result (judged 2026-12-09 on fresh seeds 31–60, faults 0; `results/t6-h61-fresh.tsv`).** `rule`'s mean
  D_adapt is −0.0069 [−0.0149, 0.0023], inside the band fixed beforehand, so **H6.1 holds**. Its SD over seeds is 0.0181,
  and 16 of 30 seeds have both signs (0.9 negative cells per seed on average).
- **`rule`'s D_adapt is a noise reference, not a behavioural claim.** `rule` has only about 1.4 negative cells per seed,
  and none in 9 of 30 seeds, so its D_adapt is dominated by single-cell noise.
- **Δ is anchored to the spread: Δ = 0.01.** That is about half the scripted seed SD (0.015–0.019), and about 10
  minutes of waking time a day. The earlier 0.02 had no anchor. Δ is lowered here, never raised, and is fixed now,
  before any LM run.
- **What n ≤ 7 can detect (T6-2).**
  - The primary difference d_s carries both the luna session's noise and the scripted value's (seed SD 0.015–0.019,
    and the max of two noisy values).
  - So SD_d is at least about 0.015, and probably more.
  - At n = 7 with the exact one-sided sign-flip test, 80 % power needs the true mean of d_s to exceed Δ by about
    1.3–1.5 SD_d. **luna's adaptation must therefore be at least about 0.03 (3 percentage points) above the stronger
    scripted value to be detectable at n ≤ 7.**
  - Equivalently, the plan's original Δ = 0.02 would have been reachable only with SD_d ≈ 0.013 or less, which is
    below the scripted spread alone.
- **Rule.** If the pilots' SD_d puts the needed n above 7, T6 goes back to the operator before any confirmatory
  session (Q-RP-9). Δ is never raised to make the numbers fit.
- **Scripted comparator when a seed lacks one sign.** `rule` lacks negative cells in 9 of 30 seeds, so D_adapt is
  undefined there. For such a seed the comparator is the other scripted arm's value. If both are undefined, the
  comparator is 0. Every substitution is reported (as in T1's F1 rule).

## 7. Prompt-leak audit

- Forbidden phrases in persona or system text: "return", "go back", "avoid", "favourite", "habit", "routine",
  "prefer".
- Personas keep their authored routines. The LM prompt shows the agenda as it does today, and that is the routine
  people may depart from.
- `shuffle_people = true` for all seats, and each chosen offer's list position is recorded from the cassette (#768).

## 8. What this does not show

- **Causation from an assigned encounter.** Valence comes from the encounters that happened. A person who likes a
  place may both go there more and have more accepted invitations there. The scripted baseline and the memory
  placebo bound this, but they do not remove it. An exogenous perturbation needs G-20.
- Adaptation over months: 14 days only.
- Needs-driven adaptation (going where food is). `motivated` does this through its needs scoring, outside this
  test.

## 9. Cost and stop rules

- Basis: **US$0.015 per LM seat-day**, measured in CC-b Gate 1 (`_evidence/cc-b/gate1/`, PR #819 §14) and accepted by the operator on 2026-12-11; 11 LM seats in an all-LM Market Town session (plan §7, measured basis). The pilots re-measure it before the confirmatory block. About **US$2.31** per 14-day session.
- At n = 7: 2 pilots + 7 + 7 L-nomem = 16 sessions = **US$36.96**. At n = 5: 12 sessions = US$27.72.
- Plan total at n = 7 in every theme: US$82.07, with a margin of US$9.93 under the US$95.0 hard stop after the US$3 exploratory allowance (plan §7). T6 is the largest item.
- If L-nomem is invalid, T6 costs US$20.79 at n = 7.
- **Stop:** n > 7, or a cost above the estimate, returns to the operator.

## 10. If G-20 lands: the scheduled perturbation becomes primary (G-20 frozen, operator 2026-12-09)

- G-20 is **DESIGN FROZEN** (`design-g20-mid-run-interventions.md`; operator rulings Q-G20-1 = (a), Q-G20-1b,
  Q-G20-2, Q-G20-3/4). It is implemented by the GOV-a lane in three PRs:
  - [`pr-g20-a1-region-while.md`](pr-g20-a1-region-while.md): `while:` on region rules, and `conversation`'s opt-in;
  - [`pr-g20-b-scheduled-provisions.md`](pr-g20-b-scheduled-provisions.md): scheduled, ballot-free enact and repeal;
  - [`pr-g20-a2-produce-permille.md`](pr-g20-a2-produce-permille.md): production scaling, **under T5, not T6**.
- **Once A1 and B have merged, and before T6's confirmatory runs,** T6 adds a **perturbation arm as the primary
  causal test**, and the observational H6.2 above becomes **secondary**:
  - **Treatment:** the café talk ban `cafe-quiet` (a region rule under `while:`), **scheduled** by `scheduled:` at
    day 7, 07:00, on or off, paired by seed. There is no ballot and no voter scaffolding. It runs for luna, `rule`
    and `motivated`. There is no production arm in T6 (ruling Q-G20-1b).
  - The treatment is **an announced mid-run rule**: the provisions line, the refusals and the offers say it. The
    **anticipation measure** is reported separately: café waking-time share between enactment and the first refused
    `talk` in the café.
  - **Outcome:** the change in café waking-time share, days 8–14 minus days 1–7, and the pair-Jaccard of whom
    people meet.
  - **Primary contrast:** d_s = (luna on − luna off) − (the stronger scripted on − off), paired by seed. Same tests,
    same 7-per-arm ceiling.
  - The amended pre-registration (arms, Δ anchored in a scripted on/off run, feasibility) is red-teamed and frozen
    **before** that block runs.
- If A1 and B have not merged by then, T6 runs as registered above (observational). Its verdict states that no
  exogenous perturbation was possible.

