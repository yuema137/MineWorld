# Pre-registration — T1: relation networks, and familiarity and regard diverging

**Status.** `DRAFT r2` (2026-12-08): H1.4 is rewritten after the operator's ruling of 2026-12-07 on the red team's options
(`_reviews/770-20261207.md`): **C** (regard acting apart from familiarity) and **D** (network outcomes `motivated`
lacks) are co-primary with a Holm correction; the familiarity percentile is descriptive only; a pilot feasibility
rule gates each outcome.
This is a pre-registration under the approved plan [`research-plan-social-sim.md`](research-plan-social-sim.md)
(APPROVED 2026-12-07). It is to be red-teamed and frozen before the T1 pilots. No luna call is made until MA-3b
(#751) and the `shuffle_people` PR (#768, G-13) have merged and the coordinator gives the go.
**Theme.** T1, targeting level 4. The plan's §2.1, §3.1, §7 and §9 bind throughout.
**Base.** `origin/main @ 0d446145b`. Worlds are built by `_evidence/exp-social-2/scripts/make_variants.py` (Q-RP-5:
copies only). The fold of relation values, decay included, is `scripts/analyse.py`. It reproduces every
`relationship-changed` crossing of the relationships pack, decay included (fold_check 1 on batch-1 30-day decay
runs).
**Author.** Delegated Claude subagent, lane `exp-social-1` (batch 2).

---

## 1. Question and interaction channel

Do relations, once formed, change who people seek out? And can one come to know a person well while thinking
poorly of them?

A tie is the product of two people's acts. A partner choice that reads relations makes each person's future
contacts depend on how others treated them before.

## 2. Setting

| Item | Value |
| --- | --- |
| World | `mt-two-quarters-decay30`: Market Town with a second home, `cottages` (doorway at street x −9000). Bob, Dev, Felix, Hana, Otto and the wanderer live there; the others live in `apartments`. `relationships` decay has a 30-day half-life for both values. Decline-penalty variants: `-decl0` (declined_regard 0) and `-decl100` (−100); the default is −30. |
| People | 12 (11 seats) |
| Duration | scripted 14 days; LM 5 days (plan §7) |
| LM | luna; Qwen reported. MA-3b lockstep and record mode; `summarize = "none"`. **`shuffle_people = true` for every seat in every LM session.** The switch is set per session (all seats on, or all off), never mixed within a world; the per-seat override is used only in checks (red-team N1 on #768). |
| Scripted | `rule`, and `motivated` after #689 |

## 3. Arms and seeds

| Arm | World | Seats | Seeds | Role |
| --- | --- | --- | --- | --- |
| S-rule-d{30,0,100} | decay30 at each decline level | all `rule` | 1…30 | H1.1 (relation-blind null) |
| S-mot-d{30,0,100} | same | all `motivated` | 1…30 | H1.2, H1.3 |
| S-sc-rule, S-sc-mot | Social Café (shipped) | all `rule` / all `motivated` | 1…30, 14 days | robustness |
| L-luna | decay30 (decline −30) | all luna | pilots 101–102; confirmatory 1…n, n ≥ 6 (§5 Holm) | H1.4 C, D |
| S-rule-5d, S-mot-5d | decay30 (decline −30), **5 days** | all `rule` / all `motivated` | 1…n and 101–102 | the paired scripted baselines for C and D, same duration as the LM arm |
| L-cut | decay30 without `relationships`, LM memory off (if G-14 confirms a no-memory policy) | all luna | 1…n, paired with L-luna (Q-RP-9) | channel-cut check (§5; not Holm-tested) |
| L-qwen | decay30 | all Qwen | 1…3 | reported |

**If G-14 cannot turn memory off (red-team N1 on #770),** L-cut keeps the L3 "People I know" familiarity cue and is not a
channel cut. It is then **invalid and not run.** In its place:
- the channel-cut check of C and D is dropped;
- the level-4 claim rests on C and D against the stronger scripted baseline, with C also reported conditioned on
  list position **and** on L3 rank;
- the theme is reported as "level 4 without a channel-cut placebo". That limitation is stated in the verdict.

Scripted baselines for C and D are the **5-day** scripted arms S-rule-5d and S-mot-5d (free; run in phase 1b), with the
same seeds as the LM sessions, so every difference is paired.
**n comes from the pilots** (plan §2.1 item 1). If n > 5, the theme goes back to the operator (Q-RP-4).

## 4. Outcomes (on facts, the same script in every arm)

- **Partner-choice percentile.** For each greeting (a `spoke` that is neither a reply nor a recall line), the
  chosen listener's mid-rank among everyone in the speaker's place at that instant, by the speaker's **prior
  folded familiarity**. Separately, the same by regard. Values are read with decay at that instant, as the
  relationships pack would read them.
  - **One script for every arm (red-team N2 on #770).** A greeting is a `spoke` that is neither a reply nor a
    recall line, classified from its text by `scripts/extract.py` (recall flag 0 and quote depth 0) exactly as in the
    scripted arms. LM replies and LM lines quoting earlier talk are excluded the same way. The cassette is used only to
    attach covariates (list position, L3 rank), never to choose which lines count.
- **Divergence measure.** Within directed pairs of the same familiarity tercile (computed per session), the
  difference P(invite | regard < 0) − P(invite | regard ≥ 100). Invitations come from `invited`; regard is the
  value folded at the instant of the invitation.
- **Network.** Friendly ties (both directions at least friendly), isolates, clustering against the co-presence
  null, repeat share, distinct pairs, ρ(F, R), and talk volume.
- **Position covariates (#768, R-766-6).**
  - For every LM decision that names a person (a `say` target or a numbered person-targeted offer such as
    invite), the chosen item's **list position** is taken from the recorded prompt in the cassette.
  - Also recorded is the chosen person's **rank in memory L3 "People I know"** (ordered by meeting count, and cut
    at 16).
  - H1.4 is reported with and without conditioning on list position and on L3 rank. An effect that disappears once
    list position is conditioned on is a residual order artefact.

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

Tests follow plan §2.1.
- **LM contrasts:** the exact one-sided sign-flip test on d_s − Δ (H0: mean ≤ Δ), paired by seed. Zeros count
  against. Each contrast is reported with a t-interval.
- **Scripted arms:** 30 seeds with bootstrap intervals.

**Level 4 for T1 (operator ruling, 2026-12-07): C and D are co-primary, with a Holm correction across the two.**
- The smaller of their two p-values must be ≤ 0.025, and the other ≤ 0.05. Level 4 needs at least one of C and D
  to pass under Holm. The verdict names which.
- **Consequence for n.** The exact one-sided test's smallest attainable p is 1/2ⁿ: 0.031 at n = 5, and 0.016 at
  n = 6. **Under Holm, n = 5 can never pass the stricter step, so n ≥ 6.**
- By ruling Q-RP-4, any n above 5 goes to the operator **before** the confirmatory sessions. n is set from the
  pilots by plan §2.1 item 1's simulation, run at the Holm level (α = 0.025 for the stricter step), and is never
  below 6.

| ID | Level | Hypothesis | Test and threshold | Counts against |
| --- | --- | --- | --- | --- |
| H1.1 | 2 | `rule` is relation-blind in the new world | percentile in [0.48, 0.52], bootstrap CI inside [0.46, 0.54], at every decline level | outside |
| H1.2 | 3 | `motivated` prefers known partners, and the decline penalty acts | percentile ≥ 0.55 (CI lower bound > 0.52) at every level; P(re-invite \| declined) monotone over the decline levels 0 > −30 > −100, with CIs not overlapping in that order | percentile ≤ 0.52, or not monotone |
| H1.3 | 3 | Ties beyond co-presence | `motivated`: friendly-tie clustering − co-presence null ≥ +0.05, CI excluding 0; `rule` ≤ 0 | ≤ 0 |
| **H1.4-C (co-primary)** | 4 | **Regard acts apart from familiarity: a well-known person whose relation soured is invited less** | Session value: the divergence gap of §4, P(invite \| regard < 0) − P(invite \| regard ≥ 100) within familiarity terciles. d_s = (luna gap) − (the more negative of the `rule` and `motivated` 5-day gaps, same seed); decreasing direction, Δ = 0.10; tested on −d_s − Δ. **Only paired differences count:** the `rule` gap is not 0 (+0.10/+0.17; positions are not facts, G-15) | not significant under Holm; or below the feasibility minimum (dropped) |
| **H1.4-D (co-primary)** | 4 | **luna people form a network that `motivated` does not: ties beyond co-presence** | Session value: friendly-tie clustering − co-presence null at the same density (§4). d_s = (luna value) − (the larger of the `rule` and `motivated` 5-day values, same seed); Δ = 0.10. Second outcome, **isolates** (persons with no friendly tie): luna minus the smaller scripted count; reported with a t-interval, not tested | not significant under Holm; or below the feasibility minimum (dropped) |
| H1.4-(i) | — (descriptive) | Familiarity percentile of chosen partners | reported for every arm, also conditioned on prompt list position and on L3 rank (§4); **not a test** | — |
| H1.4-cut | — (check) | No C or D without relation information | in L-cut (n sessions paired by seed, if G-14 allows), the C and D session values lie within the scripted range | an effect without relation information, reported as a threat to C and D |
| H1.5 | 4 (report) | Qwen, same protocol | reported; a Qwen-only shortfall is a model limitation | — |

**Pilot feasibility rule (operator ruling).** Before any confirmatory session, the 2 pilot luna sessions must reach
these minima per session. An outcome that misses is **dropped before the confirmatory runs**, reported as "not
feasible at this setting", and the Holm family shrinks to the remaining outcome.
- **C:** at least **5 soured-tie events**, and at least **10 invitation opportunities in each regard class**
  (regard < 0 and regard ≥ 100), pooled over the familiarity terciles where both classes occur.
  - A soured-tie event is an `invitation-declined` whose inviter's prior familiarity toward the invitee is in the
    session's top tercile: a well-known person declining.
- **D:** at least **6 friendly ties** formed per session, and at least 3 people with 2 or more friendly ties, so
  that clustering is defined.
- **Per seed and per arm (red-team F2 on r2).** The minima are checked for each session separately. **Only the luna
  pilots decide whether an outcome is dropped.** In the paired scripted sessions a miss is handled seed by seed:
  - **D (red-team F1 on r2).** A scripted session that misses D's minimum has, at most, a clustering of 0. It counts
    as **max(0, the other scripted arm's value for that seed)**, so the comparator never gets weaker than an arm that
    formed ties, and stays paired by seed. If both scripted arms miss in a seed, that seed's comparator is 0.
  - **C.** A scripted session without both regard classes has no gap. It takes the other scripted arm's gap for
    that seed; if both lack one, the seed's comparator is 0. Every substitution is listed in the findings.
- **C's weights (red-team F2).** The gap is stratified by familiarity tercile and combined with **fixed weights:
  each tercile's share of the session's opportunities**, over the terciles where both regard classes occur (as
  `scripts/analyse.py` `divergence_gap` computes). The 10-per-class minimum is counted over those terciles pooled.

**Note: the scripted divergence gap is not 0 (2026-12-07).**
- On batch-1 Market Town data, the divergence measure for `rule` is **+0.10 and +0.17** (seeds 1–2); phase 1 gives
  +0.05 to +0.07.
- `rule` invites uniformly among people **within its 3 m reach**, but the measure's opportunity set is everyone in
  the place, because positions are not facts (G-15). Pairs with negative regard (earlier declines) were often
  within reach of each other, so they stay over-represented among invitees.
- C therefore uses only paired differences from the stronger scripted gap.

**Note from phase 0 and phase 1.**
- After #689, `motivated` prefers known partners (percentile 0.81–0.86) and its divergence gap is already −0.21 at
  decline −30 (14 days). So C asks luna to go **beyond** `motivated`.
- `motivated`'s clustering is −0.59 below the co-presence null, and `rule`'s −0.14. D's baseline is therefore the
  larger, `rule`'s.

## 6. Prompt-leak audit

- Personas carry no relationship instruction. Forbidden phrases in persona or system text: "friend", "avoid",
  "prefer", "dislike", "like", "trust".
- The audit script checks every cassette, and `shuffle_people = true` for all seats.

## 7. Cost and stop rules

- Basis: **US$0.015 per LM seat-day**, measured in CC-b Gate 1 (`_evidence/cc-b/gate1/`, PR #819 §14) and accepted by the operator on 2026-12-11; 11 LM seats in an all-LM Market Town session (plan §7, measured basis). The pilots re-measure it before the confirmatory block. About **US$0.825** per 5-day session. Scripted 5-day baselines cost nothing.
- **Q-RP-9 (2026-12-09):** budget US$100 with a hard stop at **US$95.0**. The channel-cut trim is undone: L-cut runs
  **n sessions, paired by seed** with L-luna, if G-14 allows it at all.
- At n = 6 (the Holm minimum): 2 pilots + 6 + 6 cut = 14 sessions = **US$11.55**. At n = 7: 16 sessions = **US$13.20**.
- Plan total at n = 7 in every theme: **US$82.07**, with a margin of US$9.93 under the US$95.0 hard stop after the US$3 exploratory allowance (plan §7).
- **Operator gates (Q-RP-8, Q-RP-9):** n up to 7 per arm is approved; n ≥ 8 goes to the operator, as does a cost
  above the estimate.

## 8. What this does not show

- Relations driven by anything but talk, invitations and activities: there is no regard-only act (G-5, which #731
  is to decide).
- Real friendship (S-3).
- More than 5 days of LM behaviour.

## 9. Phase-1 status (scripted arms, run 2026-12-07 on `0d446145b`), and rulings

**Exploratory context only (2026-12-12).** These runs used the old `run` cadence (stride 30, pace 900) and pre-home, pre-closings worlds (plan §8). The scripted baselines are re-run on `worlds-v7` at the hosted cadence (`--stride 12 --pace 60`) before any confirmatory use.

**Operator ruling (2026-12-08, relayed by the coordinator; plan §9 Q-RP-8).** T1 confirmatory runs are approved at
**up to 7 sessions per arm**, within the US$19.0 hard stop. A pilot-derived n of 6 or 7 therefore needs no further
question. n ≥ 8 must be asked again. The luna go still waits for #768 to merge and the coordinator's word.

**Operator ruling (2026-12-09; plan §9 Q-RP-9).** The budget rises to US$100 with a hard stop at US$95.0. The
channel-cut trim is undone (L-cut: n sessions, paired by seed). The 7-per-arm ceiling stands; more than 7 goes back to
the operator.

`mt-two-quarters-decay30` at decline −30 / 0 / −100, 30 seeds × 14 days each, plus Social Café. Faults 0. Evidence:
`evidence/experiments-2/results/phase1-t1-*.tsv`.

| Arm | percentile F | percentile R | divergence gap | P(re-invite \| declined) | friendly ties | isolates | clustering − null |
| --- | --- | --- | --- | --- | --- | --- | --- |
| rule, −30 | 0.499 | 0.497 | +0.065 [−0.006, 0.138] | 0.78 | 29.5 | 0 | −0.14 |
| rule, 0 | 0.499 | 0.495 | — (no negative regard) | 0.78 | 30.4 | 0 | −0.09 |
| rule, −100 | 0.499 | 0.497 | +0.048 [0.013, 0.082] | 0.79 | 24.6 | 0.4 | −0.36 |
| motivated, −30 | 0.842 | 0.827 | −0.21 [−0.32, −0.11] | 0.72 [0.68, 0.75] | 7.0 | 1.2 | −0.59 |
| motivated, 0 | 0.857 | 0.828 | — | 0.77 [0.74, 0.79] | 8.2 | 0.4 | −0.64 |
| motivated, −100 | 0.809 | 0.814 | −0.44 [−0.50, −0.37] | 0.56 [0.54, 0.59] | 4.4 | 3.7 | −0.27 |
| Social Café rule / motivated | 0.504 / 0.921 | 0.502 / 0.905 | +0.04 / −0.45 | 0.84 / 0.78 | 54.8 / 8.8 | 0 / 0.1 | 0 / −0.16 |

- **H1.1 holds** at every level: 0.499 in [0.48, 0.52].
- **H1.2:** the percentile holds (≥ 0.81).
  - The dose-response of P(re-invite | declined) is monotone in its means (0.77 > 0.72 > 0.56).
  - But the pre-registered "CIs not overlapping" fails between 0 and −30 (0.744 against 0.749). So H1.2's
    dose-response is **not met as registered**; it holds between −30 and −100.
- **H1.3 fails.** `motivated`'s friendly-tie clustering is far **below** the co-presence null (−0.59). Talk
  concentrates on a few repeated partners, and no triangles form.
- **Divergence.** `motivated` invites people it regards negatively less, and the gap grows with the decline penalty
  (−0.21 → −0.44). The `rule` gap is positive (+0.05 to +0.07), as noted in §5.
- **Fold check:** 239 of 240 runs reproduce every crossing exactly. One run (rule, −30, seed 1) mismatches under
  decay. It is under investigation and excluded from fold-based measures.
- **Homes** (Market Town two-quarters, rule): pairs in the same home talk more per pair (37.1 against 25.9), but
  less per co-present hour (0.22 against 0.89), because the homes are crowded places. Homophily is again
  co-presence.

**Phase 1b: the 5-day scripted baselines** (seeds 1–10 and 101–102, `mt-two-quarters-decay30`, faults 0; evidence:
`results/phase1b-t1-5d-summary.tsv`).

| Arm | `spoke` | friendly ties | isolates | clustering − null | divergence gap (seeds with both classes) | declines |
| --- | --- | --- | --- | --- | --- | --- |
| rule, 5 days | 624 | 13.8 | 0 | 0.28 − 0.76 = −0.48 | +0.07 [−0.05, 0.21] (12/12) | 34.8 |
| motivated, 5 days | 110 | 0.6 | 9.9 | undefined (no ties) | −0.24 [−0.51, 0.04] (8/12) | 26.0 |

- In 5 days, `motivated` forms almost no friendly ties, so it misses D's minimum in essentially every seed. Under the F1
  rule its D value becomes max(0, rule's value) = 0, because rule's value is negative. **D's comparator is therefore
  about 0 per seed**: luna must show clustering at least 0.10 above the co-presence null.
- `motivated`'s C gap is defined in 8 of 12 seeds. The other seeds take `rule`'s gap (F1, C).
